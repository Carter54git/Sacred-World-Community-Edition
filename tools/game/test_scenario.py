#!/usr/bin/env python3
"""Tests of tools/game/scenario.py (#5773), which need no game: the format read from TOML and JSON and its refusals,
the matrix's cases, the script compiled, the checks of a run written here as its events, every scenario of
tools/game/scenarios/, and a replay on the original's driver met here in its own lines (conformance.py, #5775).

Example
  uv run python -I -m unittest discover -s tools/game -p "test_*.py"

Dependencies: the standard library.
"""
import argparse, io, json, math, os, shutil, sys, tempfile, tomllib, unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import conformance  # noqa: E402
import references  # noqa: E402
import scenario  # noqa: E402

SCENARIOS = Path(__file__).resolve().parent / 'scenarios'

TOML = '''
[scenario]
name = "strikes"

[run]
game = "--class seraphim"
seed = 5474
events = ["fight"]

[matrix]
level = [1, 10]

[script]
steps = [
  "level {level}",
  { run = "spawn 76 --at +1,+0 --level {level} --hostile", as = "goblin" },
  "wait steps 625",
  { frame = "after" },
  { run = "god on", as = "end" },
]

[select.blows]
event = "fight strike"
where = { attacker = "$goblin.made.0" }
after = "goblin"
before = "end"

[[expect]]
name = "strikes"
of = "blows"
count = { min = 3 }

[[expect]]
name = "level"
json = "goblin.level"
equals = "{level}"
'''


def base(**changes):
    """A small scenario's data, with `changes` laid over its tables."""
    data = {
        'scenario': {'name': 'small'},
        'run': {'seed': 1},
        'script': {'steps': ['zoom 2', {'run': 'spawn 76', 'as': 'made'}, {'run': 'heal', 'as': 'healed'}]},
        'expect': [{'name': 'kills', 'event': 'fight death', 'count': 0}],
    }
    for table, value in changes.items():
        data[table] = value
    return data


def case_of(data):
    return scenario.cases(scenario.read(data, 'test'))[0]


class Run:
    """A run written as a run's directory holds it: a `command` record a line of the compiled script, in order,
    the labelled steps' outputs, and the events pushed between them at the times set."""

    def __init__(self, case, outputs=None, failed=()):
        self.dir = tempfile.mkdtemp(prefix='scenario-test-')
        self.case, self.compiled = case, scenario.compile_case(case, self.dir)
        self.outputs, self.failed = outputs or {}, set(failed)
        self.labels = {line: label for label, line in self.compiled['labels'].items()}
        self.events, self.time, self.next = [], 0.0, 0

    def at(self, time):
        self.time = time
        return self

    def push(self, kind, name, **fields):
        self.events.append({'seq': len(self.events) + 1, 'time': self.time, 'kind': kind, 'name': name, **fields})
        return self

    def to(self, label=None):
        """The records of the lines up to the label's, all where none is named."""
        end = self.compiled['labels'][label] + 1 if label else len(self.compiled['lines'])
        while self.next < end:
            line, label_here = self.compiled['lines'][self.next], self.labels.get(self.next)
            if label_here in self.failed:
                self.push('command', 'failed', line=line, error='refused')
            else:
                self.push('command', 'ran', line=line, output=self.outputs.get(label_here, []))
            self.next += 1
        return self

    def write(self, log=None):
        with open(os.path.join(self.dir, 'events.jsonl'), 'w', encoding='utf-8', newline='') as f:
            for event in self.events:
                f.write(json.dumps(event) + '\n')
        with open(os.path.join(self.dir, 'scenario.json'), 'w', encoding='utf-8', newline='') as f:
            json.dump(self.case, f)
        if log is not None:
            with open(os.path.join(self.dir, 'game.log'), 'w', encoding='utf-8', newline='') as f:
                f.write(log)
        return self.dir


class Dirs(unittest.TestCase):
    """Removes the runs' directories that a test wrote."""

    def setUp(self):
        self.runs = []

    def tearDown(self):
        for run in self.runs:
            shutil.rmtree(run.dir, ignore_errors=True)

    def run_of(self, case, outputs=None, failed=()):
        run = Run(case, outputs, failed)
        self.runs.append(run)
        return run

    def checks(self, run_dir, case, **options):
        return {item['name']: item for item in scenario.check(run_dir, case, **options)['checks']}


