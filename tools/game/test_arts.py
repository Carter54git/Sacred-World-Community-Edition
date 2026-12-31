#!/usr/bin/env python3
"""Tests of tools/game/arts.py's readings and comparisons, which need neither game (#4107): the launch types of the
converter's table, the setup's steps, the arts' listings, and the differences of two captures and of two levels.

Example
  uv run python -I -m unittest discover -s tools/game -p "test_*.py"

Dependencies: the standard library.
"""
import copy, os, sys, tempfile, time, unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import arts  # noqa: E402

TABLE = """[
    (
        id: 1022,
        name: "x",
        launch: 5,
    ),
    (
        id: 1034,
        distance: 400,
        launch: 4,
    ),
]"""

# The game's `stats` of the hero as its JSON gives it (docs/12 §2).
GAME_HERO = {
    'id': None, 'type': 3, 'level': 1, 'health': [79, 79], 'rank': 'common',
    'attributes': [16, 15, 20, 14, 30, 10],
    'combat': {
        'attack': 18.0, 'defence': 21.2,
        'damage': [[4.87, 6.09], [0.0, 0.0], [19.70, 22.52], [0.0, 0.0]],
        'resistances': [12.0, 14.1, 2.0, 1.2],
        'multipliers': {'damage': [1.0] * 4, 'resistances': [1.0] * 4, 'spells': [1.0] * 4},
        'speed': 140.0,
    },
    'effects': [],
}
ORIGINAL_HERO = [
    '1 type 3 level 1 health 79/79',
    'attributes 16, 15, 20, 14, 30, 10 (base 16, 15, 20, 14, 30, 10)',
    'A 18 times 1, D 21.200001 times 1',
    'damage least 4, 0, 14, 0, most 5, 0, 16, 0, times 1, 1, 1, 1 plus 0.21724942, 0.2444056, 0.40734267, 0.1697261',
    'resistances 10.344828, 12.155172, 1.754386, 1.0235927, times 1.1600275, 1.1600275, 1.1400241, 1.1723373',
    'attack speed 140, then 120 and 130; other multipliers 0.5273427, 0.92734265, 0.5273427, 0.5273427',
]


def capture(run=5.6, goblin=(28, 52), about=None, make=None, hero_after=None):
    """A capture's result as `capture` writes it, with only what the comparison reads."""
    return {
        'make': make or ['the hero makes 1092 on 5906v86 at 125'],
        'arts_after': [f'art 1097 level 1 time 32.0 s, factor 1, to run {run} s',
                       f'art 1092 level 1 learnt time 12.0 s, factor 1, to run {run} s'],
        'hero_stats_before': GAME_HERO,
        'hero_stats_after': hero_after or GAME_HERO,
        'target_after': [{'health': goblin[0], 'most': goblin[1]}] if goblin else [],
        'creatures_after': about or ['16370v61 type 554 cell 4129,2651 health 627/627 level 22 peaceful'],
    }


def original(result):
    """The same capture as the original's driver prints it."""
    theirs = copy.deepcopy(result)
    theirs['hero_stats_before'] = ORIGINAL_HERO
    if result['hero_stats_after'] is GAME_HERO:
        theirs['hero_stats_after'] = ORIGINAL_HERO
    return theirs


class Readings(unittest.TestCase):
    def test_the_launch_types_come_from_the_converters_table(self):
        self.assertEqual(arts.launches(TABLE), {1022: 5, 1034: 4})

    def test_a_setup_is_its_commands_and_sleeps(self):
        steps = arts.setup_steps(' arts ready; arts make 1022 {hero} ;sleep 5.5; ')
        self.assertEqual(steps, ['arts ready', 'arts make 1022 {hero}', 'sleep 5.5'])

    def test_the_hero_is_named_in_the_original_and_left_out_in_the_game(self):
        self.assertEqual(arts.setup_line('arts make 1022 {hero}', '1'), 'arts make 1022 1')
        self.assertEqual(arts.setup_line('arts make 1022 {hero}', ''), 'arts make 1022')

    def test_both_games_listings_of_arts_read_alike(self):
        listed = arts.arts_of(['art 1092 level 10 learnt time 48.0 s, factor 1, to run 0.0 s',
                               'spell 67 level 1 time 20.0 s, factor 1, to run 3.5 s',
                               'selected 1097', 'ERROR no hero'])
        self.assertEqual(listed, {1092: {'level': 10, 'time': 48.0, 'factor': 1.0, 'run': 0.0},
                                  67: {'level': 1, 'time': 20.0, 'factor': 1.0, 'run': 3.5}})

    def test_the_creatures_about_count_the_living_but_the_stables(self):
        counted = arts.about(['1 type 594 cell 4132,2659 health 948/948 level 37 peaceful',
                              '2 type 76 cell 4131,2659 health 0/52 level 1 hostile',
                              '3 type 554 cell 4129,2651 health 627/627 level 22 peaceful'])
        self.assertEqual(counted, {594: 1})


