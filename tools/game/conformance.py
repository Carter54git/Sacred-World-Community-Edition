#!/usr/bin/env python3
"""A conformance run of opensacred-game against the original (#600, docs/03 §3.7, §3.8).

Purpose: the checks of the game's rules against the original's, repeated with one command after a change. Both games
must run with their remote control, the game with `--remote` (this worktree's port as remote.py finds it,
#1397, else 127.0.0.1:15702) and the original under `tools/original/host.py` (127.0.0.1:15703); `strikes` alone starts
a game of its own (`--game`, `--game-assets`) and needs only the original. The run starts them afresh
(`new-game --class seraphim` in the game, `load SAVE` in the original, a save of the Seraphim's new game) and goes
through its suites, each check printing PASS or FAIL:

- `experience`: a hostile goblin warrior of each of several levels made beside the hero and killed by `kill`, for a
  hero of level 1 and of level 30; the experience gained must be the same;
- `hero`: the hero's `stats` at the levels 1, 10 and 30, the original's raw values taken through their multipliers
  (`compare.py`);
- `stats`: creatures of several types at several levels, made beside the heroes (`spawn … --peaceful --immortal`),
  their `stats` compared likewise;
- `places`: the scripts' creatures of a few places whose cells and levels are fixed (the guards of 52,39 and their
  captains, quest 15004's giver, the stable of 64,41), paired by type and cell: their levels, most health, hostility and rank must agree;
- `regeneration`: at the stable of 64,41, with no hostile about it, the health gained over 20 s of world time from 1
  (`heal --to 1`, the world paused while it is set and read): of a peaceful goblin warrior of level 50, which regenerates at `RegInFight`; of the hero of level 1
  and of level 30 alone (`RegNoEnemy`), and of level 30 beside a hostile goblin warrior (`RegInFight`); the rates
  must agree within two points of health over the time or 3 %, whichever is wider;
- `strikes`: the scenario `tools/game/scenarios/strikes.toml`, a hostile goblin warrior beside the hero, both of level
  1, then 10, then 21 (the bands of #615's factor), its strikes over 40 s: each case run in the game by scenario.py
  into `<out>/<case>` and replayed live on the original afresh into `<out>/<case>/original` (`scenario.replay`, the
  driver's trace `strike` made the game's events `strike`, docs/10 §8), then checked against it (#5775): the mean time
  between the strikes must agree within 5 %, the share that lands within four standard deviations and the mean damage
  within four or a point, whichever is wider, and at least three strikes come in each game;
- `arts`: the Seraphim's art 1071 and the spell 18 (after `arts learn 18`) used (`arts use`), the world paused
  while they are read: each art's time still to run just after the use must agree within 0.05 s, and the rate at
  which it then goes down over 8 s of world time within 3 %;
- `movement`: the hero runs 9 cells along x and back from 3246,2559 (`go +9,+0`, `go -9,+0`), read by polling the
  state: its pace, the seconds a cell between its first and its last change of cell, and the time from its first
  step to its stop must each agree within 5 % (the run alone: the original walks only while Shift is held,
  docs/re/window.md, "The input", and the suite holds no key);
- `drops`: 1,000 drops of a goblin warrior of level 10 (the game's `drop`, the original's driver's `drop --id`), the
  shares of the items' categories (`items.pak +0x2E`, a derived type 2000–2999 or 6500–7999 by its root), each within
  two points or four standard deviations, whichever is wider, and the share of the derived types.

Nothing is written but the runs of `strikes` (`--out`); the report names types, levels and categories alone, so it may
go into an issue (docs/08 §3).

Example
  uv run python -I tools/game/conformance.py
  uv run python -I tools/game/conformance.py --suites experience,hero --save start-seraphim
  uv run python -I tools/game/conformance.py --suites regeneration
  uv run python -I tools/game/conformance.py --suites strikes --out <scratch>/strikes

Expected output: a line per check, `PASS experience: type 76 level 10, hero 1/1: +109 / +109` or
`FAIL stats: type 32 level 10: A 37.5 / 47` (`NONE` for a check of `strikes` that cannot be told, not counted), then
`N checks, M failed`; the exit code is 1 when one failed.
Dependencies: the standard library.
"""
import argparse, collections, importlib.util, json, math, os, re, sys, tempfile, time, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
spec = importlib.util.spec_from_file_location('compare', os.path.join(HERE, 'compare.py'))
compare = importlib.util.module_from_spec(spec)
spec.loader.exec_module(compare)
sys.path.insert(0, HERE)
import remote  # noqa: E402
import scenario  # noqa: E402

