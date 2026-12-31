#!/usr/bin/env python3
"""Tests of tools/guards/merge_guard.py that need neither gh nor a pull request: which paths wait for the maintainer,
which events' pull requests the check holds and labels (GitHub stood in for), which references close an issue in
passing, and which commit messages the Git hook refuses.

Example
  uv run --no-project python -I -m unittest discover -s tools/guards -p "test_*.py"

Dependencies: standard library.
"""
import sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import merge_guard  # noqa: E402

OWNER = 'zarcsis'


class FakeGitHub:
    """What GitHub would give of the pull request, and the labels the guard put on it."""

    def __init__(self, labels=(), paths=(), messages=(), closing=(), open_issues=(), patches=None):
        self.labels_, self.paths_, self.messages_ = set(labels), list(paths), list(messages)
        self.closing_, self.open_issues, self.put = set(closing), set(open_issues), 0
        self.patches_ = dict(patches or {})

    def labels(self, number):
        return set(self.labels_)

    def files(self, number):
        return [(path, '', self.patches_.get(path, '')) for path in self.paths_]

    def paths(self, number):
        return self.paths_

    def messages(self, number):
        return self.messages_

    def closing(self, number):
        return self.closing_

    def is_open_issue(self, number):
        return number in self.open_issues

    def label(self, number):
        self.put += 1
        self.labels_.add(merge_guard.LABEL)


def event(action='synchronize', author=OWNER, body='Closes #9', label=None, sender=OWNER, state='open',
          branch='infra/9-task', head_repo=None):
    """A pull request's event as the workflow's file gives it."""
    repo = f'{OWNER}/OpenSacred'
    return {'action': action, 'label': {'name': label} if label else None, 'sender': {'login': sender},
            'repository': {'full_name': repo, 'owner': {'login': OWNER}},
            'pull_request': {'number': 7, 'state': state, 'title': 'Game: a thing (#9)', 'body': body,
                             'user': {'login': author},
                             'head': {'ref': branch, 'repo': {'full_name': head_repo or repo}}}}


class Waiting(unittest.TestCase):
    def test_a_decision_does_not_wait(self):
        self.assertEqual(merge_guard.waiting(['docs/decisions/interface.md', 'crates/a.rs']), [])

    def test_the_rules_and_a_skill_do_not_wait(self):
        self.assertEqual(
            merge_guard.waiting(['AGENTS.md', '.agents/skills/game/SKILL.md', '.agents/roles/researcher.md']),
            [],
        )

    def test_the_guardrails_wait(self):
        paths = ['docs/decisions/README.md', 'tools/guards/merge_guard.py', 'tools/githooks/pre-push',
                 '.claude/hooks/a.py', '.claude/settings.json', 'CLAUDE.md',
                 '.agents/hooks.json', '.agents/mcp_config.json', '.agents/plugins/p/hooks.json',
                 '.agents/plugins.json', '.agents/skills.json', '.agents/rules/r.md', '.agents/rules.json',
                 '.agents/agents/a.md', '.agent/hooks.json', '_agents/hooks.json', '_agent/hooks.json',
                 '.cursor/rules/a.mdc', '.codex/config.toml', '.gemini/settings.json', '.mcp.json', 'GEMINI.md',
                 '.github/workflows/ci.yml', 'deny.toml',
                 'crates/opensacred-game/tests/screenshots/scene.png']
        self.assertEqual(merge_guard.waiting(paths), paths)

    def test_other_files_do_not_wait(self):
        self.assertEqual(merge_guard.waiting(['docs/re/sound.md', 'tools/x.py', 'tools/stack/claim.py']), [])


