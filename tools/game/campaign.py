#!/usr/bin/env python3
"""End-to-end campaign, class-prologue, and automated side-quest runner for opensacred-game (#7218, docs/10 §8).

Purpose: drive playable walkthroughs of Ancaria, Underworld, all 8 hero class prologues, and every side quest from
local converted metadata (`assets-src/netscript/`), accumulating `--coverage FILE`, verifying mid-quest `save`/`load`
and `unsaved == []`, auditing `ERROR`/`WARN` log records via `remote.py`, and classifying every quest as `PASS`,
`FAIL` (engine/script defect), or `NEEDS_MANUAL` (complex puzzle/branch requiring human or agent inspection).

Subcommands:
- `inspect`: parse `assets-src/netscript/<tree>` locally and write `<out>/quest-graph.json` without starting the game.
- `main`: drive the Ancaria (quests 1-81) or Underworld (quests 11-56) main campaign chain with mid-campaign
  `save`/`load` checkpoints.
- `prologues`: run all 8 hero classes (or `--classes`) through their starting region and class-specific opening quests
  (`< 41`), verifying class-unique starts, first dialogues, `save`/`load`, and zero `ERROR` logs.
- `side-quests`: parse and drive side quests (`>= 100`) of Ancaria or Underworld (supports `--quests`, `--offset`,
  `--limit`, `--save-load`, and `--resume`), writing `<out>/report.json` and `<out>/summary.txt`.

All outputs (logs, saves, reports, coverage files) belong in `<scratch>` and are never committed (docs/08 §3).
No game texts or dialogue strings are embedded here: quests are addressed solely by numeric IDs and script tokens.

Example:
  uv run python -I tools/game/campaign.py inspect --campaign ancaria --out <scratch>/campaign
  uv run python -I tools/game/campaign.py prologues --out <scratch>/campaign/prologues --coverage <scratch>/cov.ron
  uv run python -I tools/game/campaign.py main --campaign ancaria --out <scratch>/campaign/ancaria --coverage <scratch>/cov.ron
  uv run python -I tools/game/campaign.py side-quests --campaign underworld --limit 25 --out <scratch>/campaign/uw-side

Dependencies: the standard library.
"""
import argparse
import glob
import json
import os
import re
import socket
import subprocess
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
CHECKOUT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import remote  # noqa: E402

CLASSES = (
    'seraphim',
    'gladiator',
    'mage',
    'dark-elf',
    'wood-elf',
    'vampiress',
    'dwarf',
    'daemon',
)

CLASS_TREES = {
    'seraphim': 'type_npc_seraphim',
    'gladiator': 'type_npc_gladiator',
    'mage': 'type_npc_magician',
    'dark-elf': 'type_npc_darkelve',
    'wood-elf': 'type_npc_elve',
    'vampiress': 'type_npc_vampirelady',
    'dwarf': 'type_npc_zwerg',
    'daemon': 'type_npc_daemonin',
}

# Main quest chains per campaign (`< 100`, excluding sentinel quest 99).
ANCARIA_SHARED_MAIN = (41, 42, 43, 44, 45, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 61, 65, 67, 71, 72, 73, 74, 81)
UNDERWORLD_MAIN = (
    11, 12, 13, 14, 15,
    21, 22, 23, 24, 25, 26,
    31, 32, 33, 34, 35, 36, 37,
    41, 42, 43,
    51, 52, 53, 54, 55, 56,
)

# Regexes matching converted Luau quest files and `index.ron`.
FN_HEADER = re.compile(r'^\s*F\["([^"]+)"\]\s*=\s*function\s*\(\)', re.M)
CALL_START_RE = re.compile(r'\b([a-z][a-z0-9_]*)\s*\{')
PAIR_COORDS = re.compile(r'_(?:04|0C|0D|20)\s*=\s*\{\s*(-?\d+)\s*,\s*(-?\d+)(?:\s*,\s*(-?\d+))?\s*\}')
NAMED_PLACE = re.compile(r'_(?:04|0C|0D)\s*=\s*"([^"]+)"')
TAG_01_STR = re.compile(r'_01\s*=\s*"([^"]+)"')
TAG_01_PAIR = re.compile(r'_01\s*=\s*\{\s*"[^"]*"\s*,\s*"([^"]+)"\s*\}')
TAG_NUM = re.compile(r'_([0-9A-F]{2})\s*=\s*(-?\d+)')
INDEX_PLACE = re.compile(r'"([^"]+)"\s*:\s*\[\s*(-?\d+)\s*,\s*(-?\d+)(?:\s*,\s*-?\d+)*\s*,?\s*\]')
INDEX_LEAD = re.compile(r'"([^"]+)"\s*:\s*Cell\(\s*(-?\d+)\s*,\s*(-?\d+)(?:\s*,\s*-?\d+)*\s*,?\s*\)')
INDEX_TRIGGER_PATCH = re.compile(r'\(\s*"([^"]+)"\s*,\s*\(\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*\)\s*\)')
INDEX_QUEST_NAME = re.compile(r'"([^"]+)"\s*:\s*(\d+)')

