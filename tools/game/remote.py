#!/usr/bin/env python3
"""Remote control of a running opensacred-game: the client of its Remote Protocol (docs/10 §8).

Purpose: agent sessions and scripts drive a game started with `--remote`: run its commands, read its state, log and
events, send the player's keys, text and clicks, take screenshots. The game listens on 127.0.0.1 only (Bevy's Remote
Protocol, JSON-RPC 2.0 over HTTP, port 15702 by default); this client calls the game's own methods
(`opensacred/exec`, `opensacred/state`, `opensacred/input`, `opensacred/screenshot`, `opensacred/logs`,
`opensacred/events`) or any other.
With `--port 15703` it drives the original Sacred.exe under `tools/original/host.py`, which serves the same methods
(docs/03 §3.8). Inside a Git checkout or worktree, a game started with `--remote` and no port listens on a port of
that worktree's own, recorded under its canonical root (#1397, #5873); without `--port` this client finds it there (or
via `--worktree` / `OPENSACRED_WORKTREE` when run from another directory), ignoring stale records whose process has
exited, so parallel worktrees never drive each other's games.

Example
  cargo run --release -p opensacred-game -- --remote --hidden --mute --settings <scratch>/settings.toml --log-file <scratch>/game.log
  uv run python -I tools/game/remote.py wait-state menu            # the game is up, on its menu
  uv run python -I tools/game/remote.py exec "new-game --class mage"
  uv run python -I tools/game/remote.py wait-ready                 # loaded, the hero animating, the sectors in place
  uv run python -I tools/game/remote.py exec "go +6,+2"
  uv run python -I tools/game/remote.py exec --json "creatures 10"   # the creatures as JSON (docs/12 §2)
  uv run python -I tools/game/remote.py click 960 540              # as the player clicks the ground there
  uv run python -I tools/game/remote.py key Escape                 # the pause's menu
  uv run python -I tools/game/remote.py screenshot <scratch>/shot.png
  uv run python -I tools/game/remote.py state
  uv run python -I tools/game/remote.py logs --after 120
  uv run python -I tools/game/remote.py wait-log "strike: .*hit" --after 120
  uv run python -I tools/game/remote.py events --kinds fight,quest --after 40
  uv run python -I tools/game/remote.py wait-event fight death type=76      # the next goblin warrior's death
  uv run python -I tools/game/remote.py exec quit
  uv run python -I tools/game/remote.py --port 15703 shell         # a line a command: "cell 3296,2528", ":state", ":quit"

Expected output: `exec` prints the command's lines (`--json` its JSON output, a command without one its lines as
a JSON array); `state` the overlay's lines (`--json` the snapshot); `logs` a
record a line, `sequence seconds LEVEL target: message`; `events` an event a line, `seq time kind name {fields}`, the
time the game's in seconds; `wait-ready` and `wait-state` print the state they waited for, `wait-log` and
`wait-event` their record; an error goes to the standard error with the exit code 1. `shell` reads lines until
`:quit` or the input's end: a line is a command of the game, a line starting with `:` one of this client's own
(`:help` lists them; `:json on` prints the commands' JSON from then on), and an error ends the line rather than the
shell. Dependencies: the standard library.
"""
import argparse, json, os, re, shlex, sys, tempfile, time, urllib.error, urllib.request
from pathlib import Path

HOST = '127.0.0.1'
PORT = 15702
# Where worktree games record their ports (#1397, #5873), as crates/opensacred-game's remote.rs writes them:
# `wt-<hash>.port`, the game's port, pid and worktree root in JSON.
RECORDS = os.path.join(os.environ.get('LOCALAPPDATA') or tempfile.gettempdir(), 'OpenSacred', 'remote')
# The kinds of the game's events (crates/opensacred-game's events.rs).
EVENT_KINDS = ['fight', 'quest', 'clip', 'streaming', 'command']
# A record line in opensacred-game's log file (`crates/opensacred-game/src/journal.rs`, Record::line).
LOG_RECORD = re.compile(r'^\s*(\d+\.\d+)\s+(ERROR|WARN|INFO|DEBUG|TRACE)\s+(\S+):(?:\s(.*))?$')


