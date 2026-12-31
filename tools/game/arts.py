#!/usr/bin/env python3
"""The combat arts and the level-ups compared between opensacred-game and the original (#4107, docs/03 §3.7, §3.8).

Purpose: each art made in both games from one start, its frames at fixed times after the order and its numbers taken in
each, then their differences listed and their frames laid side by side, so that a comparison of every art of every
class (#4065 to #4106) can be repeated after a fix. The game runs with `--remote` (this worktree's port as
remote.py finds it, #1397, else 127.0.0.1:15702), the original under `tools/original/host.py` (127.0.0.1:15703); a
capture drives one of them at a time, so the two may run one after the other.

- `capture` (`--original` for the original): for each art of a class's save `<prefix><class>` (`--save-prefix`,
  `all-arts-` by default; a hero of level 1 with every art learnt and no experience): a fresh load, the hero onto
  4133,2657 (open grass by the stable of 64,41, whose horses and folk are peaceful), god mode, the clock, the zoom 1,
  the hero's level (`--hero-level`) and the art's raise (`--raise`), the steps of `--setup`, a hostile goblin warrior
  of level 1 on the cell two to the hero's lower left (`--goblin-at=-2,+2`), held still from its making to the order
  (`hold ID`, #4116) so that it stands there in both games rather than walking toward the hero (#4272), every art
  ready, and the art made as the right button makes it: on the goblin, on the hero for an art on a friend or on
  itself, on the goblin's body for an art on the dead (its launch type, `assets-src/tables/arts.ron`). Then frames at
  the times of `--times` after the art's clip's start (`--from-order`: after the order), and the numbers: every art's
  time still to run, the hero's and the goblin's `stats` before and after, the creatures about the hero, the log
  since the order. The clip's start (`started`, seconds after the order, #4272) is the game's log record `making:
  ART begins where the hero stands`, or a spell's `making: the hero casts ART` (#4285), against its order's record,
  and the original's hero's action first an art's, polled from the order, each where the hero walked to the target
  first; where none comes within `--start-within` (3 s; an art refused), the frames are timed from the order
  (`timed_from`), those already past taken at once. The game's frames are taken with its world paused at each time;
  the original's with its world running at the wall's times, which its world's time follows within some 0.04 s, the
  hero's AI and action polled between them (`timeline`). `--hold` holds the goblin through the art too, for the arts
  that do not move their target, so that it neither walks off nor strikes back; a knock-back, a stun or the effect 15
  set their own hold in its place, and a conversion, a change of side or a flight in fear waits for its end, so
  those take `--let-go` too, which lets the goblin go as the order is given, as without `--hold`.
- `levels` (`--original`): the hero's `stats`, `skills` and `arts` at the levels 1, 2, 5, 10, 30, 60 and 100 from a
  fresh load, the level-up's frames, and each art raised by 1, 4 and 9 levels at the level 30.
- `saves`: the game's saves `<prefix><class>` of each class, from a new game with every art at the level of the
  original's save of that class (`--from-prefix`, read in the running original), so that both games start alike.
- `numbers`: the differences of the two games' captures of a set, art by art (the game's value first): a make refused
  in one game alone, an art's level, time or time still to run (`--tolerance`, 0.6 s), the hero's and the goblin's
  fight values changed by the art, the goblin's health after, the creatures about the hero by type; `--all` lists the
  arts that agree too.
- `compare-levels`: the differences of the two games' `levels`, per class and level, then per raise.
- `sheets`: a sheet per art of a set, `ROOT/sheets/<set>/<class>/<art>.png`: four rows of four tiles about the hero
  and the goblin, the original's frames 0 to 3, the game's, the original's 4 to 7, the game's.
- `pair`: chosen frames of one art side by side, the original's left and the game's right, cropped to a box, for an
  issue (attached with `gh … --attach`, never committed: docs/08 §3).
- `hits` (the game alone): the share of an art's strikes that land and their damage, over many makes on an immortal
  goblin, by the game's events `strike` (docs/10 §8).

The captures go to `ROOT/game/<set>/<class><suffix>/<art>/` and `ROOT/original/<set>/…` (`fNN.png`, `result.json`),
the level-ups to `ROOT/<game>/levels/<class>/`; ROOT belongs in the scratchpad, the frames being the converted assets
and the original's (docs/08 §3). What to allow for when reading them: the game takes an order at the world's next
tick, the original under its driver mostly at its next frame (#4272), which the frames timed from the clip's start
leave out; the hero turns first from its facing after the load; a strike's hit and damage are dice, one sample each;
the goblin stands two cells off at the order, so the hero may walk to the art's distance first; the blood shows in the
original alone (the game's violence is off); a regeneration is shared by the arts of its kind, so an art's time still
to run shows what started it only with the frames; the Vampiress's night arts need her night form, and the Daemon's
second arts his form, first (`--setup`), as the original makes the art of a pair that the hero's form allows
(`0x552370`). The saves of each game must hold the same gear: the original's all-arts saves of the Gladiator, the
Mage and the Wood Elf wear one item more than a new game.

Example
  uv run python -I tools/game/arts.py capture --root <scratch>/arts --set A --classes seraphim,mage
  uv run python -I tools/game/arts.py capture --original --root <scratch>/arts --set A --classes seraphim,mage
  uv run python -I tools/game/arts.py capture --root <scratch>/arts --set B --classes dwarf --hero-level 30 --raise 9
  uv run python -I tools/game/arts.py capture --original --root <scratch>/arts --set H --classes mage --arts 35 --hold
  uv run python -I tools/game/arts.py capture --root <scratch>/arts --set night --classes vampiress --arts 1030,1031 \
      --setup "arts ready; arts make 1022 {hero}; sleep 5.5"
  uv run python -I tools/game/arts.py numbers --root <scratch>/arts --set A
  uv run python -I tools/game/arts.py sheets --root <scratch>/arts --set A --classes mage
  uv run python -I tools/game/arts.py pair --root <scratch>/arts --set A --class mage --art 30 --frames 2,4 \
      --box 330,200,650,480 --out <scratch>/ring.png
  uv run python -I tools/game/arts.py levels --root <scratch>/arts --classes dwarf
  uv run python -I tools/game/arts.py compare-levels --root <scratch>/arts
  uv run python -I tools/game/arts.py saves --classes daemon --prefix fair-
  uv run python -I tools/game/arts.py hits --class seraphim --art 1070 --count 60

Expected output: `capture` prints a line per art as it ends, the game's answer to the order or the original's order
itself, whose answer is the arts' listing, then the art's time still to run after (`mage 25: the hero makes 25 on
7279v4 at 129; to run 6.4 s`, `mage 25: arts make 25 1070; to run 6.5 s`, an `ERROR …` where it failed); `levels`
and `saves` a line per class; `numbers` a block per art with a difference (`1092:`, then `   art 1092 to run 5.6 /
6.0`, the game's value first); `compare-levels` a line per level (`level 30: same`, or the
values that differ) and per raise that differs; `sheets` and `pair` the files they wrote; `hits` one line
(`seraphim 1070: 60 makes, 41 hits, 19 misses, 68 % landed, damage mean 23.4 (18-31)`). Dependencies: the standard
library, and Pillow for `sheets` and `pair`.
"""
import argparse, collections, importlib.util, json, os, re, subprocess, sys, time, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('compare', os.path.join(HERE, 'compare.py'))
compare = importlib.util.module_from_spec(spec)
spec.loader.exec_module(compare)
remote = compare.remote

