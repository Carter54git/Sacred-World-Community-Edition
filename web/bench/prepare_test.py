"""Tests of prepare.py on made-up folders: `python web/bench/prepare_test.py`."""
from collections import namedtuple
from pathlib import Path
from unittest import TestCase, main, mock
import subprocess, sys, tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import prepare

Usage = namedtuple('Usage', 'total used free')


class Prepare(TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.game = self.root/'game'
        self.game.mkdir()
        (self.game/'Sacred.exe').touch()
        (self.root/'opensacred-convert.exe').touch()
        (self.root/'opensacred-convert.exe').with_name('ffmpeg.exe').touch()
        self.out = self.root/'conversion'/'assets'
        self.encoders = 'libopus libsvtav1'
        self.made = prepare.NEEDED
        self.code = 0
        self.free = 20 << 30
        self.runs = 0

    def ran(self, command, **_):
        if '-encoders' in command:
            return subprocess.CompletedProcess(command, 0, self.encoders)
        self.runs += 1
        self.assertEqual(command[1:4], ['all', '--game-dir', self.game])
        for folder in (command[5], command[7]):
            folder.mkdir(parents=True, exist_ok=True)
        for name in self.made:
            (self.out/(name+'.zip')).touch()
        return subprocess.CompletedProcess(command, self.code)

    def prepare(self):
        skin = mock.Mock()
        with mock.patch.object(prepare.subprocess, 'run', self.ran), \
             mock.patch.object(prepare.shutil, 'disk_usage', lambda _: Usage(0, 0, self.free)), \
             mock.patch.dict(sys.modules, skin=skin), mock.patch('builtins.print'):
            prepare.main(self.root, self.game)
        skin.install.assert_called_once_with(self.root/'conversion')

    def refused(self, told):
        with self.assertRaises(SystemExit) as stop:
            self.prepare()
        self.assertIn(told, str(stop.exception))

    def test_converts(self):
        self.prepare()

    def test_goes_on_after_a_run_broken_off(self):
        self.made, self.code = ('data', 'world'), 1
        self.refused('Conversion failed')
        self.made, self.code = prepare.NEEDED, 0
        self.prepare()
        self.assertEqual(self.runs, 2)

    def test_leaves_finished_archives_alone(self):
        self.prepare()
        (self.root/'conversion'/'masters').rmdir()
        self.refused('already holds')
        self.assertEqual(self.runs, 1)

    def test_refuses_before_the_conversion(self):
        self.encoders = 'libopus'
        self.refused('libsvtav1')
        self.encoders, self.free = 'libopus libsvtav1', 1 << 30
        self.refused('free 10.0 GB more')
        (self.game/'Sacred.exe').unlink()
        self.refused('Sacred.exe')
        self.assertEqual(self.runs, 0)


if __name__ == '__main__':
    main()
