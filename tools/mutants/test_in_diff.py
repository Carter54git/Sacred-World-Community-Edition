#!/usr/bin/env python3
"""Tests of tools/mutants/in_diff.py on temporary repositories: code moved unchanged within the
crates whose mutants are tested becomes context, a line changed in it, code new and code moved in
from another crate stay added, and every hunk's ranges count its lines.

Example
  uv run --no-project python -I -m unittest discover -s tools/mutants -p "test_*.py"

Dependencies: standard library, `git` 2.40+.
"""
import re, subprocess, sys, tempfile, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import in_diff  # noqa: E402

RULES = 'crates/opensacred-rules/src'


def git(cwd, *args):
    return subprocess.run(['git', '-C', str(cwd), *args], check=True, capture_output=True, text=True).stdout


def function(name, body_lines=6):
    """A Rust function long enough to be a moved block of Git's."""
    body = ''.join(f'    let value_{k} = {name}_input * {k} + offset_{k};\n' for k in range(body_lines))
    return f'pub fn {name}(input: f32) -> f32 {{\n{body}    input\n}}\n'


def hunks(diff):
    """Each hunk's header and lines of a unified diff."""
    found, current = [], None
    for line in diff.split('\n'):
        if line.startswith('@@ '):
            current = (line, [])
            found.append(current)
        elif line.startswith('diff --git '):
            current = None
        elif current is not None and line[:1] in ('+', '-', ' '):
            current[1].append(line)
    return found


def added(diff):
    """The added lines' text."""
    return [line[1:] for _, lines in hunks(diff) for line in lines if line.startswith('+')]


class InDiff(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.repo = Path(self.dir.name)
        git(self.repo, 'init', '--quiet', '--initial-branch=main')
        for key, value in (('user.name', 'Test'), ('user.email', 'test@example.com'), ('core.autocrlf', 'false')):
            git(self.repo, 'config', key, value)

    def tearDown(self):
        self.dir.cleanup()

    def write(self, files):
        for path, text in files.items():
            target = self.repo / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(text.encode('utf-8'))
        # Staged, so that `git diff HEAD` sees a new file.
        git(self.repo, 'add', '--all')

    def commit(self, files, message):
        self.write(files)
        git(self.repo, 'commit', '--quiet', '-m', message)

    def assert_counted(self, diff):
        for header, lines in hunks(diff):
            m = in_diff.HUNK.fullmatch(header)
            old = sum(1 for line in lines if line[:1] in (' ', '-'))
            new = sum(1 for line in lines if line[:1] in (' ', '+'))
            self.assertEqual((int(m[2] or 1), int(m[4] or 1)), (old, new), header)

    def test_a_function_moved_into_a_new_file_is_context_but_its_changed_line(self):
        self.commit({f'{RULES}/fires.rs': function('burns') + '\n' + function('smokes')}, 'start')
        moved = function('smokes').replace('offset_3', 'offset_33')
        self.write({f'{RULES}/fires.rs': function('burns'), f'{RULES}/smoke.rs': '//! Smoke.\n\n' + moved})
        diff, made = in_diff.in_diff(['HEAD'], cwd=self.repo)
        self.assertGreater(made, 5)
        self.assertEqual(added(diff), ['//! Smoke.', '    let value_3 = smokes_input * 3 + offset_33;'])
        self.assertIn('\n pub fn smokes(input: f32) -> f32 {\n', diff)
        self.assert_counted(diff)

    def test_code_moved_in_from_another_crate_stays_added(self):
        self.commit({'crates/opensacred-game/src/fires.rs': function('burns')}, 'start')
        self.write({'crates/opensacred-game/src/fires.rs': '', f'{RULES}/fires.rs': function('burns')})
        diff, made = in_diff.in_diff(['HEAD'], cwd=self.repo)
        self.assertEqual(made, 0)
        self.assertEqual(added(diff), function('burns').rstrip('\n').split('\n'))
        self.assertNotIn('opensacred-game', diff)

    def test_new_code_stays_added_and_the_later_hunks_old_ranges_follow(self):
        start = function('burns') + '\n' + ''.join(f'// line {k}\n' for k in range(40)) + function('smokes')
        self.commit({f'{RULES}/fires.rs': start}, 'start')
        # `smokes` moved above the filler, a new line at the end.
        changed = function('burns') + '\n' + function('smokes') + ''.join(f'// line {k}\n' for k in range(40))
        self.write({f'{RULES}/fires.rs': changed + '// new\n'})
        diff, made = in_diff.in_diff(['HEAD'], cwd=self.repo)
        self.assertGreater(made, 5)
        self.assertEqual(added(diff), ['// new'])
        self.assert_counted(diff)
        # The ranges after the first hunk start where the first hunk's old side, context now, ends.
        first, *rest = hunks(diff)
        if rest:
            m, n = in_diff.HUNK.fullmatch(first[0]), in_diff.HUNK.fullmatch(rest[0][0])
            self.assertGreaterEqual(int(n[1]), int(m[1]) + int(m[2]))

    def test_a_commit_range_diffs_as_its_revisions(self):
        self.commit({f'{RULES}/fires.rs': function('burns')}, 'start')
        self.commit({f'{RULES}/fires.rs': function('burns') + function('glows')}, 'glows')
        diff, made = in_diff.in_diff(['HEAD^1', 'HEAD'], cwd=self.repo)
        self.assertEqual(made, 0)
        self.assertEqual(added(diff), function('glows').rstrip('\n').split('\n'))
        self.assertEqual(diff, in_diff.git_diff(['HEAD^1', 'HEAD'], cwd=self.repo))


class Unmoved(unittest.TestCase):
    def test_an_empty_old_range_made_context_starts_a_line_on_and_shifts_the_next(self):
        moved = in_diff.MOVED
        coloured = '\n'.join([
            'diff --git a/x.rs b/x.rs',
            '--- a/x.rs',
            '+++ b/x.rs',
            '@@ -3,0 +4,2 @@ fn a()',
            f'{moved}+moved one\x1b[m',
            f'{moved}+moved two\x1b[m',
            '@@ -10,2 +12,2 @@',
            ' same',
            '\x1b[32m-old\x1b[m',
            '\x1b[32m+new\x1b[m',
            '',
        ])
        diff, made = in_diff.unmoved(coloured)
        self.assertEqual(made, 2)
        self.assertEqual(
            diff.split('\n')[3:],
            ['@@ -4,2 +4,2 @@ fn a()', ' moved one', ' moved two', '@@ -12,2 +12,2 @@', ' same', '-old', '+new', ''],
        )

    def test_a_header_unread_is_an_error(self):
        with self.assertRaises(ValueError):
            in_diff.unmoved('diff --git a/x b/x\n@@ nonsense @@\n+a\n')


if __name__ == '__main__':
    unittest.main()