class Judge(unittest.TestCase):
    def test_a_pull_request_with_no_grounds_passes(self):
        github = FakeGitHub(labels=['feature'], paths=['docs/decisions/interface.md', 'AGENTS.md'], closing=[9])
        self.assertEqual(merge_guard.judge(event(), github), [])
        self.assertEqual(github.put, 0)

    def test_a_label_holds_it_whatever_it_changes(self):
        github = FakeGitHub(labels=['infra', 'needs-maintainer'], paths=['AGENTS.md'], closing=[9])
        reasons = merge_guard.judge(event(), github)
        self.assertEqual(len(reasons), 1)
        self.assertIn('waits for the maintainer.', reasons[0])
        self.assertIn('labeled `needs-maintainer`', reasons[0])
        self.assertEqual(github.put, 0)

    def test_a_guardrail_is_labeled_and_held(self):
        github = FakeGitHub(labels=['infra'], paths=['AGENTS.md', 'tools/guards/merge_guard.py'], closing=[9])
        reasons = merge_guard.judge(event('opened'), github)
        self.assertIn('it changes `tools/guards/merge_guard.py`', reasons[0])
        self.assertIn('The guard put the label', reasons[0])
        self.assertEqual(github.put, 1)

    def test_a_contributors_pull_request_is_labeled_and_held(self):
        github = FakeGitHub(labels=['bug'], paths=['crates/a.rs'])
        reasons = merge_guard.judge(event('opened', author='someone'), github)
        self.assertIn('opened by someone, not by the maintainer', reasons[0])
        self.assertEqual(github.put, 1)

    def test_the_daily_updates_pull_request_passes(self):
        github = FakeGitHub(labels=['deps'], paths=['Cargo.lock', 'uv.lock'])
        self.assertEqual(merge_guard.judge(event('opened', author='opensacred-deps[bot]', body='The update.',
                                                 branch='deps/cargo-update-2026-12-21'),
                                           github), [])
        held = FakeGitHub(labels=['deps'], paths=['Cargo.lock', '.github/workflows/ci.yml'])
        self.assertIn('.github/workflows/ci.yml', merge_guard.judge(event('opened', author='opensacred-deps[bot]',
                                                                          branch='deps/cargo-update-2026-12-21'),
                                                                    held)[0])

    def test_the_maintainers_removal_of_the_label_passes_it(self):
        github = FakeGitHub(labels=['infra'], paths=['.github/workflows/ci.yml'], closing=[9])
        self.assertEqual(merge_guard.judge(event('unlabeled', label='needs-maintainer'), github), [])
        self.assertEqual(github.put, 0)

    def test_the_label_comes_back_with_the_next_event(self):
        github = FakeGitHub(labels=['infra'], paths=['.github/workflows/ci.yml'], closing=[9])
        for coming in (event('synchronize'), event('edited'), event('unlabeled', label='decision'),
                       event('labeled', label='decision')):
            github.labels_.discard(merge_guard.LABEL)
            self.assertIn('waits for the maintainer', merge_guard.judge(coming, github)[0])
            self.assertIn(merge_guard.LABEL, github.labels_)

    def test_a_removal_by_another_account_does_not_pass_it(self):
        github = FakeGitHub(labels=['bug'], paths=['crates/a.rs'])
        coming = event('unlabeled', author='someone', label='needs-maintainer', sender='someone')
        self.assertIn('waits for the maintainer', merge_guard.judge(coming, github)[0])
        self.assertEqual(github.put, 1)

    def test_a_label_put_back_before_the_removals_run_holds_it(self):
        github = FakeGitHub(labels=['infra', 'needs-maintainer'], paths=['.github/workflows/ci.yml'], closing=[9])
        self.assertIn('waits for the maintainer', merge_guard.judge(event('unlabeled', label='needs-maintainer'),
                                                                    github)[0])

    def test_a_closed_pull_request_is_not_judged(self):
        github = FakeGitHub(paths=['.github/workflows/ci.yml'])
        self.assertEqual(merge_guard.judge(event('edited', state='closed'), github), [])
        self.assertEqual(github.put, 0)

    def test_a_pull_request_that_waits_and_closes_in_passing_names_both(self):
        github = FakeGitHub(labels=['needs-maintainer'], paths=['crates/a.rs'], closing=[10])
        reasons = merge_guard.judge(event(body='Seen; closed: #10.'), github)
        self.assertIn('waits for the maintainer', reasons[0])
        self.assertIn('closes #10', reasons[1])


