#!/usr/bin/env python3
"""The host of the original's driver (#448, docs/03 §3.8): starts the developer's own Sacred.exe under Frida in the
background and serves its remote control, as opensacred-game serves its own (docs/10 §8).

Purpose: agent sessions see how the running original behaves without disturbing the maintainer. The host checks
`Sacred.exe` against the manifest, sets the keys of `Settings.cfg` it needs, spawns the game suspended with its
working directory the installation, loads `agent.js` and resumes the game once every guard of the maintainer's desktop
is in place (else it kills it). The game lives in a job object that kills it when the host's handle closes, and the
agent ends it when the host's heartbeat stops. One original runs on the machine: while the host runs it records its
holder (optional `--holder`, plus the branch, worktree and host pid) in `%LOCALAPPDATA%\\OpenSacred\\original-holder.json`,
and a host started meanwhile refuses, naming that holder (#1398). The host serves JSON-RPC 2.0 over HTTP on 127.0.0.1 with the game's
own methods: `opensacred/state`, `opensacred/screenshot {path}`, `opensacred/logs {after}`, `opensacred/exec {line}`
and `opensacred/input` (a key, text, a move, a click or the wheel), and with its own `original/trace` and
`original/untrace`. `tools/game/remote.py --port 15703` is its client. Frames, logs and traces stay on this machine
(docs/08 §3).
With `--interactive` the maintainer plays it instead (#551): full screen through dgVoodoo2 on a monitor, scaled with its
proportions kept, the maintainer's own mouse and keyboard reaching it while its window has the foreground.

Example
  uv run python -I tools/original/host.py --log-file <scratch>/original.log          # in the background
  uv run python -I tools/original/host.py --interactive                              # the maintainer's play
  uv run python -I tools/game/remote.py --port 15703 shell                            # its commands by hand
  uv run python -I tools/game/remote.py --port 15703 state
  uv run python -I tools/game/remote.py --port 15703 screenshot <scratch>/menu.png
  uv run python -I tools/game/remote.py --port 15703 exec quit

Expected output: the log's records, a line each, `sequence seconds LEVEL target: message`; the exit code is the
game's. Dependencies: frida, Pillow (pyproject.toml); Windows.
"""
import argparse, atexit, ctypes, hashlib, http.server, json, os, queue, re, signal, struct, subprocess, sys, tempfile
import threading, time
from ctypes import wintypes

import frida
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
# OriginalGame/, else the GOG installation that the registry names (#1556).
sys.path.insert(0, os.path.join(ROOT, 'tools', 'common'))
import installation  # noqa: E402
MANIFEST = os.path.join(ROOT, 'docs', 'manifest-gog-2.28.txt')
AGENT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'agent.js')
WIDTH, HEIGHT = 1024, 768

# The original's menus, in the window's pixels (1024 x 768), recorded on 2026-10-21 (#450).
MAIN_ANCARIA = (512, 287)       # the main menu's "Ancaria Campaign"
# The heroes' creature types (docs/02 §6.1) by the driver's names of the classes, as a pedestal's summary names its
# class: the choice of the hero's pedestals hold the classes in the Ancaria campaign's modes 0 and 1, the heroes of
# save/ in its import's mode 7 (docs/re/menus.md, "The choice's controls").
HEROES = {'seraphim': 1, 'gladiator': 2, 'mage': 3, 'dark-elf': 4, 'wood-elf': 5, 'vampiress': 6, 'dwarf': 8,
          'daemon': 9}
CLASSES = {kind: name for name, kind in HEROES.items()}
DIFFICULTIES = ['bronze', 'silver', 'gold', 'platinum', 'niobium']
HERO_SLOTS = 8                  # the choice's pedestals, the slots of save/Hero00.pax to Hero07.pax
HERO_FILE = re.compile(r'hero(\d\d)\.pax', re.IGNORECASE)
# A hero file (docs/02 §9): its table of 16 slots of (tag, offset, size) at 0x100, and its summary, the section 0xC3,
# stored as it is: the level and the class its first two u32, the wins of six difficulties a byte each from 0xED.
AMH_TABLE, AMH_SLOTS, AMH_SUMMARY, SUMMARY_WINS = 0x100, 16, 0xC3, 0xED
# The two heroes that the GOG installation ships in save/ (their SHA-256, as opensacred-convert's heroes reads
# them), which `export` never writes over.
SHIPPED_HEROES = {'d66a82a06c1d935a5c83e0ff48b0e96cf6b7ddfae17adeb4b5b3cbbd408db392',
                  '63a064c23a61c93579c946af7840a449e4126c9ef5d2469840e056258aaacd57'}
# The levels that the choice offers a new hero of a class, bronze and silver: its click gives the difficulty's list
# the highest 1 (0x70CACA, for 0x710190); an imported hero's wins open more (docs/re/fight.md, "What opens the levels").
NEW_HERO_LEVELS = 2
# The difficulty's list (docs/re/menus.md, "The choice of the hero", #4474): a press within the 36 columns right of its
# bar opens it (0x730280), its round button's middle this far right of the bar; its rows' middles, a row a level from
# bronze; a press chooses the row that the list's last drawing found under the cursor (0x72FCD0), which the driver
# waits to read before it presses.
LIST_BUTTON = 18
LIST_FIRST_ROW, LIST_ROW_STEP = 38, 22   # bronze's row's middle under the bar's top, and a row's step (seen, #4474)
SAVED_HEROES_MODES = (4, 5, 6, 7)   # the choice's modes whose pedestals hold the heroes of save/
IMPORT_MODE, EXPORT_MODE = 7, 5     # the choice's modes of the Ancaria campaign's import and of a game's export
# The busy dialog (`DEFAULT_BUSYDLG`, docs/re/menus.md, "The busy dialog"), which asks before the menu over the game's
# Quit and before an export writes over a hero: its first button, OK.
QUIT_WINDOW, QUIT_OK = 'DEFAULT_BUSYDLG', 'first'
OVERWRITE_WINDOW, OVERWRITE_OK = 'DEFAULT_BUSYDLG', 'first'
# The first window of a new game, of a height that depends on its text: Enter is its OK, and its Skip Tutorial and the
# tutorial's first tip's No more Tips are green words found on a frame, in these columns.
DREAM_SKIP_TUTORIAL = (540, 680)
TIP_NO_MORE = (560, 700)
MAIN_LOAD = (512, 415)          # the main menu's "Load Game"
MENU_SAVE = (512, 346)          # the menu over a game (Escape): "Save Game", which saves and loads
SAVES_LOAD, SAVES_SAVE = (866, 302), (866, 367)
SAVES_CONFIRM = (422, 440)      # OK of "Load game?" and of "Overwrite the old savegame?"
SAVES_UP, SAVES_DOWN = (734, 347), (734, 655)   # the list's arrows, a row a click; it keeps where it was scrolled
SAVES_ROWS = 3                  # rows shown: the saves by their number, then one empty
SAVES_NAME = lambda row: (455, 324 + 137 * row)    # a row's name field
SAVES_PICTURE = lambda row: (135, 360 + 137 * row)  # a row's picture, which picks it
SAVES_QUICK_PICTURE = (136, 112)   # the quick save's picture, above the list (docs/re/menus.md, "The saves' window")
SAVE_NETWORK_OFFSET = 0x2C      # the header's network flag: the list of a game of one player shows the saves of 0
SAVE_NAME_OFFSET = 0x500        # the save's name in save/GAMEnn.PAK, a C string
SAVE_NAME = re.compile(r'[A-Za-z0-9 _.-]{1,24}')
FPU_PRECISION = {0: '24 bits', 1: 'reserved', 2: '53 bits', 3: '64 bits'}   # the x87 control word's bits 8 and 9


def single(value):
    """A float of the original as the shortest decimal that reads back as the same float (#589): 1.4300001, not 1.43."""
    if float(value).is_integer() and abs(value) < 1e15:
        return str(int(value))
    exact = struct.pack('<f', value)
    for digits in range(6, 10):
        text = f'{value:.{digits}g}'
        if struct.pack('<f', float(text)) == exact:
            return text
    return repr(value)


def entered(marks):
    """A creature's marks of a sector's Enter (#1103): `enter fill` for FillSector's maker's, which the exit handler
    keeps while the creature lives, `enter` for the object's alone, which it destroys; nothing for none."""
    maker, object_mark = marks
    return ' enter fill' if maker else ' enter' if object_mark else ''


def parse_new_game(rest):
    """`new-game`'s options, or a ValueError: a difficulty above the levels that the choice offers a new hero is
    refused (#4474) unless the hero is imported (`--import SLOT`, #4614), whose wins the choice's list follows, and an
    imported hero takes no class and no name, which its file holds."""
    parser = argparse.ArgumentParser(prog='new-game', add_help=False, exit_on_error=False)
    parser.add_argument('--class', dest='hero', choices=list(HEROES))
    parser.add_argument('--import', dest='slot', type=int, choices=range(HERO_SLOTS))
    parser.add_argument('--difficulty', choices=DIFFICULTIES, default='bronze')
    parser.add_argument('--name')
    parser.add_argument('--skip-tutorial', action='store_true')
    parser.add_argument('--leave-open', action='store_true')
    try:
        options, unknown = parser.parse_known_args(rest.split())
    except (argparse.ArgumentError, SystemExit) as e:
        raise ValueError(f'new-game: {e}') from None
    if unknown:
        raise ValueError(f"new-game: unknown {' '.join(unknown)}")
    if options.slot is not None:
        if options.hero is not None or options.name is not None:
            raise ValueError('new-game: an imported hero keeps the class and the name of its file: no --class or '
                             '--name with --import')
        return options
    options.hero = options.hero or 'seraphim'
    if DIFFICULTIES.index(options.difficulty) >= NEW_HERO_LEVELS:
        raise ValueError(f'new-game: the choice offers a new hero {offered(NEW_HERO_LEVELS)} alone, not '
                         f'{options.difficulty}: a higher level opens to an imported hero by its wins (--import SLOT)')
    return options


def parse_export(rest):
    """`export`'s options, or a ValueError: the slot of save/HeroNN.pax and whether a hero there may be written over
    (#4614)."""
    parser = argparse.ArgumentParser(prog='export', add_help=False, exit_on_error=False)
    parser.add_argument('slot', type=int, choices=range(HERO_SLOTS))
    parser.add_argument('--overwrite', action='store_true')
    try:
        return parser.parse_args(rest.split())
    except (argparse.ArgumentError, SystemExit) as e:
        raise ValueError(f'export SLOT [--overwrite]: {e}') from None


def parse_win(rest):
    """`win`'s difficulties, or a ValueError: one level, or `all`, bronze to niobium, as the console's `win` takes
    them (0x615550, #4614)."""
    word = rest.strip().lower()
    if word == 'all':
        return list(range(len(DIFFICULTIES)))
    if word in DIFFICULTIES:
        return [DIFFICULTIES.index(word)]
    raise ValueError(f"win {'|'.join(DIFFICULTIES)}|all")


