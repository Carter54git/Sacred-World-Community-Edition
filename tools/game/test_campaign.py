#!/usr/bin/env python3
"""Unit tests for tools/game/campaign.py (#7218): quest metadata parsing, quest-graph inspection,
dialogue button selection, bounded quest solver states (PASS, FAIL, NEEDS_MANUAL), save/load
checkpoint verification, report generation, and log audit failure handling.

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
import campaign  # noqa: E402


SYNTHETIC_INDEX = """(
    functions: {},
    leads: {
        "lead_gate": Cell(3240, 2530, 0),
    },
    places: {
        "pos_giver": [
            3200,
            2500,
        ],
        "pos_target": [3220, 2510, 0],
    },
    quest_names: {
        "q_main": 1,
        "q_side": 151,
    },
    trigger_patches: [
        ("tp_bridge", (3230, 2520, 0)),
    ],
)
"""

SYNTHETIC_QUEST_151 = """local F = {}
F["QIS_Trigger151"] = function()
    if test { _60 = 1 } then
        quest_compass_pos { _04 = "pos_giver" }
        npc_goto { _01 = "bandit_chief", _04 = { 3237, 2514, 0 } }
        set_on_kill { _01 = "bandit_chief" }
        set_on_collect { _05 = 4053 }
        set_timer { _05 = 10 }
        return true
    end
    return false
end
F["Dialog:giver151"] = function()
    set_button { _01 = { "res:1024", "accept151" } }
    set_button { _01 = "decline151" }
end
F["QIS_OnLose151"] = function()
    lose_quest { _05 = 151 }