class Reading(unittest.TestCase):
    def test_toml_and_json_read_alike(self):
        from_toml = scenario.read(tomllib.loads(TOML), 'x')
        from_json = scenario.read(json.loads(json.dumps(tomllib.loads(TOML))), 'x')
        self.assertEqual(from_toml, from_json)
        self.assertEqual(from_toml['run']['step'], 16)
        self.assertEqual(from_toml['steps'][1], {'run': 'spawn 76 --at +1,+0 --level {level} --hostile',
                                                 'as': 'goblin', 'fails': False})
        self.assertEqual(from_toml['steps'][3], {'frame': 'after'})

    def test_a_file_reads_by_its_extension(self):
        directory = tempfile.mkdtemp(prefix='scenario-test-')
        try:
            for name, text in (('a.toml', TOML), ('a.json', json.dumps(tomllib.loads(TOML)))):
                path = os.path.join(directory, name)
                with open(path, 'w', encoding='utf-8', newline='') as f:
                    f.write(text)
                self.assertEqual(scenario.load(path)['name'], 'strikes')
        finally:
            shutil.rmtree(directory)

    def test_each_refusal_names_where_and_why(self):
        steps = base()['script']['steps']
        refused = [
            (base(run={'seed': 1, 'speed': 2}), '[run]: unknown key speed'),
            (base(run={}), '[run]: no seed'),
            (base(scenario={'name': 'Small'}), 'not of [a-z0-9-]+'),
            (base(script={'steps': steps + ['heal $made.id']}), 'a reference in a step'),
            (base(script={'steps': steps + ['exec a.txt']}), "exec is the runner's"),
            (base(script={'steps': steps + ['quit']}), "quit is the runner's"),
            (base(script={'steps': steps + ['events on clip']}), "events is the runner's"),
            (base(script={'steps': steps + ['save "my hero"']}), 'a quoted word with a blank'),
            (base(script={'steps': steps + ['level {level}']}), '{level} names no value'),
            (base(script={'steps': steps + [{'run': 'heal', 'as': 'made'}]}), 'the label made twice'),
            (base(expect=[{'name': 'a', 'event': 'fight death', 'after': 'nowhere', 'count': 0}]),
             'nowhere names no step'),
            (base(expect=[{'name': 'a', 'event': 'fight death', 'count': 0}] * 2), 'the name a twice'),
            (base(expect=[{'name': 'a', 'event': 'fight death', 'count': 0, 'each': {}}]), 'not one check'),
            (base(expect=[{'name': 'a', 'event': 'fight death', 'each': {'type': {'nearly': 1}}}]),
             'unknown key nearly'),
            (base(expect=[{'name': 'a', 'json': 'made.name', 'equals': 'a goblin'}]), 'a string with a blank'),
            (base(expect=[{'name': 'a', 'json': 'gone.id', 'equals': 1}]), '$gone.id names no step'),
            (base(expect=[{'name': 'a', 'event': 'fight death', 'measure': 'gap'}]), 'nothing to compare with'),
            (base(expect=[{'name': 'a', 'event': 'fight death', 'measure': 'gap', 'min': 1, 'within': 2}]),
             'within: without near or against'),
            (base(expect=[{'name': 'a', 'rows': 'made.list', 'after': 'made', 'count': 1}]), 'for events alone'),
            (base(expect=[{'name': 'a', 'json': 'made.id', 'event': 'fight death', 'equals': 1}]),
             'json takes no selection'),
            (base(expect=[{'name': 'a', 'count': 1}]), 'no event or rows to check'),
        ]
        for data, message in refused:
            with self.subTest(message=message):
                with self.assertRaises(scenario.ScenarioError) as raised:
                    scenario.read(data, 'file.toml')
                self.assertIn(message, str(raised.exception))
                self.assertTrue(str(raised.exception).startswith('file.toml: '))

    def test_the_matrix_makes_a_case_of_each_combination_its_values_put_in(self):
        data = tomllib.loads(TOML)
        data['matrix']['class'] = ['mage', 'dwarf']
        found = scenario.cases(scenario.read(data, 'x'))
        self.assertEqual([case['case'] for case in found],
                         ['strikes-level=1-class=mage', 'strikes-level=1-class=dwarf',
                          'strikes-level=10-class=mage', 'strikes-level=10-class=dwarf'])
        self.assertEqual(found[2]['steps'][0]['run'], 'level 10')
        # A string that is one placeholder alone takes the value, a number staying a number.
        self.assertEqual(found[2]['expect'][1]['equals'], 10)
        self.assertEqual(scenario.cases(scenario.read(base(), 'x'))[0]['case'], 'small')


class Compiling(unittest.TestCase):
    def test_the_script_runs_the_steps_between_the_runners_lines(self):
        case = scenario.cases(scenario.read(tomllib.loads(TOML), 'x'))[1]
        run_dir = os.path.join('C:\\', 'runs', 'strikes-level=10')
        compiled = scenario.compile_case(case, run_dir)
        self.assertEqual(compiled['lines'], [
            'events on command fight', 'wait ready', 'state', 'level 10',
            'spawn 76 --at +1,+0 --level 10 --hostile', 'wait steps 625',
            f'screenshot {os.path.join(run_dir, "frames", "after.ppm")}', 'god on', 'state', scenario.END_WAIT])
        self.assertEqual(compiled['labels'], {'_start': 2, 'goblin': 4, 'end': 7, '_end': 8})
        self.assertEqual(compiled['steps'], [None, None, None, 0, 1, 2, 3, 4, None, None])
        args = compiled['args']
        for option, value in (('--seed', '5474'), ('--fixed-step', '16'), ('--width', '1920'), ('--height', '1080'),
                              ('--class', 'seraphim'), ('--script', os.path.join(run_dir, 'script.txt'))):
            self.assertEqual(args[args.index(option) + 1], value)
        self.assertIn('--hidden', args)
        self.assertIn('--mute', args)

    def test_a_scenario_of_the_menu_waits_for_no_game_and_quotes_a_path_with_a_blank(self):
        case = case_of(base(script={'steps': [{'frame': 'menu'}]}))
        compiled = scenario.compile_case(case, 'C:\\my runs\\small')
        self.assertEqual(compiled['lines'][:2], ['events on command', 'state'])
        self.assertEqual(compiled['lines'][2], f'screenshot "{os.path.join("C:\\my runs\\small", "frames", "menu.ppm")}"')


class ReadingARun(Dirs):
    def test_the_records_name_the_steps_and_a_label_reads_its_output(self):
        case = case_of(base(expect=[{'name': 'made', 'json': 'made.made.0', 'equals': '7v1'}]))
        run = self.run_of(case, outputs={'made': {'made': ['7v1']}})
        checks = self.checks(run.to().write(), case)
        self.assertEqual(checks['made']['status'], 'PASS')
        self.assertEqual(checks['made']['measured'], '7v1')
        self.assertEqual(len(checks), 1)

    def test_a_line_that_differs_or_a_run_that_ends_early_fails(self):
        case = case_of(base(expect=[]))
        run = self.run_of(case)
        run.to('made')
        run.events[-1]['line'] = 'spawn 77'
        checks = self.checks(run.write(), case)
        self.assertEqual(checks['line 4: spawn 76']['status'], 'FAIL')
        self.assertIn('spawn 77', checks['line 4: spawn 76']['detail'])
        run = self.run_of(case)
        checks = self.checks(run.to('made').write(), case)
        self.assertEqual(checks['line 5: heal']['detail'], 'the run ended before it')

    def test_a_lost_event_or_a_hold_given_up_fails_the_run_as_not_deterministic(self):
        case = case_of(base(expect=[]))
        run = self.run_of(case)
        # A hold that ends is the fixed step's work, not a failure.
        log = 'DEBUG opensacred_game::fixed_step: fixed step: holding after the step 4 by assets loading\n'
        findings = scenario.check(run.to().write(log=log), case)
        self.assertTrue(findings['deterministic'])
        self.assertTrue(findings['passed'])
        run = self.run_of(case)
        run.to()
        run.events[3]['seq'] += 1
        for event in run.events[4:]:
            event['seq'] += 1
        findings = scenario.check(run.write(), case)
        self.assertFalse(findings['deterministic'])
        self.assertEqual(findings['checks'][-1]['detail'], 'an event lost between those read')
        run = self.run_of(case)
        log = 'WARN opensacred_game::fixed_step: fixed step: held 10 s by models not drawn; the steps run on\n'
        findings = scenario.check(run.to().write(log=log), case)
        self.assertFalse(findings['deterministic'] or findings['passed'])
        self.assertEqual((findings['checks'][-1]['name'], findings['checks'][-1]['detail']),
                         ('the run repeats', 'a hold of the fixed step given up: models not drawn'))


def deaths(*expects):
    return base(expect=list(expects))