PASS = 'PASS'
FAIL = 'FAIL'
NEEDS_MANUAL = 'NEEDS_MANUAL'


@dataclass
class QuestMeta:
    """Static metadata parsed from `assets-src/netscript/<tree>/quests/<id>.luau` and `index.ron`."""

    quest_id: int
    tree: str
    is_main: bool
    sections: list[str] = field(default_factory=list)
    functions: list[str] = field(default_factory=list)
    dialogs: list[str] = field(default_factory=list)
    archetypes: list[str] = field(default_factory=list)
    cells: list[list[int]] = field(default_factory=list)
    npcs: list[str] = field(default_factory=list)
    items: list[int] = field(default_factory=list)
    depends_on: list[int] = field(default_factory=list)
    triggers_quests: list[int] = field(default_factory=list)
    button_outcomes: dict[str, list[dict]] = field(default_factory=dict)
    has_lose: bool = False

    def to_dict(self):
        return {
            'quest_id': self.quest_id,
            'tree': self.tree,
            'is_main': self.is_main,
            'sections': self.sections,
            'functions': self.functions,
            'dialogs': self.dialogs,
            'archetypes': self.archetypes,
            'cells': self.cells,
            'npcs': self.npcs,
            'items': self.items,
            'depends_on': self.depends_on,
            'triggers_quests': self.triggers_quests,
            'has_lose': self.has_lose,
        }


def default_game():
    exe = 'opensacred-game.exe' if os.name == 'nt' else 'opensacred-game'
    for candidate in (
        os.path.join(CHECKOUT, 'target', 'release', exe),
        os.path.join(CHECKOUT, 'target', 'debug', exe),
    ):
        if os.path.exists(candidate):
            return candidate
    return os.path.join(CHECKOUT, 'target', 'release', exe)


def default_assets_src():
    for root in (CHECKOUT, os.path.dirname(os.path.dirname(CHECKOUT))):
        candidate = os.path.join(root, 'assets-src')
        if os.path.isdir(candidate):
            return candidate
    return os.path.join(CHECKOUT, 'assets-src')


def default_assets():
    for root in (CHECKOUT, os.path.dirname(os.path.dirname(CHECKOUT))):
        candidate = os.path.join(root, 'assets')
        if os.path.isdir(candidate):
            return candidate
    return os.path.join(CHECKOUT, 'assets')


def tree_for(campaign, hero_class='seraphim'):
    base = CLASS_TREES[hero_class]
    return f'addon-{base}' if campaign == 'underworld' else base


def parse_index_ron(path):
    """Extracts `places`, `trigger_patches`, and `quest_names` from a tree's `index.ron`."""
    text = Path(path).read_text(encoding='utf-8')
    places = {}
    trigger_patches = {}
    quest_names = {}

    def section_slice(key):
        m = re.search(rf'\b{key}\s*:\s*([\{{\[])', text)
        if not m:
            return ''
        start = m.start(1)
        open_ch = m.group(1)
        close_ch = '}' if open_ch == '{' else ']'
        depth = 0
        in_str = False
        esc = False
        for i in range(start, len(text)):
            ch = text[i]
            if in_str:
                if esc:
                    esc = False
                elif ch == '\\':
                    esc = True
                elif ch == '"':
                    in_str = False
                continue
            if ch == '"':
                in_str = True
            elif ch == open_ch:
                depth += 1
            elif ch == close_ch:
                depth -= 1
                if depth == 0:
                    return text[start:i + 1]
        return text[start:]

    for m in INDEX_LEAD.finditer(section_slice('leads')):
        places[m.group(1).lower()] = [int(m.group(2)), int(m.group(3))]
    for m in INDEX_PLACE.finditer(section_slice('places')):
        places[m.group(1).lower()] = [int(m.group(2)), int(m.group(3))]
    for m in INDEX_TRIGGER_PATCH.finditer(section_slice('trigger_patches')):
        trigger_patches[m.group(1).lower()] = [int(m.group(2)), int(m.group(3))]
    for m in INDEX_QUEST_NAME.finditer(section_slice('quest_names')):
        quest_names[m.group(1).lower()] = int(m.group(2))
    return {'places': places, 'trigger_patches': trigger_patches, 'quest_names': quest_names}