SUITES = ('experience', 'hero', 'stats', 'drops', 'places', 'regeneration', 'strikes', 'arts', 'movement')
STRIKES = os.path.join(HERE, 'scenarios', 'strikes.toml')

# Common creatures of the Seraphim's start and of the scripts' types, with the skills 2, 8, 9, 11 and 24 among them.
TYPES = [32, 35, 38, 52, 57, 73, 76, 112, 127, 128, 131, 259, 260, 264, 272, 279, 288, 295, 297, 304, 307, 313, 319,
         513, 516, 524, 567, 577, 655, 679, 692]
# Places whose scripts' creatures stand at fixed cells and levels, visited in order from a fresh start so that no
# sector comes into the view twice: the cell to stand on, and the creatures expected there, by type and cell (each
# matched to the nearest of its type within 4 cells, as guards stroll about their posts).
PLACES = [
    ((3345, 2533), [(297, 3349, 2534), (295, 3347, 2535)]),            # hauptmann3 and a guard (tags 5, 0x13)
    ((3383, 2520), [(288, 3383, 2525), (288, 3382, 2525), (288, 3383, 2529), (288, 3384, 2529),
                    (295, 3388, 2524), (288, 3370, 2524)]),            # the garrison of 52,39 (tag 5), quest 15004's giver
    ((4127, 2650), [(554, 4129, 2651), (555, 4122, 2648), (551, 4120, 2639), (550, 4112, 2648),
                    (558, 4109, 2639), (552, 4101, 2643), (656, 4127, 2647)]),   # the stable of 64,41 (SetNPCState)
]
# Open ground for the hero's walk and run along x (#599).
COURSE = (3246, 2559)
# A place with no hostile about it, the stable of 64,41.
STABLE = (4127, 2650)
CATEGORIES = {5: 'weapon', 6: 'armour', 8: 'ring', 9: 'potion', 13: 'shield', 15: 'gold', 17: 'helmet', 18: 'shoes',
              19: 'belt', 20: 'amulet', 21: 'shoulders', 22: 'arms', 23: 'legs', 24: 'gloves', 25: 'wings',
              28: 'rune', 29: 'bridle'}


class Report:
    def __init__(self):
        self.checks, self.failed = 0, 0

    def check(self, suite, ok, text):
        self.checks += 1
        self.failed += not ok
        print(f"{'PASS' if ok else 'FAIL'} {suite}: {text}", flush=True)


def state(endpoint):
    return endpoint.call('opensacred/state')


def wait_ready(endpoint, timeout=180):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        try:
            if state(endpoint).get('ready'):
                return
        except OSError:
            pass
        time.sleep(0.5)
    raise RuntimeError(f'{endpoint.name}: not ready in {timeout} s')


def wait_fresh(endpoint, timeout=180):
    """Waits until `endpoint` is ready with its hero at level 1 and no experience, as a new game and the Seraphim's
    save start: `ready` alone may still be the old game's, before a load has begun (#634)."""
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        try:
            now = state(endpoint)
            if now.get('ready') and now.get('experience') == [1, 0]:
                return
        except OSError:
            pass
        time.sleep(0.5)
    raise RuntimeError(f'{endpoint.name}: no fresh game in {timeout} s')


def load_original(original, save):
    # The original's menu opens its saves only away from hostiles, which the suites leave about the start (#634).
    if state(original).get('state') == 'game':
        original.exec(f'cell {STABLE[0]},{STABLE[1]}')
        time.sleep(3)
    original.exec(f'load {save}')


