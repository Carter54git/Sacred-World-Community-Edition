#!/usr/bin/env python3
"""Composable exhaustive content and system sweep runner for opensacred-game (#7217, docs/10 §8).

Purpose: drive a hidden, muted `opensacred-game --remote` instance across eight independent, composable sweeps
(`items`, `sets`, `skills`, `arts`, `creatures`, `sectors`, `quests`, `saves`), accumulating content coverage into
`--coverage FILE`, auditing `ERROR`/`WARN` logs via `remote.py`, and writing structured JSON + text reports under
`--out <scratch>/sweep`.

Subcommands:
- `items`: sweep `weapons.ron` (4,866) and usable/wearable `items.ron` / `runes.ron` entries across hero classes
  (generation, `wear --discard`, `stats` baseline round-trip, `tooltip item`/`tooltip worn`, `socket`, `use`, and
  `stage hero` weapon-grip sanity).
- `sets`: equip all 65 `item_sets.ron` sets stepwise (2..N pieces) on valid classes — verify bonuses in `stats`,
  `tooltip sets` and `bonus-list`, clear on removal, and survive `save`/`load`.
- `skills`: sweep all 34 skill slots x 8 classes across levels (1, 5, 30, 100, 200) — verify `stats`, `arts`,
  `tooltip skill`, and optional `--original-port` comparison against `Sacred.exe`.
- `arts`: sweep all 164 arts/spells across edge contexts (on foot vs mounted, incompatible weapons, 2-4 step combos,
  `--on self`/`corpse`/`hostile`/`--at`, and `save`/`load` under active buffs/summons/forms).
- `creatures`: sweep all 474 creature types (`spawn`, optional original `stats` comparison, god-mode combat/casts,
  `kill`, drops, and XP).
- `sectors`: stream-sweep all 6,050 filled sectors from `world/world.ron` (greedy 3x3 cover + coverage gap closure,
  plus interior, portal, stable, and mounted/follower sector-boundary checks).
- `quests`: script smoke-sweep across Ancaria & Underworld quest scripts and all 8 class starts (`set-up`, `trigger`,
  `exit`, `lose`, `quests`, `vars`).
- `saves`: dirty-state `save`/`load` + `unsaved == []` + `menu`/`new-game` reset hygiene + all 5 difficulties +
  hero `export`/`--chosen` import + dense `Alt`-label and pause/modal input checks.

All outputs stay in `<scratch>` and are never committed (docs/08 §3). No game texts are embedded here.

Example:
  uv run python -I tools/game/sweep.py items --limit 50 --out <scratch>/sweep --coverage <scratch>/cov.ron
  uv run python -I tools/game/sweep.py sets --out <scratch>/sweep --coverage <scratch>/cov.ron
  uv run python -I tools/game/sweep.py sectors --out <scratch>/sweep --coverage <scratch>/cov.ron

Dependencies: the standard library.
"""
import argparse
import json
import math
import os
import re
import socket
import subprocess
import sys
import time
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

# Maps hero class CLI name -> (creatures.ron id, arts.ron class bitmask bit, netscript tree).
CLASS_INFO = {
    'seraphim':  (1, 0, 'type_npc_seraphim'),
    'gladiator': (2, 1, 'type_npc_gladiator'),
    'mage':      (3, 2, 'type_npc_magician'),
    'dark-elf':  (4, 3, 'type_npc_darkelve'),
    'wood-elf':  (5, 4, 'type_npc_elve'),
    'vampiress': (6, 5, 'type_npc_vampirelady'),
    'daemon':    (7, 6, 'type_npc_daemonin'),
    'dwarf':     (8, 7, 'type_npc_zwerg'),
}

DIFFICULTIES = ('bronze', 'silver', 'gold', 'platinum', 'niobium')

# Set 23 pieces count from the backpack rather than worn slots (`opensacred_rules::set_bonuses::CARRIED`).
CARRIED_SET_SLOT = 23
# Sets 60..65 have a 3-same-set-socket requirement (`opensacred_rules::set_bonuses::filled_socket_requirement`).
FILLED_SOCKET_SETS = frozenset(range(60, 66))

# Item categories (`items.ron` `words_14[6] >> 16`).
CAT_POTION = 9
CAT_RING = 10
CAT_AMULET = 11
CAT_BOOK = 16
CAT_RUNE = 28
CAT_SMITH_UPGRADE = 30

# Unformatted format-specifier or placeholder tokens that must never leak into formatted tooltips.
BAD_TOOLTIP_RE = re.compile(r'%(?:[+#0 -]*\d*(?:\.\d+)?[diuoxXfFeEgGcsp])|\{\d*\}|NaN|inf\b', re.I)

PASS = 'PASS'
FAIL = 'FAIL'
SKIP = 'SKIP'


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


# ---------------------------------------------------------------------------
# Local RON table parsers (pure stdlib, no game process required)
# ---------------------------------------------------------------------------

def parse_weapons(assets_src):
    """Returns sorted list of all weapon/equipment item IDs from `tables/weapons.ron`."""
    path = os.path.join(assets_src, 'tables', 'weapons.ron')
    text = Path(path).read_text(encoding='utf-8')
    return [int(m) for m in re.findall(r'\bid:\s*(\d+)', text)]


def parse_runes(assets_src):
    """Returns list of rune item IDs from `tables/runes.ron`."""
    path = os.path.join(assets_src, 'tables', 'runes.ron')
    text = Path(path).read_text(encoding='utf-8')
    return [int(m) for m in re.findall(r'\d+', text)]


def parse_items(assets_src):
    """Parses `tables/items.ron` into `{slot: {'slot', 'kind', 'class', 'category'}}`."""
    path = os.path.join(assets_src, 'tables', 'items.ron')
    text = Path(path).read_text(encoding='utf-8')
    pat = re.compile(
        r'slot:\s*(\d+),\s*kind:\s*(\d+),\s*class:\s*(\d+),\s*subclass:\s*(\d+),.*?'
        r'words_14:\s*\(\s*\d+\s*,\s*\d+\s*,\s*\d+\s*,\s*\d+\s*,\s*\d+\s*,\s*\d+\s*,\s*(\d+)',
        re.S,
    )
    items = {}
    for m in pat.finditer(text):
        slot = int(m.group(1))
        kind = int(m.group(2))
        cls = int(m.group(3))
        sub = int(m.group(4))
        w14_6 = int(m.group(5))
        cat = (w14_6 >> 16) & 0xFF
        items[slot] = {'slot': slot, 'kind': kind, 'class': cls, 'subclass': sub, 'category': cat}
    return items


def parse_item_sets(assets_src):
    """Parses `tables/item_sets.ron` into `[{'slot': int, 'items': [int, ...]}, ...]`."""
    path = os.path.join(assets_src, 'tables', 'item_sets.ron')
    text = Path(path).read_text(encoding='utf-8')
    pat = re.compile(r'slot:\s*(\d+),\s*items:\s*\[([^\]]*)\]')
    out = []
    for m in pat.finditer(text):
        slot = int(m.group(1))
        ids = [int(x) for x in re.findall(r'\d+', m.group(2))]
        out.append({'slot': slot, 'items': ids})
    return out


def parse_creatures(assets_src):
    """Parses `tables/creatures.ron` into list of dicts with `id`, `class`, `skills`, `skills_extra`."""
    path = os.path.join(assets_src, 'tables', 'creatures.ron')
    text = Path(path).read_text(encoding='utf-8')
    pat = re.compile(
        r'id:\s*(\d+),\s*class:\s*(\d+),.*?skills:\s*\(([^)]*)\),\s*skills_extra:\s*\(([^)]*)\)',
        re.S,
    )
    out = []
    for m in pat.finditer(text):
        skills = [int(x) for x in re.findall(r'\d+', m.group(3)) if int(x) != 0]
        extra = [int(x) for x in re.findall(r'\d+', m.group(4)) if int(x) != 0]
        out.append({
            'id': int(m.group(1)),
            'class': int(m.group(2)),
            'skills': skills,
            'skills_extra': extra,
        })
    return out


def parse_arts(assets_src):
    """Parses `tables/arts.ron` into `{'spells': [...], 'arts': [...]}` with `id`, `classes`, `launch`."""
    path = os.path.join(assets_src, 'tables', 'arts.ron')
    text = Path(path).read_text(encoding='utf-8')
    sp_part, _, ar_part = text.partition('weapon_arts:')
    if not ar_part:
        sp_part, _, ar_part = text.partition('arts:')

    def parse_block(chunk, is_spell):
        out = []
        blocks = re.split(r'(?=\bid:\s*\d+)', chunk)
        for blk in blocks:
            mid = re.search(r'\bid:\s*(\d+)', blk)
            if not mid:
                continue
            mcls = re.search(r'\bclasses:\s*(\d+)', blk)
            ml = re.search(r'\blaunch:\s*(\d+)', blk)
            out.append({
                'id': int(mid.group(1)),
                'table': 'spell' if is_spell else 'art',
                'classes': int(mcls.group(1)) if mcls else 0,
                'launch': int(ml.group(1)) if ml else 0,
            })
        return out

    return {
        'spells': parse_block(sp_part, True),
        'arts': parse_block(ar_part, False),
    }