ORIGINAL_PORT = 15703
# Open grass by the stable of 64,41, and the goblin warrior's cell from the hero's.
ARENA = (4133, 2657)
TARGET = (-2, 2)
GOBLIN = 76
TIMES = (0.2, 0.5, 0.9, 1.4, 2.0, 2.8, 4.0, 6.0)
# The frame after which the numbers in the middle are read.
MIDDLE = 2
CLASSES = ('seraphim', 'gladiator', 'mage', 'dark-elf', 'wood-elf', 'vampiress', 'dwarf', 'daemon')
LEVELS = (5, 10, 30, 60, 100)
RAISES = (1, 4, 9)
# The creatures of the stable of 64,41, which stand about the arena in both games.
STABLE = {268, 269, 271, 554, 555, 656}
# The launch types of the arts (`0x51D840`): 2 on a friend, 4 on the dead, 5 on the creature itself.
ON_A_FRIEND, ON_THE_DEAD, ON_ITSELF = 2, 4, 5

CREATURE = re.compile(r'^(\S+) type (\d+) cell (-?\d+),(-?\d+)(?: floor (\d+))?.*? health (\d+)/(\d+) level (\d+)'
                      r'(?: (hostile|peaceful))?')
ART = re.compile(r'^(?:spell|art) (\d+) level (\d+)(?: learnt)? time ([\d.]+) s, factor ([\d.]+), to run ([\d.]+) s')


class Endpoint:
    """One game's remote control: the game's, or the original's under its driver (`original`)."""

    def __init__(self, port, original):
        self.port, self.original = port, original
        self.name = 'original' if original else 'game'

    def call(self, method, params=None, timeout=120):
        body = json.dumps({'jsonrpc': '2.0', 'id': 1, 'method': method, 'params': params or {}}).encode()
        request = urllib.request.Request(f'http://127.0.0.1:{self.port}/', data=body,
                                         headers={'Content-Type': 'application/json'})
        with urllib.request.urlopen(request, timeout=timeout) as reply:
            answer = json.loads(reply.read())
        if 'error' in answer:
            raise RuntimeError(answer['error'].get('message'))
        return answer['result']

    def exec(self, line, format=None):
        """The command's output: its lines, or with `format` 'json' its JSON (docs/10 §8)."""
        params = {'line': line} if format is None else {'line': line, 'format': format}
        return self.call('opensacred/exec', params).get('output', [])

    def try_exec(self, line, format=None):
        """A command's output, or its error as one line `ERROR …`, kept in the results rather than stopping the run."""
        try:
            return self.exec(line, format)
        except RuntimeError as e:
            return [f'ERROR {e}']

    def try_stats(self, creature=None):
        """A creature's `stats`, the hero's by default: the game's JSON (docs/12 §2), the original's driver's lines;
        `fight` reads either."""
        line = 'stats' if creature is None else f'stats {creature}'
        return self.try_exec(line, None if self.original else 'json')

    def state(self):
        return self.call('opensacred/state')

    def screenshot(self, path):
        """The next frame into `path`, waited for until written whole."""
        return remote.screenshot(self.port, path, 30)

    def last_log(self):
        records = self.call('opensacred/logs', {'after': 0})
        return records[-1]['sequence'] if records else 0

    def logs(self, after):
        try:
            return [f"{r['target']}: {r['message']}" for r in self.records(after)]
        except (OSError, RuntimeError) as e:
            return [f'ERROR {e}']

    def records(self, after):
        """The log's records after the number `after`, each with its `seconds` since the game's start."""
        return self.call('opensacred/logs', {'after': after + 1})

    def last_event(self):
        """The number of the game's last event (docs/10 §8)."""
        return self.call('opensacred/events', {'limit': 0})['last']

    def events(self, after, kinds=()):
        """The game's events after the number `after` of `kinds`, of all where none is named."""
        return self.call('opensacred/events', {'after': after + 1, 'kinds': list(kinds)})['events']


def endpoint(args):
    if args.original:
        return Endpoint(args.port or ORIGINAL_PORT, True)
    return Endpoint(compare.game_port(args.port, args.worktree), False)


def repository():
    """The main checkout, whose `assets-src/` a worktree lacks."""
    try:
        common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], cwd=HERE,
                                capture_output=True, text=True, check=True).stdout.strip()
        return os.path.dirname(common)
    except (OSError, subprocess.CalledProcessError):
        return os.path.dirname(os.path.dirname(HERE))


def launches(text):
    """Each art's launch type from the text of the converter's `tables/arts.ron`."""
    return {int(art): int(launch)
            for art, launch in re.findall(r'\(\s*id:\s*(\d+),.*?launch:\s*(-?\d+)', text, re.S)}


def read_launches(path=None):
    path = path or os.path.join(repository(), 'assets-src', 'tables', 'arts.ron')
    with open(path, encoding='utf-8') as f:
        return launches(f.read())


def creatures(ep, radius=12):
    found = []
    for line in ep.try_exec(f'creatures {radius}'):
        m = CREATURE.match(line)
        if m:
            found.append({'id': m[1], 'type': int(m[2]), 'cell': [int(m[3]), int(m[4])], 'health': int(m[6]),
                          'most': int(m[7]), 'level': int(m[8]), 'side': m[9], 'line': line})
    return found


