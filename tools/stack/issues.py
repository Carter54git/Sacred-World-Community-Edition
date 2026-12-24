#!/usr/bin/env python3
"""Print the queue of work, or set an issue's priority (#4463, #5064; AGENTS.md, "Work order"; docs/03 §3.6).

The queue is the open issues of the sessions' account and of the daily update's app (`claim.TRUSTED`), in the order
that `order` gives: the earliest open milestone (an issue without one counts in it), then the issue field Priority
(`PRIORITIES`, `DEFAULT` where none is set yet), then the issue type by `TYPES` (Deps, Infra, Docs, Research, Bug,
Feature), then the number. An issue that a session holds (`claim.holders`: assigned, a branch `*/<N>-*`, an open pull request
that closes it), that waits for the maintainer's decision (the label `needs-maintainer`) or that an open issue blocks (GitHub's "blocked by") is left out, and listed with why under `--all`.
`set` writes an issue's priority, which `gh` cannot; `default` writes `DEFAULT` on the open issues given, or on every
open issue, that have none, as the workflow Priority runs it on an issue opened. After the queue comes what `rules.py`
tells: the rules changed on `main` since the checkout took them, its CI red.

Example
  uv run python -I tools/stack/issues.py                 # the queue, the issue to take first on top
  uv run python -I tools/stack/issues.py --limit 10
  uv run python -I tools/stack/issues.py --all           # with the held and the blocked, and why
  uv run python -I tools/stack/issues.py set 4463 High   # Urgent, High, Medium or Low
  uv run python -I tools/stack/issues.py default 5064    # Medium on #5064 if it has no priority
  uv run python -I tools/stack/issues.py default         # Medium on every open issue that has none

Expected output: a Markdown table of the queue (place, number, milestone, priority, type, title), then the counts of
the issues left out. Dependencies: standard library, `git` 2.40+ and the GitHub CLI `gh`.
"""
import argparse, json, re, subprocess, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rules  # noqa: E402
from claim import ROOT, TRUSTED, GitHub, blockers, holders, login, of_issue  # noqa: E402
from stack import REMOTE, Git  # noqa: E402

# The levels of the issue field Priority, the most urgent first (AGENTS.md, "Work order"); an issue without one gets
# `DEFAULT` from the workflow Priority, and counts as it until then.
PRIORITIES = ('Urgent', 'High', 'Medium', 'Low')
DEFAULT = 'Medium'
# The issue types in the queue's order within a priority: what the rest of the work stands on first.
TYPES = ('Deps', 'Infra', 'Docs', 'Research', 'Bug', 'Feature')
FIELD = 'Priority'
REPOSITORY = '-F', 'owner={owner}', '-F', 'name={repo}'


def graphql(query, *variables):
    result = subprocess.run(['gh', 'api', 'graphql', *REPOSITORY, *variables, '-f', f'query={query}'], cwd=ROOT,
                            capture_output=True, text=True, encoding='utf-8', errors='replace')
    if result.returncode != 0:
        raise SystemExit(f'gh api graphql: {result.stderr.strip()}')
    return json.loads(result.stdout)['data']


def priorities():
    """The priority of each open issue: {number: level}, None where it has none."""
    found, cursor = {}, None
    query = '''query($owner: String!, $name: String!, $cursor: String) {
      repository(owner: $owner, name: $name) { issues(states: OPEN, first: 100, after: $cursor) {
        pageInfo { hasNextPage endCursor }
        nodes { number issueFieldValues(first: 10) { nodes { ... on IssueFieldSingleSelectValue {
          name field { ... on IssueFieldSingleSelect { name } } } } } } } } }'''
    while True:
        page = graphql(query, *(('-f', f'cursor={cursor}') if cursor else ()))['repository']['issues']
        for node in page['nodes']:
            found[node['number']] = None
            for value in node['issueFieldValues']['nodes']:
                if (value.get('field') or {}).get('name') == FIELD:
                    found[node['number']] = value['name']
        if not page['pageInfo']['hasNextPage']:
            return found
        cursor = page['pageInfo']['endCursor']


def set_priority(number, level):
    """Write the priority `level` on the issue `number`."""
    if level not in PRIORITIES:
        raise SystemExit(f"a priority is one of {', '.join(PRIORITIES)}, not {level!r}")
    data = graphql('''query($owner: String!, $name: String!, $number: Int!) {
      repository(owner: $owner, name: $name) { issue(number: $number) { id }
        issueFields(first: 20) { nodes { ... on IssueFieldSingleSelect { id name options { id name } } } } } }''',
                   '-F', f'number={number}')['repository']
    field = next((node for node in data['issueFields']['nodes'] if node.get('name') == FIELD), None)
    if field is None or data['issue'] is None:
        raise SystemExit(f'no field {FIELD} or no issue #{number} in the repository')
    option = next(option['id'] for option in field['options'] if option['name'] == level)
    graphql('''mutation($issue: ID!, $field: ID!, $option: ID!) { setIssueFieldValue(input: {issueId: $issue,
      issueFields: [{fieldId: $field, singleSelectOptionId: $option}]}) { clientMutationId } }''',
            '-f', f"issue={data['issue']['id']}", '-f', f"field={field['id']}", '-f', f'option={option}')
    print(f'#{number}: {level}')


