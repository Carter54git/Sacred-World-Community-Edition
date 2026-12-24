#!/usr/bin/env python3
"""Tests of tools/guards/rust_checks.py that run neither git nor cargo: which crates a change selects, which pushes
carry the commit checked out, and how a failure's output is cut.

Example
  uv run --no-project python -I -m unittest discover -s tools/guards -p "test_*.py"

Dependencies: standard library.
"""
import sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rust_checks  # noqa: E402

# The workspace as `workspace_packages` gives it: a crate's directory and the workspace's crates it depends on.
PACKAGES = {'formats': ('crates/formats', set()), 'data': ('crates/data', set()),
            'convert': ('crates/convert', {'formats', 'data'}), 'game': ('crates/game', {'data'}),
            'docs': ('crates/docs', set())}
HEAD, OTHER, ZERO = 'a' * 40, 'b' * 40, '0' * 40


class Select(unittest.TestCase):
    def test_a_crate_selects_itself_and_its_dependents(self):
        self.assertEqual(rust_checks.select(['crates/formats/src/lib.rs'], PACKAGES), {'formats', 'convert'})
        self.assertEqual(rust_checks.select(['crates/data/Cargo.toml'], PACKAGES), {'data', 'convert', 'game'})

    def test_a_crate_nothing_depends_on_selects_itself(self):
        self.assertEqual(rust_checks.select(['crates/docs/baseline.txt'], PACKAGES), {'docs'})

    def test_a_doc_or_rules_change_selects_opensacred_docs_alone(self):
        packages = {**PACKAGES, 'opensacred-docs': ('crates/opensacred-docs', set())}
        self.assertEqual(rust_checks.select(['AGENTS.md', 'docs/03-toolchain.md'], packages), {'opensacred-docs'})
        self.assertEqual(rust_checks.select(['tools/guards/merge_guard.py'], packages), {'opensacred-docs'})
        self.assertEqual(rust_checks.select(['.agents/skills/pr/SKILL.md'], packages), {'opensacred-docs'})

    def test_a_file_outside_the_crates_selects_the_workspace(self):
        self.assertIsNone(rust_checks.select(['crates/docs/src/lib.rs', 'Cargo.lock'], PACKAGES))
        self.assertIsNone(rust_checks.select(['build.rs'], PACKAGES))

    def test_manifests_that_cannot_be_read_select_the_workspace(self):
        self.assertIsNone(rust_checks.select(['crates/docs/src/lib.rs'], None))

    def test_selecting_opensacred_game_checks_the_whole_workspace(self):
        packages = {**PACKAGES, 'opensacred-game': ('crates/opensacred-game', {'data'})}
        self.assertIsNone(rust_checks.select(['crates/opensacred-game/src/main.rs'], packages))
        self.assertIsNone(rust_checks.select(['crates/data/src/lib.rs'], packages))
        self.assertEqual(rust_checks.select(['crates/formats/src/lib.rs'], packages), {'formats', 'convert'})


class Carries(unittest.TestCase):
    def test_a_push_of_the_commit_checked_out(self):
        self.assertTrue(rust_checks.carries([f'refs/heads/bug/1-a {HEAD} refs/heads/bug/1-a {ZERO}'], HEAD))

    def test_a_push_of_another_commit_or_of_a_deletion(self):
        self.assertFalse(rust_checks.carries([f'refs/heads/bug/2-b {OTHER} refs/heads/bug/2-b {ZERO}'], HEAD))
        self.assertFalse(rust_checks.carries([f'(delete) {ZERO} refs/heads/bug/1-a {HEAD}'], HEAD))
        self.assertFalse(rust_checks.carries([], HEAD))


class FromRoot(unittest.TestCase):
    def test_a_file_under_the_root_is_named_from_it(self):
        root = Path(__file__).resolve().parents[2]
        named = str(root / 'crates' / 'a' / 'src' / 'lib.rs')
        self.assertEqual(rust_checks.from_root(f'{named}\nerror: a line\n', root), 'crates/a/src/lib.rs\nerror: a line')
        self.assertEqual(rust_checks.from_root('\\\\?\\' + named, root), 'crates/a/src/lib.rs')


class Report(unittest.TestCase):
    def test_progress_lines_are_left_out(self):
        output = '   Compiling a v0.1.0\nerror: unused variable\n    Finished in 1s\n'
        self.assertEqual(rust_checks.report(output, False), 'error: unused variable')

    def test_a_long_output_keeps_its_end_or_its_start(self):
        output = 'start\n' + 'x' * (rust_checks.REPORT_CHARS + 100) + '\nend'
        self.assertTrue(rust_checks.report(output, True).endswith('end'))
        self.assertTrue(rust_checks.report(output, True).startswith('[...]'))
        self.assertTrue(rust_checks.report(output, False).startswith('start'))


class PreCommitPolicy(unittest.TestCase):
    def test_prohibited_paths_and_agent_configs_are_refused(self):
        allowed = [
            '.agents/skills/pr/SKILL.md', '.agents/roles/architect.md', 'AGENTS.md', 'CLAUDE.md',
            'crates/opensacred-game/tests/screenshots/scene.png',
            'crates/opensacred-game/tests/sound/tone.opus',
            'crates/opensacred-game/tests/video/colours.webm',
        ]
        self.assertEqual(rust_checks.check_staged_paths(allowed), [])
        forbidden = [
            'OriginalGame/Sacred.exe', 'assets/a.ron', 'assets-src/a.ron', 'assets-hd/a.ktx2',
            '.agents/hooks.json', '.agents/agents/a.md', '.claude/settings.json', '.cursor/a',
            '.codex/config.toml', '.gemini/settings.json', '.mcp.json', 'GEMINI.md',
            'docs/shot.png', 'tools/clip.mp4', 'tools/raw.pak', 'tools/x.dmp',
        ]
        errors = rust_checks.check_staged_paths(forbidden)
        self.assertEqual(len(errors), len(forbidden), errors)

    def test_utf8_lf_and_claude_import_are_checked(self):
        self.assertIsNone(rust_checks.check_staged_bytes('docs/a.md', b'plain utf-8\n'))
        self.assertIsNone(rust_checks.check_staged_bytes('CLAUDE.md', b'@AGENTS.md\n'))
        self.assertIn('verbatim', rust_checks.check_staged_bytes('CLAUDE.md', b'@AGENTS.md\nmore\n'))
        self.assertIn('BOM', rust_checks.check_staged_bytes('docs/a.md', b'\xef\xbb\xbfhello\n'))
        self.assertIn('CR/CRLF', rust_checks.check_staged_bytes('docs/a.md', b'hello\r\n'))
        self.assertIn('UTF-8', rust_checks.check_staged_bytes('docs/a.md', b'\xff\xfe'))
        self.assertIsNone(rust_checks.check_staged_bytes('crates/opensacred-game/tests/screenshots/scene.png',
                                                         b'\x89PNG\r\n\x1a\n'))


if __name__ == '__main__':
    unittest.main()