class Checks(Dirs):
    def run_with_deaths(self, case, outputs=None):
        """Deaths of the types 76 at 1 s and 2 s before the step `made`, 77 at 3 s, 76 at 4 s and 78 at 6 s after it,
        and 79 at 7 s after `healed`."""
        run = self.run_of(case, outputs)
        run.to('_start').at(1).push('fight', 'death', type=76).at(2).push('fight', 'death', type=76)
        run.to('made').at(3).push('fight', 'death', type=77, hostile=True).at(4).push('fight', 'death', type=76)
        run.at(6).push('fight', 'death', type=78, hostile=False)
        run.to('healed').at(7).push('fight', 'death', type=79)
        return run.to().write()

    def test_count_exact_bounded_and_none_until(self):
        case = case_of(deaths(
            {'name': 'all', 'event': 'fight death', 'count': 6},
            {'name': 'after', 'event': 'fight death', 'after': 'made', 'count': {'min': 3, 'max': 4}},
            {'name': 'between', 'event': 'fight death', 'after': 'made', 'before': 'healed', 'count': 3},
            {'name': 'type 76', 'event': 'fight death', 'where': {'type': 76}, 'count': 3},
            {'name': 'none of 79 until 78', 'event': 'fight death', 'where': {'type': 79},
             'until': {'event': 'fight death', 'where': {'type': 78}}, 'count': 0},
            {'name': 'too few', 'event': 'fight death', 'count': {'min': 7}},
        ))
        checks = self.checks(self.run_with_deaths(case), case)
        self.assertEqual({name: item['status'] for name, item in checks.items()},
                         {'all': 'PASS', 'after': 'PASS', 'between': 'PASS', 'type 76': 'PASS',
                          'none of 79 until 78': 'PASS', 'too few': 'FAIL'})

    def test_a_window_whose_end_never_comes_fails(self):
        case = case_of(deaths({'name': 'until', 'event': 'fight death',
                               'until': {'event': 'fight death', 'where': {'type': 99}}, 'count': 0}))
        checks = self.checks(self.run_with_deaths(case), case)
        self.assertEqual(checks['until']['status'], 'FAIL')
        self.assertIn('never met', checks['until']['detail'])

    def test_first_and_its_time_and_each(self):
        case = case_of(deaths(
            {'name': 'first', 'event': 'fight death', 'after': 'made', 'first': {'type': 77}, 'first_by': 0.5},
            {'name': 'first late', 'event': 'fight death', 'after': 'made', 'first': {'type': 77},
             'first_by': 0.25},
            {'name': 'first other', 'event': 'fight death', 'after': 'made', 'first': {'type': 76}},
            {'name': 'each', 'event': 'fight death', 'where': {'type': {'min': 77}}, 'each': {'type': {'max': 79}}},
            {'name': 'each fails', 'event': 'fight death', 'each': {'type': 76}},
            {'name': 'each of none', 'event': 'fight death', 'where': {'type': 1}, 'each': {'type': 1}},
        ))
        run = self.run_of(case)
        run.to('_start').at(2.5).push('fight', 'death', type=76)
        run.to('made')
        made_time = run.events[-1]['time']
        run.at(made_time + 0.4).push('fight', 'death', type=77).at(5).push('fight', 'death', type=79)
        checks = self.checks(run.to().write(), case)
        self.assertEqual({name: item['status'] for name, item in checks.items()},
                         {'first': 'PASS', 'first late': 'FAIL', 'first other': 'FAIL', 'each': 'PASS',
                          'each fails': 'FAIL', 'each of none': 'FAIL'})

    def test_order_meets_each_in_turn(self):
        steps = [{'event': 'fight death', 'where': {'type': 77}}, {'event': 'fight death', 'where': {'type': 78}}]
        case = case_of(deaths({'name': 'in order', 'order': steps},
                              {'name': 'reversed', 'order': steps[::-1]},
                              {'name': 'before made', 'before': 'made', 'order': steps}))
        checks = self.checks(self.run_with_deaths(case), case)
        self.assertEqual(checks['in order']['status'], 'PASS')
        self.assertEqual(checks['reversed']['status'], 'FAIL')
        self.assertEqual(checks['before made']['status'], 'FAIL')

    def test_paths_matchers_and_references(self):
        outputs = {'made': {'made': ['7v1'], 'creatures': [{'id': '7v1', 'level': 10, 'hostile': True},
                                                           {'id': '8v1', 'level': 3, 'hostile': False}]}}
        case = case_of(deaths(
            {'name': 'by reference', 'rows': 'made.creatures', 'where': {'id': '$made.made.0'}, 'count': 1},
            {'name': 'last', 'json': 'made.creatures.-1.id', 'equals': '8v1'},
            {'name': 'missing key', 'rows': 'made.creatures', 'where': {'rank': 'common'}, 'count': 0},
            {'name': 'missing value', 'json': 'made.creatures.5.id', 'equals': 'x'},
            {'name': 'near', 'rows': 'made.creatures', 'where': {'level': {'near': 9, 'within': 1}}, 'count': 1},
            {'name': 'one of', 'rows': 'made.creatures', 'where': {'level': {'one_of': [3, 4]}}, 'count': 1},
            {'name': 'a boolean is no number', 'rows': 'made.creatures', 'where': {'hostile': 1}, 'count': 0},
            {'name': 'numbers by value', 'json': 'made.creatures.0.level', 'equals': 10.0},
            {'name': 'length', 'json': 'made.creatures', 'length': {'min': 2, 'max': 2}},
            {'name': 'one_of a value', 'json': 'made.creatures.1.level', 'one_of': [1, 2]},
        ))
        checks = self.checks(self.run_with_deaths(case, outputs), case)
        self.assertEqual({name: item['status'] for name, item in checks.items()},
                         {'by reference': 'PASS', 'last': 'PASS', 'missing key': 'PASS', 'missing value': 'FAIL',
                          'near': 'PASS', 'one of': 'PASS', 'a boolean is no number': 'PASS',
                          'numbers by value': 'PASS', 'length': 'PASS', 'one_of a value': 'FAIL'})

    def test_the_widest_tolerance_holds(self):
        self.assertEqual(scenario.tolerance(None, 10, 4), 0.0)
        self.assertEqual(scenario.tolerance(0.5, 10, 4), 0.5)
        self.assertEqual(scenario.tolerance({'abs': 1, 'percent': 20}, 10, 4), 2.0)
        self.assertEqual(scenario.tolerance({'abs': 1, 'sigmas': 4}, 10, 4), 8.0)
        self.assertEqual(scenario.tolerance({'abs': 3, 'sigmas': 1}, 10, 4), 3.0)

    def test_the_measures_and_their_least(self):
        case = case_of(deaths(
            {'name': 'count', 'event': 'fight death', 'measure': 'count', 'equals': 6},
            {'name': 'gap', 'event': 'fight death', 'after': 'made', 'measure': 'gap', 'near': 1.333, 'within': 0.01},
            {'name': 'mean', 'event': 'fight death', 'measure': {'mean': 'type'}, 'min': 76.9, 'max': 77.1},
            {'name': 'share', 'event': 'fight death', 'measure': {'share': {'type': 76}}, 'near': 0.5},
            {'name': 'least', 'event': 'fight death', 'where': {'type': 79}, 'measure': 'gap', 'min': 0},
            {'name': 'mean least', 'event': 'fight death', 'measure': {'mean': 'type'}, 'least': 7, 'min': 0},
            {'name': 'mean of no number', 'event': 'fight death', 'measure': {'mean': 'hostile'}, 'min': 0},
        ))
        checks = self.checks(self.run_with_deaths(case), case)
        self.assertEqual({name: item['status'] for name, item in checks.items()},
                         {'count': 'PASS', 'gap': 'PASS', 'mean': 'PASS', 'share': 'PASS', 'least': 'NONE',
                          'mean least': 'NONE', 'mean of no number': 'FAIL'})
        # After `made`: 3, 4, 6 and 7 s, three gaps over 4 s.
        self.assertAlmostEqual(checks['gap']['measured'], 4 / 3)
        self.assertAlmostEqual(checks['mean']['measured'], (76 * 3 + 77 + 78 + 79) / 6)