def unset(levels, numbers=()):
    """The open issues of `levels` (`priorities`) that have no priority, of `numbers` where given, in order."""
    return sorted(number for number, level in levels.items() if level is None and (not numbers or number in numbers))


def default(numbers=()):
    """Writes `DEFAULT` on each open issue that has no priority, of `numbers` where given."""
    for number in unset(priorities(), numbers):
        set_priority(number, DEFAULT)


def milestone_order(milestones):
    """The open milestones' titles in their order: by the number after the title's `M`, else as made."""
    def key(milestone):
        found = re.match(r'M(\d+)\b', milestone['title'])
        return (int(found.group(1)) if found else sys.maxsize, milestone['number'])
    return [milestone['title'] for milestone in sorted(milestones, key=key)]


def place(issue, milestones):
    """The issue's place in the queue, as a sort key: its milestone (an unknown one or none counts as the earliest),
    its priority, its type and its number."""
    title = (issue.get('milestone') or {}).get('title')
    milestone = milestones.index(title) if title in milestones else 0
    priority = PRIORITIES.index(issue.get('priority') if issue.get('priority') in PRIORITIES else DEFAULT)
    kind = (issue.get('issueType') or {}).get('name')
    return (milestone, priority, TYPES.index(kind) if kind in TYPES else len(TYPES), issue['number'])


def order(issues, milestones, held):
    """The queue and the rest: the issues that nothing holds or blocks in their order, and those left out with why
    (`held` gives the holders' reasons of an issue)."""
    queue, out = [], []
    for issue in sorted(issues, key=lambda issue: place(issue, milestones)):
        reasons = held(issue) + [f'blocked by {blocker}' for blocker in blockers(issue)]
        (out if reasons else queue).append((issue, reasons))
    return [issue for issue, _ in queue], out


def gather(github):
    """The open issues of the queue's authors, each with its priority, and the open milestones' order."""
    account = github.account()
    issues = json.loads(github.run('issue', 'list', '--state', 'open', '--limit', '1000', '--json',
                                   'number,title,state,author,assignees,issueType,blockedBy,milestone,labels'))
    issues = [issue for issue in issues if login(issue) == account or login(issue) in TRUSTED]
    levels = priorities()
    for issue in issues:
        issue['priority'] = levels.get(issue['number'])
    milestones = json.loads(github.run('api', 'repos/{owner}/{repo}/milestones?state=open&per_page=100'))
    return account, issues, milestone_order(milestones)


def table(issues):
    rows = ['| # | Issue | Milestone | Priority | Type | Title |', '|---|---|---|---|---|---|']
    for index, issue in enumerate(issues, 1):
        milestone = ((issue.get('milestone') or {}).get('title') or '').split(' ')[0]
        kind = (issue.get('issueType') or {}).get('name') or 'none'
        rows.append(f"| {index} | #{issue['number']} | {milestone} | {issue.get('priority') or DEFAULT} | {kind} "
                    f"| {issue['title']} |")
    return '\n'.join(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('command', nargs='*', help='`set <N> <priority>` to write a priority, `default [<N> ...]` '
                        f'to write {DEFAULT} where none is; nothing to list')
    parser.add_argument('--limit', type=int, default=0, help='the first so many of the queue (all)')
    parser.add_argument('--all', action='store_true', help='also the issues held or blocked, and why')
    args = parser.parse_args()
    if args.command[:1] == ['default']:
        if not all(number.isdigit() for number in args.command[1:]):
            parser.error('the command is `default [<N> ...]`')
        default({int(number) for number in args.command[1:]})
        return
    if args.command:
        if len(args.command) != 3 or args.command[0] != 'set' or not args.command[1].isdigit():
            parser.error('the command is `set <N> <priority>`')
        set_priority(int(args.command[1]), args.command[2])
        return
    github, git = GitHub(ROOT), Git(ROOT)
    git.run('fetch', '--quiet', REMOTE)
    account, issues, milestones = gather(github)
    prs = [pr for pr in github.open_prs(account) if login(pr) == account]
    names = set(git.out('branch', '--format=%(refname:short)').split())
    names |= {name.removeprefix(f'{REMOTE}/') for name in
              git.out('branch', '--remotes', '--format=%(refname:short)').split()}

    def held(issue):
        return holders(issue, prs, sorted(name for name in names if of_issue(name, issue['number'])))

    queue, out = order(issues, milestones, held)
    print(table(queue[:args.limit] if args.limit else queue))
    print(f'\n{len(queue)} in the queue; {len(out)} held or blocked.')
    if args.all:
        for issue, reasons in out:
            print(f"- #{issue['number']} {issue['title']}: {'; '.join(reasons)}")
    rules.tell(git)


if __name__ == '__main__':
    main()
