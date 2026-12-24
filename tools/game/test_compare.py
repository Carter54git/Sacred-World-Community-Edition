#!/usr/bin/env python3
"""Tests of tools/game/compare.py's reading of the game's side from the JSON of `creatures` and `stats` (#5743), which
need neither game: the fields the original's lines give, and the fight values that the comparison takes.

Example
  uv run python -I -m unittest discover -s tools/game -p "test_*.py"

Dependencies: the standard library.
"""
import sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import compare  # noqa: E402

CREATURES = {
    'radius': 10,
    'creatures': [
        {'id': '41v3', 'type': 76, 'cell': [3383, 2520], 'inside': None, 'health': [30, 52], 'level': 4,
         'hostile': True, 'awake': True, 'fighting': False, 'rank': 'champion', 'dying': False, 'dialogue': False,
         'target': None},
        {'id': '42v1', 'type': 297, 'cell': [3378, 2517], 'inside': 'floor 2', 'health': [91, 91], 'level': 5,
         'hostile': False, 'awake': False, 'fighting': False, 'rank': 'levelled', 'dying': False, 'dialogue': True,
         'target': '41v3'},
        {'id': '43v1', 'type': 12, 'cell': [3380, 2519], 'inside': None, 'health': None, 'level': 1,
         'hostile': False, 'awake': False, 'fighting': False, 'rank': 'common', 'dying': False, 'dialogue': False,
         'target': None},
    ],
}

STATS = {
    'id': '41v3', 'type': 76, 'level': 4, 'health': [30, 52], 'rank': 'champion', 'attributes': None,
    'combat': {
        'attack': 37.5, 'defence': 31.25, 'damage': [[4.5, 6.0], [0.0, 0.0], [1.0, 2.0], [0.0, 0.5]],
        'resistances': [10.0, 0.0, 5.5, 2.0],
        'multipliers': {'damage': [1.0] * 4, 'resistances': [1.0] * 4, 'spells': [1.0] * 4},
        'speed': 120.0,
    },
    'effects': [],
}


class Game(compare.Game):
    """A game that answers each command's JSON from a table, and records the calls."""

    def __init__(self, answers):
        super().__init__('the game', 0)
        self.answers, self.calls = answers, []

    def call(self, method, params=None):
        self.calls.append((method, params))
        return {'output': self.answers[params['line']]}


class Creatures(unittest.TestCase):
    def test_the_games_json_gives_the_fields_of_the_originals_lines(self):
        game = Game({'creatures 10': CREATURES})
        self.assertEqual(game.creatures(10), [
            {'type': 76, 'cell': (3383, 2520), 'floor': None, 'health': 30, 'most': 52, 'level': 4,
             'side': 'hostile', 'rank': 'champion'},
            {'type': 297, 'cell': (3378, 2517), 'floor': 2, 'health': 91, 'most': 91, 'level': 5,
             'side': 'peaceful', 'rank': None},
        ])
        self.assertEqual(game.calls, [('opensacred/exec', {'line': 'creatures 10', 'format': 'json'})])


class Stats(unittest.TestCase):
    def test_the_games_json_gives_the_values_compared(self):
        game = Game({'stats 41v3': STATS, 'stats': {**STATS, 'id': None, 'combat': None}})
        self.assertEqual(game.stats('41v3'), {
            'most': 52.0, 'A': 37.5, 'D': 31.25, 'least': [4.5, 0.0, 1.0, 0.0], 'most damage': [6.0, 0.0, 2.0, 0.5],
            'resistances': [10.0, 0.0, 5.5, 2.0], 'speed': 120.0})
        self.assertEqual(game.stats(), {'most': 52.0})

    def test_a_tenth_more_than_the_original_differs(self):
        ours = compare.game_stats(STATS)
        self.assertEqual(compare.differences(ours, {**ours, 'A': 37.45}), [])
        self.assertEqual(compare.differences(ours, {**ours, 'A': 37.35}), ['A 37.5 / 37.35'])


if __name__ == '__main__':
    unittest.main()