class Differences(unittest.TestCase):
    def test_two_alike_captures_differ_in_nothing(self):
        game = capture()
        self.assertEqual(arts.differences(game, original(game), 0.6), [])

    def test_a_regeneration_started_at_another_moment_shows(self):
        notes = arts.differences(capture(run=5.6), original(capture(run=6.4)), 0.6)
        self.assertEqual(notes, ['art 1092 to run 5.6 / 6.4', 'art 1097 to run 5.6 / 6.4'])
        self.assertEqual(arts.differences(capture(run=5.6), original(capture(run=6.1)), 0.6), [])

    def test_a_refusal_in_one_game_shows(self):
        notes = arts.differences(capture(make=['ERROR the art is not ready']), original(capture()), 0.6)
        self.assertEqual(notes, ["make: 'ERROR the art is not ready' / 'the hero makes 1092 on 5906v86 at 125'"])

    def test_the_goblins_end_and_a_summons_show(self):
        game = capture(goblin=None, about=['9 type 594 cell 4132,2659 health 91/91 level 5 peaceful'])
        notes = arts.differences(game, original(capture(goblin=(52, 52))), 0.6)
        self.assertEqual(notes, ['goblin after: gone / 52/52', 'creatures after (type: count): {594: 1} / {}'])

    def test_a_buff_is_what_the_art_changed_in_each_game(self):
        buffed = copy.deepcopy(GAME_HERO)
        buffed['combat']['defence'] = 31.0
        game = capture(hero_after=buffed)
        theirs = original(capture())
        theirs['hero_stats_after'] = list(ORIGINAL_HERO)
        theirs['hero_stats_after'][2] = 'A 18 times 1, D 21.200001 times 1.5'
        self.assertEqual(arts.differences(game, theirs, 0.6), [])
        theirs['hero_stats_after'][2] = 'A 18 times 1, D 21.200001 times 2'
        self.assertEqual(arts.differences(game, theirs, 0.6), ['hero D changed by 9.8 / 20.8'])


    def test_an_art_made_in_one_game_alone_shows(self):
        game = capture(run=0.0)
        game['art'] = 1092
        theirs = original(capture(run=6.7))
        theirs['art'] = 1092
        notes = arts.differences(game, theirs, 0.6)
        self.assertEqual(notes[0], 'art 1092 started its regeneration in the original alone')


class Lines(unittest.TestCase):
    def test_the_game_tells_its_answer_and_the_original_its_order(self):
        result = capture(run=6.4)
        result['order'] = 'arts make 1092 1070'
        self.assertEqual(arts.made_line(result, 1092, False), 'the hero makes 1092 on 5906v86 at 125; to run 6.4 s')
        result['make'] = ['art 1097 level 1 time 32.0 s, factor 1, to run 0.0 s']
        self.assertEqual(arts.made_line(result, 1092, True), 'arts make 1092 1070; to run 6.4 s')
        result['make'] = ['ERROR 0 is no creature']
        self.assertEqual(arts.made_line(result, 1092, True), 'ERROR 0 is no creature; to run 6.4 s')


class Levels(unittest.TestCase):
    def test_a_level_alike_in_both_games_is_the_same(self):
        level = {'stats': GAME_HERO, 'skills': ['skill points 0, skills to learn 0'],
                 'arts': ['art 1047 level 1 time 30.0 s, factor 1, to run 0.0 s']}
        theirs = dict(level, stats=ORIGINAL_HERO)
        self.assertEqual(arts.level_differences(level, theirs), [])

    def test_a_levels_values_and_arts_that_differ_show(self):
        level = {'stats': GAME_HERO, 'skills': ['skill points 1, skills to learn 0'],
                 'arts': ['art 1047 level 2 time 28.0 s, factor 1, to run 0.0 s']}
        stats = list(ORIGINAL_HERO)
        stats[2] = 'A 18 times 1, D 28.199999 times 1'
        theirs = {'stats': stats, 'skills': ['skill points 0, skills to learn 0'],
                  'arts': ['art 1047 level 1 time 30.0 s, factor 1, to run 0.0 s']}
        notes = arts.level_differences(level, theirs)
        self.assertEqual(notes[0], 'D 21.2 / 28.2')
        self.assertIn('skill points [1.0, 0.0] / [0.0, 0.0]', notes)
        self.assertIn('art 1047 (2, 28.0, 0.0) / (1, 30.0, 0.0)', notes)

    def test_a_raise_compares_the_time_still_to_run_too(self):
        game = ['art 1071 level 10 time 60.0 s, factor 1, to run 45.0 s']
        self.assertEqual(arts.raise_differences(game, game), [])
        theirs = ['art 1071 level 10 time 60.0 s, factor 1, to run 0.0 s']
        self.assertEqual(arts.raise_differences(game, theirs), ['art 1071 (10, 60.0, 45.0) / (10, 60.0, 0.0)'])
        self.assertEqual(arts.raise_differences(game, theirs, with_run=False), [])

    def test_the_games_frames_count_the_world_between_the_pauses_calls(self):
        class Slow:
            """A game whose every call takes 40 ms, the world standing from the middle of each `pause on` to the
            middle of the next `pause off`."""

            def __init__(self):
                self.paused_at, self.ran, self.since = None, 0.0, None
                self.shots = []

            def try_exec(self, line):
                time.sleep(0.02)
                now = time.monotonic()
                if line == 'pause on':
                    self.ran += now - self.since
                elif line == 'pause off':
                    self.since = now
                time.sleep(0.02)
                return []

            def try_stats(self):
                return self.try_exec('stats')

            def screenshot(self, path):
                self.shots.append(self.ran)
                return path

        game = Slow()
        game.since = time.monotonic()
        result = {}
        frames = arts.shoot_paused(game, '.', (0.1, 0.3, 0.5, 0.7), result, ordered=game.since)
        self.assertEqual(len(frames), 4)
        for want, ran, kept in zip((0.1, 0.3, 0.5, 0.7), game.shots, result['world_times']):
            self.assertAlmostEqual(ran, want, delta=0.03)
            self.assertAlmostEqual(kept, ran, delta=0.01)