def fresh(game, original, save):
    game.exec('new-game --class seraphim')
    load_original(original, save)
    for endpoint in (game, original):
        wait_fresh(endpoint)
        endpoint.exec('god on')


def experience_suite(game, original, report):
    for hero, levels in ((None, [1, 2, 4, 7, 10, 15, 25, 40, 70]), (30, [1, 10, 20, 25, 28, 30, 33, 40])):
        if hero:
            for endpoint in (game, original):
                endpoint.exec(f'level {hero}')
        for level in levels:
            gained, heroes = [], []
            for endpoint in (game, original):
                before = state(endpoint)['experience']
                endpoint.exec(f'spawn 76 --at +2,+0 --level {level} --hostile')
                endpoint.exec('kill 4')
                after = state(endpoint)['experience']
                gained.append(after[1] - before[1])
                heroes.append(before[0])
            report.check('experience', gained[0] == gained[1] and heroes[0] == heroes[1],
                         f'type 76 level {level}, hero {heroes[0]}/{heroes[1]}: +{gained[0]} / +{gained[1]}')


def hero_suite(game, original, report):
    for level in (1, 10, 30):
        for endpoint in (game, original):
            endpoint.exec(f'level {level}')
        found = compare.differences(game.stats(), original.stats())
        report.check('hero', not found, f'level {level}' + (': ' + '; '.join(found) if found else ''))


def stats_suite(game, original, report, types, levels):
    for creature in types:
        for level in levels:
            line = f'spawn {creature} --at +3,+3 --level {level} --peaceful --immortal'
            try:
                ours = game.exec(line)[-1].rsplit(': ', 1)[-1].split(',')[0].strip()
                made = original.exec(line)[-1]
                theirs = re.match(r'made (\d+) type (\d+)', made)
                if int(theirs[2]) != creature:
                    print(f'skip stats: type {creature} level {level}: the original made {theirs[2]}', flush=True)
                    continue
                found = compare.differences(game.stats(ours), original.stats(theirs[1]))
            except (RuntimeError, OSError, TypeError, ValueError, IndexError, KeyError) as e:
                report.check('stats', False, f'type {creature} level {level}: {e}')
                continue
            report.check('stats', not found, f'type {creature} level {level}' + (': ' + '; '.join(found) if found
                                                                                    else ''))


def places_suite(game, original, report):
    def nearest(found, creature, x, y, taken):
        near = [c for c in found if c['type'] == creature and id(c) not in taken
                and max(abs(c["cell"][0] - x), abs(c["cell"][1] - y)) <= 4]
        best = min(near, key=lambda c: abs(c['cell'][0] - x) + abs(c['cell'][1] - y), default=None)
        if best is not None:
            taken.add(id(best))
        return best

    for (x, y), expected in PLACES:
        for endpoint in (game, original):
            endpoint.exec(f'cell {x},{y}')
        time.sleep(5)
        wait_ready(game)
        ours, theirs = game.creatures(30), original.creatures(30)
        taken_ours, taken_theirs = set(), set()
        for creature, cx, cy in expected:
            a, b = nearest(ours, creature, cx, cy, taken_ours), nearest(theirs, creature, cx, cy, taken_theirs)
            if a is None or b is None:
                missing = ' and '.join(name for name, c in (('the game', a), ('the original', b)) if c is None)
                report.check('places', False, f'type {creature} at {cx},{cy}: none in {missing}')
                continue
            found = [f'{key} {a[key]} / {b[key]}' for key in ('level', 'most', 'side', 'rank')
                     if b[key] is not None and a[key] != b[key]]
            report.check('places', not found, f'type {creature} at {cx},{cy}, level {b["level"]}'
                         + (': ' + '; '.join(found) if found else ''))


def regenerated(endpoint, heal, stats, seconds):
    """The health per second that `endpoint` regains over `seconds` of world time after `heal` set it to 1; `stats`
    reads it (its first line names the health)."""
    endpoint.exec('pause on')
    endpoint.exec(heal)
    start = time.monotonic()
    endpoint.exec('pause off')
    time.sleep(seconds)
    elapsed = time.monotonic() - start
    endpoint.exec('pause on')
    health = int(re.search(r'health (\d+)/', endpoint.exec(stats)[0])[1])
    endpoint.exec('pause off')
    return (health - 1) / elapsed


