#!/usr/bin/env python3
"""The game's frames checked across sizes by relations, and against local references (#5324, #5477, docs/10 §8).

Purpose: 4K, wide and odd screens checked without a person. For each scene and size it starts opensacred-game hidden
(`--hidden --mute --fixed-step 16 --seed`, its own `--settings` and `--log-file`, `--remote` on a free port), runs
the scene's script (`--script`), which reaches the scene, pauses the game, takes two frames as raw PPM and dumps the
interface's nodes (`ui dump`, into the run's log) at that frame, takes the shifted frames over remote control where
the scene asks for them, and quits.
Its frames agree as `scene_tests`' do: in blocks of 4 x 4 pixels, a block different where a channel's mean differs
by more than 12, at most 1 % of them; a frame at twice the size is read in blocks of 8 x 8. Then it checks:

1. repeat: the scene run twice at one size gives the same frames, to the byte, and the same dump;
2. pause: the two frames in a row of a game paused agree, the box of the pixels that differ at all told: what moves
   on the real time, such as the dialogue icons' pulse, moves in a pause too (a menu, which no pause holds, is left
   out);
3. height: the world's part of the frame at twice the height, halved, agrees with the frame;
4. width: at one height a wider and a narrower frame keep the world's centre;
5. shift: the camera moved by whole cells (`cell +4,+0`, then `cell +0,+4`) moves the still world by the cells'
   pixels, a whole number at the sizes checked, where the ground stands at one height in both cells; the hero's
   place is left out;
6. interface: the rectangles of `ui dump` at the second height are the first's times the heights' ratio, within the
   layout's rounding of docs/10 §8, `(level + 3) / 2 * (1 + k)` pixels, and the fonts the first's times it;
7. reference: the first frame of each size agrees, interface and all, with the reference approved for the scene and
   size under the assets' mark (`references`, #5477); one that differs is written beside it with its blocks that
   differ marked. Under a mark of no reference nothing is compared, and the run says so.

The interface is left out of 3 to 5 by the rectangles of `ui dump` that draw: its texts, images, fills and
materials, but for a node over the whole window, the weather's (`skies`), which draws the world's. A scene of the
interface alone (the main menu, the choice) has no world to compare, nor has one whose window covers the
world whole (the map).

Usage:
  uv run python -I tools/game/sizes.py --out <scratch>/sizes             # every scene, every relation
  uv run python -I tools/game/sizes.py --out <scratch>/sizes --scenes town --relations 3,5
  uv run python -I tools/game/sizes.py --out <scratch>/sizes --scenes town --approve   # its frames the references

Each failure prints the line that runs it again; `--no-run` checks again the runs that an earlier call left under
--out. `--approve` makes the first frames of the runs that an earlier call left under --out the scenes' references,
the game not started; the report `report.html` under --out shows each frame beside its reference and the original's
frame of the scene where `--original` holds one, `<scene>.png`. The frames, the dumps, the games' logs and the store
of references stay local: they are pictures of the converted assets (docs/08 §3). The game is the checkout's release
build (`cargo build --release -p opensacred-game`), or --game; its assets the main checkout's, or --assets.
"""

import argparse
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
CHECKOUT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import references  # noqa: E402
import remote  # noqa: E402

# The fixed step's milliseconds and the run's seed: one script and one seed give the same frames (#5320).
STEP = 16
SEED = 5324
# The sizes: the base, the one twice its height (3, 6), a narrower and a wider one of its height (4).
BASE = (1920, 1080)
DOUBLE = (3840, 2160)
NARROW = (1440, 1080)
WIDE = (2560, 1080)
# scene_tests' comparison (BLOCK, BLOCK_TOLERANCE, DIFFERENT_BLOCKS of crates/opensacred-game/src/scene_tests.rs).
BLOCK = 4
TOLERANCE = 12
SHARE = 0.01
# The kinds of `ui dump` that draw, which the world's comparisons leave out.
DRAWN = ('text', 'image', 'fill', 'material')
# The hero's place left out of the shift: a box about the window's centre, in the original's screen's pixels.
HERO_BOX = (160, 240)
# A cell's step along X and along Y on the screen, in the original's pixels: half the cell's diamond, 96 x 48.
CELL_X = (48, 24)
CELL_Y = (-48, 24)
SHIFT_CELLS = 4
# Seconds a run may take to reach its frames, and to take one more.
TIMEOUT = 300
# A line of the game's log file: its seconds, its level, its target and its message.
LOG_LINE = re.compile(r'\s*[\d.]+\s+\w+\s+(\S+): (.*)')

