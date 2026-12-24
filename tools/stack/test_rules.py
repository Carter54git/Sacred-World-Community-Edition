#!/usr/bin/env python3
"""Tests of tools/stack/rules.py on temporary repositories: a checkout behind `main` is told of a rule merged later,
at each run until it holds the new text, and not of its own branch's changes; and of CI red on `main`, from runs
given in place of gh's.

Example
  uv run python -I -m unittest discover -s tools/stack -p "test_*.py"

Dependencies: standard library, `git` 2.40+.
"""
import subprocess, sys, tempfile, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rules  # noqa: E402
from stack import Git  # noqa: E402


def git(cwd, *args):
    subprocess.run(['git', '-C', str(cwd), *args], check=True, capture_output=True)


class Repos:
    """A bare `origin`, a clone that pushes to it as the other sessions merge, and the session's own clone."""

    def __init__(self, root):
        self.origin, self.upstream, self.session = root / 'origin.git', root / 'upstream', root / 'session'
        git(root, 'init', '--quiet', '--bare', '--initial-branch=main', str(self.origin))
        git(root, 'clone', '--quiet', str(self.origin), str(self.upstream))
        self.configure(self.upstream)
        self.commit({'AGENTS.md': '# Rules\n\n- One rule.\n', 'docs/03-toolchain.md': '### 3.5\n\n* Worktrees.\n'},
                    'start')
        git(root, 'clone', '--quiet', str(self.origin), str(self.session))
        self.configure(self.session)

    @staticmethod
    def configure(repo):
        for key, value in (('user.name', 'Test'), ('user.email', 'test@example.com'), ('core.autocrlf', 'false')):
            git(repo, 'config', key, value)

    def commit(self, files, message, repo=None, push=True):
        repo = repo or self.upstream
        for name, text in files.items():
            path = repo / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text.encode())
            git(repo, 'add', name)
        git(repo, 'commit', '--quiet', '-m', message)
        if push:
            git(repo, 'push', '--quiet', 'origin', 'HEAD:main')


class Told(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.repos = Repos(Path(self.dir.name))
        # The last finished run of CI on main that gh would give, or None for a gh that fails.
        self.run = ('a' * 40, 'success', 'https://example.com/runs/1')

    def tearDown(self):
        self.dir.cleanup()

    def told(self, fetch=True):
        if fetch:
            git(self.repos.session, 'fetch', '--quiet', 'origin')
        return rules.told(Git(self.repos.session), lambda root: self.run)

    def test_nothing_changed_tells_nothing(self):
        self.assertIsNone(self.told())

    def test_a_rule_merged_later_is_told_until_the_checkout_holds_it(self):
        self.repos.commit({'AGENTS.md': '# Rules\n\n- One rule.\n- A new rule.\n'}, 'a rule')
        self.assertIsNone(self.told(fetch=False))
        self.assertIn('+- A new rule.', self.told())
        self.assertIn('+- A new rule.', self.told())
        git(self.repos.session, 'merge', '--quiet', '--ff-only', 'origin/main')
        self.assertIsNone(self.told())

    def test_a_file_that_is_not_watched_tells_nothing(self):
        self.repos.commit({'README.md': 'A repository.\n'}, 'a readme')
        self.assertIsNone(self.told())

    def test_the_checkouts_own_branch_is_not_main(self):
        git(self.repos.session, 'switch', '--quiet', '-c', 'docs/1-rules')
        self.repos.commit({'AGENTS.md': '# Rules\n\n- My own rule.\n'}, 'mine', repo=self.repos.session, push=False)
        self.assertIsNone(self.told())
        self.repos.commit({'docs/03-toolchain.md': '### 3.5\n\n* Worktrees, changed.\n'}, 'the process')
        told = self.told()
        self.assertIn('+* Worktrees, changed.', told)
        self.assertNotIn('My own rule', told)

    def test_a_long_change_is_named_by_its_command(self):
        long = '### 3.5\n\n' + ''.join(f'* Line {n} of a long change to the process.\n' for n in range(400))
        self.repos.commit({'docs/03-toolchain.md': long}, 'a long change')
        told = self.told()
        self.assertIn('docs/03-toolchain.md: 401 lines changed', told)
        self.assertIn('origin/main -- docs/03-toolchain.md`', told)
        self.assertNotIn('```diff', told)

    def test_a_directory_outside_a_repository_tells_nothing(self):
        self.run = None
        self.assertIsNone(rules.told(Git(self.dir.name), lambda root: self.run))

    def test_red_ci_is_told_while_it_is_red(self):
        self.run = ('b' * 40, 'failure', 'https://example.com/runs/2')
        for _ in range(2):
            told = self.told()
            self.assertIn('CI is red on main', told)
            self.assertIn('bbbbbbbb', told)
            self.assertIn('https://example.com/runs/2', told)
        self.run = ('c' * 40, 'success', 'https://example.com/runs/3')
        self.assertIsNone(self.told())

    def test_a_gh_that_fails_tells_nothing(self):
        self.run = None
        self.assertIsNone(self.told())

    def test_red_ci_and_a_rule_are_told_together(self):
        self.run = ('b' * 40, 'failure', 'https://example.com/runs/2')
        self.repos.commit({'AGENTS.md': '# Rules\n\n- Five.\n'}, 'a rule')
        told = self.told()
        self.assertIn('CI is red', told)
        self.assertIn('+- Five.', told)

    def test_the_last_run_skips_those_that_tell_nothing(self):
        runs = [{'headSha': 'd' * 40, 'conclusion': 'cancelled', 'url': 'u1'},
                {'headSha': 'e' * 40, 'conclusion': 'failure', 'url': 'u2'},
                {'headSha': 'f' * 40, 'conclusion': 'success', 'url': 'u3'}]
        self.assertEqual(rules.last_run(runs), ('e' * 40, 'failure', 'u2'))
        self.assertIsNone(rules.last_run([{'conclusion': 'skipped'}]))
        self.assertIsNone(rules.last_run({'not': 'a list'}))


if __name__ == '__main__':
    unittest.main()