def iter_luau_calls(body):
    """Yields `(call_name, inner_args)` handling nested `{ ... }` tables inside Luau call arguments."""
    pos = 0
    n = len(body)
    while pos < n:
        m = CALL_START_RE.search(body, pos)
        if not m:
            break
        name = m.group(1)
        start = m.end()
        depth = 1
        in_str = False
        esc = False
        i = start
        while i < n and depth > 0:
            ch = body[i]
            if in_str:
                if esc:
                    esc = False
                elif ch == '\\':
                    esc = True
                elif ch == '"':
                    in_str = False
            elif ch == '"':
                in_str = True
            elif ch == '{':
                depth += 1
            elif ch == '}':
                depth -= 1
            i += 1
        yield name, body[start:i - 1]
        pos = i


def split_luau_functions(source):
    """Splits a converted Luau file into `(fn_name, body_text)` pairs."""
    matches = list(FN_HEADER.finditer(source))
    out = []
    for i, m in enumerate(matches):
        start = m.end()
        end = matches[i + 1].start() if i + 1 < len(matches) else len(source)
        out.append((m.group(1), source[start:end]))
    return out


def parse_quest_file(path, quest_id, tree, index_data):
    """Parses one converted `quests/<id>.luau` into a [`QuestMeta`]."""
    source = Path(path).read_text(encoding='utf-8')
    places = index_data.get('places', {})
    trigger_patches = index_data.get('trigger_patches', {})
    meta = QuestMeta(quest_id=quest_id, tree=tree, is_main=(0 < quest_id < 100 and quest_id != 99))

    seen_cells = set()
    seen_npcs = set()
    seen_items = set()
    seen_deps = set()
    seen_trigs = set()
    archetypes = set()

    def add_cell(x, y):
        if x == 0 and y == 0:
            return
        key = (int(x), int(y))
        if key not in seen_cells:
            seen_cells.add(key)
            meta.cells.append([key[0], key[1]])

    for fn_name, body in split_luau_functions(source):
        meta.functions.append(fn_name)
        low = fn_name.lower()
        for prefix in ('qis_trigger', 'qis_onsetup', 'qis_onenter', 'qis_onexit', 'qis_onlose', 'selftriggerquest'):
            if low.startswith(prefix):
                meta.sections.append(fn_name)
        if low.startswith('qis_onlose'):
            meta.has_lose = True
        if low.startswith('dialog:'):
            meta.dialogs.append(fn_name)
            archetypes.add('talk')
            dlg_key = low.split(':', 1)[1]
            if dlg_key in places:
                add_cell(*places[dlg_key])

        buttons = []
        for call, args in iter_luau_calls(body):
            if call in ('quest_compass_pos', 'def_pos', 'create_npc', 'create_obj', 'trigger_patch',
                        'set_base_trigger', 'teleport', 'npc_goto'):
                for pm in PAIR_COORDS.finditer(args):
                    add_cell(int(pm.group(1)), int(pm.group(2)))
                for nm in NAMED_PLACE.finditer(args):
                    place = nm.group(1).lower()
                    if place in places:
                        add_cell(*places[place])
                    elif place in trigger_patches:
                        add_cell(*trigger_patches[place])

            if call in ('create_npc', 'set_npc_state', 'quest_compass_obj', 'kill_npc', 'escort', 'set_on_kill'):
                m01 = TAG_01_STR.search(args)
                if m01:
                    npc = m01.group(1).lower()
                    if npc not in seen_npcs:
                        seen_npcs.add(npc)
                        meta.npcs.append(npc)

            if call in ('kill_npc', 'set_on_kill'):
                archetypes.add('kill')
            elif call in ('set_on_collect', 'set_drop', 'create_obj'):
                archetypes.add('collect')
                for tm in TAG_NUM.finditer(args):
                    if tm.group(1) in ('05', '15', '16', '3A'):
                        val = int(tm.group(2))
                        if val > 0 and val not in seen_items:
                            seen_items.add(val)
                            meta.items.append(val)
            elif call in ('escort', 'rescue_mission'):
                archetypes.add('escort')
            elif call == 'make_hiding_place':
                archetypes.add('stash')
            elif call in ('set_base_trigger', 'trigger_patch'):
                archetypes.add('trigger')
            elif call == 'set_timer':
                archetypes.add('timer')
            elif call == 'set_button':
                archetypes.add('choice')
                mp = TAG_01_PAIR.search(args)
                m01 = TAG_01_STR.search(args)
                target_fn = mp.group(1) if mp else (m01.group(1) if m01 else '')
                buttons.append({'target': target_fn})
            elif call in ('set_up_quest', 'trigger_quest', 'exit_quest', 'lose_quest'):
                for tm in TAG_NUM.finditer(args):
                    val = int(tm.group(2))
                    if val > 0 and val != quest_id:
                        if call in ('set_up_quest', 'trigger_quest') and val not in seen_trigs:
                            seen_trigs.add(val)
                            meta.triggers_quests.append(val)
            elif call == 'test':
                for tm in TAG_NUM.finditer(args):
                    tag, val = tm.group(1), int(tm.group(2))
                    if tag in ('60', '61', '62', '63') and val > 0 and val != quest_id and val not in seen_deps:
                        seen_deps.add(val)
                        meta.depends_on.append(val)
                    elif tag in ('2D', '2E', '2F'):
                        archetypes.add('gold')
                    elif tag == '3A' and val > 0:
                        archetypes.add('collect')
                        if val not in seen_items:
                            seen_items.add(val)
                            meta.items.append(val)

        if buttons:
            meta.button_outcomes[fn_name.lower()] = buttons

    if meta.triggers_quests or meta.depends_on:
        archetypes.add('chain')
    if not archetypes:
        archetypes.add('script')
    meta.archetypes = sorted(archetypes)
    return meta