def strikes(run, strikes_list, attacker='7v1'):
    """The strikes `(time, damage or None for a miss)` of `attacker`, between the steps `goblin` and `end`."""
    run.to('goblin')
    for time, damage in strikes_list:
        run.at(time).push('fight', 'strike', attacker=attacker, missed=damage is None, damage=damage or 0)
    return run.to().write()


class Against(Dirs):
    def strikes_case(self):
        data = tomllib.loads(TOML)
        del data['matrix']
        data['script']['steps'][0] = 'level 10'
        data['script']['steps'][1]['run'] = 'spawn 76 --at +1,+0 --level 10 --hostile'
        data['expect'] = [
            {'name': 'strikes', 'of': 'blows', 'count': {'min': 3}},
            {'name': 'gap', 'of': 'blows', 'measure': 'gap', 'against': 'original', 'within': {'percent': 5}},
            {'name': 'landed', 'of': 'blows', 'measure': {'share': {'missed': False}}, 'against': 'original',
             'within': {'sigmas': 4}},
            {'name': 'damage', 'of': 'blows', 'where': {'missed': False}, 'measure': {'mean': 'damage'}, 'least': 2,
             'against': 'original', 'within': {'sigmas': 4, 'abs': 1}},
        ]
        return case_of(data)

    def test_against_a_run_not_given_is_none_or_with_require_a_failure(self):
        case = self.strikes_case()
        ours = strikes(self.run_of(case, {'goblin': {'made': ['7v1']}}), [(1, 5), (2, 6), (3, None)])
        checks = self.checks(ours, case)
        self.assertEqual(checks['gap']['status'], 'NONE')
        self.assertEqual(checks['strikes']['status'], 'PASS')
        checks = self.checks(ours, case, require=['original'])
        self.assertEqual(checks['gap']['status'], 'FAIL')

    def test_the_strikes_checks_give_the_verdicts_of_conformance(self):
        """conformance.py's arithmetic, worked here by hand on two runs' strikes."""
        case = self.strikes_case()
        ours_list = [(1.0, 10), (2.5, None), (4.0, 12), (5.5, 11), (7.0, None), (8.5, 14)]
        theirs_list = [(0.5, 10), (2.1, 13), (3.7, None), (5.3, 12), (6.9, None), (8.5, None), (10.1, 9)]
        ours = strikes(self.run_of(case, {'goblin': {'made': ['7v1']}}), ours_list)
        theirs = strikes(self.run_of(case, {'goblin': {'made': ['41']}}), theirs_list, attacker='41')
        checks = self.checks(ours, case, against={'original': theirs})

        found = [ours_list, theirs_list]
        gaps = [(s[-1][0] - s[0][0]) / (len(s) - 1) for s in found]
        gap_passes = abs(gaps[0] - gaps[1]) <= 0.05 * gaps[1]
        landed = [[d for _, d in s if d is not None] for s in found]
        p, q = (len(h) / len(s) for h, s in zip(landed, found))
        sigma = math.sqrt(max(p * (1 - p) / len(found[0]) + q * (1 - q) / len(found[1]), 1e-9))
        landed_passes = abs(p - q) <= 4 * sigma
        means = [sum(h) / len(h) for h in landed]
        spread = [sum((d - m) ** 2 for d in h) / (len(h) - 1) / len(h) for h, m in zip(landed, means)]
        damage_passes = abs(means[0] - means[1]) <= max(1, 4 * math.sqrt(sum(spread)))

        # The numbers chosen give each verdict: a gap of 1.5 s against 1.6 s fails, the others pass.
        self.assertEqual((gap_passes, landed_passes, damage_passes), (False, True, True))
        self.assertEqual(checks['gap']['status'], 'PASS' if gap_passes else 'FAIL')
        self.assertAlmostEqual(checks['gap']['measured'], gaps[0])
        self.assertAlmostEqual(checks['gap']['expected'], gaps[1])
        self.assertEqual(checks['landed']['status'], 'PASS' if landed_passes else 'FAIL')
        self.assertAlmostEqual(checks['landed']['tolerance'], 4 * sigma)
        self.assertEqual(checks['damage']['status'], 'PASS' if damage_passes else 'FAIL')
        self.assertAlmostEqual(checks['damage']['tolerance'], max(1, 4 * math.sqrt(sum(spread))))
        self.assertEqual(checks['strikes']['status'], 'PASS')