def read_log_file(path):
    """Parses a game log file (`journal.rs`, Record::line) into dicts with `seconds`, `level`, `target`, `message`.
    Returns an empty list when `path` does not exist."""
    if not path or not os.path.exists(path):
        return []
    records = []
    with open(path, encoding='utf-8', errors='replace', newline='') as f:
        for raw in f:
            line = raw.rstrip('\r\n')
            matched = LOG_RECORD.match(line)
            if matched:
                records.append({
                    'seconds': float(matched[1]),
                    'level': matched[2],
                    'target': matched[3],
                    'message': matched[4] or '',
                })
            elif records and line.startswith('          '):
                records[-1]['message'] += '\n' + line[10:]
    return records


def _log_allowed(record, allow):
    target = record.get('target', '')
    message = record.get('message', '')
    for rule in allow:
        if callable(rule):
            if rule(record):
                return True
        else:
            prefix, pattern = rule
            if (not prefix or target.startswith(prefix)) and re.search(pattern, message):
                return True
    return False


def audit_logs(records, allow_errors=(), allow_warnings=()):
    """Splits log records (`opensacred/logs` JSON or `read_log_file`) into `(errors, warnings)` excluding any records
    matched by `allow_errors` / `allow_warnings` (callables `record -> bool` or `(target_prefix, regex)` tuples)."""
    errors, warnings = [], []
    for record in records:
        level = str(record.get('level', '')).upper()
        if level == 'ERROR':
            if not _log_allowed(record, allow_errors):
                errors.append(record)
        elif level == 'WARN':
            if not _log_allowed(record, allow_warnings):
                warnings.append(record)
    return errors, warnings


def format_log_record(record):
    """One-line summary of a log record for test reports."""
    msg = str(record.get('message', '')).splitlines()[0] if record.get('message') else ''
    return f"{record.get('level', '')} {record.get('target', '')}: {msg}"


def format_log_audit(errors, warnings, limit=10):
    """Concise lines summarizing unexpected log errors and warnings."""
    out = []
    if errors:
        out.append(f'ERROR logs ({len(errors)}):')
        for record in errors[:limit]:
            out.append(f'  {format_log_record(record)}')
        if len(errors) > limit:
            out.append(f'  ... and {len(errors) - limit} more ERROR records')
    if warnings:
        out.append(f'WARN logs ({len(warnings)}):')
        for record in warnings[:limit]:
            out.append(f'  {format_log_record(record)}')
        if len(warnings) > limit:
            out.append(f'  ... and {len(warnings) - limit} more WARN records')
    return out


def coverage_args(path):
    """CLI arguments passing `--coverage FILE` to `opensacred-game` when `path` is set, else an empty list."""
    if not path:
        return []
    full = os.path.abspath(path)
    parent = os.path.dirname(full)
    if parent:
        os.makedirs(parent, exist_ok=True)
    return ['--coverage', full]


def read_coverage_ron(path):
    """Reads a `--coverage FILE` RON map (`BTreeMap<String, BTreeSet<String>>`) into `{category: set(ids)}`."""
    if not path or not os.path.exists(path):
        return {}
    with open(path, encoding='utf-8', newline='') as f:
        text = f.read()
    # Strip line comments outside strings, then convert RON map/list syntax into JSON.
    tokens = re.findall(r'"(?:\\.|[^"\\])*"|//[^\n]*|[{}\[\]:,]', text)
    cleaned = [tok for tok in tokens if not tok.startswith('//')]
    # Remove trailing commas before `]` or `}`.
    out = []
    for idx, tok in enumerate(cleaned):
        if tok == ',' and idx + 1 < len(cleaned) and cleaned[idx + 1] in (']', '}'):
            continue
        out.append(tok)
    if not out:
        return {}
    parsed = json.loads(''.join(out))
    if not isinstance(parsed, dict):
        raise ValueError(f'{path}: expected RON map of categories')
    return {str(k): set(str(v) for v in vs) for k, vs in parsed.items()}