def list_row(rect, level):
    """The middle of the difficulty list's row of a level, under the combo box's bar of the rectangle `rect`."""
    x, y, w, _ = rect
    return (x + w // 2, y + LIST_FIRST_ROW + LIST_ROW_STEP * level)


def choice_control(choice, name):
    """The choice of the hero's own control (a panel's control or a pedestal) of that name or second name, as the
    agent reads it, or a RuntimeError (#4613)."""
    for control in choice.get('controls', []):
        if name.lower() in ((control['name'] or '').lower(), (control.get('alias') or '').lower()):
            return control
    raise RuntimeError(f'the choice has no control {name} (ui lists them)')


def class_pedestal(choice, hero):
    """The pedestal of a class on the Ancaria campaign's choice, by its summary's class, or a RuntimeError."""
    for control in choice.get('controls', []):
        if control.get('slot') is not None and control.get('hero_class') == HEROES[hero]:
            return control
    raise RuntimeError(f'no pedestal holds the {hero}')


def hero_summary(data):
    """A hero file's summary (save/HeroNN.pax, docs/02 §9): its level, class and wins of each of six difficulties,
    from its section 0xC3, stored as it is; or None where the file holds none."""
    if len(data) < AMH_TABLE + AMH_SLOTS * 12 or data[:3] != b'AMH':
        return None
    for slot in range(AMH_SLOTS):
        tag, offset, size = struct.unpack_from('<III', data, AMH_TABLE + 12 * slot)
        if tag == AMH_SUMMARY and offset + SUMMARY_WINS + 6 <= len(data):
            level, kind = struct.unpack_from('<II', data, offset)
            return {'level': level, 'class': kind, 'wins': list(data[offset + SUMMARY_WINS:offset + SUMMARY_WINS + 6])}
    return None


def offered(levels):
    """The levels that a difficulty's list of `levels` rows offers, in words: `bronze and silver`."""
    names = DIFFICULTIES[:max(1, levels)]
    return names[0] if len(names) == 1 else ', '.join(names[:-1]) + ' and ' + names[-1]


def middle(rect):
    """The middle pixel of a control's rectangle `[x, y, width, height]`, where a player's click on it falls."""
    x, y, w, h = rect
    return (x + w // 2, y + h // 2)


def control_line(node):
    """A control of `ui`'s list in words: its name, its second name (a tooltip's key, a pedestal's slot), class,
    rectangle, its field in its window or the manager, and `greyed` where it takes no press (#1340, #4613)."""
    x, y, w, h = node['rect']
    alias = f" ({node['alias']})" if node.get('alias') else ''
    field = f" +{node['field']:#x}" if node.get('field') is not None else ''
    greyed = ' greyed' if node.get('enabled') is False else ''
    return f"{node['name'] or '(no name)'}{alias} {node['class']} {x},{y} {w}x{h}{field}{greyed}"


def find_control(windows, window, control):
    """The control shown within a window named `window`, at any depth, whose name or second name is `control`, or whose
    field in its window is (`+0x39c`), the last one found where several are; None for none (#1340, #4613)."""
    wanted = control.lower()
    found = []

    def matches(node):
        field = node.get('field')
        return ((node['name'] or '').lower() == wanted or (node.get('alias') or '').lower() == wanted
                or (field is not None and wanted == f'+{field:#x}'))

    def search(node, within):
        within = within or (node['name'] or '').lower() == window.lower()
        if within and matches(node):
            found.append(node)
        for child in node['children']:
            search(child, within)
    for top in windows:
        search(top, False)
    return found[-1] if found else None


def won(wins):
    """A hero's wins of each difficulty in words, `silver 1, platinum 2`, or `none`."""
    named = [f'{DIFFICULTIES[d] if d < len(DIFFICULTIES) else d} {n}' for d, n in enumerate(wins) if n]
    return ', '.join(named) or 'none'


def hero_words(summary):
    """A hero file's summary in words: `the dwarf of level 29, who won silver 1`."""
    if summary is None:
        return 'no summary'
    return (f"the {CLASSES.get(summary['class'], summary['class'])} of level {summary['level']}, who won "
            f"{won(summary['wins'])}")


def choice_lines(choice):
    """`ui`'s lines of the choice of the hero: its mode and figure chosen, its difficulty's list, and the heroes on its
    pedestals while it shows the saved ones (#4474, #4613)."""
    lines = [f"the choice: mode {choice['mode']}, figure {choice['figure']}"]
    c = choice.get('combo')
    if c is not None:
        x, y, w, h = c['rect']
        chosen = 'none' if c['chosen'] is None else DIFFICULTIES[c['chosen']] \
            if c['chosen'] < len(DIFFICULTIES) else c['chosen']
        lines.append(f"the choice's difficulty: {c['class']} {x},{y} {w}x{h}, "
                     f"{'shown' if c['shown'] else 'hidden'}, {offered(c['levels'])} offered, {chosen} chosen, "
                     f"{'open, the row ' + str(c['hovered']) + ' under the cursor' if c['open'] else 'closed'}")
    if choice['mode'] in SAVED_HEROES_MODES:
        for p in choice.get('controls', []):
            if p.get('slot') is not None and p['level']:
                lines.append(f"pedestal{p['slot']}: {CLASSES.get(p['hero_class'], p['hero_class'])} of level "
                             f"{p['level']}, won {won(p['wins'])}")
    return lines

# The world's commands (#451). A cell that the scripts' Teleport takes for the end of the game (sdk_ENGINE_TP) is
# refused; the interface's bar covers the window's bottom, where a click would not reach the ground.
FINAL_CELL = (0x189C, 0x591)
GROUND_BOTTOM = 650
CELL_LINE = re.compile(r'^\s*(\+|-)?(\d+)\s*,\s*(\+|-)?(\d+)\s*$')
# A cell's nature, the high nibble of its ground byte, by the client's own debug names (docs/02 §5.2), and what the
# low nibble makes of it (docs/re/movement.md).
NATURES = ['none', 'DESERT', 'ARCTIC', 'WALD', 'GRASS', 'SUMPF', 'LAVA', 'BRIDGE', 'DUNGEON', 'WATERA', 'WATERB',
           'STONEROAD', 'KIESROAD', 'IND-STONE', 'IND-WOOD', 'KIES']
NIBBLES = {1: 'a mass', 2: 'a wall or water', 3: 'a teleport', 5: 'a stair up 1', 6: 'a stair down 1', 7: 'a stair up 2',
           8: 'a stair down 2', 9: 'an entrance', 10: 'an exit'}

# The keys of Settings.cfg the host sets before each start, and nothing else (#448, decision 2).
SETTINGS = {'FULLSCREEN': '0', 'SHOWMOVIE': '0'}
VOLUMES = {'MUSICVOLUME': '0', 'SFXVOLUME': '0', 'VOICEVOLUME': '0'}
# With --mute the game plays its sounds at the installation's volumes, for the sound traces, and the agent mutes the
# process's audio session in Windows' mixer (#3944).
MUTED_VOLUMES = {'MUSICVOLUME': '64', 'SFXVOLUME': '64', 'VOICEVOLUME': '64'}
# The volumes that the host replaced, which --sound writes back (#1383), else the installation's: kept outside the
# installation, where the host writes only the game's own files (docs/03 §3.8), with the volumes it wrote last.
KEPT_VOLUMES = os.path.join(os.environ.get('LOCALAPPDATA') or tempfile.gettempdir(), 'OpenSacred',
                            'original-volumes.json')
# The original's holder while a host runs (#1398): one original runs on the machine, as every worktree takes the one
# installation (docs/03 §3.5, §3.8), and a host that finds the record of a live host refuses, naming its holder.
HOLDER = os.path.join(os.environ.get('LOCALAPPDATA') or tempfile.gettempdir(), 'OpenSacred', 'original-holder.json')
# A record younger than this whose file cannot be read yet is being written by a host that starts now.
HOLDER_WRITING = 5.0
# The keys of dgVoodoo.conf the host sets before each start (#551). In the maintainer's play the game runs full screen
# (FULLSCREEN 1), which dgVoodoo2 makes a window of the monitor's size with the game's 1024 x 768 scaled into it, its
# proportions kept, and no display mode changed; the game's own window mode cannot be scaled, as its flip copies the
# window's whole client rectangle from a back buffer of 1024 x 768. Else dgVoodoo2's defaults.
DGVOODOO_PLAY = {'FullscreenAttributes': 'fake', 'ScalingMode': 'stretched_ar', 'WindowedAttributes': ''}
DGVOODOO_BACKGROUND = {'FullscreenAttributes': '', 'ScalingMode': 'unspecified', 'WindowedAttributes': ''}

kernel32 = ctypes.WinDLL('kernel32', use_last_error=True)
kernel32.OpenProcess.restype = wintypes.HANDLE
kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
kernel32.CreateJobObjectW.restype = wintypes.HANDLE
kernel32.CreateJobObjectW.argtypes = [wintypes.LPVOID, wintypes.LPCWSTR]
kernel32.SetInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, wintypes.LPVOID, wintypes.DWORD]
kernel32.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
kernel32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
kernel32.WaitForSingleObject.restype = wintypes.DWORD
kernel32.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
kernel32.TerminateProcess.argtypes = [wintypes.HANDLE, wintypes.UINT]
kernel32.CloseHandle.argtypes = [wintypes.HANDLE]

PROCESS_TERMINATE, PROCESS_SET_QUOTA, PROCESS_QUERY_LIMITED_INFORMATION, SYNCHRONIZE = 0x1, 0x100, 0x1000, 0x100000
JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x2000
JOB_OBJECT_EXTENDED_LIMIT_INFORMATION = 9
WAIT_OBJECT_0 = 0
STILL_ACTIVE = 259

wtsapi32 = ctypes.WinDLL('wtsapi32', use_last_error=True)
wtsapi32.WTSQuerySessionInformationW.argtypes = [wintypes.HANDLE, wintypes.DWORD, ctypes.c_int,
                                                 ctypes.POINTER(wintypes.LPWSTR), ctypes.POINTER(wintypes.DWORD)]
wtsapi32.WTSQuerySessionInformationW.restype = wintypes.BOOL
wtsapi32.WTSFreeMemory.argtypes = [wintypes.LPVOID]
WTS_CURRENT_SESSION, WTS_CONNECT_STATE, WTS_DISCONNECTED = 0xFFFFFFFF, 8, 4


def session_disconnected():
    """Whether this Windows session is disconnected, its console another's: the original then finds no display
    device and crashes as it starts (#4311)."""
    buffer, size = wintypes.LPWSTR(), wintypes.DWORD()
    if not wtsapi32.WTSQuerySessionInformationW(None, WTS_CURRENT_SESSION, WTS_CONNECT_STATE, ctypes.byref(buffer),
                                                ctypes.byref(size)):
        return False
    try:
        return ctypes.cast(buffer, ctypes.POINTER(ctypes.c_int)).contents.value == WTS_DISCONNECTED
    finally:
        wtsapi32.WTSFreeMemory(buffer)


def exit_status(code):
    """The game's exit code as `os._exit` takes it: a crash's NTSTATUS (as 0xC0000005) is a DWORD above a C int's
    range, passed on as the same 32 bits signed (#4311)."""
    return code - (1 << 32) if code >= 1 << 31 else code


def code_text(code):
    """The game's exit code for the journal, an NTSTATUS in hexadecimal too."""
    return f'{code} (0x{code:08X})' if code >= 1 << 31 else str(code)


class BasicLimits(ctypes.Structure):
    _fields_ = [('PerProcessUserTimeLimit', ctypes.c_int64), ('PerJobUserTimeLimit', ctypes.c_int64),
                ('LimitFlags', wintypes.DWORD), ('MinimumWorkingSetSize', ctypes.c_size_t),
                ('MaximumWorkingSetSize', ctypes.c_size_t), ('ActiveProcessLimit', wintypes.DWORD),
                ('Affinity', ctypes.c_size_t), ('PriorityClass', wintypes.DWORD), ('SchedulingClass', wintypes.DWORD)]


class ExtendedLimits(ctypes.Structure):
    _fields_ = [('BasicLimitInformation', BasicLimits), ('IoInfo', ctypes.c_uint64 * 6),
                ('ProcessMemoryLimit', ctypes.c_size_t), ('JobMemoryLimit', ctypes.c_size_t),
                ('PeakProcessMemoryUsed', ctypes.c_size_t), ('PeakJobMemoryUsed', ctypes.c_size_t)]


def alive(pid):
    """Whether a process of this pid runs."""
    handle = kernel32.OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, pid)
    if not handle:
        return False
    try:
        code = wintypes.DWORD()
        return bool(kernel32.GetExitCodeProcess(handle, ctypes.byref(code))) and code.value == STILL_ACTIVE
    finally:
        kernel32.CloseHandle(handle)


def checkout_branch(root):
    """The branch of the worktree at `root`, or None."""
    try:
        done = subprocess.run(['git', '-C', root, 'rev-parse', '--abbrev-ref', 'HEAD'], capture_output=True,
                              text=True, encoding='utf-8', timeout=10)
    except (OSError, subprocess.TimeoutExpired):
        return None
    return done.stdout.strip() or None if done.returncode == 0 else None


def holder_record(holder, interactive):
    """This host's record as the original's holder: the optional label given, the branch and the worktree the host runs
    from, the host's pid and the time."""
    return {'holder': holder or ('the maintainer (--interactive)' if interactive else None),
            'branch': checkout_branch(ROOT), 'worktree': ROOT, 'pid': os.getpid(), 'since': time.time()}


def read_holder(path):
    """The holder's record at `path`, or None when there is none or it cannot be read."""
    try:
        with open(path, encoding='utf-8') as f:
            record = json.load(f)
    except (OSError, ValueError):
        return None
    return record if isinstance(record, dict) and isinstance(record.get('pid'), int) else None


def holding(record):
    """A holder's record in words: who and from where."""
    if record.get('holder'):
        who = record['holder']
        keys = ('branch', 'worktree')
    elif record.get('branch'):
        who = f"branch {record['branch']}"
        keys = ('worktree',)
    else:
        who = 'a host given no --holder'
        keys = ('worktree',)
    details = [f'{key} {record[key]}' for key in keys if record.get(key)]
    details.append(f"host pid {record['pid']}")
    return f"{who} ({', '.join(details)})"