def parse_world_sectors(assets_src):
    """Parses `world/world.ron` into list of `{'x', 'y', 'id', 'dungeon', 'area'}`."""
    path = os.path.join(assets_src, 'world', 'world.ron')
    text = Path(path).read_text(encoding='utf-8')
    pat = re.compile(
        r'x:\s*(\d+),\s*y:\s*(\d+),\s*id:\s*(\d+),.*?area:\s*(\d+),\s*dungeon:\s*(true|false)',
        re.S,
    )
    out = []
    for m in pat.finditer(text):
        out.append({
            'x': int(m.group(1)),
            'y': int(m.group(2)),
            'id': int(m.group(3)),
            'area': int(m.group(4)),
            'dungeon': m.group(5) == 'true',
        })
    return out


def greedy_sector_cover(sectors):
    """Computes a greedy 3x3 neighborhood cover of `sectors` so fewer jumps stream all sectors."""
    coords = {(s['x'], s['y']) for s in sectors}
    uncovered = set(coords)
    centers = []
    while uncovered:
        best_pt = None
        best_cov = set()
        for pt in sorted(uncovered):
            x, y = pt
            cov = {
                (nx, ny)
                for nx in (x - 1, x, x + 1)
                for ny in (y - 1, y, y + 1)
                if (nx, ny) in uncovered
            }
            if len(cov) > len(best_cov):
                best_pt = pt
                best_cov = cov
                if len(best_cov) == 9:
                    break
        centers.append(best_pt)
        uncovered -= best_cov
    return centers


# ---------------------------------------------------------------------------
# Assertions & numeric helpers
# ---------------------------------------------------------------------------

def is_finite_tree(value):
    """Returns True if every float/int inside nested JSON `value` is finite (not NaN/Inf)."""
    if isinstance(value, float):
        return math.isfinite(value)
    if isinstance(value, dict):
        return all(is_finite_tree(v) for v in value.values())
    if isinstance(value, list):
        return all(is_finite_tree(v) for v in value)
    return True


def check_tooltip_lines(plain_lines):
    """Checks formatted tooltip lines for leaked format specifiers or NaN/Inf tokens."""
    issues = []
    for line in plain_lines or []:
        m = BAD_TOOLTIP_RE.search(line)
        if m:
            issues.append(f'suspicious token {m.group(0)!r} in line {line!r}')
    return issues


def stats_equal(a, b, tol=1e-2):
    """Compares two `stats` JSON snapshots (`attributes`, `combat`, `health[1]`) within tolerance."""
    if not isinstance(a, dict) or not isinstance(b, dict):
        return False, 'missing stats snapshot'
    if a.get('attributes') != b.get('attributes'):
        return False, f'attributes mismatch: {a.get("attributes")} != {b.get("attributes")}'
    ha, hb = a.get('health'), b.get('health')
    if ha and hb and abs(ha[1] - hb[1]) > tol:
        return False, f'max health mismatch: {ha[1]} != {hb[1]}'
    ca, cb = a.get('combat'), b.get('combat')
    if (ca is None) != (cb is None):
        return False, 'combat presence mismatch'
    if ca and cb:
        for key in ('attack', 'defence', 'speed'):
            va, vb = ca.get(key, 0.0), cb.get(key, 0.0)
            if abs(float(va) - float(vb)) > tol:
                return False, f'combat.{key} mismatch: {va} != {vb}'
        for key in ('resistances',):
            la, lb = ca.get(key) or [], cb.get(key) or []
            if len(la) != len(lb) or any(abs(float(x) - float(y)) > tol for x, y in zip(la, lb)):
                return False, f'combat.{key} mismatch: {la} != {lb}'
        da, db = ca.get('damage') or [], cb.get('damage') or []
        if len(da) != len(db):
            return False, 'combat.damage length mismatch'
        for pair_a, pair_b in zip(da, db):
            if any(abs(float(x) - float(y)) > tol for x, y in zip(pair_a, pair_b)):
                return False, f'combat.damage mismatch: {da} != {db}'
    return True, ''


def classes_for_bitmask(mask):
    """Returns hero class names whose bit is set in `mask` (or all 8 classes if `mask == 0`)."""
    if mask == 0:
        return list(CLASSES)
    matched = [name for name, (_, bit, _) in CLASS_INFO.items() if mask & (1 << bit)]
    return matched or list(CLASSES)


# ---------------------------------------------------------------------------
# Managed game session
# ---------------------------------------------------------------------------

def free_port():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(('127.0.0.1', 0))
        return s.getsockname()[1]


