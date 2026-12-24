#!/usr/bin/env python3
"""The local checks at a commit and at a push, which the Git hooks of tools/githooks/ run for every agent and person
(#5871, #5874; docs/03-toolchain.md, §3.4; AGENTS.md, "Before finishing a task").

  precommit  pre-commit: refuses staged game/media/dump files, disallowed agent configs, UTF-8 BOM or CR/CRLF line
             ends, a modified `CLAUDE.md` other than `@AGENTS.md`, and (when the commit holds a `.rs` file) unformatted
             Rust (`cargo fmt --all -- --check`).
  fmt        `cargo fmt --all -- --check` when staged files hold a `.rs` file.
  push       pre-push: `check` when the push carries the commit checked out and no branch of a remote holds that commit
             yet; a push of another commit, of one pushed before or of a deletion alone passes unchecked.
  check      `cargo clippy --all-targets -- -D warnings` and `cargo nextest run` for the crates that the branch changed
             since it left origin/main or that hold uncommitted changes, and for the crates that depend on them: a
             change is one of Rust sources, of the workspace configuration or of any other file under a crate's
             directory (its manifest, its test data, a screenshot reference). A failure refuses the push. A passing state
             is remembered in target/, so a push with no new change to those files rebuilds nothing; run by hand before
             the push, it leaves the push nothing to wait for.

Example
  uv run --no-project python -I tools/guards/rust_checks.py check
  uv run --no-project python -I -m unittest discover -s tools/guards -p "test_*.py"

Tests on the game files (`--run-ignored all`), `cargo deny check` and the mutants of the branch's lines stay manual
(AGENTS.md, "Before finishing a task"). Dependencies: standard library, git, cargo, cargo-nextest.
"""
import hashlib, json, os, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# Changes to these files affect every crate.
WORKSPACE_FILES = {'Cargo.toml', 'Cargo.lock', 'clippy.toml', 'rust-toolchain.toml', '.cargo/config.toml'}
# Changes to these files or directories outside `crates/` are checked by `opensacred-docs` (citations, budgets,
# ratchets) without rebuilding the rest of the workspace.
DOCS_CRATE = 'opensacred-docs'
DOCS_FILES = {'AGENTS.md', 'README.md', 'PLAN.md', 'CONTRIBUTING.md', 'CLAUDE.md'}
DOCS_DIRS = ('docs/', '.agents/', '.github/', 'tools/')
# A crate whose standalone `-p` build unifies workspace features differently from `--workspace`
# (ci.yml): checking the whole workspace avoids a duplicate compile and matches CI.
WORKSPACE_UNIFIED = {'opensacred-game'}
STAMP = ROOT / 'target' / 'guards' / 'check.ok'
# What the branch is compared with: where it left this, its changes begin.
MAIN = 'origin/main'
# How much of the cargo output a refusal shows.
REPORT_CHARS = 6000
# Cargo progress lines carry no diagnostics.
PROGRESS = ('Compiling ', 'Checking ', 'Blocking ', 'Finished ', 'Fresh ', 'Downloading ', 'Downloaded ', 'Locking ')
# Policy rules mirrored from `opensacred-docs::policy` and `opensacred-convert::utf8` for fast pre-commit refusal.
ALLOWED_AGENTS_DIRS = ('.agents/skills/', '.agents/roles/')
BANNED_AGENT_DIRS = ('.claude/', '.agent/', '_agents/', '_agent/', '.cursor/', '.codex/', '.gemini/')
BANNED_AGENT_FILES = {'.mcp.json', 'GEMINI.md'}
BANNED_CONTENT_DIRS = {'originalgame', 'assets', 'assets-src', 'assets-hd'}
ALLOWED_SCREENSHOT_DIR = 'crates/opensacred-game/tests/screenshots/'
ALLOWED_TEST_MEDIA = {
    'crates/opensacred-game/tests/sound/tone.opus',
    'crates/opensacred-game/tests/video/colours.webm',
}
BANNED_EXTENSIONS = {
    '7z', 'bin', 'bmp', 'dll', 'dmp', 'exe', 'flac', 'gif', 'glb', 'gltf', 'gpr', 'grn', 'jpeg', 'jpg', 'ktx2',
    'mkv', 'mp3', 'mp4', 'ogg', 'opus', 'pak', 'pax', 'png', 'sav', 'so', 'tar', 'tga', 'wav', 'webm', 'webp', 'zip',
}
CLAUDE_IMPORT = b'@AGENTS.md\n'


