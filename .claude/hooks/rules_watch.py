#!/usr/bin/env python3
"""Claude Code hook: a running session learns that the rules changed on `main` (#1400), or that CI is red there
(#5155; .claude/settings.json; docs/03-toolchain.md, §3.4).

A session reads CLAUDE.md as it starts, and one that runs for hours does not see a rule merged meanwhile.
SessionStart (`start`) records the text of each file of WATCHED as the session's branch took it from `main` (at the
merge base of HEAD and `origin/main`, so that the session's own changes on its branch are not taken for main's).
UserPromptSubmit (`prompt`) fetches `origin/main`, at most once in FETCH_EVERY seconds, and when a file there differs
from the text recorded, adds its diff to the session's context (or, when it is long, the command that shows it) and
records the new text. A directory that is not a repository with `origin/main`, or a git that fails, adds nothing.
At the first prompt and then at most once in FETCH_EVERY seconds it also reads, through gh, the last finished run of
the workflow CI on `main`; when that run failed, it tells the session once per failing commit. A gh that fails adds
nothing.

Example (the hook input is JSON on stdin)
  echo '{"session_id": "s1", "cwd": "."}' | uv run --no-project python -I .claude/hooks/rules_watch.py start
  echo '{"session_id": "s1", "cwd": "."}' | uv run --no-project python -I .claude/hooks/rules_watch.py prompt

Dependencies: standard library, git, gh.
"""
import difflib, json, os, re, subprocess, sys, tempfile, time

# The files that hold the rules a session follows: CLAUDE.md, loaded as it starts, the process's mechanism
# (docs/03 §3.1), its commands (the skill pr) and the decisions' rows' rules.
WATCHED = ('CLAUDE.md', 'docs/03-toolchain.md', '.claude/skills/pr/SKILL.md', 'docs/decisions/README.md')
# What each session read, a file by its id.
STATE = os.path.join(os.environ.get('LOCALAPPDATA') or tempfile.gettempdir(), 'OpenSacred', 'rules-read')
# A fetch at most this often, in seconds, so that a prompt waits for the network rarely.
FETCH_EVERY = 300
# A diff longer than this, in characters, is named by the command that shows it instead.
LONGEST = 6000
SESSION = re.compile(r'[A-Za-z0-9-]+')
MAIN = 'origin/main'
# The workflow whose last finished run on main tells whether main is red.
CI = 'ci.yml'
# The conclusions of a finished run that make main red; one cancelled or skipped tells nothing either way.
RED = ('failure', 'timed_out', 'startup_failure')
UNTOLD = ('cancelled', 'skipped', 'neutral', 'stale')


def git(cwd, *args, timeout=20):
    """git's output in `cwd` as text, or None when it fails."""
    try:
        done = subprocess.run(['git', '-C', cwd, *args], capture_output=True, timeout=timeout)
    except (OSError, subprocess.TimeoutExpired):
        return None
    return done.stdout.decode('utf-8', errors='replace') if done.returncode == 0 else None


def last_run(runs):
    """The newest of gh's runs, newest first, that tells whether main is red, as (commit, conclusion, url)."""
    for run in runs if isinstance(runs, list) else []:
        if isinstance(run, dict) and run.get('conclusion') and run['conclusion'] not in UNTOLD:
            return str(run.get('headSha') or ''), str(run['conclusion']), str(run.get('url') or '')
    return None


def main_ci(cwd, timeout=10):
    """The last finished run of CI on main, as `last_run` gives it, or None when gh cannot tell."""
    try:
        done = subprocess.run(['gh', 'run', 'list', '--workflow', CI, '--branch', 'main', '--event', 'push',
                               '--status', 'completed', '--limit', '5', '--json', 'headSha,conclusion,url'],
                              cwd=cwd, capture_output=True, timeout=timeout)
    except (OSError, subprocess.TimeoutExpired):
        return None
    if done.returncode != 0:
        return None
    try:
        return last_run(json.loads(done.stdout))
    except ValueError:
        return None


