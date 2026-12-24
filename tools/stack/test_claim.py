#!/usr/bin/env python3
"""Tests of tools/stack/claim.py on temporary repositories, with `gh` stood in for: an issue that no session holds is
taken (assigned, its branch pushed, its worktree added), and one that a session holds, that waits for the
maintainer's decision or that an open issue blocks is refused, naming what holds or blocks it; a base that names no
commit is refused before the assignment, a failed push takes the claim back, and taking an issue points the Git hooks
at their directory.

Example
  uv run python -I -m unittest discover -s tools/stack -p "test_*.py"

Dependencies: standard library, `git` 2.40+.
"""
import subprocess, sys, tempfile, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import claim  # noqa: E402


def git(cwd, *args):
    return subprocess.run(['git', '-C', str(cwd), *args], check=True, capture_output=True, text=True).stdout


ACCOUNT = 'zarcsis'


class FakeGitHub:
    """The account, the issue and the open pull requests that `gh` would give, and the assignments asked for; the
    pull requests of `open_prs` filtered by their author, as `gh pr list --author` does."""

    def __init__(self, issue, prs=(), extra=None):
        self.issues = {issue['number']: issue}
        for other in extra or ():
            self.issues[other['number']] = other
        self.prs, self.assigned, self.read = list(prs), [], []
        self.unassigned = []

    def account(self):
        return ACCOUNT

    def issue(self, number):
        return self.issues[number]

    def open_prs(self, author):
        self.read.append(author)
        return [pr for pr in self.prs if pr['author']['login'] == author]

    def pr_of(self, branch):
        return next((pr['author']['login'] for pr in self.prs if pr['headRefName'] == branch), None)

    def assign(self, number):
        self.assigned.append(number)

    def unassign(self, number):
        self.unassigned.append(number)


def issue(number=7, state='OPEN', assignees=(), kind='Infra', author=ACCOUNT, blocked=(), labels=()):
    """An issue as `gh issue view --json` gives it; `blocked` the (number, state) of the issues that block it."""
    return {'number': number, 'title': 'A task', 'state': state, 'assignees': [{'login': a} for a in assignees],
            'labels': [{'name': name} for name in labels],
            'issueType': {'name': kind} if kind else None, 'author': {'login': author},
            'blockedBy': {'nodes': [{'number': n, 'title': 'Another', 'state': s} for n, s in blocked]}}


def pr(number, head, body='', author=ACCOUNT):
    return {'number': number, 'headRefName': head, 'body': body, 'author': {'login': author}}


