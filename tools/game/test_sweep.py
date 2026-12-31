#!/usr/bin/env python3
"""Unit tests for tools/game/sweep.py (#7217): RON table parsers, greedy 3x3 sector cover,
tooltip/stats assertions, GameSession remote wire contract, all 8 sweep runners (PASS & FAIL
paths), report generation, and log audit enforcement without requiring game files.

Example:
  uv run python -I -m unittest discover -s tools/game -p "test_*.py"

Dependencies: the standard library.
"""
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sweep  # noqa: E402


SYNTHETIC_WEAPONS = """[(
    id: 925,
    parent: 0,
    name: "",
), (
    id: 4053,
    parent: 0,
    name: "",
)]
"""

SYNTHETIC_ITEMS = """[(
    slot: 100,
    kind: 2,
    class: 5,
    subclass: 0,
    name: "POTION.GRN",
    texture: 0,
    sprite: 0,
    byte_03: 0,
    words_08: (0, 0),
    words_14: (0, 0, 0, 0, 0, 0, 589824, 0),
), (
    slot: 200,
    kind: 2,
    class: 5,
    subclass: 0,
    name: "RING.GRN",
    texture: 0,
    sprite: 0,
    byte_03: 0,
    words_08: (0, 0),
    words_14: (0, 0, 0, 0, 0, 0, 655360, 0),
)]
"""

SYNTHETIC_SETS = """[(
    slot: 1,
    items: [4053, 4050],
    hash: 1,
    bytes: (2, 1, 0, 0),
), (
    slot: 23,
    items: [5101, 5102],
    hash: 2,
    bytes: (2, 23, 0, 0),
)]
"""

SYNTHETIC_CREATURES = """[(
    id: 0,
    class: 0,
    flags: 0,
    experience: (0, 0),
    base: (10, 10, 10, 10, 10, 10),
    skills: (0, 0),
    skills_extra: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
), (
    id: 1,
    class: 1,
    flags: 0,
    experience: (0, 0),
    base: (22, 19, 25, 22, 22, 17),
    skills: (14, 2),
    skills_extra: (14, 2, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
), (
    id: 76,
    class: 4,
    flags: 0,
    experience: (100, 100),
    base: (15, 15, 10, 10, 10, 10),
    skills: (0, 0),
    skills_extra: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
)]
"""

SYNTHETIC_ARTS = """(
    spells: [(
        id: 1,
        launch: 3,
        effects: ((0, 0), (15, 5), (0, 0)),
        values: ((80, 10), (0, 0)),
        classes: 4,
    ), (
        id: 2,
        launch: 2,
        effects: ((0, 0), (10, 15)),
        classes: 1,
    )],
    weapon_arts: [(
        id: 1070,
        launch: 1,
        factor: (1.0, 0.2),
        classes: 1,
    )],
)
"""

SYNTHETIC_WORLD = """(
    sectors: [
        (x: 10, y: 10, id: 1, file: "sectors/10-10.sector", music: 0, area: 1, dungeon: false),
        (x: 11, y: 10, id: 2, file: "sectors/11-10.sector", music: 0, area: 1, dungeon: false),
        (x: 12, y: 10, id: 3, file: "sectors/12-10.sector", music: 0, area: 1, dungeon: false),
        (x: 10, y: 11, id: 4, file: "sectors/10-11.sector", music: 0, area: 1, dungeon: false),
        (x: 11, y: 11, id: 5, file: "sectors/11-11.sector", music: 0, area: 1, dungeon: false),
        (x: 12, y: 11, id: 6, file: "sectors/12-11.sector", music: 0, area: 1, dungeon: false),
        (x: 45, y: 0, id: 7, file: "sectors/45-0.sector", music: 0, area: 56, dungeon: true),
    ],
)
"""


def base_stats(level=1, attack=10.0, health=100.0):
    return {
        'id': None,
        'type': 1,
        'level': level,
        'health': [health, health],
        'rank': 'common',
        'attributes': [20, 20, 20, 20, 20, 20],
        'combat': {
            'attack': attack,
            'defence': 10.0,
            'damage': [[5.0, 10.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]],
            'resistances': [5.0, 5.0, 5.0, 5.0],
            'speed': 100.0,
        },
        'effects': [],
    }


