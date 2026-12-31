#!/usr/bin/env python3
"""The merge guard, a required check on GitHub: a pull request that waits for the maintainer does not merge, by any
route and whatever agent or person tries (#5871; AGENTS.md, "Issues and pull requests"; docs/03-toolchain.md, §3.4).

The workflow Merge guard (.github/workflows/guard.yml) runs this on every event of a pull request into `main`, from
`main`'s own copy, never the pull request's. The check fails while the pull request carries the label
`needs-maintainer`. The guard puts that label on a pull request that touches a path of MAINTAINER_PATHS (the
guardrails: this script among them) or that an account other than the repository's owner or TRUSTED opened, so such a
pull request waits without anyone's judgment. The maintainer merges a pull request that waits by taking the label
off: the run that the removal starts passes, and the label comes back with the pull request's next commit or other
event. Whether a decision, AGENTS.md or a skill waits the guard cannot judge: the session labels such a pull request
itself.

The check fails too while the merge would close an issue in passing (#4016): GitHub closes an issue for a closing
keyword before its number anywhere in the pull request's title or body, or in the squash's message, which here is the
branch's commit messages, and not only in a line that begins `Closes #N`; PR #3176's "(closed: #3164 filed twice by
a retry)" closed #3164 unfixed. Such a reference on a line that does not begin with a closing keyword fails the check,
naming the issue and its line: the title's and the body's where GitHub's own closing references hold it, the commits'
where it names an open issue. `message` is the same reading of one commit's message as it is written, by the Git hook
commit-msg (tools/githooks/), with no look at GitHub: there the message is still cheap to reword.

Example (the event is the file that GITHUB_EVENT_PATH names)
  GITHUB_EVENT_PATH=event.json GH_TOKEN=... uv run --no-project python -I tools/guards/merge_guard.py
  uv run --no-project python -I tools/guards/merge_guard.py message .git/COMMIT_EDITMSG
  uv run --no-project python -I -m unittest discover -s tools/guards -p "test_*.py"

Expected output: why the pull request does not merge, or the commit is not made, with the exit code 1, or that nothing
holds it. Dependencies: standard library, gh.
"""
import json, os, re, subprocess, sys

LABEL = 'needs-maintainer'
# The decisions, a row each of a subsystem's table (docs/decisions/README.md); one is taken without the maintainer,
# unless its harm to the play cannot be ruled out at a glance or it carries legal consequences: the session judges
# which, and labels the pull request.
DECISIONS = 'docs/decisions/'
# What a pull request changes here always waits for the maintainer: the guardrails (the Git hooks and the guards,
# this one among them, and any agent's auto-executed hooks, plugins, MCP configs, rules or settings), CI and the
# repository's GitHub files, the allowed licenses, the decision log's own rules, the screenshot references. A path
# ending in '/' is a directory.
MAINTAINER_PATHS = (
    'tools/githooks/', 'tools/guards/',
    '.claude/hooks/', '.claude/settings.json', '.claude/settings.local.json', 'CLAUDE.md',
    '.agents/hooks.json', '.agents/mcp_config.json', '.agents/plugins/', '.agents/plugins.json',
    '.agents/skills.json', '.agents/rules/', '.agents/rules.json', '.agents/agents/',
    '.agent/', '_agents/', '_agent/', '.cursor/', '.codex/', '.gemini/', '.mcp.json', 'GEMINI.md',
    '.github/', 'deny.toml', DECISIONS + 'README.md',
    'crates/opensacred-game/tests/screenshots/',
)
# The accounts beside the repository's owner whose pull requests the guard does not label: the maintainer's GitHub
# App of the daily dependency update (tools/deps/daily.py), which commits the lock files alone and merges itself.
TRUSTED = ('opensacred-deps[bot]',)
# Lock files that only a dependency pull request (labeled `deps`) may edit (AGENTS.md, "Work order"; #5874).
LOCKFILES = ('Cargo.lock', 'uv.lock')
DEPS_LABEL = 'deps'
# Asset format version guard (#7071): production code edits in opensacred-convert/src or opensacred-data/src must
# either bump `ASSET_FORMAT_VERSION` in `crates/opensacred-data/src/converted.rs` or declare
# `Asset-format: unchanged (<reason>)` in the pull request description.
ASSET_FORMAT_FILE = 'crates/opensacred-data/src/converted.rs'
ASSET_FORMAT_PREFIXES = ('crates/opensacred-convert/src/', 'crates/opensacred-data/src/')
ASSET_FORMAT_TEST_FILES = (
    'crates/opensacred-data/src/round_trips.rs',
    'crates/opensacred-data/src/layouts.rs',
    'crates/opensacred-convert/src/testing.rs',
)
ASSET_FORMAT_VERSION_ADDED = re.compile(
    r'^\+\s*pub\s+const\s+ASSET_FORMAT_VERSION\s*:\s*u32\s*=\s*([0-9_]+)\s*;', re.MULTILINE)
