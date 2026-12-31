#!/usr/bin/env python3
"""Tests of tools/game/remote.py's worktree-keyed port lookup (#1397, #5873): the key of a worktree's record as the
game makes it, isolated ports per worktree without CLAUDE_CODE_SESSION_ID, stale PID cleanup, `--worktree` /
`OPENSACRED_WORKTREE` resolution, wait polling for a late record, and state/event formatting.

Example
  uv run python -I -m unittest discover -s tools/game -p "test_*.py"

Dependencies: the standard library.
"""
import json, os, subprocess, sys, tempfile, unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import remote  # noqa: E402


class Key(unittest.TestCase):
    def test_a_worktree_keys_its_record_as_the_game_does(self):
        # crates/opensacred-game's remote.rs expects the same key.
        key = remote.record_key(r'c:\users\dev\opensacred')
        self.assertEqual(key, 'wt-6bacac6e8af29895')
        if os.name == 'nt':
            self.assertEqual(remote.record_key('C:/Users/Dev/OpenSacred/'), key)


class GamePort(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.records = self.dir.name

    def tearDown(self):
        self.dir.cleanup()

    def record(self, directory, port, pid=None):
        path = os.path.join(self.records, remote.record_key(directory) + '.port')
        with open(path, 'w', encoding='utf-8', newline='') as f:
            json.dump({'port': port, 'pid': os.getpid() if pid is None else pid, 'dir': directory}, f)
            f.write('\n')
        return path

    def test_two_worktrees_each_find_their_own_port(self):
        wt1 = os.path.join(self.dir.name, 'wt1')
        wt2 = os.path.join(self.dir.name, 'wt2')
        os.makedirs(os.path.join(wt1, '.git'))
        os.makedirs(os.path.join(wt2, '.git'))
        self.record(wt1, 50001)
        self.record(wt2, 50002)
        port1, found1 = remote.game_port(wt1, self.records)
        port2, found2 = remote.game_port(wt2, self.records)
        self.assertEqual(port1, 50001)
        self.assertIn('wt1', found1)
        self.assertEqual(port2, 50002)
        self.assertIn('wt2', found2)

    def test_a_nested_subdirectory_resolves_to_its_worktree_root(self):
        wt = os.path.join(self.dir.name, 'wt-linked')
        nested = os.path.join(wt, 'crates', 'opensacred-game')
        os.makedirs(nested)
        Path(wt, '.git').write_text('gitdir: ../main/.git/worktrees/wt-linked\n', encoding='utf-8')
        self.record(wt, 50003)
        self.assertEqual(remote.worktree_root(nested), wt)
        self.assertEqual(remote.game_port(nested, self.records)[0], 50003)

    def test_env_worktree_finds_another_worktrees_game(self):
        wt = os.path.join(self.dir.name, 'wt-env')
        os.makedirs(os.path.join(wt, '.git'))
        self.record(wt, 50004)
        with mock.patch.dict(os.environ, {'OPENSACRED_WORKTREE': wt}):
            self.assertEqual(remote.game_port(records=self.records)[0], 50004)

    def test_a_worktree_with_no_game_falls_back_to_15702(self):
        wt = os.path.join(self.dir.name, 'wt-empty')
        os.makedirs(os.path.join(wt, '.git'))
        self.assertEqual(remote.game_port(wt, self.records), (remote.PORT, None))

    def test_a_stale_record_whose_process_exited_is_removed(self):
        gone = subprocess.Popen([sys.executable, '-I', '-c', 'pass'])
        gone.wait()
        wt = os.path.join(self.dir.name, 'wt-stale')
        os.makedirs(os.path.join(wt, '.git'))
        path = self.record(wt, 50005, pid=gone.pid)
        self.assertEqual(remote.game_port(wt, self.records), (remote.PORT, None))
        self.assertFalse(os.path.exists(path))


class Wait(unittest.TestCase):
    def poll(self, port, ports):
        """The ports that a wait for the menu polls, given `port`, of a game that answers on the ports `ports`."""
        polled = []

        def call(port, method, params=None):
            polled.append(port)
            if port not in ports:
                raise ConnectionError('no game')
            return {'state': 'menu'}

        with mock.patch.object(remote, 'call', call), mock.patch.object(remote.time, 'sleep', lambda _: None):
            snapshot = remote.wait(port, 5, lambda s: s['state'] == 'menu', 'menu')
        self.assertEqual(snapshot, {'state': 'menu'})
        return polled

    def test_a_wait_finds_a_worktrees_game_that_records_its_port_late(self):
        # The game records its port after the client has looked for it (#1442): the first polls find no record and
        # take the default port, the next its own.
        found = iter([remote.PORT, remote.PORT, 50001])
        self.assertEqual(self.poll(lambda: next(found), {50001}), [remote.PORT, remote.PORT, 50001])

    def test_a_wait_polls_a_port_given_as_it_is(self):
        self.assertEqual(self.poll(50001, {50001}), [50001])


class Events(unittest.TestCase):
    STRIKE = {'seq': 7, 'time': 12.5, 'kind': 'fight', 'name': 'strike', 'attacker': '12v1', 'defender': '3v1',
              'damage': 4, 'missed': False, 'through': {'physical': 4.0}}

    def test_an_events_fields_match_as_json_writes_them(self):
        self.assertTrue(remote.matches(self.STRIKE, ['attacker=12v1', 'missed=false', 'damage=4']))
        self.assertTrue(remote.matches(self.STRIKE, []))
        self.assertFalse(remote.matches(self.STRIKE, ['damage=5']))
        self.assertFalse(remote.matches(self.STRIKE, ['level=1']))
        self.assertTrue(remote.matches({'sector': [50, 39]}, ['sector=[50,39]']))

    def test_an_events_line_gives_its_number_time_kind_name_and_fields(self):
        self.assertEqual(remote.event_line(self.STRIKE),
                         '7    12.500 fight strike {"attacker":"12v1","defender":"3v1","damage":4,"missed":false,'
                         '"through":{"physical":4.0}}')

    def test_a_wait_for_an_event_starts_from_the_next_one_and_skips_the_others(self):
        asked = []

        def call(port, method, params=None):
            asked.append(params)
            if params == {'limit': 0}:
                return {'last': 6, 'events': []}
            return {'last': 8, 'events': [dict(self.STRIKE, damage=2), dict(self.STRIKE, seq=8)]}

        with mock.patch.object(remote, 'call', call), mock.patch.object(remote.time, 'sleep', lambda _: None):
            event = remote.wait_event(50001, 'fight', 'strike', ['damage=4'], None, 5)
        self.assertEqual(event['seq'], 8)
        self.assertEqual(asked, [{'limit': 0}, {'after': 7, 'kinds': ['fight']}])


class Lines(unittest.TestCase):
    def test_the_state_names_the_difficulty_where_the_snapshot_has_one(self):
        # The original's host puts it in its snapshot of a game, as the game does (#4612).
        snapshot = {'version': '2.28', 'fps': 25.0, 'frame_ms': 40.0, 'slowest_ms': 41.0, 'state': 'game',
                    'clock': ['08:13', 'day'], 'zoom': 1.0, 'npcs': 3, 'objects': 9, 'entities': 9, 'ready': True}
        self.assertEqual(remote.lines(snapshot)[2], '08:13 day  zoom 1.00')
        snapshot['difficulty'] = 'silver'
        self.assertEqual(remote.lines(snapshot)[2], '08:13 day  difficulty silver  zoom 1.00')


class LogAudit(unittest.TestCase):
    def test_read_log_file_parses_levels_and_multiline_continuations(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, 'game.log')
            Path(path).write_text(
                '    0.125 INFO  opensacred_game::main: started\n'
                '    1.500 WARN  opensacred_game::npcs: first line\n'
                '          second line\n'
                '    2.750 ERROR opensacred_game::scripts: lua boom\n',
                encoding='utf-8',
                newline='\n',
            )
            records = remote.read_log_file(path)
        self.assertEqual(len(records), 3)
        self.assertEqual(records[1]['level'], 'WARN')
        self.assertEqual(records[1]['target'], 'opensacred_game::npcs')
        self.assertEqual(records[1]['message'], 'first line\nsecond line')
        self.assertEqual(records[2]['level'], 'ERROR')
        self.assertEqual(records[2]['message'], 'lua boom')
        self.assertEqual(remote.read_log_file(os.path.join(tempfile.gettempdir(), 'no-such-log-file.log')), [])

    def test_audit_logs_separates_errors_warnings_and_honors_allowlists(self):
        records = [
            {'level': 'INFO', 'target': 'a', 'message': 'ok'},
            {'level': 'WARN', 'target': 'wgpu', 'message': 'benign'},
            {'level': 'WARN', 'target': 'opensacred_game::npcs', 'message': 'real warn'},
            {'level': 'ERROR', 'target': 'opensacred_game::command', 'message': 'bad cmd: refused'},
            {'level': 'ERROR', 'target': 'opensacred_game::scripts', 'message': 'script failed'},
        ]
        errors, warnings = remote.audit_logs(
            records,
            allow_errors=(('opensacred_game::command', r'^bad cmd: '),),
            allow_warnings=(('wgpu', r'benign'),),
        )
        self.assertEqual([r['message'] for r in errors], ['script failed'])
        self.assertEqual([r['message'] for r in warnings], ['real warn'])
        formatted = remote.format_log_audit(errors, warnings)
        self.assertIn('ERROR logs (1):', formatted)
        self.assertIn('WARN logs (1):', formatted)


class CoverageFile(unittest.TestCase):
    def test_coverage_args_and_ron_round_trip_merge(self):
        self.assertEqual(remote.coverage_args(None), [])
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, 'sub', 'cov.ron')
            args = remote.coverage_args(path)
            self.assertEqual(args, ['--coverage', os.path.abspath(path)])
            self.assertTrue(os.path.isdir(os.path.dirname(path)))
            remote.merge_coverage_report(path, {'categories': [
                {'category': 'arts', 'run': ['1071', '18']},
                {'category': 'empty', 'run': []},
            ]})
            remote.merge_coverage_report(path, {'categories': [
                {'category': 'arts', 'run': ['18', '25']},
                {'category': 'creatures', 'run': ['76']},
            ]})
            merged = remote.read_coverage_ron(path)
            self.assertEqual(merged, {'arts': {'1071', '18', '25'}, 'creatures': {'76'}})
            raw = Path(path).read_bytes()
            self.assertNotIn(b'\r', raw)

    def test_live_coverage_starts_and_flushes_via_remote(self):
        calls = []

        def fake_call(port, method, params=None):
            calls.append((port, method, params))
            if params and params.get('format') == 'json':
                return {'output': {'categories': [{'category': 'arts', 'run': ['1071']}]}}
            return {'output': ['coverage on']}

        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(remote, 'call', fake_call):
            path = os.path.join(tmp, 'cov.ron')
            remote.start_live_coverage(15702, path)
            remote.flush_live_coverage(15702, path)
            self.assertEqual(remote.read_coverage_ron(path), {'arts': {'1071'}})
        self.assertEqual(calls[0], (15702, 'opensacred/exec', {'line': 'coverage on'}))
        self.assertEqual(calls[1], (15702, 'opensacred/exec', {'line': 'coverage', 'format': 'json'}))


if __name__ == '__main__':
    unittest.main()