def parse_tree(assets_src, tree):
    """Parses all quest files and `index.ron` for `tree` under `assets_src/netscript/`."""
    tree_dir = os.path.join(assets_src, 'netscript', tree)
    index_path = os.path.join(tree_dir, 'index.ron')
    if not os.path.exists(index_path):
        raise FileNotFoundError(f'missing script index: {index_path}')
    index_data = parse_index_ron(index_path)
    qdir = os.path.join(tree_dir, 'quests')
    quests = {}
    for qfile in sorted(glob.glob(os.path.join(qdir, '*.luau'))):
        stem = os.path.splitext(os.path.basename(qfile))[0]
        if not stem.isdigit():
            continue
        qid = int(stem)
        quests[qid] = parse_quest_file(qfile, qid, tree, index_data)
    return index_data, quests


def choose_button(buttons, meta=None):
    """Chooses the 1-based button index most likely to accept/advance a quest without losing it."""
    if not buttons:
        return None
    lose_tokens = ('lose', 'loose', 'cancel', 'abort', 'decline', 'ablehn', 'nein', 'bye', 'verlass')
    accept_tokens = ('accept', 'annehm', 'mitnehm', 'extquest', 'exit', 'ok', 'yes', 'ja', 'start', 'auftrag', 'win', 'sieg', 'reward', 'done', 'belohn')
    scored = []
    for idx, btn in enumerate(buttons, start=1):
        fn = (btn.get('function') or '').lower()
        score = 0
        if any(tok in fn for tok in accept_tokens):
            score += 10
        if any(tok in fn for tok in lose_tokens):
            score -= 10
        if meta and fn in (f.lower() for f in meta.functions):
            score += 2
        scored.append((score, -idx, idx))
    scored.sort(reverse=True)
    return scored[0][2]


def free_port():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(('127.0.0.1', 0))
        return s.getsockname()[1]


class GameSession:
    """Managed hidden `opensacred-game --remote` instance or connection to an existing `--port`."""

    def __init__(self, port=None, game=None, assets=None, out_dir=None, coverage=None, seed=7218):
        self.external = port is not None
        self.port = port or free_port()
        self.game = game or default_game()
        self.assets = assets or default_assets()
        self.out_dir = out_dir
        self.coverage = coverage
        self.seed = seed
        self.proc = None
        self.log_file = os.path.join(out_dir, 'game.log') if out_dir else None
        self.log_cursor = 0

    def __enter__(self):
        if not self.external:
            if not os.path.exists(self.game):
                raise FileNotFoundError(f'opensacred-game binary not found: {self.game}')
            os.makedirs(self.out_dir, exist_ok=True)
            settings = os.path.join(self.out_dir, 'settings.toml')
            cmd = [
                self.game,
                '--assets', self.assets,
                '--remote', str(self.port),
                '--hidden',
                '--mute',
                '--seed', str(self.seed),
                '--settings', settings,
                '--log-file', self.log_file,
            ]
            if self.coverage:
                cmd += remote.coverage_args(self.coverage)
            self.proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            self.wait_state('menu', timeout=120)
        elif self.coverage:
            remote.start_live_coverage(self.port, self.coverage)
        return self

    def __exit__(self, exc_type, exc, tb):
        if self.external:
            if self.coverage:
                try:
                    remote.flush_live_coverage(self.port, self.coverage)
                except Exception:
                    pass
            return
        try:
            self.exec('quit')
        except Exception:
            pass
        if self.proc is not None:
            try:
                self.proc.wait(timeout=30)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=10)

    def call(self, method, params=None):
        return remote.call(self.port, method, params)

    def state(self):
        return self.call('opensacred/state')

    def exec(self, line, fmt='text'):
        res = self.call('opensacred/exec', {'line': line, 'format': fmt})
        return res.get('output') if isinstance(res, dict) else res

    def exec_json(self, line):
        return self.exec(line, fmt='json')

    def exec_batch(self, lines, fmt='text', stop_on_error=True):
        return self.call(
            'opensacred/exec-batch',
            {'lines': list(lines), 'format': fmt, 'stop_on_error': stop_on_error},
        )

    def wait_state(self, want, timeout=120):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            try:
                st = self.state()
                if st.get('state') == want:
                    return st
            except Exception:
                pass
            time.sleep(0.25)
        raise TimeoutError(f'timed out waiting for state {want!r}')

    def wait_ready(self, timeout=120):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            try:
                st = self.state()
                if st.get('ready'):
                    return st
            except Exception:
                pass
            time.sleep(0.25)
        raise TimeoutError('timed out waiting for ready')

    def drain_new_errors(self):
        """Returns any new `ERROR` log records from `opensacred/logs` since the last check."""
        try:
            res = self.call('opensacred/logs', {'after': self.log_cursor})
        except Exception:
            return []
        records = res if isinstance(res, list) else (res.get('records', []) if isinstance(res, dict) else [])
        if records:
            self.log_cursor = max(r.get('sequence', self.log_cursor) for r in records) + 1
        return [
            r for r in records
            if r.get('level') == 'ERROR' and r.get('target') != 'opensacred_game::command'
        ]