ASSET_FORMAT_VERSION_REMOVED = re.compile(
    r'^-\s*pub\s+const\s+ASSET_FORMAT_VERSION\s*:\s*u32\s*=\s*([0-9_]+)\s*;', re.MULTILINE)
ASSET_FORMAT_UNCHANGED = re.compile(
    r'^\s*(?:[-*]\s+)?Asset-format:\s*unchanged\s*\(([^)]*)\)\s*$', re.IGNORECASE | re.MULTILINE)
# Branch naming convention for repository branches (docs/03 §3.6; #5874): `<type>/<N>-<slug>` or
# `deps/cargo-update-<YYYY-MM-DD>`. External contributor forks are exempt (and already wait for the maintainer).
BRANCH_RE = re.compile(r'^(?:bug|deps|feature|research|infra|docs)/\d+-[a-z0-9][a-z0-9-]*$'
                       r'|^deps/cargo-update-\d{4}-\d{2}-\d{2}$')
# How many of those paths a refusal names.
SHOWN_PATHS = 5
# GitHub's closing keywords (docs.github.com, "Linking a pull request to an issue").
KEYWORD = r'(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)'
# A keyword closing an issue, a colon allowed after it: `#N`, `owner/repo#N` or the issue's URL; its group the number.
CLOSES = re.compile(rf'\b{KEYWORD}(?::\s*|\s+)(?:(?:[\w.-]+/[\w.-]+)?#|https://github\.com/[\w.-]+/[\w.-]+/issues/)'
                    r'(\d+)\b', re.IGNORECASE)
# A line meant to close: it begins with a keyword, a list's mark allowed before it.
CLOSING_LINE = re.compile(rf'\s*(?:[-*]\s+)?{KEYWORD}\b', re.IGNORECASE)
# How much of a line a refusal quotes.
SHOWN_LINE = 120
# The line under which `git commit --verbose` puts the diff, which is no part of the message.
SCISSORS = '# ------------------------ >8 ------------------------'
# What mends a reference in passing, wherever it is found.
MEND = ('Where it is meant, write `Closes #N` on a line of its own; else reword the sentence so that no keyword '
        'stands before the number.')


class GitHub:
    """What the guard reads of a pull request of `repo` (`owner/name`) through `gh`, and the label it puts on."""

    def __init__(self, repo):
        self.repo = repo

    def run(self, *args):
        result = subprocess.run(['gh', *args], capture_output=True, text=True, encoding='utf-8', errors='replace')
        if result.returncode != 0:
            raise SystemExit(f'gh {" ".join(args)}: {result.stderr.strip()}')
        return result.stdout

    def lines(self, path, jq):
        """The values that `jq` gives of every page of `path`, each printed as JSON on a line of its own."""
        return [json.loads(line) for line in self.run('api', '--paginate', path, '--jq', jq).splitlines() if line]

    def labels(self, number):
        """The pull request's labels now: the event tells them as they were when it was made."""
        return set(self.lines(f'repos/{self.repo}/issues/{number}/labels', '.[] | .name | @json'))

    def files(self, number):
        """Each file the pull request touches as `(filename, previous_filename, patch)`."""
        return [tuple(item) for item in self.lines(
            f'repos/{self.repo}/pulls/{number}/files',
            '.[] | [.filename, (.previous_filename // ""), (.patch // "")] | @json')]

    def paths(self, number):
        """Every path the pull request touches, a renamed file's old one too."""
        out = []
        for filename, previous, _ in self.files(number):
            out.append(filename)
            if previous:
                out.append(previous)
        return out

    def messages(self, number):
        """The messages of the pull request's commits, of which the squash's message is made."""
        return self.lines(f'repos/{self.repo}/pulls/{number}/commits', '.[] | .commit.message | @json')

    def closing(self, number):
        """The numbers of this repository's issues that GitHub closes when the pull request merges, by its title and
        body."""
        found = json.loads(self.run('pr', 'view', str(number), '--repo', self.repo, '--json',
                                    'closingIssuesReferences'))
        return {ref['number'] for ref in found.get('closingIssuesReferences') or []
                if f"{ref['repository']['owner']['login']}/{ref['repository']['name']}".lower() == self.repo.lower()}

    def is_open_issue(self, number):
        """Whether `number` is an open issue, not a pull request; a number of neither is not."""
        result = subprocess.run(['gh', 'api', f'repos/{self.repo}/issues/{number}', '--jq',
                                 '(.state == "open") and (.pull_request == null)'],
                                capture_output=True, text=True, encoding='utf-8', errors='replace')
        if result.returncode != 0 and 'HTTP 404' not in result.stderr:
            raise SystemExit(f'gh api repos/{self.repo}/issues/{number}: {result.stderr.strip()}')
        return result.stdout.strip() == 'true'

    def label(self, number):
        self.run('api', '--method', 'POST', f'repos/{self.repo}/issues/{number}/labels', '-f', f'labels[]={LABEL}')


