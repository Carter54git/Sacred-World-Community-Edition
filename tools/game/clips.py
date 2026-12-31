#!/usr/bin/env python3
"""The creatures' clips checked by their structure, with no frame (#5750, docs/10 §8).

Purpose: every clip of every creature type's model played on the stand and read through its bones' poses, so that a
clip that does not play, a length that parts from its model's, a loop that does not close or an item that slides in
the hand that holds it shows without a person.
It starts opensacred-game hidden (`--hidden --mute`, its own `--settings` and `--log-file`, `--remote` on a free
port), lists the creature types (`stage list`), and for each type and each clip that its model's listing names
(`stage list TYPE`) shows it on the stand (`stage TYPE --clip CLIP`) and reads its poses at FRAMES equal times from
its start to its end (`stage poses --frames N`) once the stand has drawn it. Each clip is checked by four rules:

1. plays: the clip that the listing names plays on the stand;
2. length: its animation's length is the listing's, within LENGTH seconds;
3. loop: a clip of a looping slot (standing, the fight stance, walking, running: LOOPING) ends in the pose it began
   with: each bone no farther from its start than SLACK times its largest step between two poses in a row, nor than
   CLOSE of the model's size, the largest distance between two of its bones at the start, and turned no more than
   SLACK times its largest turn between two poses in a row, nor than TURN degrees, as most converted loops end about
   a step's motion from their start; the converter's outer halves of the sheared bones (`... scale/shear`) are left
   out, whose rotations part as their products with their bones' stay whole (docs/02 §4.5). Where the original's
   `PAK/models*.pak` is available (`--game-dir`), a bone whose original GRN first and last keys jump at the wrap
   (docs/re/motions.md, "A looping clip's wrap") passes while our clip's wrap stays within CLOSE of the model's size
   and TURN degrees of the original's own wrap (#5812);
4. grip: an item held keeps one distance from the bone of what holds it (HOLDERS) over the clip, within GRIP of the
   model's size.

A type whose model and items held are an earlier type's is checked as that one (`same_as`). A failure prints its
type, its clip, its rule and how far it is off, with the line that checks the type again.

Usage:
  uv run python -I tools/game/clips.py --out <scratch>/clips                 # every creature type
  uv run python -I tools/game/clips.py --out <scratch>/clips --types 76,77
  uv run python -I tools/game/clips.py --out <scratch>/clips --no-run        # the poses an earlier call left

Each type's listing and poses go into --out as `<type>.json`, beside the game's log: they are data of the converted
assets and stay local (docs/08 §3). The game is the checkout's release build (`cargo build --release -p
opensacred-game`), or --game; its assets the main checkout's, or --assets.
"""

import argparse
import json
import math
import os
import socket
import struct
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
CHECKOUT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import remote  # noqa: E402
sys.path.insert(0, os.path.join(CHECKOUT, 'tools', 'common'))
from installation import game_dir as default_game_dir  # noqa: E402

# The poses of a clip, from its start to its end.
FRAMES = 17
# The slots of the looping actions: standing 1 to 13, the fight stance 14 to 26, walking 27 to 39 and running 40 to
# 52, and the class 13's own 235 to 238 (docs/re/motions.md, "The slots of the actions").
LOOPING = frozenset(range(1, 53)) | frozenset(range(235, 239))
# The tolerances: of a length in seconds, the least of a loop's end as a share of the model's size and in degrees,
# and of an item's distance from its holder's bone as a share of the model's size.
LENGTH = 1e-3
CLOSE = 0.01
TURN = 2.0
SLACK = 2.0
GRIP = 0.01
# The name's end of the converter's outer half of a sheared bone.
SHEARED = ' scale/shear'
# The bone of what holds an item (`npcs::equipping::bones`): a hand's, the back's.
HOLDERS = {'left': 'Bip01 L Hand', 'right': 'Bip01 R Hand', 'back': 'Bip01 Spine2'}
# The seconds that the stand takes at most to draw a creature, and that the game takes to start.
TIMEOUT = 120
# The refusals of `stage poses` while the stand loads or has not drawn its creature.
NOT_YET = ('no stand stands', 'wait staged')
# Bone renames applied by opensacred-convert (`crates/opensacred-convert/src/gltf.rs`, `bone_name`).
BONE_RENAMES = {
    b'Bip01 L ForeArm': 'Bip01 L Forearm',
    b'Bip01 R ForeArm': 'Bip01 R Forearm',
    b'Weapon_bone01': 'Bone_weapon_01',
    b'Weapon_Bone01': 'Bone_weapon_01',
}
# MDL container descriptor sizes and GRN object section tag (docs/02 §4.1–4.2).
MDL_DESC_SIZE = {0x40: 1194, 0x41: 256}
GRN_OBJECT_SECTION = 0xCA5E0103


