#!/usr/bin/env python3
"""Tests of .claude/hooks/merge_guard.py that need neither gh nor a pull request: which files wait for the
maintainer, which pull requests merge (with `gh pr view` stubbed), and which commands merge.

Example
  uv run python -I -m unittest discover -s .claude/hooks -p "test_*.py"

Dependencies: standard library.
"""
import json, subprocess, sys, unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import merge_guard  # noqa: E402


class Waiting(unittest.TestCase):
    def test_a_decision_does_not_wait(self):
        self.assertEqual(merge_guard.waiting(['docs/decisions/interface.md', 'crates/a.rs']), [])

    def test_claude_md_and_a_skill_do_not_wait(self):
        self.assertEqual(merge_guard.waiting(['CLAUDE.md', '.claude/skills/game/SKILL.md']), [])

    def test_the_guardrails_wait(self):
        paths = ['docs/decisions/README.md', '.claude/hooks/merge_guard.py', '.claude/settings.json',
                 '.github/workflows/ci.yml', 'deny.toml', 'crates/opensacred-game/tests/screenshots/scene.png']
        self.assertEqual(merge_guard.waiting(paths), paths)

    def test_other_files_do_not_wait(self):
        self.assertEqual(merge_guard.waiting(['docs/re/sound.md', 'tools/x.py']), [])


class Refusal(unittest.TestCase):
    def refusal(self, labels, paths, author='zarcsis'):
        pr = {'number': 7, 'url': 'https://github.com/zarcsis/OpenSacred/pull/7', 'author': {'login': author},
              'labels': [{'name': label} for label in labels], 'files': [{'path': path} for path in paths]}
        result = subprocess.CompletedProcess([], 0, stdout=json.dumps(pr), stderr='')
        with mock.patch.object(merge_guard.subprocess, 'run', return_value=result):
            return merge_guard.refusal(['7', '--squash', '--auto'])

    def test_a_decision_merges(self):
        self.assertIsNone(self.refusal(['feature'], ['docs/decisions/interface.md']))

    def test_a_decision_labeled_for_the_maintainer_waits(self):
        reason = self.refusal(['needs-maintainer'], ['docs/decisions/interface.md'])
        self.assertIn('waits for the maintainer', reason)

    def test_claude_md_and_a_skill_merge(self):
        self.assertIsNone(self.refusal(['infra'], ['CLAUDE.md', '.claude/skills/game/SKILL.md']))

    def test_a_rule_of_claude_md_labeled_for_the_maintainer_waits(self):
        self.assertIn('labeled `needs-maintainer`', self.refusal(['infra', 'needs-maintainer'], ['CLAUDE.md']))

    def test_a_hook_waits_whatever_its_labels(self):
        reason = self.refusal(['infra'], ['CLAUDE.md', '.claude/hooks/merge_guard.py'])
        self.assertIn('waits for the maintainer', reason)
        self.assertIn('`.claude/hooks/merge_guard.py`', reason)

    def test_a_contributors_pull_request_waits(self):
        self.assertIn('opened by someone', self.refusal(['bug'], ['crates/a.rs'], author='someone'))