def arts_of(lines):
    """The arts of an `arts` listing: level, time, factor and time still to run by id."""
    out = {}
    for line in lines or []:
        m = ART.match(line)
        if m:
            out[int(m[1])] = {'level': int(m[2]), 'time': float(m[3]), 'factor': float(m[4]), 'run': float(m[5])}
    return out


def hero_id(ep):
    """The hero's id, which the original's `arts make` takes for an art on the hero; the game's takes no target."""
    if not ep.original:
        return ''
    hero = ep.state().get('hero_state')
    return str(hero.get('id')) if isinstance(hero, dict) else ''


def setup_steps(text):
    """The steps of `--setup`: commands, and `sleep S`, separated by `;`."""
    return [step.strip() for step in (text or '').split(';') if step.strip()]


def setup_line(step, hero):
    """A step's command with `{hero}` the hero's id (nothing in the game, whose `arts make` takes no target)."""
    return ' '.join(step.replace('{hero}', hero).split())


def run_setup(ep, steps):
    hero = hero_id(ep) if any('{hero}' in step for step in steps) else ''
    out = []
    for step in steps:
        if step.startswith('sleep '):
            time.sleep(float(step.split()[1]))
            out.append(step)
        else:
            line = setup_line(step, hero)
            out.append({'line': line, 'output': ep.try_exec(line)})
    return out


def load(ep, save):
    """A fresh load of `save`, waited for until its hero, of no experience, stands ready."""
    # What stands about the original's hero killed first, so that its menu opens its saves (#634).
    ep.try_exec('kill 30')
    ep.exec(f'load {save}')
    time.sleep(1.0)
    end = time.monotonic() + 240
    while time.monotonic() < end:
        try:
            now = ep.state()
            if now.get('ready') and now.get('state') == 'game' and now.get('experience', [0, 1])[1] == 0:
                return now
        except OSError:
            pass
        time.sleep(0.5)
    raise RuntimeError(f'{save} not loaded')


def fresh(ep, save, clock, hero_level=None):
    """The start of every capture: `save` loaded, the hero on the arena, god mode, the clock, the zoom, its level."""
    load(ep, save)
    ep.exec(f'cell {ARENA[0]},{ARENA[1]}')
    time.sleep(2.5)
    ep.try_exec('god on')
    if clock:
        ep.try_exec(f'time {clock}')
    ep.try_exec('zoom 1')
    if hero_level:
        ep.try_exec(f'level {hero_level}')
        time.sleep(3.0)
    time.sleep(0.5)


def goblin(ep):
    hostile = [c for c in creatures(ep, 8) if c['type'] == GOBLIN and c['side'] == 'hostile']
    return hostile[0] if hostile else None


def spawned(lines):
    """The id of the first creature of a `spawn`'s answer: the game's `1 creatures of type 76 about 4131,2659:
    10743v3`, the original's `made 1090 type 76 cell 4131,2659 …`."""
    for line in lines or []:
        m = re.match(r'^made (\S+) type ', line) or re.match(r'^\d+ creatures? of type .*?: ([^,\s]+)', line)
        if m:
            return m[1]
    return None


def offset(text):
    """`--goblin-at`'s cells from the hero, as -2,+2."""
    dx, dy = (int(v) for v in text.split(','))
    return dx, dy


def started_after(ep, art, ordered, after, within):
    """Seconds from the order to the art's clip's start, or None where it did not start within `within` seconds of
    it (#4272). The game's: its record `making: ART begins where the hero stands`, or a spell's `making: the hero
    casts ART at level …`, where its cast's clip starts (#4285), against its order's own record (`remote: > arts make
    …`), both on the game's clock. The original's: its hero's action (`+0x150`) first an art's, neither 0 (standing)
    nor 1 (walking), as its driver's state reports it, between the poll before and the poll that saw it."""
    end = ordered + within
    if ep.original:
        seen = ordered
        while time.monotonic() < end:
            sent = time.monotonic()
            try:
                hero = ep.state().get('hero_state') or {}
            except (OSError, RuntimeError):
                return None
            now = (sent + time.monotonic()) / 2
            if (hero.get('action') or [0])[0] not in (0, 1):
                return round((seen + now) / 2 - ordered, 3)
            seen = now
        return None
    order = None
    while time.monotonic() < end:
        try:
            records = ep.records(after)
        except (OSError, RuntimeError):
            return None
        for r in records:
            if r['target'] == 'remote' and r['message'].startswith('> arts make'):
                order = r['seconds']
            elif order is not None and (
                r['message'] == f'making: {art} begins where the hero stands'
                or r['message'].startswith(f'making: the hero casts {art} at level ')
            ):
                return round(r['seconds'] - order, 3)
        time.sleep(0.02)
    return None


def middle(ep, result):
    result['arts_mid'] = ep.try_exec('arts')
    result['hero_stats_mid'] = ep.try_stats()
    result['creatures_mid'] = [c['line'] for c in creatures(ep)]


def hero_line(ep, made):
    """The original's hero's AI and action, its cell and the nearest creature's health, level and most, by the time."""
    t = round(time.monotonic() - made, 3)
    try:
        now = ep.state()
    except (OSError, RuntimeError) as e:
        return {'t': t, 'error': str(e)}
    hero = now.get('hero_state') or {}
    return {'t': t, 'ai': hero.get('ai'), 'action': hero.get('action'), 'cell': (now.get('hero') or {}).get('cell'),
            'nearest': now.get('nearest')}


def timed(ep, line):
    """A command run, and the moment it took effect: the middle of its call's round trip."""
    start = time.monotonic()
    output = ep.try_exec(line)
    return output, (start + time.monotonic()) / 2