def _bone_name(raw):
    return BONE_RENAMES.get(raw) or raw.decode('latin-1')


def _norm_quat(q):
    n = math.hypot(*q)
    return tuple(c / n for c in q) if n > 0.0 else (0.0, 0.0, 0.0, 1.0)


def _mat3_from_quat(q):
    x, y, z, w = _norm_quat(q)
    xx, yy, zz = x * x, y * y, z * z
    xy, xz, yz = x * y, x * z, y * z
    wx, wy, wz = w * x, w * y, w * z
    return (
        (1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy)),
        (2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx)),
        (2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy)),
    )


def _mat3_mul(a, b):
    return tuple(
        tuple(sum(a[r][k] * b[k][c] for k in range(3)) for c in range(3))
        for r in range(3)
    )


def _mat3_vec(a, v):
    return tuple(sum(a[r][k] * v[k] for k in range(3)) for r in range(3))


def _quat_from_mat3(m):
    """Unit quaternion (x, y, z, w) from the orthonormal rotation part of 3x3 matrix `m`
    (matching `glam::Affine3A::to_scale_rotation_translation`)."""
    c0 = (m[0][0], m[1][0], m[2][0])
    c1 = (m[0][1], m[1][1], m[2][1])
    c2 = (m[0][2], m[1][2], m[2][2])
    det = (c0[0] * (c1[1] * c2[2] - c1[2] * c2[1])
           - c0[1] * (c1[0] * c2[2] - c1[2] * c2[0])
           + c0[2] * (c1[0] * c2[1] - c1[1] * c2[0]))
    s0 = math.hypot(*c0) * (-1.0 if det < 0.0 else 1.0)
    s1 = math.hypot(*c1)
    s2 = math.hypot(*c2)
    if s0 == 0.0 or s1 == 0.0 or s2 == 0.0:
        return (0.0, 0.0, 0.0, 1.0)
    r00, r10, r20 = c0[0] / s0, c0[1] / s0, c0[2] / s0
    r01, r11, r21 = c1[0] / s1, c1[1] / s1, c1[2] / s1
    r02, r12, r22 = c2[0] / s2, c2[1] / s2, c2[2] / s2
    trace = r00 + r11 + r22
    if trace > 0.0:
        s = math.sqrt(trace + 1.0) * 2.0
        q = ((r21 - r12) / s, (r02 - r20) / s, (r10 - r01) / s, 0.25 * s)
    elif r00 > r11 and r00 > r22:
        s = math.sqrt(max(0.0, 1.0 + r00 - r11 - r22)) * 2.0
        q = (0.25 * s, (r01 + r10) / s, (r02 + r20) / s, (r21 - r12) / s)
    elif r11 > r22:
        s = math.sqrt(max(0.0, 1.0 + r11 - r00 - r22)) * 2.0
        q = ((r01 + r10) / s, 0.25 * s, (r12 + r21) / s, (r02 - r20) / s)
    else:
        s = math.sqrt(max(0.0, 1.0 + r22 - r00 - r11)) * 2.0
        q = ((r02 + r20) / s, (r12 + r21) / s, 0.25 * s, (r10 - r01) / s)
    return _norm_quat(q)