def in_passing(text):
    """(the number, its line) of each issue that `text` closes on a line that does not begin with a closing keyword."""
    return [(int(match.group(1)), line.strip()) for line in (text or '').splitlines() if not CLOSING_LINE.match(line)
            for match in CLOSES.finditer(line)]


def closed_in_passing(pr, github):
    """Why the merge would close an issue in passing, or None: the title's and the body's references that GitHub
    closes, and those of the commits' messages that name an open issue."""
    number = pr['number']
    closing = github.closing(number)
    found = [(issue, line, 'the pull request') for text in (pr.get('title'), pr.get('body'))
             for issue, line in in_passing(text) if issue in closing]
    found += [(issue, line, 'a commit\'s message') for text in github.messages(number)
              for issue, line in in_passing(text) if github.is_open_issue(issue)]
    if not found:
        return None
    named = '; '.join(f'{where} closes #{issue} in "{line[:SHOWN_LINE]}"' for issue, line, where in found)
    return (f'pull request #{number} would close an issue in passing: {named}. GitHub closes an issue for a closing '
            f'keyword before its number anywhere in the title, the body or the squash\'s message. {MEND} The title '
            f'and the body are edited (`gh pr edit {number} --body-file ...`); a commit\'s message is reworded by '
            'writing the branch again, which the Git hook commit-msg spares by refusing such a message as it is '
            'written.')


def message(text):
    """Why a commit's message is refused as it is written, or None: each reference it closes in passing, read with
    no look at GitHub, so whatever the number names."""
    found = in_passing(text.split(SCISSORS, 1)[0])
    if not found:
        return None
    named = '; '.join(f'#{issue} in "{line[:SHOWN_LINE]}"' for issue, line in found)
    return (f'the commit\'s message would close an issue in passing: {named}. The squash\'s message is made of the '
            f'branch\'s commit messages, and GitHub closes an issue for a closing keyword before its number anywhere '
            f'in it (#4016). {MEND}')


def matches(path, patterns):
    return any(path.startswith(p) if p.endswith('/') else path == p for p in patterns)


def waiting(paths):
    """Of a pull request's paths, those that wait for the maintainer: the decisions' README and the guards do, a
    decision, AGENTS.md and a skill do not."""
    return [path for path in paths if matches(path, MAINTAINER_PATHS)]


def shown(paths):
    """The paths, as a refusal names them."""
    named = [f'`{path}`' for path in paths]
    return ', '.join(named[:SHOWN_PATHS] + ([f'{len(named) - SHOWN_PATHS} more'] if len(named) > SHOWN_PATHS else []))


def grounds(pr, owner, paths):
    """Why the pull request waits for the maintainer whatever its labels: its author, the paths it touches."""
    author, found = pr['user']['login'], []
    if author.lower() != owner.lower() and author not in TRUSTED:
        found.append(f'it was opened by {author}, not by the maintainer')
    waits = waiting(paths)
    if waits:
        found.append('it changes ' + shown(waits))
    return found


def lockfiles(pr, paths, labels):
    """Why a lockfile edit is refused, or None: `Cargo.lock` and `uv.lock` may change only on a pull request carrying
    the `deps` label (AGENTS.md, "Work order"; #5874)."""
    touched = sorted({path for path in paths if path in LOCKFILES})
    if not touched or DEPS_LABEL in labels:
        return None
    return (f'pull request #{pr["number"]} changes {shown(touched)} without the `{DEPS_LABEL}` label. Leave '
            '`Cargo.lock` and `uv.lock` alone unless the task is about dependencies (AGENTS.md, "Work order"): '
            f'revert the lockfile edit, or add the `{DEPS_LABEL}` label if a dependency update is intended.')


def branch_name(pr, repo):
    """Why a repository branch's name is refused, or None: `<type>/<N>-<slug>` or `deps/cargo-update-<YYYY-MM-DD>`.
    External contributor forks are skipped."""
    head = pr.get('head') or {}
    ref = head.get('ref')
    if not ref:
        return None
    head_repo = (head.get('repo') or {}).get('full_name')
    if head_repo and head_repo.lower() != repo.lower():
        return None
    if BRANCH_RE.fullmatch(ref):
        return None
    return (f'pull request #{pr["number"]} uses branch `{ref}`, which does not match `<type>/<N>-<slug>` '
            '(with `<type>` one of bug, deps, feature, research, infra, docs) or `deps/cargo-update-<YYYY-MM-DD>` '
            '(AGENTS.md, "Issues and pull requests"; docs/03 §3.6).')


