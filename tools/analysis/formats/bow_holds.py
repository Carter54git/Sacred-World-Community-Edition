#!/usr/bin/env python3
"""The bows' and the crossbows' shots' clips: where the drawn bow's hold ends against the clip's first fraction, at
which the original looses the arrow, and how far the bow's hand has turned aside by then (#3983).

Purpose (docs/02 §4.1; docs/decisions/fight.md, "Arrows leave the bow before it swings aside"): the measure behind
the converter's table of the clips whose arrow it lets go earlier (`opensacred-convert`'s `releases`). The original
looses a shot's arrow at its clip's first fraction (`MotionDesc +0xA0`, `floats_62[1]` of `tables/motions.ron`); in
some clips the shooter has swung the bow aside by then, so that the arrow leaves beside it. The script reads the
converter's masters, the clips of `opensacred-convert models` and the table of `opensacred-convert tables`, and
writes nothing.

  clips     every motion named *_ATTACK_BOGEN* or *_ATTACK_ARMBRUST* whose first fraction lies between 0 and 1, from its
            `<number>-<name>.motion.glb` under <assets-src>/models (the riders' clips among them).
  hands     the places of `Bip01 L Hand` and `Bip01 R Hand` from `Bip01 Neck`, in the models' units, at 100 steps of
            the clip, the glTF's cubic splines evaluated through its node tree; a step's speed is how far the two
            hands move over it.
  hold      the stillest step that ends within 0.25 of the clip before the fraction, then on while the next step
            starts before the fraction and moves no more than the stillest by 0.15 of the clip's fastest step; its
            end is the hold's end, at the latest the fraction.
  turned    how far the bow's hand, the left, lies at the fraction from its place at the hold's end.

Example
  uv run python -I tools/analysis/formats/bow_holds.py --assets-src ./assets-src
  uv run python -I tools/analysis/formats/bow_holds.py --assets-src ./assets-src --over 10

Expected output (2.28): 93 clips, their holds ending 0 to 0.145 of the clip before their fractions, the bow's hand
turned 0 to 19.8 units by the fractions; with --over 10, the nine clips of the converter's table: ELFF_ATTACK_BOGEN_A,
_B and _C (0.49 against 0.536, 0.561 and 0.538) and ICEF's alike, SERA_ATTACK_BOGEN_A (0.69 against 0.736),
SHAR_ATTACK_BOGEN_A (0.57 against 0.655) and GLAD_HORSE_ATTACK_ARMBRUST (0.58 against 0.661), as the converter's
rows. Dependencies: numpy (pyproject.toml).
"""
import argparse
import json
import pathlib
import re
import struct
import sys

import numpy as np

STEPS = 100
WINDOW = 0.25
QUIET = 0.15
BONES = ('Bip01 L Hand', 'Bip01 R Hand', 'Bip01 Neck')
SHOT = re.compile(r'_ATTACK_(BOGEN|ARMBRUST)', re.IGNORECASE)
COMPONENTS = {'SCALAR': 1, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}
TYPES = {5126: np.float32, 5123: np.uint16, 5125: np.uint32, 5121: np.uint8}


def fractions(motions_ron):
    """The first fraction of every motion of tables/motions.ron, by its name upper-cased without `.GRN`."""
    text = motions_ron.read_text(encoding='utf-8')
    out = {}
    for m in re.finditer(r'name: "([^"]*)",.*?floats_62: \(([^)]*)\)', text, re.S):
        out[m.group(1).upper().removesuffix('.GRN')] = float(m.group(2).split(',')[1])
    return out


def glb(path):
    data = path.read_bytes()
    offset, document, binary = 12, None, None
    while offset < len(data):
        length, kind = struct.unpack_from('<II', data, offset)
        chunk = data[offset + 8:offset + 8 + length]
        if kind == 0x4E4F534A:
            document = json.loads(chunk)
        elif kind == 0x004E4942:
            binary = chunk
        offset += 8 + length
    return document, binary


def accessor(document, binary, index):
    a = document['accessors'][index]
    view = document['bufferViews'][a['bufferView']]
    n = COMPONENTS[a['type']]
    start = view.get('byteOffset', 0) + a.get('byteOffset', 0)
    values = np.frombuffer(binary, TYPES[a['componentType']], a['count'] * n, start)
    return values.reshape(a['count'], n).astype(float)


def quaternion_matrix(q):
    x, y, z, w = q
    return np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
    ])


def slerp(a, b, t):
    d = np.dot(a, b)
    if d < 0:
        b, d = -b, -d
    if d > 0.9995:
        r = a + t * (b - a)
        return r / np.linalg.norm(r)
    angle = np.arccos(d)
    return (np.sin((1 - t) * angle) * a + np.sin(t * angle) * b) / np.sin(angle)