class Start(unittest.TestCase):
    def test_the_goblin_made_is_named_in_both_games_answers(self):
        self.assertEqual(arts.spawned(['1 creatures of type 76 about 4131,2659: 10743v3']), '10743v3')
        self.assertEqual(arts.spawned(['2 creatures of type 76 about 4131,2659: 10743v3, 10744v1']), '10743v3')
        made = 'made 1090 type 76 cell 4131,2659 health 52/52 level 1 ai 0.0 action 0.0 hostile immortal'
        self.assertEqual(arts.spawned([made]), '1090')
        self.assertIsNone(arts.spawned(['ERROR no such type']))
        self.assertEqual(arts.offset('-2,+2'), (-2, 2))

    def test_the_games_start_is_its_clips_record_after_its_orders(self):
        class Game:
            original = False

            def records(self, after):
                making = 'opensacred_game::making'
                return [{'target': 'remote', 'seconds': 10.0, 'message': '> arts make 1022'},
                        {'target': making, 'seconds': 10.03, 'message': 'making: 1062 begins where the hero stands'},
                        {'target': making, 'seconds': 10.087, 'message': 'making: 1022 begins where the hero stands'}]

        self.assertEqual(arts.started_after(Game(), 1022, time.monotonic(), 0, 0.5), 0.087)
        self.assertIsNone(arts.started_after(Game(), 1023, time.monotonic(), 0, 0.1))

    def test_the_originals_start_is_its_heros_first_action_of_an_art(self):
        class Original:
            original = True

            def __init__(self, actions):
                self.actions = list(actions)

            def state(self):
                time.sleep(0.01)
                return {'hero_state': {'action': self.actions.pop(0) if len(self.actions) > 1 else self.actions[0]}}

        ordered = time.monotonic()
        start = arts.started_after(Original([[0, 0], [1, 0], [13, 1]]), 1022, ordered, 0, 0.5)
        # Between the poll that saw it walking and the one that saw the art, each some 10 ms.
        self.assertGreater(start, 0.01)
        self.assertLess(start, 0.2)
        self.assertIsNone(arts.started_after(Original([[1, 0]]), 1022, time.monotonic(), 0, 0.05))


class Hits(unittest.TestCase):
    def test_the_hits_on_a_target_are_its_strikes_of_an_attacker_that_did_not_miss(self):
        def strike(defender, damage, missed=False, attacker='1v1'):
            return {'name': 'strike', 'attacker': attacker, 'defender': defender, 'damage': damage, 'missed': missed}

        events = [strike('9v1', 7), strike('9v1', 0, missed=True), strike('8v1', 5), strike('9v1', 3, attacker=None),
                  {'name': 'hit', 'attacker': '1v1', 'target': '9v1'}, strike('9v1', 11)]
        self.assertEqual(arts.tally(events, '9v1'), ([7, 11], 1))


class LogAndCoverage(unittest.TestCase):
    def test_finish_game_run_audits_errors_and_flushes_coverage(self):
        class FakeEp:
            original = False
            port = 15702

            def __init__(self, logs):
                self._logs = logs

            def records(self, after):
                return self._logs

        with tempfile.TemporaryDirectory() as tmp:
            cov = os.path.join(tmp, 'cov.ron')
            with mock.patch.object(arts.remote, 'call',
                                   return_value={'output': {'categories': [{'category': 'arts', 'run': ['18']}]}}):
                self.assertTrue(arts.finish_game_run(FakeEp([{'level': 'INFO', 'target': 't', 'message': 'ok'}]), 0, cov))
                self.assertEqual(arts.remote.read_coverage_ron(cov), {'arts': {'18'}})
                self.assertFalse(arts.finish_game_run(FakeEp([{'level': 'ERROR', 'target': 't', 'message': 'boom'}]), 0, None))


if __name__ == '__main__':
    unittest.main()