def quest_snapshot(session, quest_id):
    """Returns the JSON entry for `quest_id` from `quests`, or None."""
    data = session.exec_json('quests')
    for q in data.get('quests', []):
        if q.get('quest') == quest_id:
            return q, data.get('timers', [])
    return None, data.get('timers', [])


def check_save_load_checkpoint(session, name, quest_id):
    """Saves, verifies `unsaved == []`, loads, and confirms `quest_id` flags match."""
    before_q, _ = quest_snapshot(session, quest_id)
    unsaved = session.exec_json('unsaved 30')
    raw_creatures = unsaved.get('creatures', []) if isinstance(unsaved, dict) else []
    leaked = [c for c in raw_creatures if c.get('components')]
    session.exec(f'save {name}')
    time.sleep(0.4)
    session.exec(f'load {name}')
    session.wait_ready(timeout=120)
    after_q, _ = quest_snapshot(session, quest_id)
    errors = []
    if leaked:
        errors.append(f'unsaved creatures at checkpoint: {len(leaked)}')
    if before_q and after_q and before_q.get('flags') != after_q.get('flags'):
        errors.append(f'quest {quest_id} flags changed across save/load: {before_q.get("flags")} -> {after_q.get("flags")}')
    return errors


def drive_quest(session, meta, max_steps=12, save_load=False, allow_setup=True):
    """Drives one quest using live compass targets + parsed metadata; returns a structured result dict."""
    qid = meta.quest_id
    actions = []
    checkpoint_done = False

    def result(status, reason):
        log_errs = session.drain_new_errors()
        if log_errs:
            status = FAIL
            reason = f'ERROR log(s): {log_errs[0].get("target")}: {log_errs[0].get("message")}'
        snap, _ = quest_snapshot(session, qid)
        return {
            'quest_id': qid,
            'status': status,
            'reason': reason,
            'archetypes': meta.archetypes,
            'actions': actions,
            'final': snap,
            'errors': log_errs,
        }

    try:
        session.drain_new_errors()
        snap, timers = quest_snapshot(session, qid)
        if snap is None:
            return result(FAIL, f'quest {qid} absent from active script tree')

        if snap.get('lost'):
            return result(FAIL, 'quest already lost')
        if snap.get('won') or snap.get('done'):
            return result(PASS, 'already completed')

        # Ensure the quest is set up when driving an isolated quest.
        if not snap.get('set_up') and allow_setup:
            session.exec_json(f'quest set-up {qid}')
            actions.append(f'quest set-up {qid}')
            snap, timers = quest_snapshot(session, qid)

        visited_cells = set()
        talked_ids = set()
        for step in range(max_steps):
            snap, timers = quest_snapshot(session, qid)
            if snap and snap.get('lost'):
                return result(FAIL, 'quest ended lost')
            if snap and (snap.get('won') or snap.get('done')):
                return result(PASS, f'completed in {step} steps')

            # 1. Resolve open dialogue window if present.
            try:
                ans = session.exec_json('answer')
            except Exception:
                ans = None
            if isinstance(ans, dict) and ans.get('buttons'):
                btn = choose_button(ans['buttons'], meta)
                if btn is not None:
                    session.exec_json(f'answer {btn}')
                    actions.append(f'answer {btn}')
                    time.sleep(0.2)
                    continue

            # Optional mid-quest save/load verification once quest is active.
            if save_load and not checkpoint_done and snap and snap.get('active'):
                ckpt_errs = check_save_load_checkpoint(session, f'q-{qid}-mid', qid)
                checkpoint_done = True
                actions.append(f'save/load q-{qid}-mid')
                if ckpt_errs:
                    return result(FAIL, '; '.join(ckpt_errs))

            # 2. Gather target cell from live compass first, then static metadata.
            st = session.state()
            target_cell = None
            compass_raw = st.get('compass')
            if isinstance(compass_raw, dict):
                compass_entries = [v for v in compass_raw.values() if isinstance(v, dict)]
            elif isinstance(compass_raw, list):
                compass_entries = [v for v in compass_raw if isinstance(v, dict)]
            else:
                compass_entries = []
            for entry in compass_entries:
                if entry.get('quest') == qid and entry.get('cell'):
                    c = tuple(entry['cell'][:2])
                    if c != (0, 0):
                        target_cell = c
                        break
            if target_cell is None:
                for c in meta.cells:
                    t = (c[0], c[1])
                    if t not in visited_cells:
                        target_cell = t
                        break

            if target_cell is not None and target_cell not in visited_cells:
                visited_cells.add(target_cell)
                session.exec(f'cell {target_cell[0]},{target_cell[1]}')
                session.wait_ready(timeout=120)
                actions.append(f'cell {target_cell[0]},{target_cell[1]}')

            # 3. Inspect nearby creatures: talk to dialogue NPCs or clear hostiles.
            near = session.exec_json('creatures 25')
            creatures = near.get('creatures', []) if isinstance(near, dict) else []
            talked = False
            for c in creatures:
                if c.get('dialogue') and not c.get('hostile'):
                    cid = c.get('id')
                    if cid and cid not in talked_ids:
                        talked_ids.add(cid)
                        try:
                            session.exec(f'talk {cid}')
                            actions.append(f'talk {cid}')
                            time.sleep(0.6)
                            talked = True
                            break
                        except Exception:
                            pass
            if talked:
                continue

            hostiles = [c for c in creatures if c.get('hostile') and (c.get('health') or [0])[0] > 0]
            if hostiles and ('kill' in meta.archetypes or 'escort' in meta.archetypes or 'collect' in meta.archetypes):
                session.exec_batch(['god on', 'kill 25'], stop_on_error=False)
                actions.append('kill 25')
                time.sleep(0.3)
                continue

            # 4. Trigger step if quest has a trigger archetype or base trigger.
            if 'trigger' in meta.archetypes and target_cell is not None:
                session.exec('go +1,+0')
                actions.append('go +1,+0')
                time.sleep(0.3)

            # 5. Advance game clock if quest registered an active timer.
            if timers:
                due = min((t.get('due_minutes', 0) for t in timers if isinstance(t, dict)), default=0)
                clock = st.get('clock')
                if 0 < due <= 120 and isinstance(clock, list) and clock and ':' in str(clock[0]):
                    hh, mm = (int(x) for x in str(clock[0]).split(':', 1))
                    total = (hh * 60 + mm + int(due) + 1) % (24 * 60)
                    session.exec(f'time {total // 60:02d}:{total % 60:02d}')
                    actions.append(f'time {total // 60:02d}:{total % 60:02d}')
                    time.sleep(0.2)
                    continue

            # 6. If quest is set_up but not yet active, try `quest trigger <qid>` once.
            if snap and snap.get('set_up') and not snap.get('active') and allow_setup:
                session.exec_json(f'quest trigger {qid}')
                actions.append(f'quest trigger {qid}')
                continue

            # No further automated progress available on this quest.
            return result(NEEDS_MANUAL, f'no further automated action after {step + 1} steps (flags={snap.get("flags") if snap else None})')

        return result(NEEDS_MANUAL, f'step limit ({max_steps}) reached')
    except Exception as exc:
        return result(FAIL, f'exception: {exc}')