class ClosedInPassing(unittest.TestCase):
    """#4016: GitHub closes an issue for a closing keyword before its number anywhere in the text it reads."""

    def reason(self, body, closing=(), messages=(), open_issues=()):
        github = FakeGitHub(messages=messages, closing=closing, open_issues=open_issues)
        return merge_guard.closed_in_passing(event(body=body)['pull_request'], github)

    def test_a_closes_line_merges(self):
        self.assertIsNone(self.reason('Closes #9\n\n## What and why\n\nPart of #8.', closing=[9]))

    def test_a_list_of_closes_lines_merges(self):
        self.assertIsNone(self.reason('- Closes #9\n- fixes #10, closes #11', closing=[9, 10, 11]))

    def test_a_keyword_in_a_sentence_is_refused(self):
        body = 'Closes #9\n\n**Issues**: #3165 (closed: #3164 filed twice by a retry).'
        reason = self.reason(body, closing=[9, 3164])
        self.assertIn('closes #3164 in "**Issues**: #3165 (closed: #3164', reason)
        self.assertNotIn('#9 in', reason)

    def test_a_reference_github_does_not_close_passes(self):
        # A keyword before a pull request's number, or a reference linked by hand, which GitHub's list tells.
        self.assertIsNone(self.reason('Closes #9\n\nThe bug fixed #3176 left.', closing=[9]))

    def test_a_keyword_before_a_url_or_another_form_counts(self):
        body = 'Closes #9\n\nThis resolves https://github.com/zarcsis/OpenSacred/issues/12 and Fixes: #13.'
        reason = self.reason(body, closing=[9, 12, 13])
        self.assertIn('closes #12', reason)
        self.assertIn('closes #13', reason)

    def test_a_commits_keyword_in_passing_is_refused_for_an_open_issue(self):
        messages = ['Game: a thing (#9)\n\nThe rest, fixed #20 by the way.', 'Docs: fixes #21 in a line']
        reason = self.reason('Closes #9', closing=[9], messages=messages, open_issues=[20])
        self.assertIn('a commit\'s message closes #20', reason)
        self.assertNotIn('#21', reason)

    def test_a_commits_closes_line_merges(self):
        self.assertIsNone(self.reason('Closes #9', closing=[9], messages=['Game: a thing\n\nCloses #9'],
                                      open_issues=[9]))

    def test_a_line_that_begins_with_a_keyword_is_meant_whole(self):
        self.assertIsNone(self.reason('Closes #9, as it closed: #10.', closing=[9, 10]))


class Message(unittest.TestCase):
    """The Git hook commit-msg: a commit's message read as it is written."""

    def test_a_message_with_no_keyword_before_a_number_is_made(self):
        self.assertIsNone(merge_guard.message('Game: a thing (#9)\n\nPart of #8; the bug of #7 is fixed.\n'))

    def test_a_closes_line_is_made(self):
        self.assertIsNone(merge_guard.message('Game: a thing (#9)\n\nCloses #9\n'))

    def test_a_keyword_in_a_sentence_is_refused_whatever_the_number_names(self):
        reason = merge_guard.message('Game: a thing (#9)\n\nThe rest, fixed #20 by the way.\n')
        self.assertIn('#20 in "The rest, fixed #20 by the way."', reason)

    def test_the_diff_of_a_verbose_commit_is_no_part_of_the_message(self):
        text = f'Game: a thing (#9)\n{merge_guard.SCISSORS}\n+// this fixes #20 in passing\n'
        self.assertIsNone(merge_guard.message(text))


class Lockfiles(unittest.TestCase):
    def test_lockfile_without_deps_label_is_refused(self):
        github = FakeGitHub(labels=['feature'], paths=['crates/a.rs', 'Cargo.lock'], closing=[9])
        reasons = merge_guard.judge(event(), github)
        self.assertEqual(len(reasons), 1)
        self.assertIn('`Cargo.lock`', reasons[0])
        self.assertIn('`deps`', reasons[0])

    def test_uv_lock_without_deps_label_is_refused(self):
        github = FakeGitHub(labels=['infra'], paths=['uv.lock'], closing=[9])
        reasons = merge_guard.judge(event(), github)
        self.assertEqual(len(reasons), 1)
        self.assertIn('`uv.lock`', reasons[0])

    def test_lockfiles_with_deps_label_pass(self):
        github = FakeGitHub(labels=['deps'], paths=['Cargo.lock', 'uv.lock'], closing=[9])
        self.assertEqual(merge_guard.judge(event(branch='deps/9-bump'), github), [])