def regeneration_suite(game, original, report, seconds=20):
    def check(what, ours, theirs):
        ok = abs(ours - theirs) <= max(2 / seconds, 0.03 * theirs)
        report.check('regeneration', ok, f'{what}: {ours:.3f} / {theirs:.3f} a second')

    # The stable of 64,41, with no hostile within 40 cells: the start's lone goblins stroll in and out of the
    # 1,000 of `RegEnemyNear`.
    for endpoint in (game, original):
        endpoint.exec(f'cell {STABLE[0]},{STABLE[1]}')
    time.sleep(5)
    wait_ready(game)
    line = 'spawn 76 --at +3,+3 --level 50 --peaceful --immortal'
    ours = game.exec(line)[-1].rsplit(': ', 1)[-1].split(',')[0].strip()
    theirs = re.match(r'made (\d+)', original.exec(line)[-1])[1]
    check('type 76 level 50', regenerated(game, f'heal {ours} --to 1', f'stats {ours}', seconds),
          regenerated(original, f'heal {theirs} --to 1', f'stats {theirs}', seconds))
    for level in (1, 30):
        for endpoint in (game, original):
            endpoint.exec(f'level {level}')
        check(f'the hero of level {level} alone', regenerated(game, 'heal --to 1', 'stats', seconds),
              regenerated(original, 'heal --to 1', 'stats', seconds))
    for endpoint in (game, original):
        endpoint.exec('spawn 76 --at +1,+0 --level 30 --hostile --immortal')
    time.sleep(2)
    check('the hero of level 30 in a fight', regenerated(game, 'heal --to 1', 'stats', seconds),
          regenerated(original, 'heal --to 1', 'stats', seconds))


def last_log(endpoint):
    entries = endpoint.call('opensacred/logs', {'after': 0})
    return entries[-1]['sequence'] if entries else 0


# The original's trace of a strike's resolution (`trace strike`, tools/original/agent.js) as its driver logs it: the
# attacker's id, the defender's, the defender's health before and after, the hit or none, and the time of the system's
# performance counter in ms; a strike that the god mode spared does not match.
STRIKE = re.compile(r'strike: attacker (\d+)\b.*? -> defender (\S+).*?: health (-?\d+) -> (-?\d+), '
                    r'(?:hit (\d+)|no damage) \| t ([\d.]+) ms')
# A creature that the original's driver's `spawn` made: its id, type and level.
MADE = re.compile(r'made (\d+) type (\d+) cell -?\d+,-?\d+ health -?\d+/-?\d+ level (\d+)')


class OriginalEvents:
    """The original's side of a scenario replayed live on its driver (`scenario.replay`): the driver's trace `strike`
    as the game's events `fight strike` (docs/10 §8), its fields the game's that the trace gives, and `spawn`'s lines
    as the game's JSON of `spawn`, the ids being the original's."""

    # The trace that gives each kind of the game's events.
    TRACES = {'fight': 'strike'}

    def __init__(self):
        self.after, self.traces = None, []

    def now(self):
        # The traces' clock: the agent's `t` is the system's performance counter, which Python's reads on Windows.
        return time.perf_counter()

    def start(self, endpoint, kinds):
        unknown = [kind for kind in kinds if kind != 'command' and kind not in self.TRACES]
        if unknown:
            raise ValueError(f"the original's driver gives no events of {', '.join(unknown)}")
        self.after = last_log(endpoint) + 1
        output = []
        for kind in kinds:
            if kind in self.TRACES:
                output += endpoint.exec(f'trace {self.TRACES[kind]}')
                self.traces.append(self.TRACES[kind])
        return output

    def output(self, line, lines):
        if line.split()[0] != 'spawn':
            return lines
        made = [m for m in map(MADE.match, lines) if m]
        return {'made': [int(m[1]) for m in made], 'type': int(made[0][2]) if made else None,
                'levels': [int(m[3]) for m in made]}

    def events(self, endpoint):
        if self.after is None:
            return []
        entries = endpoint.call('opensacred/logs', {'after': self.after})
        if entries:
            self.after = entries[-1]['sequence'] + 1
        found = []
        for m in (STRIKE.match(entry['message']) for entry in entries):
            if m:
                found.append({'kind': 'fight', 'name': 'strike', 'time': float(m[6]) / 1000,
                              'attacker': int(m[1]), 'defender': int(m[2]) if m[2].isdigit() else None,
                              'health': int(m[4]), 'missed': m[5] is None, 'damage': int(m[5] or 0)})
        return found

    def stop(self, endpoint):
        for name in self.traces:
            endpoint.exec(f'untrace {name}')
        self.traces = []