class FakeSession:
    """In-memory mock of `sweep.GameSession` for deterministic unit tests of all 8 sweep runners."""

    def __init__(self, *, drift_on_unequip=False, bad_tooltip=False, unsaved_leaks=None, log_errors=None):
        self.drift_on_unequip = drift_on_unequip
        self.bad_tooltip = bad_tooltip
        self.unsaved_leaks = list(unsaved_leaks or [])
        self.pending_errors = list(log_errors or [])
        self.ran = []
        self.keys = []
        self.worn = {}
        self.pack_items = []
        self.skills = {}
        self.level = 1
        self.difficulty = 'bronze'
        self.exported = {}
        self.saved = {}
        self._drained_baseline = False

    def state(self):
        return {'state': 'game', 'ready': True, 'difficulty': self.difficulty}

    def wait_ready(self, timeout=120):
        return self.state()

    def wait_menu(self, timeout=60):
        return {'state': 'menu'}

    def send_key(self, name, hold=1):
        self.keys.append((name, hold))
        return {}

    def drain_new_errors(self):
        if not self._drained_baseline:
            self._drained_baseline = True
            return []
        out = list(self.pending_errors)
        self.pending_errors.clear()
        return out

    def _stats(self):
        atk = 10.0 + len(self.worn) * 5.0 + (2.0 if self.drift_on_unequip and self.ran and 'wear --off' in self.ran[-1] else 0.0)
        return base_stats(level=self.level, attack=atk)

    def _run_one(self, line):
        self.ran.append(line)
        parts = line.split()
        cmd = parts[0]
        if cmd == 'new-game':
            self.worn.clear()
            self.pack_items.clear()
            self.skills.clear()
            self.level = 1
            self.difficulty = 'bronze'
            if '--difficulty' in parts:
                self.difficulty = parts[parts.index('--difficulty') + 1]
            if '--chosen' in parts:
                slot = int(parts[parts.index('--chosen') + 1])
                if slot in self.exported:
                    self.level, self.skills = self.exported[slot]
            return {'ok': True, 'output': ['started']}
        if cmd == 'level':
            self.level = int(parts[1])
            return {'ok': True, 'output': [f'level {self.level}']}
        if cmd == 'export':
            slot = int(parts[1])
            self.exported[slot] = (self.level, dict(self.skills))
            return {'ok': True, 'output': [f'exported {slot}']}
        if cmd == 'save':
            self.saved[parts[1]] = (dict(self.worn), list(self.pack_items), dict(self.skills), self.level)
            return {'ok': True, 'output': ['saved']}
        if cmd == 'load':
            if parts[1] in self.saved:
                w, p, sk, lvl = self.saved[parts[1]]
                self.worn, self.pack_items, self.skills, self.level = dict(w), list(p), dict(sk), lvl
            return {'ok': True, 'output': ['loaded']}
        if cmd == 'stats':
            return {'ok': True, 'output': self._stats()}
        if cmd == 'wear':
            if len(parts) == 1:
                return {'ok': True, 'output': {'worn': [{'slot': s, 'type': t} for s, t in self.worn.items()]}}
            if parts[1] == '--off':
                slot = int(parts[2])
                self.worn.pop(slot, None)
                return {'ok': True, 'output': {'worn': [{'slot': s, 'type': t} for s, t in self.worn.items()], 'stats': self._stats()}}
            wid = int(parts[1])
            slot = 12 if wid < 4000 else (1 + (wid % 6))
            self.worn[slot] = wid
            return {'ok': True, 'output': {'worn': [{'slot': s, 'type': t} for s, t in self.worn.items()], 'stats': self._stats()}}
        if cmd == 'pack':
            if len(parts) > 1 and parts[1] == 'clear':
                self.pack_items.clear()
            elif len(parts) > 2 and parts[1] == 'give':
                self.pack_items.append({'key': len(self.pack_items) + 1, 'type': int(parts[2])})
            return {'ok': True, 'output': {'items': list(self.pack_items), 'gold': 0}}
        if cmd == 'socket':
            if '--clear' in parts:
                return {'ok': True, 'output': {'sockets_filled': 0, 'sockets_total': 1}}
            return {'ok': True, 'output': {'sockets_filled': 1, 'sockets_total': 1}}
        if cmd == 'use':
            return {'ok': True, 'output': {'item': int(parts[1]), 'consumed': True}}
        if cmd == 'tooltip':
            kind = parts[1]
            if kind == 'sets':
                active = len(self.worn) >= 2 or len(self.pack_items) >= 2
                plain = ['Set active (2/2)'] if active else []
                return {'ok': True, 'output': {'kind': 'sets', 'plain': plain}}
            line_txt = 'Damage +%d' if self.bad_tooltip else 'Valid tooltip line'
            return {'ok': True, 'output': {'kind': kind, 'plain': [line_txt]}}
        if cmd == 'bonus-list':
            return {'ok': True, 'output': {'raw': '', 'entries': [], 'plain': ['+10 Attack']}}
        if cmd == 'skills':
            if len(parts) > 1 and parts[1] == 'clear':
                self.skills.clear()
            elif len(parts) > 2 and parts[1] == 'learn':
                self.skills[int(parts[2])] = int(parts[3])
            return {'ok': True, 'output': {'skills': [{'slot': i, 'skill': k, 'base': v, 'bonus': 0} for i, (k, v) in enumerate(self.skills.items())]}}
        if cmd == 'arts':
            return {'ok': True, 'output': {'arts': [], 'selected': None}}
        if cmd == 'combos':
            return {'ok': True, 'output': {'combos': []}}
        if cmd == 'spawn':
            return {'ok': True, 'output': {'made': ['42v0'], 'type': int(parts[1]), 'levels': [15]}}
        if cmd == 'creatures':
            return {'ok': True, 'output': {'creatures': [{'id': '42v0', 'hostile': True}]}}
        if cmd == 'unsaved':
            return {'ok': True, 'output': {'creatures': list(self.unsaved_leaks)}}
        if cmd == 'cell-info':
            return {'ok': True, 'output': {'sector': [50, 39], 'cell': [3200, 2500]}}
        if cmd == 'quests':
            return {'ok': True, 'output': {'quests': [{'quest': 1, 'losable': False}, {'quest': 151, 'losable': True}], 'timers': []}}
        if cmd == 'vars':
            return {'ok': True, 'output': {'variables': {'v': 1}}}
        if cmd == 'stage':
            if len(parts) > 2 and parts[1] == 'list':
                return {'ok': True, 'output': {'sets': [{'set': 0, 'items': [925]}]}}
            if len(parts) > 1 and parts[1] == 'poses':
                return {'ok': True, 'output': {'length': 1.0, 'poses': [{'time': 0.0, 'bones': [], 'held': []}]}}
            return {'ok': True, 'output': ['staged']}
        return {'ok': True, 'output': ['ok']}

    def exec(self, line, fmt='text'):
        res = self._run_one(line)
        if not res['ok']:
            raise RuntimeError(res.get('error', 'failed'))
        return res['output']

    def exec_json(self, line):
        return self.exec(line, fmt='json')

    def exec_batch(self, lines, fmt='json', stop_on_error=False):
        results = [self._run_one(l) for l in lines]
        return {'results': results}