class BranchName(unittest.TestCase):
    def test_valid_repository_branches_pass(self):
        github = FakeGitHub(labels=['feature'], paths=['crates/a.rs'], closing=[9])
        for branch in ('bug/12-fix', 'feature/5874-rules-in-ci', 'docs/7-note', 'research/8-ai',
                       'infra/9-guards', 'deps/10-bevy', 'deps/cargo-update-2026-12-21'):
            self.assertEqual(merge_guard.judge(event(branch=branch), github), [], branch)

    def test_invalid_repository_branches_are_refused(self):
        github = FakeGitHub(labels=['feature'], paths=['crates/a.rs'], closing=[9])
        for branch in ('my-branch', 'feat/12-x', 'bug/no-number', 'bug/12-Upper', 'deps/cargo-update-today'):
            reasons = merge_guard.judge(event(branch=branch), github)
            self.assertEqual(len(reasons), 1, branch)
            self.assertIn(f'branch `{branch}`', reasons[0])

    def test_contributor_fork_branch_is_not_refused_for_name(self):
        github = FakeGitHub(labels=['bug'], paths=['crates/a.rs'])
        reasons = merge_guard.judge(event('opened', author='someone', branch='patch-1',
                                          head_repo='someone/OpenSacred'), github)
        self.assertEqual(len(reasons), 1)
        self.assertIn('waits for the maintainer', reasons[0])
        self.assertNotIn('branch `patch-1`', reasons[0])


class AssetFormat(unittest.TestCase):
    """#7071: converter/data production edits must bump ASSET_FORMAT_VERSION or justify unchanged."""

    def test_unrelated_or_test_only_files_pass(self):
        github = FakeGitHub(
            labels=['infra'],
            paths=[
                'crates/opensacred-game/src/main.rs',
                'crates/opensacred-data/src/round_trips.rs',
                'crates/opensacred-data/src/layouts.rs',
                'crates/opensacred-convert/src/testing.rs',
                'crates/opensacred-convert/src/tables/tests.rs',
                'crates/opensacred-convert/src/world/tests/heights.rs',
            ],
            closing=[9],
        )
        self.assertEqual(merge_guard.judge(event(), github), [])

    def test_converter_or_data_edit_without_bump_or_declaration_is_refused(self):
        github = FakeGitHub(
            labels=['bug'],
            paths=['crates/opensacred-convert/src/tables.rs'],
            closing=[9],
        )
        reasons = merge_guard.judge(event(branch='bug/9-tables'), github)
        self.assertEqual(len(reasons), 1)
        self.assertIn('ASSET_FORMAT_VERSION', reasons[0])
        self.assertIn('Asset-format: unchanged (<reason>)', reasons[0])

    def test_asset_format_version_bump_passes(self):
        patch = (
            '@@ -14,1 +14,1 @@\n'
            '-pub const ASSET_FORMAT_VERSION: u32 = 1;\n'
            '+pub const ASSET_FORMAT_VERSION: u32 = 2;\n'
        )
        github = FakeGitHub(
            labels=['feature'],
            paths=['crates/opensacred-data/src/world.rs', merge_guard.ASSET_FORMAT_FILE],
            patches={merge_guard.ASSET_FORMAT_FILE: patch},
            closing=[9],
        )
        self.assertEqual(merge_guard.judge(event(branch='feature/9-sector'), github), [])

    def test_non_increasing_asset_format_version_is_refused(self):
        patch = (
            '@@ -14,1 +14,1 @@\n'
            '-pub const ASSET_FORMAT_VERSION: u32 = 2;\n'
            '+pub const ASSET_FORMAT_VERSION: u32 = 2;\n'
        )
        github = FakeGitHub(
            labels=['feature'],
            paths=['crates/opensacred-data/src/world.rs', merge_guard.ASSET_FORMAT_FILE],
            patches={merge_guard.ASSET_FORMAT_FILE: patch},
            closing=[9],
        )
        reasons = merge_guard.judge(event(branch='feature/9-sector'), github)
        self.assertEqual(len(reasons), 1)
        self.assertIn('ASSET_FORMAT_VERSION', reasons[0])

    def test_unchanged_declaration_passes_and_empty_reason_fails(self):
        github = FakeGitHub(
            labels=['infra'],
            paths=['crates/opensacred-convert/src/install.rs'],
            closing=[9],
        )
        ok_body = 'Closes #9\n\nAsset-format: unchanged (refactor install progress printing only)\n'
        self.assertEqual(merge_guard.judge(event(body=ok_body), github), [])
        empty_body = 'Closes #9\n\nAsset-format: unchanged (   )\n'
        reasons = merge_guard.judge(event(body=empty_body), github)
        self.assertEqual(len(reasons), 1)
        self.assertIn('Asset-format: unchanged (<reason>)', reasons[0])


if __name__ == '__main__':
    unittest.main()