# The wait of a game's scene before its frames: past the start's fade from black, 2.5 s of the real time
# (`fades`), which the fixed step advances by its step a frame.
SETTLE = 'wait steps 200'
# What a scene shows: a menu, which no pause holds; a game whose world a window covers whole; a game's world.
MENU, COVERED, WORLD = 'menu', 'covered', 'world'
# Each scene: the command line's options, the script that reaches it (before the pause), what it shows, and the
# shifts it takes. A shift's cells must be flat ground for the camera's height to stay.
SCENES = {
    'menu': ([], ['wait frames 120'], MENU, []),
    'choice': ([], ['wait frames 120', 'ui press UI_MAINMENU UI_LABEL_NEWGAME', 'wait frames 120',
                    'ui press UI_CHARACTER pedestal1', 'wait frames 60'], MENU, []),
    'inside': (['--class', 'seraphim', '--time', '12:00'], ['wait ready', SETTLE], WORLD, []),
    'town': (['--class', 'seraphim', '--time', '12:00', '--sector', '52,39'], ['wait ready', SETTLE], WORLD,
             [(SHIFT_CELLS, 0), (0, SHIFT_CELLS)]),
    'rain': (['--class', 'seraphim', '--time', '23:00', '--sector', '52,39'],
             ['wait ready', 'setrain 60', SETTLE], WORLD, []),
    'fog': (['--class', 'seraphim', '--time', '12:00', '--sector', '52,39'],
            ['wait ready', 'setfog 60', SETTLE], WORLD, []),
    'snow': (['--class', 'seraphim', '--time', '12:00', '--sector', '52,39'],
             ['wait ready', 'setsnow 60', SETTLE], WORLD, []),
    'map': (['--class', 'seraphim', '--time', '12:00'],
            ['wait ready', SETTLE, 'ui press UI_WND_TASKBAR UI_TB_MAP', 'wait frames 60'], COVERED, []),
    'trade': (['--class', 'seraphim', '--time', '12:00', '--sector', '50,44'],
              ['wait ready', 'talk', SETTLE], WORLD, []),
    'fight': (['--class', 'seraphim', '--time', '12:00', '--sector', '52,39'],
              ['wait ready', 'god on', 'spawn 76 --at +4,+0 --count 12 --level 1 --hostile', SETTLE],
              WORLD, []),
}
RELATIONS = (1, 2, 3, 4, 5, 6, 7)
# The run's file of the assets' mark its frames show (`references.assets_mark`).
MARK = 'mark.txt'


def free_port():
    """A port of 127.0.0.1 that nothing listens on now."""
    with socket.socket() as probe:
        probe.bind(('127.0.0.1', 0))
        return probe.getsockname()[1]


def again(scene, relation):
    """The line that runs one relation of one scene again."""
    return f'uv run python -I tools/game/sizes.py --out <out> --scenes {scene} --relations {relation}'


def approving(scene):
    """The line that makes a scene's frames under --out its references."""
    return f'uv run python -I tools/game/sizes.py --out <out> --scenes {scene} --approve'


