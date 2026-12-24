#!/usr/bin/env python3
"""Take an issue into work (#1401; AGENTS.md, "Issues and pull requests"; docs/03 §3.5): refuse one that a session
holds, or that another account wrote, else assign it, name its branch after it, push the branch as the claim and add
its worktree.

Purpose: every session works under one GitHub account, so an assignee alone does not say which session holds an issue,
and the steps of taking one, repeated by hand, are easy to get wrong (#1210 lost usage to a branch renamed later). The
repository is public, and a session reads the issue it takes as its task: only the issues and pull requests that the
sessions' own account wrote are taken into work, so that another's text never reaches a session as an instruction
(#1421, the maintainer's guard against prompt injection; the policy for the community's issues is to come). An issue
that another account filed is refused, naming its author, but for the daily dependency update's app (#1550); the open pull requests of other accounts are not read, so
they hold nothing, and --base on another's pull request is refused. An issue is held when it is assigned (an issue is
filed unassigned, and assigned here alone), when a branch `<type>/<N>-<slug>` exists, locally or on origin, or when an
open pull request of the account closes it (`Closes #N`) or comes from such a branch; it waits for the maintainer's
decision where it is labeled `needs-maintainer` (#4698). A closed issue, one that an open issue blocks (GitHub's "blocked by"), or one without an issue type of the forms', is refused too. Origin is fetched
before these checks, and a base that names no commit (a pull request's number given for its branch) is refused first.
Otherwise the issue is assigned to the account, the branch `<type>/<N>-<SLUG>` (its issue type in
lower case) made from origin/main (or --base) in the worktree
`worktrees/<N>-<SLUG>` of the main checkout, and pushed at once, so that a session that looks next sees it; a
branch that another session pushed meanwhile for the same issue is reported. Where the worktree or the push fails,
the worktree and the branch go and the issue is unassigned again, so that it is free for the next try (#5290). CI
runs on pull requests and on `main` alone, so the pushed branch costs no run. The repository's Git hooks are pointed
at `tools/githooks/` where they are not (#5871), and what `rules.py` tells is printed last: the rules changed on
`main`, its CI red.

Example
  uv run python -I tools/stack/claim.py 1401 claim              # work in the worktree path it prints
  uv run python -I tools/stack/claim.py 1402 holder --base origin/infra/1401-claim   # a stacked one
  uv run python -I tools/stack/claim.py 1401 claim --dry-run    # only the checks

Expected output: the issue's title and what holds it, or its branch and the worktree's path. Dependencies: standard
library, `git` 2.40+ and the GitHub CLI `gh`.
"""
import argparse, json, re, subprocess, sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rules  # noqa: E402
from stack import MAIN, REMOTE, Git  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
# The directory of the Git hooks (docs/03 §3.4), which `core.hooksPath` names: relative, so that each worktree runs
# its own branch's hooks.
HOOKS = 'tools/githooks'
# The accounts whose issues are taken as the sessions' own: the maintainer's GitHub App of the daily dependency update
# (#1550, tools/deps/daily.py), whose issues are made of the manifests' names, the registries' version numbers and the
# checks' names alone, never of another's words.
TRUSTED = ('app/opensacred-deps',)
# The label of an issue whose decision waits for the maintainer, asked on it, as of a pull request that waits for
# the maintainer's merge (AGENTS.md, "Issues and pull requests"; #4698).
WAITING = 'needs-maintainer'
# The issue types, one for each issue form, whose names in lower case are a branch's first part and its pull
# request's label (AGENTS.md, "Issues and pull requests").
TYPES = ('Bug', 'Deps', 'Feature', 'Research', 'Infra', 'Docs')
SLUG = re.compile(r'[a-z0-9]+(?:-[a-z0-9]+)*')


class GitHub:
    """The calls of `gh` that taking an issue makes, in the repository at `root`."""

    def __init__(self, root):
        self.root = root

    def run(self, *args):
        result = subprocess.run(['gh', *args], cwd=self.root, capture_output=True, text=True, encoding='utf-8',
                                errors='replace')
        if result.returncode != 0:
            raise SystemExit(f'gh {" ".join(args)}: {result.stderr.strip()}')
        return result.stdout

    def account(self):
        return self.run('api', 'user', '--jq', '.login').strip()

    def issue(self, number):
        return json.loads(self.run('issue', 'view', str(number), '--json',
                                   'number,title,state,assignees,issueType,blockedBy,author,labels'))

    def open_prs(self, author):
        """The open pull requests of the account `author`, their bodies with them; another's are not read
        (#1421)."""
        return json.loads(self.run('pr', 'list', '--state', 'open', '--author', author, '--limit', '500', '--json',
                                   'number,headRefName,body,author'))

    def pr_of(self, branch):
        """The author of the open pull request from `branch`, if there is one."""
        prs = json.loads(self.run('pr', 'list', '--state', 'open', '--head', branch, '--json', 'author'))
        return prs[0]['author']['login'] if prs else None

    def assign(self, number):
        self.run('issue', 'edit', str(number), '--add-assignee', '@me')

    def unassign(self, number):
        self.run('issue', 'edit', str(number), '--remove-assignee', '@me')


