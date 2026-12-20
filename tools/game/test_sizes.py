"""Tests of sizes.py's comparisons and of its references' store, on frames made here: no game runs.

uv run python -I -m unittest discover -s tools/game -p "test_*.py"
"""

import os
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import references  # noqa: E402
import sizes  # noqa: E402


def frame(width, height, colour):
    """A frame of `width` x `height` whose pixel `(x, y)` is `colour(x, y)`, as read_ppm returns one."""
    return width, height, bytes(c for y in range(height) for x in range(width) for c in colour(x, y))


def checker(x, y):
    """Squares of 8 pixels, dark and light: a shift or a scale shows."""
    return (200, 100, 50) if (x // 8 + y // 8) % 2 else (20, 40, 60)


class Run:
    """A run's size and dump, as sizes.Run holds them."""

    def __init__(self, size, dump):
        self.size, self.dump = size, dump


class Compare(unittest.TestCase):
    def test_a_ppm_reads_back(self):
        with tempfile.TemporaryDirectory() as scratch:
            path = os.path.join(scratch, 'a.ppm')
            with open(path, 'wb') as file:
                file.write(b'P6\n2 1\n255\n\x01\x02\x03\x04\x05\x06')
            self.assertEqual(sizes.read_ppm(path), (2, 1, b'\x01\x02\x03\x04\x05\x06'))

    def test_twice_the_height_halved_matches(self):
        small = frame(64, 48, checker)
        large = frame(128, 96, lambda x, y: checker(x // 2, y // 2))
        self.assertEqual(sizes.compare(small, large, 2, (0, 0), []), (0.0, 16 * 12))
        wrong = frame(128, 96, lambda x, y: checker(x // 2 + 4, y // 2))
        self.assertGreater(sizes.compare(small, wrong, 2, (0, 0), [])[0], 0.4)

    def test_a_wider_frame_keeps_the_centre(self):
        base = frame(64, 32, checker)
        wide = frame(96, 32, lambda x, y: checker(x - 16, y) if 16 <= x < 80 else (255, 0, 255))
        self.assertEqual(sizes.compare(base, wide, 1, (16, 0), []), (0.0, 16 * 8))
        self.assertGreater(sizes.compare(base, wide, 1, (12, 0), [])[0], 0.4)

    def test_a_shift_compares_what_both_frames_hold(self):
        before = frame(64, 32, checker)
        after = frame(64, 32, lambda x, y: checker(x + 6, y + 3))
        share, compared = sizes.compare(before, after, 1, (-6, -3), [])
        self.assertEqual(share, 0.0)
        # The blocks whose shifted place lies outside the second frame are not compared.
        self.assertEqual(compared, 14 * 7)

    def test_the_interface_is_left_out(self):
        base = frame(64, 32, checker)
        other = frame(64, 32, lambda x, y: (0, 255, 0) if x < 20 and y < 10 else checker(x, y))
        self.assertGreater(sizes.compare(base, other, 1, (0, 0), [])[0], 0.0)
        share, compared = sizes.compare(base, other, 1, (0, 0), [[0, 0, 20, 10]])
        self.assertEqual(share, 0.0)
        self.assertLess(compared, 16 * 8)

    def test_a_node_over_the_whole_window_is_the_worlds(self):
        dump = [{'kind': 'material', 'level': 0, 'rect': [0.0, 0.0, 64.0, 32.0]},
                {'kind': 'image', 'level': 1, 'rect': [0.0, 0.0, 64.0, 32.0]},
                {'kind': 'text', 'level': 1, 'rect': [4.0, 4.0, 10.0, 6.0]},
                {'kind': 'node', 'level': 0, 'rect': [8.0, 8.0, 10.0, 10.0]}]
        self.assertEqual(sizes.drawn_rects(Run((64, 32), dump), 2, 1),
                         [[1.0, 0.0, 128.0, 64.0], [9.0, 8.0, 20.0, 12.0]])

    def test_the_differing_box_bounds_the_pixels_that_differ(self):
        a = frame(16, 8, checker)
        self.assertIsNone(sizes.differing_box(a, a))
        b = frame(16, 8, lambda x, y: (0, 0, 0) if (x, y) in ((3, 2), (9, 5)) else checker(x, y))
        self.assertEqual(sizes.differing_box(a, b), (3, 2, 9, 5))


class Dumps(unittest.TestCase):
    def node(self, rect, level=1, font=None):
        return {'window': 'W', 'name': 'N', 'alias': None, 'kind': 'text', 'level': level, 'rect': rect,
                'clip': None, 'area': None, 'font': font}

    def test_a_dump_at_twice_the_height_holds_within_the_rounding(self):
        first = [self.node([10.0, 20.0, 30.0, 40.0], font=12.0)]
        # The bound at level 1 and k 2: (1 + 3) / 2 * 3 = 6 pixels.
        second = [self.node([26.0, 40.0, 54.0, 80.0], font=24.0)]
        self.assertEqual(sizes.nodes_scale(first, second, 2), [])
        off = [self.node([27.0, 40.0, 54.0, 80.0], font=24.0)]
        self.assertEqual(len(sizes.nodes_scale(first, off, 2)), 1)
        font = [self.node([20.0, 40.0, 60.0, 80.0], font=25.0)]
        self.assertEqual(len(sizes.nodes_scale(first, font, 2)), 1)

    def test_dumps_of_other_nodes_differ(self):
        self.assertEqual(len(sizes.nodes_scale([self.node([0, 0, 1, 1])], [], 2)), 1)


def write_ppm(path, image):
    """Writes the frame `image` as a raw PPM, as the game's `screenshot FILE.ppm` does."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    width, height, data = image
    with open(path, 'wb') as file:
        file.write(f'P6\n{width} {height}\n255\n'.encode('ascii') + data)


def archive(path, entries):
    """Writes a ZIP of the entries, `name: bytes`."""
    with zipfile.ZipFile(path, 'w') as file:
        for name, data in entries.items():
            file.writestr(name, data)


class References(unittest.TestCase):
    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory()
        self.root = self.scratch.name
        self.store = os.path.join(self.root, 'store')

    def tearDown(self):
        self.scratch.cleanup()

    def run_of(self, scene, size, image, mark):
        """A run of `scene` at `size` under the out directory whose first frame is `image`, under the mark `mark`."""
        run = sizes.Run(os.path.join(self.root, 'out'), scene, size, '')
        write_ppm(run.frame('a'), image)
        run.mark = mark
        return run

    def test_a_png_reads_back(self):
        image = frame(13, 7, checker)
        path = os.path.join(self.root, 'a.png')
        references.write_png(path, image)
        self.assertEqual(references.read_png(path), image)

    def test_the_mark_follows_the_archives_entries_not_their_files(self):
        assets = os.path.join(self.root, 'assets')
        os.makedirs(assets)
        archive(os.path.join(assets, 'data.zip'), {'a.ron': b'one', 'b.ron': b'two'})
        archive(os.path.join(assets, 'ui.zip'), {'c.png': b'three'})
        mark = references.assets_mark(assets)
        self.assertEqual(len(mark), references.MARK_DIGITS)
        # The same entries written again, in another order, keep the mark.
        archive(os.path.join(assets, 'data.zip'), {'b.ron': b'two', 'a.ron': b'one'})
        self.assertEqual(references.assets_mark(assets), mark)
        # A converted file changed changes it.
        archive(os.path.join(assets, 'data.zip'), {'a.ron': b'one', 'b.ron': b'too'})
        self.assertNotEqual(references.assets_mark(assets), mark)

    def test_the_store_keys_a_frame_by_mark_scene_and_size(self):
        self.assertEqual(references.reference('S', 'm1', 'town', (1920, 1080), 'a'),
                         os.path.join('S', 'm1', 'town', '1920x1080', 'a.png'))

    def test_a_frame_agrees_with_its_reference_and_a_changed_one_is_marked(self):
        image = frame(64, 32, checker)
        references.approve(self.store, 'm1', 'town', [((64, 32), 'a', image)])
        same = self.run_of('town', (64, 32), image, 'm1')
        self.assertEqual(sizes.against_reference(same, 'base', self.store)[0], True)
        # A patch of 16 x 8 pixels: 8 of the 128 blocks, above the share.
        changed = self.run_of('town', (64, 32), frame(64, 32, lambda x, y: (255, 255, 255)
                                                      if x < 16 and y < 8 else checker(x, y)), 'm1')
        ok, row = sizes.against_reference(changed, 'base', self.store)
        self.assertEqual(ok, False)
        self.assertIn('6.25%', row[3])
        diff = references.read_png(row[6])
        # The blocks that differ red, the rest darkened.
        self.assertEqual(diff[2][:3], b'\xff\x7f\x7f')
        self.assertEqual(diff[2][-3:], bytes(c // 3 for c in checker(63, 31)))

    def test_another_size_or_mark_has_no_reference(self):
        image = frame(64, 32, checker)
        references.approve(self.store, 'm1', 'town', [((64, 32), 'a', image)])
        self.assertIsNone(sizes.against_reference(self.run_of('town', (32, 16), frame(32, 16, checker), 'm1'),
                                                  'base', self.store)[0])
        self.assertIsNone(sizes.against_reference(self.run_of('town', (64, 32), image, 'm2'), 'base',
                                                  self.store)[0])
        self.assertFalse(references.has_mark(self.store, 'm2'))
        self.assertEqual(references.other_marks(self.store, {'m2'}), ['m1'])

    def test_an_approval_replaces_the_scenes_references_alone(self):
        image = frame(16, 8, checker)
        references.approve(self.store, 'm1', 'town', [((16, 8), 'a', image), ((32, 16), 'a', frame(32, 16, checker))])
        references.approve(self.store, 'm1', 'menu', [((16, 8), 'a', image)])
        references.approve(self.store, 'm1', 'town', [((16, 8), 'a', image)])
        self.assertTrue(os.path.exists(references.reference(self.store, 'm1', 'town', (16, 8), 'a')))
        self.assertFalse(os.path.exists(references.reference(self.store, 'm1', 'town', (32, 16), 'a')))
        self.assertTrue(os.path.exists(references.reference(self.store, 'm1', 'menu', (16, 8), 'a')))

    def test_the_approval_takes_the_runs_left_under_out_by_their_mark(self):
        out = os.path.join(self.root, 'out')
        for size in (sizes.BASE, sizes.DOUBLE):
            run = sizes.Run(out, 'menu', size, '')
            write_ppm(run.frame('a'), frame(8, 4, checker))
            write_ppm(run.frame('b'), frame(8, 4, checker))
            with open(os.path.join(run.dir, 'dump.jsonl'), 'w', encoding='utf-8', newline='') as file:
                file.write('')
            with open(os.path.join(run.dir, sizes.MARK), 'w', encoding='utf-8', newline='') as file:
                file.write('m3\n')
        self.assertEqual(sizes.approve(out, ['menu'], self.store), [])
        self.assertTrue(os.path.exists(references.reference(self.store, 'm3', 'menu', sizes.DOUBLE, 'a')))
        # A scene with no runs under out is refused.
        self.assertEqual(len(sizes.approve(out, ['town'], self.store)), 1)

    def test_the_report_shows_each_frame_beside_its_reference_and_the_originals(self):
        original = os.path.join(self.root, 'original')
        os.makedirs(original)
        references.write_png(os.path.join(original, 'town.png'), frame(4, 4, checker))
        path = references.report(self.root, [('town', (64, 32), 'base', 'same', 'f.png', 'r.png', None)], original)
        with open(path, encoding='utf-8') as file:
            page = file.read()
        self.assertIn("the original's frame", page)
        self.assertIn('64x32 base', page)


if __name__ == '__main__':
    unittest.main()