def write_coverage_ron(path, counts):
    """Writes `{category: iterable(ids)}` in `opensacred-game`'s pretty RON format with LF line ends."""
    full = os.path.abspath(path)
    parent = os.path.dirname(full)
    if parent:
        os.makedirs(parent, exist_ok=True)
    if not counts:
        text = '{}\n'
    else:
        parts = ['{']
        for category in sorted(counts):
            ids = sorted(counts[category])
            if not ids:
                parts.append(f'    {json.dumps(category)}: [],')
            else:
                parts.append(f'    {json.dumps(category)}: [')
                for item in ids:
                    parts.append(f'        {json.dumps(item)},')
                parts.append('    ],')
        parts.append('}')
        text = '\n'.join(parts) + '\n'
    with open(full, 'w', encoding='utf-8', newline='') as f:
        f.write(text)


def merge_coverage_report(path, report):
    """Merges the `run` ids from a JSON `coverage` command report into the RON file at `path`."""
    counts = read_coverage_ron(path)
    for entry in (report or {}).get('categories', []):
        name = entry.get('category')
        ids = entry.get('run') or []
        if name and ids:
            counts.setdefault(name, set()).update(str(item) for item in ids)
    write_coverage_ron(path, counts)
    return counts


def start_live_coverage(port, path):
    """Turns coverage counting on for an already-running `opensacred-game` when `path` is set."""
    if not path:
        return
    call(port, 'opensacred/exec', {'line': 'coverage on'})


def flush_live_coverage(port, path):
    """Reads JSON coverage from an already-running `opensacred-game` and merges it into `path`."""
    if not path:
        return None
    report = call(port, 'opensacred/exec', {'line': 'coverage', 'format': 'json'})['output']
    return merge_coverage_report(path, report)