def _grn_object_nodes(grn):
    """Chunk tree of GRN section 0xCA5E0103: (tags, payloads, children) or None."""
    if len(grn) < 0x60 + 60:
        return None
    sec_off = sec_end = None
    offsets = []
    for k in range(3):
        tag, _, off, _, _ = struct.unpack_from('<5I', grn, 0x60 + 20 * k)
        offsets.append((tag, off))
    for k, (tag, off) in enumerate(offsets):
        if tag == GRN_OBJECT_SECTION:
            sec_off = off
            sec_end = offsets[k + 1][1] if k + 1 < len(offsets) else len(grn)
            break
    if sec_off is None or sec_end <= sec_off + 16:
        return None
    sec = grn[sec_off:sec_end]
    count, = struct.unpack_from('<I', sec, 0)
    if count == 0 or 16 + 12 * count > len(sec):
        return None
    raw_nodes = [struct.unpack_from('<3I', sec, 16 + 12 * i) for i in range(count)]
    tags = [tag & 0xFFFF for tag, _, _ in raw_nodes]
    payloads = [
        sec[raw_nodes[i][1]:(raw_nodes[i + 1][1] if i + 1 < count else len(sec))]
        for i in range(count)
    ]
    children = [[] for _ in range(count)]
    top = []
    # Reconstruct parent-child links from pre-order descendant counts (skip final 0xCA5EFFFF).
    stack = []
    for i in range(count - 1):
        while stack and i > stack[-1][1]:
            stack.pop()
        if stack:
            children[stack[-1][0]].append(i)
        else:
            top.append(i)
        desc = raw_nodes[i][2]
        if desc:
            stack.append((i, i + desc))
    return tags, payloads, children, top


def _grn_skeleton_and_tracks(grn):
    """Parses a GRN's skeleton bones and animation track endpoints:
    (bones, channel_names, tracks) where bones is [(name, parent, (t, q, s))], channel_names maps
    0-based channel -> bone name, and tracks maps bone name -> ((t0, q0, s0), (t1, q1, s1))."""
    parsed = _grn_object_nodes(grn)
    if parsed is None:
        return None
    tags, payloads, children, top = parsed
    by_top = {tags[i]: i for i in top}

    def child(node, wanted):
        for k in children[node]:
            if tags[k] == wanted:
                return k
        return None

    table = payloads[by_top[0x0200]]
    _, size = struct.unpack_from('<II', table)
    strings = table[8:8 + size].split(b'\0')[:-1]

    objects = []
    for o in children[by_top[0x0F03]]:
        props = {}
        f05 = child(o, 0x0F05)
        if f05 is not None:
            for p in children[f05]:
                key, = struct.unpack_from('<I', payloads[p])
                f06 = child(p, 0x0F06)
                if f06 is not None:
                    vals = [struct.unpack_from('<fI', payloads[v]) for v in children[f06]]
                    props[strings[key]] = [strings[s] for _, s in vals]
        objects.append(props)

    ch_obj = []
    for ch in children[by_top[0x0B01]]:
        ref = child(ch, 0x0F04)
        ch_obj.append(struct.unpack_from('<I', payloads[ref])[0] - 1)

    c00 = child(by_top[0x0C01], 0x0C00)
    c08 = child(child(c00, 0x0C07), 0x0C08)
    c02 = child(c08, 0x0C02)
    bone_nodes = children[child(child(by_top[0x0507], 0x0505), 0x0508)]
    order = struct.unpack(f'<{len(bone_nodes)}I', payloads[c02])
    bones = []
    channel_names = {}
    for i, (bnode, ch_1) in enumerate(zip(bone_nodes, order)):
        raw_name = objects[ch_obj[ch_1 - 1]][b'__ObjectName'][0]
        name = _bone_name(raw_name)
        channel_names[ch_1 - 1] = name
        parent, = struct.unpack_from('<I', payloads[bnode], 0)
        floats = struct.unpack_from('<16f', payloads[bnode], 4)
        t = floats[0:3]
        q = floats[3:7]
        s = (floats[7:10], floats[10:13], floats[13:16])
        bones.append((name, parent, (t, q, s)))

    tracks = {}
    anim = child(by_top[0x1205], 0x1200)
    if anim is not None:
        c1203 = child(anim, 0x1203)
        for tnode in (children[c1203] if c1203 is not None else ()):
            d = payloads[tnode]
            channel, _, layout = struct.unpack_from('<3I', d)
            name = channel_names.get(channel - 1)
            if name is None or name in tracks:
                continue
            if layout == 1:
                counts = struct.unpack_from('<3I', d, 24)
                o = 52 + 4 * sum(counts)
                ends = []
                for n, width in zip(counts, (3, 4, 9)):
                    first = struct.unpack_from(f'<{width}f', d, o) if n else None
                    last = struct.unpack_from(f'<{width}f', d, o + 4 * width * (n - 1)) if n else None
                    o += 4 * width * n
                    ends.append((first, last))
                t0, t1 = ends[0]
                q0, q1 = ends[1]
                s0 = (ends[2][0][0:3], ends[2][0][3:6], ends[2][0][6:9]) if ends[2][0] else None
                s1 = (ends[2][1][0:3], ends[2][1][3:6], ends[2][1][6:9]) if ends[2][1] else None
            else:
                n = (len(d) - 12) // 68
                if n <= 0:
                    continue
                f0 = struct.unpack_from('<17f', d, 12)
                f1 = struct.unpack_from('<17f', d, 12 + 68 * (n - 1))
                t0, q0, s0 = f0[1:4], f0[4:8], (f0[8:11], f0[11:14], f0[14:17])
                t1, q1, s1 = f1[1:4], f1[4:8], (f1[8:11], f1[11:14], f1[14:17])
            tracks[name] = ((t0, q0, s0), (t1, q1, s1))
    return bones, tracks