def red(record, run):
    """What to tell of main's CI: its failed run, once per commit, else None; `record` keeps the commit told."""
    if run is None:
        return None
    commit, conclusion, url = run
    if conclusion not in RED:
        record.pop('red', None)
        return None
    if record.get('red') == commit:
        return None
    record['red'] = commit
    return (f'CI is red on main (#5155): its last finished run, at {commit[:8]}, ended in {conclusion}: {url}. '
            'A broken build is Urgent: unless an open issue or pull request already mends it, file it and fix it '
            'before other work.')


def texts(cwd, commit):
    """The text of each watched file at `commit`, those it has."""
    found = {}
    for path in WATCHED:
        text = git(cwd, 'show', f'{commit}:{path}')
        if text is not None:
            found[path] = text
    return found


def state_path(state, session):
    return os.path.join(state, f'{session}.json')


def save(state, session, record):
    os.makedirs(state, exist_ok=True)
    with open(state_path(state, session), 'w', encoding='utf-8', newline='') as f:
        json.dump(record, f)


def load(state, session):
    try:
        with open(state_path(state, session), encoding='utf-8') as f:
            record = json.load(f)
    except (OSError, ValueError):
        return None
    return record if isinstance(record, dict) and isinstance(record.get('files'), dict) else None


def start(event, state=STATE, now=time.time):
    """Record what the session read: the watched files at the merge base of HEAD and origin/main."""
    session, cwd = event.get('session_id') or '', event.get('cwd') or os.getcwd()
    if not SESSION.fullmatch(session):
        return None
    base = git(cwd, 'merge-base', 'HEAD', MAIN)
    base = base.strip() if base else None
    save(state, session, {'commit': base, 'files': texts(cwd, base) if base else {}, 'fetched': now()})
    return None


def prompt(event, state=STATE, now=time.time, fetch_every=FETCH_EVERY, ci=main_ci):
    """The context to add when a watched file changed on origin/main since the session read it, or when CI is red
    there, else None."""
    session, cwd = event.get('session_id') or '', event.get('cwd') or os.getcwd()
    if not SESSION.fullmatch(session):
        return None
    record = load(state, session)
    if record is None:
        # A session that started before this hook: its branch's main is taken for what it read.
        start(event, state, now)
        return None
    alarm, checked = None, record.get('checked')
    # Read at the session's first prompt, then at most once in the interval.
    if checked is None or now() - float(checked) >= fetch_every:
        alarm = red(record, ci(cwd))
        record['checked'] = now()
    if now() - float(record.get('fetched') or 0) >= fetch_every:
        git(cwd, 'fetch', '--quiet', 'origin', 'main')
        record['fetched'] = now()
    main = git(cwd, 'rev-parse', MAIN)
    if main is None:
        save(state, session, record)
        return alarm
    main = main.strip()
    read_at, changes = record.get('commit'), []
    for path, theirs in texts(cwd, main).items():
        ours = record['files'].get(path)
        record['files'][path] = theirs
        if ours is None or ours == theirs:
            continue
        diff = ''.join(difflib.unified_diff(ours.splitlines(keepends=True), theirs.splitlines(keepends=True),
                                            f'{path} (as read)', f'{path} ({MAIN})'))
        if len(diff) <= LONGEST:
            changes.append(f'```diff\n{diff}```')
        else:
            lines = sum(1 for line in diff.splitlines() if line[:1] in '+-') - 2
            command = f'git diff {read_at} {MAIN} -- {path}' if read_at else f'git show {MAIN}:{path}'
            changes.append(f'{path}: {lines} lines changed; read them with `{command}`.')
    record['commit'] = main
    save(state, session, record)
    told = [alarm] if alarm else []
    if changes:
        told.append('The rules changed on origin/main since this session read them (#1400): follow the new text '
                    'from now on.\n\n' + '\n\n'.join(changes))
    return '\n\n'.join(told) or None


def main():
    what = sys.argv[1] if len(sys.argv) > 1 else ''
    try:
        event = json.load(sys.stdin)
    except ValueError:
        return
    if what == 'start':
        start(event)
    elif what == 'prompt':
        context = prompt(event)
        if context:
            json.dump({'hookSpecificOutput': {'hookEventName': 'UserPromptSubmit', 'additionalContext': context}},
                      sys.stdout)


if __name__ == '__main__':
    main()