class Clip:
    """A motion's node tree and its one animation's channels, which give a node's place at a time."""

    def __init__(self, path):
        self.document, binary = glb(path)
        nodes = self.document['nodes']
        self.names = {node.get('name'): i for i, node in enumerate(nodes)}
        self.parents = {child: i for i, node in enumerate(nodes) for child in node.get('children', [])}
        animation = self.document['animations'][0]
        self.channels = {}
        self.length = 0.0
        for channel in animation['channels']:
            sampler = animation['samplers'][channel['sampler']]
            times = accessor(self.document, binary, sampler['input'])[:, 0]
            values = accessor(self.document, binary, sampler['output'])
            target = (channel['target']['node'], channel['target']['path'])
            self.channels[target] = (times, values, sampler.get('interpolation', 'LINEAR'))
            self.length = max(self.length, times[-1])

    def sample(self, node, path, time, rest):
        if (node, path) not in self.channels:
            return np.array(rest, float)
        times, values, kind = self.channels[(node, path)]
        if kind == 'CUBICSPLINE':
            keys, ins, outs = values[1::3], values[0::3], values[2::3]
        else:
            keys = values
        if time <= times[0]:
            return keys[0]
        if time >= times[-1]:
            return keys[-1]
        k = min(np.searchsorted(times, time, side='right') - 1, len(times) - 2)
        span = times[k + 1] - times[k]
        f = (time - times[k]) / span
        if kind == 'STEP':
            return keys[k]
        if kind == 'CUBICSPLINE':
            f2, f3 = f * f, f * f * f
            value = ((2 * f3 - 3 * f2 + 1) * keys[k] + (f3 - 2 * f2 + f) * span * outs[k]
                     + (-2 * f3 + 3 * f2) * keys[k + 1] + (f3 - f2) * span * ins[k + 1])
            return value / np.linalg.norm(value) if path == 'rotation' else value
        if path == 'rotation':
            return slerp(keys[k], keys[k + 1], f)
        return keys[k] + f * (keys[k + 1] - keys[k])

    def local(self, index, time):
        node = self.document['nodes'][index]
        if 'matrix' in node:
            return np.array(node['matrix']).reshape(4, 4).T
        matrix = np.eye(4)
        rotation = quaternion_matrix(self.sample(index, 'rotation', time, node.get('rotation', [0, 0, 0, 1])))
        matrix[:3, :3] = rotation * self.sample(index, 'scale', time, node.get('scale', [1, 1, 1]))
        matrix[:3, 3] = self.sample(index, 'translation', time, node.get('translation', [0, 0, 0]))
        return matrix

    def place(self, name, time):
        index = self.names[name]
        matrix = self.local(index, time)
        while index in self.parents:
            index = self.parents[index]
            matrix = self.local(index, time) @ matrix
        return matrix[:3, 3]


def hold(clip, fraction):
    """The share of the clip at which its hold ends, and how far the left hand lies at the fraction from its place
    then."""
    left, right, neck = BONES
    times = [clip.length * k / STEPS for k in range(STEPS + 1)]
    necks = np.array([clip.place(neck, t) for t in times])
    lefts = np.array([clip.place(left, t) for t in times]) - necks
    rights = np.array([clip.place(right, t) for t in times]) - necks
    speeds = np.linalg.norm(np.diff(lefts, axis=0), axis=1) + np.linalg.norm(np.diff(rights, axis=0), axis=1)
    window = [k for k in range(STEPS) if fraction - WINDOW < (k + 1) / STEPS <= fraction]
    if not window:
        return fraction, 0.0
    still = min(window, key=lambda k: speeds[k])
    quiet = speeds[still] + QUIET * speeds.max()
    end = still
    while end + 1 < STEPS and speeds[end + 1] <= quiet and (end + 1) / STEPS < fraction:
        end += 1
    share = min((end + 1) / STEPS, fraction)
    at = lambda s: lefts[int(round(s * STEPS))]
    return share, float(np.linalg.norm(at(fraction) - at(share)))


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('--assets-src', type=pathlib.Path, required=True, help="the converter's masters")
    parser.add_argument('--over', type=float, help="only the clips whose bow's hand has turned by more than this")
    args = parser.parse_args()
    table = fractions(args.assets_src / 'tables' / 'motions.ron')
    clips = {}
    for path in sorted((args.assets_src / 'models').glob('*/*.motion.glb')):
        name = re.sub(r'^\d+-', '', path.name).removesuffix('.motion.glb').upper()
        if SHOT.search(name) and 0 < table.get(name, 0) < 1:
            clips.setdefault(name, path)
    rows = []
    for name, path in sorted(clips.items()):
        clip = Clip(path)
        if not all(bone in clip.names for bone in BONES):
            print(f'{name}: no hands or neck', file=sys.stderr)
            continue
        fraction = table[name]
        share, turned = hold(clip, fraction)
        rows.append((name, fraction, share, turned))
    print(f'{len(rows)} clips')
    print(f"{'clip':34} {'fraction':>8} {'hold end':>8} {'before':>6} {'turned':>6}")
    for name, fraction, share, turned in rows:
        if args.over is None or turned > args.over:
            print(f'{name:34} {fraction:8.3f} {share:8.2f} {fraction - share:6.3f} {turned:6.1f}')


if __name__ == '__main__':
    main()