def _compose_pose(bones, tracks, end_index):
    """Composes world (position, rotation_quat) per bone at `end_index` (0=start, 1=end)."""
    worlds = []
    posed = {}
    for i, (name, parent, bind) in enumerate(bones):
        track = tracks.get(name)
        key = track[end_index] if track else (None, None, None)
        t = key[0] if key[0] is not None else bind[0]
        q = key[1] if key[1] is not None else bind[1]
        s = key[2] if key[2] is not None else bind[2]
        local_a = _mat3_mul(_mat3_from_quat(q), s)
        if i == 0:
            world_a, world_t = local_a, t
        else:
            pa, pt = worlds[parent]
            world_a = _mat3_mul(pa, local_a)
            rt = _mat3_vec(pa, t)
            world_t = (pt[0] + rt[0], pt[1] + rt[1], pt[2] + rt[2])
        worlds.append((world_a, world_t))
        posed[name] = (world_t, _quat_from_mat3(world_a))
    return posed


def _bbox_diag(points):
    if not points:
        return 0.0
    lows = [min(point[axis] for point in points) for axis in range(3)]
    highs = [max(point[axis] for point in points) for axis in range(3)]
    return distance(lows, highs)


class OriginalWraps:
    """Lazy reader of original GRN bone wraps from `PAK/models.pak` and `PAK/models03.pak` (#5812)."""

    def __init__(self, game_dir):
        self.game_dir = game_dir
        self._paks = {}
        self._skeletons = {}
        self._clips = {}

    def _load_pak(self, pak_name):
        if pak_name not in self._paks:
            path = os.path.join(self.game_dir, 'PAK', f'{pak_name}.pak')
            if not os.path.isfile(path):
                self._paks[pak_name] = None
                return None
            with open(path, 'rb') as file:
                data = file.read()
            count, n_models, _n_motions = struct.unpack_from('<3I', data, 4)
            entries = [struct.unpack_from('<3I', data, 0x100 + 12 * i) for i in range(count)]
            self._paks[pak_name] = (data, n_models, entries)
        return self._paks[pak_name]

    def _record(self, pak_name, index):
        pak = self._load_pak(pak_name)
        if pak is None:
            return None
        data, _n_models, entries = pak
        if not (0 <= index < len(entries)):
            return None
        kind, off, _size = entries[index]
        desc_size = MDL_DESC_SIZE.get(kind, 0)
        desc = data[off:off + desc_size]
        if len(desc) < 0x2C:
            return None
        name = desc[:32].split(b'\0')[0]
        if len(name) == 32 and desc[0x20] != 0 and desc[0x21] == 0:
            name = name + desc[0x20:0x24].split(b'\0')[0]
        data_off, data_size = struct.unpack_from('<II', desc, 0x24)
        return name.decode('latin-1'), desc, data[data_off:data_off + data_size]

    def wraps(self, model_path, clip_name, first_pose):
        """Per-bone `(move, turn_deg)` of the original GRN's first vs last key for `clip_name` on
        `model_path` (e.g. `models/models/0010-rabbit.glb`), scaled to `first_pose`'s units; None
        if the model or clip cannot be located in `game_dir`."""
        parts = model_path.replace('\\', '/').split('/')
        if len(parts) < 3 or parts[0] != 'models':
            return None
        pak_name = parts[1]
        prefix = parts[2].split('-', 1)[0]
        if not prefix.isdigit():
            return None
        model_index = int(prefix)
        cache_key = (pak_name, model_index, clip_name.upper())
        if cache_key not in self._clips:
            self._clips[cache_key] = self._compute_clip(pak_name, model_index, clip_name)
        raw = self._clips[cache_key]
        if raw is None:
            return None
        start_pose, raw_wraps = raw
        present = [bone['name'] for bone in first_pose['bones'] if bone['name'] in start_pose]
        our_diag = _bbox_diag([bone['translation'] for bone in first_pose['bones'] if bone['name'] in start_pose])
        orig_diag = _bbox_diag([start_pose[name][0] for name in present])
        ratio = (our_diag / orig_diag) if orig_diag > 0.0 and our_diag > 0.0 else 1.0
        return {name: (move * ratio, deg) for name, (move, deg) in raw_wraps.items()}

    def _compute_clip(self, pak_name, model_index, clip_name):
        pak = self._load_pak(pak_name)
        if pak is None:
            return None
        _data, n_models, _entries = pak
        if (pak_name, model_index) not in self._skeletons:
            rec = self._record(pak_name, model_index)
            if rec is None:
                self._skeletons[pak_name, model_index] = None
            else:
                model_name, desc, grn = rec
                parsed = _grn_skeleton_and_tracks(grn) if grn else None
                refs = struct.unpack_from('<256I', desc, 0x70)
                self._skeletons[pak_name, model_index] = (model_name, parsed, refs)
        cached = self._skeletons[pak_name, model_index]
        if cached is None or cached[1] is None:
            return None
        model_name, (bones, own_tracks), refs = cached
        wanted = clip_name.upper()
        tracks = None
        seen_ordinals = set()
        for ordinal in refs:
            if ordinal == 0 or ordinal in seen_ordinals:
                continue
            seen_ordinals.add(ordinal)
            motion = self._record(pak_name, n_models + ordinal)
            if motion is None:
                continue
            mname, _mdesc, mgrn = motion
            if os.path.splitext(mname)[0].upper() == wanted:
                parsed = _grn_skeleton_and_tracks(mgrn) if mgrn else None
                if parsed is not None:
                    tracks = parsed[1]
                break
        if tracks is None and os.path.splitext(model_name)[0].upper() == wanted:
            tracks = own_tracks
        if tracks is None:
            return None
        start_pose = _compose_pose(bones, tracks, 0)
        end_pose = _compose_pose(bones, tracks, 1)
        raw_wraps = {
            name: (distance(end_pose[name][0], start_pose[name][0]),
                   turn(end_pose[name][1], start_pose[name][1]))
            for name in start_pose
        }
        return start_pose, raw_wraps