class Run:
    """One run of a scene at a size: its directory, its frames and its dump."""

    def __init__(self, out, scene, size, tag):
        self.scene, self.size = scene, size
        self.dir = os.path.join(out, scene, f'{size[0]}x{size[1]}{tag}')
        self.dump = []
        self.mark = None

    def frame(self, name):
        return os.path.join(self.dir, f'{name}.ppm')

    def go(self, game, assets, shifts, mark, coverage=None):
        """Starts the game, waits for its two frames, reads its dump, takes the shifts' frames and quits; the
        assets' mark `mark` kept with them."""
        # The run's own directory, its last run's frames, settings and heroes gone.
        shutil.rmtree(self.dir, ignore_errors=True)
        os.makedirs(self.dir)
        self.mark = mark
        with open(os.path.join(self.dir, MARK), 'w', encoding='utf-8', newline='') as file:
            file.write(f'{mark}\n')
        options, steps, shows, _ = SCENES[self.scene]
        script = os.path.join(self.dir, 'script.txt')
        # A game pauses; a menu's frames are taken as they come, under the fixed step.
        # The dump of the frames' own frame, which a menu's caret or a pulse would not wait for over remote control.
        lines = steps + (['pause on'] if shows != MENU else []) + ['wait frames 30', f'screenshot {self.frame("a")}',
                                                           f'screenshot {self.frame("b")}', 'ui dump',
                                                           'wait seconds 3600']
        with open(script, 'w', encoding='utf-8', newline='') as file:
            file.write('\n'.join(lines) + '\n')
        port = free_port()
        command = [game, '--hidden', '--mute', '--windowed', '--width', str(self.size[0]), '--height',
                   str(self.size[1]), '--fixed-step', str(STEP), '--seed', str(SEED), '--remote', str(port),
                   '--assets', assets, '--settings', os.path.join(self.dir, 'settings.toml'), '--log-file',
                   os.path.join(self.dir, 'game.log'), '--script', script, *remote.coverage_args(coverage), *options]
        process = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            self.wait_for(self.frame('b'), process)
            for n, (dx, dy) in enumerate(shifts):
                self.shift(port, n, dx, dy)
        finally:
            try:
                remote.call(port, 'opensacred/exec', {'line': 'quit'})
            except (ConnectionError, RuntimeError):
                pass
            try:
                process.wait(30)
            except subprocess.TimeoutExpired:
                process.kill()
        lines = self.logged_dump()
        with open(os.path.join(self.dir, 'dump.jsonl'), 'w', encoding='utf-8', newline='') as file:
            file.write(''.join(f'{line}\n' for line in lines))
        self.dump = [json.loads(line) for line in lines]
        return self

    def logged_dump(self):
        """The lines of the script's `ui dump` in the run's log: its command's lines after it, up to the next command."""
        with open(os.path.join(self.dir, 'game.log'), encoding='utf-8') as file:
            records = [LOG_LINE.match(line) for line in file.read().splitlines()]
        messages = [record[2] for record in records if record and record[1] == 'opensacred_game::command']
        if '> ui dump' not in messages:
            raise RuntimeError(f'no ui dump in the log of {self.dir}')
        dump = []
        for message in messages[messages.index('> ui dump') + 1:]:
            if message.startswith('> '):
                break
            if message.startswith('{'):
                dump.append(message)
        return dump

    def read(self):
        """The run as an earlier call left it under --out: its dump read back, its frames where they lie."""
        path = os.path.join(self.dir, 'dump.jsonl')
        if not os.path.exists(path) or not os.path.exists(self.frame('b')):
            raise RuntimeError(f'no run under {self.dir}')
        with open(path, encoding='utf-8') as file:
            self.dump = [json.loads(line) for line in file]
        mark = os.path.join(self.dir, MARK)
        if os.path.exists(mark):
            with open(mark, encoding='utf-8') as file:
                self.mark = file.read().strip()
        return self

    def wait_for(self, path, process):
        """Waits until the file at `path` is written whole, while the game runs."""
        start, size = time.monotonic(), -1
        while time.monotonic() - start < TIMEOUT:
            if process.poll() is not None:
                raise RuntimeError(f'the game ended ({process.returncode}) before {path}: see {self.dir}')
            if os.path.exists(path):
                now = os.path.getsize(path)
                if now > 0 and now == size:
                    return
                size = now
            time.sleep(0.5)
        raise TimeoutError(f'{path} not written in {TIMEOUT} s: see {self.dir}')

    def shift(self, port, n, dx, dy):
        """Moves the hero by `dx, dy` cells, waits for its sectors, and takes the frame `shift<n>`; `cell-info` of
        the hero's cell before and after goes into the run's `shift<n>.json`."""
        info = lambda: remote.call(port, 'opensacred/exec', {'line': 'cell-info'})['output']
        before = info()
        remote.call(port, 'opensacred/exec', {'line': f'cell {dx:+d},{dy:+d}'})
        time.sleep(1)
        remote.wait(port, TIMEOUT, lambda state: state.get('ready'), 'the sectors about the shifted hero')
        time.sleep(2)
        after = info()
        with open(os.path.join(self.dir, f'shift{n}.json'), 'w', encoding='utf-8', newline='') as file:
            json.dump({'cells': [dx, dy], 'before': before, 'after': after}, file)
        remote.screenshot(port, self.frame(f'shift{n}'), TIMEOUT)