def original_findings(case, side, compiled):
    """The findings of the original's side alone, each named so: its commands' runs, and the expectations that
    compare with no other run (the three strikes at least of `strikes`)."""
    found = scenario.commands_findings(case, side, compiled['lines'])
    found += [scenario.evaluate(expect, case, side, {}, ()) for expect in case['expect'] if 'against' not in expect]
    return [dict(item, name=f'{item["name"]} in the original') for item in found]


def strikes_suite(original, report, args):
    """The scenario `strikes`: each case run in the game into `<out>/<case>`, replayed on the original afresh into
    `<out>/<case>/original`, and checked against it."""
    given = scenario.given_of(STRIKES, args.game, args.game_assets)
    again = ' '.join(['uv run python -I tools/game/conformance.py --suites strikes', '--out',
                      scenario.script_word(args.out)])
    for case in scenario.cases(scenario.load(STRIKES)):
        what = ', '.join(f'{key} {value}' for key, value in case['values'].items())
        run_dir = os.path.join(args.out, case['case'])
        short = scenario.run_case(case, run_dir, args.game, given['assets'], given, coverage=args.coverage)
        load_original(original, args.save)
        wait_fresh(original)
        original.exec('god on')
        theirs = os.path.join(run_dir, 'original')
        compiled = scenario.replay(original, case, theirs, OriginalEvents())
        extra = [scenario.finding('run', 'FAIL', detail=short)] if short else []
        extra += original_findings(case, scenario.Side(theirs, compiled), compiled)
        findings = scenario.check(run_dir, case, {'original': theirs}, ['original'], again, extra)
        for item in findings['checks']:
            if item['status'] == 'NONE':
                print(f'NONE strikes: {what}: {scenario.told(item)}', flush=True)
            else:
                report.check('strikes', item['status'] == 'PASS', f'{what}: {scenario.told(item)}')
        print(f'strikes: {what}: the runs in {run_dir}', flush=True)


ART_LINE = re.compile(r'(?:spell|art) (\d+) level .* time ([\d.]+) s, factor [\d.]+, to run ([\d.]+) s')


def arts(endpoint, line='arts'):
    """Each art's time and time still to run, by its id, as `arts` lists them after `line`."""
    return {int(m[1]): (float(m[2]), float(m[3])) for m in map(ART_LINE.match, endpoint.exec(line)) if m}


def arts_suite(game, original, report, seconds=8):
    for endpoint in (game, original):
        endpoint.exec('arts learn 18')
    for art in (1071, 18):
        rates, after = [], []
        for endpoint in (game, original):
            endpoint.exec('arts ready')
            endpoint.exec('pause on')
            used = arts(endpoint, f'arts use {art}')
            start = time.monotonic()
            endpoint.exec('pause off')
            time.sleep(seconds)
            elapsed = time.monotonic() - start
            endpoint.exec('pause on')
            later = arts(endpoint)
            endpoint.exec('pause off')
            after.append(used)
            rates.append({a: (used[a][1] - later[a][1]) / elapsed for a in used if a in later})
        for a in sorted(set(after[0]) | set(after[1])):
            ours, theirs = after[0].get(a), after[1].get(a)
            if ours is None or theirs is None:
                report.check('arts', False, f'use of {art}: art {a} in one game alone')
                continue
            report.check('arts', abs(ours[1] - theirs[1]) <= 0.05,
                         f'use of {art}: art {a} to run {ours[1]:.1f} / {theirs[1]:.1f} s')
            if theirs[1] > 0 and ours[1] > 0:
                p, q = rates[0][a], rates[1][a]
                report.check('arts', abs(p - q) <= 0.03 * q, f'use of {art}: art {a} runs {p:.3f} / {q:.3f} a second')