class ParserAndHelperTests(unittest.TestCase):
    def test_ron_table_parsers_and_greedy_sector_cover(self):
        with tempfile.TemporaryDirectory() as tmp:
            tdir = Path(tmp) / 'tables'
            wdir = Path(tmp) / 'world'
            tdir.mkdir()
            wdir.mkdir()
            (tdir / 'weapons.ron').write_text(SYNTHETIC_WEAPONS, encoding='utf-8')
            (tdir / 'items.ron').write_text(SYNTHETIC_ITEMS, encoding='utf-8')
            (tdir / 'runes.ron').write_text('[5375, 5376]', encoding='utf-8')
            (tdir / 'item_sets.ron').write_text(SYNTHETIC_SETS, encoding='utf-8')
            (tdir / 'creatures.ron').write_text(SYNTHETIC_CREATURES, encoding='utf-8')
            (tdir / 'arts.ron').write_text(SYNTHETIC_ARTS, encoding='utf-8')
            (wdir / 'world.ron').write_text(SYNTHETIC_WORLD, encoding='utf-8')

            self.assertEqual(sweep.parse_weapons(tmp), [925, 4053])
            items = sweep.parse_items(tmp)
            self.assertEqual(items[100]['category'], sweep.CAT_POTION)
            self.assertEqual(items[200]['category'], sweep.CAT_RING)
            self.assertEqual(sweep.parse_runes(tmp), [5375, 5376])
            sets = sweep.parse_item_sets(tmp)
            self.assertEqual([s['slot'] for s in sets], [1, 23])
            creatures = sweep.parse_creatures(tmp)
            self.assertEqual(len(creatures), 3)
            self.assertEqual(creatures[1]['skills'], [14, 2])
            arts = sweep.parse_arts(tmp)
            self.assertEqual([(s['id'], s['classes']) for s in arts['spells']], [(1, 4), (2, 1)])
            self.assertEqual([(a['id'], a['classes']) for a in arts['arts']], [(1070, 1)])

            sectors = sweep.parse_world_sectors(tmp)
            self.assertEqual(len(sectors), 7)
            cover = sweep.greedy_sector_cover(sectors)
            # The 6 contiguous surface sectors fit inside one 3x3 center + 1 dungeon sector = 2 jumps.
            self.assertEqual(len(cover), 2)
            self.assertIn((45, 0), cover)

    def test_assertions_catch_bad_tooltips_nan_and_stats_drift(self):
        self.assertEqual(sweep.check_tooltip_lines(['Damage +15%']), [])
        self.assertTrue(sweep.check_tooltip_lines(['Broken %d format']))
        self.assertTrue(sweep.check_tooltip_lines(['Value NaN']))
        self.assertTrue(sweep.is_finite_tree({'a': [1.0, 2]}))
        self.assertFalse(sweep.is_finite_tree({'a': [float('nan')]}))
        ok, _ = sweep.stats_equal(base_stats(), base_stats())
        self.assertTrue(ok)
        ok, why = sweep.stats_equal(base_stats(attack=10.0), base_stats(attack=15.0))
        self.assertFalse(ok)
        self.assertIn('attack', why)

    def test_game_session_remote_wire_contract(self):
        calls = []

        def fake_call(port, method, params=None):
            calls.append((port, method, params))
            if method == 'opensacred/exec':
                return {'output': {'stats': 1}}
            if method == 'opensacred/logs':
                return [
                    {'sequence': 4, 'level': 'INFO', 'target': 't', 'message': 'ok'},
                    {'sequence': 5, 'level': 'ERROR', 'target': 'opensacred_game::fight', 'message': 'boom'},
                ]
            return {}

        orig = sweep.remote.call
        sweep.remote.call = fake_call
        try:
            sess = sweep.GameSession(port=19876)
            self.assertEqual(sess.exec_json('stats'), {'stats': 1})
            errs = sess.drain_new_errors()
            self.assertEqual(len(errs), 1)
            self.assertEqual(sess.last_log_seq, 6)
            sess.send_key('Alt', hold=4)
            self.assertEqual(calls[-1], (19876, 'opensacred/input', {'key': 'Alt', 'hold': 4}))
        finally:
            sweep.remote.call = orig