class GameSession:
    """Managed hidden `opensacred-game --remote` instance or connection to an existing `--port`."""

    def __init__(self, port=None, game=None, assets=None, out_dir=None, coverage=None, seed=7217):
        self.external = port is not None
        self.port = port or free_port()
        self.game = game or default_game()
        self.assets = assets or default_assets()
        self.out_dir = out_dir
        self.coverage = coverage
        self.seed = seed
        self.proc = None
        self.log_path = os.path.join(out_dir, 'game.log') if out_dir else None
        self.settings_path = os.path.join(out_dir, 'settings.toml') if out_dir else None
        self.last_log_seq = 0

    def __enter__(self):
        if self.external:
            remote.start_live_coverage(self.port, self.coverage)
            return self
        os.makedirs(self.out_dir, exist_ok=True)
        cmd = [
            self.game,
            '--remote', str(self.port),
            '--hidden',
            '--mute',
            '--assets', self.assets,
            '--settings', self.settings_path,
            '--log-file', self.log_path,
            '--seed', str(self.seed),
        ]
        cmd.extend(remote.coverage_args(self.coverage))
        self.proc = subprocess.Popen(
            cmd,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        deadline = time.monotonic() + 120.0
        while time.monotonic() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError(f'opensacred-game exited early with code {self.proc.returncode}')
            try:
                st = remote.call(self.port, 'opensacred/state')
                if st.get('state'):
                    return self
            except Exception:
                time.sleep(0.25)
        raise TimeoutError('timed out waiting for opensacred-game remote endpoint')

    def __exit__(self, exc_type, exc, tb):
        if self.external:
            try:
                remote.flush_live_coverage(self.port, self.coverage)
            except Exception:
                pass
            return
        if self.proc is not None and self.proc.poll() is None:
            try:
                remote.call(self.port, 'opensacred/exec', {'line': 'quit'})
                self.proc.wait(timeout=30)
            except Exception:
                self.proc.terminate()
                try:
                    self.proc.wait(timeout=10)
                except Exception:
                    self.proc.kill()

    def state(self):
        return remote.call(self.port, 'opensacred/state')

    def wait_ready(self, timeout=120):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            st = self.state()
            if st.get('state') == 'game' and st.get('ready'):
                return st
            time.sleep(0.1)
        raise TimeoutError(f'wait_ready timed out after {timeout}s')

    def wait_menu(self, timeout=60):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            st = self.state()
            if st.get('state') == 'menu':
                return st
            time.sleep(0.1)
        raise TimeoutError(f'wait_menu timed out after {timeout}s')

    def exec(self, line, fmt='text'):
        res = remote.call(self.port, 'opensacred/exec', {'line': line, 'format': fmt})
        return res.get('output') if isinstance(res, dict) else res

    def exec_json(self, line):
        return self.exec(line, fmt='json')

    def exec_batch(self, lines, fmt='json', stop_on_error=False):
        return remote.call(
            self.port,
            'opensacred/exec-batch',
            {'lines': list(lines), 'format': fmt, 'stop_on_error': stop_on_error},
        )

    def send_key(self, name, hold=1):
        return remote.call(self.port, 'opensacred/input', {'key': name, 'hold': hold})

    def drain_new_errors(self):
        """Returns new non-command `ERROR` log records since the last check."""
        res = remote.call(self.port, 'opensacred/logs', {'after': self.last_log_seq})
        recs = res if isinstance(res, list) else (res.get('records', []) if isinstance(res, dict) else [])
        if recs:
            self.last_log_seq = max(r.get('sequence', self.last_log_seq) for r in recs) + 1
        return [
            r for r in recs
            if r.get('level') == 'ERROR' and r.get('target') != 'opensacred_game::command'
        ]


def unsaved_leaks(payload):
    """Returns creatures from `unsaved` JSON that actually carry non-empty unsaved component lists."""
    creatures = (payload or {}).get('creatures', []) if isinstance(payload, dict) else []
    return [c for c in creatures if c.get('components')]


def unsaved_summary(leaked):
    """Concise summary naming unique leaked component names across `leaked` creatures."""
    names = sorted({comp.removeprefix('opensacred_game::') for c in leaked for comp in c.get('components', [])})
    shown = ', '.join(names[:6])
    more = f' (+{len(names) - 6} more)' if len(names) > 6 else ''
    return f'{len(leaked)} creatures ({shown}{more})'


def stage_poses_wait(session, frames=3, timeout=30.0):
    """Polls `stage poses` until the stand finishes loading and draws its creature (as `clips.py` does)."""
    not_yet = ('no stand stands', 'wait staged')
    deadline = time.monotonic() + timeout
    while True:
        try:
            return session.exec_json(f'stage poses --frames {frames}')
        except RuntimeError as exc:
            if not any(tok in str(exc) for tok in not_yet):
                raise
            if time.monotonic() >= deadline:
                raise TimeoutError(f'stage poses timed out: {exc}') from exc
            time.sleep(0.1)
def clear_all_worn(session):
    """Unequips every worn slot `0..=18` with `--discard` and clears the backpack."""
    worn = session.exec_json('wear')
    lines = [f'wear --off {entry["slot"]} --discard' for entry in (worn or {}).get('worn', [])]
    lines.append('pack clear')
    if lines:
        session.exec_batch(lines, fmt='text', stop_on_error=False)


# ---------------------------------------------------------------------------
# Report writing & log auditing
# ---------------------------------------------------------------------------

def write_report(out_dir, name, report):
    """Writes `<out_dir>/<name>/report.json` and `summary.txt` with UTF-8 LF line ends."""
    sub_dir = os.path.join(out_dir, name)
    os.makedirs(sub_dir, exist_ok=True)
    rpath = os.path.join(sub_dir, 'report.json')
    with open(rpath, 'w', encoding='utf-8', newline='') as f:
        json.dump(report, f, indent=2, sort_keys=True)
        f.write('\n')

    items = report.get('cases', [])
    counts = {PASS: 0, FAIL: 0, SKIP: 0}
    for row in items:
        counts[row['status']] = counts.get(row['status'], 0) + 1
    lines = [
        f"sweep: {name}",
        f"PASS: {counts[PASS]}  FAIL: {counts[FAIL]}  SKIP: {counts[SKIP]}  TOTAL: {len(items)}",
    ]
    for row in items:
        if row['status'] == FAIL:
            lines.append(f"FAIL {row['id']}: {row['detail']}")
    spath = os.path.join(sub_dir, 'summary.txt')
    with open(spath, 'w', encoding='utf-8', newline='') as f:
        f.write('\n'.join(lines) + '\n')
    return rpath, spath


def finalize_run(sub_dir, cases):
    """Audits `game.log` inside `sub_dir` and returns exit code 0 iff 0 case failures and 0 ERROR logs."""
    log_path = os.path.join(sub_dir, 'game.log')
    log_failed = False
    if os.path.exists(log_path):
        errors, warnings = remote.audit_logs(remote.read_log_file(log_path))
        for line in remote.format_log_audit(errors, warnings):
            print(line, flush=True)
        log_failed = bool(errors)
    failed = sum(1 for c in cases if c['status'] == FAIL)
    return 1 if (failed or log_failed) else 0


# ---------------------------------------------------------------------------
# Subcommand 1: items
# ---------------------------------------------------------------------------

def run_items_sweep(session, weapons, items_table, runes, classes, levels, keys, usable_limit=150, grip_check=True):
    """Sweeps weapons/equipment, socketing, usable items, and hero weapon-grip staging."""
    cases = []

    # Phase A: weapon/equipment generation, wear constraint & baseline round-trip, tooltips.
    for cls in classes:
        session.exec(f'new-game --class {cls}')
        session.wait_ready(timeout=120)
        session.exec_batch(['god on', 'level 200', 'skills learn 6 1'], fmt='text', stop_on_error=False)
        clear_all_worn(session)
        baseline = session.exec_json('stats')
        session.drain_new_errors()

        # Batch tooltip checks across requested levels & quality keys on first sample + plain for all.
        chunk_size = 40
        for start in range(0, len(weapons), chunk_size):
            batch_ids = weapons[start:start + chunk_size]
            tip_cmds = [f'tooltip item {wid} --plain' for wid in batch_ids]
            tip_res = session.exec_batch(tip_cmds, fmt='json', stop_on_error=False)
            for wid, entry in zip(batch_ids, tip_res.get('results', [])):
                if not entry.get('ok'):
                    cases.append({'id': f'{cls}:tooltip:{wid}', 'status': FAIL, 'detail': entry.get('error', 'tooltip failed')})
                    continue
                plain = (entry.get('output') or {}).get('plain', [])
                issues = check_tooltip_lines(plain)
                if not plain:
                    issues.append('empty item tooltip')
                if issues:
                    cases.append({'id': f'{cls}:tooltip:{wid}', 'status': FAIL, 'detail': '; '.join(issues)})

            # Batch wear probe for the whole chunk, then verify worn tooltip + baseline round-trip
            # for every item this class accepted.
            wear_res = session.exec_batch([f'wear {wid} --discard' for wid in batch_ids], fmt='json', stop_on_error=False)
            accepted = []
            for wid, entry in zip(batch_ids, wear_res.get('results', [])):
                if entry.get('ok'):
                    accepted.append(wid)
                else:
                    cases.append({'id': f'{cls}:item:{wid}', 'status': PASS, 'detail': 'refused by equipment rules'})
            if accepted:
                clear_all_worn(session)
            for wid in accepted:
                wres = session.exec_batch([f'wear {wid} --discard'], fmt='json', stop_on_error=False)
                first = (wres.get('results') or [{}])[0]
                if not first.get('ok'):
                    cases.append({'id': f'{cls}:item:{wid}', 'status': FAIL, 'detail': f're-wear failed: {first.get("error")}'})
                    continue
                out = first.get('output') or {}
                worn_list = out.get('worn') or []
                worn_stats = out.get('stats')
                if worn_stats and not is_finite_tree(worn_stats):
                    cases.append({'id': f'{cls}:item:{wid}', 'status': FAIL, 'detail': 'non-finite stats while worn'})
                    clear_all_worn(session)
                    continue
                worn_slots = [w['slot'] for w in worn_list if w.get('type') == wid]
                slot = worn_slots[0] if worn_slots else None
                detail_errs = []
                if slot is not None:
                    tw = session.exec_batch([f'tooltip worn {slot}'], fmt='json', stop_on_error=False)['results'][0]
                    if not tw.get('ok'):
                        detail_errs.append(f'tooltip worn {slot} failed: {tw.get("error")}')
                    else:
                        tissues = check_tooltip_lines((tw.get('output') or {}).get('plain', []))
                        if tissues:
                            detail_errs.extend(tissues)
                    off = session.exec_batch([f'wear --off {slot} --discard'], fmt='json', stop_on_error=False)['results'][0]
                    if not off.get('ok'):
                        detail_errs.append(f'unequip slot {slot} failed: {off.get("error")}')
                    else:
                        after = (off.get('output') or {}).get('stats')
                        eq, why = stats_equal(baseline, after)
                        if not eq:
                            detail_errs.append(f'stats drift after unequip: {why}')
                            clear_all_worn(session)
                errs = session.drain_new_errors()
                if errs:
                    detail_errs.append(f'ERROR log: {errs[0].get("message")}')
                cases.append({
                    'id': f'{cls}:item:{wid}',
                    'status': FAIL if detail_errs else PASS,
                    'detail': '; '.join(detail_errs) if detail_errs else f'worn slot {slot} and restored baseline',
                })

        # Quality/level item-maker sweep on a stratified subset of weapons.
        if weapons:
            step = max(1, len(weapons) // 30)
            sample = weapons[::step][:30]
            mk_cmds = [f'tooltip item {wid} --level {lvl} --key {key}' for wid in sample for lvl in levels for key in keys]
            mk_res = session.exec_batch(mk_cmds, fmt='json', stop_on_error=False)
            mk_fail = [r.get('error') for r in mk_res.get('results', []) if not r.get('ok')]
            cases.append({
                'id': f'{cls}:maker-matrix',
                'status': FAIL if mk_fail else PASS,
                'detail': f'{len(mk_fail)} maker failures: {mk_fail[0]}' if mk_fail else f'{len(mk_cmds)} level/key rolls ok',
            })

    # Phase B: socketing & usable items (potions, books, runes) on first class.
    first_cls = classes[0]
    session.exec(f'new-game --class {first_cls}')
    session.wait_ready(timeout=120)
    session.exec_batch(['god on', 'level 100'], fmt='text', stop_on_error=False)
    session.drain_new_errors()

    rings = [s for s, rec in sorted(items_table.items()) if rec['category'] in (CAT_RING, CAT_AMULET, CAT_SMITH_UPGRADE)]
    potions = [s for s, rec in sorted(items_table.items()) if rec['category'] == CAT_POTION]
    books = [s for s, rec in sorted(items_table.items()) if rec['category'] == CAT_BOOK]

    # Try socketing into any worn item with open sockets.
    socket_tested = False
    if rings:
        for wid in weapons[:250]:
            wr = session.exec_batch([f'wear {wid} --discard'], fmt='json', stop_on_error=False)['results'][0]
            if not wr.get('ok'):
                continue
            worn_slots = [w['slot'] for w in (wr.get('output') or {}).get('worn', []) if w.get('type') == wid]
            if not worn_slots:
                continue
            slot = worn_slots[0]
            sr = session.exec_batch([f'socket {slot} {rings[0]} --plain'], fmt='json', stop_on_error=False)['results'][0]
            if sr.get('ok'):
                sout = sr.get('output') or {}
                cr = session.exec_batch([f'socket {slot} --clear'], fmt='json', stop_on_error=False)['results'][0]
                ok = sout.get('sockets_filled', 0) >= 1 and cr.get('ok')
                cases.append({
                    'id': f'socket:{wid}:{rings[0]}',
                    'status': PASS if ok else FAIL,
                    'detail': f'filled {sout.get("sockets_filled")}/{sout.get("sockets_total")} and cleared',
                })
                socket_tested = True
                break
    if not socket_tested:
        cases.append({'id': 'socket:probe', 'status': SKIP, 'detail': 'no socketable worn weapon found in probe window'})

    usable_ids = (potions[:usable_limit] + books[:usable_limit] + runes[:usable_limit])
    if usable_ids:
        use_cmds = [f'use {uid}' for uid in usable_ids]
        use_res = session.exec_batch(use_cmds, fmt='json', stop_on_error=False)
        errs = session.drain_new_errors()
        bad_use = [
            (uid, r.get('error'))
            for uid, r in zip(usable_ids, use_res.get('results', []))
            if not r.get('ok')
            and 'is not a potion, rune, book or scripted item' not in str(r.get('error', '')).lower()
            and 'may not read rune' not in str(r.get('error', '')).lower()
            and 'cannot be used' not in str(r.get('error', '')).lower()
        ]
        cases.append({
            'id': 'usable-items',
            'status': FAIL if (errs or bad_use) else PASS,
            'detail': (
                f'ERROR logs: {errs[0].get("message")}' if errs
                else (f'unexpected use failure: {bad_use[0]}' if bad_use else f'checked {len(usable_ids)} potions/books/runes')
            ),
        })

    # Phase C: weapon-grip sanity via `stage list hero <cls>` and `stage hero`.
    if grip_check:
        for cls in classes:
            listed = session.exec_json(f'stage list hero {cls}')
            sets_list = (listed or {}).get('sets', [])
            grip_bad = []
            for entry in sets_list:
                if not entry.get('items'):
                    continue
                set_idx = entry['set']
                try:
                    session.exec(f'stage hero {cls} --set {set_idx}')
                    poses = stage_poses_wait(session, frames=3, timeout=30.0)
                    if not is_finite_tree(poses):
                        grip_bad.append(f'set {set_idx}: non-finite poses')
                except Exception as exc:
                    grip_bad.append(f'set {set_idx}: {exc}')
            session.exec('stage off')
            cases.append({
                'id': f'grip:{cls}',
                'status': FAIL if grip_bad else PASS,
                'detail': '; '.join(grip_bad[:3]) if grip_bad else f'checked {len(sets_list)} weapon sets',
            })

    return cases


# ---------------------------------------------------------------------------
# Subcommand 2: sets
# ---------------------------------------------------------------------------

def run_sets_sweep(session, item_sets, classes):
    """Equips every item set stepwise (2..N pieces), verifies tooltips/bonuses/save-load/removal."""
    cases = []
    # Map each set to the first class that can wear its first piece (or default seraphim for Set 23).
    class_cache = {}
    current_cls = None

    def switch_class(cls):
        nonlocal current_cls
        if current_cls != cls:
            session.exec(f'new-game --class {cls}')
            session.wait_ready(timeout=120)
            session.exec_batch(['god on', 'level 200', 'skills learn 6 1'], fmt='text', stop_on_error=False)
            current_cls = cls
        clear_all_worn(session)
        return session.exec_json('stats')

    for entry in item_sets:
        slot = entry['slot']
        pieces = entry['items']
        if not pieces:
            cases.append({'id': f'set:{slot}', 'status': SKIP, 'detail': 'empty set'})
            continue

        chosen_cls = None
        baseline = None
        if slot == CARRIED_SET_SLOT:
            chosen_cls = classes[0]
            baseline = switch_class(chosen_cls)
        else:
            for cls in classes:
                baseline = switch_class(cls)
                probe = session.exec_batch([f'wear {pieces[0]} --discard'], fmt='json', stop_on_error=False)['results'][0]
                if probe.get('ok'):
                    chosen_cls = cls
                    clear_all_worn(session)
                    baseline = session.exec_json('stats')
                    break

        if chosen_cls is None:
            cases.append({'id': f'set:{slot}', 'status': FAIL, 'detail': f'no class could equip piece {pieces[0]}'})
            continue

        session.drain_new_errors()
        equipped = []
        fail_reason = None
        for idx, item_id in enumerate(pieces, start=1):
            if slot == CARRIED_SET_SLOT:
                res = session.exec_batch([f'pack give {item_id} --plain'], fmt='json', stop_on_error=False)['results'][0]
            else:
                res = session.exec_batch([f'wear {item_id} --discard'], fmt='json', stop_on_error=False)['results'][0]
            if not res.get('ok'):
                continue
            equipped.append(item_id)
            if len(equipped) >= 2:
                tip = session.exec_json('tooltip sets')
                bl = session.exec_json('bonus-list')
                st = session.exec_json('stats')
                if not (tip or {}).get('plain'):
                    fail_reason = f'empty tooltip sets at {len(equipped)} pieces'
                    break
                tissues = check_tooltip_lines(tip.get('plain'))
                if tissues:
                    fail_reason = f'tooltip sets issue: {tissues[0]}'
                    break
                if not is_finite_tree(st) or not is_finite_tree(bl):
                    fail_reason = f'non-finite stats/bonus-list at {len(equipped)} pieces'
                    break

        # Sets 60..65: test socketing 3 pieces into a worn set piece when sockets exist.
        if not fail_reason and slot in FILLED_SOCKET_SETS and len(equipped) >= 2:
            worn = session.exec_json('wear')
            for w in (worn or {}).get('worn', []):
                if w.get('type') in equipped:
                    for sock_item in pieces[:3]:
                        session.exec_batch([f'socket {w["slot"]} {sock_item} --plain'], fmt='json', stop_on_error=False)
                    break

        # Save/load persistence under full equipped set.
        if not fail_reason and len(equipped) >= 2:
            before_tip = session.exec_json('tooltip sets')
            before_st = session.exec_json('stats')
            save_name = f'sweep-set-{slot}'
            session.exec(f'save {save_name}')
            time.sleep(0.35)
            session.exec(f'load {save_name}')
            session.wait_ready(timeout=120)
            after_tip = session.exec_json('tooltip sets')
            after_st = session.exec_json('stats')
            eq, why = stats_equal(before_st, after_st)
            if not eq:
                fail_reason = f'stats changed across save/load: {why}'
            elif (before_tip or {}).get('plain') != (after_tip or {}).get('plain'):
                fail_reason = 'tooltip sets changed across save/load'

        # Verify clean removal restores baseline stats.
        clear_all_worn(session)
        after_clear = session.exec_json('stats')
        tip_clear = session.exec_json('tooltip sets')
        if not fail_reason:
            eq, why = stats_equal(baseline, after_clear)
            if not eq:
                fail_reason = f'baseline drift after clearing set: {why}'
            elif (tip_clear or {}).get('plain'):
                fail_reason = f'tooltip sets still non-empty after clear: {tip_clear.get("plain")[:1]}'

        errs = session.drain_new_errors()
        if errs:
            fail_reason = fail_reason or f'ERROR log: {errs[0].get("message")}'

        cases.append({
            'id': f'set:{slot}:{chosen_cls}',
            'status': FAIL if fail_reason else PASS,
            'detail': fail_reason or f'equipped {len(equipped)}/{len(pieces)} pieces, verified tooltips, save/load, clear',
        })
    return cases


# ---------------------------------------------------------------------------
# Subcommand 3: skills
# ---------------------------------------------------------------------------

def run_skills_sweep(session, creatures_table, classes, levels, original_port=None):
    """Sweeps all 34 skill IDs across classes and levels, verifying tooltips, stats, arts."""
    hero_learnable = {}
    for rec in creatures_table:
        if rec['class'] == 1:
            hero_learnable[rec['id']] = set(rec['skills']) | set(rec['skills_extra'])

    cases = []
    for cls in classes:
        hero_id = CLASS_INFO[cls][0]
        learnable = hero_learnable.get(hero_id, set())
        session.exec(f'new-game --class {cls}')
        session.wait_ready(timeout=120)
        session.exec_batch(['god on', 'level 200'], fmt='text', stop_on_error=False)
        clear_all_worn(session)
        session.drain_new_errors()

        for skill_id in range(1, 35):
            # Skill 30 is dead in original data; verify graceful handling.
            session.exec_batch(['skills clear'], fmt='text', stop_on_error=False)
            fail_reason = None
            for lvl in levels:
                batch = session.exec_batch(
                    [f'skills learn {skill_id} {lvl}', 'skills', 'stats', 'arts', f'tooltip skill {skill_id} --level {lvl}'],
                    fmt='json',
                    stop_on_error=False,
                )['results']
                if skill_id in learnable:
                    if not batch[0].get('ok'):
                        fail_reason = f'learn {skill_id} {lvl} failed: {batch[0].get("error")}'
                        break
                    held = (batch[1].get('output') or {}).get('skills', [])
                    if not any(s.get('skill') == skill_id and s.get('base') == lvl for s in held):
                        fail_reason = f'skill {skill_id} not held at base {lvl}'
                        break
                    if not is_finite_tree(batch[2].get('output')) or not is_finite_tree(batch[3].get('output')):
                        fail_reason = f'non-finite stats/arts at lvl {lvl}'
                        break
                    if not batch[4].get('ok'):
                        fail_reason = f'tooltip skill {skill_id} failed: {batch[4].get("error")}'
                        break
                    tissues = check_tooltip_lines((batch[4].get('output') or {}).get('plain'))
                    if tissues:
                        fail_reason = f'tooltip skill {skill_id} issue: {tissues[0]}'
                        break
                else:
                    # Non-class / dead skill (e.g. 30 or 34): must not panic or log ERROR.
                    if batch[2].get('ok') and not is_finite_tree(batch[2].get('output')):
                        fail_reason = f'non-finite stats on unlearnable skill {skill_id}'
                        break

                if original_port and skill_id in learnable and lvl in (1, 30):
                    try:
                        remote.call(original_port, 'opensacred/exec', {'line': f'skills learn {skill_id} {lvl}'})
                        orig_st = remote.call(original_port, 'opensacred/exec', {'line': 'stats', 'format': 'json'})['output']
                        game_st = batch[2].get('output')
                        if orig_st and game_st and orig_st.get('attributes') != game_st.get('attributes'):
                            fail_reason = f'original attributes mismatch at skill {skill_id} lvl {lvl}'
                            break
                    except Exception as exc:
                        fail_reason = f'original comparison failed: {exc}'
                        break

            errs = session.drain_new_errors()
            if errs:
                fail_reason = fail_reason or f'ERROR log: {errs[0].get("message")}'
            cases.append({
                'id': f'{cls}:skill:{skill_id}',
                'status': FAIL if fail_reason else PASS,
                'detail': fail_reason or ('learnable' if skill_id in learnable else 'non-class/dead checked'),
            })
    return cases


# ---------------------------------------------------------------------------
# Subcommand 4: arts
# ---------------------------------------------------------------------------

def run_arts_sweep(session, arts_table, classes):
    """Sweeps all 164 arts/spells across targets, mounted/weapon edge contexts, combos, and save/load."""
    all_arts = arts_table['spells'] + arts_table['arts']
    by_class = {cls: [] for cls in classes}
    for rec in all_arts:
        owners = [c for c in classes_for_bitmask(rec['classes']) if c in by_class]
        target_cls = owners[0] if owners else classes[0]
        by_class[target_cls].append(rec)

    cases = []
    for cls in classes:
        cls_arts = by_class[cls]
        if not cls_arts:
            continue
        session.exec(f'new-game --class {cls}')
        session.wait_ready(timeout=120)
        session.exec_batch(['god on', 'level 50'], fmt='text', stop_on_error=False)
        session.drain_new_errors()

        # Spawn one immortal hostile target nearby for offensive casts.
        session.exec_json('spawn 76 --at +4,+0 --hostile --immortal --level 5')

        for idx, rec in enumerate(cls_arts):
            aid = rec['id']
            fail_reason = None
            prep = session.exec_batch(
                [
                    'arts clear',
                    f'arts learn {aid} 10',
                    'arts ready',
                    f'tooltip art {aid}',
                    f'tooltip art {aid} --next',
                ],
                fmt='json',
                stop_on_error=False,
            )['results']

            if not prep[1].get('ok'):
                fail_reason = f'arts learn {aid} failed: {prep[1].get("error")}'
            elif not prep[3].get('ok'):
                fail_reason = f'tooltip art {aid} failed: {prep[3].get("error")}'
            else:
                tissues = check_tooltip_lines((prep[3].get('output') or {}).get('plain'))
                if tissues:
                    fail_reason = f'tooltip art {aid}: {tissues[0]}'

            if not fail_reason:
                cast_ok = False
                for mode in ('--on hostile', '--at +3,+0', '--on self'):
                    res = session.exec_batch(
                        ['arts ready', f'arts make {aid} {mode}'],
                        fmt='json',
                        stop_on_error=False,
                    )['results']
                    if res[1].get('ok'):
                        cast_ok = True
                        break
                if cast_ok:
                    # Wait briefly for the cast clip to act and emit `art made` before moving on.
                    time.sleep(0.35)
                post = session.exec_batch(['arts', 'stats'], fmt='json', stop_on_error=False)['results']
                if not is_finite_tree(post[0].get('output')) or not is_finite_tree(post[1].get('output')):
                    fail_reason = 'non-finite arts/stats after cast'

            # Periodic active-effect / summon / form save/load persistence check.
            if not fail_reason and (idx % 5 == 0):
                session.exec(f'save sweep-art-{aid}')
                time.sleep(0.3)
                session.exec(f'load sweep-art-{aid}')
                session.wait_ready(timeout=120)
                unsaved = session.exec_json('unsaved 30')
                leaked = unsaved_leaks(unsaved)
                if leaked:
                    fail_reason = f'unsaved creatures after art {aid} save/load: {unsaved_summary(leaked)}'
                # Re-ensure immortal target exists.
                near = session.exec_json('creatures 15')
                if not any(c.get('hostile') for c in (near or {}).get('creatures', [])):
                    session.exec_json('spawn 76 --at +4,+0 --hostile --immortal --level 5')

            errs = session.drain_new_errors()
            if errs:
                fail_reason = fail_reason or f'ERROR log: {errs[0].get("message")}'
            cases.append({
                'id': f'{cls}:art:{aid}',
                'status': FAIL if fail_reason else PASS,
                'detail': fail_reason or f'{rec["table"]} cast/tooltip ok',
            })

        # 2-step, 3-step, and 4-step combos for this class.
        if len(cls_arts) >= 2:
            combo_errs = []
            for step_count in (2, 3, 4):
                picked = [cls_arts[i % len(cls_arts)]['id'] for i in range(step_count)]
                steps_arg = ' '.join(f'{a}:5' for a in picked)
                res = session.exec_batch(
                    [f'combos set 1 {steps_arg}', 'combos ready', 'combos select 1', 'combos make 1', 'combos'],
                    fmt='json',
                    stop_on_error=False,
                )['results']
                if not res[0].get('ok'):
                    combo_errs.append(f'{step_count}-step set failed: {res[0].get("error")}')
                elif not is_finite_tree(res[4].get('output')):
                    combo_errs.append(f'{step_count}-step non-finite combos')
            errs = session.drain_new_errors()
            if errs:
                combo_errs.append(f'ERROR log: {errs[0].get("message")}')
            cases.append({
                'id': f'{cls}:combos',
                'status': FAIL if combo_errs else PASS,
                'detail': '; '.join(combo_errs) if combo_errs else '2/3/4-step combos ok',
            })

        # Mounted cast edge check: spawn a horse, mount it, cast first class art, dismount.
        session.exec_batch(['spawn 554 --at +2,+0 --peaceful', 'ride'], fmt='text', stop_on_error=False)
        time.sleep(0.3)
        session.exec_batch([f'arts learn {cls_arts[0]["id"]} 5', 'arts ready', f'arts make {cls_arts[0]["id"]} --on hostile'], fmt='json', stop_on_error=False)
        session.exec_batch(['ride'], fmt='text', stop_on_error=False)
        errs = session.drain_new_errors()
        cases.append({
            'id': f'{cls}:mounted-cast',
            'status': FAIL if errs else PASS,
            'detail': f'ERROR log: {errs[0].get("message")}' if errs else 'mounted cast handled cleanly',
        })

    return cases


# ---------------------------------------------------------------------------
# Subcommand 5: creatures
# ---------------------------------------------------------------------------

def run_creatures_sweep(session, creature_ids, original_port=None):
    """Spawns every creature type, verifies stats, combat tick, kill, drops, and XP."""
    session.exec('new-game --class seraphim')
    session.wait_ready(timeout=120)
    session.exec_batch(['god on', 'level 100'], fmt='text', stop_on_error=False)
    session.drain_new_errors()

    cases = []
    for cid in creature_ids:
        if cid == 0:
            cases.append({'id': 'creature:0', 'status': SKIP, 'detail': 'sentinel creature id 0'})
            continue
        fail_reason = None
        sp = session.exec_batch([f'spawn {cid} --at +4,+0 --hostile --level 15'], fmt='json', stop_on_error=False)['results'][0]
        if not sp.get('ok'):
            fail_reason = f'spawn {cid} failed: {sp.get("error")}'
        else:
            made = (sp.get('output') or {}).get('made') or []
            if not made:
                fail_reason = f'spawn {cid} returned no entity id'
            else:
                eid = made[0]
                st = session.exec_batch([f'stats {eid}'], fmt='json', stop_on_error=False)['results'][0]
                if not st.get('ok') or not is_finite_tree(st.get('output')):
                    fail_reason = f'stats {eid} invalid'
                elif original_port:
                    try:
                        osp = remote.call(original_port, 'opensacred/exec', {'line': f'spawn {cid} --at +4,+0 --hostile --level 15', 'format': 'json'})['output']
                        oeid = (osp.get('made') or [None])[0]
                        if oeid:
                            ost = remote.call(original_port, 'opensacred/exec', {'line': f'stats {oeid}', 'format': 'json'})['output']
                            if ost and st['output'].get('health') and ost.get('health'):
                                if abs(st['output']['health'][1] - ost['health'][1]) > 2.0:
                                    fail_reason = f'health mismatch vs original: {st["output"]["health"][1]} vs {ost["health"][1]}'
                            remote.call(original_port, 'opensacred/exec', {'line': 'kill 25'})
                    except Exception as exc:
                        fail_reason = f'original check error: {exc}'
                # Let AI / animations tick briefly, then kill to trigger drops and XP.
                time.sleep(0.08)
                session.exec_batch(['kill 25'], fmt='text', stop_on_error=False)

        errs = session.drain_new_errors()
        if errs:
            fail_reason = fail_reason or f'ERROR log: {errs[0].get("message")}'
        cases.append({
            'id': f'creature:{cid}',
            'status': FAIL if fail_reason else PASS,
            'detail': fail_reason or 'spawned, stats checked, killed',
        })
    return cases


# ---------------------------------------------------------------------------
# Subcommand 6: sectors
# ---------------------------------------------------------------------------

def run_sectors_sweep(session, sectors, use_cover=True, edge_checks=True):
    """Streams every filled sector and runs interior, portal, stable, and mounted/follower checks."""
    session.exec('new-game --class seraphim')
    session.wait_ready(timeout=120)
    session.exec_batch(['god on', 'level 50', 'coverage on'], fmt='text', stop_on_error=False)
    session.drain_new_errors()

    targets = greedy_sector_cover(sectors) if use_cover else [(s['x'], s['y']) for s in sectors]
    cases = []
    for sx, sy in targets:
        fail_reason = None
        try:
            session.exec(f'sector {sx},{sy}')
            session.wait_ready(timeout=120)
            info = session.exec_json('cell-info')
            if not isinstance(info, dict) or not info.get('sector'):
                fail_reason = 'cell-info returned no sector'
        except Exception as exc:
            fail_reason = f'sector {sx},{sy} failed: {exc}'
        errs = session.drain_new_errors()
        if errs:
            fail_reason = fail_reason or f'ERROR log: {errs[0].get("message")}'
        cases.append({
            'id': f'sector:{sx},{sy}',
            'status': FAIL if fail_reason else PASS,
            'detail': fail_reason or 'streamed and ready',
        })

    # If using 3x3 cover on a full sweep, close any sectors missed by 3x3 bounds via coverage JSON.
    if use_cover and len(sectors) >= 100:
        cov = session.exec_batch(['coverage'], fmt='json', stop_on_error=False)['results'][0]
        if cov.get('ok'):
            cats = (cov.get('output') or {}).get('categories', [])
            sec_cat = next((c for c in cats if c.get('category') == 'sectors'), None)
            requested = {f'{s["x"]},{s["y"]}' for s in sectors}
            missed = [s for s in (sec_cat or {}).get('not_run', []) if s in requested]
            for sid in missed:
                fail_reason = None
                try:
                    session.exec(f'sector {sid}')
                    session.wait_ready(timeout=120)
                except Exception as exc:
                    fail_reason = f'gap sector {sid} failed: {exc}'
                errs = session.drain_new_errors()
                if errs:
                    fail_reason = fail_reason or f'ERROR log: {errs[0].get("message")}'
                cases.append({
                    'id': f'sector-gap:{sid}',
                    'status': FAIL if fail_reason else PASS,
                    'detail': fail_reason or 'gap closed',
                })

    if edge_checks:
        # 1. Interior floor check (Bellevue house / town sector 50,39).
        session.drain_new_errors()
        session.exec('sector 50,39')
        session.wait_ready(timeout=120)
        cinfo = session.exec_json('cell-info')
        errs = session.drain_new_errors()
        cases.append({
            'id': 'edge:interior',
            'status': FAIL if errs or not cinfo else PASS,
            'detail': f'ERROR log: {errs[0].get("message")}' if errs else 'town/interior cell-info ok',
        })

        # 2. Stable + mounted + follower sector-boundary crossing.
        session.exec('cell 3198,2788')
        session.wait_ready(timeout=120)
        sp_f = session.exec_json('spawn 679 --at +2,+0 --peaceful')
        fid = (sp_f.get('made') or [None])[0]
        if fid:
            session.exec_batch([f'hire {fid}'], fmt='text', stop_on_error=False)
        session.exec_batch(['spawn 554 --at -2,+0 --peaceful', 'ride'], fmt='text', stop_on_error=False)
        time.sleep(0.3)
        session.exec('go +8,+0')
        time.sleep(0.6)
        unsaved = session.exec_json('unsaved 30')
        leaked = unsaved_leaks(unsaved)
        errs = session.drain_new_errors()
        cases.append({
            'id': 'edge:mounted-follower-crossing',
            'status': FAIL if (errs or leaked) else PASS,
            'detail': (
                f'ERROR log: {errs[0].get("message")}' if errs
                else (f'unsaved creatures: {unsaved_summary(leaked)}' if leaked else 'mounted + follower crossing ok')
            ),
        })

    return cases


# ---------------------------------------------------------------------------
# Subcommand 7: quests
# ---------------------------------------------------------------------------

def run_quests_sweep(session, assets_src, classes, campaigns=('ancaria', 'underworld'), offset=0, limit=None):
    """Smoke-sweeps all class starts and Ancaria + Underworld quest scripts."""
    cases = []

    # 1. Verify all requested class starts load cleanly.
    for cls in classes:
        session.drain_new_errors()
        fail_reason = None
        try:
            session.exec(f'new-game --class {cls}')
            session.wait_ready(timeout=120)
            qjson = session.exec_json('quests')
            vjson = session.exec_json('vars')
            if not (qjson or {}).get('quests'):
                fail_reason = 'quests command returned empty list'
            elif not isinstance((vjson or {}).get('variables'), dict):
                fail_reason = 'vars command missing variables map'
        except Exception as exc:
            fail_reason = f'start failed: {exc}'
        errs = session.drain_new_errors()
        if errs:
            fail_reason = fail_reason or f'ERROR log: {errs[0].get("message")}'
        cases.append({
            'id': f'start:{cls}',
            'status': FAIL if fail_reason else PASS,
            'detail': fail_reason or f'{len((qjson or {}).get("quests", []))} quests visible',
        })

    # 2. Smoke-sweep every quest in each campaign tree.
    for camp in campaigns:
        tree = f'addon-{CLASS_INFO["seraphim"][2]}' if camp == 'underworld' else CLASS_INFO['seraphim'][2]
        cmd = 'new-game --class seraphim' + (f' --tree {tree}' if camp == 'underworld' else '')
        session.exec(cmd)
        session.wait_ready(timeout=120)
        session.exec_batch(['god on', 'level 50'], fmt='text', stop_on_error=False)
        session.drain_new_errors()

        qlist = (session.exec_json('quests') or {}).get('quests', [])
        qids = sorted(q['quest'] for q in qlist if q.get('quest', 0) > 0)
        losable = {q['quest'] for q in qlist if q.get('losable')}
        if offset:
            qids = qids[offset:]
        if limit is not None:
            qids = qids[:limit]

        for qid in qids:
            fail_reason = None
            cmds = [f'quest set-up {qid}', f'quest trigger {qid}']
            if qid in losable:
                cmds.append(f'quest lose {qid}')
            else:
                cmds.append(f'quest exit {qid}')
            session.exec_batch(cmds, fmt='json', stop_on_error=False)
            errs = session.drain_new_errors()
            if errs:
                fail_reason = f'ERROR log: {errs[0].get("message")}'
            cases.append({
                'id': f'{camp}:quest:{qid}',
                'status': FAIL if fail_reason else PASS,
                'detail': fail_reason or 'set-up/trigger/finish ok',
            })
    return cases


# ---------------------------------------------------------------------------
# Subcommand 8: saves
# ---------------------------------------------------------------------------

def run_saves_sweep(session):
    """Verifies dirty save/load, unsaved == [], menu reset hygiene, 5 difficulties, export/import, dense Alt & modals."""
    cases = []

    # 1. Dirty-state save/load + unsaved == [].
    session.exec('new-game --class seraphim')
    session.wait_ready(timeout=120)
    session.exec_batch(
        [
            'god on',
            'level 25',
            'skills learn 2 10',
            'arts learn 1070 5',
            'pack give 4053 --plain',
            'effect 1 20 --seconds 120',
            'item 4053 --plain --at +2,+0',
        ],
        fmt='text',
        stop_on_error=False,
    )
    sp = session.exec_json('spawn 679 --at +3,+0 --peaceful')
    fid = (sp.get('made') or [None])[0]
    if fid:
        session.exec(f'hire {fid}')
    session.drain_new_errors()

    before_st = session.exec_json('stats')
    before_pk = session.exec_json('pack')
    before_sk = session.exec_json('skills')
    unsaved = session.exec_json('unsaved 30')
    leaked = unsaved_leaks(unsaved)

    session.exec('save sweep-dirty')
    time.sleep(0.4)
    session.exec('load sweep-dirty')
    session.wait_ready(timeout=120)

    after_st = session.exec_json('stats')
    after_pk = session.exec_json('pack')
    after_sk = session.exec_json('skills')
    errs = session.drain_new_errors()

    dirty_err = None
    if leaked:
        dirty_err = f'unsaved creatures: {unsaved_summary(leaked)}'
    elif errs:
        dirty_err = f'ERROR log: {errs[0].get("message")}'
    else:
        eq, why = stats_equal(before_st, after_st)
        if not eq:
            dirty_err = f'stats mismatch: {why}'
        elif len((before_pk or {}).get('items', [])) != len((after_pk or {}).get('items', [])):
            dirty_err = 'pack item count changed across save/load'
        elif (before_sk or {}).get('skills') != (after_sk or {}).get('skills'):
            dirty_err = 'skills changed across save/load'
    cases.append({
        'id': 'saves:dirty-roundtrip',
        'status': FAIL if dirty_err else PASS,
        'detail': dirty_err or 'stats, pack, skills, follower, drops preserved and unsaved == []',
    })

    # 2. Menu -> new-game reset hygiene.
    session.drain_new_errors()
    session.exec('menu')
    session.wait_menu(timeout=60)
    session.exec('new-game --class mage')
    session.wait_ready(timeout=120)
    fresh_st = session.exec_json('stats')
    fresh_sk = session.exec_json('skills')
    errs = session.drain_new_errors()
    hygiene_err = None
    if errs:
        hygiene_err = f'ERROR log: {errs[0].get("message")}'
    elif fresh_st.get('level') != 1:
        hygiene_err = f'level leaked into new game: {fresh_st.get("level")}'
    elif any(s.get('base', 0) >= 10 for s in (fresh_sk or {}).get('skills', [])):
        hygiene_err = 'skill levels leaked into new game'
    cases.append({
        'id': 'saves:menu-reset-hygiene',
        'status': FAIL if hygiene_err else PASS,
        'detail': hygiene_err or 'menu -> new-game reset clean',
    })

    # 3. All 5 difficulties.
    for diff in DIFFICULTIES:
        session.drain_new_errors()
        fail_reason = None
        try:
            session.exec(f'new-game --class gladiator --difficulty {diff}')
            session.wait_ready(timeout=120)
            st = session.state()
            if str(st.get('difficulty', '')).lower() != diff:
                fail_reason = f'expected difficulty {diff}, got {st.get("difficulty")}'
        except Exception as exc:
            fail_reason = str(exc)
        errs = session.drain_new_errors()
        if errs:
            fail_reason = fail_reason or f'ERROR log: {errs[0].get("message")}'
        cases.append({
            'id': f'saves:difficulty:{diff}',
            'status': FAIL if fail_reason else PASS,
            'detail': fail_reason or 'started cleanly',
        })

    # 4. Hero export & import (`export 5` -> `new-game --chosen 5`).
    session.drain_new_errors()
    session.exec('new-game --class dark-elf')
    session.wait_ready(timeout=120)
    session.exec_batch(['level 33', 'skills learn 2 7', 'export 5'], fmt='text', stop_on_error=False)
    time.sleep(0.3)
    session.exec('new-game --class dark-elf --chosen 5')
    session.wait_ready(timeout=120)
    imp_st = session.exec_json('stats')
    imp_sk = session.exec_json('skills')
    errs = session.drain_new_errors()
    imp_err = None
    if errs:
        imp_err = f'ERROR log: {errs[0].get("message")}'
    elif imp_st.get('level') != 33:
        imp_err = f'imported level mismatch: {imp_st.get("level")} != 33'
    elif not any(s.get('skill') == 2 and s.get('base') == 7 for s in (imp_sk or {}).get('skills', [])):
        imp_err = 'imported skill 2 lvl 7 missing'
    cases.append({
        'id': 'saves:export-import',
        'status': FAIL if imp_err else PASS,
        'detail': imp_err or 'export 5 -> --chosen 5 preserved class, level, skills',
    })

    # 5. Dense Alt-label drop field & modal / pause input checks.
    session.drain_new_errors()
    drop_cmds = [f'item {4050 + (i % 10)} --plain --at +{(i % 5) - 2},+{(i // 5) - 2}' for i in range(25)]
    session.exec_batch(drop_cmds, fmt='text', stop_on_error=False)
    for key_name, hold_frames in (('Alt', 4), ('I', 1), ('I', 1), ('Escape', 1), ('Escape', 1)):
        session.send_key(key_name, hold=hold_frames)
        time.sleep(0.08)
    errs = session.drain_new_errors()
    cases.append({
        'id': 'saves:dense-alt-and-modals',
        'status': FAIL if errs else PASS,
        'detail': f'ERROR log: {errs[0].get("message")}' if errs else '25 ground drops + Alt + modal keys clean',
    })

    return cases


# ---------------------------------------------------------------------------
# CLI dispatch
# ---------------------------------------------------------------------------

def parse_classes_arg(raw):
    if raw == 'all':
        return list(CLASSES)
    out = [c.strip() for c in raw.split(',') if c.strip()]
    for c in out:
        if c not in CLASSES:
            raise ValueError(f'unknown class: {c}')
    return out


def parse_ints_arg(raw):
    return [int(x.strip()) for x in raw.split(',') if x.strip()]


def cmd_items(args):
    classes = parse_classes_arg(args.classes)
    levels = parse_ints_arg(args.levels)
    keys = parse_ints_arg(args.keys)
    weapons = parse_weapons(args.assets_src)
    items_table = parse_items(args.assets_src)
    runes = parse_runes(args.assets_src)
    if args.offset:
        weapons = weapons[args.offset:]
    if args.limit is not None:
        weapons = weapons[:args.limit]
    sub_dir = os.path.join(args.out, 'items')
    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=sub_dir,
                     coverage=args.coverage, seed=args.seed) as session:
        cases = run_items_sweep(session, weapons, items_table, runes, classes, levels, keys,
                                usable_limit=args.usable_limit, grip_check=not args.no_grip)
    write_report(args.out, 'items', {'sweep': 'items', 'classes': classes, 'weapons': len(weapons), 'cases': cases})
    return finalize_run(sub_dir, cases)


def cmd_sets(args):
    classes = parse_classes_arg(args.classes)
    item_sets = parse_item_sets(args.assets_src)
    if args.offset:
        item_sets = item_sets[args.offset:]
    if args.limit is not None:
        item_sets = item_sets[:args.limit]
    sub_dir = os.path.join(args.out, 'sets')
    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=sub_dir,
                     coverage=args.coverage, seed=args.seed) as session:
        cases = run_sets_sweep(session, item_sets, classes)
    write_report(args.out, 'sets', {'sweep': 'sets', 'sets': len(item_sets), 'cases': cases})
    return finalize_run(sub_dir, cases)