def read_ppm(path):
    """A raw PPM's width, height and red, green and blue bytes."""
    with open(path, 'rb') as file:
        data = file.read()
    fields, at = [], 0
    while len(fields) < 4:
        while data[at:at + 1].isspace():
            at += 1
        end = at
        while not data[end:end + 1].isspace():
            end += 1
        fields.append(data[at:end])
        at = end
    if fields[0] != b'P6' or fields[3] != b'255':
        raise ValueError(f'{path} is no raw PPM of 8 bits')
    width, height = int(fields[1]), int(fields[2])
    return width, height, data[at + 1:at + 1 + width * height * 3]


def block_sums(frame, x0, y0, block, nx, ny):
    """The sums of the red, green and blue values of `nx` x `ny` blocks of `block` pixels from `(x0, y0)`: a list of
    rows, each `3 * nx` sums."""
    width, _, data = frame
    stride = width * 3
    rows = []
    for by in range(ny):
        sums = [0] * (3 * nx)
        for y in range(y0 + by * block, y0 + (by + 1) * block):
            row = data[y * stride + x0 * 3:y * stride + (x0 + nx * block) * 3]
            for c in range(3):
                channel = row[c::3]
                for bx in range(nx):
                    sums[3 * bx + c] += sum(channel[bx * block:(bx + 1) * block])
        rows.append(sums)
    return rows


def drawn_rects(run, scale=1.0, dx=0.0, dy=0.0):
    """The rectangles of the run's dump's nodes that draw the interface, `[x, y, w, h]`, in another frame's pixels:
    scaled by `scale`, then moved by `dx, dy`. A root over the whole window draws the world's weather: left out."""
    whole = [0.0, 0.0, float(run.size[0]), float(run.size[1])]
    return [[node['rect'][0] * scale + dx, node['rect'][1] * scale + dy, node['rect'][2] * scale,
             node['rect'][3] * scale] for node in run.dump
            if node['kind'] in DRAWN and not (node['level'] == 0 and node['rect'] == whole)]