class Failures(Dirs):
    def test_a_failed_command_fails_unless_its_step_says_so(self):
        steps = ['zoom 2', {'run': 'spawn 99999', 'as': 'bad', 'fails': True}, {'run': 'heal', 'as': 'healed'}]
        case = case_of(base(script={'steps': steps}, expect=[]))
        checks = self.checks(self.run_of(case, failed={'bad'}).to().write(), case)
        self.assertEqual(checks, {})
        checks = self.checks(self.run_of(case, failed={'healed'}).to().write(), case)
        self.assertEqual(set(checks), {'line 4: spawn 99999', 'line 5: heal'})
        self.assertEqual(checks['line 4: spawn 99999']['detail'], 'it ran, where it should fail')
        self.assertEqual(checks['line 5: heal']['detail'], 'refused')

    def test_the_findings_are_written_reported_and_give_the_exit_code(self):
        case = case_of(base(expect=[{'name': 'kills', 'event': 'fight death', 'count': 1}]))
        run_dir = self.run_of(case).to().write()
        findings = scenario.check(run_dir, case, again='scenario.py run small.toml')
        with open(os.path.join(run_dir, 'findings.json'), encoding='utf-8') as f:
            self.assertEqual(json.load(f), findings)
        self.assertEqual(set(findings), {'scenario', 'case', 'passed', 'deterministic', 'again', 'checks'})
        self.assertEqual(set(findings['checks'][0]),
                         {'name', 'status', 'measured', 'expected', 'tolerance', 'rows', 'detail'})
        self.assertFalse(findings['passed'])
        lines = scenario.report(findings)
        self.assertEqual(lines[0], 'FAIL kills: 0 / 1 (0 rows)')
        self.assertEqual(lines[1:], ['1 checks, 1 failed', 'again: scenario.py run small.toml'])
        argv = sys.argv
        try:
            sys.argv = ['scenario.py', 'check', run_dir]
            with redirect_stdout(io.StringIO()) as out:
                self.assertEqual(scenario.main(), 1)
            self.assertIn('FAIL kills', out.getvalue())
        finally:
            sys.argv = argv


def write_frame(path, width, height, pixel):
    """A raw PPM of `width` x `height` pixels, each `pixel(x, y)` as its red, green and blue."""
    data = bytes(channel for y in range(height) for x in range(width) for channel in pixel(x, y))
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'wb') as f:
        f.write(f'P6\n{width} {height}\n255\n'.encode('ascii') + data)


def framed(*expects):
    steps = [{'frame': 'a'}, 'wait frames 2', {'frame': 'b'}, {'frame': 'c'}]
    return base(script={'steps': steps}, expect=list(expects))


class Frames(Dirs):
    def test_a_frame_is_the_same_as_or_differs_from_another_by_the_share_of_its_blocks(self):
        case = case_of(framed(
            {'name': 'b like a', 'frame': 'b', 'same_as': 'a'},
            {'name': 'c like a', 'frame': 'c', 'same_as': 'a'},
            {'name': 'c like a, a quarter allowed', 'frame': 'c', 'same_as': 'a', 'share': 0.25},
            {'name': 'c moved', 'frame': 'c', 'differs_from': 'a'},
            {'name': 'b moved', 'frame': 'b', 'differs_from': 'a'},
            {'name': 'c moved by half', 'frame': 'c', 'differs_from': 'a', 'share': 0.5},
        ))
        run = self.run_of(case)
        run_dir = run.to().write()
        grey = lambda x, y: (100, 100, 100)
        write_frame(scenario.frame_path(run_dir, 'a'), 16, 16, grey)
        write_frame(scenario.frame_path(run_dir, 'b'), 16, 16, lambda x, y: (105, 100, 100))
        # A quarter of the frame, the top left 8 x 8 pixels, four blocks of sixteen, quite another colour.
        write_frame(scenario.frame_path(run_dir, 'c'), 16, 16,
                    lambda x, y: (250, 0, 0) if x < 8 and y < 8 else (100, 100, 100))
        checks = self.checks(run_dir, case)
        self.assertEqual({name: item['status'] for name, item in checks.items()},
                         {'b like a': 'PASS', 'c like a': 'FAIL', 'c like a, a quarter allowed': 'PASS',
                          'c moved': 'PASS', 'b moved': 'FAIL', 'c moved by half': 'FAIL'})
        self.assertEqual(checks['c moved']['measured'], 0.25)

    def test_a_frame_missing_or_of_another_size_fails(self):
        case = case_of(framed({'name': 'b', 'frame': 'b', 'same_as': 'a'}, {'name': 'c', 'frame': 'c',
                                                                            'same_as': 'a'}))
        run_dir = self.run_of(case).to().write()
        write_frame(scenario.frame_path(run_dir, 'a'), 8, 8, lambda x, y: (0, 0, 0))
        write_frame(scenario.frame_path(run_dir, 'c'), 8, 4, lambda x, y: (0, 0, 0))
        checks = self.checks(run_dir, case)
        self.assertEqual(checks['b']['detail'], 'no frame b.ppm')
        self.assertEqual(checks['c']['detail'], '8x4 beside 8x8')

    def test_the_frames_checks_refusals(self):
        refused = [
            ({'name': 'x', 'frame': 'z', 'same_as': 'a'}, 'no step takes the frame z'),
            ({'name': 'x', 'frame': 'b', 'same_as': 'a', 'differs_from': 'c'},
             'not one of same_as, differs_from and matches'),
            ({'name': 'x', 'frame': 'b', 'same_as': 'a', 'matches': 'reference'},
             'not one of same_as, differs_from and matches'),
            ({'name': 'x', 'frame': 'b', 'matches': 'a'}, 'not "reference"'),
            ({'name': 'x', 'frame': 'z', 'matches': 'reference'}, 'no step takes the frame z'),
            ({'name': 'x', 'frame': 'b', 'same_as': 'a', 'share': 2}, 'not a share of 0 to 1'),
            ({'name': 'x', 'event': 'fight death', 'count': 0, 'share': 0.5}, 'share for frame alone'),
            ({'name': 'x', 'frame': 'b', 'same_as': 'a', 'event': 'fight death'}, 'frame takes no selection'),
        ]
        for expect, message in refused:
            with self.subTest(message=message):
                with self.assertRaises(scenario.ScenarioError) as raised:
                    scenario.read(framed(expect), 'f.toml')
                self.assertIn(message, str(raised.exception))


