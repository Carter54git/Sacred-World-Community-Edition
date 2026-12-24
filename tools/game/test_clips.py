"""Tests of clips.py's rules, on poses made here: no game runs.

uv run python -I -m unittest discover -s tools/game -p "test_*.py"
"""

import math
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import clips  # noqa: E402

STILL = [0.0, 0.0, 0.0, 1.0]


def turned(degrees):
    """A rotation of `degrees` about the vertical, as `x`, `y`, `z`, `w`."""
    half = math.radians(degrees) / 2
    return [0.0, math.sin(half), 0.0, math.cos(half)]


def pose(time, hand=(5.0, 10.0, 0.0), hand_rotation=STILL, sword=(6.0, 10.0, 0.0)):
    """A pose of a model 10 units tall: its root, its pelvis and its right hand, which holds a sword."""
    return {
        'time': time,
        'bones': [
            {'name': 'SCENE', 'translation': [0.0, 0.0, 0.0], 'rotation': STILL},
            {'name': 'Bip01', 'translation': [0.0, 10.0, 0.0], 'rotation': STILL},
            {'name': 'Bip01 R Hand', 'translation': list(hand), 'rotation': hand_rotation},
        ],
        'held': [{'item': 1729, 'on': 'right', 'bone': 'Bip01 R Hand', 'translation': list(sword),
                  'rotation': STILL}],
    }


def listed(slots, length=1.0):
    return {'name': 'W_CLIP', 'slots': slots, 'length': length, 'factor': 1.0}


def poses(*posed, length=1.0):
    return {'creature': 76, 'clip': 'W_CLIP', 'length': length, 'poses': list(posed)}


class Rules(unittest.TestCase):
    def test_a_clip_that_plays_nothing_fails(self):
        self.assertEqual(clips.check(listed([1]), None), [('plays', 'the stand shows nothing for it')])

    def test_a_still_loop_of_its_listings_length_passes(self):
        self.assertEqual(clips.check(listed([1]), poses(pose(0.0), pose(0.5), pose(1.0))), [])

    def test_a_length_apart_from_the_listings_fails(self):
        failures = clips.check(listed([95], length=1.25), poses(pose(0.0), pose(1.0)))
        self.assertEqual([rule for rule, _ in failures], ['length'])

    def test_a_loop_that_ends_beyond_its_largest_step_fails_and_an_attack_need_not_close(self):
        # The hand rises by half a unit a pose: its end lies 2 units from its start.
        rising = poses(*(pose(k / 4, hand=(5.0, 10.0 + k / 2, 0.0), sword=(6.0, 10.0 + k / 2, 0.0)) for k in range(5)))
        failures = clips.check(listed([27]), rising)
        self.assertEqual([rule for rule, _ in failures], ['loop'])
        self.assertIn('Bip01 R Hand ends 2.00 units from its start', failures[0][1])
        self.assertEqual(clips.check(listed([79]), rising), [])
        # A swing out and back whose end lies within twice its largest step closes, as a clip's last key before its
        # first.
        swing = [10.0, 12.0, 13.0, 13.5, 13.0]
        closed = poses(*(pose(k / 4, hand=(5.0, y, 0.0), sword=(6.0, y, 0.0)) for k, y in enumerate(swing)))
        self.assertEqual(clips.check(listed([27]), closed), [])

    def test_a_loop_that_ends_turned_beyond_its_largest_turn_fails(self):
        turning = poses(*(pose(k / 4, hand_rotation=turned(3.0 * k)) for k in range(5)))
        failures = clips.check(listed([1]), turning)
        self.assertEqual([rule for rule, _ in failures], ['loop'])
        self.assertIn('12.0 degrees', failures[0][1])
        # Below TURN degrees whatever its steps.
        slight = poses(*(pose(k / 4, hand_rotation=turned(0.4 * k)) for k in range(5)))
        self.assertEqual(clips.check(listed([1]), slight), [])

    def test_a_sheared_bones_outer_half_is_left_out_of_the_loop(self):
        def sheared(k):
            posed = pose(k / 4)
            posed['bones'].append({'name': 'Bip01 R Hand scale/shear', 'translation': [5.0, 10.0, 0.0],
                                   'rotation': turned(0.0 if k < 4 else 90.0)})
            return posed
        self.assertEqual(clips.check(listed([1]), poses(*(sheared(k) for k in range(5)))), [])

    def test_an_item_that_slides_from_the_hand_fails(self):
        steady = poses(pose(0.0), pose(0.5, hand=(5.0, 14.0, 0.0), sword=(6.0, 14.0, 0.0)))
        self.assertEqual(clips.check(listed([79]), steady), [])
        sliding = poses(pose(0.0), pose(0.5, sword=(7.0, 10.0, 0.0)))
        failures = clips.check(listed([79]), sliding)
        self.assertEqual([rule for rule, _ in failures], ['grip'])
        self.assertIn('1.00 to 2.00 units from Bip01 R Hand', failures[0][1])

    def test_the_slots_of_standing_the_stance_walking_and_running_loop(self):
        self.assertTrue(clips.looping([14, 1]))
        self.assertTrue(clips.looping([52]))
        self.assertTrue(clips.looping([237]))
        self.assertFalse(clips.looping([53, 79]))
        self.assertFalse(clips.looping([]))

    def test_a_turn_is_measured_either_way_of_the_quaternions_sign(self):
        self.assertAlmostEqual(clips.turn(turned(30.0), turned(30.0)), 0.0, places=3)
        self.assertAlmostEqual(clips.turn(STILL, turned(30.0)), 30.0, places=3)
        self.assertAlmostEqual(clips.turn(STILL, [-x for x in turned(30.0)]), 30.0, places=3)

    def test_a_loop_matching_the_original_grns_wrap_passes_while_a_larger_wrap_fails(self):
        # Hand moves 2.0 units and turns 12.0 degrees between first and last poses.
        open_loop = poses(*(pose(k / 4, hand=(5.0, 10.0 + k / 2, 0.0), hand_rotation=turned(3.0 * k),
                                 sword=(6.0, 10.0 + k / 2, 0.0)) for k in range(5)))
        # Without original baseline, both translation and rotation fail.
        self.assertEqual([rule for rule, _ in clips.check(listed([27]), open_loop)], ['loop', 'loop'])
        # Matching original wrap passes within CLOSE * scale and TURN tolerances.
        matching = {'Bip01 R Hand': (2.0, 12.0)}
        self.assertEqual(clips.check(listed([27]), open_loop, matching), [])
        # A real fault exceeding the original wrap still fails.
        smaller = {'Bip01 R Hand': (0.5, 4.0)}
        self.assertEqual([rule for rule, _ in clips.check(listed([27]), open_loop, smaller)], ['loop', 'loop'])
        # Original baseline closing cleanly still rejects an unclosed converted clip.
        self.assertEqual([rule for rule, _ in clips.check(listed([27]), open_loop, {'Bip01 R Hand': (0.0, 0.0)})],
                         ['loop', 'loop'])


if __name__ == '__main__':
    unittest.main()