def shoot_paused(ep, folder, times, result, ordered=None):
    """The game's frames: its world paused at each time after the order, so that the frames' times are the world's.
    The world's time is counted from the order (`ordered`, the middle of its call) and then over each run of the world,
    from the middle of a `pause off`'s call to the middle of the next `pause on`'s, so that the calls' own times are
    counted as the world ran them rather than added to the frames' (#4118); each frame's own time is kept
    (`world_times`)."""
    frames, ran, world = [], 0.0, []
    resumed = time.monotonic() if ordered is None else ordered
    for i, t in enumerate(times):
        # The `pause on` takes effect about half its call after it is sent.
        time.sleep(max(0.0, t - ran - (time.monotonic() - resumed) - 0.01))
        _, paused = timed(ep, 'pause on')
        ran += paused - resumed
        world.append(round(ran, 3))
        try:
            frames.append(ep.screenshot(os.path.join(folder, f'f{i:02d}.png')))
        except (OSError, RuntimeError) as e:
            frames.append(f'ERROR {e}')
        if i == MIDDLE:
            middle(ep, result)
        _, resumed = timed(ep, 'pause off')
    result['world_times'] = world
    return frames


def shoot_running(ep, folder, times, result, ordered=None):
    """The original's frames: its world running, each at the wall's time after the order (`ordered`, the middle of its
    call, #4118), which its world's follows; the hero's state polled between them (`timeline`) and the frames' own
    times kept (`shot_times`)."""
    made = time.monotonic() if ordered is None else ordered
    frames, shot, timeline = [], [], []
    for i, t in enumerate(times):
        while (wait := made + t - time.monotonic()) > 0:
            if wait > 0.08:
                timeline.append(hero_line(ep, made))
                wait = made + t - time.monotonic()
            time.sleep(max(0.0, min(wait, 0.05)))
        path = os.path.abspath(os.path.join(folder, f'f{i:02d}.png'))
        if os.path.exists(path):
            os.remove(path)
        try:
            # Not waited for: the frame is the one drawn now.
            ep.call('opensacred/screenshot', {'path': path})
            frames.append(path)
        except (OSError, RuntimeError) as e:
            frames.append(f'ERROR {e}')
        shot.append(round(time.monotonic() - made, 3))
        if i == MIDDLE:
            middle(ep, result)
    ep.try_exec('pause on')
    deadline = time.monotonic() + 30
    for k, path in enumerate(frames):
        if path.startswith('ERROR'):
            continue
        while not os.path.exists(path) and time.monotonic() < deadline:
            time.sleep(0.1)
        if not os.path.exists(path):
            frames[k] = f'ERROR {path} not written'
    result['shot_times'] = shot
    result['timeline'] = timeline
    return frames


def capture_art(ep, cls, art, folder, args, launch):
    """One art's capture into `folder`: its frames and `result.json`."""
    os.makedirs(folder, exist_ok=True)
    result = {'class': cls, 'art': art, 'game': ep.name, 'clock': args.clock, 'launch': launch,
              'hero_level': args.hero_level, 'raise': args.raise_by, 'setup': args.setup}
    fresh(ep, args.save_prefix + cls, args.clock, args.hero_level)
    if args.raise_by:
        result['learn'] = ep.try_exec(f'arts learn {art} {args.raise_by}')
    if args.setup:
        result['setup_output'] = run_setup(ep, setup_steps(args.setup))
    dx, dy = args.goblin_at
    result['goblin_at'] = [dx, dy]
    result['spawn'] = ep.try_exec(f'spawn {GOBLIN} --at {dx:+d},{dy:+d} --level 1 --hostile')
    # Held at once where it was made, so that it stands at the same cells from the hero in both games at the order
    # rather than walking toward the hero for the settle's time (#4272).
    made = spawned(result['spawn'])
    if made:
        result['hold'] = ep.try_exec(f'hold {made}')
    time.sleep(args.settle)
    target = goblin(ep)
    result['target_before'] = target
    if not made and target:
        made = target['id']
        result['hold'] = ep.try_exec(f'hold {made}')
    ep.try_exec('arts ready')
    ep.try_exec('pause on')
    result['hero_stats_before'] = ep.try_stats()
    result['target_stats_before'] = ep.try_stats(target['id']) if target else None
    result['arts_before'] = ep.try_exec('arts')
    result['state_before'] = ep.state()
    if launch == ON_THE_DEAD:
        # An art on the dead: the goblin felled first, the art made on its body.
        ep.try_exec('pause off')
        result['kill'] = ep.try_exec('kill 8')
        time.sleep(2.0)
        ep.try_exec('pause on')
    after = ep.last_log()
    ep.try_exec('pause off')
    if ep.original:
        on = hero_id(ep) if launch in (ON_A_FRIEND, ON_ITSELF) else (target['id'] if target else '0')
        line = f'arts make {art} {on}'
    else:
        line = f'arts make {art}'
    wall = time.monotonic()
    result['order'] = line
    result['make'], ordered = timed(ep, line)
    if made and (not args.hold or args.let_go):
        result['let_go'] = ep.try_exec(f'hold {made} off')
    # The frames at their times after the art's clip's start, else after the order.
    start = None if args.from_order else started_after(ep, art, ordered, after, args.start_within)
    result['started'] = start
    result['timed_from'] = 'order' if start is None else 'start'
    shoot = shoot_running if ep.original else shoot_paused
    frames = shoot(ep, folder, [(start or 0.0) + t for t in args.times], result, ordered)
    ep.try_exec('pause on')
    result['wall'] = time.monotonic() - wall
    result['times'] = list(args.times)
    result['frames'] = frames
    result['arts_after'] = ep.try_exec('arts')
    result['hero_stats_after'] = ep.try_stats()
    about = creatures(ep)
    result['target_after'] = [c for c in about if target and c['id'] == target['id']]
    result['target_stats_after'] = ep.try_stats(target['id']) if target else None
    result['creatures_after'] = [c['line'] for c in about]
    result['state_after'] = ep.state()
    result['logs'] = ep.logs(after)
    ep.try_exec('pause off')
    write_json(os.path.join(folder, 'result.json'), result)
    return result


def write_json(path, value):
    with open(path, 'w', encoding='utf-8', newline='') as f:
        json.dump(value, f, indent=1)
        f.write('\n')


def read_json(path):
    try:
        with open(path, encoding='utf-8') as f:
            return json.load(f)
    except OSError:
        return None


def made_line(result, art, original):
    """A capture's line: the game's answer to the order, or the original's order, whose answer is the arts' listing,
    and the art's time still to run after."""
    answer = (result.get('make') or [''])[0]
    head = answer if not original or answer.startswith('ERROR') else result.get('order', '')
    after = arts_of(result.get('arts_after')).get(art)
    timing = '' if result.get('timed_from') != 'order' else '; timed from the order'
    return head + (f"; to run {after['run']} s" if after else '') + timing