class References(Dirs):
    """A frame that matches its reference in a store of the test's own."""

    def setUp(self):
        super().setUp()
        self.store = tempfile.mkdtemp(prefix='scenario-store-')

    def tearDown(self):
        super().tearDown()
        shutil.rmtree(self.store, ignore_errors=True)

    def run_with(self, case, mark='m1'):
        """A run's directory of `case` whose manifest names the assets' `mark`, its frames a and b grey."""
        run_dir = self.run_of(case).to().write()
        with open(os.path.join(run_dir, 'manifest.json'), 'w', encoding='utf-8', newline='') as f:
            json.dump({'assets': {'mark': mark}}, f)
        for name in ('a', 'b'):
            write_frame(scenario.frame_path(run_dir, name), 16, 16, lambda x, y: (100, 100, 100))
        return run_dir

    def approve(self, run_dir, case):
        with redirect_stdout(io.StringIO()):
            return scenario.approve(run_dir, case, self.store)

    def test_a_frame_matches_its_reference_differs_from_it_or_has_none(self):
        case = case_of(framed({'name': 'a kept', 'frame': 'a', 'matches': 'reference'},
                              {'name': 'b kept', 'frame': 'b', 'matches': 'reference'}))
        run_dir = self.run_with(case)
        none = self.checks(run_dir, case, store=self.store)
        self.assertEqual({name: none[name]['status'] for name in ('a kept', 'b kept')},
                         {'a kept': 'NONE', 'b kept': 'NONE'})
        self.assertIn(f'--approve --store {self.store}', none['a kept']['detail'])
        paths = self.approve(run_dir, case)
        self.assertEqual(paths, [references.reference(self.store, 'm1', 'small', (16, 16), name)
                                 for name in ('a', 'b')])
        self.assertTrue(all(os.path.exists(path) for path in paths))
        # A quarter of b, its top left 8 x 8 pixels, quite another colour.
        write_frame(scenario.frame_path(run_dir, 'b'), 16, 16,
                    lambda x, y: (250, 0, 0) if x < 8 and y < 8 else (100, 100, 100))
        checks = self.checks(run_dir, case, store=self.store)
        self.assertEqual({name: checks[name]['status'] for name in ('a kept', 'b kept')},
                         {'a kept': 'PASS', 'b kept': 'FAIL'})
        self.assertEqual(checks['b kept']['measured'], 0.25)
        self.assertTrue(os.path.exists(os.path.join(run_dir, 'frames', 'b-diff.png')))
        with open(os.path.join(run_dir, references.REPORT), encoding='utf-8', newline='') as f:
            page = f.read()
        self.assertIn('changed: 25.00% of the blocks differ', page)
        # Another build's assets: the references of the mark m1 are not its own.
        other = self.run_with(case, mark='m2')
        self.assertEqual(self.checks(other, case, store=self.store)['a kept']['status'], 'NONE')

    def test_a_share_allows_the_blocks_that_differ_and_no_store_leaves_it_unchecked(self):
        case = case_of(framed({'name': 'b kept', 'frame': 'b', 'matches': 'reference', 'share': 0.25}))
        run_dir = self.run_with(case)
        self.approve(run_dir, case)
        write_frame(scenario.frame_path(run_dir, 'b'), 16, 16,
                    lambda x, y: (250, 0, 0) if x < 8 and y < 8 else (100, 100, 100))
        self.assertEqual(self.checks(run_dir, case, store=self.store)['b kept']['status'], 'PASS')
        self.assertEqual(self.checks(run_dir, case)['b kept']['status'], 'NONE')
        self.assertFalse(os.path.exists(os.path.join(run_dir, references.REPORT)))

    def test_an_approval_replaces_the_cases_earlier_references_and_wants_a_run(self):
        case = case_of(framed({'name': 'a kept', 'frame': 'a', 'matches': 'reference'},
                              {'name': 'b kept', 'frame': 'b', 'matches': 'reference'}))
        run_dir = self.run_with(case)
        self.approve(run_dir, case)
        only_a = case_of(framed({'name': 'a kept', 'frame': 'a', 'matches': 'reference'}))
        self.assertEqual(len(self.approve(run_dir, only_a)), 1)
        self.assertFalse(os.path.exists(references.reference(self.store, 'm1', 'small', (16, 16), 'b')))
        os.remove(os.path.join(run_dir, 'manifest.json'))
        with self.assertRaises(scenario.ScenarioError) as raised:
            self.approve(run_dir, case)
        self.assertIn('run it first', str(raised.exception))
        self.assertEqual(self.approve(run_dir, case_of(framed({'name': 'b like a', 'frame': 'b',
                                                                'same_as': 'a'}))), [])


class Running(Dirs):
    def test_the_runs_command_line_names_the_game_its_assets_and_its_port_before_the_cases(self):
        case = case_of(base())
        compiled = scenario.compile_case(case, 'C:\\runs\\small')
        command = scenario.command_of(compiled, 'game.exe', 'C:\\assets', 15800)
        self.assertEqual(command[:5], ['game.exe', '--assets', 'C:\\assets', '--remote', '15800'])
        self.assertEqual(command[5:], compiled['args'])

    def test_the_manifest_takes_the_runs_own_state_and_its_logs_adapter(self):
        case = case_of(base())
        state = {'version': '1.2.3-4-gabc', 'game_seed': 99, 'gpu': 'GPU (Vulkan)'}
        run = self.run_of(case, outputs={'_start': state})
        log = ('    0.284 INFO  bevy_render::renderer: AdapterInfo { name: "GPU", vendor: 1, device: 2, '
               'device_type: DiscreteGpu, driver: "Vendor", driver_info: "1.2", backend: Vulkan, '
               'subgroup_min_size: 32 }\n')
        run_dir = run.to().write(log=log)
        given = {'file': 'small.toml', 'sha256': 'f00', 'commit': ('abc', False), 'assets': 'A', 'mark': 'm1',
                 'converted': None, 'game': 'game.exe', 'argv': ['game.exe'], 'started': 'now', 'seconds': 1.5}
        manifest = scenario.manifest_of(case, run_dir, given)
        self.assertEqual(manifest['version'], '1.2.3-4-gabc')
        self.assertEqual(manifest['game_seed'], 99)
        self.assertEqual(manifest['seed'], 1)
        self.assertEqual(manifest['step'], 16)
        self.assertEqual(manifest['gpu'], {'adapter': 'GPU (Vulkan)', 'name': 'GPU', 'driver': 'Vendor',
                                           'driver_info': '1.2', 'backend': 'Vulkan'})
        self.assertEqual(manifest['assets'], {'path': 'A', 'mark': 'm1', 'converted': None})
        self.assertEqual((manifest['commit'], manifest['dirty']), ('abc', False))
        self.assertEqual(manifest['scenario']['case'], 'small')

    def test_polling_stops_at_the_scripts_end_or_says_why_it_did_not(self):
        answers = [ConnectionError('not yet'),
                   {'last': 2, 'events': [{'seq': 1, 'kind': 'command', 'name': 'ran', 'line': 'state'},
                                          {'seq': 2, 'kind': 'fight', 'name': 'death'}]},
                   # The game goes on after the script's last line until the runner ends it.
                   {'last': 5, 'events': [{'seq': 3, 'kind': 'command', 'name': 'ran', 'line': 'the end'},
                                          {'seq': 4, 'kind': 'fight', 'name': 'hit'},
                                          {'seq': 5, 'kind': 'fight', 'name': 'strike'}]}]
        asked = []

        def call(port, method, params):
            asked.append(params['after'])
            answer = answers.pop(0)
            if isinstance(answer, Exception):
                raise answer
            return answer

        class Alive:
            returncode = None

            def poll(self):
                return None

        class Ended:
            returncode = 3

            def poll(self):
                return 3

        call_before, poll_before = scenario.remote.call, scenario.POLL
        scenario.remote.call, scenario.POLL = call, 0
        try:
            events, short = scenario.poll(1, Alive(), 60, 'the end')
            self.assertIsNone(short)
            self.assertEqual([event['seq'] for event in events], [1, 2, 3])
            self.assertEqual(asked, [1, 1, 3])
            self.assertEqual(scenario.poll(1, Ended(), 60, 'the end')[1],
                             'the game ended (3) before the script did')
            answers.extend([{'last': 0, 'events': []}] * 3)
            self.assertEqual(scenario.poll(1, Alive(), -1, 'the end')[1], 'the script did not end in -1 s')
        finally:
            scenario.remote.call, scenario.POLL = call_before, poll_before

    def test_twice_compares_the_frames_to_the_byte_and_the_events_to_the_field(self):
        case = case_of(framed())
        first, second = self.run_of(case), self.run_of(case)
        for run in (first, second):
            run.to('_start').at(1).push('fight', 'death', type=76)
        second.at(1).push('fight', 'death', type=77)
        dirs = [run.to().write() for run in (first, second)]
        for run_dir, red in zip(dirs, (100, 101)):
            for name in ('a', 'b', 'c'):
                write_frame(scenario.frame_path(run_dir, name), 4, 4,
                            lambda x, y: (red if name == 'c' else 100, 100, 100))
        found = {item['name']: item for item in scenario.twice_findings(*dirs, case)}
        self.assertEqual({name: item['status'] for name, item in found.items()},
                         {'twice: frame a': 'PASS', 'twice: frame b': 'PASS', 'twice: frame c': 'FAIL',
                          'twice: events': 'FAIL'})
        self.assertEqual(found['twice: events']['detail'], 'they part at the event 2')
        found = {item['name']: item for item in scenario.twice_findings(dirs[0], dirs[0], case)}
        self.assertTrue(all(item['status'] == 'PASS' for item in found.values()))

    def test_the_again_line_runs_the_case_as_it_ran(self):
        args = argparse.Namespace(seed=7, game=scenario.DEFAULTS['game'], assets='D:\\my assets', twice=True,
                                  against=['original=C:\\o'], require=['original'])
        line = scenario.again_line('s.toml', {'case': 'strikes-level=10'}, 'C:\\out', args)
        self.assertEqual(line, 'uv run python -I tools/game/scenario.py run s.toml --case strikes-level=10 --out '
                               'C:\\out --seed 7 --assets "D:\\my assets" --twice --against original=C:\\o '
                               '--require original')