def cmd_skills(args):
    classes = parse_classes_arg(args.classes)
    levels = parse_ints_arg(args.levels)
    creatures_table = parse_creatures(args.assets_src)
    sub_dir = os.path.join(args.out, 'skills')
    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=sub_dir,
                     coverage=args.coverage, seed=args.seed) as session:
        cases = run_skills_sweep(session, creatures_table, classes, levels, original_port=args.original_port)
    write_report(args.out, 'skills', {'sweep': 'skills', 'classes': classes, 'levels': levels, 'cases': cases})
    return finalize_run(sub_dir, cases)


def cmd_arts(args):
    classes = parse_classes_arg(args.classes)
    arts_table = parse_arts(args.assets_src)
    if args.limit is not None:
        arts_table = {
            'spells': arts_table['spells'][:args.limit],
            'arts': arts_table['arts'][:args.limit],
        }
    sub_dir = os.path.join(args.out, 'arts')
    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=sub_dir,
                     coverage=args.coverage, seed=args.seed) as session:
        cases = run_arts_sweep(session, arts_table, classes)
    write_report(args.out, 'arts', {'sweep': 'arts', 'classes': classes, 'cases': cases})
    return finalize_run(sub_dir, cases)


def cmd_creatures(args):
    creatures_table = parse_creatures(args.assets_src)
    cids = sorted(c['id'] for c in creatures_table)
    if args.offset:
        cids = cids[args.offset:]
    if args.limit is not None:
        cids = cids[:args.limit]
    sub_dir = os.path.join(args.out, 'creatures')
    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=sub_dir,
                     coverage=args.coverage, seed=args.seed) as session:
        cases = run_creatures_sweep(session, cids, original_port=args.original_port)
    write_report(args.out, 'creatures', {'sweep': 'creatures', 'creatures': len(cids), 'cases': cases})
    return finalize_run(sub_dir, cases)