def finish_game_run(ep, log_after, coverage):
    """Audits game logs since `log_after`, flushes live coverage into `coverage`, and returns whether zero ERRORs
    occurred."""
    if ep.original:
        return True
    records = ep.records(log_after)
    errors, warnings = remote.audit_logs(records)
    for line in remote.format_log_audit(errors, warnings):
        print(line, flush=True)
    remote.flush_live_coverage(ep.port, coverage)
    return not errors


def command_capture(args):
    ep = endpoint(args)
    log_after = ep.last_log()
    if not ep.original:
        remote.start_live_coverage(ep.port, args.coverage)
    table = read_launches(args.arts_table)
    for cls in args.classes.split(','):
        root = os.path.join(args.root, ep.name, args.set, cls + args.suffix)
        if args.arts:
            arts = [int(a) for a in args.arts.split(',')]
        else:
            load(ep, args.save_prefix + cls)
            arts = list(arts_of(ep.exec('arts')))
        summary = []
        for art in arts:
            try:
                r = capture_art(ep, cls, art, os.path.join(root, str(art)), args, table.get(art))
                summary.append({'art': art, 'make': r.get('make'), 'target_after': r.get('target_after')})
                print(f'{cls} {art}: {made_line(r, art, ep.original)}', flush=True)
            except (OSError, RuntimeError) as e:
                summary.append({'art': art, 'error': str(e)})
                print(f'{cls} {art}: ERROR {e}', flush=True)
        os.makedirs(root, exist_ok=True)
        write_json(os.path.join(root, 'summary.json'), {'arts': arts, 'summary': summary})
    return finish_game_run(ep, log_after, args.coverage)


def snapshot(ep):
    ep.try_exec('pause on')
    out = {'stats': ep.try_stats(), 'skills': ep.try_exec('skills'), 'arts': ep.try_exec('arts'),
           'state': ep.state()}
    ep.try_exec('pause off')
    return out


def command_levels(args):
    ep = endpoint(args)
    log_after = ep.last_log()
    if not ep.original:
        remote.start_live_coverage(ep.port, args.coverage)
    for cls in args.classes.split(','):
        folder = os.path.join(args.root, ep.name, 'levels', cls)
        os.makedirs(folder, exist_ok=True)
        save = args.save_prefix + cls
        result = {'class': cls, 'game': ep.name}
        try:
            fresh(ep, save, args.clock)
            result['level 1'] = snapshot(ep)
            after = ep.last_log()
            result['make level 2'], ordered = timed(ep, 'level 2')
            shots = {}
            frames = (shoot_running if ep.original else shoot_paused)(ep, folder, TIMES[:6], shots, ordered)
            if ep.original:
                ep.try_exec('pause off')
            result['levelup frames'] = frames
            result['levelup'] = shots
            result['levelup logs'] = ep.logs(after)
            result['level 2'] = snapshot(ep)
            for level in LEVELS:
                result[f'make level {level}'] = ep.try_exec(f'level {level}')
                time.sleep(2.0)
                result[f'level {level}'] = snapshot(ep)
            arts = list(arts_of(result['level 1']['arts']))
            raises = {}
            for by in RAISES:
                fresh(ep, save, args.clock, args.raise_level)
                # Every art ready first, whatever regeneration the save holds, so that each raise's time still to run
                # is its new time less its old.
                ep.try_exec('arts ready')
                learnt = {art: ep.try_exec(f'arts learn {art} {by}') for art in arts}
                raises[by] = {'learn': learnt, 'after': snapshot(ep)}
            result['raises'] = raises
            print(f'{cls}: done', flush=True)
        except (OSError, RuntimeError) as e:
            result['error'] = str(e)
            print(f'{cls}: ERROR {e}', flush=True)
        write_json(os.path.join(folder, 'levels.json'), result)
    return finish_game_run(ep, log_after, args.coverage)


def new_game(ep, cls):
    """A new game of the class, waited for: the old one left first, then the new one ready."""
    ep.exec(f'new-game --class {cls}')
    playing = (lambda s: s.get('ready') and s.get('state') == 'game')
    try:
        remote.wait(ep.port, 10, lambda s: not playing(s), 'the old game left')
    except TimeoutError:
        pass
    remote.wait(ep.port, 240, playing, 'a new game')


def command_saves(args):
    game = Endpoint(compare.game_port(args.port, args.worktree), False)
    original = Endpoint(args.original_port, True)
    for cls in args.classes.split(','):
        load(original, args.from_prefix + cls)
        wanted = {art: a['level'] for art, a in arts_of(original.exec('arts')).items()}
        new_game(game, cls)
        for art, level in sorted(wanted.items()):
            # One art at a time, each read again: a pair's other art (the Daemon's forms) comes with the first.
            if art not in arts_of(game.exec('arts')):
                game.try_exec(f'arts learn {art} {level}')
        held = {art: a['level'] for art, a in arts_of(game.exec('arts')).items()}
        differ = {art: (held.get(art), wanted.get(art)) for art in sorted(set(held) | set(wanted))
                  if held.get(art) != wanted.get(art)}
        # Ready, as the original's saves of every art are: a learnt art runs its new time's regeneration.
        game.try_exec('arts ready')
        saved = game.exec(f'save {args.prefix}{cls}')
        print(f"{cls}: {saved[0] if saved else 'saved'}; levels that differ (game, original): {differ or 'none'}",
              flush=True)


def fight(stats, original):
    """The fight values of a `stats` of `try_stats`, the original's taken through their multipliers (compare.py)."""
    if not stats or isinstance(stats, list) and str(stats[0]).startswith('ERROR'):
        return None
    try:
        return (compare.original_stats if original else compare.game_stats)(stats)
    except (IndexError, KeyError, TypeError, ValueError):
        return None


def change(before, after):
    """What a make changed of the fight values: after less before, where more than 0.05."""
    if before is None or after is None:
        return None
    out = {}
    for key, a in after.items():
        b = before.get(key)
        if isinstance(a, list) and isinstance(b, list):
            d = [x - y for x, y in zip(a, b)]
            if any(abs(v) > 0.05 for v in d):
                out[key] = [round(v, 2) for v in d]
        elif isinstance(a, (int, float)) and isinstance(b, (int, float)) and abs(a - b) > 0.05:
            out[key] = round(a - b, 2)
    return out


