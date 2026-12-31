#!/usr/bin/env python3
"""Scenarios of opensacred-game: their format, their runs in the game, and the checking of a run against their
expectations (#5474, #5773, #5774, docs/10 §8).

Purpose: a check of the game written as data, run again to the frame. A scenario is a TOML file (or the same schema
in JSON, for generators) of tables alone:

- `[scenario]`: `name` ([a-z0-9-]+, the run directory's) and `about`;
- `[run]`: `game` (the command line's options of a game, none for the menu), `seed`, `step` (`--fixed-step`, ms,
  16), `size` ([1920, 1080]), `events` (the channel's kinds taken beside `command`) and `timeout` (s, 300);
- `[matrix]`: lists of values, a case for each combination, `{name}` replaced by its value in every string;
- `[script]`: `steps`, each a line of the game's script, `{ run = LINE, as = LABEL, fails = true }`, or
  `{ frame = NAME }`;
- `[select.NAME]`: a selection that expectations name by `of`;
- `[[expect]]`: an expectation: a `name`, a selection and one check.

A selection is `event = "KIND NAME"` (the channel's events) or `rows = "LABEL.PATH"` (an array in a labelled step's
JSON), narrowed by `where = { PATH = MATCHER, … }`, and for events by the window `after`/`before` (labels; the run's
start and end by default) and `until = { event, where }`. A check is one of `count` (N, or `{ min, max }`), `first`
(the fields of the first row, `first_by` its seconds after the window's start), `each`, `order` (a list of
`{ event, where }` met in turn), `measure` (`"count"`, `"gap"`, `{ mean = PATH }`, `{ share = { … } }`, at least
`least` rows a side), `json = "LABEL.PATH"` and `frame = NAME` (`same_as` or `differs_from` another frame of the
run, or `matches = "reference"` its reference in the store, `share` the blocks of `sizes.py`'s that may differ, or
must); a measure or a value compares by `equals`, `near`
with `within`, `min`, `max`, `one_of`, `length`, or `against = "NAME"` with `within`, the same measured on another
run. A matcher is a literal, `"$LABEL.PATH"` or `{ near, within, min, max, one_of }`; a tolerance is a number or the widest of `abs`,
`percent` (of the value expected) and `sigmas` (of the two sides' spread). A path's segments part at dots, digits
indexing arrays. A command that fails is a failure unless its step says `fails = true`.

A scenario names the content by its numbers: no step's quoted word and no string expected holds a blank, and none
reads an error's text.

The steps run as one script inside the game (`compile`): `events on command …` first, `wait ready` where `[run]`
names a game, `state` (the label `_start`), the steps, `state` (`_end`), then a wait that the runner ends. The n-th
`command` event of the run is its n-th line, which a label names.

`run` starts the game hidden for each case, under the case's `--seed`, `--fixed-step` and size, with a settings'
directory of its own and the script (`--script`), polls the events' channel over remote control (`--remote` on a
free port) until the script's last line, ends the game and checks the run. A run's directory, `<out>/<case>`, holds
`manifest.json` (the commit, the version, the assets' mark, the seed, the GPU, the size and the times),
`scenario.json` (the case), `script.txt`, `events.jsonl`, `game.log`, `game/` (its settings, saves and heroes),
`frames/` and `findings.json`. `--twice` runs each case again into `<case>-twice`: its frames must agree to the byte
and its events, but for the commands' own, to the field. A failed case prints the line that runs it again. `check`
reads a run's directory again and writes its `findings.json`.

A frame that `matches = "reference"` is compared with the reference of its case, size and name under the run's
assets' mark (`references.py`; `<store>/<mark>/<case>/<WxH>/<frame>.png`, the store `references/scenarios` in the
game's data directory or `--store`): PASS where at most its `share` of the blocks differ (`sizes.SHARE` by default),
FAIL where more do, its blocks that differ marked in `frames/<frame>-diff.png`, NONE where the store holds no such
reference. `--approve` makes the run's frames of those expectations its case's references, in place of all its
earlier ones, before it is checked; the run's `report.html` shows each such frame beside its reference. The store,
like the frames, stays local and is never committed (docs/08 §3).

`replay` plays a case's script live on a game that its remote control drives with no script of its own (the
original's driver), into a run's directory that `check` reads as it reads a run: its waits slept, its outputs and
events made the game's by an adapter, so that a run of the game compares `against` it (conformance.py, `strikes`).

Usage:
  uv run python -I tools/game/scenario.py run FILE --out <scratch>/scenarios [--case CASE] [--twice] [--approve]
  uv run python -I tools/game/scenario.py check RUN [--against original=DIR] [--require original] [--approve]
  uv run python -I tools/game/scenario.py lint <scratch>/small.toml

Expected output: `check` prints a line per check, `PASS strikes: 3 rows` or `FAIL landed: 0.62 / 0.81 within 0.12`
(`NONE` where it cannot be told, such as `against` a run not given), then `N checks, M failed`; the exit code is 1
when one failed. `lint` prints each case's name and its script's lines.
Dependencies: the standard library.
"""
import argparse, datetime, hashlib, itertools, json, math, os, platform, re, shutil, subprocess, sys, time, tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
CHECKOUT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import references  # noqa: E402
import remote  # noqa: E402
import sizes  # noqa: E402

KINDS = ('fight', 'quest', 'clip', 'streaming')
# The script's commands that are the runner's own.
RUNNERS = ('exec', 'quit', 'events')
START, END = '_start', '_end'
# The script's last line, which keeps the game until the runner has read the channel and ends it.
END_WAIT = 'wait seconds 3600'
RUN_DEFAULTS = {'game': '', 'step': 16, 'size': [1920, 1080], 'events': [], 'timeout': 300}
SELECTION = {'event', 'rows', 'where', 'after', 'before', 'until'}
CHECKS = ('count', 'first', 'each', 'order', 'measure', 'json', 'frame')
# A frame's comparisons: with another frame of the run, or with its reference in the store.
FRAMED = ('same_as', 'differs_from', 'matches')
# The value of `matches`, a frame's reference in the store.
REFERENCE = 'reference'
COMPARATORS = {'equals', 'near', 'within', 'min', 'max', 'one_of', 'length', 'against'}
MATCHER = {'near', 'within', 'min', 'max', 'one_of'}
TOLERANCE = {'abs', 'percent', 'sigmas'}
NAME = re.compile(r'[a-z0-9-]+')
LABEL = re.compile(r'[a-z][a-z0-9_-]*')
KEY = re.compile(r'[a-z_][a-z0-9_]*')
PLACEHOLDER = re.compile(r'\{([a-z_][a-z0-9_]*)\}')
QUOTED = re.compile(r'"([^"]*)"|\'([^\']*)\'')
# Bevy's record of the adapter in the game's log, the GPU's driver beside its name.
ADAPTER = re.compile(r'AdapterInfo \{ name: "([^"]*)".*?driver: "([^"]*)", driver_info: "([^"]*)", backend: (\w+)')
# Seconds between two polls of the channel.
POLL = 0.5
MISSING = object()


class ScenarioError(Exception):
    """A scenario that does not read: the file, the table and the key, and why."""


def fail(where, what):
    raise ScenarioError(f'{where}: {what}')


def keys_of(table, allowed, where):
    if not isinstance(table, dict):
        fail(where, 'not a table')
    unknown = sorted(set(table) - set(allowed))
    if unknown:
        fail(where, f'unknown key {", ".join(unknown)}')


def load(path):
    """The scenario of the file `path`, TOML or (`.json`) JSON, checked and with its defaults."""
    with open(path, 'rb') as f:
        raw = f.read()
    try:
        data = json.loads(raw) if path.endswith('.json') else tomllib.loads(raw.decode('utf-8'))
    except (ValueError, tomllib.TOMLDecodeError) as e:
        fail(path, f'does not parse: {e}')
    return read(data, path)