def free_port():
    """A port of 127.0.0.1 that nothing listens on now."""
    with socket.socket() as probe:
        probe.bind(('127.0.0.1', 0))
        return probe.getsockname()[1]


def again(creature):
    """The line that checks one type again."""
    return f'uv run python -I tools/game/clips.py --out <out> --types {creature}'


def distance(a, b):
    return math.dist(a, b)


def turn(a, b):
    """The angle in degrees between two rotations, quaternions of `x`, `y`, `z`, `w`."""
    dot = abs(sum(x * y for x, y in zip(a, b))) / (math.hypot(*a) * math.hypot(*b) or 1.0)
    return math.degrees(2 * math.acos(min(1.0, dot)))


def size(pose):
    """The model's size at a pose: the largest distance between two of its bones, at least 1."""
    points = [bone['translation'] for bone in pose['bones']]
    lows = [min(point[axis] for point in points) for axis in range(3)] if points else [0, 0, 0]
    highs = [max(point[axis] for point in points) for axis in range(3)] if points else [0, 0, 0]
    return max(1.0, distance(lows, highs))


def looping(slots):
    """Whether a clip of these slots loops: one of them a looping action's (LOOPING)."""
    return any(slot in LOOPING for slot in slots)


def unclosed(poses, scale, original=None):
    """What of a looping clip's poses `poses` does not close, of a model of the size `scale`: the bone that ends
    farthest beyond SLACK times its largest step between two poses in a row and CLOSE of the size, and the one turned
    farthest beyond SLACK times its largest turn and TURN degrees. When `original` maps a bone name to its original
    GRN's `(move, turn_deg)` wrap (#5812), that bone passes while its wrap stays within `CLOSE * scale` and `TURN` of
    the original's own wrap."""
    tracks = {}
    for pose in poses:
        for bone in pose['bones']:
            tracks.setdefault(bone['name'], []).append((bone['translation'], bone['rotation']))
    moved = turned = None
    for name, track in tracks.items():
        if name.endswith(SHEARED) or len(track) != len(poses):
            continue
        orig_move, orig_turn = original.get(name, (0.0, 0.0)) if original else (0.0, 0.0)
        pairs = list(zip(track, track[1:]))
        step = max(distance(a[0], b[0]) for a, b in pairs)
        wrap = distance(track[-1][0], track[0][0])
        over = wrap - max(SLACK * step, CLOSE * scale, orig_move + CLOSE * scale if orig_move > 0.0 else 0.0)
        if over > 0 and (moved is None or over > moved[0]):
            moved = (over, name, wrap, step)
        step = max(turn(a[1], b[1]) for a, b in pairs)
        wrap = turn(track[-1][1], track[0][1])
        over = wrap - max(SLACK * step, TURN, orig_turn + TURN if orig_turn > 0.0 else 0.0)
        if over > 0 and (turned is None or over > turned[0]):
            turned = (over, name, wrap, step)
    found = []
    if moved:
        _, name, wrap, step = moved
        found.append(f'{name} ends {wrap:.2f} units from its start, {wrap / scale:.1%} of the model, its largest step '
                     f'{step:.2f}')
    if turned:
        _, name, wrap, step = turned
        found.append(f'{name} ends turned {wrap:.1f} degrees from its start, its largest step {step:.1f}')
    return found