def held_for(record):
    """How long a holder's record has held the original, in words."""
    minutes = max(0, int((time.time() - float(record.get('since') or time.time())) // 60))
    return f'{minutes} min'


def claim(record, path):
    """Record `record` at `path` as the original's holder, refusing while the host of another record runs; a record
    whose host is gone is stale and taken over."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    for _ in range(3):
        try:
            fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL)
        except FileExistsError:
            held = read_holder(path)
            if held is None:
                try:
                    if time.time() - os.path.getmtime(path) < HOLDER_WRITING:
                        raise SystemExit('error: another host is taking the original right now; one original runs '
                                         'at a time')
                except FileNotFoundError:
                    continue
            elif held['pid'] != record['pid'] and alive(held['pid']):
                raise SystemExit(f'error: the original is held by {holding(held)} for {held_for(held)}; one original '
                                 'runs at a time: wait until that host finishes')
            try:
                os.remove(path)
            except FileNotFoundError:
                pass
            continue
        with os.fdopen(fd, 'w', encoding='utf-8', newline='') as f:
            json.dump(record, f, indent=2)
            f.write('\n')
        return
    raise SystemExit(f'error: cannot record the original\'s holder in {path}')


def release(record, path):
    """Remove the holder's record at `path` while it is still `record`."""
    held = read_holder(path)
    if held is not None and held.get('pid') == record['pid'] and held.get('since') == record['since']:
        try:
            os.remove(path)
        except FileNotFoundError:
            pass


class Journal:
    """The host's and the agent's records, numbered from 0, also printed and written to the log file."""

    def __init__(self, path):
        self.start = time.monotonic()
        self.records = []
        self.lock = threading.Lock()
        self.file = open(path, 'a', encoding='utf-8', newline='') if path else None

    def push(self, level, target, message):
        with self.lock:
            record = {'sequence': len(self.records), 'seconds': time.monotonic() - self.start, 'level': level,
                      'target': target, 'message': message}
            self.records.append(record)
            line = f"{record['sequence']} {record['seconds']:9.3f} {level:<5} {target}: {message}"
            print(line, flush=True)
            if self.file:
                self.file.write(line + '\n')
                self.file.flush()

    def since(self, after):
        with self.lock:
            return self.records[max(0, after):]


def sha256(path):
    digest = hashlib.sha256()
    with open(path, 'rb') as f:
        for block in iter(lambda: f.read(1 << 20), b''):
            digest.update(block)
    return digest.hexdigest()


def check_executable(game_dir):
    """Sacred.exe must be the manifest's, as for the oracle (docs/03 §3.4)."""
    expected = None
    with open(MANIFEST, encoding='utf-8') as f:
        for line in f:
            digest, _, name = line.strip().partition('  ')
            if name == 'Sacred.exe':
                expected = digest
    exe = os.path.join(game_dir, 'Sacred.exe')
    if not os.path.isfile(exe):
        raise SystemExit(f'error: {exe} not found')
    actual = sha256(exe)
    if actual != expected:
        raise SystemExit(f'error: {exe} is not the GOG 2.28 build of the manifest (SHA-256 {actual})')
    return exe


def choose_volumes(found, sound, muted, kept):
    """The three volumes a start writes, and what the host keeps after it (#1383).

    `found` are the volumes of Settings.cfg, `kept` what the host kept: `volumes`, those it replaced, and `written`,
    those it wrote last. Volumes found that the host did not write, and not all 0, are the maintainer's: a silent or a
    muted start keeps them before it replaces them, and `sound` leaves them; else `sound` writes the kept ones back,
    or the installation's 64 where none were kept."""
    kept = dict(kept)
    own = found == kept.get('written') or all(value == '0' for value in found.values())
    if not own:
        kept['volumes'] = dict(found)
    if sound:
        volumes = dict(found) if not own else dict(kept.get('volumes') or MUTED_VOLUMES)
    else:
        volumes = dict(MUTED_VOLUMES if muted else VOLUMES)
    kept['written'] = volumes
    return volumes, kept


def read_kept(path):
    """The volumes that the host kept, none where the file is missing or unreadable."""
    try:
        with open(path, encoding='utf-8') as f:
            kept = json.load(f)
    except (OSError, ValueError):
        return {}
    return kept if isinstance(kept, dict) else {}


def write_kept(path, kept):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w', encoding='utf-8', newline='') as f:
        f.write(json.dumps(kept, indent=2, sort_keys=True) + '\n')


def set_settings(game_dir, sound, muted, interactive, journal, kept_path=KEPT_VOLUMES):
    """Sets FULLSCREEN (1 in the maintainer's play through dgVoodoo2, else 0), SHOWMOVIE and the three volumes in
    Settings.cfg (0; the game's 64 when `muted`; with `sound` the maintainer's, which the host kept as it replaced
    them, `choose_volumes`); keeps every other line."""
    path = os.path.join(game_dir, 'Settings.cfg')
    with open(path, 'rb') as f:
        text = f.read().decode('latin-1')
    lines = text.split('\r\n')
    found = {}
    for line in lines:
        key, sep, value = line.partition(':')
        if sep and key.strip() in VOLUMES:
            found[key.strip()] = value.strip()
    kept = read_kept(kept_path)
    volumes, kept_after = choose_volumes(found, sound, muted, kept)
    if kept_after != kept:
        write_kept(kept_path, kept_after)
        if kept_after.get('volumes') != kept.get('volumes'):
            journal.push('INFO', 'host', f"the volumes kept for --sound: {kept_after['volumes']} ({kept_path})")
    wanted = dict(SETTINGS, **volumes)
    if interactive:
        wanted['FULLSCREEN'] = '1'
    changed = []
    for i, line in enumerate(lines):
        key, sep, value = line.partition(':')
        key = key.strip()
        if sep and key in wanted:
            if value.strip() != wanted[key]:
                lines[i] = f'{key} : {wanted[key]}'
                changed.append(f'{key} {value.strip()} -> {wanted[key]}')
            del wanted[key]
    if wanted:
        at = len(lines) - 1 if lines and lines[-1] == '' else len(lines)
        for key, value in wanted.items():
            lines.insert(at, f'{key} : {value}')
            at += 1
            changed.append(f'{key} -> {value} (added)')
    if changed:
        with open(path, 'wb') as f:
            f.write('\r\n'.join(lines).encode('latin-1'))
        journal.push('INFO', 'host', 'Settings.cfg: ' + ', '.join(changed))


def set_dgvoodoo(game_dir, interactive, journal):
    """Sets the window's keys of dgVoodoo2's dgVoodoo.conf beside Sacred.exe (docs/03 §3.8), keeping every other line;
    the maintainer's play needs dgVoodoo2, the background runs do not."""
    path = os.path.join(game_dir, 'dgVoodoo.conf')
    if not (os.path.isfile(path) and os.path.isfile(os.path.join(game_dir, 'DDraw.dll'))):
        if interactive:
            raise SystemExit(f'error: --interactive needs dgVoodoo2 beside Sacred.exe: DDraw.dll, D3DImm.dll and '
                             f'dgVoodoo.conf in {game_dir} (docs/03 §3.8)')
        return
    with open(path, 'rb') as f:
        text = f.read().decode('latin-1')
    changed = []
    for key, value in (DGVOODOO_PLAY if interactive else DGVOODOO_BACKGROUND).items():
        line = re.compile(rf'(?m)^({key}\s*=)[ \t]*([^\r\n]*)')
        found = line.search(text)
        if found is None:
            raise SystemExit(f'error: {path} has no key {key}')
        if found.group(2).strip() != value:
            text = text[:found.start()] + f'{found.group(1)} {value}' + text[found.end():]
            changed.append(f'{key} {found.group(2).strip() or "(empty)"} -> {value or "(empty)"}')
    if changed:
        with open(path, 'wb') as f:
            f.write(text.encode('latin-1'))
        journal.push('INFO', 'host', 'dgVoodoo.conf: ' + ', '.join(changed))


class Host:
    def __init__(self, args, journal):
        self.args = args
        self.journal = journal
        self.game_dir = os.path.realpath(args.game_dir)
        self.pid = None
        self.process = None
        self.job = None
        self.session = None
        self.script = None
        self.agent = None
        self.shots = queue.Queue()  # the paths asked for, in order
        self.ended = threading.Event()
        self.exit_code = None
        # Whether a `quit` asked the game to end, after which its own end's faults are told apart (#3183).
        self.quitting = False
        self.fatal = None
        self.scripted = None  # what the host clicks through now, as `new-game`

    # --- Start ---------------------------------------------------------------------------------------------------

    def start(self):
        exe = check_executable(self.game_dir)
        self.journal.push('INFO', 'host', 'Sacred.exe matches the manifest')
        device = frida.get_local_device()
        running = [p.pid for p in device.enumerate_processes() if p.name.lower() == 'sacred.exe']
        if running:
            raise SystemExit(f'error: a Sacred.exe runs already (pid {running[0]}) under no host that recorded its '
                             'holder; one original runs at a time')
        if session_disconnected():
            raise SystemExit("error: this Windows session is disconnected (its console is another user's): the "
                             'original would find no display device and crash as it starts; run it once the session '
                             'is connected again (#4311)')
        set_dgvoodoo(self.game_dir, self.args.interactive, self.journal)
        set_settings(self.game_dir, self.args.sound, self.args.mute, self.args.interactive, self.journal)
        with open(self.args.agent, encoding='utf-8') as f:
            source = f.read()
        self.pid = frida.spawn([exe] + self.args.arg, cwd=self.game_dir)
        self.journal.push('INFO', 'host', f'spawned Sacred.exe suspended, pid {self.pid}')
        try:
            self.enter_job()
            self.session = frida.attach(self.pid)
            self.session.on('detached', self.on_detached)
            self.script = self.session.create_script(source, name='agent')
            self.script.on('message', self.on_message)
            self.script.load()
            self.agent = self.script.exports_sync
            report = self.agent.init({'place': self.args.place, 'heartbeatTimeout': 5000,
                                      'gameLog': not self.args.no_game_log, 'muted': self.args.mute,
                                      'interactive': self.args.interactive, 'monitor': self.args.monitor})
            missing = [name for name, ok in report['guards'].items() if not ok]
            if missing:
                raise RuntimeError(f'guards not in place: {", ".join(missing)}')
            self.journal.push('INFO', 'host', f"guards in place ({report['arch']}): {', '.join(report['guards'])}")
        except Exception as e:
            self.journal.push('ERROR', 'host', f'the agent failed, the game is killed: {e}')
            self.kill(1)
            raise SystemExit(1)
        threading.Thread(target=self.heartbeat, daemon=True).start()
        frida.resume(self.pid)
        self.journal.push('INFO', 'host', 'resumed')
        threading.Thread(target=self.watch, daemon=True).start()

    def enter_job(self):
        """The game never outlives the host: its job kills it when the host's handle closes."""
        access = PROCESS_TERMINATE | PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE
        self.process = kernel32.OpenProcess(access, False, self.pid)
        if not self.process:
            raise RuntimeError(f'OpenProcess failed: {ctypes.get_last_error()}')
        self.job = kernel32.CreateJobObjectW(None, None)
        if not self.job:
            raise RuntimeError(f'CreateJobObjectW failed: {ctypes.get_last_error()}')
        limits = ExtendedLimits()
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        if not kernel32.SetInformationJobObject(self.job, JOB_OBJECT_EXTENDED_LIMIT_INFORMATION,
                                                ctypes.byref(limits), ctypes.sizeof(limits)):
            raise RuntimeError(f'SetInformationJobObject failed: {ctypes.get_last_error()}')
        if not kernel32.AssignProcessToJobObject(self.job, self.process):
            raise RuntimeError(f'AssignProcessToJobObject failed: {ctypes.get_last_error()}')
        self.journal.push('INFO', 'host', 'the game is in a job that ends with the host')

    def heartbeat(self):
        while not self.ended.is_set():
            started = time.monotonic()
            try:
                self.agent.heartbeat()
            except Exception:
                pass
            took = time.monotonic() - started
            if took > 0.5:
                self.journal.push('DEBUG', 'host', f'the heartbeat took {took:.2f} s')
            self.ended.wait(1)

    def watch(self):
        while kernel32.WaitForSingleObject(self.process, 500) != WAIT_OBJECT_0:
            pass
        code = wintypes.DWORD()
        kernel32.GetExitCodeProcess(self.process, ctypes.byref(code))
        self.exit_code = code.value
        self.journal.push('INFO', 'host', f'the game exited with code {code_text(code.value)}')
        self.ended.set()

    def kill(self, code):
        # A muted run's audio session unmuted first, which Windows would keep for the next run (#3944).
        if self.args.mute and self.agent is not None:
            try:
                self.agent.unmute()
            except Exception:
                pass
        if self.process:
            kernel32.TerminateProcess(self.process, code)
        elif self.pid:
            try:
                frida.kill(self.pid)
            except Exception:
                pass

    # --- The agent's messages ------------------------------------------------------------------------------------

    def on_message(self, message, data):
        if message['type'] == 'error':
            self.journal.push('ERROR', 'agent', message.get('stack') or message.get('description'))
            return
        payload = message['payload']
        kind = payload.get('type')
        if kind == 'log':
            self.journal.push(payload['level'], 'agent', payload['message'])
        elif kind == 'game':
            self.journal.push('INFO', 'game', payload['message'])
        elif kind == 'trace':
            self.journal.push('INFO', 'trace', f"{payload['name']}: {payload['message']}")
        elif kind == 'fatal':
            self.fatal = payload['message']
            self.journal.push('ERROR', 'agent', f"the game is ended: {payload['message']}")
        elif kind == 'shot':
            threading.Thread(target=self.convert_shot, args=(payload['file'], payload['frame']), daemon=True).start()

    def on_detached(self, reason, crash):
        self.journal.push('WARN' if reason != 'process-terminated' else 'INFO', 'host', f'detached: {reason}')
        if crash is not None:
            self.journal.push('ERROR', 'host', f'crash: {crash.summary}')

    def convert_shot(self, file, frame):
        try:
            path = self.shots.get_nowait()
        except queue.Empty:
            self.journal.push('WARN', 'host', f'a screenshot nobody asked for: {file}')
            return
        tga = os.path.join(self.game_dir, file.replace('\\', os.sep).lstrip('.' + os.sep))
        try:
            with Image.open(tga) as image:
                rgb = image.convert('RGB')
            partial = path + '.partial'
            rgb.save(partial, 'PNG')
            os.replace(partial, path)
            self.journal.push('INFO', 'host', f'screenshot of frame {frame}: {path}')
        except Exception as e:
            self.journal.push('ERROR', 'host', f'the screenshot {tga} could not be converted: {e}')
            return
        if not self.args.keep_captures:
            self.remove_capture(tga)

    def remove_capture(self, tga):
        """Removes the capture the host asked for once the game's own thread has written its JPEG beside it."""
        jpeg = os.path.splitext(tga)[0] + '.jpg'
        size, deadline = -1, time.monotonic() + 15
        while time.monotonic() < deadline:
            if os.path.exists(jpeg):
                now = os.path.getsize(jpeg)
                if now > 0 and now == size:
                    break
                size = now
            time.sleep(0.5)
        for path in (tga, jpeg):
            try:
                os.remove(path)
            except OSError:
                pass

    # --- The methods ---------------------------------------------------------------------------------------------

    def state(self):
        running = not self.ended.is_set()
        agent = {}
        if running and self.agent is not None:
            try:
                agent = self.agent.state()
            except Exception as e:
                agent = {'error': str(e)}
        rect = agent.get('rect')
        snapshot = {
            'name': 'Sacred', 'version': '2.28 (GOG)',
            'state': 'ended' if not running else agent.get('screen', 'starting') if agent.get('frames') else 'starting',
            'ready': running and agent.get('screen') == 'game' and self.scripted is None,
            'scripted': self.scripted,
            'fps': agent.get('fps', 0), 'frame_ms': agent.get('frame_ms', 0), 'slowest_ms': agent.get('slowest_ms', 0),
            'window': [rect[2] - rect[0], rect[3] - rect[1], 'windowed'] if rect else None,
            'process': {'pid': self.pid, 'running': running, 'exit_code': self.exit_code},
            'frames': agent.get('frames', 0),
            'focused': agent.get('focused'),
            'rect': rect,
            'place': 'interactive' if self.args.interactive else self.args.place,
            'player_has_window': agent.get('player_has_window'),
            'refusals': agent.get('refusals', 0),
            'flip_error': agent.get('flip_error', 0),
            'muted': agent.get('muted'),
            'cursor': agent.get('cursor'),
            'npcs': 0, 'objects': 0, 'entities': 0,
        }
        if running and agent.get('frames'):
            try:
                snapshot['ui'] = self.agent.ui(False)
            except Exception as e:
                snapshot['ui_error'] = str(e).splitlines()[0]
        if running and agent.get('screen') in ('game', 'paused'):
            try:
                world = self.agent.world('snapshot', {})
            except Exception as e:
                world = None
                snapshot['world_error'] = str(e)
            if world:
                snapshot.update(self.world_fields(world))
        return snapshot

    @staticmethod
    def world_fields(world):
        """The world's snapshot of the agent in the fields of opensacred-game's state."""
        fields = {'npcs': world['creatures'], 'objects': world['objects'], 'entities': world['objects'],
                  'zoom': world['zoom']}
        if isinstance(world.get('difficulty'), int) and 0 <= world['difficulty'] < len(DIFFICULTIES):
            fields['difficulty'] = DIFFICULTIES[world['difficulty']]
        if world.get('clock'):
            fields['clock'] = [world['clock']['time'], world['clock']['phase']]
            fields['day_rates'] = world['clock']['rates']
        hero = world.get('hero')
        if hero:
            x, y = hero['cell']
            fields['hero'] = {
                'cell': [x, y], 'sector': [x >> 6, y >> 6],
                'inside': [x >> 6, y >> 6, hero['floor']] if hero['inside'] else None,
                'target': None, 'onto': None,
                'gait': 'run' if hero['gait'] == 2 else 'walk', 'moving': hero['action'][0] == 1,
            }
            fields['health'] = [hero['health'], hero['most']]
            fields['experience'] = [hero['level'], hero['experience']]
            fields['gold'] = hero['gold']
            fields['hero_state'] = {'id': hero['id'], 'type': hero['type'], 'ai': hero['ai'], 'action': hero['action']}
        nearest = world.get('nearest')
        if nearest:
            fields['nearest'] = [nearest['health'], nearest['most'], nearest['level']]
            fields['nearest_creature'] = nearest
        return fields

    def screenshot(self, params):
        path = os.path.abspath(params['path'])
        if self.ended.is_set():
            raise RuntimeError('the game has ended')
        self.shots.put(path)
        self.agent.screenshot()
        return None

    def input(self, params):
        """The player's input, as opensacred-game's `opensacred/input` takes it (the window's pixels, 1024 x 768)."""
        if self.ended.is_set():
            raise RuntimeError('the game has ended')
        allowed = {'key', 'text', 'move', 'click', 'button', 'hold', 'double', 'wheel'}
        unknown = set(params or {}) - allowed
        if unknown:
            raise ValueError(f"unknown fields: {', '.join(sorted(unknown))}")
        self.agent.input(params)
        return None

    def logs(self, params):
        return self.journal.since(int((params or {}).get('after', 0)))

    def exec(self, params):
        line = params['line'].strip()
        word, _, rest = line.partition(' ')
        if word == 'help':
            return {'output': [
                'help: these lines',
                'new-game [--class CLASS | --import SLOT] [--difficulty LEVEL] [--name NAME] '
                '[--skip-tutorial|--leave-open]: from the main menu, a new game of the Ancaria campaign, of a new hero '
                '(classes: ' + ', '.join(HEROES) + '; the Seraphim by default) on bronze or silver (bronze by default), '
                "or of save/'s hero SLOT (heroes lists them) imported, on any level its wins open; the level chosen "
                "in the choice's list; its first window and the tutorial's first tip closed unless --leave-open "
                'leaves them to ui press; then wait-ready',
                "export SLOT [--overwrite]: in a game, the hero exported through the Esc menu into save/'s hero SLOT "
                '(0 to 7), its wins with it; a slot that holds a hero only with --overwrite, never the shipped two',
                "main-menu: in a game, back to the main menu through the Esc menu's quit, unsaved",
                "heroes: save/'s heroes, their slots, files, classes, levels and wins",
                "win LEVEL|all: a win of the level (bronze to niobium) or of each counted, as the console's win counts "
                'it, so that an export carries it; wins: the wins counted',
                "save NAME: in a game, saves through the original's menu into the save of that name, or a new one",
                'load NAME: from the main menu or a game, loads the save of that name; then wait-ready',
                'saves: the saves of save/, their files and names',
                'creatures [RADIUS]: the creatures within RADIUS cells of the hero (20 by default), the nearest first',
                "stats [ID]: a creature's stats, the hero's by default: its attributes, A and D, each kind's damage "
                'and resistance with their multipliers (each float exact), its attack speed and its health',
                "fpu: the x87 control word and its precision on the render thread's frame, where the commands run, "
                "and in the latest stats' recomputation and strike, with their threads",
                'cell X,Y [FLOOR]: the hero onto that cell (on the ground, or a building\'s floor), or the nearest one '
                'it may stand on, as the scripts teleport a player',
                'sector X,Y: the hero into that sector, near its middle',
                "cell-info [X,Y|+DX,+DY]: what a cell is, the hero's by default: on the ground and on each floor of "
                "the building there, its flags, ground byte and heights, whether it may be walked on and whether the "
                "hero may stand there, the height it stands at, a door's trigger, and the objects in it",
                'time HH:MM: the clock; day-speed DAY [NIGHT]: its rates (1 by default, 0 stops it)',
                'zoom Z: the view\'s zoom, 0.5 to 2 (the game settles on 0.5, 1 or 2)',
                'point X,Y: the window\'s pixel of a cell at its height on the hero\'s level (the ground or its '
                "floor), for click; point #ID: an object's own pixel, an item's on the ground (a click takes it up)",
                'go X,Y or go +DX,+DY: the hero walks there, by a click on the cell\'s pixel',
                'god [on|off]: the hero takes no damage, or takes it again; without a switch, toggles',
                "heal [ID] [--to N]: a creature's health to its most, or to N (at most its most), the hero's by default",
                "hire ID: the creature hired as the hero's follower, as a script's SetNPCState of 0x4B hires it",
                "effect EFFECT VALUE [--whole N] [--seconds S] [--art A] [--id ID]: an effect on a creature's stats, the "
                "hero's by default, through the original's own 0x582D50 (60 s by default); then its stats",
                "arts [ID]: a creature's combat arts, the hero's by default; arts learn ART [LEVELS]: the hero learns "
                'ART or rises in it by LEVELS (1), as that many runes teach it; arts ready: every art of the hero '
                "ready at once; arts use ART: the hero's art starts its regeneration as a use of it does, its time "
                'added to every art of its kind; arts select ART: the art put on the right mouse button',
                "skills [ID]: a creature's skill slots (each one's skill, base and the items' bonus), its skill "
                "points and skills to learn, the hero's by default; skills learn SKILL [BASE]: the hero learns the "
                "skill as the statistics window does, if it holds it not, and its base rises to BASE (1) as the "
                "window's + raises it, the points they take added first",
                "combos: the hero's combos, the combo that runs and its step; combos set INDEX ART:LEVEL...: a combo "
                "of up to four steps, as the combat master makes it; combos select INDEX: the combo on the right "
                'button; combos ready: every combo regenerated',
                "weather rain|fog|snow|quake N: the weather's level asked, 0 to 100, as the console's setrain, "
                "setfog, setsnow and setquake ask it; weather clear: every level fades to 0",
                "pause [on|off]: the world's time stands without the menu, the frames going on, or goes on, "
                "through the timer's own pause as the key P pauses it; without a switch, toggles",
                "hold ID [on|off] [--seconds S]: the creature held still as a knock-back holds it, stopped, for S "
                "seconds (150, the most a hold lasts), or let go at its next update",
                'level N: the hero rises to level N, its experience the level\'s start, as kills raise it',
                'experience N or experience +N: the hero\'s experience set to N (upward only) or raised by N, its level '
                'following',
                'spawn TYPE [--at X,Y|+DX,+DY] [--count N] [--level L] [--rank champion|boss] [--hostile|--peaceful] '
                '[--immortal]: creatures as the sectors\' fills make them, about a cell (the hero\'s by default), at L '
                'or by the scripts\' rule (a rank at the marker level 1, levelled at its first fight), hostile or '
                'peaceful by their type unless told; an immortal one takes no damage and the log tells each hit',
                'kill [RADIUS]: the hostile creatures within RADIUS cells (5) die as the hero\'s kills: their drops, '
                'the hero\'s experience (within about 27 cells, the reach of a strike\'s event)',
                'drop [TIMES] [--id ID]: the nearest hostile creature (or ID) drops as its death makes it drop, '
                'the hero its killer, TIMES times',
                'item TYPE: an item of that type, as a drop forced to it makes it at the hero\'s place and level',
                "gold [N]: the hero's gold, or set to N",
                "home [X,Y [FLOOR]]: the hero's home, where it rises after its death, or set to that cell on the "
                'ground or a floor',
                "wear [TYPE] [--slot S]: what the hero holds and wears, by its slots; with TYPE, an item of it made "
                "and put into its slot (or S), what the slot held put aside; then the hero's stats",
                "script NAME: a function of the hero's script tree run by its name, as the calendar's timers run "
                'theirs; whether it ran to its end',
                'trace PRESET|GROUP|ADDRESS [--name N] [--abi cdecl|stdcall|thiscall|fastcall] [--args K,K,...] '
                '[--ret K] [--ids ID,ID] [--limit N]: log every call (kinds: int uint hex u16 i16 float ptr object id cstr '
                'out-float; the first argument is ECX for thiscall and fastcall); ADDRESS --stack '
                'K@REGISTER|OFFSET|REGISTER+OFFSET,... instead logs a register, ESP plus an offset or the memory at '
                "a register plus an offset as that instruction is reached, a function's middle too (the kinds and "
                'double); MODULE!EXPORT names an export; traces lists those running and the presets; untrace '
                'NAME|GROUP|all',
                "ui: the interface's windows shown, their controls' names, classes and rectangles, those a window "
                "keeps apart too (the choice's panel and pedestals, the Esc menu's items, the busy dialog's buttons) "
                "with their fields and aliases, and on the choice of the hero its mode, figure, difficulty's list and "
                "the saved heroes' pedestals; ui press WINDOW CONTROL [--button left|right]: a click in the middle of "
                'the control of that name, alias or field (+0x3a0) shown within that window, at any depth',
                'quit: closes the game as its window is closed, ends it after 15 s if it is still running']}
        if word == 'new-game':
            return {'output': [self.start_script('new-game', self.new_game, self.new_game_options(rest))]}
        if word == 'export':
            options = self.export_options(rest)
            return {'output': [self.start_script(f'export {options.slot}', self.export, options)]}
        if word == 'main-menu':
            if self.agent_state().get('screen') != 'game':
                raise RuntimeError('main-menu works in a game, its first window and tutorial closed')
            return {'output': [self.start_script('main-menu', self.main_menu, None)]}
        if word == 'heroes':
            return {'output': [f'{slot} {file} {hero_words(summary)}' for slot, file, summary in self.heroes()]
                    or ['no heroes in save/']}
        if word in ('win', 'wins'):
            add = parse_win(rest) if word == 'win' else []
            wins = self.world('wins', {'add': add})
            return {'output': [f'the wins: {won(wins)}']}
        if word in ('trace', 'untrace', 'traces'):
            return {'output': self.command_trace(word, rest.strip())}
        if word in WORLD_COMMANDS:
            return {'output': WORLD_COMMANDS[word](self, rest.strip())}
        if word == 'saves':
            quick = self.quick_save()
            lines = [f'{quick[0]} {quick[1]} (the quick save)'] if quick else []
            return {'output': lines + [f'{file} {name}' for file, name in self.saves()] or ['no saves']}
        if word == 'ui':
            return {'output': self.command_ui(rest.strip())}
        if word in ('save', 'load'):
            name = rest.strip()
            if not SAVE_NAME.fullmatch(name):
                raise ValueError(f'{word} NAME: 1 to 24 letters, digits, spaces, _ . -')
            screen = self.agent_state().get('screen')
            if word == 'save' and screen != 'game':
                raise RuntimeError('save works in a game, not on the screen ' + str(screen))
            if word == 'load':
                quick = self.quick_save()
                if name not in [n for _, n in self.saves()] and (quick is None or quick[1] != name):
                    raise RuntimeError(f'no save {name} (exec saves lists them)')
                if screen not in ('menu', 'game'):
                    raise RuntimeError('load works from the main menu or a game, not on the screen ' + str(screen))
            run = self.save if word == 'save' else self.load
            return {'output': [self.start_script(f'{word} {name}', run, name)]}
        if word == 'quit':
            if self.ended.is_set():
                return {'output': ['the game has ended']}
            self.quitting = True
            closed = self.agent.close()
            threading.Thread(target=self.quit_later, daemon=True).start()
            return {'output': ['closing the game' if closed else 'no window yet: ending the game']}
        raise RuntimeError(f'unknown command: {word} (help lists them)')

    # --- The menus ---------------------------------------------------------------------------------------------

    def new_game_options(self, rest):
        options = parse_new_game(rest)
        if self.agent_state().get('screen') != 'menu':
            raise RuntimeError('new-game starts from the main menu')
        return options

    def start_script(self, name, run, options):
        if self.scripted is not None:
            raise RuntimeError(f'{self.scripted} is running')
        self.scripted = name

        def body():
            try:
                run(options)
                self.journal.push('INFO', 'host', f'{name}: done')
            except Exception as e:
                self.journal.push('ERROR', 'host', f'{name}: {e}')
            finally:
                self.scripted = None
        threading.Thread(target=body, daemon=True).start()
        return f'{name}: running (wait-ready)'

    def agent_state(self):
        try:
            return self.agent.state()
        except Exception:
            return {}

    def click(self, point, pause=1.0):
        self.agent.input({'click': list(point)})
        time.sleep(pause)

    def wait_screen(self, screens, timeout):
        deadline = time.monotonic() + timeout
        while self.agent_state().get('screen') not in screens:
            if self.ended.is_set() or time.monotonic() > deadline:
                raise TimeoutError(f"no {' or '.join(screens)} in {timeout:g} s")
            time.sleep(0.25)

    def green_words(self, columns):
        """The middle of the green words (a window's buttons) of the next frame within `columns`, above the bar of the
        game's interface, or None."""
        path = os.path.join(tempfile.gettempdir(), f'opensacred-original-{os.getpid()}.png')
        if os.path.exists(path):
            os.remove(path)
        self.screenshot({'path': path})
        deadline = time.monotonic() + 30
        while not os.path.exists(path):
            if time.monotonic() > deadline:
                raise TimeoutError('no frame in 30 s')
            time.sleep(0.2)
        with Image.open(path) as image:
            pixels = image.convert('RGB').load()
        os.remove(path)
        x0, x1 = columns
        rows = [y for y in range(150, 690)
                if sum(1 for x in range(x0, x1) if pixels[x, y][1] > 170 and pixels[x, y][0] < 90
                       and pixels[x, y][2] < 90) >= 3]
        if not rows:
            return None
        return ((x0 + x1) // 2, (rows[0] + rows[-1]) // 2)

    def wait_main_menu(self):
        """The main menu takes clicks a few seconds after it first appears."""
        while self.agent_state().get('frames', 0) < 200:
            time.sleep(0.25)
        time.sleep(2)

    def choice(self):
        """The choice of the hero as the agent reads it (its mode, the figure chosen, its own controls and pedestals,
        its difficulty's list), or None while it does not show."""
        try:
            return self.agent.choice()
        except Exception:
            return None

    def wait_choice(self, test, what, timeout=5.0):
        deadline = time.monotonic() + timeout
        while True:
            choice = self.choice()
            if choice is not None and test(choice):
                return choice
            if self.ended.is_set() or time.monotonic() > deadline:
                mode = None if choice is None else choice['mode']
                raise RuntimeError(f'{what} in {timeout:g} s (the choice: mode {mode})')
            time.sleep(0.1)

    def combo(self):
        """The choice of the hero's difficulty's list as the agent reads it (its rectangle, the levels offered, the
        level chosen, whether it is open, the row under the cursor), or None while no hero's choice shows."""
        choice = self.choice()
        return None if choice is None else choice.get('combo')

    def wait_combo(self, test, what, timeout=5.0):
        deadline = time.monotonic() + timeout
        while True:
            combo = self.combo()
            if combo is not None and test(combo):
                return combo
            if self.ended.is_set() or time.monotonic() > deadline:
                raise RuntimeError(f'new-game: {what} in {timeout:g} s (the list: {combo})')
            time.sleep(0.1)

    def press_choice(self, name, pause=1.0):
        """A click in the middle of the choice's own control of that name, as a player presses it (#4613); a button
        greyed or hidden is refused."""
        control = choice_control(self.wait_choice(lambda c: True, 'no choice of the hero'), name)
        if not control['shown'] or (control['class'] == 'cUI_Button2' and not control['enabled']):
            raise RuntimeError(f"the choice's {name} is {'greyed' if control['shown'] else 'hidden'}")
        self.click(middle(control['rect']), pause)

    def press_ui(self, window, name, pause=1.0):
        """A click in the middle of a control shown within a window of the interface, by their names (#1340)."""
        found = find_control(self.agent.ui(True)['windows'], window, name)
        if found is None:
            raise RuntimeError(f'no control {name} shown within a window {window}')
        self.click(middle(found['rect']), pause)

    def leave_choice(self):
        """Back until the choice no longer shows: from the import's saved heroes to the classes, from them to the main
        menu."""
        for _ in range(3):
            if self.choice() is None:
                return
            self.press_choice('UI_BTN_BACK', 1.5)

    def choose_difficulty(self, options, who):
        """Chooses the difficulty as a player does (#4474): the list opened by the round button right of its bar,
        the cursor on the level's row until the list finds it there, then a press on it; or Back to the main menu
        where the chosen hero is not offered that level. Gives how it was chosen, for the journal."""
        level = DIFFICULTIES.index(options.difficulty)
        combo = self.wait_combo(lambda c: c['shown'] and c['levels'] > 0,
                                "no hero chosen: the difficulty's list stays hidden")
        if level >= combo['levels']:
            self.leave_choice()
            raise RuntimeError(f"new-game: {who} is offered {offered(combo['levels'])} alone, not "
                               f'{options.difficulty}; back on the main menu')
        if combo['chosen'] == level:
            return f"the list's choice already, of {offered(combo['levels'])}"
        x, y, w, h = combo['rect']
        self.click((x + w + LIST_BUTTON, y + h // 2), 0.3)
        self.wait_combo(lambda c: c['open'], "the difficulty's list did not open")
        row = list_row(combo['rect'], level)
        self.agent.input({'move': list(row)})
        self.wait_combo(lambda c: c['hovered'] == level, f'the list did not find the cursor on the row of '
                        f'{options.difficulty} at {row[0]},{row[1]}')
        self.click(row, 0.3)
        self.wait_combo(lambda c: not c['open'] and c['chosen'] == level, f'{options.difficulty} was not chosen')
        return f"chosen in the list of {offered(combo['levels'])}"

    def choose_hero(self, options, step):
        """On the Ancaria campaign's choice, the class's figure chosen and its name typed, or the import's saved hero
        of the slot chosen (#4614); gives the hero in words."""
        choice = self.wait_choice(lambda c: c['mode'] in (0, 1), 'the choice of the hero did not show', 10)
        if options.slot is None:
            pedestal = class_pedestal(choice, options.hero)
            who = f'the {options.hero}'
        else:
            step('Import')
            self.press_choice('UI_BTN_TOGGLE', 1.5)
            choice = self.wait_choice(lambda c: c['mode'] == IMPORT_MODE, "Import did not show save/'s heroes")
            pedestal = choice_control(choice, f'pedestal{options.slot}')
            if not pedestal['level']:
                self.leave_choice()
                raise RuntimeError(f'new-game: save/ holds no hero in the slot {options.slot}; back on the main menu')
            who = (f"the imported {CLASSES.get(pedestal['hero_class'], pedestal['hero_class'])} of level "
                   f"{pedestal['level']}, who won {won(pedestal['wins'])}")
        step(who)
        self.click(middle(pedestal['rect']), 1.5)
        self.wait_choice(lambda c: c['figure'] == pedestal['slot'], f'{who} was not chosen')
        if options.name:
            self.press_choice('UI_EDIT_NAME', 0.5)
            for _ in range(24):
                self.agent.input({'key': 'Backspace'})
                time.sleep(0.05)
            self.agent.input({'text': options.name})
            time.sleep(0.5)
        return who

    def new_game(self, options):
        """Clicks through the original's menus: the Ancaria campaign, the hero or the import's saved hero, the name,
        the difficulty, Start Game, then the first window of the game and the tutorial's first tip."""
        step = lambda message: self.journal.push('INFO', 'host', f'new-game: {message}')
        self.wait_main_menu()
        step('Ancaria Campaign')
        self.click(MAIN_ANCARIA, 2.5)
        who = self.choose_hero(options, step)
        # After the name: the list takes the keyboard's focus and does not give it back (docs/re/menus.md).
        step(f'{options.difficulty}, {self.choose_difficulty(options, who)}')
        step('Start Game')
        self.press_choice('UI_BTN_ACCEPT', 0.5)
        self.wait_screen({'loading', 'game', 'paused'}, 120)
        self.wait_screen({'game', 'paused'}, 300)
        time.sleep(2)
        # The game's own word tells the level it runs on, beside the list's choice (#3374).
        chosen = self.world('snapshot', {}).get('difficulty')
        if chosen != DIFFICULTIES.index(options.difficulty):
            got = DIFFICULTIES[chosen] if isinstance(chosen, int) and 0 <= chosen < len(DIFFICULTIES) else chosen
            raise RuntimeError(f'new-game: the game runs on {got}, not {options.difficulty}')
        if options.leave_open:
            # The first window stays for `ui` and `ui press` (#1340), its button pressed as a player presses it.
            step('the first window left open')
            return
        if options.skip_tutorial:
            step('Skip Tutorial')
            button = self.green_words(DREAM_SKIP_TUTORIAL)
            if button is None:
                raise RuntimeError('no Skip Tutorial on the first window')
            self.click(button, 2)
        else:
            step('OK, then No more Tips')
            self.agent.input({'key': 'Enter'})
            time.sleep(2)
            button = self.green_words(TIP_NO_MORE)
            if button is None:
                raise RuntimeError("no tutorial's tip after the first window")
            self.click(button, 1.5)
        self.wait_screen({'game'}, 30)

    def hero_path(self, slot):
        """The file of save/ that holds the hero of a slot, in whatever case it was written, or None."""
        folder = os.path.join(self.game_dir, 'save')
        for file in os.listdir(folder) if os.path.isdir(folder) else []:
            match = HERO_FILE.fullmatch(file)
            if match and int(match.group(1)) == slot:
                return os.path.join(folder, file)
        return None

    def heroes(self):
        """The heroes of save/ as the choice's pedestals take them: `(slot, file, summary)` by their slots."""
        found = []
        for slot in range(HERO_SLOTS):
            path = self.hero_path(slot)
            if path is not None:
                with open(path, 'rb') as f:
                    found.append((slot, os.path.basename(path), hero_summary(f.read())))
        return found

    def export_options(self, rest):
        options = parse_export(rest)
        if self.agent_state().get('screen') != 'game':
            raise RuntimeError('export works in a game, its first window and tutorial closed')
        path = self.hero_path(options.slot)
        if path is not None and sha256(path) in SHIPPED_HEROES:
            raise RuntimeError(f'the slot {options.slot} holds a hero the installation ships, '
                               f'{os.path.basename(path)}: export writes over none of them')
        if path is not None and not options.overwrite:
            raise RuntimeError(f'the slot {options.slot} holds {os.path.basename(path)}: --overwrite writes over it')
        return options

    def export(self, options):
        """Writes the hero into save/HeroNN.pax through the menu over the game's Export, as a player does (#4614): the
        choice in its export's mode, the slot's pedestal, Export (the choice's Start Game), OK of the question where the
        slot holds a hero, then Back into the game again."""
        step = lambda message: self.journal.push('INFO', 'host', f'export {options.slot}: {message}')
        path = self.hero_path(options.slot)
        before = None if path is None else os.path.getmtime(path)
        self.agent.input({'key': 'Escape'})
        self.wait_screen({'paused'}, 10)
        time.sleep(0.5)
        step("the menu's Export")
        self.press_ui('UI_WND_ESCMENU', 'UI_ESC_EXPORT', 1.5)
        choice = self.wait_choice(lambda c: c['mode'] == EXPORT_MODE, "Export did not show the pedestals", 10)
        pedestal = choice_control(choice, f'pedestal{options.slot}')
        self.click(middle(pedestal['rect']), 1.0)
        self.wait_choice(lambda c: c['figure'] == options.slot, f'the pedestal {options.slot} was not chosen')
        step('Export')
        self.press_choice('UI_BTN_ACCEPT', 1.0)
        if path is not None:
            step('OK, the hero there written over')
            self.press_ui(OVERWRITE_WINDOW, OVERWRITE_OK, 1.0)
        deadline = time.monotonic() + 30
        while True:
            path = self.hero_path(options.slot)
            if path is not None and os.path.getmtime(path) != before:
                break
            if self.ended.is_set() or time.monotonic() > deadline:
                raise TimeoutError(f'no hero written into the slot {options.slot} in 30 s')
            time.sleep(0.25)
        self.wait_choice(lambda c: c['mode'] == EXPORT_MODE, 'the export did not show its pedestals again', 10)
        time.sleep(1)
        # Back closes the choice and the menu with it: the game goes on.
        self.press_choice('UI_BTN_BACK', 1.0)
        deadline = time.monotonic() + 10
        while self.choice() is not None or self.agent_state().get('screen') != 'game':
            if self.ended.is_set() or time.monotonic() > deadline:
                raise TimeoutError('Back did not lead from the export into the game in 10 s')
            time.sleep(0.25)
        with open(path, 'rb') as f:
            summary = hero_summary(f.read())
        step(f"{os.path.basename(path)}, {hero_words(summary)}")

    def main_menu(self, _):
        """Leaves the game for the main menu through the menu over the game's Quit and its question's OK, as a player
        does (#4614)."""
        self.agent.input({'key': 'Escape'})
        self.wait_screen({'paused'}, 10)
        time.sleep(0.5)
        self.press_ui('UI_WND_ESCMENU', 'UI_ESC_QUIT', 1.5)
        self.press_ui(QUIT_WINDOW, QUIT_OK, 1.0)
        self.wait_screen({'menu'}, 60)

    def save_files(self):
        """The saves of save/ that the original's window lists (0x71EAA0): `(number, file, name)` of each
        `GAMEnn.PAK` of a game of one player (the header's network flag 0), sorted by their files' names as text."""
        folder = os.path.join(self.game_dir, 'save')
        found = []
        for file in os.listdir(folder) if os.path.isdir(folder) else []:
            match = re.fullmatch(r'GAME(\d\d+)\.PAK', file, re.IGNORECASE)
            if match:
                with open(os.path.join(folder, file), 'rb') as f:
                    header = f.read(SAVE_NAME_OFFSET + 64)
                if len(header) < SAVE_NAME_OFFSET + 64 or struct.unpack_from('<I', header, SAVE_NETWORK_OFFSET)[0]:
                    continue
                name = header[SAVE_NAME_OFFSET:].split(b'\0')[0].decode('latin-1')
                found.append((int(match.group(1)), file, name))
        return sorted(found, key=lambda save: save[1])

    def saves(self):
        """The rows of the original's list, in its order, with their names: every save but the slot 0's, the quick
        save, which the window shows apart above the list (0x71EAA0)."""
        return [(file, name) for number, file, name in self.save_files() if number != 0]

    def quick_save(self):
        """The quick save's file and name (`GAME00.PAK`, F9's), or None."""
        return next(((file, name) for number, file, name in self.save_files() if number == 0), None)

    def open_saves(self):
        """Opens the list of saves: from a game through its menu, from the main menu through Load Game."""
        if self.agent_state().get('screen') == 'menu':
            self.wait_main_menu()
            self.click(MAIN_LOAD, 2.5)
        else:
            self.agent.input({'key': 'Escape'})
            time.sleep(1)
            self.click(MENU_SAVE, 1.5)

    def show_row(self, row):
        """Scrolls the list to its top, then until `row` shows, and gives its place among the rows shown."""
        for _ in range(len(self.saves())):
            self.click(SAVES_UP, 0.3)
        for _ in range(max(0, row - (SAVES_ROWS - 1))):
            self.click(SAVES_DOWN, 0.4)
        return min(row, SAVES_ROWS - 1)

    def save(self, name):
        saves = self.saves()
        names = [n for _, n in saves]
        row = names.index(name) if name in names else len(saves)
        before = {file: os.path.getmtime(os.path.join(self.game_dir, 'save', file)) for file, _ in saves}
        self.open_saves()
        shown = self.show_row(row)
        self.click(SAVES_NAME(shown), 0.4)
        self.agent.input({'key': 'End'})
        for _ in range(32):
            self.agent.input({'key': 'Backspace'})
            time.sleep(0.03)
        self.agent.input({'text': name})
        time.sleep(0.4)
        self.click(SAVES_SAVE, 1.5)
        if row < len(saves):
            self.click(SAVES_CONFIRM, 0.5)
        deadline = time.monotonic() + 60
        while True:
            now = self.saves()
            written = [file for file, n in now if n == name and before.get(file) != os.path.getmtime(
                os.path.join(self.game_dir, 'save', file))]
            if written:
                break
            if time.monotonic() > deadline:
                raise TimeoutError('the save was not written in 60 s')
            time.sleep(0.5)
        self.wait_screen({'game'}, 30)
        self.journal.push('INFO', 'host', f'save {name}: {written[0]}')

    def load(self, name):
        """Loads through the saves' window: the row of the first save of that name, else the quick save above the
        list; the load has started once the window's Load ran cCommand_armaPlay with the save's slot (#3492), which
        the engine made anew for a load from the main menu shows no loading screen for."""
        saves = self.saves()
        names = [n for _, n in saves]
        quick = self.quick_save()
        file = saves[names.index(name)][0] if name in names else quick[0]
        slot = int(re.fullmatch(r'GAME(\d+)\.PAK', file, re.IGNORECASE).group(1))
        plays = self.agent_state().get('plays', {}).get('count', 0)
        self.open_saves()
        if name in names:
            shown = self.show_row(names.index(name))
            self.click(SAVES_PICTURE(shown), 0.5)
        else:
            self.click(SAVES_QUICK_PICTURE, 0.5)
        self.click(SAVES_LOAD, 1)
        self.click(SAVES_CONFIRM, 0.2)
        deadline = time.monotonic() + 15
        while (played := self.agent_state().get('plays', {})).get('count', 0) == plays:
            if self.ended.is_set() or time.monotonic() > deadline:
                # In a game the original opens its saves' screen only away from hostiles (#634): its menu stays open.
                if self.agent_state().get('screen') == 'paused':
                    self.agent.input({'key': 'Escape'})
                raise RuntimeError("the load did not start: in a game the original's menu opens its saves only "
                                   'away from hostiles, so put the hero elsewhere first')
            time.sleep(0.1)
        if played.get('mode') != 1 or played.get('slot') != slot:
            raise RuntimeError(f"the original loads the slot {played.get('slot')} (mode {played.get('mode')}), not "
                               f'{file}: its list was not as save/ reads')
        time.sleep(1)
        self.wait_screen({'game'}, 180)
        self.journal.push('INFO', 'host', f'load {name}: {file}')

    # --- Traces ------------------------------------------------------------------------------------------------

    def trace(self, params):
        """`original/trace {target, name, abi, args, ret, ids, limit, stack}`: a preset's or a group's name, or an
        address."""
        if self.ended.is_set():
            raise RuntimeError('the game has ended')
        allowed = {'target', 'name', 'abi', 'args', 'ret', 'ids', 'limit', 'stack'}
        unknown = set(params or {}) - allowed
        if unknown or 'target' not in (params or {}):
            raise ValueError(f"original/trace takes {', '.join(sorted(allowed))}, target required")
        started = self.agent.trace(params)
        for t in started:
            self.journal.push('INFO', 'host', f"trace {t['name']} at {t['target']}")
        return started

    def untrace(self, params):
        stopped = self.agent.untrace((params or {}).get('name', 'all'))
        for name in stopped:
            self.journal.push('INFO', 'host', f'untrace {name}')
        return stopped

    def command_trace(self, word, rest):
        if word == 'traces':
            running = self.agent.traces()
            presets = self.agent.presets()
            lines = [f"{t['name']} at {t['target']}: {t['calls']} calls" for t in running] or ['no traces']
            lines.append('presets: ' + ', '.join(presets['presets']))
            lines.append('groups: ' + '; '.join(f'{g} ({", ".join(m)})' for g, m in presets['groups'].items()))
            return lines
        if word == 'untrace':
            stopped = self.untrace({'name': rest or 'all'})
            return [f'untraced {", ".join(stopped)}' if stopped else 'nothing to untrace']
        parser = argparse.ArgumentParser(prog='trace', add_help=False, exit_on_error=False)
        parser.add_argument('target')
        parser.add_argument('--name')
        parser.add_argument('--abi', choices=['cdecl', 'stdcall', 'thiscall', 'fastcall'])
        parser.add_argument('--args')
        parser.add_argument('--ret')
        parser.add_argument('--ids')
        parser.add_argument('--limit', type=int)
        parser.add_argument('--stack')
        try:
            options, unknown = parser.parse_known_args(rest.split())
        except (argparse.ArgumentError, SystemExit) as e:
            raise ValueError(f'trace: {e}') from None
        if unknown:
            raise ValueError(f"trace: unknown {' '.join(unknown)}")
        params = {'target': options.target}
        if options.name:
            params['name'] = options.name
        if options.abi:
            params['abi'] = options.abi
        if options.args:
            params['args'] = options.args.split(',')
        if options.ret:
            params['ret'] = options.ret
        if options.ids:
            params['ids'] = [int(i) for i in options.ids.split(',')]
        if options.limit:
            params['limit'] = options.limit
        if options.stack:
            params['stack'] = options.stack.split(',')
        return [f"tracing {t['name']} at {t['target']}" for t in self.trace(params)]

    # --- The world ---------------------------------------------------------------------------------------------

    def world(self, name, args):
        if self.ended.is_set():
            raise RuntimeError('the game has ended')
        return self.agent.world(name, args)

    def hero_cell(self):
        hero = self.world('snapshot', {}).get('hero')
        if not hero:
            raise RuntimeError('no hero')
        return hero['cell']

    def target_cell(self, text, relative_to_hero):
        match = CELL_LINE.match(text)
        if not match:
            raise ValueError(f'a cell: X,Y or +DX,+DY, not {text!r}')
        sx, x, sy, y = match.groups()
        x, y = int(x) * (-1 if sx == '-' else 1), int(y) * (-1 if sy == '-' else 1)
        if relative_to_hero and (sx or sy):
            hx, hy = self.hero_cell()
            x, y = hx + x, hy + y
        return x, y

    def command_creatures(self, rest):
        radius = int(rest) if rest else 20
        found = self.world('creatures', {'radius': radius})
        lines = [f'{len(found)} creatures within {radius} cells of the hero']
        for c in found:
            lines.append(f"{c['id']} type {c['type']} cell {c['cell'][0]},{c['cell'][1]}"
                         + (f" floor {c['floor']}" if c['inside'] else '')
                         + f" health {c['health']}/{c['most']} level {c['level']}"
                         + (' hostile' if c['hostile'] else ' peaceful') + (f" {c['rank']}" if c['rank'] else '')
                         + f" ai {c['ai'][0]}.{c['ai'][1]}"
                         f" action {c['action'][0]}.{c['action'][1]}"
                         + (f" target {c['target']}" if c['target'] else '')
                         + (f" dialogue {c['dialogue']}" if c['dialogue'] > 0 else '')
                         + f" side {c['side']} flags 0x{c['flags']:X}"
                         + (f" master {c['master']}" if c['master'] > 0 else '')
                         + entered(c['entered']))
        return lines

    def command_stats(self, rest):
        oid = int(rest) if rest.strip() else None
        s = self.world('stats', {'id': oid})
        kinds = lambda values: ', '.join(single(v) for v in values)
        return [
            f"{s['id']} type {s['type']} level {s['level']} health {s['health'][0]}/{s['health'][1]}",
            f"attributes {kinds(s['attributes'])} (base {kinds(s['base'])})",
            f"A {single(s['attack'])} times {single(s['attackMultiplier'])}, D {single(s['defence'])} times "
            f"{single(s['defenceMultiplier'])}",
            f"damage least {kinds(s['least'])}, most {kinds(s['most'])}, times {kinds(s['itemMultipliers'])} "
            f"plus {kinds(s['multipliers'])}",
            f"resistances {kinds(s['resistances'])}, times {kinds(s['resistanceMultipliers'])}",
            f"attack speed {s['speeds'][0]}, then {s['speeds'][1]} and {s['speeds'][2]}; other multipliers "
            f"{kinds(s['other'])}",
        ]

    def command_fpu(self, rest):
        if rest:
            raise ValueError('fpu')
        seen = self.world('fpu', {})
        lines = []
        for where in ('frame', 'recompute', 'strike'):
            if where in seen and 'error' in seen[where]:
                lines.append(f"{where}: thread {seen[where]['thread']}, {seen[where]['error']}")
            elif where in seen:
                word = seen[where]['word']
                lines.append(f"{where}: thread {seen[where]['thread']}, control word 0x{word:04X}, "
                             f'{FPU_PRECISION[(word >> 8) & 3]}')
            else:
                lines.append(f'{where}: none seen yet')
        return lines

    def command_cell(self, rest, search=8):
        where, _, floor = rest.partition(' ')
        if floor.strip() and not floor.strip().isdigit():
            raise ValueError('cell X,Y [FLOOR]')
        x, y = self.target_cell(where, relative_to_hero=True)
        if (x, y) == FINAL_CELL:
            raise ValueError('that cell is the one the scripts take for the end of the game')
        placed = self.world('cell', {'x': x, 'y': y, 'floor': int(floor or 0), 'search': search})
        return [f"hero at {placed['cell'][0]},{placed['cell'][1]} (asked {x},{y})"]

    def command_cell_info(self, rest):
        x, y = self.target_cell(rest, relative_to_hero=True) if rest else (None, None)
        info = self.world('cell-info', {'x': x, 'y': y})
        (x, y), (sx, sy) = info['cell'], info['sector']
        lines = [f'cell {x},{y}  sector {sx},{sy}  cell {x - sx * 64},{y - sy * 64} of it',
                 f"of the building {info['building']}, {info['floors']} floor{'s' if info['floors'] != 1 else ''}"
                 if info['building'] else 'of no building']
        occupants = []
        for level in info['levels']:
            name = self.level_name(level)
            lines.append(f'{name}: {self.describe_level(level)}')
            occupants += [f'in it on {name}: {self.describe_occupant(o)}' for o in level.get('objects', [])]
        return lines + (occupants or ['nothing stands in it'])

    @staticmethod
    def level_name(level):
        if level['layer'] == 0:
            return 'the ground'
        inside = level['inside']
        where = f", inside {inside[0]},{inside[1]}:{inside[2]}" if inside else ''
        what = "the hero's layer, floor" if level['heroOnly'] else 'floor'
        return f"{what} {level['floor']} (record {level['layer']}{where})"

    @staticmethod
    def describe_level(level):
        cell = level['cell']
        if cell is None:
            return 'its grid holds no cell here'
        ground, flags = cell['ground'], cell['flags']
        words = [f'{NATURES[ground >> 4]} (0x{ground:02X}, flags 0x{flags:02X})']
        nibble = NIBBLES.get(ground & 0xF)
        dx, dy = cell['offsets']
        if nibble and 5 <= ground & 0xF <= 8 and level['layer']:
            nibble += f' by {dx:+},{dy:+}'
        if nibble:
            words.append(nibble)
        if level['layer'] == 0 and (dx or dy):
            words.append(f"its building's anchor {dx:+},{dy:+}")
        if flags & 8:
            words.append('barred (flag 8)')
        door = level.get('door')
        if door is not None:
            if door['trigger'] is None:
                words.append('a door of no trigger')
            elif door['state'] is None:
                words.append(f"a door of trigger {door['trigger']}, outside the world's table")
            else:
                words.append(f"a door of trigger {door['trigger']}, state 0x{door['state']:04X}, "
                             + ('open' if door['state'] & 1 else 'closed'))
        words.append('walkable' if level['walkable'] else 'not walkable')
        words.append('the hero may stand there' if level['stand'] else 'the hero may not stand there')
        corners = lambda values: ' '.join(str(v) for v in values)
        words.append(f"heights {corners(cell['heights'])}, standing {corners(cell['standing'])}, "
                     f"stands at {level['height']:.1f}")
        return ', '.join(words)

    @staticmethod
    def describe_occupant(o):
        if not o.get('creature'):
            return f"{o['id']} type {o['type']}" + (f" gold {o['gold']}" if o['gold'] is not None else '')
        return (f"{o['id']}{' the hero' if o['hero'] else ''} type {o['type']} level {o['level']} "
                f"health {o['health']}/{o['most']}"
                + ('' if o['hostile'] is None else ' hostile' if o['hostile'] else ' peaceful')
                + (f" floor {o['floor']}" if o['floor'] else ''))

    def command_sector(self, rest):
        x, y = self.target_cell(rest, relative_to_hero=False)
        return self.command_cell(f'{x * 64 + 32},{y * 64 + 32}', search=24)

    def command_time(self, rest):
        match = re.fullmatch(r'(\d{1,2}):(\d{2})', rest)
        if not match or int(match.group(1)) > 23 or int(match.group(2)) > 59:
            raise ValueError('time HH:MM')
        clock = self.world('time', {'hours': int(match.group(1)), 'minutes': int(match.group(2))})
        return [f"{clock['time']} {clock['phase']}"]

    def command_day_speed(self, rest):
        words = rest.split()
        if not 1 <= len(words) <= 2:
            raise ValueError('day-speed DAY [NIGHT]')
        day = float(words[0])
        night = float(words[1]) if len(words) > 1 else day
        clock = self.world('day-speed', {'day': day, 'night': night})
        return [f"{clock['time']} {clock['phase']}, rates {clock['rates'][0]:g} by day, {clock['rates'][1]:g} by night"]

    def command_zoom(self, rest):
        zoom = float(rest)
        if not 0.5 <= zoom <= 2:
            raise ValueError('zoom: 0.5 to 2')
        return [f"zoom {self.world('zoom', {'zoom': zoom}):.2f}"]

    def command_point(self, rest):
        if rest.startswith('#'):
            if not rest[1:].isdigit():
                raise ValueError('point #ID')
            px, py = self.world('point', {'id': int(rest[1:])})
            return [f'{px} {py}']
        x, y = self.target_cell(rest, relative_to_hero=True)
        px, py = self.world('point', {'x': x, 'y': y})
        return [f'{px} {py}']

    def command_go(self, rest):
        x, y = self.target_cell(rest, relative_to_hero=True)
        px, py = self.world('point', {'x': x, 'y': y})
        if not (0 <= px < WIDTH and 0 <= py < GROUND_BOTTOM):
            raise RuntimeError(f'{x},{y} is off the screen ({px},{py}): go nearer first')
        self.agent.input({'click': [px, py]})
        return [f'to {x},{y} by a click at {px},{py}']

    @staticmethod
    def describe_hero(hero):
        return (f"hero level {hero['level']} experience {hero['experience']} "
                f"health {hero['health']}/{hero['most']}")

    def command_god(self, rest):
        if rest not in ('', 'on', 'off'):
            raise ValueError('god [on|off]')
        result = self.world('god', {'on': None if not rest else rest == 'on'})
        return [f"god {'on' if result['god'] else 'off'}: {self.describe_hero(result['hero'])}"]

    def command_weather(self, rest):
        words = rest.split()
        kinds = {'rain': 2, 'fog': 3, 'snow': 5, 'quake': 7}
        if words == ['clear']:
            kind, value = 1, 0
        elif len(words) == 2 and words[0] in kinds and words[1].isdigit() and int(words[1]) <= 100:
            kind, value = kinds[words[0]], int(words[1])
        else:
            raise ValueError('weather rain|fog|snow|quake N (0 to 100), or weather clear')
        self.world('weather', {'kind': kind, 'value': value})
        return [f'weather: {rest}']

    def command_pause(self, rest):
        if rest not in ('', 'on', 'off'):
            raise ValueError('pause [on|off]')
        paused = self.world('pause', {'on': None if not rest else rest == 'on'})['paused']
        return ['paused: the world stands, the frames go on' if paused else 'going on']

    def command_hold(self, rest):
        parser = argparse.ArgumentParser(prog='hold', add_help=False, exit_on_error=False)
        parser.add_argument('id', type=int)
        parser.add_argument('switch', nargs='?', choices=('on', 'off'), default='on')
        parser.add_argument('--seconds', type=float, default=150.0)
        options = parser.parse_args(rest.split())
        if options.seconds <= 0:
            raise ValueError('hold: --seconds takes more than 0')
        result = self.world('hold', {'id': options.id, 'on': options.switch == 'on', 'seconds': options.seconds})
        c = result['creature']
        if options.switch == 'off':
            return [f"{c['id']} let go at its next update: its timer's count {result['count']:.2f} s of the period "
                    f"{result['period']:.2f} s"]
        return [f"{c['id']} held: its timer's count {result['count']:.2f} s of the period {result['period']:.2f} s"]

    def command_arts(self, rest):
        words = rest.split()
        params = {'id': None, 'learn': None, 'levels': 1, 'ready': False, 'use': None, 'select': None, 'make': None,
                  'target': None}
        if words and words[0] == 'learn':
            if not 2 <= len(words) <= 3 or not all(w.isdigit() for w in words[1:]):
                raise ValueError('arts learn ART [LEVELS]')
            params['learn'] = int(words[1])
            params['levels'] = int(words[2]) if len(words) > 2 else 1
            if not 1 <= params['levels'] <= 255:
                raise ValueError('arts learn: LEVELS 1 to 255')
        elif words == ['ready']:
            params['ready'] = True
        elif len(words) == 2 and words[0] == 'use' and words[1].isdigit():
            params['use'] = int(words[1])
        elif len(words) == 2 and words[0] == 'select' and words[1].isdigit():
            params['select'] = int(words[1])
        elif len(words) == 3 and words[0] == 'make' and words[1].isdigit() and words[2].isdigit():
            params['make'], params['target'] = int(words[1]), int(words[2])
        elif len(words) == 1 and words[0].isdigit():
            params['id'] = int(words[0])
        elif words:
            raise ValueError('arts [ID], arts learn ART [LEVELS], arts ready, arts use ART, arts select ART or arts '
                             'make ART TARGET')
        arts = self.world('arts', params)
        if not arts:
            return ['no combat arts']
        return [f"{'spell' if a['table'] == 1 else 'art'} {a['id']} level {a['level']}"
                + (f"+{a['bonus']}" if a['bonus'] else '')
                + (' learnt' if a['flags'] & 1 else '')
                + (f" slot {a['flags'] >> 8}" if a['flags'] >> 8 else '')
                + f" time {a['time']:.1f} s, factor {a['factor']:g}, to run {a['remaining']:.1f} s"
                for a in arts]

    def command_skills(self, rest):
        # A creature's skills, the hero's by default (#1925); `skills learn SKILL [BASE]` gives the hero the skill.
        words = rest.split()
        params = {'id': None, 'learn': None, 'base': 1}
        if words and words[0] == 'learn':
            if not 2 <= len(words) <= 3 or not all(w.isdigit() for w in words[1:]):
                raise ValueError('skills learn SKILL [BASE]')
            params['learn'] = int(words[1])
            params['base'] = int(words[2]) if len(words) > 2 else 1
            if not 1 <= params['learn'] <= 33 or not 1 <= params['base'] <= 255:
                raise ValueError('skills learn: SKILL 1 to 33, BASE 1 to 255')
        elif len(words) == 1 and words[0].isdigit():
            params['id'] = int(words[0])
        elif words:
            raise ValueError('skills [ID] or skills learn SKILL [BASE]')
        skills = self.world('skills', params)
        return ([f"slot {i}: skill {s['skill']} base {s['base']}" + (f"+{s['bonus']}" if s['bonus'] else '')
                 for i, s in enumerate(skills['slots']) if s['skill']]
                + [f"skill points {skills['points']}, skills to learn {skills['toLearn']}"])

    def command_combos(self, rest):
        # The hero's combos (#1531): `combos set INDEX ART:LEVEL...` makes one of up to four steps, `combos select
        # INDEX` puts it on the right button, `combos ready` fills every combo's regeneration.
        words = rest.split()
        params = {'set': None, 'steps': [], 'select': None, 'ready': False}
        if len(words) >= 3 and words[0] == 'set' and words[1].isdigit():
            params['set'] = int(words[1])
            try:
                params['steps'] = [[int(part) for part in step.split(':')] for step in words[2:]]
            except ValueError:
                raise ValueError('combos set INDEX ART:LEVEL [ART:LEVEL ...]') from None
            if len(params['steps']) > 4 or any(len(step) != 2 for step in params['steps']):
                raise ValueError('combos set INDEX ART:LEVEL [ART:LEVEL ...], four steps at most')
        elif len(words) == 2 and words[0] == 'select' and words[1].isdigit():
            params['select'] = int(words[1])
        elif words == ['ready']:
            params['ready'] = True
        elif words:
            raise ValueError('combos, combos set INDEX ART:LEVEL [ART:LEVEL ...], combos select INDEX or combos ready')
        state = self.world('combos', params)
        lines = [f"running {state['running']} step {state['step']} mark {state['mark']}"]
        for combo in state['combos']:
            steps = ', '.join(f'{art & 0xffff}:{level}' for art, level in combo['steps'] if art & 0xffff)
            lines.append(f"combo {combo['id']:#x} [{steps or 'empty'}] time {combo['time']:.2f} s, "
                         f"speed {combo['speed']:g}, regenerated {combo['regenerated']:.2f} s")
        return lines

    def command_effect(self, rest):
        parser = argparse.ArgumentParser(prog='effect', add_help=False, exit_on_error=False)
        parser.add_argument('effect', type=int)
        parser.add_argument('value', type=float)
        parser.add_argument('--whole', type=int, default=0)
        parser.add_argument('--seconds', type=float, default=60.0)
        parser.add_argument('--art', type=int, default=0)
        parser.add_argument('--id', type=int)
        options = parser.parse_args(rest.split())
        self.world('effect', {'id': options.id, 'effect': options.effect, 'whole': options.whole,
                              'value': options.value, 'seconds': options.seconds, 'art': options.art})
        return self.command_stats('' if options.id is None else str(options.id))

    def command_heal(self, rest):
        parser = argparse.ArgumentParser(prog='heal', add_help=False, exit_on_error=False)
        parser.add_argument('id', type=int, nargs='?')
        parser.add_argument('--to', type=int)
        options = parser.parse_args(rest.split())
        if options.to is not None and options.to < 1:
            raise ValueError('heal: --to takes 1 to the most health')
        c = self.world('heal', {'id': options.id, 'to': options.to})
        return [f"{c['id']} health {c['health']}/{c['most']}"]

    def command_hire(self, rest):
        if not rest.isdigit():
            raise ValueError('hire ID')
        c = self.world('hire', {'id': int(rest)})
        return [f"{c['id']} is hired"]

    def command_level(self, rest):
        if not rest.isdigit():
            raise ValueError('level N')
        return [self.describe_hero(self.world('level', {'level': int(rest)}))]

    def command_experience(self, rest):
        match = re.fullmatch(r'(\+)?(\d+)', rest)
        if not match:
            raise ValueError('experience N or experience +N')
        hero = self.world('experience', {'points': int(match.group(2)), 'add': bool(match.group(1))})
        return [self.describe_hero(hero)]

    @staticmethod
    def describe_creature(c):
        return (f"{c['id']} type {c['type']} cell {c['cell'][0]},{c['cell'][1]} health {c['health']}/{c['most']} "
                f"level {c['level']} ai {c['ai'][0]}.{c['ai'][1]} action {c['action'][0]}.{c['action'][1]}")

    def command_spawn(self, rest):
        parser = argparse.ArgumentParser(prog='spawn', add_help=False, exit_on_error=False)
        parser.add_argument('type', type=int)
        parser.add_argument('--at', default='+0,+0')
        parser.add_argument('--count', type=int, default=1)
        parser.add_argument('--level', type=int)
        parser.add_argument('--rank', choices=['champion', 'boss'])
        side = parser.add_mutually_exclusive_group()
        side.add_argument('--hostile', action='store_true')
        side.add_argument('--peaceful', action='store_true')
        parser.add_argument('--immortal', action='store_true')
        options = parser.parse_args(rest.split())
        if not 1 <= options.count <= 50:
            raise ValueError('spawn: --count 1 to 50')
        if options.level is not None and not 1 <= options.level <= 250:
            raise ValueError('spawn: --level 1 to 250')
        x, y = self.target_cell(options.at, relative_to_hero=True)
        made = self.world('spawn', {
            'type': options.type, 'x': x, 'y': y, 'count': options.count, 'level': options.level,
            'rank': options.rank, 'hostility': 1 if options.hostile else 0 if options.peaceful else -1,
            'immortal': options.immortal})
        return [f"made {self.describe_creature(c)}{' hostile' if c['hostile'] else ' peaceful'}"
                + (f' {options.rank}' if options.rank else '') + (' immortal' if options.immortal else '')
                for c in made]

    def command_kill(self, rest):
        radius = int(rest) if rest else 5
        killed = self.world('kill', {'radius': radius})
        if not killed:
            return [f'no hostile creature alive within {radius} cells of the hero']
        return [('killed ' if c['ai'][0] == 9 or c['action'][0] == 6 or c['health'] <= 0 else 'not killed ')
                + self.describe_creature(c) + f" by {c['strikes']} strike{'s' if c['strikes'] != 1 else ''}"
                for c in killed]

    def describe_made(self, made):
        if made is None:
            return 'nothing'
        return (f"{made['id']} type {made['type']} cell {made['cell'][0]},{made['cell'][1]}"
                + (f" gold {made['gold']}" if made['gold'] is not None else ''))

    def command_drop(self, rest):
        parser = argparse.ArgumentParser(prog='drop', add_help=False, exit_on_error=False)
        parser.add_argument('times', type=int, nargs='?', default=1)
        parser.add_argument('--id', type=int)
        options = parser.parse_args(rest.split())
        if not 1 <= options.times <= 200:
            raise ValueError('drop: TIMES 1 to 200')
        result = self.world('drop', {'id': options.id, 'times': options.times})
        lines = [f"drops of {self.describe_creature(result['creature'])}"]
        lines += [f"{i + 1}: {'; '.join(self.describe_made(m) for m in made) or 'nothing'}"
                  for i, made in enumerate(result['made'])]
        return lines

    def command_item(self, rest):
        if not rest.isdigit():
            raise ValueError('item TYPE')
        made = self.world('item', {'type': int(rest)})['made']
        return [f"made {'; '.join(self.describe_made(m) for m in made) or 'nothing'}"]

    def command_gold(self, rest):
        if rest and not rest.isdigit():
            raise ValueError('gold [N]')
        return [f"gold {self.world('gold', {'to': int(rest) if rest else None})}"]

    def command_home(self, rest):
        words = rest.split()
        params = {'x': None, 'y': None, 'floor': 0}
        if words:
            if len(words) > 2 or (len(words) == 2 and not words[1].isdigit()):
                raise ValueError('home [X,Y [FLOOR]]')
            params['x'], params['y'] = self.target_cell(words[0], relative_to_hero=True)
            params['floor'] = int(words[1]) if len(words) == 2 else 0
        home = self.world('home', params)
        return [f"home {home['cell'][0]},{home['cell'][1]} floor {home['floor']} (sector {home['sector']})"]

    def command_wear(self, rest):
        parser = argparse.ArgumentParser(prog='wear', add_help=False, exit_on_error=False)
        parser.add_argument('type', type=int, nargs='?')
        parser.add_argument('--slot', type=int)
        options = parser.parse_args(rest.split())
        if options.slot is not None and not 0 <= options.slot < 19:
            raise ValueError('wear: --slot 0 to 18')
        if options.slot is not None and options.type is None:
            raise ValueError('wear: --slot with a TYPE')
        worn = self.world('wear', {'type': options.type, 'slot': options.slot})
        lines = []
        if worn['put']:
            lines.append(f"put {worn['put']['id']} type {options.type} into slot {worn['put']['slot']}")
        lines += [f"slot {s['slot']}: {s['id']} type {s['type']}" for s in worn['slots']] or ['nothing worn']
        if worn['put']:
            lines += self.command_stats('')
        return lines

    def command_script(self, rest):
        name = rest.strip()
        if not name or len(name) >= 64 or ' ' in name:
            raise ValueError('script NAME')
        ran = self.world('script', {'name': name})
        return [f"{ran['name']} ran: {'to its end' if ran['ran'] else 'not to its end'}"]

    def command_ui(self, rest):
        """The interface's windows shown, or a click on a control of one by its name (#1340): the tutorial's and the
        notices' windows lay their buttons out by their texts, so a name finds them where a pixel would not."""
        windows = self.agent.ui(True)['windows']
        if not rest:
            lines = []

            def walk(node, depth):
                lines.append('  ' * depth + control_line(node))
                for child in node['children']:
                    walk(child, depth + 1)
            for window in windows:
                walk(window, 0)
            choice = self.agent.choice()
            if choice is not None:
                lines.extend(choice_lines(choice))
            return lines or ['no window shown']
        parser = argparse.ArgumentParser(prog='ui press', add_help=False, exit_on_error=False)
        parser.add_argument('press', choices=['press'])
        parser.add_argument('window')
        parser.add_argument('control')
        parser.add_argument('--button', choices=['left', 'right'], default='left')
        try:
            options = parser.parse_args(rest.split())
        except (argparse.ArgumentError, SystemExit) as e:
            raise ValueError(f'ui [press WINDOW CONTROL [--button left|right]]: {e}') from None
        found = find_control(windows, options.window, options.control)
        if found is None:
            raise RuntimeError(f'no control {options.control} shown within a window {options.window} (ui lists them)')
        point = middle(found['rect'])
        self.agent.input({'click': list(point), 'button': options.button})
        alias = f" ({found['alias']})" if found.get('alias') else ''
        return [f"pressed {options.window} {found['name'] or '(no name)'}{alias} at {point[0]},{point[1]}"]

    def quit_later(self):
        if not self.ended.wait(15):
            self.journal.push('WARN', 'host', 'the game is still running 15 s after its window was closed: ended')
            self.kill(1)

    METHODS = {'opensacred/state': lambda self, params: self.state(),
               'opensacred/screenshot': screenshot, 'opensacred/logs': logs, 'opensacred/exec': exec,
               'opensacred/input': input, 'original/trace': trace, 'original/untrace': untrace,
               'original/choice': lambda self, params: self.agent.choice()}


WORLD_COMMANDS = {
    'creatures': Host.command_creatures, 'stats': Host.command_stats, 'fpu': Host.command_fpu,
    'cell': Host.command_cell, 'cell-info': Host.command_cell_info,
    'sector': Host.command_sector,
    'time': Host.command_time, 'day-speed': Host.command_day_speed, 'zoom': Host.command_zoom,
    'point': Host.command_point, 'go': Host.command_go,
    'god': Host.command_god, 'heal': Host.command_heal, 'effect': Host.command_effect, 'pause': Host.command_pause,
    'hold': Host.command_hold,
    'weather': Host.command_weather, 'arts': Host.command_arts, 'combos': Host.command_combos,
    'skills': Host.command_skills, 'level': Host.command_level,
    'experience': Host.command_experience, 'hire': Host.command_hire,
    'spawn': Host.command_spawn, 'kill': Host.command_kill, 'drop': Host.command_drop, 'item': Host.command_item,
    'gold': Host.command_gold, 'home': Host.command_home, 'wear': Host.command_wear,
    'script': Host.command_script,
}


def serve(host, port):
    class Handler(http.server.BaseHTTPRequestHandler):
        def do_POST(self):
            try:
                request = json.loads(self.rfile.read(int(self.headers.get('Content-Length', 0))))
            except ValueError as e:
                return self.answer({'jsonrpc': '2.0', 'id': None, 'error': {'code': -32700, 'message': str(e)}})
            method = Host.METHODS.get(request.get('method'))
            ident = request.get('id')
            if method is None:
                return self.answer({'jsonrpc': '2.0', 'id': ident,
                                    'error': {'code': -32601, 'message': f"no method {request.get('method')}"}})
            try:
                result = method(host, request.get('params'))
                self.answer({'jsonrpc': '2.0', 'id': ident, 'result': result})
            except (KeyError, TypeError, ValueError) as e:
                self.answer({'jsonrpc': '2.0', 'id': ident, 'error': {'code': -32602, 'message': repr(e)}})
            except Exception as e:
                # An error of the agent carries its stack after its message.
                message = str(e).splitlines()[0] if str(e) else repr(e)
                self.answer({'jsonrpc': '2.0', 'id': ident, 'error': {'code': -32603, 'message': message}})

        def answer(self, body):
            data = json.dumps(body).encode()
            self.send_response(200)
            self.send_header('Content-Type', 'application/json')
            self.send_header('Content-Length', str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def log_message(self, format, *args):
            pass

    server = http.server.ThreadingHTTPServer(('127.0.0.1', port), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('--game-dir', default=installation.game_dir(),
                        help='the GOG installation (OriginalGame/, else the one the registry names)')
    parser.add_argument('--port', type=int, default=15703, help='the port of the remote control (15703 by default)')
    parser.add_argument('--holder', help="optional label for who holds the original while the host runs (the branch, "
                                         "worktree and host pid are always recorded), which a host started meanwhile "
                                         "names as it refuses")
    parser.add_argument('--place', choices=['offscreen', 'behind'], default='offscreen',
                        help='the window to the right of every monitor (by default) or behind the other windows')
    parser.add_argument('--interactive', action='store_true',
                        help="the maintainer's play (#551): the window borderless on a monitor, the game's frame scaled "
                             "into it by dgVoodoo2, the player's mouse and keyboard reaching it while it has the "
                             "foreground; never for an agent session's runs, which stay in the background")
    parser.add_argument('--monitor', type=int, default=0,
                        help="with --interactive, the monitor: 0 the primary (by default), else the n-th the log lists")
    parser.add_argument('--sound', action='store_true',
                        help="audible: the volumes that the host replaced written back, else the installation's 64")
    parser.add_argument('--mute', action='store_true',
                        help="the game's volumes 64, so that it plays its sounds for the sound traces, while the agent "
                             "mutes the process's audio session in Windows' mixer, unmuted as the game ends")
    parser.add_argument('--log-file', help='also append the records to this file')
    parser.add_argument('--keep-captures', action='store_true',
                        help="keep the game's Capture/shotNNNN.tga and .jpg of each screenshot")
    parser.add_argument('--no-game-log', action='store_true', help="leave out the game's own log (logPrintf)")
    parser.add_argument('--agent', default=AGENT, help='the agent (tools/original/agent.js by default)')
    parser.add_argument('--arg', action='append', default=[],
                        help="a word of Sacred.exe's command line (repeatable), as `--arg tabblocker`")
    args = parser.parse_args()
    record = holder_record(args.holder, args.interactive)
    claim(record, HOLDER)
    atexit.register(release, record, HOLDER)
    journal = Journal(args.log_file)
    journal.push('INFO', 'host', f'the original is held by {holding(record)}')
    host = Host(args, journal)
    try:
        server = serve(host, args.port)
    except OSError as e:
        raise SystemExit(f'error: cannot listen on 127.0.0.1:{args.port}: {e}')

    def stop(signum, frame):
        journal.push('INFO', 'host', f'signal {signum}: the game is ended')
        host.kill(1)
        release(record, HOLDER)
        os._exit(1)

    for name in ('SIGINT', 'SIGTERM', 'SIGBREAK'):
        if hasattr(signal, name):
            signal.signal(getattr(signal, name), stop)
    host.start()
    journal.push('INFO', 'host', f'remote control on 127.0.0.1:{args.port}')
    while not host.ended.wait(0.5):
        pass
    server.shutdown()
    code = host.exit_code if host.exit_code is not None else 1
    # After a `quit`, the game's own end that hung (ended by the host) or crashed past its WinMain is a fault of its
    # end, not of its play: its Granny teardown breaks the heap after creatures' deaths, which the agent's `close`
    # leaves out (#3183, #3378; docs/re/window.md, "The game's end"), so that this warning should no longer come.
    if host.quitting and code != 0:
        journal.push('WARN', 'host', f"the game's end after the quit did not finish cleanly (code {code_text(code)}): "
                     'a fault of its end, not of its play (#3183)')
        code = 0
    # Out at once, past the interpreter's finalizers: frida's binding, its target crashed in its end, crashed the host
    # in them (its exit 139, #3183).
    release(record, HOLDER)
    if journal.file:
        journal.file.flush()
    os._exit(exit_status(code))


if __name__ == '__main__':
    main()