def git(*args):
    """git's output, '' when it fails."""
    result = subprocess.run(['git', *args], cwd=ROOT, capture_output=True, text=True, encoding='utf-8',
                            errors='replace')
    return result.stdout if result.returncode == 0 else ''


def cargo(*args):
    """cargo without the variables by which Git tells a hook its repository: a build script or a test that runs git
    in another directory would work on this repository instead."""
    local = set(git('rev-parse', '--local-env-vars').split())
    env = {name: value for name, value in os.environ.items() if name not in local}
    return subprocess.run(['cargo', *args], cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                          text=True, encoding='utf-8', errors='replace')


def staged_paths():
    """Added, copied, modified or renamed paths staged in Git's index."""
    return [path for path in git('diff', '--cached', '--name-only', '-z', '--diff-filter=ACMR').split('\0') if path]


def staged_bytes(path):
    """Exact bytes staged in Git's index for `path`, or None if unavailable."""
    result = subprocess.run(['git', 'show', f':{path}'], cwd=ROOT, capture_output=True)
    return result.stdout if result.returncode == 0 else None


def check_staged_paths(paths):
    """Errors for staged paths that violate repository path, media or agent-config prohibitions."""
    errors = []
    for path in paths:
        first = path.split('/', 1)[0].lower()
        if first in BANNED_CONTENT_DIRS:
            errors.append(f'{path}: game files and converter outputs must never be committed (AGENTS.md, "Prohibitions")')
            continue
        if path.startswith('.agents/') and not path.startswith(ALLOWED_AGENTS_DIRS):
            errors.append(f'{path}: only `.agents/skills/` and `.agents/roles/` are allowed under `.agents/`')
            continue
        if path.startswith(BANNED_AGENT_DIRS) or path in BANNED_AGENT_FILES:
            errors.append(f'{path}: tool-specific agent configuration must stay outside Git (docs/03 §3.4)')
            continue
        if path in ALLOWED_TEST_MEDIA or (path.startswith(ALLOWED_SCREENSHOT_DIR) and path.endswith('.png')):
            continue
        name = path.rsplit('/', 1)[-1]
        if '.' in name:
            ext = name.rsplit('.', 1)[-1].lower()
            if ext in BANNED_EXTENSIONS:
                errors.append(f'{path}: binary, dump or media file `.{ext}` must not be committed (docs/08 §3)')
    return errors


def check_staged_bytes(path, data):
    """Error if staged bytes of text file `path` contain a UTF-8 BOM, CR/CRLF, invalid UTF-8, or alter `CLAUDE.md`."""
    if path in ALLOWED_TEST_MEDIA or (path.startswith(ALLOWED_SCREENSHOT_DIR) and path.endswith('.png')):
        return None
    if b'\x00' in data:
        return None
    if path == 'CLAUDE.md' and data != CLAUDE_IMPORT:
        return 'CLAUDE.md must be verbatim `@AGENTS.md` with LF line ending (docs/03 §3.1)'
    if data.startswith(b'\xef\xbb\xbf'):
        return f'{path}: UTF-8 BOM found (must be UTF-8 without BOM; AGENTS.md, "Code conventions")'
    if b'\r' in data:
        return f'{path}: CR/CRLF line ending found (must be LF; AGENTS.md, "Code conventions")'
    try:
        data.decode('utf-8')
    except UnicodeDecodeError:
        return f'{path}: not valid UTF-8 (AGENTS.md, "Code conventions")'
    return None


