#!/usr/bin/env python3
"""The diff whose lines cargo-mutants' `--in-diff` tests (#5070): Git's diff of the arguments in the
crates whose mutants are tested, its added lines that Git finds moved unchanged from elsewhere in
them made context lines, so that code a change only moves is not tested again (docs/03 §3.4). The
Mutants workflow and `AGENTS.md`'s step 5 of "Before finishing a task" run it.

Example
  uv run --no-project python -I tools/mutants/in_diff.py origin/main --out branch.diff
  uv run --no-project python -I tools/mutants/in_diff.py HEAD^1 HEAD --out pull-request.diff

The arguments are `git diff`'s revisions. Git's moved blocks are those of `--color-moved=blocks`:
at least 20 alphanumeric characters a block, across files, with the whitespace unchanged; code moved
in from another crate, whose mutants were never tested, stays added. Where the coloured diff does
not read back into the plain one, the plain one is written whole, every added line tested.
Dependencies: standard library.
"""
import argparse, re, subprocess, sys
from pathlib import Path

ESCAPE = re.compile(r'\x1b\[[0-9;]*m')
HUNK = re.compile(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@(.*)')

# The colour of an added line that Git found moved, and Git's settings that make it alone that colour
# and keep the rest of the diff as `git diff` writes it plain, whatever the user's configuration.
MOVED = '\x1b[36m'
COLOURS = {
    'new': 'green',
    'old': 'red',
    'newMoved': 'cyan',
    'newMovedAlternative': 'cyan',
    'newMovedDimmed': 'cyan',
    'newMovedAlternativeDimmed': 'cyan',
    'oldMoved': 'magenta',
    'oldMovedAlternative': 'magenta',
    'oldMovedDimmed': 'magenta',
    'oldMovedAlternativeDimmed': 'magenta',
    'context': 'normal',
    'meta': 'normal',
    'frag': 'normal',
    'func': 'normal',
    'commit': 'normal',
    'whitespace': 'normal',
}
# The crates whose mutants the Mutants workflow tests, the diff's paths.
CRATES = ['crates/opensacred-rules', 'crates/opensacred-data', 'crates/opensacred-formats']
OPTIONS = ['--no-ext-diff', '--no-relative', '--src-prefix=a/', '--dst-prefix=b/', '--no-color-moved-ws']


def git_diff(revisions, cwd=None, coloured=False, paths=CRATES):
    """`git diff` of `revisions` in `cwd` over `paths`, plain or with its moved blocks coloured."""
    settings = [f'color.diff.{slot}={colour}' for slot, colour in COLOURS.items()] if coloured else []
    command = ['git'] + [arg for setting in settings for arg in ('-c', setting)] + ['diff'] + OPTIONS
    command += ['--color=always', '--color-moved=blocks'] if coloured else ['--no-color']
    result = subprocess.run(command + list(revisions) + ['--'] + list(paths), cwd=cwd, capture_output=True, check=True)
    return result.stdout.decode('utf-8')


def unmoved(coloured):
    """The plain diff of the coloured one, its moved added lines context and its hunks' old ranges
    counted again, and the number of lines so made context."""
    out, hunk = [], []
    header, made, shift, total = None, 0, 0, 0

    def flush():
        nonlocal hunk, header, made, shift
        if header is None:
            return
        m = HUNK.fullmatch(header)
        if not m:
            raise ValueError(f'a hunk header unread: {header!r}')
        start, count = int(m[1]), int(m[2] if m[2] is not None else 1)
        old = sum(1 for line in hunk if line[:1] in (' ', '-'))
        # An empty range names the line before it; one no longer empty starts a line on.
        if count == 0 and old > 0:
            start += 1
        new = f'+{m[3]},{m[4]}' if m[4] is not None else f'+{m[3]}'
        out.append(f'@@ -{start + shift},{old} {new} @@{m[5]}')
        out.extend(hunk)
        shift += made
        hunk, header, made = [], None, 0

    for raw in coloured.split('\n'):
        line = ESCAPE.sub('', raw)
        if header is not None and line[:1] in ('+', '-', ' ', '\\'):
            if line.startswith('+') and raw.startswith(MOVED):
                hunk.append(' ' + line[1:])
                made += 1
                total += 1
            else:
                hunk.append(line)
            continue
        flush()
        if line.startswith('diff --git '):
            shift = 0
        if line.startswith('@@ '):
            header = line
        else:
            out.append(line)
    flush()
    return '\n'.join(out), total


def in_diff(revisions, cwd=None, paths=CRATES):
    """The diff for `--in-diff` of `revisions` over `paths`, and the number of moved lines made
    context; the plain diff whole where the coloured one does not read back into it."""
    plain = git_diff(revisions, cwd, paths=paths)
    coloured = git_diff(revisions, cwd, coloured=True, paths=paths)
    if ESCAPE.sub('', coloured) != plain:
        print('in_diff: the coloured diff differs from the plain one: every added line kept', file=sys.stderr)
        return plain, 0
    return unmoved(coloured)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('revisions', nargs='+', help="git diff's revisions: a base, or a base and a head")
    parser.add_argument('--out', type=Path, help='the file to write; standard output without it')
    args = parser.parse_args()
    diff, moved = in_diff(args.revisions)
    data = diff.encode('utf-8')
    if args.out:
        args.out.write_bytes(data)
    else:
        sys.stdout.buffer.write(data)
    print(f'in_diff: {moved} moved lines made context', file=sys.stderr)


if __name__ == '__main__':
    main()