def read(data, where):
    """The scenario of the data `data`, read from `where`: checked, its steps' forms made one, its defaults filled."""
    keys_of(data, {'scenario', 'run', 'matrix', 'script', 'select', 'expect'}, where)
    head = data.get('scenario')
    if head is None:
        fail(where, 'no [scenario]')
    keys_of(head, {'name', 'about'}, f'{where}: [scenario]')
    if not isinstance(head.get('name'), str) or not NAME.fullmatch(head['name']):
        fail(f'{where}: [scenario] name', 'not of [a-z0-9-]+')
    keys_of(data.get('run', {}), set(RUN_DEFAULTS) | {'seed'}, f'{where}: [run]')
    run = dict(RUN_DEFAULTS, **data.get('run', {}))
    run_checks = (('game', str), ('step', int), ('seed', int), ('timeout', (int, float)))
    for key, kind in run_checks:
        if key not in run:
            fail(f'{where}: [run]', f'no {key}')
        if not isinstance(run[key], kind) or isinstance(run[key], bool):
            fail(f'{where}: [run] {key}', 'of the wrong type')
    if not (isinstance(run['size'], list) and len(run['size']) == 2 and all(
            isinstance(n, int) and n > 0 for n in run['size'])):
        fail(f'{where}: [run] size', 'not [width, height]')
    if not isinstance(run['events'], list) or any(kind not in KINDS for kind in run['events']):
        fail(f'{where}: [run] events', f'not a list of {", ".join(KINDS)}')
    matrix = data.get('matrix', {})
    if not isinstance(matrix, dict):
        fail(f'{where}: [matrix]', 'not a table')
    for key, values in matrix.items():
        if not KEY.fullmatch(key):
            fail(f'{where}: [matrix] {key}', 'not of [a-z_][a-z0-9_]*')
        if not isinstance(values, list) or not values or any(isinstance(v, (list, dict)) for v in values):
            fail(f'{where}: [matrix] {key}', 'not a list of values')
    script = data.get('script', {})
    keys_of(script, {'steps'}, f'{where}: [script]')
    steps = [step_of(step, f'{where}: [script] steps {n + 1}', matrix) for n, step in
             enumerate(script.get('steps', []))]
    labels = [step['as'] for step in steps if step.get('as')]
    duplicate = sorted({label for label in labels if labels.count(label) > 1})
    if duplicate:
        fail(f'{where}: [script] steps', f'the label {", ".join(duplicate)} twice')
    labels = set(labels) | {START, END}
    frames = [step['frame'] for step in steps if 'frame' in step]
    if len(set(frames)) < len(frames):
        fail(f'{where}: [script] steps', 'a frame named twice')
    select = data.get('select', {})
    if not isinstance(select, dict):
        fail(f'{where}: [select]', 'not a table')
    for name, selection in select.items():
        selection_of(selection, f'{where}: [select.{name}]', labels)
    frames = set(frames)
    expects = data.get('expect', [])
    if not isinstance(expects, list):
        fail(f'{where}: [[expect]]', 'not an array of tables')
    names = []
    for n, expect in enumerate(expects):
        expect_of(expect, f'{where}: [[expect]] {n + 1}', labels, select, frames)
        names.append(expect['name'])
    duplicate = sorted({name for name in names if names.count(name) > 1})
    if duplicate:
        fail(f'{where}: [[expect]]', f'the name {", ".join(duplicate)} twice')
    return {'name': head['name'], 'about': head.get('about', ''), 'file': where, 'run': run, 'matrix': matrix,
            'steps': steps, 'select': select, 'expect': expects}


def step_of(step, where, matrix):
    """A step in one form: `{run, as, fails}` or `{frame}`."""
    if isinstance(step, str):
        step = {'run': step}
    if not isinstance(step, dict):
        fail(where, 'neither a line nor a table')
    if 'frame' in step:
        keys_of(step, {'frame'}, where)
        if not isinstance(step['frame'], str) or not LABEL.fullmatch(step['frame']):
            fail(f'{where} frame', 'not of [a-z][a-z0-9_-]*')
        return {'frame': step['frame']}
    keys_of(step, {'run', 'as', 'fails'}, where)
    line = step.get('run')
    if not isinstance(line, str) or not line.strip():
        fail(f'{where} run', 'no line')
    words = line.split()
    if words[0] in RUNNERS:
        fail(f'{where} run', f'{words[0]} is the runner\'s')
    if '$' in line:
        fail(f'{where} run', 'a reference in a step: the script is fixed before the game starts')
    for match in QUOTED.finditer(line):
        if re.search(r'\s', match[1] or match[2] or ''):
            fail(f'{where} run', 'a quoted word with a blank: a scenario names the content by its numbers')
    for name in PLACEHOLDER.findall(line):
        if name not in matrix:
            fail(f'{where} run', f'{{{name}}} names no value of [matrix]')
    label = step.get('as')
    if label is not None and (not isinstance(label, str) or not LABEL.fullmatch(label)):
        fail(f'{where} as', 'not of [a-z][a-z0-9_-]*')
    if not isinstance(step.get('fails', False), bool):
        fail(f'{where} fails', 'not true or false')
    return {'run': line.strip(), 'as': label, 'fails': step.get('fails', False)}


def reference_of(value, where, labels):
    """Fails unless the reference `value` (`$LABEL.PATH`) names a label of the steps."""
    label = value[1:].split('.', 1)[0]
    if label not in labels:
        fail(where, f'{value} names no step')


def matcher_of(matcher, where, labels):
    if isinstance(matcher, dict):
        keys_of(matcher, MATCHER, where)
        if 'within' in matcher and 'near' not in matcher:
            fail(where, 'within without near')
        if 'within' in matcher:
            tolerance_of(matcher['within'], f'{where} within')
        for key in ('near', 'min', 'max'):
            if key in matcher:
                number_of(matcher[key], f'{where} {key}', labels)
        if 'one_of' in matcher:
            if not isinstance(matcher['one_of'], list):
                fail(f'{where} one_of', 'not a list')
            for value in matcher['one_of']:
                literal_of(value, f'{where} one_of', labels)
        return
    literal_of(matcher, where, labels)


def literal_of(value, where, labels):
    if isinstance(value, str):
        if value.startswith('$') and not value.startswith('$$'):
            reference_of(value, where, labels)
        elif re.search(r'\s', value):
            fail(where, 'a string with a blank: a scenario expects numbers and names, never a text')
    elif isinstance(value, list):
        for item in value:
            literal_of(item, where, labels)
    elif isinstance(value, dict):
        fail(where, 'a table where a value is expected')


def number_of(value, where, labels):
    if isinstance(value, str) and value.startswith('$') and not value.startswith('$$'):
        reference_of(value, where, labels)
    elif not isinstance(value, (int, float)) or isinstance(value, bool):
        fail(where, 'not a number')


def tolerance_of(within, where):
    if isinstance(within, (int, float)) and not isinstance(within, bool):
        if within < 0:
            fail(where, 'below 0')
        return
    keys_of(within, TOLERANCE, where)
    for key, value in within.items():
        if not isinstance(value, (int, float)) or isinstance(value, bool) or value < 0:
            fail(f'{where} {key}', 'not a number of 0 or more')


def where_of(where_table, where, labels):
    if not isinstance(where_table, dict):
        fail(where, 'not a table')
    for path, matcher in where_table.items():
        matcher_of(matcher, f'{where} {path}', labels)