def fmt(staged=None):
    """Why the commit is refused, or None: its staged Rust code as `cargo fmt` would not write it."""
    staged = staged_paths() if staged is None else staged
    if not any(path.endswith('.rs') for path in staged):
        return None
    result = cargo('fmt', '--all', '--', '--check', '--files-with-diff')
    if result.returncode == 0:
        return None
    return ('The commit holds Rust code that `cargo fmt --all -- --check` refuses. Run `cargo fmt --all`, stage '
            f'what it changed and commit again:\n\n{report(from_root(result.stdout), False)}')


def precommit():
    """Fast local pre-commit checks on staged files: prohibited paths/media/configs, UTF-8/LF, and rustfmt."""
    staged = staged_paths()
    errors = check_staged_paths(staged)
    for path in staged:
        data = staged_bytes(path)
        if data is not None:
            problem = check_staged_bytes(path, data)
            if problem:
                errors.append(problem)
    if errors:
        return 'The commit violates repository policy:\n\n' + '\n'.join(f'- {error}' for error in errors)
    return fmt(staged)


def from_root(output, root=ROOT):
    """rustfmt's output, each line that is a file under `root` as its path from there: rustfmt names a file by its
    absolute path, on Windows with the prefix `\\\\?\\`."""
    lines = []
    for line in output.splitlines():
        try:
            lines.append(Path(line.strip().removeprefix('\\\\?\\')).relative_to(root).as_posix())
        except ValueError:
            lines.append(line)
    return '\n'.join(lines)


def uncommitted_paths():
    """Paths with uncommitted changes, relative to the repository root, including untracked files and both sides
    of a rename."""
    entries = git('status', '--porcelain=v1', '-z', '--untracked-files=all').split('\0')
    paths, i = [], 0
    while i < len(entries):
        entry = entries[i]
        i += 1
        if len(entry) < 4:
            continue
        paths.append(entry[3:])
        if entry[0] in 'RC':  # the original path follows as a separate entry
            paths.append(entries[i])
            i += 1
    return paths


def branch_paths():
    """Paths that the branch's commits changed since it left MAIN, both sides of a rename, or None when the two
    share no commit; then everything is checked."""
    base = git('merge-base', 'HEAD', MAIN).strip()
    if not base:
        return None
    return [path for path in git('diff', '--name-only', '-z', '--no-renames', base, 'HEAD').split('\0') if path]


def workspace_packages():
    """{package name: (directory relative to ROOT, names of the workspace packages it depends on)}, or None if the
    manifests cannot be read; then everything is checked and cargo reports the error."""
    result = cargo('metadata', '--no-deps', '--format-version', '1')
    if result.returncode != 0:
        return None
    try:
        metadata = json.loads(result.stdout)
        root = Path(metadata['workspace_root'])
        return {p['name']: (Path(p['manifest_path']).parent.relative_to(root).as_posix(),
                            {d['name'] for d in p['dependencies'] if 'path' in d})
                for p in metadata['packages']}
    except (ValueError, KeyError):
        return None


def is_doc_path(path):
    """Whether `path` lies outside `crates/` in the files that `opensacred-docs` checks."""
    return path in DOCS_FILES or path.startswith(DOCS_DIRS)


def select(paths, packages):
    """Names of the packages to check, or None for the whole workspace."""
    if packages is None:
        return None
    selected = set()
    for path in paths:
        owner = next((name for name, (folder, _) in packages.items() if path.startswith(folder + '/')), None)
        if owner is not None:
            selected.add(owner)
        elif is_doc_path(path) and DOCS_CRATE in packages:
            selected.add(DOCS_CRATE)
        else:
            return None  # a workspace-level file or a .rs file outside the crates
    # A change in a crate can break the crates that depend on it.
    while True:
        dependents = {name for name, (_, deps) in packages.items() if deps & selected} - selected
        if not dependents:
            return None if selected & WORKSPACE_UNIFIED else selected
        selected |= dependents