def write_report(out_dir, report):
    """Writes `<out>/report.json` and `<out>/summary.txt` with UTF-8 LF endings."""
    os.makedirs(out_dir, exist_ok=True)
    rpath = os.path.join(out_dir, 'report.json')
    with open(rpath, 'w', encoding='utf-8', newline='') as f:
        json.dump(report, f, indent=2, sort_keys=True)
        f.write('\n')

    counts = {PASS: 0, FAIL: 0, NEEDS_MANUAL: 0}
    for row in report.get('quests', []):
        counts[row['status']] = counts.get(row['status'], 0) + 1
    lines = [
        f"campaign: {report.get('campaign', '')} ({report.get('mode', '')})",
        f"PASS: {counts[PASS]}  FAIL: {counts[FAIL]}  NEEDS_MANUAL: {counts[NEEDS_MANUAL]}",
    ]
    for row in report.get('quests', []):
        lines.append(f"{row['status']:12s} quest {row['quest_id']:5d} [{','.join(row.get('archetypes', []))}] {row['reason']}")
    spath = os.path.join(out_dir, 'summary.txt')
    with open(spath, 'w', encoding='utf-8', newline='') as f:
        f.write('\n'.join(lines) + '\n')
    return rpath, spath


def cmd_inspect(args):
    tree = tree_for(args.campaign, args.hero_class)
    index_data, quests = parse_tree(args.assets_src, tree)
    os.makedirs(args.out, exist_ok=True)
    payload = {
        'campaign': args.campaign,
        'class': args.hero_class,
        'tree': tree,
        'places': len(index_data['places']),
        'trigger_patches': len(index_data['trigger_patches']),
        'quest_count': len(quests),
        'main_quests': sorted(q.quest_id for q in quests.values() if q.is_main),
        'side_quests': sorted(q.quest_id for q in quests.values() if q.quest_id >= 100),
        'quests': {str(qid): meta.to_dict() for qid, meta in sorted(quests.items())},
    }
    out_path = os.path.join(args.out, 'quest-graph.json')
    with open(out_path, 'w', encoding='utf-8', newline='') as f:
        json.dump(payload, f, indent=2, sort_keys=True)
        f.write('\n')
    print(f'{tree}: {len(quests)} quests ({len(payload["main_quests"])} main, {len(payload["side_quests"])} side) -> {out_path}')
    return 0