class Scenarios(unittest.TestCase):
    def test_every_scenario_of_the_directory_reads_and_compiles(self):
        files = sorted(path for path in SCENARIOS.iterdir() if path.suffix in ('.toml', '.json'))
        self.assertIn('strikes.toml', [path.name for path in files])
        for path in files:
            with self.subTest(path.name):
                for case in scenario.cases(scenario.load(str(path))):
                    compiled = scenario.compile_case(case, 'C:\\runs')
                    self.assertEqual(compiled['lines'][-1], scenario.END_WAIT)

    def test_strikes_has_a_case_for_each_band_of_the_attackers_level(self):
        found = scenario.cases(scenario.load(str(SCENARIOS / 'strikes.toml')))
        self.assertEqual([case['case'] for case in found],
                         ['strikes-level=1', 'strikes-level=10', 'strikes-level=21'])
        self.assertEqual(found[1]['steps'][3]['run'], 'spawn 76 --at +1,+0 --level 10 --hostile')
        self.assertEqual([expect['name'] for expect in found[1]['expect'] if 'against' in expect],
                         ['s between strikes', 'landed', 'damage a hit'])


def traced(attacker, before, after, ms, defender=1):
    """A line of the original's driver's trace `strike`, in its own format."""
    hit = f'hit {before - after}' if before > after else 'no damage'
    return (f'strike: attacker {attacker} type 76 cell 3471,2779 health 120/120 -> defender {defender} type 2 cell '
            f'3470,2779 health {before}/300: health {before} -> {after}, {hit} | t {ms:.1f} ms, frame 300, 08:00, '
            'thread 4242')


class Driver:
    """The original's driver as a replay meets it: its lines run, its state, and its log, in which each sleep of the
    replay writes the trace's lines due."""

    def __init__(self, due, refused=()):
        self.ran, self.slept, self.due, self.refused = [], [], list(due), set(refused)
        # A strike traced before the replay's events began, which it leaves out.
        self.log = [{'sequence': 0, 'message': 'host: started'},
                    {'sequence': 1, 'message': traced(41, 300, 290, 100.0)}]

    def call(self, method, params=None):
        if method == 'opensacred/state':
            return {'ready': True, 'state': 'game'}
        if method == 'opensacred/logs':
            return [entry for entry in self.log if entry['sequence'] >= params['after']]
        raise RuntimeError(f'no method {method}')

    def exec(self, line):
        self.ran.append(line)
        if line in self.refused:
            raise RuntimeError(f'{line}: refused')
        if line.startswith('spawn'):
            return ['made 41 type 76 cell 3471,2779 health 120/120 level 10 ai 1.0 action 0.0 hostile']
        return [f'did {line.split()[0]}']

    def sleep(self, seconds):
        self.slept.append(seconds)
        for message in self.due:
            self.log.append({'sequence': len(self.log), 'message': message})
        self.due = []