def fnv1a(data):
    """FNV-1a of 64 bits, as the game hashes a worktree root."""
    value = 0xcbf29ce484222325
    for byte in data:
        value = ((value ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    return value


def record_key(worktree):
    """The name of a worktree's record for a game started in `worktree`: `wt-` followed by the hash of the normalized
    worktree root, in lower case with backslashes and no trailing separator on Windows, as the game makes it."""
    text = str(worktree)
    if os.name == 'nt':
        text = text.replace('/', '\\').lower()
        trimmed = text.rstrip('\\')
        text = trimmed + '\\' if trimmed.endswith(':') else trimmed
    else:
        trimmed = text.rstrip('/')
        text = '/' if not trimmed and text.startswith('/') else trimmed
    return f'wt-{fnv1a(text.encode("utf-8")):016x}'


def worktree_root(directory=None):
    """The root of the Git checkout or linked worktree containing `directory` (or `OPENSACRED_WORKTREE`, else cwd),
    found by walking ancestors for `.git`; None outside any Git checkout."""
    start = directory or os.environ.get('OPENSACRED_WORKTREE') or os.getcwd()
    path = Path(os.path.abspath(start))
    for candidate in (path, *path.parents):
        if (candidate / '.git').exists():
            return str(candidate)
    return None


def pid_alive(pid):
    """Whether a process with `pid` is still running."""
    if not isinstance(pid, int) or pid <= 0:
        return False
    if os.name != 'nt':
        try:
            os.kill(pid, 0)
            return True
        except ProcessLookupError:
            return False
        except PermissionError:
            return True
    import ctypes
    from ctypes import wintypes
    kernel32 = ctypes.windll.kernel32
    handle = kernel32.OpenProcess(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
    if not handle:
        return False
    try:
        code = wintypes.DWORD()
        return bool(kernel32.GetExitCodeProcess(handle, ctypes.byref(code))) and code.value == 259  # STILL_ACTIVE
    finally:
        kernel32.CloseHandle(handle)


def read_record(path):
    """A game's record of its port, or None when it cannot be read."""
    try:
        with open(path, encoding='utf-8') as f:
            record = json.load(f)
    except (OSError, ValueError):
        return None
    return record if isinstance(record, dict) and isinstance(record.get('port'), int) else None


def game_port(directory=None, records=RECORDS, alive=pid_alive):
    """The port of the game to drive when no --port is given, and where it was found: the live record of the game
    started in `directory`'s worktree (or `OPENSACRED_WORKTREE`, else cwd's worktree), else 15702. A stale record
    whose process has exited is removed."""
    if directory is None:
        env_dir = os.environ.get('OPENSACRED_WORKTREE')
        target = worktree_root(env_dir) if env_dir else worktree_root()
        if target is None and env_dir:
            target = os.path.abspath(env_dir)
    else:
        target = worktree_root(directory) or str(directory)
    if not target:
        return PORT, None
    own = os.path.join(records, record_key(target) + '.port')
    record = read_record(own)
    if not record:
        return PORT, None
    pid = record.get('pid')
    if isinstance(pid, int) and not alive(pid):
        try:
            os.remove(own)
        except OSError:
            pass
        return PORT, None
    return record['port'], f"this worktree's game in {record.get('dir')} (pid {pid})"


def call(port, method, params=None):
    """Calls `method` with `params` and returns its result; raises RuntimeError with the game's message on an error,
    ConnectionError when nothing listens."""
    body = json.dumps({'jsonrpc': '2.0', 'id': 1, 'method': method, 'params': params}).encode()
    request = urllib.request.Request(f'http://{HOST}:{port}/', data=body,
                                     headers={'Content-Type': 'application/json'})
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            answer = json.load(response)
    except urllib.error.URLError as e:
        raise ConnectionError(f'no game on {HOST}:{port}: {e.reason}') from e
    if 'error' in answer:
        raise RuntimeError(answer['error'].get('message', answer['error']))
    return answer.get('result')


def lines(snapshot):
    """The overlay's lines of a snapshot, as the game's `state` command prints them."""
    head = f"{snapshot.get('name', 'OpenSacred')} {snapshot['version']}"
    if snapshot.get('gpu'):
        head += f" | {snapshot['gpu']}"
    if snapshot.get('window'):
        width, height, mode = snapshot['window']
        head += f' | {width}x{height} {mode}'
    if snapshot.get('seed') is not None:
        head += f" | seed {snapshot['seed']}"
        game = snapshot.get('game_seed')
        if game is not None and game != snapshot['seed']:
            head += f' game {game}'
    out = [head, f"{snapshot['fps']:6.1f} fps {snapshot['frame_ms']:6.2f} ms  slowest {snapshot['slowest_ms']:6.2f} ms  "
                 f"{snapshot['state']}"]
    process = snapshot.get('process')
    if process:
        line = (f"process {process['pid']} " + ('running' if process['running'] else f"ended ({process['exit_code']})")
                + f", {snapshot['frames']} frames, {'focused' if snapshot.get('focused') else 'not focused'} as it believes")
        if snapshot.get('rect'):
            line += ', window at {},{}'.format(*snapshot['rect'][:2]) + f" ({snapshot['place']})"
        if snapshot.get('refusals'):
            line += f", {snapshot['refusals']} calls refused"
        out.append(line)
    ui = snapshot.get('ui')
    if ui and ui.get('point'):
        # The original's interface (#1340): the mouse's point and the one before, which a click is tested at.
        line = 'ui point {},{} before {},{}'.format(*ui['point'], *ui['before'])
        if ui.get('holds'):
            kind = 'item' if ui['holds']['kind'] == 1 else f"kind {ui['holds']['kind']}"
            line += f" holds {kind} {ui['holds']['id']}"
        if ui.get('under'):
            line += ' under ' + ' > '.join(ui['under'])
        if ui.get('under_before') and ui['under_before'] != ui.get('under'):
            line += ' (before: ' + (' > '.join(ui['under_before']) or 'none') + ')'
        if ui.get('focus'):
            line += f" focus {ui['focus']}"
        out.append(line)
    hero = snapshot.get('hero')
    if hero:
        place = 'ground' if not hero.get('inside') else 'inside {},{}:{}'.format(*hero['inside'])
        line = (f"hero cell {hero['cell'][0]},{hero['cell'][1]} sector {hero['sector'][0]},{hero['sector'][1]} "
                f"{place}, {hero['gait']}, {'moving' if hero['moving'] else 'standing'}")
        if hero.get('target'):
            line += ' to {},{}'.format(*hero['target'])
            if hero.get('onto'):
                line += f" {hero['onto']}"
        out.append(line)
    world = []
    if snapshot.get('clock'):
        world.append(f"{snapshot['clock'][0]} {snapshot['clock'][1]}")
    if snapshot.get('difficulty'):
        # The game's difficulty by its name, the original's host's from its snapshot (#4612).
        world.append(f"difficulty {snapshot['difficulty']}")
    if snapshot.get('zoom') is not None:
        world.append(f"zoom {snapshot['zoom']:.2f}")
    if snapshot.get('sectors'):
        world.append(f"sectors {snapshot['sectors'][0]} +{snapshot['sectors'][1]}")
    if snapshot.get('cursor'):
        glowing = ' glowing' if snapshot.get('glowing') else ''
        world.append(f"cursor {snapshot['cursor']}{glowing}")
    if world:
        out.append('  '.join(world))
        out.append(f"NPCs {snapshot['npcs']}  objects {snapshot['objects']}  entities {snapshot['entities']}"
                   + ('' if snapshot['ready'] else '  not ready'))
        if snapshot.get('nearest'):
            current, most, level = snapshot['nearest']
            out.append(f'nearest creature  health {current}/{most}  level {level}')
        if snapshot.get('experience'):
            level, experience = snapshot['experience']
            gold = f"  gold {snapshot['gold']}" if snapshot.get('gold') is not None else ''
            if snapshot.get('health'):
                current, most = snapshot['health']
                out.append(f'hero level {level}  health {current}/{most}  experience {experience}{gold}')
            else:
                out.append(f'hero level {level}  experience {experience}{gold}')
    return out


def polled(port):
    """The port to poll: `port`, or where it is a function, the port it finds now, as a session's game records its
    port only as it starts (#1442)."""
    return port() if callable(port) else port


def wait(port, timeout, done, what):
    """Polls the state until `done(snapshot)`, through the game's start too, for at most `timeout` seconds; `port` may
    be a function that finds the port anew at each poll (`polled`)."""
    start = time.monotonic()
    while True:
        try:
            snapshot = call(polled(port), 'opensacred/state')
            if done(snapshot):
                return snapshot
        except ConnectionError:
            snapshot = None
        if time.monotonic() - start > timeout:
            state = snapshot['state'] if snapshot else 'no game'
            raise TimeoutError(f'{what} not reached in {timeout:g} s ({state})')
        time.sleep(0.25)


def wait_log(port, pattern, after, timeout):
    """Polls the log from record `after` on until a record's `target: message` matches the regular expression; `port`
    may be a function that finds the port anew at each poll (`polled`)."""
    expression = re.compile(pattern)
    start = time.monotonic()
    while True:
        try:
            for record in call(polled(port), 'opensacred/logs', {'after': after}):
                after = record['sequence'] + 1
                if expression.search(f"{record['target']}: {record['message']}"):
                    return record
        except ConnectionError:
            pass
        if time.monotonic() - start > timeout:
            raise TimeoutError(f'no record matching {pattern!r} in {timeout:g} s')
        time.sleep(0.25)


def matches(event, fields):
    """Whether the event has each of `fields`, `name=value` pairs: the value as JSON writes it, a string's without its
    quotes (`attacker=12v1`, `missed=false`, `sector=[50,39]`)."""
    for pair in fields:
        key, _, want = pair.partition('=')
        if key not in event:
            return False
        value = event[key]
        if (value if isinstance(value, str) else json.dumps(value, separators=(',', ':'))) != want:
            return False
    return True


def wait_event(port, kind, name, fields, after, timeout):
    """Polls the game's events of `kind` from the number `after` on, from the next one where it is None, until one
    named `name` has `fields` (`matches`); `port` may be a function that finds the port anew at each poll."""
    start = time.monotonic()
    while True:
        try:
            if after is None:
                after = call(polled(port), 'opensacred/events', {'limit': 0})['last'] + 1
            for event in call(polled(port), 'opensacred/events', {'after': after, 'kinds': [kind]})['events']:
                after = event['seq'] + 1
                if event['name'] == name and matches(event, fields):
                    return event
        except ConnectionError:
            pass
        if time.monotonic() - start > timeout:
            raise TimeoutError(f'no event {kind} {name} {" ".join(fields)} in {timeout:g} s'.rstrip())
        time.sleep(0.25)


def screenshot(port, path, timeout):
    """Asks for the next frame and waits until its file is written whole."""
    path = os.path.abspath(path)
    if os.path.exists(path):
        os.remove(path)
    call(port, 'opensacred/screenshot', {'path': path})
    start, size = time.monotonic(), -1
    while time.monotonic() - start < timeout:
        if os.path.exists(path):
            now = os.path.getsize(path)
            if now > 0 and now == size:
                return path
            size = now
        time.sleep(0.2)
    raise TimeoutError(f'{path} not written in {timeout:g} s')


def execute(port, line, as_json=False):
    """Runs a command of the game and prints its lines, or with `as_json` its JSON output (docs/10 §8), which for a
    command without one of its own is its lines as a JSON array."""
    if as_json:
        print(json.dumps(call(port, 'opensacred/exec', {'line': line, 'format': 'json'})['output'], indent=2))
    else:
        print('\n'.join(call(port, 'opensacred/exec', {'line': line})['output']))


def add_commands(sub):
    """The client's commands, for the command line and for the shell's lines that start with `:`."""
    p = sub.add_parser('exec', help='run a command of the game (help lists them)')
    p.add_argument('line')
    p.add_argument('--json', action='store_true',
                   help="its JSON output, whose fields the command's help names; a command without one its lines")
    p = sub.add_parser('state', help="the game's state: the overlay's values")
    p.add_argument('--json', action='store_true', help='the snapshot as JSON')
    p = sub.add_parser('wait-ready', help='wait for a game played, its hero animating, its sectors in place')
    p.add_argument('--timeout', type=float, default=120)
    p = sub.add_parser('wait-state', help='wait for the state: menu, loading, game or paused')
    p.add_argument('state', choices=['menu', 'loading', 'game', 'paused'])
    p.add_argument('--timeout', type=float, default=120)
    p = sub.add_parser('key', help='press and release a key: F11, Escape, Enter, R, Backquote, ArrowUp, …, '
                                   'or keys held together: Control+V')
    p.add_argument('name')
    p.add_argument('--hold', type=int, help='frames the key is held (1 by default)')
    p = sub.add_parser('type', help='type text, as into the console')
    p.add_argument('text')
    p = sub.add_parser('move', help='move the cursor to a pixel of the window')
    p.add_argument('x', type=float)
    p.add_argument('y', type=float)
    p = sub.add_parser('click', help='click a pixel of the window')
    p.add_argument('x', type=float)
    p.add_argument('y', type=float)
    p.add_argument('--button', choices=['left', 'right', 'middle'], default='left')
    p.add_argument('--hold', type=int, default=2, help='frames the button is held')
    p.add_argument('--double', action='store_true',
                   help="a double click, the second press the double click's message (the original's driver alone)")
    p = sub.add_parser('wheel', help='turn the wheel by lines, up positive')
    p.add_argument('lines', type=float)
    p = sub.add_parser('screenshot', help='save the next frame to a PNG and wait for it')
    p.add_argument('path')
    p.add_argument('--timeout', type=float, default=30)
    p = sub.add_parser('logs', help="the log's records")
    p.add_argument('--after', type=int, help='from this sequence number on (0; in the shell, from the last shown)')
    p = sub.add_parser('wait-log', help="wait for a record of the log whose 'target: message' matches a regular "
                                        "expression, and print it")
    p.add_argument('pattern')
    p.add_argument('--after', type=int, help='from this sequence number on (0; in the shell, from the last shown)')
    p.add_argument('--timeout', type=float, default=60)
    p = sub.add_parser('events', help="the game's events (docs/10 §8): fight, quest and streaming as remote control "
                                      "starts, clip and command after the game's command `events on clip` or "
                                      "`events on command`")
    p.add_argument('--after', type=int, default=0, help='from this number on (0)')
    p.add_argument('--kinds', type=lambda text: text.split(','), default=[],
                   help='the kinds, comma-separated: fight, quest, clip, streaming, command (all)')
    p = sub.add_parser('wait-event', help="wait for an event of the game of a kind and a name whose fields are those "
                                          "given, and print it")
    p.add_argument('kind', choices=EVENT_KINDS)
    p.add_argument('name', help='strike, hit, death, experience; set-up, triggered, won, lost, finished; begun, '
                                'ended; spawned, dropped; ran, failed')
    p.add_argument('fields', nargs='*', metavar='FIELD=VALUE', help='a field and its value as JSON writes it, a '
                                                                    "string's without its quotes")
    p.add_argument('--after', type=int, help='from this number on (the next event)')
    p.add_argument('--timeout', type=float, default=60)
    p = sub.add_parser('call', help='any method of the protocol, with JSON parameters')
    p.add_argument('method')
    p.add_argument('params', nargs='?', default=None)


def record_line(record):
    return f"{record['sequence']} {record['seconds']:9.3f} {record['level']:<5} {record['target']}: {record['message']}"


def event_line(event):
    fields = {key: value for key, value in event.items() if key not in ('seq', 'time', 'kind', 'name')}
    return (f"{event['seq']} {event['time']:9.3f} {event['kind']} {event['name']} "
            f"{json.dumps(fields, separators=(',', ':'))}")


def run(port, args, after=0, waited=None):
    """Does one of the client's commands; `after` is where `logs` and `wait-log` start without `--after`, and the
    waits poll `waited` where it is given, else `port`. Gives the sequence number after the last record printed, or
    `after`."""
    waited = port if waited is None else waited
    if args.what == 'exec':
        execute(port, args.line, args.json)
    elif args.what == 'state':
        snapshot = call(port, 'opensacred/state')
        print(json.dumps(snapshot, indent=2) if args.json else '\n'.join(lines(snapshot)))
    elif args.what == 'wait-ready':
        print('\n'.join(lines(wait(waited, args.timeout, lambda s: s['ready'], 'a ready game'))))
    elif args.what == 'wait-state':
        print('\n'.join(lines(wait(waited, args.timeout, lambda s: s['state'] == args.state, args.state))))
    elif args.what == 'key':
        params = {'key': args.name}
        if args.hold is not None:
            params['hold'] = args.hold
        call(port, 'opensacred/input', params)
    elif args.what == 'type':
        call(port, 'opensacred/input', {'text': args.text})
    elif args.what == 'move':
        call(port, 'opensacred/input', {'move': [args.x, args.y]})
    elif args.what == 'click':
        params = {'click': [args.x, args.y], 'button': args.button, 'hold': args.hold}
        if args.double:
            params['double'] = True
        call(port, 'opensacred/input', params)
    elif args.what == 'wheel':
        call(port, 'opensacred/input', {'wheel': args.lines})
    elif args.what == 'screenshot':
        print(screenshot(port, args.path, args.timeout))
    elif args.what == 'logs':
        for record in call(port, 'opensacred/logs', {'after': after if args.after is None else args.after}):
            print(record_line(record))
            after = record['sequence'] + 1
    elif args.what == 'wait-log':
        record = wait_log(waited, args.pattern, after if args.after is None else args.after, args.timeout)
        print(record_line(record))
        after = record['sequence'] + 1
    elif args.what == 'events':
        for event in call(port, 'opensacred/events', {'after': args.after, 'kinds': args.kinds})['events']:
            print(event_line(event))
    elif args.what == 'wait-event':
        print(event_line(wait_event(waited, args.kind, args.name, args.fields, args.after, args.timeout)))
    elif args.what == 'call':
        params = json.loads(args.params) if args.params else None
        print(json.dumps(call(port, args.method, params), indent=2))
    return after


class LineError(Exception):
    """A shell's line that cannot run: its message, or None once argparse has printed what it had to say."""


class LineParser(argparse.ArgumentParser):
    """Parses the shell's own commands: an error or `--help` ends the line, never the shell."""

    def error(self, message):
        raise LineError(f'{self.prog}: {message}')

    def exit(self, status=0, message=None):
        if message:
            print(message, file=sys.stderr, end='')
        raise LineError(None)


def shell_parser():
    parser = LineParser(prog=':', add_help=False, description="The shell's own commands, each after a ':'.")
    sub = parser.add_subparsers(dest='what', required=True, parser_class=LineParser, metavar='COMMAND')
    add_commands(sub)
    p = sub.add_parser('follow', help="print the log's records after each line, from now on: on or off (off at the "
                                      "start)")
    p.add_argument('switch', choices=['on', 'off'])
    p = sub.add_parser('json', help="print the commands' JSON output rather than their lines, from now on: on or "
                                    "off (off at the start)")
    p.add_argument('switch', choices=['on', 'off'])
    sub.add_parser('help', help="these commands; a line without ':' is a command of the game, whose own help lists "
                                "them")
    sub.add_parser('quit', aliases=['exit'], help='end the shell, leaving the game running (also Ctrl+Z or Ctrl+D)')
    return parser


def words(line):
    """A line's words as the game's commands split them (#368): blanks part them, quotes keep blanks within one, and a
    backslash is a plain character, so that a Windows path takes either separator."""
    lexer = shlex.shlex(line, posix=True)
    lexer.whitespace_split = True
    lexer.escape = ''
    return list(lexer)


def complain(message):
    """Prints to the standard error after what the standard output holds, so that a piped script keeps its order."""
    sys.stdout.flush()
    print(message, file=sys.stderr, flush=True)


def last_record(port):
    """The sequence number after the log's last record, or 0 when nothing answers."""
    try:
        records = call(port, 'opensacred/logs', {'after': 0})
    except (ConnectionError, RuntimeError):
        return 0
    return records[-1]['sequence'] + 1 if records else 0


def shell(port):
    """Reads lines until `:quit` or the input's end: a line is a command of the game, one starting with `:` a command
    of this client; an error, a lost connection or Ctrl+C ends the line, not the shell."""
    parser = shell_parser()
    interactive = sys.stdin.isatty()
    try:
        name = call(port, 'opensacred/state').get('name', 'OpenSacred')
    except (ConnectionError, RuntimeError) as e:
        complain(f'error: {e}; the next line tries again')
        name = str(port)
    if interactive:
        print(f"{name} on {HOST}:{port}: a line runs a command of the game (help lists them), "
              f"':help' the shell's own, ':quit' ends the shell")
    after, follow, as_json = last_record(port), False, False
    while True:
        try:
            line = input(f'{name}> ' if interactive else '').strip()
        except EOFError:
            break
        except KeyboardInterrupt:
            print()
            continue
        if not line or line.startswith('#'):
            continue
        if not interactive:
            print(f'> {line}', flush=True)
        try:
            if not line.startswith(':'):
                execute(port, line, as_json)
            else:
                args = parser.parse_args(words(line[1:]))
                if args.what in ('quit', 'exit'):
                    break
                if args.what == 'help':
                    parser.print_help()
                elif args.what == 'follow':
                    follow = args.switch == 'on'
                    if follow:
                        after = last_record(port)
                elif args.what == 'json':
                    as_json = args.switch == 'on'
                else:
                    after = run(port, args, after)
            if follow:
                # opensacred-game logs each command it runs and its output under `remote`, printed above already.
                for record in call(port, 'opensacred/logs', {'after': after}):
                    if record['target'] != 'remote':
                        print(record_line(record))
                    after = record['sequence'] + 1
        except LineError as e:
            if e.args[0]:
                complain(f'error: {e.args[0]}')
        except (ConnectionError, RuntimeError, TimeoutError, ValueError) as e:
            complain(f'error: {e}')
        except KeyboardInterrupt:
            complain('interrupted')


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('--port', type=int,
                        help=f"the game's port: by default this worktree's game's (#1397, #5873), else {PORT}")
    parser.add_argument('--worktree', default=os.environ.get('OPENSACRED_WORKTREE'),
                        help="worktree directory whose game to drive (else OPENSACRED_WORKTREE or cwd's worktree)")
    sub = parser.add_subparsers(dest='what', required=True)
    add_commands(sub)
    sub.add_parser('shell', help="read lines until ':quit': a command of the game each, or with ':' one of this "
                                 "client's own (:help)")
    args = parser.parse_args()
    found = None
    given = args.port is not None
    try:
        if not given:
            args.port, found = game_port(args.worktree)
        if args.what == 'shell':
            shell(args.port)
            return
        # A worktree's game that has not recorded its port yet, as it starts, is looked for anew at each poll of a
        # wait (#1442).
        waited = None if given or found else (lambda: game_port(args.worktree)[0])
        run(args.port, args, waited=waited)
    except ConnectionError as e:
        stale = f' (the record of {found}: a game ended by force leaves it)' if found else ''
        print(f'error: {e}{stale}', file=sys.stderr)
        sys.exit(1)
    except (RuntimeError, TimeoutError) as e:
        print(f'error: {e}', file=sys.stderr)
        sys.exit(1)


if __name__ == '__main__':
    main()