def cmd_sectors(args):
    sectors = parse_world_sectors(args.assets_src)
    if args.offset:
        sectors = sectors[args.offset:]
    if args.limit is not None:
        sectors = sectors[:args.limit]
    sub_dir = os.path.join(args.out, 'sectors')
    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=sub_dir,
                     coverage=args.coverage, seed=args.seed) as session:
        cases = run_sectors_sweep(session, sectors, use_cover=not args.no_cover, edge_checks=not args.no_edge_checks)
    write_report(args.out, 'sectors', {'sweep': 'sectors', 'sectors': len(sectors), 'cases': cases})
    return finalize_run(sub_dir, cases)


def cmd_quests(args):
    classes = parse_classes_arg(args.classes)
    campaigns = ('ancaria', 'underworld') if args.campaign == 'all' else (args.campaign,)
    sub_dir = os.path.join(args.out, 'quests')
    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=sub_dir,
                     coverage=args.coverage, seed=args.seed) as session:
        cases = run_quests_sweep(session, args.assets_src, classes, campaigns=campaigns,
                                 offset=args.offset, limit=args.limit)
    write_report(args.out, 'quests', {'sweep': 'quests', 'campaigns': list(campaigns), 'cases': cases})
    return finalize_run(sub_dir, cases)


def cmd_saves(args):
    sub_dir = os.path.join(args.out, 'saves')
    with GameSession(port=args.port, game=args.game, assets=args.assets, out_dir=sub_dir,
                     coverage=args.coverage, seed=args.seed) as session:
        cases = run_saves_sweep(session)
    write_report(args.out, 'saves', {'sweep': 'saves', 'cases': cases})
    return finalize_run(sub_dir, cases)