class Replaying(Dirs):
    def strikes_case(self):
        return Against.strikes_case(self)

    def replayed(self, case, driver, adapter=None):
        run_dir = tempfile.mkdtemp(prefix='scenario-test-')
        self.runs.append(argparse.Namespace(dir=run_dir))
        compiled = scenario.replay(driver, case, run_dir, adapter or conformance.OriginalEvents(), driver.sleep)
        return run_dir, compiled, scenario.read_events(os.path.join(run_dir, 'events.jsonl'))

    def test_the_original_adapter_makes_the_traces_and_spawn_the_games_events_and_json(self):
        adapter = conformance.OriginalEvents()
        self.assertEqual(adapter.output('spawn 76 --level 10', Driver([]).exec('spawn 76')),
                         {'made': [41], 'type': 76, 'levels': [10]})
        self.assertEqual(adapter.output('heal', ['healed']), ['healed'])
        driver = Driver([traced(41, 300, 288, 5000.0), traced(41, 288, 288, 6400.0),
                         'strike: attacker 41 type 76 cell 3471,2779 -> defender 1 type 2: spared by the god mode | '
                         't 7000.0 ms, frame 1, thread 1', traced(1, 120, 100, 6500.0, defender=41)])
        self.assertEqual(adapter.start(driver, ['command', 'fight']), ['did trace'])
        driver.sleep(1)
        events = adapter.events(driver)
        self.assertEqual(events[0], {'kind': 'fight', 'name': 'strike', 'time': 5.0, 'attacker': 41,
                                     'defender': 1, 'health': 288, 'missed': False, 'damage': 12})
        self.assertEqual([(e['attacker'], e['missed'], e['damage']) for e in events],
                         [(41, False, 12), (41, True, 0), (1, False, 20)])
        self.assertEqual(adapter.events(driver), [])
        adapter.stop(driver)
        self.assertEqual(driver.ran[-1], 'untrace strike')
        with self.assertRaisesRegex(ValueError, 'no events of quest'):
            adapter.start(driver, ['command', 'quest'])

    def test_a_replay_records_each_line_its_waits_slept_and_the_traces_after_them(self):
        case = self.strikes_case()
        driver = Driver([traced(41, 300, 288, 5000.0), traced(41, 288, 288, 6500.0), traced(41, 288, 280, 8000.0)])
        run_dir, compiled, events = self.replayed(case, driver)
        records = [event for event in events if event['kind'] == 'command']
        self.assertEqual([record['line'] for record in records], compiled['lines'])
        self.assertTrue(all(record['name'] == 'ran' for record in records))
        self.assertEqual(driver.slept, [10.0])
        self.assertEqual(driver.ran[0], 'trace strike')
        self.assertEqual(driver.ran[-1], 'untrace strike')
        self.assertNotIn('wait steps 625', driver.ran)
        self.assertNotIn(scenario.END_WAIT, driver.ran)
        self.assertEqual(records[compiled['labels']['goblin']]['output'], {'made': [41], 'type': 76, 'levels': [10]})
        self.assertEqual(records[compiled['labels']['_start']]['output'], {'ready': True, 'state': 'game'})
        wait = next(record for record in records if record['line'] == 'wait steps 625')
        strikes_seen = [event for event in events if event['kind'] == 'fight']
        self.assertEqual([event['time'] for event in strikes_seen], [5.0, 6.5, 8.0])
        self.assertTrue(all(event['seq'] > wait['seq'] for event in strikes_seen))
        self.assertEqual([event['seq'] for event in events], list(range(1, len(events) + 1)))

    def test_a_run_of_the_game_checks_against_a_replay_each_side_naming_its_own_goblin(self):
        case = self.strikes_case()
        driver = Driver([traced(41, 300, 290, 1000.0), traced(41, 290, 290, 2500.0), traced(41, 290, 281, 4000.0),
                         traced(41, 281, 270, 5500.0)])
        theirs, compiled, _ = self.replayed(case, driver)
        ours = strikes(self.run_of(case, {'goblin': {'made': ['7v1']}}),
                       [(1.0, 10), (2.5, None), (4.0, 9), (5.5, 11)])
        checks = self.checks(ours, case, against={'original': theirs}, require=['original'])
        self.assertEqual(checks['gap']['status'], 'PASS')
        self.assertEqual(checks['gap']['rows'], [4, 4])
        self.assertAlmostEqual(checks['gap']['expected'], 1.5)
        self.assertEqual(checks['landed']['status'], 'PASS')
        self.assertEqual(checks['damage']['status'], 'PASS')
        own = {item['name']: item for item in
               conformance.original_findings(case, scenario.Side(theirs, compiled), compiled)}
        self.assertEqual(own['strikes in the original']['status'], 'PASS')
        self.assertEqual(own['strikes in the original']['rows'], 4)

    def test_a_line_the_original_refuses_is_a_failed_record_and_a_failure_of_its_side(self):
        case = self.strikes_case()
        theirs, compiled, events = self.replayed(case, Driver([], refused={'level 10'}))
        failed = [event for event in events if event['kind'] == 'command' and event['name'] == 'failed']
        self.assertEqual([(event['line'], event['error']) for event in failed], [('level 10', 'level 10: refused')])
        own = {item['name']: item for item in
               conformance.original_findings(case, scenario.Side(theirs, compiled), compiled)}
        self.assertEqual(own['line 4: level 10 in the original']['status'], 'FAIL')
        self.assertEqual(own['strikes in the original']['status'], 'FAIL')


class CoverageAndLogs(Dirs):
    def test_command_of_appends_coverage_when_given(self):
        case = case_of(base())
        compiled = scenario.compile_case(case, 'C:\\runs\\small')
        with tempfile.TemporaryDirectory() as tmp:
            cov = os.path.join(tmp, 'cov.ron')
            command = scenario.command_of(compiled, 'game.exe', 'C:\\assets', 15800, coverage=cov)
            self.assertEqual(command[:7], ['game.exe', '--assets', 'C:\\assets', '--remote', '15800',
                                           '--coverage', os.path.abspath(cov)])
            self.assertEqual(command[7:], compiled['args'])

    def test_game_log_errors_fail_while_expected_step_failures_and_warnings_behave_properly(self):
        case = case_of(base(script={'steps': ['zoom 2', {'run': 'bad-cmd', 'as': 'bad', 'fails': True}]}, expect=[]))
        # Expected command failure + warning: passes, records warning check.
        run_dir = self.run_of(case, failed={'bad'}).to().write(
            log='    1.000 ERROR opensacred_game::command: bad-cmd: unknown\n'
                '    2.000 WARN  opensacred_game::npcs: minor warning\n'
        )
        findings = scenario.check(run_dir, case)
        self.assertTrue(findings['passed'])
        by_name = {item['name']: item for item in findings['checks']}
        self.assertNotIn('game log', by_name)
        self.assertEqual(by_name['game log warnings']['status'], 'NONE')
        # Unexpected ERROR fails the scenario.
        run_dir2 = self.run_of(case, failed={'bad'}).to().write(
            log='    1.000 ERROR opensacred_game::command: bad-cmd: unknown\n'
                '    3.000 ERROR opensacred_game::scripts: unexpected boom\n'
        )
        findings2 = scenario.check(run_dir2, case)
        self.assertFalse(findings2['passed'])
        by_name2 = {item['name']: item for item in findings2['checks']}
        self.assertEqual(by_name2['game log']['status'], 'FAIL')
        self.assertIn('unexpected boom', by_name2['game log']['detail'])


if __name__ == '__main__':
    unittest.main()