def check(listed, poses, original=None):
    """The failures of a clip `listed` (an entry of `stage list TYPE`'s clips) by its poses `poses` (`stage poses`'s
    JSON, None where the clip plays nothing): a list of (rule, what is off). When `original` is given, it is a mapping
    or callable returning the original GRN's per-bone `(move, turn_deg)` wraps for this clip (#5812)."""
    if poses is None or not poses.get('poses'):
        return [('plays', 'the stand shows nothing for it')]
    failures = []
    if abs(poses['length'] - listed['length']) > LENGTH:
        failures.append(('length', f"{poses['length']:.4f} s, its listing's {listed['length']:.4f} s"))
    first = poses['poses'][0]
    scale = size(first)
    if looping(listed['slots']) and len(poses['poses']) > 2:
        loop_failures = unclosed(poses['poses'], scale)
        if loop_failures and original is not None:
            wraps = original(first) if callable(original) else original
            if wraps is not None:
                loop_failures = unclosed(poses['poses'], scale, wraps)
        failures.extend(('loop', what) for what in loop_failures)
    for index, held in enumerate(first['held']):
        holder = HOLDERS.get(held['on'])
        spans = []
        for pose in poses['poses']:
            bones = {bone['name']: bone for bone in pose['bones']}
            if holder not in bones or index >= len(pose['held']):
                break
            spans.append(distance(pose['held'][index]['translation'], bones[holder]['translation']))
        if spans and max(spans) - min(spans) > GRIP * scale:
            failures.append(('grip', f"{held['item']} on its {held['on']} ({held['bone']}) {min(spans):.2f} to "
                                     f"{max(spans):.2f} units from {holder}"))
    return failures


def exec_json(port, line):
    """A command's JSON output."""
    return remote.call(port, 'opensacred/exec', {'line': line, 'format': 'json'})['output']


def staged_poses(port, creature, clip, frames):
    """The poses of `clip` of `creature` shown on the stand, None where it shows nothing."""
    exec_json(port, f'stage {creature} --clip "{clip}"')
    start = time.monotonic()
    while True:
        try:
            return exec_json(port, f'stage poses --frames {frames}')
        except RuntimeError as error:
            if not any(refusal in str(error) for refusal in NOT_YET):
                return None
            if time.monotonic() - start > TIMEOUT:
                raise TimeoutError(f'the stand drew no creature {creature} playing {clip} in {TIMEOUT} s') from error
        time.sleep(0.02)