class ClosedInPassing(unittest.TestCase):
    """#4016: GitHub closes an issue for a closing keyword before its number anywhere in the text it reads."""

    def refusal(self, body, closing=(), commits=(), args=('7', '--squash', '--auto'), open_issues=(), labels=()):
        pr = {'number': 7, 'url': 'https://github.com/zarcsis/OpenSacred/pull/7', 'author': {'login': 'zarcsis'},
              'labels': [{'name': label} for label in labels], 'files': [{'path': 'crates/a.rs'}],
              'title': 'Game: a thing (#9)', 'body': body,
              'commits': [{'messageHeadline': headline, 'messageBody': rest} for headline, rest in commits],
              'closingIssuesReferences': [{'number': number, 'repository': {'name': 'OpenSacred',
                                                                            'owner': {'login': 'zarcsis'}}}
                                          for number in closing]}

        def run(command, **_):
            if command[:3] == ['gh', 'pr', 'view']:
                return subprocess.CompletedProcess(command, 0, stdout=json.dumps(pr), stderr='')
            number = int(command[2].rsplit('/', 1)[1])
            return subprocess.CompletedProcess(command, 0, stdout='true' if number in open_issues else 'false',
                                               stderr='')

        with mock.patch.object(merge_guard.subprocess, 'run', side_effect=run):
            return merge_guard.refusal(list(args))

    def test_a_closes_line_merges(self):
        self.assertIsNone(self.refusal('Closes #9\n\n## What and why\n\nPart of #8.', closing=[9]))

    def test_a_list_of_closes_lines_merges(self):
        self.assertIsNone(self.refusal('- Closes #9\n- fixes #10, closes #11', closing=[9, 10, 11]))

    def test_a_keyword_in_a_sentence_is_refused(self):
        body = 'Closes #9\n\n**Issues**: #3165 (closed: #3164 filed twice by a retry).'
        reason = self.refusal(body, closing=[9, 3164])
        self.assertIn('closes #3164 in "**Issues**: #3165 (closed: #3164', reason)
        self.assertNotIn('#9 in', reason)

    def test_a_reference_github_does_not_close_passes(self):
        # A keyword before a pull request's number, or a reference linked by hand, which GitHub's list tells.
        self.assertIsNone(self.refusal('Closes #9\n\nThe bug fixed #3176 left.', closing=[9]))

    def test_a_keyword_before_a_url_or_another_form_counts(self):
        body = 'Closes #9\n\nThis resolves https://github.com/zarcsis/OpenSacred/issues/12 and Fixes: #13.'
        reason = self.refusal(body, closing=[9, 12, 13])
        self.assertIn('closes #12', reason)
        self.assertIn('closes #13', reason)

    def test_a_commits_keyword_in_passing_is_refused_for_an_open_issue(self):
        commits = [('Game: a thing (#9)', 'The rest, fixed #20 by the way.'), ('Docs: fixes #21 in a line', '')]
        reason = self.refusal('Closes #9', closing=[9], commits=commits, open_issues=[20])
        self.assertIn('the squash\'s message closes #20', reason)
        self.assertNotIn('#21', reason)

    def test_a_commits_closes_line_merges(self):
        self.assertIsNone(self.refusal('Closes #9', closing=[9], commits=[('Game: a thing', 'Closes #9')],
                                       open_issues=[9]))

    def test_the_merges_own_body_replaces_the_commits(self):
        commits = [('Game: a thing (#9)', 'The rest, fixed #20 by the way.')]
        self.assertIsNone(self.refusal('Closes #9', closing=[9], commits=commits, open_issues=[20],
                                       args=('7', '--squash', '--auto', '--body', 'A thing.')))
        reason = self.refusal('Closes #9', closing=[9], commits=commits, open_issues=[20],
                              args=('7', '--squash', '--body=It fixes #20 too.'))
        self.assertIn('closes #20 in "It fixes #20 too."', reason)

    def test_a_line_that_begins_with_a_keyword_is_meant_whole(self):
        self.assertIsNone(self.refusal('Closes #9, as it closed: #10.', closing=[9, 10]))

    def test_a_pull_request_that_waits_names_both(self):
        reason = self.refusal('Seen; closed: #10.', closing=[10], labels=['needs-maintainer'])
        self.assertIn('closes #10', reason)
        self.assertIn('waits for the maintainer', reason)


class Merges(unittest.TestCase):
    def test_only_a_command_that_starts_with_gh_pr_merge_merges(self):
        self.assertEqual(list(merge_guard.merges('gh pr merge 7 --squash --auto')), [['7', '--squash', '--auto']])
        self.assertEqual(list(merge_guard.merges('git commit -m "gh pr merge 7"')), [])


if __name__ == '__main__':
    unittest.main()