def near(p, q):
    """Two changes alike: within 0.15 or a hundredth of the original's."""
    if isinstance(p, list) and isinstance(q, list):
        return len(p) == len(q) and all(near(x, y) for x, y in zip(p, q))
    if isinstance(p, (int, float)) and isinstance(q, (int, float)):
        return abs(p - q) <= max(0.15, abs(q) / 100)
    return p == q


def about(lines):
    """The creatures about the hero by type, alive, without the stable's."""
    count = collections.Counter()
    for line in lines or []:
        m = CREATURE.match(line)
        if m and int(m[2]) not in STABLE and int(m[6]) > 0:
            count[int(m[2])] += 1
    return dict(sorted(count.items()))


def refused(result):
    make = result.get('make') or ['']
    return any(str(line).startswith('ERROR') for line in make), make[0]


def goblin_after(result):
    after = result.get('target_after')
    if after is None:
        return 'unknown'
    if not after or after[0]['health'] == 0:
        return 'gone'
    return f"{after[0]['health']}/{after[0]['most']}"


def differences(game, original, tolerance):
    """The differences of one art's two captures, the game's value first."""
    notes = []
    (game_refused, game_make), (original_refused, original_make) = refused(game), refused(original)
    if game_refused != original_refused:
        notes.append(f'make: {game_make!r} / {original_make!r}')
    ours, theirs = arts_of(game.get('arts_after')), arts_of(original.get('arts_after'))
    # An art made and struck in one game alone: the original refuses none of a form's arts but makes the pair's other
    # art in its place (`0x552370`), and an art that strikes nothing starts no regeneration, in either game.
    own = game.get('art')
    if own in ours and own in theirs and (ours[own]['run'] > 0) != (theirs[own]['run'] > 0):
        notes.append(f"art {own} started its regeneration in the {'game' if ours[own]['run'] > 0 else 'original'} alone")
    for art in sorted(set(ours) | set(theirs)):
        if art not in ours or art not in theirs:
            notes.append(f"art {art} in the {'game' if art in ours else 'original'} alone")
            continue
        p, q = ours[art], theirs[art]
        if p['level'] != q['level']:
            notes.append(f"art {art} level {p['level']} / {q['level']}")
        if abs(p['time'] - q['time']) > 0.05:
            notes.append(f"art {art} time {p['time']} / {q['time']}")
        if abs(p['run'] - q['run']) > tolerance:
            notes.append(f"art {art} to run {p['run']} / {q['run']}")
    for who in ('hero', 'target'):
        p = change(fight(game.get(f'{who}_stats_before'), False), fight(game.get(f'{who}_stats_after'), False))
        q = change(fight(original.get(f'{who}_stats_before'), True), fight(original.get(f'{who}_stats_after'), True))
        if p is None or q is None:
            if (p or q) and (p is None) != (q is None):
                notes.append(f'{who} stats changed: {p} / {q}')
            continue
        for key in sorted(set(p) | set(q)):
            if not near(p.get(key), q.get(key)):
                notes.append(f'{who} {key} changed by {p.get(key)} / {q.get(key)}')
    ours_goblin, their_goblin = goblin_after(game), goblin_after(original)
    if ours_goblin != their_goblin and 'unknown' not in (ours_goblin, their_goblin):
        notes.append(f'goblin after: {ours_goblin} / {their_goblin}')
    ours_about, their_about = about(game.get('creatures_after')), about(original.get('creatures_after'))
    if ours_about != their_about:
        notes.append(f'creatures after (type: count): {ours_about} / {their_about}')
    return notes


def classes_of(root, game_set, given):
    if given:
        return given.split(',')
    base = os.path.join(root, 'original', game_set)
    return sorted(os.listdir(base)) if os.path.isdir(base) else []


def arts_captured(root, game_set, cls):
    """A class's arts in the order of its capture, the original's else the game's, else its folders'."""
    for game in ('original', 'game'):
        summary = read_json(os.path.join(root, game, game_set, cls, 'summary.json'))
        if summary:
            return summary['arts']
    folder = os.path.join(root, 'game', game_set, cls)
    return sorted(int(d) for d in (os.listdir(folder) if os.path.isdir(folder) else []) if d.isdigit())


def command_numbers(args):
    for cls in classes_of(args.root, args.set, args.classes):
        print(f'== {cls}')
        for art in arts_captured(args.root, args.set, cls):
            game = read_json(os.path.join(args.root, 'game', args.set, cls, str(art), 'result.json'))
            original = read_json(os.path.join(args.root, 'original', args.set, cls, str(art), 'result.json'))
            if game is None or original is None:
                print(f"{art}: not captured in the {'game' if game is None else 'original'}")
                continue
            notes = differences(game, original, args.tolerance)
            if notes or args.all:
                print(f'{art}:')
                for note in notes:
                    print(f'   {note}')


def skill_points(lines):
    for line in lines or []:
        if line.startswith('skill points'):
            return compare.numbers(line)[:2]
    return None


def level_differences(game, original):
    """The differences of one level's two snapshots: the fight values (compare.py's), the skill points, the arts."""
    notes = []
    p, q = fight(game.get('stats'), False), fight(original.get('stats'), True)
    if p is None or q is None:
        notes.append(f"stats not read in the {'game' if p is None else 'original'}")
    else:
        notes.extend(compare.differences(p, q))
    points = skill_points(game.get('skills')), skill_points(original.get('skills'))
    if points[0] != points[1]:
        notes.append(f'skill points {points[0]} / {points[1]}')
    notes.extend(raise_differences(game.get('arts'), original.get('arts'), with_run=False))
    return notes


def raise_differences(game, original, with_run=True):
    ours, theirs = arts_of(game), arts_of(original)
    notes = []
    for art in sorted(set(ours) | set(theirs)):
        p, q = ours.get(art), theirs.get(art)
        if p is None or q is None or p['level'] != q['level'] or abs(p['time'] - q['time']) > 0.15 or (
                with_run and abs(p['run'] - q['run']) > 0.6):
            show = (lambda a: a and (a['level'], a['time'], a['run']))
            notes.append(f'art {art} {show(p)} / {show(q)}')
    return notes