def selection_of(selection, where, labels, own=False):
    """Checks a selection; `own` for an expectation's, whose keys beside it are its check's."""
    if not own:
        keys_of(selection, SELECTION, where)
    if 'event' in selection and 'rows' in selection:
        fail(where, 'both event and rows')
    if 'event' in selection:
        event = selection['event']
        if not isinstance(event, str) or len(event.split()) != 2:
            fail(f'{where} event', 'not "KIND NAME"')
    if 'rows' in selection:
        if not isinstance(selection['rows'], str):
            fail(f'{where} rows', 'not "LABEL.PATH"')
        reference_of('$' + selection['rows'], f'{where} rows', labels)
        for key in ('after', 'before', 'until'):
            if key in selection:
                fail(f'{where} {key}', "for events alone, not a step's rows")
    for key in ('after', 'before'):
        if key in selection and selection[key] not in labels:
            fail(f'{where} {key}', f'{selection[key]} names no step')
    if 'where' in selection:
        where_of(selection['where'], f'{where} where', labels)
    if 'until' in selection:
        until = selection['until']
        keys_of(until, {'event', 'where'}, f'{where} until')
        if not isinstance(until.get('event'), str) or len(until['event'].split()) != 2:
            fail(f'{where} until event', 'not "KIND NAME"')
        where_of(until.get('where', {}), f'{where} until where', labels)


def expect_of(expect, where, labels, select, frames):
    keys_of(expect, {'name', 'of', 'first_by', 'least', 'share'} | set(FRAMED) | SELECTION | set(CHECKS)
            | COMPARATORS, where)
    if not isinstance(expect.get('name'), str) or not expect['name'].strip():
        fail(f'{where} name', 'none')
    where = f'{where} ({expect["name"]})'
    checks = [key for key in CHECKS if key in expect]
    if len(checks) != 1:
        fail(where, f'not one check of {", ".join(CHECKS)}')
    check = checks[0]
    if 'of' in expect:
        if expect['of'] not in select:
            fail(f'{where} of', f'no [select.{expect["of"]}]')
        others = sorted(SELECTION & set(expect) - {'where'})
        if others:
            fail(where, f'{", ".join(others)} beside of: only where narrows a named selection')
        selection = dict(select[expect['of']])
    else:
        selection = {key: expect[key] for key in SELECTION if key in expect}
    selection_of({key: expect[key] for key in SELECTION if key in expect}, where, labels, own=True)
    chosen = 'event' in selection or 'rows' in selection
    framed = ({'share'} | set(FRAMED)) & set(expect)
    if framed and check != 'frame':
        fail(where, f'{", ".join(sorted(framed))} for frame alone')
    if check == 'frame':
        if chosen or 'where' in expect:
            fail(where, 'frame takes no selection')
        compared_with = [key for key in FRAMED if key in expect]
        if len(compared_with) != 1:
            fail(where, 'not one of same_as, differs_from and matches')
        if compared_with == ['matches'] and expect['matches'] != REFERENCE:
            fail(f'{where} matches', f'not "{REFERENCE}"')
        names = [expect['frame']] + ([] if compared_with == ['matches'] else [expect[compared_with[0]]])
        for name in names:
            if name not in frames:
                fail(where, f'no step takes the frame {name}')
        share = expect.get('share', 0)
        if not is_number(share) or not 0 <= share <= 1:
            fail(f'{where} share', 'not a share of 0 to 1')
    elif check == 'json':
        if chosen or 'where' in expect:
            fail(where, 'json takes no selection')
        if not isinstance(expect['json'], str):
            fail(f'{where} json', 'not "LABEL.PATH"')
        reference_of('$' + expect['json'], f'{where} json', labels)
    elif check == 'order':
        if chosen:
            fail(where, 'order selects its own events: give only its window')
        if not isinstance(expect['order'], list) or not expect['order']:
            fail(f'{where} order', 'not a list')
        for n, step in enumerate(expect['order']):
            keys_of(step, {'event', 'where'}, f'{where} order {n + 1}')
            if not isinstance(step.get('event'), str) or len(step['event'].split()) != 2:
                fail(f'{where} order {n + 1} event', 'not "KIND NAME"')
            where_of(step.get('where', {}), f'{where} order {n + 1} where', labels)
    elif not chosen:
        fail(where, 'no event or rows to check')
    if check == 'count':
        count = expect['count']
        if isinstance(count, dict):
            keys_of(count, {'min', 'max'}, f'{where} count')
        elif not isinstance(count, int) or isinstance(count, bool):
            fail(f'{where} count', 'not N or { min, max }')
    if check in ('first', 'each'):
        where_of(expect[check], f'{where} {check}', labels)
    if 'first_by' in expect and check != 'first':
        fail(f'{where} first_by', 'for first alone')
    if 'least' in expect and check != 'measure':
        fail(f'{where} least', 'for measure alone')
    if check == 'measure':
        measure = expect['measure']
        if measure in ('count', 'gap'):
            pass
        elif isinstance(measure, dict) and len(measure) == 1 and isinstance(measure.get('mean'), str):
            pass
        elif isinstance(measure, dict) and len(measure) == 1 and 'share' in measure:
            where_of(measure['share'], f'{where} measure share', labels)
        else:
            fail(f'{where} measure', 'not "count", "gap", { mean = PATH } or { share = { … } }')
    compared = COMPARATORS & set(expect)
    if check in ('measure', 'json'):
        if not compared - {'within'}:
            fail(where, f'nothing to compare with: {", ".join(sorted(COMPARATORS - {"within"}))}')
        if 'within' in expect:
            if not {'near', 'against'} & set(expect):
                fail(f'{where} within', 'without near or against')
            tolerance_of(expect['within'], f'{where} within')
        if check == 'measure' and {'one_of', 'length'} & compared:
            fail(where, 'one_of and length are for json alone')
        for key in ('near', 'min', 'max'):
            if key in expect:
                number_of(expect[key], f'{where} {key}', labels)
        if 'equals' in expect:
            literal_of(expect['equals'], f'{where} equals', labels)
        if 'one_of' in expect:
            matcher_of({'one_of': expect['one_of']}, where, labels)
        if 'length' in expect and not (isinstance(expect['length'], int) or isinstance(expect['length'], dict)):
            fail(f'{where} length', 'not N or { min, max }')
        if 'against' in expect and not isinstance(expect['against'], str):
            fail(f'{where} against', 'not a run\'s name')
    elif compared:
        fail(where, f'{", ".join(sorted(compared))} for measure and json alone')