def of_issue(branch, number):
    """Whether `branch` is named after the issue `number`: `<type>/<number>-<slug>`."""
    return re.fullmatch(rf'[^/]+/{number}-.+', branch) is not None


def branches(git, number):
    """The branches named after the issue `number`, local or on origin as last fetched."""
    local = git.out('branch', '--list', f'*/{number}-*', '--format=%(refname:short)').split()
    remote = git.out('branch', '--remotes', '--list', f'{REMOTE}/*/{number}-*', '--format=%(refname:short)').split()
    found = set(local) | {name.removeprefix(f'{REMOTE}/') for name in remote}
    return sorted(name for name in found if of_issue(name, number))


def pushed(git, number):
    """The branches named after the issue `number` on origin now."""
    heads = git.out('ls-remote', '--heads', REMOTE, f'refs/heads/*/{number}-*').splitlines()
    names = [line.split('refs/heads/', 1)[1] for line in heads if 'refs/heads/' in line]
    return sorted(name for name in names if of_issue(name, number))


def login(record):
    """The login of the author of an issue or a pull request as `gh` gives it."""
    return (record.get('author') or {}).get('login')


def foreign(issue, account):
    """Why the issue is not taken, being another account's (#1421), or None for the account's own."""
    author = login(issue)
    if author == account or author in TRUSTED:
        return None
    return (f"#{issue['number']} ({issue['title']}) was filed by {author or 'an unknown account'}, not by {account}, "
            'the account the sessions work under: an issue of another account is not taken into work until the '
            "policy for the community's issues is set (#1421)")


def holders(issue, prs, named):
    """What holds the issue: its state, its assignees, the label of a decision that waits for the maintainer
    ([`WAITING`]), the branches named after it and the open pull requests that close it or come from such a branch
    (the account's own, `prs` read so)."""
    number, reasons = issue['number'], []
    if issue['state'] != 'OPEN':
        reasons.append(f"it is {issue['state'].lower()}")
    assignees = [a['login'] for a in issue.get('assignees') or []]
    if assignees:
        reasons.append(f"it is assigned to {', '.join(assignees)}, and every session works under that account")
    if any(label.get('name') == WAITING for label in issue.get('labels') or []):
        reasons.append(f"it waits for the maintainer's decision (the label {WAITING})")
    reasons += [f'the branch {name}' for name in named]
    closing = re.compile(rf'(?i)\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\s+#{number}\b')
    for pr in prs:
        if closing.search(pr.get('body') or '') or of_issue(pr['headRefName'], number):
            reasons.append(f"the open pull request #{pr['number']} ({pr['headRefName']})")
    return reasons


def blockers(issue):
    """The open issues that block the issue (GitHub's "blocked by"), as `#N (title)`: it waits for them."""
    nodes = (issue.get('blockedBy') or {}).get('nodes') or []
    return [f"#{node['number']} ({node['title']})" for node in nodes if node.get('state') == 'OPEN']


def kind(issue):
    """The issue's type in lower case, a branch's first part and its pull request's label."""
    name = (issue.get('issueType') or {}).get('name')
    if name not in TYPES:
        raise SystemExit(f"#{issue['number']} has the type {name or 'none'}, not one of {', '.join(TYPES)}")
    return name.lower()


def hooks(git):
    """Points the repository's Git hooks, every worktree's, at HOOKS where they are not: the checks at a commit and at
    a push, which no agent's own hooks run."""
    if git.run('config', '--get', 'core.hooksPath', check=False).stdout.strip() != HOOKS:
        git.run('config', 'core.hooksPath', HOOKS)
        print(f'core.hooksPath is {HOOKS} now: the Git hooks check each commit and push (docs/03 §3.4)')