def command_compare_levels(args):
    for cls in args.classes.split(','):
        game = read_json(os.path.join(args.root, 'game', 'levels', cls, 'levels.json'))
        original = read_json(os.path.join(args.root, 'original', 'levels', cls, 'levels.json'))
        if game is None or original is None:
            print(f"== {cls}: not captured in the {'game' if game is None else 'original'}")
            continue
        print(f'== {cls}')
        for level in ('level 1', 'level 2') + tuple(f'level {n}' for n in LEVELS):
            if level not in game or level not in original:
                print(f"  {level}: not read in the {'game' if level not in game else 'original'}")
                continue
            notes = level_differences(game[level], original[level])
            print(f"  {level}: {'; '.join(notes) if notes else 'same'}")
        ours, theirs = game.get('raises', {}), original.get('raises', {})
        for by in sorted(set(ours) | set(theirs), key=int):
            p, q = ours.get(by, {}).get('learn', {}), theirs.get(by, {}).get('learn', {})
            for art in sorted(set(p) | set(q), key=int):
                if art not in p or art not in q:
                    print(f"  raise {by} {art}: in the {'game' if art in p else 'original'} alone")
                    continue
                notes = raise_differences(p[art], q[art])
                if notes:
                    print(f"  raise {by} {art}: {'; '.join(notes)}")


def frame(root, game, game_set, cls, art, index):
    return os.path.join(root, game, game_set, cls, str(art), f'f{index:02d}.png')


def times_of(root, game_set, cls, art):
    result = read_json(os.path.join(root, 'game', game_set, cls, str(art), 'result.json')) or {}
    return result.get('times') or list(TIMES)