def cmd_prologues(args):
    classes = CLASSES if args.classes == 'all' else [c.strip() for c in args.classes.split(',') if c.strip()]
    results = []
    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=args.out,
                     coverage=args.coverage, seed=args.seed) as session:
        for cls in classes:
            tree = tree_for('ancaria', cls)
            _, quests = parse_tree(args.assets_src, tree)
            prologue_ids = sorted(q for q in quests if 0 < q < 41)
            session.exec(f'new-game --class {cls}')
            session.wait_ready(timeout=120)
            session.exec_batch(['god on', 'level 10'], stop_on_error=False)
            for qid in prologue_ids:
                res = drive_quest(session, quests[qid], max_steps=args.max_steps, save_load=args.save_load, allow_setup=False)
                res['class'] = cls
                results.append(res)
                print(f"{res['status']:12s} {cls:10s} quest {qid:3d}: {res['reason']}", flush=True)
    report = {'campaign': 'ancaria', 'mode': 'prologues', 'classes': list(classes), 'quests': results}
    write_report(args.out, report)
    return finalize_logs(args.out, results)


def cmd_main(args):
    tree = tree_for(args.campaign, args.hero_class)
    _, quests = parse_tree(args.assets_src, tree)
    if args.campaign == 'underworld':
        chain = [q for q in UNDERWORLD_MAIN if q in quests]
    else:
        prologues = sorted(q for q in quests if 0 < q < 41)
        chain = prologues + [q for q in ANCARIA_SHARED_MAIN if q in quests]
    if args.quests:
        wanted = {int(x) for x in args.quests.split(',') if x.strip()}
        chain = [q for q in chain if q in wanted]

    results = []
    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=args.out,
                     coverage=args.coverage, seed=args.seed) as session:
        cmd = f'new-game --class {args.hero_class}'
        if args.campaign == 'underworld':
            cmd += f' --tree {tree}'
        session.exec(cmd)
        session.wait_ready(timeout=120)
        session.exec_batch(['god on', 'level 50'], stop_on_error=False)
        for idx, qid in enumerate(chain):
            do_ckpt = args.save_load and (idx % max(1, args.checkpoint_every) == 0)
            res = drive_quest(session, quests[qid], max_steps=args.max_steps, save_load=do_ckpt, allow_setup=args.allow_setup)
            results.append(res)
            print(f"{res['status']:12s} main quest {qid:3d}: {res['reason']}", flush=True)

    report = {'campaign': args.campaign, 'mode': 'main', 'class': args.hero_class, 'quests': results}
    write_report(args.out, report)
    return finalize_logs(args.out, results)