class Take(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        root = Path(self.dir.name)
        self.origin, self.checkout = root / 'origin.git', root / 'checkout'
        git(root, 'init', '--quiet', '--bare', '--initial-branch=main', str(self.origin))
        git(root, 'clone', '--quiet', str(self.origin), str(self.checkout))
        for key, value in (('user.name', 'Test'), ('user.email', 'test@example.com'), ('core.autocrlf', 'false')):
            git(self.checkout, 'config', key, value)
        (self.checkout / 'README.md').write_bytes(b'A repository.\n')
        git(self.checkout, 'add', 'README.md')
        git(self.checkout, 'commit', '--quiet', '-m', 'start')
        git(self.checkout, 'push', '--quiet', 'origin', 'main')

    def tearDown(self):
        # A worktree's files are the checkout's; the directory goes as a whole.
        self.dir.cleanup()

    def take(self, github, slug='claim', base='origin/main', **options):
        return claim.take(7, slug, base, root=self.checkout, github=github, **options)

    def refused(self, github, **options):
        with self.assertRaises(SystemExit) as refused:
            self.take(github, **options)
        return str(refused.exception)

    def test_a_free_issue_is_taken(self):
        github = FakeGitHub(issue())
        tree = self.take(github)
        self.assertEqual(tree, self.checkout / 'worktrees' / '7-claim')
        self.assertEqual(git(tree, 'branch', '--show-current').strip(), 'infra/7-claim')
        self.assertIn('refs/heads/infra/7-claim', git(self.checkout, 'ls-remote', '--heads', 'origin'))
        self.assertEqual(github.assigned, [7])

    def test_taking_an_issue_points_the_git_hooks_at_their_directory(self):
        self.take(FakeGitHub(issue()))
        self.assertEqual(git(self.checkout, 'config', '--get', 'core.hooksPath').strip(), claim.HOOKS)
        # A worktree's Git reads the repository's configuration.
        tree = self.checkout / 'worktrees' / '7-claim'
        self.assertEqual(git(tree, 'config', '--get', 'core.hooksPath').strip(), 'tools/githooks')

    def test_an_issue_taken_by_another_session_is_refused_by_its_branch(self):
        self.take(FakeGitHub(issue()))
        reason = self.refused(FakeGitHub(issue()), slug='other')
        self.assertIn('the branch infra/7-claim', reason)

    def test_an_assigned_issue_is_refused(self):
        self.assertIn('assigned to zarcsis', self.refused(FakeGitHub(issue(assignees=['zarcsis']))))

    def test_an_issue_that_waits_for_the_maintainers_decision_is_refused(self):
        reason = self.refused(FakeGitHub(issue(labels=['bug', 'needs-maintainer'])))
        self.assertIn("it waits for the maintainer's decision (the label needs-maintainer)", reason)
        self.assertEqual(claim.holders(issue(labels=['decision']), [], []), [])
        self.take(FakeGitHub(issue(labels=['bug'])))

    def test_an_issue_that_an_open_issue_blocks_is_refused(self):
        reason = self.refused(FakeGitHub(issue(blocked=[(5, 'OPEN'), (6, 'CLOSED')])))
        self.assertIn('blocked by #5 (Another)', reason)
        self.assertNotIn('#6', reason)
        self.take(FakeGitHub(issue(blocked=[(6, 'CLOSED')])))

    def test_an_open_pull_request_that_closes_it_holds_it(self):
        prs = [pr(9, 'feature/70-other', 'Closes #7\n\n## What and why')]
        self.assertIn('the open pull request #9', self.refused(FakeGitHub(issue(), prs)))
        unrelated = [pr(10, 'feature/70-other', 'Closes #70')]
        self.take(FakeGitHub(issue(), unrelated))

    def test_an_issue_of_another_account_is_refused(self):
        reason = self.refused(FakeGitHub(issue(author='someone')))
        self.assertIn('was filed by someone, not by zarcsis', reason)
        self.assertIn('was filed by app/someones-app', self.refused(FakeGitHub(issue(author='app/someones-app'))))

    def test_an_issue_of_the_dependency_update_is_taken(self):
        self.take(FakeGitHub(issue(author='app/opensacred-deps')))

    def test_a_pull_request_of_another_account_is_not_read(self):
        github = FakeGitHub(issue(), [pr(9, 'feature/70-other', 'Closes #7', author='someone')])
        self.take(github)
        self.assertEqual(github.read, [ACCOUNT])

    def test_a_stack_on_another_accounts_pull_request_is_refused(self):
        github = FakeGitHub(issue(), [pr(9, 'feature/70-other', author='someone')])
        git(self.checkout, 'push', '--quiet', 'origin', 'main:feature/70-other')
        with self.assertRaises(SystemExit) as refused:
            claim.take(7, 'claim', 'origin/feature/70-other', root=self.checkout, github=github)
        self.assertIn('a pull request by someone', str(refused.exception))

    def test_a_closed_issue_or_one_without_a_type_is_refused(self):
        self.assertIn('it is closed', self.refused(FakeGitHub(issue(state='CLOSED'))))
        self.assertIn('the type none', self.refused(FakeGitHub(issue(kind=None))))
        self.assertIn('the type Task', self.refused(FakeGitHub(issue(kind='Task'))))

    def test_the_branch_is_named_after_the_type(self):
        tree = self.take(FakeGitHub(issue(kind='Bug')))
        self.assertEqual(git(tree, 'branch', '--show-current').strip(), 'bug/7-claim')

    def test_a_dry_run_changes_nothing(self):
        github = FakeGitHub(issue())
        tree = self.take(github, dry_run=True)
        self.assertFalse(tree.exists())
        self.assertEqual(github.assigned, [])
        self.assertNotIn('infra/7-claim', git(self.checkout, 'ls-remote', '--heads', 'origin'))
        unset = subprocess.run(['git', '-C', str(self.checkout), 'config', '--get', 'core.hooksPath'],
                               capture_output=True)
        self.assertEqual(unset.returncode, 1)

    def test_a_base_that_names_no_commit_is_refused_before_the_assignment(self):
        github = FakeGitHub(issue())
        self.assertIn('names no commit', self.refused(github, base='5289'))
        self.assertEqual(github.assigned, [])
        self.assertIn('names no commit', self.refused(github, base='origin/bug/1-gone'))
        self.assertEqual(github.assigned, [])

    def test_a_failed_push_takes_the_claim_back(self):
        git(self.checkout, 'config', 'remote.origin.pushurl', str(Path(self.dir.name) / 'missing.git'))
        github = FakeGitHub(issue())
        self.assertIn('unassigned again', self.refused(github))
        self.assertEqual((github.assigned, github.unassigned), ([7], [7]))
        self.assertFalse((self.checkout / 'worktrees' / '7-claim').exists())
        self.assertEqual(git(self.checkout, 'branch', '--list', 'infra/7-claim').strip(), '')
        # The issue is free again: a second try, with the push mended, takes it.
        git(self.checkout, 'config', '--unset', 'remote.origin.pushurl')
        self.take(FakeGitHub(issue()))

    def test_a_slug_is_lower_case_words(self):
        self.assertIn('a slug is', self.refused(FakeGitHub(issue()), slug='Bad Slug'))

    def test_a_reusable_slot_switches_branches_when_clean_and_refuses_when_dirty(self):
        tree = claim.take(7, 'first', 'origin/main', root=self.checkout, github=FakeGitHub(issue(7)), slot='1')
        self.assertEqual(tree, self.checkout / 'worktrees' / 'slot-1')
        self.assertEqual(git(tree, 'branch', '--show-current').strip(), 'infra/7-first')
        # Clean slot reuses the exact same path for the next issue.
        tree2 = claim.take(8, 'second', 'origin/main', root=self.checkout, github=FakeGitHub(issue(8)), slot='1')
        self.assertEqual(tree2, tree)
        self.assertEqual(git(tree, 'branch', '--show-current').strip(), 'infra/8-second')
        # Dirty slot is refused before assignment.
        (tree / 'README.md').write_bytes(b'dirty\n')
        gh9 = FakeGitHub(issue(9))
        with self.assertRaises(SystemExit) as refused:
            claim.take(9, 'third', 'origin/main', root=self.checkout, github=gh9, slot='1')
        self.assertIn('uncommitted changes', str(refused.exception))
        self.assertEqual(gh9.assigned, [])

    def test_a_failed_push_on_an_existing_slot_restores_the_slot(self):
        tree = claim.take(7, 'first', 'origin/main', root=self.checkout, github=FakeGitHub(issue(7)), slot='1')
        git(self.checkout, 'config', 'remote.origin.pushurl', str(Path(self.dir.name) / 'missing.git'))
        gh8 = FakeGitHub(issue(8))
        with self.assertRaises(SystemExit):
            claim.take(8, 'second', 'origin/main', root=self.checkout, github=gh8, slot='1')
        self.assertEqual((gh8.assigned, gh8.unassigned), ([8], [8]))
        self.assertEqual(git(tree, 'branch', '--show-current').strip(), 'infra/7-first')
        self.assertEqual(git(self.checkout, 'branch', '--list', 'infra/8-second').strip(), '')

    def test_also_claims_extra_issues_and_rolls_back_all_on_failure(self):
        gh_ok = FakeGitHub(issue(7, kind='Bug'), extra=[issue(8, kind='Bug')])
        tree = claim.take(7, 'batch', 'origin/main', root=self.checkout, github=gh_ok, slot='1', also=[8])
        self.assertEqual(gh_ok.assigned, [7, 8])
        self.assertEqual(git(tree, 'branch', '--show-current').strip(), 'bug/7-batch')
        # A held extra issue blocks the whole batch before assigning the first.
        gh_held = FakeGitHub(issue(9, kind='Bug'), extra=[issue(10, kind='Bug', assignees=['zarcsis'])])
        with self.assertRaises(SystemExit) as refused:
            claim.take(9, 'batch2', 'origin/main', root=self.checkout, github=gh_held, slot='1', also=[10])
        self.assertIn('#10', str(refused.exception))
        self.assertEqual(gh_held.assigned, [])
        # Push failure rolls back every assigned issue in the batch.
        git(self.checkout, 'config', 'remote.origin.pushurl', str(Path(self.dir.name) / 'missing.git'))
        gh_fail = FakeGitHub(issue(11, kind='Bug'), extra=[issue(12, kind='Bug')])
        with self.assertRaises(SystemExit):
            claim.take(11, 'batch3', 'origin/main', root=self.checkout, github=gh_fail, slot='1', also=[12])
        self.assertEqual((gh_fail.assigned, gh_fail.unassigned), ([11, 12], [11, 12]))


if __name__ == '__main__':
    unittest.main()