def command_sheets(args):
    from PIL import Image, ImageDraw

    cw, ch = (int(v) for v in args.crop.split(','))
    cx, cy = (int(v) for v in args.center.split(','))
    box = (cx - cw // 2, cy - ch // 2, cx + cw // 2, cy + ch // 2)
    tw, th, label = int(cw * args.scale), int(ch * args.scale), 14
    for cls in classes_of(args.root, args.set, args.classes):
        out = os.path.join(args.root, 'sheets', args.set, cls)
        os.makedirs(out, exist_ok=True)
        for art in arts_captured(args.root, args.set, cls):
            times = times_of(args.root, args.set, cls, art)
            rows = [('original', range(0, 4)), ('game', range(0, 4)), ('original', range(4, 8)), ('game', range(4, 8))]
            sheet = Image.new('RGB', (tw * 4, (th + label) * 4))
            draw = ImageDraw.Draw(sheet)
            for r, (game, frames) in enumerate(rows):
                y = r * (th + label)
                for c, i in enumerate(frames):
                    colour = (255, 200, 0) if game == 'original' else (0, 255, 255)
                    when = f'{times[i]} s' if i < len(times) else ''
                    draw.text((c * tw + 4, y + 1), f'{game.upper()} {cls} {art} {when}', fill=colour)
                    path = frame(args.root, game, args.set, cls, art, i)
                    if os.path.exists(path):
                        with Image.open(path) as im:
                            sheet.paste(im.convert('RGB').crop(box).resize((tw, th), Image.LANCZOS), (c * tw, y + label))
                    else:
                        draw.text((c * tw + 20, y + label + th // 2), 'missing', fill=(255, 0, 0))
            path = os.path.join(out, f'{art}.png')
            sheet.save(path)
            print(path)


def command_pair(args):
    from PIL import Image, ImageDraw

    box = tuple(int(v) for v in args.box.split(','))
    w, h = int((box[2] - box[0]) * args.scale), int((box[3] - box[1]) * args.scale)
    indices = [int(f) for f in args.frames.split(',')]
    times = times_of(args.root, args.set, args.cls, args.art)
    label = 18
    sheet = Image.new('RGB', (2 * w + 6, len(indices) * (h + label)))
    draw = ImageDraw.Draw(sheet)
    for r, i in enumerate(indices):
        y = r * (h + label)
        for c, (game, name) in enumerate((('original', 'Original'), ('game', 'OpenSacred'))):
            x = c * (w + 6)
            when = f', {times[i]} s after the order' if i < len(times) else ''
            draw.text((x + 4, y + 3), f'{name}{when}', fill=(255, 255, 255))
            path = frame(args.root, game, args.set, args.cls, args.art, i)
            if os.path.exists(path):
                with Image.open(path) as im:
                    sheet.paste(im.convert('RGB').crop(box).resize((w, h), Image.LANCZOS), (x, y + label))
    sheet.save(args.out)
    print(args.out)


def tally(events, target):
    """The hits on `target` and their damages, and its misses, in the game's events `strike` of an attacker's (a
    burn's are nobody's)."""
    damages, misses = [], 0
    for event in events:
        if event['name'] != 'strike' or event['defender'] != target or event['attacker'] is None:
            continue
        if event['missed']:
            misses += 1
        else:
            damages.append(event['damage'])
    return damages, misses


def command_hits(args):
    ep = Endpoint(compare.game_port(args.port, args.worktree), False)
    log_after = ep.last_log()
    remote.start_live_coverage(ep.port, args.coverage)
    fresh(ep, args.save_prefix + args.cls, '12:00')
    if args.setup:
        run_setup(ep, setup_steps(args.setup))
    ep.exec('events on fight')
    spawned = ep.exec(f'spawn {GOBLIN} --at {TARGET[0]:+d},{TARGET[1]:+d} --level {args.level} --hostile --immortal')
    target = spawned[0].rsplit(': ', 1)[1].split(',')[0].strip()
    time.sleep(1.5)
    damages, misses, makes = [], 0, 0
    for _ in range(args.count):
        ep.try_exec('arts ready')
        after = ep.last_event()
        made = ep.try_exec(f'arts make {args.art}')
        if made and made[0].startswith('ERROR'):
            print(made[0])
            break
        makes += 1
        time.sleep(args.wait)
        hit, missed = tally(ep.events(after, ['fight']), target)
        damages += hit
        misses += missed
    total = len(damages) + misses
    share = 100 * len(damages) / total if total else 0
    mean = sum(damages) / len(damages) if damages else 0
    spread = f'{min(damages)}-{max(damages)}' if damages else '0-0'
    print(f'{args.cls} {args.art}: {makes} makes, {len(damages)} hits, {misses} misses, {share:.0f} % landed, '
          f'damage mean {mean:.1f} ({spread})')
    return finish_game_run(ep, log_after, args.coverage)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    sub = parser.add_subparsers(dest='command', required=True)

    def driving(p, original=True):
        p.add_argument('--port', type=int, help="the game's port (else this worktree's game), or the original's")
        p.add_argument('--worktree', default=os.environ.get('OPENSACRED_WORKTREE'),
                       help="worktree directory whose game to drive (else OPENSACRED_WORKTREE or cwd's worktree)")
        if original:
            p.add_argument('--original', action='store_true', help='the original under its driver (15703)')
        p.add_argument('--save-prefix', default='all-arts-', help="the saves' names before the class")
        p.add_argument('--coverage', help='merge content coverage into this RON file (--coverage FILE)')

    p = sub.add_parser('capture', help="the arts of classes' saves made, framed and read in one game")
    driving(p)
    p.add_argument('--root', required=True)
    p.add_argument('--set', required=True, help='the name of this set of captures, as A')
    p.add_argument('--classes', required=True)
    p.add_argument('--arts', help="only these arts, comma-separated (else every art of the class's save)")
    p.add_argument('--clock', default='12:00', help="the clock, '' to keep the save's")
    p.add_argument('--suffix', default='', help="added to the class's folder, as -night")
    p.add_argument('--settle', type=float, default=1.0, help='seconds between the goblin made and the order')
    p.add_argument('--hero-level', type=int, help='the hero raised to this level after the load')
    p.add_argument('--raise', dest='raise_by', type=int, help='the art raised by this many levels before its make')
    p.add_argument('--setup', help="steps after the load, before the goblin: commands and `sleep S`, by `;`; {hero} "
                                   "the hero's id in the original")
    p.add_argument('--times', type=lambda s: tuple(float(t) for t in s.split(',')), default=TIMES,
                   help='the frames\' seconds after the order, comma-separated')
    p.add_argument('--hold', action='store_true', help='the goblin held still through the art too (hold ID), not '
                   'only from its making to the order')
    p.add_argument('--let-go', action='store_true', help='with --hold, the goblin let go as the order is given, as '
                   'without --hold')
    p.add_argument('--goblin-at', type=offset, default=TARGET, help="the goblin's cell from the hero's, as -2,+2")
    p.add_argument('--from-order', action='store_true', help="the frames timed from the order, not from the art's "
                   "clip's start")
    p.add_argument('--start-within', type=float, default=3.0, help="seconds after the order within which the clip's "
                   'start is awaited, a walk to the target included')
    p.add_argument('--arts-table', help="the converter's tables/arts.ron (else the main checkout's assets-src)")
    p.set_defaults(run=command_capture)

    p = sub.add_parser('levels', help="the hero's values by level and the arts' raises in one game")
    driving(p)
    p.add_argument('--root', required=True)
    p.add_argument('--classes', default=','.join(CLASSES))
    p.add_argument('--clock', default='12:00')
    p.add_argument('--raise-level', type=int, default=30, help="the hero's level at which the arts are raised")
    p.set_defaults(run=command_levels)

    p = sub.add_parser('saves', help="the game's saves of each class with the arts of the original's")
    p.add_argument('--port', type=int, help="the game's port (else this worktree's game)")
    p.add_argument('--worktree', default=os.environ.get('OPENSACRED_WORKTREE'),
                   help="worktree directory whose game to drive (else OPENSACRED_WORKTREE or cwd's worktree)")
    p.add_argument('--original-port', type=int, default=ORIGINAL_PORT)
    p.add_argument('--classes', default=','.join(CLASSES))
    p.add_argument('--from-prefix', default='all-arts-', help="the original's saves' names before the class")
    p.add_argument('--prefix', default='all-arts-', help="the game's saves' names before the class")
    p.set_defaults(run=command_saves)

    p = sub.add_parser('numbers', help="the differences of a set's captures, art by art")
    p.add_argument('--root', required=True)
    p.add_argument('--set', required=True)
    p.add_argument('--classes')
    p.add_argument('--tolerance', type=float, default=0.6, help='seconds by which an art\'s time to run may differ')
    p.add_argument('--all', action='store_true', help='the arts that agree listed too')
    p.set_defaults(run=command_numbers)

    p = sub.add_parser('compare-levels', help="the differences of the two games' levels")
    p.add_argument('--root', required=True)
    p.add_argument('--classes', default=','.join(CLASSES))
    p.set_defaults(run=command_compare_levels)

    p = sub.add_parser('sheets', help="a comparison sheet per art of a set")
    p.add_argument('--root', required=True)
    p.add_argument('--set', required=True)
    p.add_argument('--classes')
    p.add_argument('--center', default='450,300', help="the crop's centre in the frame")
    p.add_argument('--crop', default='640,480', help="the crop's width and height")
    p.add_argument('--scale', type=float, default=0.5)
    p.set_defaults(run=command_sheets)

    p = sub.add_parser('pair', help="chosen frames of one art side by side, for an issue")
    p.add_argument('--root', required=True)
    p.add_argument('--set', required=True)
    p.add_argument('--class', dest='cls', required=True)
    p.add_argument('--art', type=int, required=True)
    p.add_argument('--frames', required=True, help="the frames' indices, comma-separated, as 2,4")
    p.add_argument('--box', default='130,60,770,540', help='the crop: left, top, right, bottom')
    p.add_argument('--scale', type=float, default=1.0)
    p.add_argument('--out', required=True)
    p.set_defaults(run=command_pair)

    p = sub.add_parser('hits', help="the share of an art's strikes that land in the game")
    driving(p, original=False)
    p.add_argument('--class', dest='cls', required=True)
    p.add_argument('--art', type=int, required=True)
    p.add_argument('--count', type=int, default=60)
    p.add_argument('--wait', type=float, default=2.5, help='seconds after each make')
    p.add_argument('--level', type=int, default=1, help="the goblin's level")
    p.add_argument('--setup', help="steps after the load, as capture's")
    p.set_defaults(run=command_hits)

    args = parser.parse_args()
    try:
        ok = args.run(args)
    except (ConnectionError, OSError, RuntimeError, TimeoutError) as e:
        print(f'arts.py: {e}', file=sys.stderr)
        return 1
    return 1 if ok is False else 0


if __name__ == '__main__':
    sys.exit(main())