def fingerprint(checked, uncommitted, scope):
    """What a passing state is remembered by: the scope, every committed file that `checked` tells the checks read,
    by its blob, and each of the `uncommitted` paths by its bytes. A commit that changes none of those files keeps
    it."""
    digest = hashlib.sha256('\0'.join(scope).encode() + b'\0')
    for entry in git('ls-tree', '-r', '-z', 'HEAD').split('\0'):  # `<mode> <type> <blob>\t<path>`
        if checked(entry.partition('\t')[2]):
            digest.update(entry.encode() + b'\0')
    for path in sorted(uncommitted):
        file = ROOT / path
        digest.update(path.encode() + b'\0' + (file.read_bytes() if file.is_file() else b'<deleted>') + b'\0')
    return digest.hexdigest()


def report(output, tail):
    text = '\n'.join(line for line in output.splitlines() if not line.strip().startswith(PROGRESS)).strip()
    if len(text) <= REPORT_CHARS:
        return text
    return '[...]\n' + text[-REPORT_CHARS:] if tail else text[:REPORT_CHARS] + '\n[...]'


def carries(lines, head):
    """Whether a push carries the commit `head`: `lines` are the pre-push hook's, `<local ref> <local commit>
    <remote ref> <remote commit>` for each ref pushed, a deleted one's local commit all zeros."""
    return any(len(parts) == 4 and parts[1] == head for parts in (line.split() for line in lines))


def check():
    """(why the checks fail or None, what passed or None): clippy and the tests of the crates changed."""
    packages = workspace_packages()
    folders = tuple(folder + '/' for folder, _ in (packages or {}).values()) or ('crates/',)

    def checked(path):
        return path.endswith('.rs') or path in WORKSPACE_FILES or path.startswith(folders) or is_doc_path(path)

    branch, uncommitted = branch_paths(), [path for path in uncommitted_paths() if checked(path)]
    paths = [path for path in branch or [] if checked(path)] + uncommitted
    if branch is not None and not paths:
        return None, None
    selected = None if branch is None else select(paths, packages)
    scope = ['--workspace'] if selected is None else [arg for name in sorted(selected) for arg in ('-p', name)]
    stamp = fingerprint(checked, uncommitted, scope)
    if STAMP.is_file() and STAMP.read_text(encoding='ascii').strip() == stamp:
        return None, None
    steps = [(['clippy', '--all-targets', *scope, '--', '-D', 'warnings'], False),
             (['nextest', 'run', '--no-tests=pass', *scope], True)]
    for command, tail in steps:
        result = cargo(*command)
        if result.returncode != 0:
            return (f'`cargo {" ".join(command)}` failed. Fix this, then push again:\n\n'
                    f'{report(result.stdout, tail)}'), None
    STAMP.parent.mkdir(parents=True, exist_ok=True)
    STAMP.write_text(stamp + '\n', encoding='ascii')
    return None, f'clippy and nextest for {"the whole workspace" if selected is None else ", ".join(sorted(selected))}'


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ''
    if mode not in ('precommit', 'fmt', 'push', 'check'):
        sys.exit(f'usage: {Path(__file__).name} precommit|fmt|push|check  (push reads the pre-push hook\'s lines on stdin)')
    if mode == 'precommit':
        sys.exit(precommit())
    if mode == 'fmt':
        sys.exit(fmt())
    if mode == 'push':
        head = git('rev-parse', 'HEAD').strip()
        # A commit that a remote's branch holds was pushed before: an issue's new branch, as claim.py pushes it.
        if not carries(sys.stdin.read().splitlines(), head) or git('for-each-ref', '--count=1', '--contains', head,
                                                                    'refs/remotes/').strip():
            return
    refusal, passed = check()
    if refusal:
        sys.exit(refusal)
    if passed:
        print(f'Rust checks passed: {passed}.', file=sys.stderr)


if __name__ == '__main__':
    main()