def travel(endpoint, line, timeout=20):
    """The seconds from the hero's first step after `line` until it stands again, and its pace: the seconds a cell
    between its first and its last change of cell, which leave out its start and its stop."""
    endpoint.exec(line)
    end = time.monotonic() + timeout
    started, cell, changes = None, None, []
    while time.monotonic() < end:
        hero = state(endpoint).get('hero') or {}
        now = time.monotonic()
        if hero.get('moving') and started is None:
            started = now
        elif not hero.get('moving') and started is not None:
            pace = (changes[-1] - changes[0]) / (len(changes) - 1) if len(changes) > 1 else float('nan')
            return now - started, pace
        if started is not None and cell is not None and hero.get('cell') != cell:
            changes.append(now)
        cell = hero.get('cell')
        time.sleep(0.01)
    raise RuntimeError(f'{endpoint.name}: {line} did not end in {timeout} s')


def movement_suite(game, original, report):
    for endpoint in (game, original):
        endpoint.exec(f'cell {COURSE[0]},{COURSE[1]}')
    time.sleep(5)
    wait_ready(game)
    game.exec('gait run')
    legs = [[travel(endpoint, 'go +9,+0'), travel(endpoint, 'go -9,+0')] for endpoint in (game, original)]
    for leg, (ours, our_pace), (theirs, their_pace) in zip(('+9,+0', '-9,+0'), *legs):
        report.check('movement', abs(our_pace - their_pace) <= 0.05 * their_pace,
                     f'the hero runs {leg}: {our_pace:.3f} / {their_pace:.3f} s a cell')
        report.check('movement', abs(ours - theirs) <= 0.05 * theirs,
                     f'the hero runs {leg}: {ours:.2f} / {theirs:.2f} s from its first step to its stop')


def item_categories(assets):
    """The category of each item type, a derived type's by its root (`Weapon.pak +0x24`)."""
    items = open(os.path.join(assets, 'tables', 'items.ron'), encoding='utf-8').read()
    category = {int(m[1]): int(m[2].split(',')[6]) >> 16
                for m in re.finditer(r'slot: (\d+),.*?words_14: \(([^)]*)\)', items, re.S)}
    weapons = open(os.path.join(assets, 'tables', 'weapons.ron'), encoding='utf-8').read()
    parent = {int(m[1]): int(m[2]) for m in re.finditer(r'\bid: (\d+),\s*parent: (\d+),', weapons)}

    def of(item):
        for _ in range(8):
            if item in category and not (2000 <= item <= 2999 or 6500 <= item <= 7999):
                return category[item]
            item = parent.get(item, 0)
            if not item:
                return -1
        return -1
    return of