def take(number, slug, base, root=ROOT, github=None, dry_run=False, slot=None, also=()):
    """Take `number` (and any `also` issues for a batch PR) into work as `<type>/<number>-<slug>` from `base`: the
    worktree's path. With `slot`, reuse or create `worktrees/slot-<slot>` so incremental build caches stay warm."""
    if not SLUG.fullmatch(slug):
        raise SystemExit(f'a slug is lower-case words joined by hyphens, not {slug!r}')
    if slot is not None and not SLUG.fullmatch(slot):
        raise SystemExit(f'a slot is lower-case words joined by hyphens, not {slot!r}')
    git, github = Git(root), github or GitHub(root)
    git.run('fetch', '--quiet', REMOTE)
    # As `git worktree add` names it, and a commit: `^{commit}` alone would pick the one commit among the objects of an
    # ambiguous short id, such as a pull request's number, which the worktree's `add` refuses.
    if any(git.run('rev-parse', '--verify', '--quiet', '--end-of-options', name, check=False).returncode
           for name in (base, f'{base}^{{commit}}')):
        raise SystemExit(f'the base {base} names no commit: give a branch, such as {REMOTE}/<type>/<N>-<slug> of a '
                         "pull request, not the pull request's number")
    account = github.account()
    numbers = [number] + [n for n in also if n != number]
    issues = [github.issue(n) for n in numbers]
    for issue in issues:
        refusal = foreign(issue, account)
        if refusal:
            raise SystemExit(refusal)
    base_branch = base.removeprefix(f'{REMOTE}/')
    base_author = None if base_branch == MAIN else github.pr_of(base_branch)
    if base_author not in (None, account):
        raise SystemExit(f'the base {base} is the branch of a pull request by {base_author}, not by {account}: a '
                         'stack is built on the account\'s own pull requests alone (#1421)')
    prs = [pr for pr in github.open_prs(account) if login(pr) == account]
    for issue in issues:
        n = issue['number']
        reasons = holders(issue, prs, branches(git, n))
        if reasons:
            raise SystemExit(f"#{n} ({issue['title']}) is held: {'; '.join(reasons)}. Leave it to its holder")
        blocking = blockers(issue)
        if blocking:
            raise SystemExit(f"#{n} ({issue['title']}) is blocked by {', '.join(blocking)}: it waits until they are "
                             'closed')
        kind(issue)
    issue = issues[0]
    branch = f'{kind(issue)}/{number}-{slug}'
    checkout = Path(git.out('rev-parse', '--path-format=absolute', '--git-common-dir')).parent
    tree = checkout / 'worktrees' / (f'slot-{slot}' if slot is not None else f'{number}-{slug}')
    reusing = slot is not None and tree.exists()
    if reusing:
        if not (tree / '.git').is_file():
            raise SystemExit(f'{tree} exists and is not a git worktree')
        if Git(tree).out('status', '--porcelain=v1').strip():
            raise SystemExit(f'{tree} has uncommitted changes: commit, push or clean it before reusing the slot')
    elif tree.exists():
        raise SystemExit(f'{tree} exists already')
    if dry_run:
        extra = f' (with {", ".join(f"#{n}" for n in numbers[1:])})' if len(numbers) > 1 else ''
        action = 'reuse' if reusing else 'in'
        print(f"#{number} ({issue['title']}){extra} is free: it would be {branch} from {base} {action} {tree}")
        return tree
    hooks(git)
    assigned = []
    try:
        for n in numbers:
            github.assign(n)
            assigned.append(n)
        if reusing:
            switch_slot(git, tree, branch, base)
        else:
            add(git, tree, branch, base)
    except SystemExit as failed:
        for n in assigned:
            github.unassign(n)
        back = ', '.join(f'#{n}' for n in assigned)
        raise SystemExit(f'{failed}\n{back} unassigned again, branch gone') from None
    print(f"took #{number} ({issue['title']}): {branch} from {base}, pushed")
    for extra_issue in issues[1:]:
        print(f"  also #{extra_issue['number']} ({extra_issue['title']})")
    others = [name for name in pushed(git, number) if name != branch]
    if others:
        print(f"but another branch of #{number} is on {REMOTE} too: {', '.join(others)}; coordinate before continuing")
    print(f'worktree {tree}: work in this directory (switch your workspace to it, or pass its path to tools)')
    return tree


def switch_slot(git, tree, branch, base):
    """Switches an existing clean slot worktree `tree` to a new branch `branch` at `base` and pushes it, or restores
    its previous checkout on failure."""
    slot_git = Git(tree)
    prev_branch = slot_git.out('branch', '--show-current').strip()
    prev_ref = prev_branch or slot_git.out('rev-parse', 'HEAD').strip()
    slot_git.run('checkout', '--quiet', '--no-track', '-b', branch, base)
    try:
        slot_git.run('push', '--quiet', '--set-upstream', REMOTE, branch)
    except SystemExit:
        slot_git.run('checkout', '--quiet', prev_ref, check=False)
        git.run('branch', '-D', branch, check=False)
        raise


def add(git, tree, branch, base):
    """Adds the worktree `tree` of the new branch `branch` from `base` and pushes the branch, or leaves neither."""
    git.run('worktree', 'add', '--quiet', '--no-track', '-b', branch, str(tree), base)
    try:
        Git(tree).run('push', '--quiet', '--set-upstream', REMOTE, branch)
    except SystemExit:
        git.run('worktree', 'remove', '--force', str(tree), check=False)
        git.run('branch', '-D', branch, check=False)
        raise


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('number', type=int, help='the issue')
    parser.add_argument('slug', help="the branch's and the worktree's name after the number, as `claim`")
    parser.add_argument('--base', default=f'{REMOTE}/{MAIN}', help=f'the branch to start from ({REMOTE}/{MAIN})')
    parser.add_argument('--slot', help='reuse or create `worktrees/slot-<slot>` to keep incremental build caches warm')
    parser.add_argument('--also', type=int, nargs='+', default=[],
                        help='extra related issues claimed into the same batch branch')
    parser.add_argument('--dry-run', action='store_true', help='only the checks')
    args = parser.parse_args()
    take(args.number, args.slug, args.base, dry_run=args.dry_run, slot=args.slot, also=args.also)
    rules.tell(Git(ROOT))


if __name__ == '__main__':
    main()
