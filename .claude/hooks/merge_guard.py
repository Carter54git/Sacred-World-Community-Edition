#!/usr/bin/env python3
"""Claude Code hook: Claude merges only the pull requests that do not wait for the maintainer (.claude/settings.json;
CLAUDE.md, "Issues and pull requests"; docs/03-toolchain.md, §3.6).

PreToolUse on Bash|PowerShell: a command that runs `gh pr merge` is refused when its pull request is labeled
`needs-maintainer`, touches a path of MAINTAINER_PATHS (the guardrails: this hook among them), or was opened by someone
other than the repository's owner; `--admin` is refused on any merge (`--disable-auto`, which merges nothing, passes
first). Whether a decision, CLAUDE.md or a skill waits (a decision whose harm to the play cannot be ruled out at a
glance or that carries legal consequences, a change to the rules rather than a description) the hook cannot judge:
Claude labels such a pull request `needs-maintainer`, and the label stops it. A pull request that cannot be looked up
is refused too. Other commands pass untouched. Merges through other routes (`gh api`, the web interface) are not seen;
they are left to the rules in CLAUDE.md.

A merge is refused too when it would close an issue in passing (#4016): GitHub closes an issue for a closing keyword
before its number anywhere in the pull request's title or body, or in the squash's message, which here is the branch's
commit messages unless the merge gives its own body, and not only in a line that begins `Closes #N`; PR #3176's "(closed:
#3164 filed twice by a retry)" closed #3164 unfixed. Such a reference on a line that does not begin with a closing
keyword stops the merge, naming the issue and its line: the body's by GitHub's own closing references, the commits'
where they name an open issue.

Example (the hook input is JSON on stdin)
  echo '{"tool_input": {"command": "gh pr merge 7 --squash --auto"}}' \
    | uv run --no-project python -I .claude/hooks/merge_guard.py

Dependencies: standard library, gh.
"""
import json, re, shlex, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LABEL = 'needs-maintainer'
# The decisions, a row each of a subsystem's table (docs/decisions/README.md); one is taken without the maintainer,
# unless its harm to the play cannot be ruled out at a glance or it carries legal consequences: Claude judges which.
DECISIONS = 'docs/decisions/'
# What a pull request changes here always waits for the maintainer: the guardrails (the hooks, this one among them,
# and the settings that run them), CI and the repository's GitHub files, the allowed licenses, the decision log's own
# rules, the screenshot references. A path ending in '/' is a directory.
MAINTAINER_PATHS = ('.claude/hooks/', '.claude/settings.json', '.claude/settings.local.json', '.github/', 'deny.toml',
                    DECISIONS + 'README.md', 'crates/opensacred-game/tests/screenshots/')
# How many of those paths a refusal names.
SHOWN_PATHS = 5
# `gh pr merge` options that take a value; the first other word is the pull request (a number, URL or branch).
VALUE_OPTIONS = {'-A', '--author-email', '-b', '--body', '-F', '--body-file', '--match-head-commit', '-R', '--repo',
                 '-t', '--subject'}
# `gh pr merge` where a command starts, so that a commit message or a search that mentions it passes.
MERGE = re.compile(r'(?:^|[;&|(\n]|\$\()\s*gh(?:\.exe)?\s+pr\s+merge\b([^;&|)\n]*)')
# GitHub's closing keywords (docs.github.com, "Linking a pull request to an issue").
KEYWORD = r'(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)'
# A keyword closing an issue, a colon allowed after it: `#N`, `owner/repo#N` or the issue's URL; its group the number.
CLOSES = re.compile(rf'\b{KEYWORD}(?::\s*|\s+)(?:(?:[\w.-]+/[\w.-]+)?#|https://github\.com/[\w.-]+/[\w.-]+/issues/)'
                    r'(\d+)\b', re.IGNORECASE)
# A line meant to close: it begins with a keyword, a list's mark allowed before it.
CLOSING_LINE = re.compile(rf'\s*(?:[-*]\s+)?{KEYWORD}\b', re.IGNORECASE)
# How much of a line a refusal quotes.
SHOWN_LINE = 120


def merges(command):
    """The argument lists of every `gh pr merge` in a shell command."""
    for match in MERGE.finditer(command):
        try:
            yield shlex.split(match.group(1))
        except ValueError:  # unbalanced quotes: let the shell report it, but still look at the words
            yield match.group(1).split()


def target(args):
    """(the pull request or None for the current branch's, `--repo` or None, `--admin` given, `--disable-auto`
    given, the squash's body: its text for `--body`, '' for `--body-file`, whose file the hook does not read, None
    when the merge gives none)."""
    selector = repo = body = None
    admin = disable = False
    i = 0
    while i < len(args):
        arg = args[i]
        name = arg.split('=', 1)[0]
        if name in VALUE_OPTIONS:
            value = arg.split('=', 1)[1] if '=' in arg else (args[i + 1] if i + 1 < len(args) else None)
            if name in ('-R', '--repo'):
                repo = value
            elif name in ('-b', '--body'):
                body = value or ''
            elif name in ('-F', '--body-file'):
                body = ''
            i += 1 if '=' in arg else 2
            continue
        if arg == '--admin':
            admin = True
        elif arg == '--disable-auto':
            disable = True
        elif not arg.startswith('-') and selector is None:
            selector = arg
        i += 1
    return selector, repo, admin, disable, body