def cmd_side_quests(args):
    tree = tree_for(args.campaign, args.hero_class)
    _, quests = parse_tree(args.assets_src, tree)
    side_ids = sorted(q for q in quests if q >= 100)
    if args.quests:
        wanted = {int(x) for x in args.quests.split(',') if x.strip()}
        side_ids = [q for q in side_ids if q in wanted]
    if args.offset:
        side_ids = side_ids[args.offset:]
    if args.limit is not None:
        side_ids = side_ids[:args.limit]

    results = []
    done_ids = set()
    rpath = os.path.join(args.out, 'report.json')
    if args.resume and os.path.exists(rpath):
        prior = json.loads(Path(rpath).read_text(encoding='utf-8'))
        results = list(prior.get('quests', []))
        done_ids = {row['quest_id'] for row in results}

    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=args.out,
                     coverage=args.coverage, seed=args.seed) as session:
        cmd = f'new-game --class {args.hero_class}'
        if args.campaign == 'underworld':
            cmd += f' --tree {tree}'
        session.exec(cmd)
        session.wait_ready(timeout=120)
        session.exec_batch(['god on', 'level 50'], stop_on_error=False)
        for qid in side_ids:
            if qid in done_ids:
                continue
            res = drive_quest(session, quests[qid], max_steps=args.max_steps, save_load=args.save_load, allow_setup=True)
            results.append(res)
            print(f"{res['status']:12s} side quest {qid:5d}: {res['reason']}", flush=True)
            write_report(args.out, {'campaign': args.campaign, 'mode': 'side-quests', 'class': args.hero_class, 'quests': results})

    write_report(args.out, {'campaign': args.campaign, 'mode': 'side-quests', 'class': args.hero_class, 'quests': results})
    return finalize_logs(args.out, results)


def finalize_logs(out_dir, results):
    log_path = os.path.join(out_dir, 'game.log')
    log_failed = False
    if os.path.exists(log_path):
        errors, warnings = remote.audit_logs(remote.read_log_file(log_path))
        for line in remote.format_log_audit(errors, warnings):
            print(line, flush=True)
        log_failed = bool(errors)
    failed = sum(1 for r in results if r['status'] == FAIL)
    return 1 if (failed or log_failed) else 0


def build_parser():
    p = argparse.ArgumentParser(description='Campaign, class-prologue, and side-quest runner for opensacred-game (#7218).')
    sub = p.add_subparsers(dest='command', required=True)

    def add_common(sp):
        sp.add_argument('--out', required=True, help='output directory in scratchpad for logs, saves and reports')
        sp.add_argument('--assets-src', default=default_assets_src(), help='converted masters directory (assets-src/)')
        sp.add_argument('--assets', default=default_assets(), help='converted runtime assets directory (assets/)')
        sp.add_argument('--game', default=default_game(), help='path to opensacred-game binary')
        sp.add_argument('--port', type=int, help='connect to an already-running game on this port instead of spawning one')
        sp.add_argument('--coverage', help='merge content coverage into this RON file (--coverage FILE)')
        sp.add_argument('--seed', type=int, default=7218, help='fixed run seed for reproducibility')

    pi = sub.add_parser('inspect', help='parse quest metadata and write quest-graph.json without starting the game')
    pi.add_argument('--campaign', choices=('ancaria', 'underworld'), default='ancaria')
    pi.add_argument('--class', dest='hero_class', choices=CLASSES, default='seraphim')
    pi.add_argument('--assets-src', default=default_assets_src())
    pi.add_argument('--out', required=True)
    pi.set_defaults(func=cmd_inspect)

    pp = sub.add_parser('prologues', help='run opening class prologues across hero classes')
    add_common(pp)
    pp.add_argument('--classes', default='all', help='comma-separated classes, or "all"')
    pp.add_argument('--max-steps', type=int, default=12)
    pp.add_argument('--save-load', action='store_true', help='verify mid-quest save/load and unsaved == []')
    pp.set_defaults(func=cmd_prologues)

    pm = sub.add_parser('main', help='run main campaign quest chain (ancaria or underworld)')
    add_common(pm)
    pm.add_argument('--campaign', choices=('ancaria', 'underworld'), default='ancaria')
    pm.add_argument('--class', dest='hero_class', choices=CLASSES, default='seraphim')
    pm.add_argument('--quests', help='comma-separated subset of main quest IDs')
    pm.add_argument('--max-steps', type=int, default=15)
    pm.add_argument('--save-load', action='store_true')
    pm.add_argument('--checkpoint-every', type=int, default=5)
    pm.add_argument('--allow-setup', action='store_true', help='allow quest set-up fallback when stepping through isolated main quests')
    pm.set_defaults(func=cmd_main)

    ps = sub.add_parser('side-quests', help='run automated side-quest sweep')
    add_common(ps)
    ps.add_argument('--campaign', choices=('ancaria', 'underworld'), default='ancaria')
    ps.add_argument('--class', dest='hero_class', choices=CLASSES, default='seraphim')
    ps.add_argument('--quests', help='comma-separated side quest IDs')
    ps.add_argument('--offset', type=int, default=0)
    ps.add_argument('--limit', type=int)
    ps.add_argument('--max-steps', type=int, default=12)
    ps.add_argument('--save-load', action='store_true')
    ps.add_argument('--resume', action='store_true', help='skip quest IDs already present in <out>/report.json')
    ps.set_defaults(func=cmd_side_quests)

    return p


def main(argv=None):
    args = build_parser().parse_args(argv)
    return args.func(args)


if __name__ == '__main__':
    raise SystemExit(main())