def frame_finding(expect, run_dir):
    """The finding of a frame's check: the share of `sizes.py`'s blocks in which it differs from the other frame,
    at most `share` (`sizes.SHARE` by default) for `same_as`, more than `share` (0) for `differs_from`."""
    same = 'same_as' in expect
    other = expect['same_as' if same else 'differs_from']
    paths = [frame_path(run_dir, name) for name in (expect['frame'], other)]
    missing = [path for path in paths if not os.path.exists(path)]
    if missing:
        return finding(expect, 'FAIL', detail=f'no frame {os.path.basename(missing[0])}')
    first, second = (sizes.read_ppm(path) for path in paths)
    if first[:2] != second[:2]:
        return finding(expect, 'FAIL', detail=f'{first[0]}x{first[1]} beside {second[0]}x{second[1]}')
    blocks = (first[0] // sizes.BLOCK) * (first[1] // sizes.BLOCK)
    share = len(sizes.differing_blocks(first, second)) / blocks if blocks else 0.0
    bound = expect.get('share', sizes.SHARE if same else 0.0)
    holds = share <= bound if same else share > bound
    return finding(expect, 'PASS' if holds else 'FAIL', share, bound, rows=blocks,
                   detail='' if holds else ('the blocks that differ' if same else 'too few blocks differ'))


def run_mark(run_dir):
    """The mark of the converted assets that the run in `run_dir` showed, from its manifest, or None."""
    path = os.path.join(run_dir, 'manifest.json')
    if not os.path.exists(path):
        return None
    with open(path, encoding='utf-8', newline='') as f:
        return (json.load(f).get('assets') or {}).get('mark')


def approve_line(run_dir, store):
    """The line that makes the run's frames its case's references in `store`."""
    words = ['check', run_dir, '--approve'] + ([] if store == DEFAULTS['store'] else ['--store', store])
    return ' '.join(['uv run python -I tools/game/scenario.py'] + [script_word(word) for word in words])


def reference_finding(expect, case, run_dir, store, rows):
    """The finding of a frame that matches its reference: the share of `sizes.py`'s blocks in which it differs from
    the reference of the case, its size and its name under the run's mark, at most `share` (`sizes.SHARE` by
    default); NONE where the store holds none. Its row of the report goes into `rows`."""
    path = frame_path(run_dir, expect['frame'])
    if not os.path.exists(path):
        return finding(expect, 'FAIL', detail=f'no frame {os.path.basename(path)}')
    mark = run_mark(run_dir)
    if not store or not mark:
        return finding(expect, 'NONE', detail='no store of references' if not store else
                       "no assets' mark in the run's manifest")
    frame = sizes.read_ppm(path)
    size = frame[:2]
    png = os.path.splitext(path)[0] + '.png'
    references.write_png(png, frame)
    ref = references.reference(store, mark, case['case'], size, expect['frame'])
    row = [case['case'], size, expect['frame'], None, png, ref, None]
    if not os.path.exists(ref):
        rows.append(tuple(row[:3] + ['no reference', png, None, None]))
        return finding(expect, 'NONE', detail=f"no reference under the assets' mark {mark}: approve with "
                                              f'{approve_line(run_dir, store)}')
    theirs = references.read_png(ref)
    if theirs[:2] != size:
        row[3] = f'changed: the reference is {theirs[0]}x{theirs[1]}'
        rows.append(tuple(row))
        return finding(expect, 'FAIL', detail=row[3])
    blocks = sizes.differing_blocks(frame, theirs)
    count = (size[0] // sizes.BLOCK) * (size[1] // sizes.BLOCK)
    share = len(blocks) / count if count else 0.0
    bound = expect.get('share', sizes.SHARE)
    if share <= bound:
        row[3] = 'same'
        rows.append(tuple(row))
        return finding(expect, 'PASS', share, bound, rows=count)
    diff = os.path.splitext(path)[0] + '-diff.png'
    references.write_png(diff, references.marked(frame, blocks, sizes.BLOCK))
    row[3], row[6] = f'changed: {share:.2%} of the blocks differ', diff
    rows.append(tuple(row))
    return finding(expect, 'FAIL', share, bound, rows=count, detail='the blocks that differ')


def approve(run_dir, case, store):
    """Makes the frames of the run in `run_dir` that its expectations match with references its case's references
    under the run's mark, in place of all its earlier ones; returns their paths."""
    names = [expect['frame'] for expect in case['expect'] if expect.get('matches') == REFERENCE]
    if not names:
        return []
    if not store:
        raise ScenarioError('no store of references: give --store')
    mark = run_mark(run_dir)
    if not mark:
        raise ScenarioError(f"{run_dir}: no assets' mark in its manifest: run it first")
    frames = []
    for name in names:
        path = frame_path(run_dir, name)
        if not os.path.exists(path):
            raise ScenarioError(f'{run_dir}: no frame {name}: run it first')
        frame = sizes.read_ppm(path)
        frames.append((frame[:2], name, frame))
    paths = references.approve(store, mark, case['case'], frames)
    print(f'APPROVED {case["case"]}: {len(paths)} frame{"" if len(paths) == 1 else "s"} under the mark {mark} in '
          f'{os.path.abspath(os.path.join(store, mark, case["case"]))}', flush=True)
    return paths


def substitute(value, values):
    """`value` with `{name}` replaced by the case's value of each name: a string that is one placeholder alone
    takes the value itself, a number staying a number."""
    if isinstance(value, str):
        whole = PLACEHOLDER.fullmatch(value)
        if whole and whole[1] in values:
            return values[whole[1]]
        return PLACEHOLDER.sub(lambda m: text_of(values[m[1]]) if m[1] in values else m[0], value)
    if isinstance(value, list):
        return [substitute(item, values) for item in value]
    if isinstance(value, dict):
        return {key: substitute(item, values) for key, item in value.items()}
    return value


def text_of(value):
    return json.dumps(value) if isinstance(value, bool) else str(value)


def cases(scenario):
    """The cases of `scenario`, a case for each combination of its matrix's values in their order, named
    `NAME-KEY=VALUE-…`, or the scenario's own name without a matrix."""
    keys = list(scenario['matrix'])
    found = []
    for combination in itertools.product(*(scenario['matrix'][key] for key in keys)):
        values = dict(zip(keys, combination))
        name = '-'.join([scenario['name']] + [f'{key}={text_of(value)}' for key, value in values.items()])
        found.append({'scenario': scenario['name'], 'case': name, 'values': values, 'file': scenario['file'],
                      'run': scenario['run'], 'steps': substitute(scenario['steps'], values),
                      'select': substitute(scenario['select'], values),
                      'expect': substitute(scenario['expect'], values)})
    return found


def script_word(path):
    """`path` quoted where it holds a blank, as the game's script takes a word."""
    return f'"{path}"' if re.search(r'\s', path) else path


def frame_path(run_dir, name):
    return os.path.join(run_dir, 'frames', f'{name}.ppm')


def compile_case(case, run_dir):
    """The script of `case` for a run in `run_dir`: its lines, the line of each label, each line's step (none for the
    runner's own) and the game's command line, its program and assets left to the runner."""
    run = case['run']
    lines, labels, steps = [], {}, []

    def add(line, step=None, label=None):
        if label:
            labels[label] = len(lines)
        lines.append(line)
        steps.append(step)

    add(' '.join(['events on command'] + run['events']))
    if run['game']:
        add('wait ready')
    add('state', label=START)
    for n, step in enumerate(case['steps']):
        if 'frame' in step:
            add(f'screenshot {script_word(frame_path(run_dir, step["frame"]))}', n)
        else:
            add(step['run'], n, step['as'])
    add('state', label=END)
    add(END_WAIT)
    width, height = run['size']
    args = ['--hidden', '--mute', '--width', str(width), '--height', str(height), '--fixed-step', str(run['step']),
            '--seed', str(run['seed']), *run['game'].split(),
            '--settings', os.path.join(run_dir, 'game', 'settings.toml'),
            '--log-file', os.path.join(run_dir, 'game.log'), '--script', os.path.join(run_dir, 'script.txt')]
    return {'lines': lines, 'labels': labels, 'steps': steps, 'args': args}


def read_events(path):
    """The events of a run's `events.jsonl`, a JSON object a line, by their numbers."""
    with open(path, encoding='utf-8', newline='') as f:
        events = [json.loads(line) for line in f if line.strip()]
    return sorted(events, key=lambda event: event['seq'])


class Side:
    """A run read for checking: its events, its `command` records by the script's lines, and its labels."""

    def __init__(self, run_dir, compiled):
        self.dir = run_dir
        self.events = read_events(os.path.join(run_dir, 'events.jsonl'))
        self.records = [event for event in self.events if event['kind'] == 'command']
        self.compiled = compiled

    def record(self, label):
        line = self.compiled['labels'].get(label)
        return self.records[line] if line is not None and line < len(self.records) else None

    def output(self, label):
        record = self.record(label)
        return record['output'] if record and record['name'] == 'ran' else MISSING

    def resolve(self, value):
        """A value, `$LABEL.PATH` read from the labelled step's output, `$$…` a literal `$…`."""
        if isinstance(value, str) and value.startswith('$$'):
            return value[1:]
        if isinstance(value, str) and value.startswith('$'):
            label, _, path = value[1:].partition('.')
            return get(self.output(label), path)
        return value


def get(value, path):
    """The value at `path` within `value`: keys at dots, digits indexing an array (`-1` its last); MISSING where none
    is."""
    if not path:
        return value
    for segment in path.split('.'):
        if isinstance(value, list) and re.fullmatch(r'-?\d+', segment):
            index = int(segment)
            if not -len(value) <= index < len(value):
                return MISSING
            value = value[index]
        elif isinstance(value, dict) and segment in value:
            value = value[segment]
        else:
            return MISSING
    return value


def is_number(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def equal(a, b):
    """JSON's equality: numbers by value, booleans only as booleans."""
    if isinstance(a, bool) or isinstance(b, bool):
        return isinstance(a, bool) and isinstance(b, bool) and a == b
    if is_number(a) and is_number(b):
        return a == b
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(equal(x, y) for x, y in zip(a, b))
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(equal(a[key], b[key]) for key in a)
    return type(a) is type(b) and a == b


def tolerance(within, expected, variance):
    """The tolerance `within` about `expected`: a number absolute, or the widest of `abs`, `percent` of the value
    expected and `sigmas` of the spread `sqrt(variance)`."""
    if within is None:
        return 0.0
    if is_number(within):
        return float(within)
    return max(within.get('abs', 0.0), within.get('percent', 0.0) / 100 * abs(expected),
               within.get('sigmas', 0.0) * math.sqrt(max(variance, 1e-9)))


def matches(value, matcher, side):
    if value is MISSING:
        return False
    if isinstance(matcher, dict):
        if 'near' in matcher:
            near = side.resolve(matcher['near'])
            if not (is_number(value) and is_number(near)
                    and abs(value - near) <= tolerance(matcher.get('within'), near, 0.0)):
                return False
        for key, holds in (('min', lambda v, bound: v >= bound), ('max', lambda v, bound: v <= bound)):
            if key in matcher:
                bound = side.resolve(matcher[key])
                if not (is_number(value) and is_number(bound) and holds(value, bound)):
                    return False
        if 'one_of' in matcher and not any(equal(value, side.resolve(item)) for item in matcher['one_of']):
            return False
        return True
    return equal(value, side.resolve(matcher))


def fields_match(row, where_table, side):
    return all(matches(get(row, path), matcher, side) for path, matcher in where_table.items())


class Missing(Exception):
    """What a check needs and the run has not: a step's record, a window's end."""


def window(selection, side):
    """The events of the selection's window, by their numbers, and its start's time: the step's after which it opens,
    else the run's first line's."""
    events, start = side.events, side.records[0]['time'] if side.records else 0.0
    if 'after' in selection:
        record = side.record(selection['after'])
        if record is None:
            raise Missing(f'no record of the step {selection["after"]}')
        events = [event for event in events if event['seq'] > record['seq']]
        start = record['time']
    if 'before' in selection:
        record = side.record(selection['before'])
        if record is None:
            raise Missing(f'no record of the step {selection["before"]}')
        events = [event for event in events if event['seq'] < record['seq']]
    if 'until' in selection:
        until = selection['until']
        kind, name = until['event'].split()
        end = next((event for event in events if event['kind'] == kind and event['name'] == name
                    and fields_match(event, until.get('where', {}), side)), None)
        if end is None:
            raise Missing(f'until {until["event"]} never met')
        events = [event for event in events if event['seq'] < end['seq']]
    return events, start


def rows_of(selection, side):
    """The rows selected, and the window's start's time."""
    where_table = selection.get('where', {})
    if 'rows' in selection:
        rows = side.resolve('$' + selection['rows'])
        if not isinstance(rows, list):
            raise Missing(f'{selection["rows"]}: no array')
        return [row for row in rows if fields_match(row, where_table, side)], 0.0
    events, start = window(selection, side)
    kind, name = selection['event'].split()
    return [event for event in events if event['kind'] == kind and event['name'] == name
            and fields_match(event, where_table, side)], start


def measured(measure, rows, least, side):
    """The value measured over `rows` and its variance, or None under `least` rows (the measure's own least at
    least: 2 for a gap, 1 for a mean or a share)."""
    if measure == 'count':
        return (len(rows), 0.0) if len(rows) >= least else None
    if measure == 'gap':
        if len(rows) < max(2, least):
            return None
        return (rows[-1]['time'] - rows[0]['time']) / (len(rows) - 1), 0.0
    if len(rows) < max(1, least):
        return None
    if 'mean' in measure:
        values = [get(row, measure['mean']) for row in rows]
        if not all(is_number(value) for value in values):
            raise Missing(f'a row without a number at {measure["mean"]}')
        mean = sum(values) / len(values)
        spread = sum((v - mean) ** 2 for v in values) / (len(values) - 1) if len(values) > 1 else 0.0
        return mean, spread / len(values)
    share = sum(1 for row in rows if fields_match(row, measure['share'], side)) / len(rows)
    return share, share * (1 - share) / len(rows)


def finding(expect, status, measured_value=None, expected=None, within=None, rows=None, detail=''):
    return {'name': expect['name'] if isinstance(expect, dict) else expect, 'status': status,
            'measured': measured_value, 'expected': expected, 'tolerance': within, 'rows': rows, 'detail': detail}


def selection_for(expect, case):
    if 'of' in expect:
        selection = dict(case['select'][expect['of']])
        selection['where'] = {**selection.get('where', {}), **expect.get('where', {})}
        return selection
    return {key: expect[key] for key in SELECTION if key in expect}


def value_of(expect, case, side):
    """The value an expectation compares, with its variance and its rows' count; None where it cannot be told."""
    if 'json' in expect:
        value = side.resolve('$' + expect['json'])
        if value is MISSING:
            raise Missing(f'nothing at {expect["json"]}')
        return value, 0.0, None
    rows, _ = rows_of(selection_for(expect, case), side)
    result = measured(expect['measure'], rows, expect.get('least', 0), side)
    return (None, None, len(rows)) if result is None else (*result, len(rows))


def compare(expect, case, side, against, require):
    """The finding of a measure or a value against its comparators."""
    value, variance, count = value_of(expect, case, side)
    if value is None:
        return finding(expect, 'NONE', rows=count, detail='too few rows to measure')
    failures, expected, within = [], None, None
    if 'equals' in expect:
        expected = side.resolve(expect['equals'])
        if not equal(value, expected):
            failures.append(f'not {json.dumps(expected)}')
    if 'near' in expect:
        expected = side.resolve(expect['near'])
        within = tolerance(expect.get('within'), expected, variance) if is_number(expected) else None
        if not (is_number(value) and within is not None and abs(value - expected) <= within):
            failures.append(f'not within {within} of {expected}')
    for key, holds in (('min', lambda v, bound: v >= bound), ('max', lambda v, bound: v <= bound)):
        if key in expect:
            bound = side.resolve(expect[key])
            if not (is_number(value) and is_number(bound) and holds(value, bound)):
                failures.append(f'{key} {bound}')
    if 'one_of' in expect and not any(equal(value, side.resolve(item)) for item in expect['one_of']):
        failures.append(f'not one of {json.dumps(expect["one_of"])}')
    if 'length' in expect:
        length = len(value) if isinstance(value, (list, str, dict)) else None
        bounds = expect['length']
        if length is None or (length != bounds if isinstance(bounds, int) else not (
                bounds.get('min', length) <= length <= bounds.get('max', length))):
            failures.append(f'length {length}, not {json.dumps(bounds)}')
    if 'against' in expect:
        other = against.get(expect['against'])
        if other is None:
            status = 'FAIL' if expect['against'] in require else 'NONE'
            return finding(expect, status, value, rows=count, detail=f'no run {expect["against"]}')
        theirs, their_variance, their_count = value_of(expect, case, other)
        if theirs is None:
            return finding(expect, 'NONE', value, rows=count,
                           detail=f'too few rows to measure in {expect["against"]}')
        expected = theirs
        within = tolerance(expect.get('within'), theirs, variance + their_variance)
        if not (is_number(value) and is_number(theirs) and abs(value - theirs) <= within):
            failures.append(f'not within {within:.4g} of {expect["against"]}\'s {theirs:.4g}')
        count = [count, their_count]
    return finding(expect, 'FAIL' if failures else 'PASS', value, expected, within, count, '; '.join(failures))


def evaluate(expect, case, side, against, require, store=None, rows=None):
    """The finding of one expectation on the run `side`, `against` the runs by their names, a frame's reference read
    from `store` and its row of the report put into `rows`."""
    try:
        if 'frame' in expect and 'matches' in expect:
            return reference_finding(expect, case, side.dir, store, [] if rows is None else rows)
        if 'frame' in expect:
            return frame_finding(expect, side.dir)
        if 'measure' in expect or 'json' in expect:
            return compare(expect, case, side, against, require)
        selection = selection_for(expect, case)
        if 'order' in expect:
            events, _ = window(selection, side)
            met, wanted = [], list(expect['order'])
            for event in events:
                step = wanted[len(met)]
                kind, name = step['event'].split()
                if event['kind'] == kind and event['name'] == name and fields_match(event, step.get('where', {}),
                                                                                       side):
                    met.append(event['seq'])
                    if len(met) == len(wanted):
                        return finding(expect, 'PASS', met, rows=len(met))
            return finding(expect, 'FAIL', met, rows=len(met), detail=f'{wanted[len(met)]["event"]} not met')
        rows, start = rows_of(selection, side)
        if 'count' in expect:
            spec = expect['count']
            holds = len(rows) == spec if isinstance(spec, int) else (
                    spec.get('min', len(rows)) <= len(rows) <= spec.get('max', len(rows)))
            return finding(expect, 'PASS' if holds else 'FAIL', len(rows), spec, rows=len(rows))
        if not rows:
            return finding(expect, 'FAIL', rows=0, detail='no row')
        if 'first' in expect:
            row = rows[0]
            if not fields_match(row, expect['first'], side):
                return finding(expect, 'FAIL', row.get('seq'), rows=len(rows), detail='the first row differs')
            if 'first_by' in expect and row['time'] - start > expect['first_by']:
                return finding(expect, 'FAIL', row['time'] - start, expect['first_by'], rows=len(rows),
                               detail='too late')
            return finding(expect, 'PASS', row.get('seq'), rows=len(rows))
        differing = next((row for row in rows if not fields_match(row, expect['each'], side)), None)
        if differing is not None:
            return finding(expect, 'FAIL', differing.get('seq'), rows=len(rows), detail='a row differs')
        return finding(expect, 'PASS', rows=len(rows))
    except Missing as e:
        return finding(expect, 'FAIL', detail=str(e))


def commands_findings(case, side, lines):
    """A finding for each line whose record is missing, differs, or fails where its step does not say so, or runs
    where it does."""
    found = []
    for n, line in enumerate(lines):
        what = f'line {n + 1}: {line}'
        if n >= len(side.records):
            found.append(finding(what, 'FAIL', detail='the run ended before it'))
            break
        record = side.records[n]
        if record['line'] != line:
            found.append(finding(what, 'FAIL', detail=f'the run ran {record["line"]}'))
            break
        step = side.compiled['steps'][n]
        fails = step is not None and case['steps'][step].get('fails', False)
        if record['name'] == 'failed' and not fails:
            found.append(finding(what, 'FAIL', detail=record.get('error', '')))
        elif record['name'] == 'ran' and fails:
            found.append(finding(what, 'FAIL', detail='it ran, where it should fail'))
    return found


def unrepeated(side):
    """Why the run may not repeat, none where it does: an event lost between those read, or a hold of the fixed step
    given up, whose steps ran on by the wall clock (`fixed_step::decide`), as a system of the world's building that
    the held frames skip would make it."""
    seqs = [event['seq'] for event in side.events]
    if any(b != a + 1 for a, b in zip(seqs, seqs[1:])):
        return 'an event lost between those read'
    log = os.path.join(side.dir, 'game.log')
    if os.path.exists(log):
        with open(log, encoding='utf-8', errors='replace', newline='') as f:
            given_up = re.search(r'fixed step: held \d+ s by ([^;\n]*)', f.read())
        if given_up:
            return f'a hold of the fixed step given up: {given_up[1]}'
    return None


def script_lines(run_dir, compiled):
    """The lines that ran: the run's `script.txt` where it has one, else those compiled."""
    path = os.path.join(run_dir, 'script.txt')
    if not os.path.exists(path):
        return compiled['lines']
    with open(path, encoding='utf-8', newline='') as f:
        return [line.strip() for line in f if line.strip()]


def log_findings(case, run_dir):
    """Audits `game.log` of `run_dir` for ERROR and WARN records, excluding expected command failures of steps with
    `fails = true`."""
    log = os.path.join(run_dir, 'game.log')
    records = remote.read_log_file(log)
    if not records:
        return []
    expected_failures = {step['run'] for step in case['steps'] if step.get('fails') and 'run' in step}
    allow_errors = ()
    if expected_failures:
        allow_errors = (lambda rec: rec.get('target') == 'opensacred_game::command' and any(
            rec.get('message', '').startswith(f'{line}: ') for line in expected_failures),)
    errors, warnings = remote.audit_logs(records, allow_errors=allow_errors)
    found = []
    if errors:
        detail = '; '.join(remote.format_log_record(r) for r in errors[:5])
        if len(errors) > 5:
            detail += f'; ... (+{len(errors) - 5} more)'
        found.append(finding('game log', 'FAIL', rows=len(errors), detail=detail))
    if warnings:
        detail = '; '.join(remote.format_log_record(r) for r in warnings[:5])
        if len(warnings) > 5:
            detail += f'; ... (+{len(warnings) - 5} more)'
        found.append(finding('game log warnings', 'NONE', rows=len(warnings), detail=detail))
    return found


def check(run_dir, case, against=None, require=(), again='', extra=(), store=None):
    """The findings of the run in `run_dir` of `case`, compared `against` the runs' directories by name, written to
    its `findings.json`, the findings `extra` of the runner after its own; a run named in `require` and not given
    fails what compares with it. Its frames that match references are compared with `store`'s, and shown beside
    them in its `report.html`."""
    compiled = compile_case(case, run_dir)
    side = Side(run_dir, compiled)
    others = {name: Side(path, compile_case(case, path)) for name, path in (against or {}).items()}
    checks = commands_findings(case, side, script_lines(run_dir, compiled))
    rows = []
    checks += [evaluate(expect, case, side, others, set(require), store, rows) for expect in case['expect']]
    page = os.path.join(run_dir, references.REPORT)
    if os.path.exists(page):
        os.remove(page)
    if rows:
        references.report(run_dir, rows, None, 'scenario.py')
    checks += list(extra)
    checks += log_findings(case, run_dir)
    why = unrepeated(side)
    if why:
        checks.append(finding('the run repeats', 'FAIL', detail=why))
    findings = {'scenario': case['scenario'], 'case': case['case'], 'passed': all(
        check['status'] != 'FAIL' for check in checks), 'deterministic': why is None, 'again': again,
                'checks': checks}
    with open(os.path.join(run_dir, 'findings.json'), 'w', encoding='utf-8', newline='') as f:
        json.dump(findings, f, indent=1)
        f.write('\n')
    return findings


def commit_of(checkout):
    """The checkout's commit and whether its tree differs from it; nones where git cannot tell."""
    try:
        head = subprocess.run(['git', '-C', checkout, 'rev-parse', 'HEAD'], capture_output=True, text=True,
                              check=True).stdout.strip()
        status = subprocess.run(['git', '-C', checkout, 'status', '--porcelain'], capture_output=True, text=True,
                                check=True).stdout
    except (OSError, subprocess.CalledProcessError):
        return None, None
    return head, bool(status.strip())


def converted_of(assets):
    """The text of the assets' `converted.ron`, which only `install` writes; none in a developer's assets."""
    path = os.path.join(assets, 'converted.ron')
    if not os.path.exists(path):
        return None
    with open(path, encoding='utf-8', newline='') as f:
        return f.read().strip()


def sha256_of(path):
    with open(path, 'rb') as f:
        return hashlib.sha256(f.read()).hexdigest()


def manifest_of(case, run_dir, given):
    """The manifest of the run in `run_dir`: what the runner was `given` (the scenario's file, the commit, the
    assets, their mark, the game, its command line, the start and the seconds), the case's seed, step and size, and
    what the run told: the version and the seeds of its first `state`, the GPU of its log."""
    side = Side(run_dir, compile_case(case, run_dir))
    state = side.output(START)
    state = state if isinstance(state, dict) else {}
    adapter = None
    log = os.path.join(run_dir, 'game.log')
    if os.path.exists(log):
        with open(log, encoding='utf-8', errors='replace', newline='') as f:
            adapter = ADAPTER.search(f.read())
    commit, dirty = given['commit']
    return {
        'scenario': {'file': given['file'], 'sha256': given['sha256'], 'case': case['case'],
                     'values': case['values']},
        'commit': commit, 'dirty': dirty, 'version': state.get('version'),
        'assets': {'path': given['assets'], 'mark': given['mark'], 'converted': given['converted']},
        'seed': case['run']['seed'], 'game_seed': state.get('game_seed'), 'step': case['run']['step'],
        'size': case['run']['size'],
        'gpu': {'adapter': state.get('gpu'), 'name': adapter[1] if adapter else None,
                'driver': adapter[2] if adapter else None, 'driver_info': adapter[3] if adapter else None,
                'backend': adapter[4] if adapter else None},
        'game': given['game'], 'argv': given['argv'], 'os': platform.platform(), 'started': given['started'],
        'seconds': given['seconds'],
    }


def command_of(compiled, game, assets, port, coverage=None):
    """The game's command line of a run: the program, the assets, remote control's port, optional coverage, then the
    case's."""
    return [game, '--assets', assets, '--remote', str(port), *remote.coverage_args(coverage), *compiled['args']]


def poll(port, process, timeout, end):
    """The channel's events up to the `command` record of the line `end`, polled every `POLL` seconds, those after it
    left out, which the game makes as it goes on until it is ended; and why it stopped short, none where the line
    came: the game ended, or `timeout` seconds went by."""
    events, after, start = [], 1, time.monotonic()
    while True:
        if process.poll() is not None:
            return events, f'the game ended ({process.returncode}) before the script did'
        if time.monotonic() - start > timeout:
            return events, f'the script did not end in {timeout} s'
        try:
            answer = remote.call(port, 'opensacred/events', {'after': after})
        except (ConnectionError, RuntimeError, OSError):
            time.sleep(POLL)
            continue
        for event in answer['events']:
            events.append(event)
            if event['kind'] == 'command' and event.get('line') == end:
                return events, None
        if answer['events']:
            after = answer['events'][-1]['seq'] + 1
        time.sleep(POLL)


def write_case(case, run_dir, compiled):
    """Writes the script `compiled` of `case` and the case itself into the run's directory `run_dir`."""
    with open(os.path.join(run_dir, 'script.txt'), 'w', encoding='utf-8', newline='') as f:
        f.write('\n'.join(compiled['lines']) + '\n')
    with open(os.path.join(run_dir, 'scenario.json'), 'w', encoding='utf-8', newline='') as f:
        json.dump(case, f, indent=1)
        f.write('\n')


def write_events(run_dir, events):
    with open(os.path.join(run_dir, 'events.jsonl'), 'w', encoding='utf-8', newline='') as f:
        for event in events:
            f.write(json.dumps(event) + '\n')


def run_case(case, run_dir, game, assets, given, coverage=None):
    """Runs `case` in the game into `run_dir`, written anew: its script, the game polled until the script's end and
    ended, its events and its manifest; gives why the run fell short, none where it did not."""
    shutil.rmtree(run_dir, ignore_errors=True)
    for sub in ('frames', 'game'):
        os.makedirs(os.path.join(run_dir, sub))
    compiled = compile_case(case, run_dir)
    write_case(case, run_dir, compiled)
    command = command_of(compiled, game, assets, sizes.free_port(), coverage=coverage)
    port = int(command[command.index('--remote') + 1])
    started, start = datetime.datetime.now(datetime.timezone.utc).isoformat(), time.monotonic()
    process = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        events, short = poll(port, process, case['run']['timeout'], compiled['lines'][-1])
    finally:
        try:
            remote.call(port, 'opensacred/exec', {'line': 'quit'})
        except (ConnectionError, RuntimeError, OSError):
            pass
        try:
            process.wait(30)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
    write_events(run_dir, events)
    manifest = manifest_of(case, run_dir, dict(given, argv=command, started=started,
                                               seconds=round(time.monotonic() - start, 3)))
    with open(os.path.join(run_dir, 'manifest.json'), 'w', encoding='utf-8', newline='') as f:
        json.dump(manifest, f, indent=1)
        f.write('\n')
    return short


def replay(endpoint, case, run_dir, adapter, sleep=time.sleep, ready=180):
    """Plays the script of `case` live on `endpoint` (`call` and `exec`, as `compare.Endpoint`) into `run_dir`,
    written anew: its script, the case, and in `events.jsonl` a `command` record of each line, stamped with the
    time it began, followed by the events that `adapter` read after it.

    `events on KIND…` starts the adapter's events, `wait ready` polls the state for `ready` (at most `ready` s),
    `state` is the state's call, `wait steps N` sleeps N of the case's steps and `wait seconds S` S seconds, and the
    last line (`END_WAIT`) ends the replay; every other line runs through `exec`, its lines made the game's output
    by the adapter. A line that raises is a `failed` record. The adapter gives `start(endpoint, kinds)` (the output
    of `events on`), `output(line, lines)` (the line's JSON where the game makes one, else its lines),
    `events(endpoint)` (the events since its last call, each with its kind, name and time), `stop(endpoint)` and
    `now()` (its events' clock, in seconds)."""
    shutil.rmtree(run_dir, ignore_errors=True)
    os.makedirs(run_dir)
    compiled = compile_case(case, run_dir)
    write_case(case, run_dir, compiled)
    events = []

    def push(event):
        events.append(dict(event, seq=len(events) + 1))

    try:
        for line in compiled['lines']:
            words, began = line.split(), adapter.now()
            try:
                if line == END_WAIT:
                    output = []
                elif words[:2] == ['events', 'on']:
                    output = adapter.start(endpoint, words[2:])
                elif line == 'wait ready':
                    end = time.monotonic() + ready
                    while not endpoint.call('opensacred/state').get('ready'):
                        if time.monotonic() > end:
                            raise RuntimeError(f'not ready in {ready} s')
                        sleep(POLL)
                    output = []
                elif line == 'state':
                    output = endpoint.call('opensacred/state')
                elif words[:2] == ['wait', 'steps'] and len(words) == 3:
                    sleep(int(words[2]) * case['run']['step'] / 1000)
                    output = []
                elif words[:2] == ['wait', 'seconds'] and len(words) == 3:
                    sleep(float(words[2]))
                    output = []
                else:
                    output = adapter.output(line, endpoint.exec(line))
                push({'kind': 'command', 'name': 'ran', 'line': line, 'output': output, 'time': began})
            except (RuntimeError, OSError, ValueError, KeyError, IndexError) as e:
                push({'kind': 'command', 'name': 'failed', 'line': line, 'error': str(e), 'time': began})
            for event in adapter.events(endpoint):
                push(event)
    finally:
        try:
            adapter.stop(endpoint)
        finally:
            write_events(run_dir, events)
    return compiled


def twice_findings(first_dir, second_dir, case):
    """The findings of a case run twice: each frame the same to the byte, and the events but the commands' own the
    same to the field, their numbers aside."""
    found = []
    for step in case['steps']:
        if 'frame' in step:
            name = f'twice: frame {step["frame"]}'
            paths = [frame_path(run_dir, step['frame']) for run_dir in (first_dir, second_dir)]
            if not all(os.path.exists(path) for path in paths):
                found.append(finding(name, 'FAIL', detail='a run has no such frame'))
            else:
                same = sizes.identical(*paths)
                found.append(finding(name, 'PASS' if same else 'FAIL', detail='' if same else 'the frames differ'))
    runs = [[{key: value for key, value in event.items() if key != 'seq'}
             for event in read_events(os.path.join(run_dir, 'events.jsonl')) if event['kind'] != 'command']
            for run_dir in (first_dir, second_dir)]
    parted = next((n for n, (a, b) in enumerate(zip(*runs)) if a != b), None)
    if parted is None and len(runs[0]) != len(runs[1]):
        parted = min(len(runs[0]), len(runs[1]))
    if parted is None:
        found.append(finding('twice: events', 'PASS', rows=len(runs[0])))
    else:
        found.append(finding('twice: events', 'FAIL', rows=[len(runs[0]), len(runs[1])],
                             detail=f'they part at the event {parted + 1}'))
    return found


def again_line(path, case, out, args):
    """The line that runs one case again, as it ran."""
    words = ['run', path, '--case', case['case'], '--out', out]
    for flag in ('seed', 'game', 'assets', 'store', 'coverage'):
        value = getattr(args, flag, None)
        if value is not None and value != DEFAULTS.get(flag):
            words += [f'--{flag}', str(value)]
    if args.twice:
        words.append('--twice')
    for flag in ('against', 'require'):
        for item in getattr(args, flag):
            words += [f'--{flag}', item]
    return ' '.join(['uv run python -I tools/game/scenario.py'] + [script_word(word) for word in words])


def given_of(path, game, assets):
    """What the runs of the scenario's file `path` in the build `game` on the converted `assets` are given, for
    their manifests."""
    assets = os.path.abspath(assets)
    return {'file': path, 'sha256': sha256_of(path), 'commit': commit_of(CHECKOUT), 'assets': assets,
            'mark': references.assets_mark(assets), 'converted': converted_of(assets), 'game': game}


def run_scenario(args):
    """`scenario.py run`: each case asked run, twice under `--twice`, checked, reported; whether all passed."""
    scenario = load(args.file)
    found = cases(scenario)
    if args.case:
        unknown = sorted(set(args.case) - {case['case'] for case in found})
        if unknown:
            raise ScenarioError(f'{args.file}: no case {", ".join(unknown)}: '
                                f'{", ".join(case["case"] for case in found)}')
        found = [case for case in found if case['case'] in args.case]
    given = given_of(args.file, args.game, args.assets)
    assets = given['assets']
    passed = True
    for case in found:
        if args.seed is not None:
            case = dict(case, run=dict(case['run'], seed=args.seed))
        run_dir = os.path.join(args.out, case['case'])
        extra = []
        short = run_case(case, run_dir, args.game, assets, given, coverage=args.coverage)
        if short:
            extra.append(finding('run', 'FAIL', detail=short))
        if args.twice:
            second = f'{run_dir}-twice'
            short = run_case(case, second, args.game, assets, given, coverage=args.coverage)
            extra += [finding('run twice', 'FAIL', detail=short)] if short else twice_findings(run_dir, second, case)
        if args.approve and not short:
            approve(run_dir, case, args.store)
        against = {}
        for item in args.against:
            name, _, path = item.partition('=')
            against[name] = os.path.join(path, case['case']) if os.path.isdir(os.path.join(path, case['case'])) \
                else path
        findings = check(run_dir, case, against, args.require, again_line(args.file, case, args.out, args), extra,
                         args.store)
        print(case['case'])
        print('\n'.join(f'  {line}' for line in report(findings)))
        page = os.path.join(run_dir, references.REPORT)
        if os.path.exists(page):
            print(f'  the frames beside their references: {page}')
        passed = passed and findings['passed']
    return passed


def shown(value):
    if isinstance(value, float):
        return f'{value:.4g}'
    return json.dumps(value)


def told(item):
    """A finding's words after its status: its name, the value measured and expected, its rows and its detail."""
    text = item['name']
    if item['measured'] is not None:
        text += f': {shown(item["measured"])}'
        if item['expected'] is not None:
            text += f' / {shown(item["expected"])}'
    if item['rows'] is not None:
        text += f' ({shown(item["rows"])} rows)'
    if item['detail']:
        text += f' - {item["detail"]}'
    return text


def report(findings):
    """The findings' lines: a check each, then the count."""
    lines = [f'{item["status"]} {told(item)}' for item in findings['checks']]
    failed = sum(1 for item in findings['checks'] if item['status'] == 'FAIL')
    lines.append(f'{len(findings["checks"])} checks, {failed} failed'
                 + ('' if findings['deterministic'] else ', the run not deterministic'))
    if not findings['passed'] and findings['again']:
        lines.append(f'again: {findings["again"]}')
    return lines


EXE = 'opensacred-game.exe' if os.name == 'nt' else 'opensacred-game'
DEFAULTS = {
    'game': os.path.join(CHECKOUT, 'target', 'release', EXE),
    'assets': os.path.join(CHECKOUT, 'assets') if os.path.isdir(os.path.join(CHECKOUT, 'assets'))
    else os.path.join(CHECKOUT, '..', '..', '..', 'assets'),
    'store': references.default_store('scenarios'),
}


def references_options(p):
    """The options of the reference frames' store: `--store` and `--approve`."""
    p.add_argument('--store', default=DEFAULTS['store'],
                   help="the store of the reference frames: references/scenarios in the game's data directory by "
                        "default")
    p.add_argument('--approve', action='store_true',
                   help="make the run's frames that match references its case's references, then check it")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    sub = parser.add_subparsers(dest='call', required=True)
    p = sub.add_parser('run', help="run a scenario's cases in the game and check them")
    p.add_argument('file')
    p.add_argument('--out', required=True, help="the directory of the runs, a case's run in <out>/<case>")
    p.add_argument('--case', action='append', default=[], help='a case to run, by its name: all by default')
    p.add_argument('--seed', type=int, help="the seed of the runs' rolls, instead of the scenario's")
    p.add_argument('--twice', action='store_true', help='run each case twice: the frames and the events must agree')
    p.add_argument('--game', default=DEFAULTS['game'], help="the game's build: the checkout's release build by default")
    p.add_argument('--assets', default=DEFAULTS['assets'],
                   help="the converted assets: the checkout's, or the main checkout's from a worktree")
    p.add_argument('--coverage', help='merge content coverage into this RON file (--coverage FILE)')
    p.add_argument('--against', action='append', default=[], metavar='NAME=DIR',
                   help="the runs to compare with, by the name that the expectations' against give: DIR/<case>, "
                        "or DIR itself")
    p.add_argument('--require', action='append', default=[], metavar='NAME',
                   help='fail, not NONE, what compares with a run of that name not given')
    references_options(p)
    p = sub.add_parser('check', help="check again a run's directory, its scenario.json and events.jsonl")
    p.add_argument('run')
    p.add_argument('--against', action='append', default=[], metavar='NAME=DIR',
                   help='a run to compare with, by the name that the expectations\' against give')
    p.add_argument('--require', action='append', default=[], metavar='NAME',
                   help='fail, not NONE, what compares with a run of that name not given')
    references_options(p)
    p = sub.add_parser('lint', help="read scenarios and print their cases' scripts")
    p.add_argument('files', nargs='+')
    args = parser.parse_args()
    if args.call == 'run':
        try:
            return 0 if run_scenario(args) else 1
        except ScenarioError as e:
            print(e, file=sys.stderr)
            return 1
    if args.call == 'lint':
        try:
            for path in args.files:
                for case in cases(load(path)):
                    print(case['case'])
                    for line in compile_case(case, '<run>')['lines']:
                        print(f'  {line}')
        except ScenarioError as e:
            print(e, file=sys.stderr)
            return 1
        return 0
    with open(os.path.join(args.run, 'scenario.json'), encoding='utf-8', newline='') as f:
        case = json.load(f)
    against = dict(item.split('=', 1) for item in args.against)
    try:
        if args.approve:
            approve(args.run, case, args.store)
    except ScenarioError as e:
        print(e, file=sys.stderr)
        return 1
    findings = check(args.run, case, against, args.require, store=args.store)
    print('\n'.join(report(findings)))
    page = os.path.join(args.run, references.REPORT)
    if os.path.exists(page):
        print(f'the frames beside their references: {page}')
    return 0 if findings['passed'] else 1


if __name__ == '__main__':
    sys.exit(main())