end
return F
"""


class FakeSession:
    """In-memory mock of `campaign.GameSession` for deterministic solver unit tests."""

    def __init__(self, quests_seq, answers=None, creatures=None, unsaved=None, log_errors=None, compass=None):
        self.quests_seq = list(quests_seq)
        self.quest_idx = 0
        self.answers = list(answers or [])
        self.creatures = list(creatures or [])
        self.unsaved = list(unsaved or [])
        self.log_errors = list(log_errors or [])
        self.compass = compass if compass is not None else {'main': None, 'side': None}
        self.ran = []
        self._drains = 0

    def state(self):
        return {'state': 'game', 'ready': True, 'compass': self.compass}

    def wait_ready(self, timeout=120):
        return self.state()

    def exec(self, line, fmt='text', timeout=120):
        self.ran.append(line)
        if line.startswith(('quest ', 'answer', 'kill ', 'talk ')):
            if self.quest_idx + 1 < len(self.quests_seq):
                self.quest_idx += 1
        return [f'ok: {line}']

    def exec_json(self, line, timeout=120):
        self.ran.append(line)
        if line == 'quests':
            return self.quests_seq[min(self.quest_idx, len(self.quests_seq) - 1)]
        if line == 'answer':
            return self.answers.pop(0) if self.answers else {'buttons': []}
        if line.startswith('answer '):
            if self.quest_idx + 1 < len(self.quests_seq):
                self.quest_idx += 1
            return {'chosen': int(line.split()[1])}
        if line.startswith('creatures'):
            return {'creatures': self.creatures}
        if line.startswith('unsaved'):
            return {'creatures': self.unsaved}
        if line.startswith('quest '):
            if self.quest_idx + 1 < len(self.quests_seq):
                self.quest_idx += 1
            return {'quest': int(line.split()[-1]), 'flags': 1}
        return {}

    def exec_batch(self, lines, fmt='text', stop_on_error=True, timeout=120):
        for l in lines:
            self.exec(l, fmt=fmt)
        return {'results': [{'ok': True} for _ in lines]}

    def drain_new_errors(self):
        self._drains += 1
        if self._drains == 1:
            return []
        errs = list(self.log_errors)
        self.log_errors.clear()
        return errs


class ParseTests(unittest.TestCase):
    def test_parse_tree_extracts_cells_archetypes_dependencies_and_buttons(self):
        with tempfile.TemporaryDirectory() as tmp:
            tree_dir = Path(tmp) / 'netscript' / 'type_npc_seraphim'
            (tree_dir / 'quests').mkdir(parents=True)
            (tree_dir / 'index.ron').write_text(SYNTHETIC_INDEX, encoding='utf-8')
            (tree_dir / 'quests' / '151.luau').write_text(SYNTHETIC_QUEST_151, encoding='utf-8')

            index_data, quests = campaign.parse_tree(tmp, 'type_npc_seraphim')
            self.assertEqual(index_data['places']['pos_giver'], [3200, 2500])
            self.assertEqual(index_data['places']['lead_gate'], [3240, 2530])
            self.assertIn(151, quests)
            q = quests[151]
            self.assertFalse(q.is_main)
            self.assertTrue(q.has_lose)
            self.assertIn([3200, 2500], q.cells)
            self.assertIn([3237, 2514], q.cells)
            self.assertEqual(q.button_outcomes['dialog:giver151'][0]['target'], 'accept151')
            self.assertIn('bandit_chief', q.npcs)
            self.assertIn(4053, q.items)
            self.assertEqual(q.depends_on, [1])
            for expected in ('talk', 'kill', 'collect', 'timer', 'choice', 'chain'):
                self.assertIn(expected, q.archetypes)

    def test_choose_button_prefers_accept_over_decline(self):
        buttons = [
            {'index': 1, 'label': 'No', 'function': 'decline151'},
            {'index': 2, 'label': 'Yes', 'function': 'accept151'},
        ]
        self.assertEqual(campaign.choose_button(buttons), 2)

    def test_cmd_inspect_writes_quest_graph_json(self):
        with tempfile.TemporaryDirectory() as tmp:
            tree_dir = Path(tmp) / 'assets-src' / 'netscript' / 'type_npc_seraphim'
            (tree_dir / 'quests').mkdir(parents=True)
            (tree_dir / 'index.ron').write_text(SYNTHETIC_INDEX, encoding='utf-8')
            (tree_dir / 'quests' / '151.luau').write_text(SYNTHETIC_QUEST_151, encoding='utf-8')
            out_dir = Path(tmp) / 'out'
            rc = campaign.main([
                'inspect',
                '--campaign', 'ancaria',
                '--assets-src', str(Path(tmp) / 'assets-src'),
                '--out', str(out_dir),
            ])
            self.assertEqual(rc, 0)
            graph = json.loads((out_dir / 'quest-graph.json').read_text(encoding='utf-8'))
            self.assertEqual(graph['side_quests'], [151])


class SolverTests(unittest.TestCase):
    def meta_151(self):
        return campaign.QuestMeta(
            quest_id=151,
            tree='type_npc_seraphim',
            is_main=False,
            archetypes=['talk', 'kill'],
            cells=[[3200, 2500]],
            npcs=['giver'],
        )

    def test_drive_quest_passes_via_talk_answer_and_save_load(self):
        seq = [
            {'quests': [{'quest': 151, 'flags': 0, 'set_up': False, 'active': False, 'done': False, 'won': False, 'lost': False}], 'timers': []},
            {'quests': [{'quest': 151, 'flags': 5, 'set_up': True, 'active': True, 'done': False, 'won': False, 'lost': False}], 'timers': []},
            {'quests': [{'quest': 151, 'flags': 5, 'set_up': True, 'active': True, 'done': False, 'won': False, 'lost': False}], 'timers': []},
            {'quests': [{'quest': 151, 'flags': 7, 'set_up': True, 'active': False, 'done': True, 'won': True, 'lost': False}], 'timers': []},
        ]
        sess = FakeSession(
            seq,
            answers=[{'buttons': [{'index': 1, 'label': 'Accept', 'function': 'accept151'}]}],
            creatures=[
                {'id': '10v0', 'dialogue': True, 'hostile': False, 'health': None},
            ],
            compass={'main': {'quest': 151, 'cell': [3200, 2500]}, 'side': None},
        )
        res = campaign.drive_quest(sess, self.meta_151(), max_steps=6, save_load=True)
        self.assertEqual(res['status'], campaign.PASS)
        self.assertTrue(any(c.startswith('answer 1') for c in sess.ran))
        self.assertTrue(any(c.startswith('save q-151-mid') for c in sess.ran))
        self.assertTrue(any(c.startswith('load q-151-mid') for c in sess.ran))

    def test_drive_quest_fails_on_unsaved_creature_leak_at_checkpoint(self):
        # Creatures with empty `components` must NOT fail the checkpoint.
        seq_ok = [
            {'quests': [{'quest': 151, 'flags': 5, 'set_up': True, 'active': True, 'done': False, 'won': False, 'lost': False}], 'timers': []},
            {'quests': [{'quest': 151, 'flags': 7, 'set_up': True, 'active': False, 'done': True, 'won': True, 'lost': False}], 'timers': []},
        ]
        sess_ok = FakeSession(seq_ok, unsaved=[{'id': '10v0', 'components': []}], creatures=[{'id': '10v0', 'dialogue': True, 'hostile': False}])
        res_ok = campaign.drive_quest(sess_ok, self.meta_151(), max_steps=4, save_load=True)
        self.assertEqual(res_ok['status'], campaign.PASS)

        seq = [
            {'quests': [{'quest': 151, 'flags': 5, 'set_up': True, 'active': True, 'done': False, 'won': False, 'lost': False}], 'timers': []},
        ]
        sess = FakeSession(seq, unsaved=[{'id': '99v0', 'components': ['Extra']}])
        res = campaign.drive_quest(sess, self.meta_151(), max_steps=4, save_load=True)
        self.assertEqual(res['status'], campaign.FAIL)
        self.assertIn('unsaved creatures', res['reason'])

    def test_drive_quest_marks_needs_manual_when_stalled_without_errors(self):
        seq = [
            {'quests': [{'quest': 151, 'flags': 5, 'set_up': True, 'entered': True, 'active': True, 'done': False, 'won': False, 'lost': False}], 'timers': []},
        ]
        sess = FakeSession(seq)
        res = campaign.drive_quest(sess, self.meta_151(), max_steps=4, save_load=False)
        self.assertEqual(res['status'], campaign.NEEDS_MANUAL)

    def test_drive_quest_fails_on_error_log_even_if_completed(self):
        seq = [
            {'quests': [{'quest': 151, 'flags': 7, 'set_up': True, 'active': False, 'done': True, 'won': True, 'lost': False}], 'timers': []},
        ]
        sess = FakeSession(seq, log_errors=[{'level': 'ERROR', 'target': 'opensacred_game::scripts', 'message': 'boom'}])
        res = campaign.drive_quest(sess, self.meta_151(), max_steps=4)
        self.assertEqual(res['status'], campaign.FAIL)
        self.assertIn('boom', res['reason'])

    def test_write_report_and_finalize_logs_detect_errors(self):
        with tempfile.TemporaryDirectory() as tmp:
            results = [
                {'quest_id': 1, 'status': campaign.PASS, 'archetypes': ['talk'], 'reason': 'ok'},
                {'quest_id': 151, 'status': campaign.NEEDS_MANUAL, 'archetypes': ['choice'], 'reason': 'branch'},
            ]
            rpath, spath = campaign.write_report(tmp, {'campaign': 'ancaria', 'mode': 'side-quests', 'quests': results})
            self.assertTrue(os.path.exists(rpath))
            summary = Path(spath).read_text(encoding='utf-8')
            self.assertIn('PASS: 1  FAIL: 0  NEEDS_MANUAL: 1', summary)
            self.assertNotIn('\r', summary)

            (Path(tmp) / 'game.log').write_text('  1.000 ERROR opensacred_game::scripts: bad call\n', encoding='utf-8')
            self.assertEqual(campaign.finalize_logs(tmp, results), 1)
            (Path(tmp) / 'game.log').write_text('  1.000 INFO  opensacred_game::scripts: fine\n', encoding='utf-8')
            self.assertEqual(campaign.finalize_logs(tmp, results), 0)

    def test_game_session_remote_wire_contract(self):
        calls = []

        def fake_call(port, method, params=None):
            calls.append((port, method, params))
            if method == 'opensacred/exec':
                return {'output': {'quests': []}}
            if method == 'opensacred/logs':
                return [
                    {'sequence': 10, 'level': 'INFO', 'target': 't', 'message': 'ok'},
                    {'sequence': 11, 'level': 'ERROR', 'target': 'opensacred_game::scripts', 'message': 'fail'},
                ]
            return {}

        orig = campaign.remote.call
        campaign.remote.call = fake_call
        try:
            sess = campaign.GameSession(port=19999)
            out = sess.exec_json('quests')
            self.assertEqual(out, {'quests': []})
            errs = sess.drain_new_errors()
            self.assertEqual(len(errs), 1)
            self.assertEqual(errs[0]['message'], 'fail')
            self.assertEqual(sess.log_cursor, 12)
        finally:
            campaign.remote.call = orig


if __name__ == '__main__':
    unittest.main()