def masked_blocks(rects, nx, ny):
    """The blocks of `BLOCK` pixels that any of the rectangles touches, a pixel about each taken too."""
    masked = set()
    for x, y, w, h in rects:
        left, top = max(0, int((x - 1) // BLOCK)), max(0, int((y - 1) // BLOCK))
        right, bottom = min(nx - 1, int((x + w + 1) // BLOCK)), min(ny - 1, int((y + h + 1) // BLOCK))
        for by in range(top, bottom + 1):
            for bx in range(left, right + 1):
                masked.add((bx, by))
    return masked


def compare(first, second, k, offset, rects, region=None):
    """The share of the first frame's blocks of `BLOCK` pixels that differ from the second's of `BLOCK * k` at
    `offset + k * place`, of those both frames hold that no rectangle touches, within `region` (`x0, y0, x1, y1` of
    the first's blocks) where given; and how many were compared."""
    width, height, _ = first
    nx, ny = width // BLOCK, height // BLOCK
    x0, y0, x1, y1 = region or (0, 0, nx, ny)
    # The first's blocks whose second's lie inside the second frame.
    ox, oy = offset
    big = BLOCK * k
    x0 = max(x0, -(ox // big) if ox < 0 else 0)
    y0 = max(y0, -(oy // big) if oy < 0 else 0)
    x1 = min(x1, (second[0] - ox) // big)
    y1 = min(y1, (second[1] - oy) // big)
    if x1 <= x0 or y1 <= y0:
        return 0.0, 0
    mine = block_sums(first, x0 * BLOCK, y0 * BLOCK, BLOCK, x1 - x0, y1 - y0)
    theirs = block_sums(second, ox + x0 * big, oy + y0 * big, big, x1 - x0, y1 - y0)
    masked = masked_blocks(rects, nx, ny)
    small, large = BLOCK * BLOCK, big * big
    compared = different = 0
    for row in range(y1 - y0):
        for column in range(x1 - x0):
            if (x0 + column, y0 + row) in masked:
                continue
            compared += 1
            a, b = mine[row], theirs[row]
            if any(abs(a[3 * column + c] / small - b[3 * column + c] / large) > TOLERANCE for c in range(3)):
                different += 1
    return (different / compared if compared else 0.0), compared


def differing_blocks(first, second):
    """The blocks `(bx, by)` of `BLOCK` pixels in which two frames of one size differ, as `compare` counts them."""
    width, height, _ = first
    nx, ny = width // BLOCK, height // BLOCK
    mine = block_sums(first, 0, 0, BLOCK, nx, ny)
    theirs = block_sums(second, 0, 0, BLOCK, nx, ny)
    small = BLOCK * BLOCK
    return [(bx, by) for by in range(ny) for bx in range(nx)
            if any(abs(mine[by][3 * bx + c] - theirs[by][3 * bx + c]) / small > TOLERANCE for c in range(3))]


def against_reference(run, tag, store):
    """Relation 7 for the run of tag `tag`: its first frame against the reference of its scene and size under its
    mark. Returns whether it agrees (None where there is no reference) and the report's row."""
    ppm = run.frame('a')
    frame = read_ppm(ppm)
    png = os.path.join(run.dir, 'a.png')
    references.write_png(png, frame)
    path = references.reference(store, run.mark, run.scene, run.size, 'a') if run.mark else None
    if not path or not os.path.exists(path):
        return None, (run.scene, run.size, tag, 'no reference', png, None, None)
    theirs = references.read_png(path)
    if theirs[:2] != frame[:2]:
        return False, (run.scene, run.size, tag, f'changed: the reference is {theirs[0]}x{theirs[1]}', png, path, None)
    blocks = differing_blocks(frame, theirs)
    share = len(blocks) / ((frame[0] // BLOCK) * (frame[1] // BLOCK))
    if share <= SHARE:
        return True, (run.scene, run.size, tag, 'same', png, path, None)
    diff = os.path.join(run.dir, 'a-diff.png')
    references.write_png(diff, references.marked(frame, blocks, BLOCK))
    return False, (run.scene, run.size, tag, f'changed: {share:.2%} of the blocks differ', png, path, diff)


def identical(first, second):
    """Whether two frames' files hold the same pixels."""
    return read_ppm(first) == read_ppm(second)


def differing_box(first, second):
    """The box `x0, y0, x1, y1` of the pixels in which two frames of one size differ at all, or None."""
    width, _, a = first
    b = second[2]
    rows = [y for y in range(first[1]) if a[y * width * 3:(y + 1) * width * 3] != b[y * width * 3:(y + 1) * width * 3]]
    if not rows:
        return None
    columns = [x for x in range(width) if any(a[(y * width + x) * 3:(y * width + x) * 3 + 3]
                                              != b[(y * width + x) * 3:(y * width + x) * 3 + 3] for y in rows)]
    return columns[0], rows[0], columns[-1], rows[-1]


def nodes_scale(first, second, k):
    """What breaks relation 6 between two dumps at heights `k` apart: the first differences, or none."""
    keys = lambda dump: [(n['window'], n['name'], n['alias'], n['kind'], n['level']) for n in dump]
    if keys(first) != keys(second):
        return [f'the nodes differ: {len(first)} and {len(second)}']
    found = []
    for a, b in zip(first, second):
        bound = (a['level'] + 3) / 2 * (1 + k)
        for field in ('rect', 'clip', 'area'):
            if (a[field] is None) != (b[field] is None):
                found.append(f'{a["name"] or a["kind"]} {field}: {a[field]} and {b[field]}')
                continue
            if a[field] is None:
                continue
            edges = lambda r: (r[0], r[1], r[0] + r[2], r[1] + r[3])
            off = max(abs(y - k * x) for x, y in zip(edges(a[field]), edges(b[field])))
            if off > bound + 1e-6:
                found.append(f'{a["name"] or a["kind"]} {field}: {a[field]} and {b[field]}, {off:.1f} px off')
        if a['font'] is not None and abs(b['font'] - k * a['font']) > 0.01:
            found.append(f'{a["name"] or a["kind"]} font: {a["font"]} and {b["font"]}')
    return found


def scale_of(size):
    """Physical pixels a pixel of the original's screen at the window's height."""
    return size[1] / 768


def shift_check(run, n):
    """Relation 5 for the run's shift `n`: the share of blocks that differ, the blocks compared and why it was not
    checked."""
    with open(os.path.join(run.dir, f'shift{n}.json'), encoding='utf-8') as file:
        record = json.load(file)
    dx, dy = record['cells']
    s = scale_of(run.size)
    pixels = ((dx * CELL_X[0] + dy * CELL_Y[0]) * s, (dx * CELL_X[1] + dy * CELL_Y[1]) * s)
    if any(abs(p - round(p)) > 1e-6 for p in pixels):
        return None, 0, f'the shift of {pixels} pixels is not whole at {run.size}'
    # The camera looks at the hero's height too: the corners a creature stands at must be the same in both cells.
    standing = lambda lines: [line.split('standing')[-1].split() for line in lines if line.startswith('heights ')]
    if standing(record['before']) != standing(record['after']):
        return None, 0, f'the ground is not flat: {standing(record["before"])} and {standing(record["after"])}'
    # The still content moves against the hero: a point at p before is at p - pixels after.
    offset = (-round(pixels[0]), -round(pixels[1]))
    width, height = run.size
    box = (HERO_BOX[0] * s, HERO_BOX[1] * s)
    centre = [width / 2 - box[0] / 2, height / 2 - box[1] / 2, box[0], box[1]]
    rects = drawn_rects(run) + [centre] + [[x - offset[0], y - offset[1], w, h]
                                                 for x, y, w, h in drawn_rects(run) + [centre]]
    # Each shift moves from where the last left the hero.
    before = run.frame('a') if n == 0 else run.frame(f'shift{n - 1}')
    share, compared = compare(read_ppm(before), read_ppm(run.frame(f'shift{n}')), 1, offset, rects)
    return share, compared, None


def check(scene, runs, relations, failures, store, rows):
    """Checks the scene's relations on its runs, printing each, and adds the failures and the report's rows; the
    references are the store's at `store`."""
    _, _, shows, shifts = SCENES[scene]
    world = shows == WORLD

    def report(relation, ok, detail, approve=False):
        line = f'{"NONE" if ok is None else "PASS" if ok else "FAIL"} {relation} {scene}: {detail}'
        print(line, flush=True)
        if ok is False:
            failures.append(f'{line}\n  again: {again(scene, relation)}'
                            + (f'\n  approve: {approving(scene)}' if approve else ''))

    base = runs['base']
    if 1 in relations:
        same = identical(base.frame('a'), runs['repeat'].frame('a'))
        report(1, same and base.dump == runs['repeat'].dump,
               'two runs, the same frame' + ('' if same else ' NOT') + ' and the same dump'
               + ('' if base.dump == runs['repeat'].dump else ' NOT'))
    if 2 in relations and shows != MENU:
        a, b = read_ppm(base.frame('a')), read_ppm(base.frame('b'))
        share, compared = compare(a, b, 1, (0, 0), [])
        box = differing_box(a, b)
        report(2, share <= SHARE, f'{share:.2%} of {compared} blocks of two frames of the paused game differ, '
               + (f'the pixels within {box}' if box else 'none of the pixels'))
    if 3 in relations and world:
        double = runs['double']
        rects = drawn_rects(base) + drawn_rects(double, 0.5)
        share, compared = compare(read_ppm(base.frame('a')), read_ppm(double.frame('a')), 2, (0, 0), rects)
        report(3, compared > 0 and share <= SHARE, f'{share:.2%} of {compared} blocks differ at twice the height')
    if 4 in relations and world:
        for tag in ('narrow', 'wide'):
            other = runs[tag]
            dx = (other.size[0] - base.size[0]) // 2
            if dx >= 0:
                rects = drawn_rects(base) + drawn_rects(other, 1, -dx)
                share, compared = compare(read_ppm(base.frame('a')), read_ppm(other.frame('a')), 1, (dx, 0), rects)
            else:
                rects = drawn_rects(other) + drawn_rects(base, 1, dx)
                share, compared = compare(read_ppm(other.frame('a')), read_ppm(base.frame('a')), 1, (-dx, 0), rects)
            report(4, compared > 0 and share <= SHARE,
                   f'{share:.2%} of {compared} blocks differ at {other.size[0]}x{other.size[1]}')
    if 5 in relations:
        for n, cells in enumerate(shifts):
            share, compared, skipped = shift_check(base, n)
            if skipped:
                report(5, False, f'cell {cells}: {skipped}')
            else:
                report(5, compared > 0 and share <= SHARE, f'cell {cells}: {share:.2%} of {compared} blocks differ')
    if 6 in relations:
        k = runs['double'].size[1] / base.size[1]
        found = nodes_scale(base.dump, runs['double'].dump, k)
        report(6, not found, f'{len(base.dump)} nodes at {k:g} times the height'
               + (': ' + '; '.join(found[:5]) if found else ''))
    if 7 in relations:
        if not base.mark or not references.has_mark(store, base.mark):
            report(7, None, f'no references under the assets\' mark {base.mark}: nothing compared; approve with '
                   + approving(scene))
        for tag, run in runs.items():
            if tag == 'repeat':
                continue
            ok, row = against_reference(run, tag, store)
            rows.append(row)
            if base.mark and references.has_mark(store, base.mark):
                report(7, ok, f'{references.size_name(run.size)} {row[3]}', approve=True)


def runs_needed(relations, shows):
    """The runs the relations need of a scene that shows `shows`, by their tags, with their sizes."""
    world = shows == WORLD
    needed = {'base': BASE}
    if 1 in relations:
        needed['repeat'] = BASE
    if 6 in relations or 7 in relations or (3 in relations and world):
        needed['double'] = DOUBLE
    if (4 in relations or 7 in relations) and world:
        needed['narrow'] = NARROW
        needed['wide'] = WIDE
    return needed


def approve(out, scenes, store):
    """Makes the first frames of the scenes' runs under `out` their references under the runs' mark; returns the
    failures."""
    failures = []
    for scene in scenes:
        _, _, shows, _ = SCENES[scene]
        try:
            runs = {tag: Run(out, scene, size, '').read()
                    for tag, size in runs_needed({7}, shows).items()}
        except RuntimeError as error:
            failures.append(f'FAIL {scene}: {error}; run it first: {again(scene, 7)}')
            print(failures[-1], flush=True)
            continue
        marks = {run.mark for run in runs.values()}
        if len(marks) != 1 or None in marks:
            failures.append(f'FAIL {scene}: its runs show the assets of the marks {sorted(map(str, marks))}; '
                            f'run it again: {again(scene, 7)}')
            print(failures[-1], flush=True)
            continue
        mark = marks.pop()
        frames = [(run.size, 'a', read_ppm(run.frame('a'))) for run in runs.values()]
        paths = references.approve(store, mark, scene, frames)
        where = os.path.abspath(os.path.join(store, mark, scene))
        print(f'APPROVED {scene}: {len(paths)} frames under the mark {mark} in {where}', flush=True)
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('--out', required=True, help='the directory of the runs: their frames, dumps and logs')
    parser.add_argument('--scenes', default=','.join(SCENES), help=f'of {", ".join(SCENES)}; all by default')
    parser.add_argument('--relations', default=','.join(map(str, RELATIONS)), help='of 1 to 7; all by default')
    exe = 'opensacred-game.exe' if os.name == 'nt' else 'opensacred-game'
    parser.add_argument('--game', default=os.path.join(CHECKOUT, 'target', 'release', exe),
                        help="the game's build: the checkout's release build by default")
    parser.add_argument('--assets', default=os.path.join(CHECKOUT, 'assets') if os.path.isdir(
        os.path.join(CHECKOUT, 'assets')) else os.path.join(CHECKOUT, '..', '..', '..', 'assets'),
                        help="the converted assets: the checkout's, or the main checkout's from a worktree")
    parser.add_argument('--no-run', action='store_true',
                        help="check the runs that an earlier call left under --out, the game not started")
    parser.add_argument('--approve', action='store_true',
                        help="make the first frames of the scenes' runs under --out their references, the game not "
                             "started")
    parser.add_argument('--store', default=references.default_store(),
                        help="the store of the reference frames: references/sizes in the game's data directory by "
                             "default")
    parser.add_argument('--original', help="a directory of the original's frames of the scenes, <scene>.png, which "
                                           "the report shows beside the game's")
    parser.add_argument('--coverage', help='merge content coverage into this RON file (--coverage FILE)')
    args = parser.parse_args()
    scenes = [name for name in args.scenes.split(',') if name]
    unknown = [name for name in scenes if name not in SCENES]
    if unknown:
        parser.error(f'no scene {", ".join(unknown)}: {", ".join(SCENES)}')
    relations = {int(n) for n in args.relations.split(',') if n}
    if (7 in relations or args.approve) and not args.store:
        parser.error('no store of references: give --store')
    if args.approve:
        failures = approve(args.out, scenes, args.store)
        return 1 if failures else 0
    # The mark of the assets the runs show, which the references are kept under.
    mark = None if args.no_run else references.assets_mark(os.path.abspath(args.assets))
    failures, rows, marks = [], [], set()
    for scene in scenes:
        _, _, shows, shifts = SCENES[scene]
        runs = {}
        for tag, size in runs_needed(relations, shows).items():
            run = Run(args.out, scene, size, '' if tag in ('base', 'double', 'narrow', 'wide') else f'-{tag}')
            try:
                runs[tag] = run.read() if args.no_run else run.go(
                    args.game, os.path.abspath(args.assets), shifts if tag == 'base' and 5 in relations else [],
                    mark, coverage=args.coverage)
            except (RuntimeError, TimeoutError, ConnectionError) as error:
                failures.append(f'FAIL {scene} {size[0]}x{size[1]}: {error}\n  again: {again(scene, args.relations)}')
                print(failures[-1], flush=True)
                # The scene's other runs would stop where this one did.
                break
        for tag, run in runs.items():
            errors, warnings = remote.audit_logs(remote.read_log_file(os.path.join(run.dir, 'game.log')))
            for line in remote.format_log_audit([], warnings):
                print(f'[{scene} {run.size[0]}x{run.size[1]} {tag}] {line}', flush=True)
            for err in errors:
                failures.append(
                    f'FAIL log {scene} {run.size[0]}x{run.size[1]} {tag}: {remote.format_log_record(err)}')
                print(failures[-1], flush=True)
        if len(runs) == len(runs_needed(relations, shows)):
            check(scene, runs, relations, failures, args.store, rows)
            marks.add(runs['base'].mark)
    if rows:
        print(f'\nthe report: {references.report(args.out, rows, args.original)}')
        aside = references.other_marks(args.store, marks)
        if aside:
            print(f'the references of other marks set aside, never compared: {", ".join(aside)}')
    print(f'\n{len(failures)} failures' + ''.join(f'\n{line}' for line in failures))
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
