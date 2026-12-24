#!/usr/bin/env python3
"""Tell a session that the rules changed on `main` since its checkout took them (#1400), or that CI is red there
(#5155; AGENTS.md, "Work order"; docs/03-toolchain.md, §3.4).

A session reads AGENTS.md as it starts, from its checkout, and one that runs for hours does not see a rule merged
meanwhile. `claim.py` and `issues.py` print `told` as a session takes an issue or reads the queue, after their fetch:
the diff of each file of WATCHED between the commit where the checkout's branch left `origin/main` (so that the
branch's own changes are not taken for main's) and `origin/main` now, or, when the diff is long, the command that
shows it; and the last finished run of the workflow CI on `main`, read through gh, when it failed. Nothing is
remembered: a checkout behind `main` is told at each run, until the session works in one that holds the new text. A
directory with no `origin/main`, or a gh that fails, tells nothing.

Example
  uv run python -I tools/stack/rules.py   # fetches origin/main first

Expected output: the diffs and the red run, or nothing. Dependencies: standard library, `git` 2.40+ and the GitHub
CLI `gh`.
"""
import json, subprocess, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from stack import MAIN, REMOTE, ROOT, Git  # noqa: E402

# The files that hold the rules a session follows: AGENTS.md, read as it starts, the process's mechanism
# (docs/03 §3.1), its commands (the skill pr) and the decisions' rows' rules.
WATCHED = ('AGENTS.md', 'docs/03-toolchain.md', '.agents/skills/pr/SKILL.md', 'docs/decisions/README.md')
# A diff longer than this, in characters, is named by the command that shows it instead.
LONGEST = 6000
# The workflow whose last finished run on main tells whether main is red.
CI = 'ci.yml'
# The conclusions of a finished run that make main red; one cancelled or skipped tells nothing either way.
RED = ('failure', 'timed_out', 'startup_failure')
UNTOLD = ('cancelled', 'skipped', 'neutral', 'stale')


def changed(git):
    """What changed in the watched files on origin/main since the checkout's branch left it: a diff a file, a long
    one named by its command; none when nothing did or git cannot tell."""
    main = f'{REMOTE}/{MAIN}'
    base = git.run('merge-base', 'HEAD', main, check=False).stdout.strip()
    if not base:
        return []
    changes = []
    for path in WATCHED:
        diff = git.run('diff', base, main, '--', path, check=False).stdout
        if not diff:
            continue
        if len(diff) <= LONGEST:
            changes.append(f'```diff\n{diff}```')
        else:
            lines = sum(1 for line in diff.splitlines() if line[:1] in '+-' and line[:3] not in ('+++', '---'))
            changes.append(f'{path}: {lines} lines changed; read them with `git diff {base[:10]} {main} -- {path}`.')
    return changes


def last_run(runs):
    """The newest of gh's runs, newest first, that tells whether main is red, as (commit, conclusion, url)."""
    for run in runs if isinstance(runs, list) else []:
        if isinstance(run, dict) and run.get('conclusion') and run['conclusion'] not in UNTOLD:
            return str(run.get('headSha') or ''), str(run['conclusion']), str(run.get('url') or '')
    return None


def main_ci(root, timeout=20):
    """The last finished run of CI on main, as `last_run` gives it, or None when gh cannot tell."""
    try:
        done = subprocess.run(['gh', 'run', 'list', '--workflow', CI, '--branch', MAIN, '--event', 'push',
                               '--status', 'completed', '--limit', '5', '--json', 'headSha,conclusion,url'],
                              cwd=root, capture_output=True, timeout=timeout)
    except (OSError, subprocess.TimeoutExpired):
        return None
    if done.returncode != 0:
        return None
    try:
        return last_run(json.loads(done.stdout))
    except ValueError:
        return None


def red(run):
    """What to tell of main's CI: its failed run, else None."""
    if run is None or run[1] not in RED:
        return None
    commit, conclusion, url = run
    return (f'CI is red on main (#5155): its last finished run, at {commit[:8]}, ended in {conclusion}: {url}. '
            'A broken build is Urgent: unless an open issue or pull request already mends it, file it and fix it '
            'before other work.')


def told(git, ci=main_ci):
    """What a session is told as it takes an issue or reads the queue, or None: main's red CI and the rules changed
    there. `origin/main` is as last fetched."""
    notices = [notice for notice in (red(ci(git.root)),) if notice]
    changes = changed(git)
    if changes:
        notices.append(f'The rules changed on {REMOTE}/{MAIN} since this checkout took them (#1400): follow the new '
                       'text from now on.\n\n' + '\n\n'.join(changes))
    return '\n\n'.join(notices) or None


def tell(git, ci=main_ci):
    """Prints `told`, a blank line before it, where there is any."""
    notices = told(git, ci)
    if notices:
        print(f'\n{notices}')


def main():
    git = Git(ROOT)
    git.run('fetch', '--quiet', REMOTE, MAIN, check=False)
    tell(git)


if __name__ == '__main__':
    main()