def is_asset_format_prod_path(path):
    """Whether `path` is production Rust code in `opensacred-convert` or `opensacred-data`."""
    if not path.endswith('.rs') or not any(path.startswith(prefix) for prefix in ASSET_FORMAT_PREFIXES):
        return False
    if path in ASSET_FORMAT_TEST_FILES or path.endswith('/tests.rs') or '/tests/' in path:
        return False
    return True


def asset_format_bumped(files):
    """Whether the diff of `ASSET_FORMAT_FILE` raises (or introduces) `ASSET_FORMAT_VERSION`."""
    for filename, _, patch in files:
        if filename != ASSET_FORMAT_FILE or not patch:
            continue
        added = ASSET_FORMAT_VERSION_ADDED.search(patch)
        if not added:
            return False
        new_value = int(added.group(1).replace('_', ''))
        removed = ASSET_FORMAT_VERSION_REMOVED.search(patch)
        if not removed:
            return new_value >= 1
        old_value = int(removed.group(1).replace('_', ''))
        return new_value > old_value
    return False


def asset_format(pr, files):
    """Why an asset-format check fails, or None: a pull request touching production code in
    `crates/opensacred-convert/src/` or `crates/opensacred-data/src/` must either bump
    `ASSET_FORMAT_VERSION` in `crates/opensacred-data/src/converted.rs` or declare
    `Asset-format: unchanged (<reason>)` in its description (#7071)."""
    touched = sorted({
        path
        for filename, previous, _ in files
        for path in (filename, previous)
        if path and is_asset_format_prod_path(path)
    })
    if not touched or asset_format_bumped(files):
        return None
    body = pr.get('body') or ''
    if any(match.group(1).strip() for match in ASSET_FORMAT_UNCHANGED.finditer(body)):
        return None
    return (f'pull request #{pr["number"]} changes {shown(touched)} without bumping '
            f'`ASSET_FORMAT_VERSION` in `{ASSET_FORMAT_FILE}` or declaring '
            '`Asset-format: unchanged (<reason>)` in the pull request description (#7071). '
            'If existing converted `assets/` must be rebuilt on update, bump `ASSET_FORMAT_VERSION` '
            '(and run `UPDATE_ASSET_LAYOUT=1 cargo nextest run -p opensacred-data -E \'test(/layouts::/)\'` '
            'if schemas changed); otherwise add a line `Asset-format: unchanged (<reason>)` to the '
            'pull request body explaining why existing `assets/` remain compatible.')


def judge(event, github):
    """Why the event's pull request does not merge, a line a reason, none when nothing holds it. The label is put on
    a pull request that has grounds to wait and lacks it, but in the run that its removal by the repository's owner
    started: that removal is the maintainer's word to merge."""
    pr = event['pull_request']
    if pr.get('state') != 'open':
        return []
    number, owner = pr['number'], event['repository']['owner']['login']
    repo = event['repository']['full_name']
    labels = github.labels(number)
    files = github.files(number)
    paths = [path for filename, previous, _ in files for path in (filename, previous) if path]
    found = grounds(pr, owner, paths)
    removed = (event.get('action') == 'unlabeled' and (event.get('label') or {}).get('name') == LABEL
               and (event.get('sender') or {}).get('login', '').lower() == owner.lower())
    put = bool(found) and LABEL not in labels and not removed
    if put:
        github.label(number)
    reasons = []
    if put or LABEL in labels:
        why = f': {"; ".join(found)}' if found else ''
        put_on = f' The guard put the label `{LABEL}` on it.' if put else ''
        reasons.append(f'pull request #{number} waits for the maintainer{why}.{put_on} It is labeled `{LABEL}`: the '
                       'maintainer merges it by taking the label off, and nobody else takes it off.')
    passing = closed_in_passing(pr, github)
    if passing:
        reasons.append(passing)
    locks = lockfiles(pr, paths, labels)
    if locks:
        reasons.append(locks)
    branch = branch_name(pr, repo)
    if branch:
        reasons.append(branch)
    format_reason = asset_format(pr, files)
    if format_reason:
        reasons.append(format_reason)
    return reasons


def main():
    if sys.argv[1:2] == ['message']:
        with open(sys.argv[2], encoding='utf-8', errors='replace') as f:
            sys.exit(message(f.read()))
    with open(os.environ['GITHUB_EVENT_PATH'], encoding='utf-8') as f:
        event = json.load(f)
    reasons = judge(event, GitHub(event['repository']['full_name']))
    told = '\n\n'.join(reasons) or 'Nothing holds the pull request.'
    print(told)
    summary = os.environ.get('GITHUB_STEP_SUMMARY')
    if summary:
        with open(summary, 'a', encoding='utf-8', newline='') as f:
            f.write(told + '\n')
    sys.exit(1 if reasons else 0)


if __name__ == '__main__':
    main()