def in_passing(text):
    """(the number, its line) of each issue that `text` closes on a line that does not begin with a closing keyword."""
    return [(int(match.group(1)), line.strip()) for line in (text or '').splitlines() if not CLOSING_LINE.match(line)
            for match in CLOSES.finditer(line)]


def is_open_issue(number, repo):
    """Whether `number` is an open issue (not a pull request) of `repo` (`owner/name`); a failed look-up counts as one,
    so that the session reads its line."""
    result = subprocess.run(['gh', 'api', f'repos/{repo}/issues/{number}', '--jq',
                             '(.state == "open") and (.pull_request == null)'],
                            cwd=ROOT, capture_output=True, text=True, encoding='utf-8', errors='replace')
    return result.returncode != 0 or result.stdout.strip() == 'true'


def closed_in_passing(pr, body, repo):
    """Why the merge would close an issue in passing, or None: the title's and the body's references that GitHub
    closes (`closingIssuesReferences`), and the squash's message's, the commits' unless the merge gives `body`."""
    closing = {ref['number'] for ref in pr.get('closingIssuesReferences') or []
               if f"{ref['repository']['owner']['login']}/{ref['repository']['name']}".lower() == repo.lower()}
    found = [(number, line, 'the pull request') for text in (pr.get('title'), pr.get('body'))
             for number, line in in_passing(text) if number in closing]
    messages = ([f"{commit.get('messageHeadline', '')}\n{commit.get('messageBody', '')}"
                 for commit in pr.get('commits') or []] if body is None else [body])
    found += [(number, line, 'the squash\'s message') for text in messages for number, line in in_passing(text)
              if is_open_issue(number, repo)]
    if not found:
        return None
    named = '; '.join(f'{where} closes #{number} in "{line[:SHOWN_LINE]}"' for number, line, where in found)
    return (f'pull request #{pr["number"]} would close an issue in passing: {named}. GitHub closes an issue for a '
            'closing keyword before its number anywhere in the title, the body or the squash\'s message. Where it is '
            'meant, write `Closes #N` on a line of its own; else reword the sentence so that no keyword stands before '
            f'the number (`gh pr edit {pr["number"]} --body-file ...`, or the merge\'s own `--body-file` for the '
            'commits\' messages).')


def matches(path, patterns):
    return any(path.startswith(p) if p.endswith('/') else path == p for p in patterns)


def waiting(paths):
    """Of a pull request's paths, those that wait for the maintainer: the decisions' README and the hooks do, a
    decision, CLAUDE.md and a skill do not."""
    return [path for path in paths if matches(path, MAINTAINER_PATHS)]


def shown(paths):
    """The paths, as a refusal names them."""
    named = [f'`{path}`' for path in paths]
    return ', '.join(named[:SHOWN_PATHS] + ([f'{len(named) - SHOWN_PATHS} more'] if len(named) > SHOWN_PATHS else []))


def refusal(args):
    """Why this merge waits for the maintainer, or None."""
    selector, repo, admin, disable, body = target(args)
    if disable:
        return None  # turning auto-merge off merges nothing
    if admin:
        return '`--admin` bypasses the ruleset on main, which has no bypass by design.'
    command = ['gh', 'pr', 'view', *([selector] if selector else []), *(['--repo', repo] if repo else []),
               '--json', 'number,url,author,labels,files,title,body,commits,closingIssuesReferences']
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if result.returncode != 0:
        return f'could not look up the pull request (`{" ".join(command)}`): {result.stderr.strip()}'
    try:
        pr = json.loads(result.stdout)
        owner, name = pr['url'].split('/')[3:5]
        labels = {label['name'] for label in pr['labels']}
        author = pr['author']['login']
        paths = [file['path'] for file in pr['files']]
        passing = closed_in_passing(pr, body, f'{owner}/{name}')
    except (ValueError, KeyError, IndexError, TypeError) as error:
        return f'could not read `gh pr view` output: {error!r}'
    waits = waiting(paths)
    reasons = []
    if LABEL in labels:
        reasons.append(f'it is labeled `{LABEL}`')
    if author.lower() != owner.lower():
        reasons.append(f'it was opened by {author}, not by the maintainer')
    if waits:
        reasons.append('it changes ' + shown(waits))
    if not reasons:
        return passing
    label = '' if LABEL in labels else f'Label it `{LABEL}` (`gh pr edit {pr["number"]} --add-label {LABEL}`), '
    maintainers = (f'pull request #{pr["number"]} waits for the maintainer: {"; ".join(reasons)}. {label}'
                   f'{"tell" if label else "Tell"} the maintainer, and leave the merge to them.')
    return f'{passing} Besides, {maintainers}' if passing else maintainers


def main():
    raw = sys.stdin.read()
    event = json.loads(raw) if raw.strip() else {}
    command = str(event.get('tool_input', {}).get('command', ''))
    for args in merges(command):
        reason = refusal(args)
        if reason:
            print(json.dumps({'hookSpecificOutput': {'hookEventName': 'PreToolUse', 'permissionDecision': 'deny',
                                                     'permissionDecisionReason': 'The merge guard refused: ' + reason}}))
            return


if __name__ == '__main__':
    main()