def run(game, assets, out, types, frames, coverage=None):
    """Starts the game, writes each type's listing and poses into `out`, and quits."""
    os.makedirs(out, exist_ok=True)
    port = free_port()
    command = [game, '--hidden', '--mute', '--remote', str(port), '--assets', assets, '--settings',
               os.path.join(out, 'settings.toml'), '--log-file', os.path.join(out, 'game.log'),
               *remote.coverage_args(coverage)]
    process = subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        remote.wait(port, TIMEOUT, lambda state: state.get('state') == 'menu', 'the main menu')
        listed = exec_json(port, 'stage list')['creatures']
        wanted = [entry['creature'] for entry in listed if types is None or entry['creature'] in types]
        models = {entry['creature']: entry['model'] for entry in listed}
        seen = {}
        for count, creature in enumerate(wanted, 1):
            listing = exec_json(port, f'stage list {creature}')
            record = {'listing': listing, 'clips': {}}
            for listed_clip in listing['clips']:
                name = listed_clip['name']
                poses = staged_poses(port, creature, name, frames)
                record['clips'][name] = poses
                if len(record['clips']) == 1 and poses and poses['poses']:
                    key = (models[creature], tuple(held['item'] for held in poses['poses'][0]['held']))
                    if key in seen:
                        record = {'listing': listing, 'same_as': seen[key]}
                        break
                    seen[key] = creature
            with open(os.path.join(out, f'{creature}.json'), 'w', encoding='utf-8', newline='') as file:
                json.dump(record, file)
            print(f'{count}/{len(wanted)} creature {creature}: '
                  + (f"as {record['same_as']}" if 'same_as' in record else f"{len(record['clips'])} clips"),
                  flush=True)
    finally:
        try:
            remote.call(port, 'opensacred/exec', {'line': 'quit'})
        except (ConnectionError, RuntimeError):
            pass
        try:
            process.wait(30)
        except subprocess.TimeoutExpired:
            process.kill()


def read(out, types):
    """The types' records that `run` left under `out`, by their types."""
    records = {}
    for name in sorted(os.listdir(out)):
        stem, extension = os.path.splitext(name)
        if extension != '.json' or not stem.isdigit() or (types is not None and int(stem) not in types):
            continue
        with open(os.path.join(out, name), encoding='utf-8') as file:
            records[int(stem)] = json.load(file)
    return records


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('--out', required=True, help="the directory of the types' poses and the game's log")
    parser.add_argument('--types', help='the creature types to check, by commas; every type by default')
    parser.add_argument('--frames', type=int, default=FRAMES, help=f'the poses of a clip ({FRAMES} by default)')
    exe = 'opensacred-game.exe' if os.name == 'nt' else 'opensacred-game'
    parser.add_argument('--game', default=os.path.join(CHECKOUT, 'target', 'release', exe),
                        help="the game's build: the checkout's release build by default")
    parser.add_argument('--assets', default=os.path.join(CHECKOUT, 'assets') if os.path.isdir(
        os.path.join(CHECKOUT, 'assets')) else os.path.join(CHECKOUT, '..', '..', '..', 'assets'),
                        help="the converted assets: the checkout's, or the main checkout's from a worktree")
    parser.add_argument('--game-dir', default=default_game_dir(),
                        help="the original Sacred installation, to compare open wraps against the original GRNs")
    parser.add_argument('--coverage', help='merge content coverage into this RON file (--coverage FILE)')
    parser.add_argument('--no-run', action='store_true',
                        help="check the poses that an earlier call left under --out, the game not started")
    args = parser.parse_args()
    types = {int(n) for n in args.types.split(',') if n} if args.types else None
    if not args.no_run:
        run(args.game, os.path.abspath(args.assets), args.out, types, args.frames, coverage=args.coverage)
    records = read(args.out, types)
    original = OriginalWraps(args.game_dir) if args.game_dir and os.path.isdir(args.game_dir) else None
    failures, clips, shared = [], 0, 0
    for creature, record in records.items():
        if 'same_as' in record:
            shared += 1
            continue
        model = record['listing'].get('model')
        for listed in record['listing']['clips']:
            clips += 1
            lookup = (lambda first, m=model, n=listed['name']: original.wraps(m, n, first)) if (
                original and model) else None
            for rule, what in check(listed, record['clips'].get(listed['name']), lookup):
                failures.append(f"FAIL {creature} {listed['name']} {rule}: {what}\n  again: {again(creature)}")
                print(failures[-1], flush=True)
    errors, warnings = remote.audit_logs(remote.read_log_file(os.path.join(args.out, 'game.log')))
    for line in remote.format_log_audit([], warnings):
        print(line, flush=True)
    for err in errors:
        failures.append(f'FAIL log: {remote.format_log_record(err)}')
        print(failures[-1], flush=True)
    print(f'\n{len(records)} types, {shared} of them as an earlier one, {clips} clips: {len(failures)} failures')
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