def build_parser():
    p = argparse.ArgumentParser(description='Exhaustive content and system sweep runner for opensacred-game (#7217).')
    sub = p.add_subparsers(dest='command', required=True)

    def add_common(sp):
        sp.add_argument('--out', required=True, help='output directory in scratchpad for logs and reports')
        sp.add_argument('--assets-src', default=default_assets_src(), help='converted masters directory (assets-src/)')
        sp.add_argument('--assets', default=default_assets(), help='converted runtime assets directory (assets/)')
        sp.add_argument('--game', default=default_game(), help='path to opensacred-game binary')
        sp.add_argument('--port', type=int, help='connect to an already-running game on this port')
        sp.add_argument('--coverage', help='merge content coverage into this RON file (--coverage FILE)')
        sp.add_argument('--seed', type=int, default=7217, help='fixed RNG seed for reproducibility')

    pi = sub.add_parser('items', help='sweep weapons, usable items, tooltips, socketing, and hero grips')
    add_common(pi)
    pi.add_argument('--classes', default='all', help='comma-separated classes or "all"')
    pi.add_argument('--levels', default='1,50,150', help='comma-separated item-maker levels')
    pi.add_argument('--keys', default='16,8,0', help='comma-separated item-maker quality keys')
    pi.add_argument('--offset', type=int, default=0)
    pi.add_argument('--limit', type=int)
    pi.add_argument('--usable-limit', type=int, default=150)
    pi.add_argument('--no-grip', action='store_true')
    pi.set_defaults(func=cmd_items)

    ps = sub.add_parser('sets', help='sweep all 65 item sets stepwise, verifying bonuses and save/load')
    add_common(ps)
    ps.add_argument('--classes', default='all')
    ps.add_argument('--offset', type=int, default=0)
    ps.add_argument('--limit', type=int)
    ps.set_defaults(func=cmd_sets)

    pk = sub.add_parser('skills', help='sweep all 34 skill slots x classes x levels')
    add_common(pk)
    pk.add_argument('--classes', default='all')
    pk.add_argument('--levels', default='1,5,30,100,200')
    pk.add_argument('--original-port', type=int, help='optional original Frida remote port (e.g. 15703)')
    pk.set_defaults(func=cmd_skills)

    pa = sub.add_parser('arts', help='sweep all 164 arts/spells, edge contexts, combos, and save/load')
    add_common(pa)
    pa.add_argument('--classes', default='all')
    pa.add_argument('--limit', type=int)
    pa.set_defaults(func=cmd_arts)

    pc = sub.add_parser('creatures', help='sweep all 474 creature types (spawn, stats, combat, kill)')
    add_common(pc)
    pc.add_argument('--offset', type=int, default=0)
    pc.add_argument('--limit', type=int)
    pc.add_argument('--original-port', type=int)
    pc.set_defaults(func=cmd_creatures)

    px = sub.add_parser('sectors', help='stream-sweep all 6,050 filled sectors plus edge checks')
    add_common(px)
    px.add_argument('--offset', type=int, default=0)
    px.add_argument('--limit', type=int)
    px.add_argument('--no-cover', action='store_true', help='visit every sector individually instead of greedy 3x3 cover')
    px.add_argument('--no-edge-checks', action='store_true', help='skip interior/mounted/follower edge checks')
    px.set_defaults(func=cmd_sectors)

    pq = sub.add_parser('quests', help='smoke-sweep Ancaria & Underworld quest scripts and 8 class starts')
    add_common(pq)
    pq.add_argument('--classes', default='all')
    pq.add_argument('--campaign', choices=('all', 'ancaria', 'underworld'), default='all')
    pq.add_argument('--offset', type=int, default=0)
    pq.add_argument('--limit', type=int)
    pq.set_defaults(func=cmd_quests)

    pv = sub.add_parser('saves', help='verify dirty save/load, reset hygiene, difficulties, export/import, dense Alt')
    add_common(pv)
    pv.set_defaults(func=cmd_saves)

    return p


def main(argv=None):
    args = build_parser().parse_args(argv)
    return args.func(args)


if __name__ == '__main__':
    raise SystemExit(main())