def drops_suite(game, original, report, assets, times=1000):
    of = item_categories(assets)
    made = original.exec('spawn 76 --at +2,+0 --level 10 --hostile')[-1]
    oid = re.match(r'made (\d+)', made)[1]
    theirs = []
    for n in range(0, times, 200):
        for line in original.exec(f'drop {min(200, times - n)} --id {oid}')[1:]:
            theirs += [int(t) for t in re.findall(r'\d+ type (\d+)', line)]
    game.exec('spawn 76 --at +2,+0 --level 10 --hostile')
    ours = []
    for n in range(0, times, 200):
        line = game.exec(f'drop {min(200, times - n)}')[-1]
        if ': ' in line:
            ours += [int(re.match(r'\s*[a-z]+ (\d+)', item)[1]) for item in line.split(': ', 1)[1].split(', ')]
    tally = lambda found: collections.Counter(CATEGORIES.get(of(t), f'category {of(t)}') for t in found)
    a, b = tally(ours), tally(theirs)
    shares = [('any item', len(ours), len(theirs))]
    shares += [(key, a[key], b[key]) for key in sorted(set(a) | set(b), key=lambda k: -(a[k] + b[k]))]
    derived = lambda found: sum(1 for t in found if 2000 <= t <= 2999 or 6500 <= t <= 7999)
    shares.append(('derived types', derived(ours), derived(theirs)))
    for key, x, y in shares:
        p, q = x / times, y / times
        sigma = math.sqrt(max(p * (1 - p) + q * (1 - q), 1e-9) / times)
        ok = abs(p - q) <= max(0.02, 4 * sigma)
        report.check('drops', ok, f'{key}: {100 * p:.1f} % / {100 * q:.1f} %')


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('--suites', default=','.join(SUITES))
    parser.add_argument('--save', default='start-seraphim', help="the original's save of the Seraphim's new game")
    parser.add_argument('--types', help='the stats suite\'s creature types, comma-separated')
    parser.add_argument('--levels', default='1,10,25,40', help="the stats suite's levels")
    parser.add_argument('--assets', default=os.path.join(ROOT, 'assets-src'),
                        help="the masters, whose tables/ the drops suite reads (assets/ holds the game's archives)")
    parser.add_argument('--game-port', type=int, help="the game's port (this worktree's game's by default)")
    parser.add_argument('--worktree', default=os.environ.get('OPENSACRED_WORKTREE'),
                        help="worktree directory whose game to drive (else OPENSACRED_WORKTREE or cwd's worktree)")
    parser.add_argument('--original-port', type=int, default=15703)
    parser.add_argument('--game', default=scenario.DEFAULTS['game'],
                        help="the game's build that strikes runs: the checkout's release build by default")
    parser.add_argument('--game-assets', default=scenario.DEFAULTS['assets'],
                        help="the converted assets of strikes' game: the checkout's, or the main checkout's from a "
                             "worktree")
    parser.add_argument('--out', default=os.path.join(tempfile.gettempdir(), 'opensacred-conformance'),
                        help="the directory of strikes' runs, a case's in <out>/<case>")
    parser.add_argument('--coverage', help='merge content coverage into this RON file (--coverage FILE)')
    args = parser.parse_args()
    suites = args.suites.split(',')
    unknown = [suite for suite in suites if suite not in SUITES]
    if unknown:
        parser.error(f'no suite {", ".join(unknown)}')
    original = compare.Endpoint('the original', args.original_port)
    game = None
    game_log_after = None
    report = Report()
    for suite in suites:
        if suite == 'strikes':
            strikes_suite(original, report, args)
            continue
        if game is None:
            game = compare.Game('the game', compare.game_port(args.game_port, args.worktree))
            game_log_after = last_log(game) + 1
            remote.start_live_coverage(game.port, args.coverage)
        fresh(game, original, args.save)
        if suite == 'experience':
            experience_suite(game, original, report)
        elif suite == 'hero':
            hero_suite(game, original, report)
        elif suite == 'stats':
            types = [int(t) for t in args.types.split(',')] if args.types else TYPES
            stats_suite(game, original, report, types, [int(level) for level in args.levels.split(',')])
        elif suite == 'drops':
            drops_suite(game, original, report, args.assets)
        elif suite == 'places':
            places_suite(game, original, report)
        elif suite == 'regeneration':
            regeneration_suite(game, original, report)
        elif suite == 'arts':
            arts_suite(game, original, report)
        elif suite == 'movement':
            movement_suite(game, original, report)
    if game is not None:
        records = game.call('opensacred/logs', {'after': game_log_after})
        errors, warnings = remote.audit_logs(records)
        for line in remote.format_log_audit([], warnings):
            print(line, flush=True)
        detail = 'no ERROR logs' if not errors else '; '.join(remote.format_log_record(r) for r in errors[:5])
        report.check('logs', not errors, detail)
        remote.flush_live_coverage(game.port, args.coverage)
    print(f'{report.checks} checks, {report.failed} failed')
    sys.exit(1 if report.failed else 0)


if __name__ == '__main__':
    main()