class SweepRunnerTests(unittest.TestCase):
    def test_all_eight_runners_pass_on_clean_session(self):
        sess = FakeSession()
        items_table = {100: {'category': sweep.CAT_POTION}, 200: {'category': sweep.CAT_RING}}
        creatures_table = [{'id': 1, 'class': 1, 'skills': [14, 2], 'skills_extra': [12]}, {'id': 76, 'class': 4, 'skills': [], 'skills_extra': []}]
        arts_table = {'spells': [{'id': 1, 'table': 'spell', 'classes': 1, 'launch': 3}], 'arts': [{'id': 1070, 'table': 'art', 'classes': 1, 'launch': 1}]}
        sectors = [{'x': 10, 'y': 10, 'id': 1, 'area': 1, 'dungeon': False}, {'x': 11, 'y': 10, 'id': 2, 'area': 1, 'dungeon': False}]

        for name, cases in (
            ('items', sweep.run_items_sweep(sess, [925, 4053], items_table, [5375], ['seraphim'], [1], [16], usable_limit=5, grip_check=True)),
            ('sets', sweep.run_sets_sweep(sess, [{'slot': 1, 'items': [4053, 4050]}, {'slot': 23, 'items': [5101, 5102]}], ['seraphim'])),
            ('skills', sweep.run_skills_sweep(sess, creatures_table, ['seraphim'], [1, 30])),
            ('arts', sweep.run_arts_sweep(sess, arts_table, ['seraphim'])),
            ('creatures', sweep.run_creatures_sweep(sess, [0, 76])),
            ('sectors', sweep.run_sectors_sweep(sess, sectors, use_cover=True, edge_checks=True)),
            ('quests', sweep.run_quests_sweep(sess, '', ['seraphim'], campaigns=('ancaria',))),
            ('saves', sweep.run_saves_sweep(sess)),
        ):
            failed = [c for c in cases if c['status'] == sweep.FAIL]
            self.assertEqual(failed, [], f'{name} had unexpected failures: {failed}')

    def test_items_catches_baseline_drift_and_bad_tooltip(self):
        sess = FakeSession(drift_on_unequip=True, bad_tooltip=True)
        cases = sweep.run_items_sweep(sess, [925], {}, [], ['seraphim'], [1], [16], usable_limit=0, grip_check=False)
        failed = [c for c in cases if c['status'] == sweep.FAIL]
        self.assertTrue(any('suspicious token' in c['detail'] for c in failed))
        self.assertTrue(any('stats drift' in c['detail'] for c in failed))

    def test_saves_catches_unsaved_creature_leak(self):
        # Clean creatures with empty `components` must NOT count as leaks.
        clean_sess = FakeSession(unsaved_leaks=[{'id': '1v0', 'components': []}])
        clean_cases = sweep.run_saves_sweep(clean_sess)
        clean_dirty = next(c for c in clean_cases if c['id'] == 'saves:dirty-roundtrip')
        self.assertEqual(clean_dirty['status'], sweep.PASS)

        sess = FakeSession(unsaved_leaks=[{'id': '99v0', 'components': ['Extra']}])
        cases = sweep.run_saves_sweep(sess)
        dirty = next(c for c in cases if c['id'] == 'saves:dirty-roundtrip')
        self.assertEqual(dirty['status'], sweep.FAIL)
        self.assertIn('unsaved creatures', dirty['detail'])

    def test_write_report_and_finalize_run_log_audit(self):
        with tempfile.TemporaryDirectory() as tmp:
            cases = [{'id': 'a', 'status': sweep.PASS, 'detail': 'ok'}]
            rpath, spath = sweep.write_report(tmp, 'items', {'sweep': 'items', 'cases': cases})
            self.assertTrue(os.path.exists(rpath))
            summary = Path(spath).read_text(encoding='utf-8')
            self.assertIn('PASS: 1  FAIL: 0', summary)
            self.assertNotIn('\r', summary)

            sub_dir = Path(tmp) / 'items'
            (sub_dir / 'game.log').write_text('  1.000 ERROR opensacred_game::fight: panic\n', encoding='utf-8')
            self.assertEqual(sweep.finalize_run(str(sub_dir), cases), 1)
            (sub_dir / 'game.log').write_text('  1.000 INFO  opensacred_game::fight: ok\n', encoding='utf-8')
            self.assertEqual(sweep.finalize_run(str(sub_dir), cases), 0)


if __name__ == '__main__':
    unittest.main()
