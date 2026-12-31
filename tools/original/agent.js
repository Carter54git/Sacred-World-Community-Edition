// The agent of the original's driver (#448, docs/03 §3.8): Frida loads it into the developer's own running
// Sacred.exe (GOG 2.28, 32-bit), where it guards the maintainer's desktop, keeps the game drawing without the
// focus, counts its frames and takes its screenshots, sends the player's input as messages of its own (#450), reads
// the interface's windows (#1340), reads and changes the world on the render thread's frame (#451), traces the
// original's functions (#452) and, with the host's --mute, mutes the process's audio session in Windows' mixer.
// `tools/original/host.py` loads it and talks to it through `rpc.exports` and `send`.
//
// It carries only addresses, offsets and the original's names (docs/re/window.md, docs/re/objects.md and the pages
// its comments name), and changes nothing on disk: it hooks and calls functions of the running process and reads
// and writes its memory alone.

'use strict';

// Sacred.exe's own functions and data (docs/re/window.md); the GOG build loads at its preferred base 0x400000.
const SACRED_BASE = ptr('0x400000');
const ADDRESSES = {
  WinMain: ptr('0x817b30'),
  sacredWndProc: ptr('0x812bf0'),     // the window procedure of the class "Sacred", the menus'
  playWndProc: ptr('0x811a20'),       // the window procedure while a game is played, from the message 0x8002 on
  engine: ptr('0xad6ef8'),            // cEngine, made when a game starts (0x60d6c0); +0x54 its state's flags
  timer: ptr('0xcd7a4c'),             // the game's timer (0x6413e0); its first byte: the game's time stands
  dxDriver7_flip: ptr('0x645e40'),    // dxDriver7::flip, once a frame, ECX the driver
  logPrintf: ptr('0x66ef40'),         // the game's log, printf-like, cdecl
  engineFlags: ptr('0x182ee38'),      // a flags word; bit 0x20000: the application is inactive
  screenshotName: ptr('0xcdc918'),    // the name captureScreenshot formats, ".\Capture\shotNNNN.tga"
  grannyTeardown: ptr('0x4016d0'),    // terminateApp's call that destroys cGranny (0x401410) and frees it
  armaPlay: ptr('0x7561e0'),          // cCommand_armaPlay::execute: thiscall, +4 its mode (1 a save's load), +8 the slot
};
const DRIVER_SHOTS = 0xa8;            // dxDriver7: screenshots asked for, taken at the next flip
const DRIVER_FRAMES_CAPTURED = 0xac;  // dxDriver7: frames captured so far, 0 for a single shot
const INACTIVE = 0x20000;
const ENGINE_STATE = 0x54;
const ENGINE_LOADING = 0x10000;         // the render thread draws the loading screen

// Window messages.
const WM = {
  NULL: 0x0000, ACTIVATE: 0x0006, KILLFOCUS: 0x0008, CLOSE: 0x0010, ACTIVATEAPP: 0x001c,
  SETCURSOR: 0x0020, MOUSEACTIVATE: 0x0021, NCACTIVATE: 0x0086,
};
const MA_NOACTIVATEANDEAT = 4;
// The agent's own message: its wParam names the input the window procedure turns it into.
const AGENT_MESSAGE = 0x83a5;
const SW = { SHOWNORMAL: 1, SHOWMAXIMIZED: 3, SHOWNOACTIVATE: 4, SHOW: 5, SHOWNA: 8, RESTORE: 9, SHOWDEFAULT: 10 };
const SWP = { NOZORDER: 0x4, NOACTIVATE: 0x10, NOMOVE: 0x2 };
const HWND_TOPMOST = -1;
const HWND_BOTTOM = 1;
const WS_VISIBLE = 0x10000000;
const WS_EX_TOPMOST = 0x8;
const WS_EX_NOACTIVATE = 0x08000000;
const WH_KEYBOARD_LL = 13;
const WH_MOUSE_LL = 14;
const DDSCL_FULLSCREEN = 0x1;
const DDSCL_EXCLUSIVE = 0x10;

// The mouse and keyboard messages the window procedure drops unless the agent sent them: the keys and characters,
// the client's and the frame's mouse, hover and leave, raw input and the input method's.
function isInput(message) {
  return (message >= 0x100 && message <= 0x10f) || (message >= 0x200 && message <= 0x20e) ||
    (message >= 0xa0 && message <= 0xad) || (message >= 0x2a0 && message <= 0x2a3) ||
    (message >= 0x281 && message <= 0x291) || message === 0xff || message === WM.SETCURSOR;
}

// `interactive` (#551): the maintainer plays the original on the monitor `monitor` (0 the primary, else the n-th that
// the system lists), its window scaled by dgVoodoo2; the player's input reaches it while its window has the foreground.
const config = { place: 'offscreen', heartbeatTimeout: 5000, interactive: false, monitor: 0 };
const guards = {};
const state = {
  window: null,          // the game's main window
  place: null,           // where the agent puts it: {x, y, behind}
  frames: 0,
  flipError: 0,          // the last flip's failure, 0 when it succeeded
  flipTimes: [],         // the last flips' times, ms
  shotsWanted: 0,
  lastBeat: Date.now(),
  ending: false,
  exiting: false,        // the game ends itself: WinMain returned, or the C runtime's exit was called
  plays: { count: 0, mode: null, slot: null },   // cCommand_armaPlay's runs: a save's load (mode 1) and its slot
};
let refusals = 0;
let fakeHooks = 0x0bad0000;
const ownHooks = new Set();
let logSuppressed = 0;
let logWindowStart = 0;
let logInWindow = 0;

function log(level, message) {
  send({ type: 'log', level, message });
}

function refuse(what) {
  refusals += 1;
  log('WARN', `refused: ${what}`);
}

// --- System functions, called past their guards -------------------------------------------------------------------

const user32 = Module.load('user32.dll');
const kernel32 = Module.load('kernel32.dll');
const modules = { 'user32.dll': user32 };

function exportOf(module, name) {
  return modules[module].getExportByName(name);
}
const native = {
  terminateProcess: new NativeFunction(kernel32.getExportByName('TerminateProcess'), 'int', ['pointer', 'uint'],
    'stdcall'),
  queryPerformanceCounter: new NativeFunction(kernel32.getExportByName('QueryPerformanceCounter'), 'int',
    ['pointer'], 'stdcall'),
  queryPerformanceFrequency: new NativeFunction(kernel32.getExportByName('QueryPerformanceFrequency'), 'int',
    ['pointer'], 'stdcall'),
  getSystemMetrics: new NativeFunction(user32.getExportByName('GetSystemMetrics'), 'int', ['int'], 'stdcall'),
  clientToScreen: new NativeFunction(user32.getExportByName('ClientToScreen'), 'int', ['pointer', 'pointer'],
    'stdcall'),
  clipCursor: new NativeFunction(user32.getExportByName('ClipCursor'), 'int', ['pointer'], 'stdcall'),
  getClipCursor: new NativeFunction(user32.getExportByName('GetClipCursor'), 'int', ['pointer'], 'stdcall'),
  getWindowRect: new NativeFunction(user32.getExportByName('GetWindowRect'), 'int', ['pointer', 'pointer'],
    'stdcall'),
  postMessageA: new NativeFunction(user32.getExportByName('PostMessageA'), 'int',
    ['pointer', 'uint', 'pointer', 'pointer'], 'stdcall'),
  setWindowPos: new NativeFunction(user32.getExportByName('SetWindowPos'), 'int',
    ['pointer', 'pointer', 'int', 'int', 'int', 'int', 'uint'], 'stdcall'),
  isWindow: new NativeFunction(user32.getExportByName('IsWindow'), 'int', ['pointer'], 'stdcall'),
  getForegroundWindow: new NativeFunction(user32.getExportByName('GetForegroundWindow'), 'pointer', [], 'stdcall'),
  enumDisplayMonitors: new NativeFunction(user32.getExportByName('EnumDisplayMonitors'), 'int',
    ['pointer', 'pointer', 'pointer', 'pointer'], 'stdcall'),
  getMonitorInfoW: new NativeFunction(user32.getExportByName('GetMonitorInfoW'), 'int', ['pointer', 'pointer'],
    'stdcall'),
};

const counter = Memory.alloc(8);
native.queryPerformanceFrequency(counter);
const ticksPerMs = counter.readU64().toNumber() / 1000;

function now() {
  native.queryPerformanceCounter(counter);
  return counter.readU64().toNumber() / ticksPerMs;
}

function end(code, why) {
  if (state.ending) {
    return;
  }
  state.ending = true;
  if (clip.held !== null) {
    clip.wanted = null;
    holdCursor();
  }
  send({ type: 'fatal', message: why });
  native.terminateProcess(ptr(-1), code);
}

function isGameWindow(hwnd) {
  return state.window !== null && hwnd.equals(state.window);
}

// The monitors as the system lists them: their rectangles, and which is the primary (MONITORINFOF_PRIMARY).
function monitors() {
  const found = [];
  const info = Memory.alloc(40);
  const each = new NativeCallback((monitor) => {
    info.writeU32(40);
    if (native.getMonitorInfoW(monitor, info) !== 0) {
      const rect = [0, 4, 8, 12].map((offset) => info.add(4 + offset).readS32());
      found.push({ rect, primary: (info.add(36).readU32() & 1) !== 0 });
    }
    return 1;
  }, 'int', ['pointer', 'pointer', 'pointer', 'pointer'], 'stdcall');
  native.enumDisplayMonitors(ptr(0), ptr(0), each, ptr(0));
  return found;
}

// Where the window goes: to the right of every monitor, or behind the other windows at the screen's corner 0,0; for
// the maintainer's play, at the corner of the monitor asked for, where dgVoodoo2 makes it the monitor's size.
function placement() {
  if (config.interactive) {
    const all = monitors();
    all.forEach((m, i) => log('INFO', `monitor ${i + 1}: ${m.rect[2] - m.rect[0]}x${m.rect[3] - m.rect[1]} at ` +
      `${m.rect[0]},${m.rect[1]}${m.primary ? ', the primary' : ''}`));
    const chosen = config.monitor > 0 ? all[config.monitor - 1] : all.find((m) => m.primary);
    if (chosen === undefined) {
      end(6, `no monitor ${config.monitor}: ${all.length} found`);
      return { x: 0, y: 0, behind: false };
    }
    return { x: chosen.rect[0], y: chosen.rect[1], behind: false };
  }
  if (config.place === 'behind') {
    return { x: 0, y: 0, behind: true };
  }
  const left = native.getSystemMetrics(76);   // SM_XVIRTUALSCREEN
  const top = native.getSystemMetrics(77);    // SM_YVIRTUALSCREEN
  const width = native.getSystemMetrics(78);  // SM_CXVIRTUALSCREEN
  return { x: left + width + 64, y: top, behind: false };
}

// --- Guards ---------------------------------------------------------------------------------------------------------

function replace(module, name, ret, args, implementation) {
  const target = exportOf(module, name);
  const original = new NativeFunction(target, ret, args, 'stdcall');
  Interceptor.replace(target, new NativeCallback(function (...values) {
    return implementation(original, ...values);
  }, ret, args, 'stdcall'));
  guards[name] = true;
}

function attach(module, name, callbacks) {
  Interceptor.attach(exportOf(module, name), callbacks);
  guards[name] = true;
}

function installHookGuards() {
  // The "tabblocker" (docs/09 §2.1, docs/re/window.md): a low-level keyboard or mouse hook installs nothing.
  for (const name of ['SetWindowsHookExA', 'SetWindowsHookExW']) {
    replace('user32.dll', name, 'pointer', ['int', 'pointer', 'pointer', 'uint'], (original, id, proc, module, thread) => {
      if (id === WH_KEYBOARD_LL || id === WH_MOUSE_LL) {
        refuse(`${name}(${id === WH_KEYBOARD_LL ? 'WH_KEYBOARD_LL' : 'WH_MOUSE_LL'})`);
        fakeHooks += 1;
        ownHooks.add(fakeHooks);
        return ptr(fakeHooks);
      }
      return original(id, proc, module, thread);
    });
  }
  replace('user32.dll', 'UnhookWindowsHookEx', 'int', ['pointer'], (original, hook) => {
    if (ownHooks.delete(hook.toUInt32())) {
      return 1;
    }
    return original(hook);
  });
}

// The window that has the foreground in truth, past the guard below that answers the game's window; looked up at
// most every 50 ms, as the key queries ask it many times a frame.
let askingTruth = false;
const foreground = { window: ptr(0), at: 0 };

function trueForeground() {
  const time = Date.now();
  if (time - foreground.at > 50) {
    askingTruth = true;
    try {
      foreground.window = native.getForegroundWindow();
    } finally {
      askingTruth = false;
    }
    foreground.at = time;
  }
  return foreground.window;
}

// In the maintainer's play, whether the player's input is the game's: its window has the foreground.
function playerHasWindow() {
  return config.interactive && state.window !== null && trueForeground().equals(state.window);
}

function installFocusGuards() {
  // The calls that would take the focus or raise a window do nothing, but in the maintainer's play.
  replace('user32.dll', 'SetForegroundWindow', 'int', ['pointer'], (original, hwnd) =>
    config.interactive ? original(hwnd) : 1);
  replace('user32.dll', 'BringWindowToTop', 'int', ['pointer'], (original, hwnd) =>
    config.interactive ? original(hwnd) : 1);
  replace('user32.dll', 'SetActiveWindow', 'pointer', ['pointer'], (original, hwnd) =>
    config.interactive ? original(hwnd) : state.window ?? ptr(0));
  replace('user32.dll', 'SetFocus', 'pointer', ['pointer'], (original, hwnd) =>
    config.interactive ? original(hwnd) : state.window ?? ptr(0));
  // The focus queries answer with the game's window, so that sdk_FORCE_FG_WAIT ends at once (docs/re/window.md).
  for (const name of ['GetForegroundWindow', 'GetActiveWindow', 'GetFocus']) {
    replace('user32.dll', name, 'pointer', [], (original) => (askingTruth ? original() : state.window ?? original()));
  }
  // A message box would take the focus and stop its thread: it is logged and answered OK.
  for (const name of ['MessageBoxA', 'MessageBoxW']) {
    const read = (text) => (text.isNull() ? '' : name.endsWith('W') ? text.readUtf16String() : text.readCString());
    replace('user32.dll', name, 'int', ['pointer', 'pointer', 'pointer', 'uint'], (original, owner, text, caption) => {
      refuse(`${name} "${read(caption)}": ${read(text)}`);
      return 1;  // IDOK
    });
  }
}

function installWindowGuards() {
  attach('user32.dll', 'CreateWindowExA', {
    onEnter(args) {
      const parent = args[8];
      const style = args[3].toUInt32();
      // A top-level window (not a child, WS_CHILD 0x40000000) opens without activation, never topmost, where the
      // agent puts it.
      this.topLevel = parent.isNull() || (style & 0x40000000) === 0;
      if (!this.topLevel) {
        return;
      }
      this.className = args[1].compare(ptr(0x10000)) < 0 ? `#${args[1].toUInt32()}` : args[1].readCString();
      // In the maintainer's play the game's window opens shown and activated on the monitor asked for, and nothing
      // moves it after: dgVoodoo2 makes it the monitor's size.
      if (config.interactive) {
        if (this.className === 'Sacred') {
          state.place = placement();
          args[4] = ptr(state.place.x);
          args[5] = ptr(state.place.y);
        }
        return;
      }
      const exStyle = (args[0].toUInt32() | WS_EX_NOACTIVATE) & ~WS_EX_TOPMOST;
      args[0] = ptr(exStyle >>> 0);
      state.place = placement();
      args[4] = ptr(state.place.x);
      args[5] = ptr(state.place.y);
      // The game's window opens hidden: its ShowWindow, right after, shows it without activation.
      if (this.className === 'Sacred') {
        args[3] = ptr((style & ~WS_VISIBLE) >>> 0);
      }
    },
    onLeave(result) {
      if (this.topLevel && this.className === 'Sacred' && !result.isNull()) {
        // A copy: the return value's object lives as long as the call.
        state.window = ptr(result.toString());
        log('INFO', `window ${result} of the class Sacred at ${state.place.x},${state.place.y}`);
      }
    },
  });
  attach('user32.dll', 'ShowWindow', {
    onEnter(args) {
      this.window = false;
      if (!isGameWindow(args[0]) || config.interactive) {
        return;
      }
      const command = args[1].toInt32();
      if (command === SW.SHOW) {
        args[1] = ptr(SW.SHOWNA);
      } else if ([SW.SHOWNORMAL, SW.SHOWMAXIMIZED, SW.RESTORE, SW.SHOWDEFAULT].includes(command)) {
        args[1] = ptr(SW.SHOWNOACTIVATE);
      }
      this.window = isGameWindow(args[0]);
    },
    onLeave() {
      // Behind the other windows: a window shown goes to the top of the order, without activation or not.
      if (this.window && state.place?.behind) {
        native.setWindowPos(state.window, ptr(HWND_BOTTOM), 0, 0, 0, 0, 0x1 | SWP.NOMOVE | SWP.NOACTIVATE);
      }
    },
  });
  attach('user32.dll', 'SetWindowPos', {
    onEnter(args) {
      if (!isGameWindow(args[0])) {
        return;
      }
      // In the maintainer's play the window keeps the monitor's corner, where the game would centre its 1024 x 768 and
      // dgVoodoo2 then grows it to the monitor's size from there.
      if (config.interactive) {
        if ((args[6].toUInt32() & SWP.NOMOVE) === 0 && state.place !== null) {
          args[2] = ptr(state.place.x);
          args[3] = ptr(state.place.y);
        }
        return;
      }
      let flags = args[6].toUInt32() | SWP.NOACTIVATE;
      const after = args[1].toInt32();
      if (state.place?.behind) {
        args[1] = ptr(HWND_BOTTOM);
        flags &= ~SWP.NOZORDER;
      } else if (after === HWND_TOPMOST || after === 0) {
        flags |= SWP.NOZORDER;
      }
      if ((flags & SWP.NOMOVE) === 0 && state.place !== null) {
        args[2] = ptr(state.place.x);
        args[3] = ptr(state.place.y);
      }
      args[6] = ptr(flags >>> 0);
    },
  });
  attach('user32.dll', 'MoveWindow', {
    onEnter(args) {
      if (isGameWindow(args[0]) && state.place !== null) {
        args[1] = ptr(state.place.x);
        args[2] = ptr(state.place.y);
      }
    },
  });
}

// The calls of ClipCursor and SetCursorPos in the maintainer's play, logged the first times.
let cursorCalls = 0;
// The game's clip of the cursor in the maintainer's play, in its 1024 x 768, held while its window has the foreground
// and let go when another window takes it (the game believes itself active throughout). dgVoodoo2 maps the game's
// rectangle and points onto the picture it scales into the window, below these guards: they pass them as they are.
const clip = { wanted: null, held: null, heldAt: 0, passing: false };
const clipRect = Memory.alloc(16);

// Holds the cursor in the game's clip while its window has the foreground, again every second in case the system let
// it go (a locked desktop does), and lets it go otherwise.
function holdCursor() {
  const wanted = clip.wanted !== null && playerHasWindow() ? clip.wanted : null;
  if (wanted === null && clip.held === null) {
    return;
  }
  if (wanted !== null && String(wanted) === String(clip.held) && Date.now() - clip.heldAt < 1000) {
    return;
  }
  if (wanted !== null) {
    wanted.forEach((value, i) => clipRect.add(4 * i).writeS32(value));
  }
  clip.passing = true;
  try {
    native.clipCursor(wanted === null ? ptr(0) : clipRect);
  } finally {
    clip.passing = false;
  }
  clip.held = wanted;
  clip.heldAt = Date.now();
}

function installCursorAndDisplayGuards() {
  // The cursor is never held in the window. In the maintainer's play the game holds it in its screen and may move it
  // while its window has the foreground.
  replace('user32.dll', 'ClipCursor', 'int', ['pointer'], (original, rect) => {
    if (clip.passing) {
      return original(rect);
    }
    if (config.interactive) {
      clip.wanted = rect.isNull() ? null : [0, 4, 8, 12].map((o) => rect.add(o).readS32());
      if (cursorCalls < 20) {
        cursorCalls += 1;
        log('DEBUG', `ClipCursor(${clip.wanted ?? 'NULL'})`);
      }
      holdCursor();
    }
    return 1;
  });
  replace('user32.dll', 'SetCursorPos', 'int', ['int', 'int'], (original, x, y) => {
    if (!playerHasWindow()) {
      return 1;
    }
    if (cursorCalls < 20) {
      cursorCalls += 1;
      log('DEBUG', `SetCursorPos(${x}, ${y})`);
    }
    return original(x, y);
  });
  if (config.interactive) {
    setInterval(holdCursor, 100);
  }
  for (const name of ['ChangeDisplaySettingsA', 'ChangeDisplaySettingsW']) {
    replace('user32.dll', name, 'int', ['pointer', 'uint'], (original, mode) => {
      if (!mode.isNull()) {
        refuse(`${name}: a display mode`);
      }
      return 0;  // DISP_CHANGE_SUCCESSFUL
    });
  }
  for (const name of ['ChangeDisplaySettingsExA', 'ChangeDisplaySettingsExW']) {
    replace('user32.dll', name, 'int', ['pointer', 'pointer', 'pointer', 'uint', 'pointer'], (original, device, mode) => {
      if (!mode.isNull()) {
        refuse(`${name}: a display mode`);
      }
      return 0;
    });
  }
  // Input made for the whole system never leaves the process.
  replace('user32.dll', 'SendInput', 'uint', ['uint', 'pointer', 'int'], () => {
    refuse('SendInput');
    return 0;
  });
  for (const name of ['keybd_event', 'mouse_event']) {
    const args = name === 'keybd_event' ? ['uint', 'uint', 'uint', 'pointer'] : ['uint', 'uint', 'uint', 'uint', 'pointer'];
    replace('user32.dll', name, 'void', args, () => {
      refuse(name);
    });
  }
}

// The maintainer's own keys and cursor never reach the game: the queries answer from the agent's virtual keyboard and
// cursor, all keys up and the cursor at the window's corner until the agent's input moves them (#450). In the
// maintainer's play they answer from the system while the game's window has the foreground (#551), so that the keys
// typed into a terminal never reach the game.
const virtualInput = { cursor: { x: 0, y: 0 }, keys: new Uint8Array(256), pressed: new Uint8Array(256) };

function installInputGuards() {
  replace('user32.dll', 'GetAsyncKeyState', 'int16', ['int'], (original, key) => {
    if (playerHasWindow()) {
      return original(key);
    }
    const down = (virtualInput.keys[key & 0xff] & 0x80) !== 0;
    const pressed = virtualInput.pressed[key & 0xff];
    virtualInput.pressed[key & 0xff] = 0;
    return (down ? -32768 : 0) | pressed;
  });
  replace('user32.dll', 'GetKeyState', 'int16', ['int'], (original, key) => {
    if (playerHasWindow()) {
      return original(key);
    }
    const value = virtualInput.keys[key & 0xff];
    return ((value & 0x80) !== 0 ? -32768 : 0) | (value & 1);
  });
  replace('user32.dll', 'GetKeyboardState', 'int', ['pointer'], (original, buffer) => {
    if (playerHasWindow()) {
      return original(buffer);
    }
    buffer.writeByteArray(virtualInput.keys.buffer);
    return 1;
  });
  const point = Memory.alloc(8);
  replace('user32.dll', 'GetCursorPos', 'int', ['pointer'], (original, out) => {
    if (playerHasWindow()) {
      return original(out);
    }
    point.writeS32(virtualInput.cursor.x);
    point.add(4).writeS32(virtualInput.cursor.y);
    if (state.window !== null) {
      native.clientToScreen(state.window, point);
    }
    out.writeS32(point.readS32());
    out.add(4).writeS32(point.add(4).readS32());
    return 1;
  });
}

// DirectDraw's exclusive full-screen level, which would change the display mode, ends the run; so does a display
// mode set through it. IDirectDraw and IDirectDraw7 share the vtable's first entries: SetCooperativeLevel is the
// 21st, SetDisplayMode the 22nd. In the maintainer's play the game runs full screen through dgVoodoo2's DirectDraw
// beside Sacred.exe, whose full screen is a window of the monitor's size and changes no display mode (#551): there
// both pass, and through any other DirectDraw they end the run all the same.
function installDirectDrawGuards() {
  const ddraw = Module.load('ddraw.dll');
  const directory = (path) => path.replace(/[^\\/]*$/, '').toLowerCase();
  const sacred = Process.findModuleByName('Sacred.exe').path;
  const wrapped = directory(ddraw.path) === directory(sacred);
  log('INFO', `DirectDraw: ${ddraw.path}${wrapped ? ' (dgVoodoo2 beside Sacred.exe)' : `, Sacred.exe ${sacred}`}`);
  if (config.interactive && !wrapped) {
    throw new Error(`the maintainer's play needs dgVoodoo2's DirectDraw beside Sacred.exe, not ${ddraw.path}`);
  }
  const fullScreenPasses = config.interactive && wrapped;
  const hooked = new Set();
  function guardInterface(object) {
    const vtable = object.readPointer();
    const setCooperativeLevel = vtable.add(20 * 4).readPointer();
    const setDisplayMode = vtable.add(21 * 4).readPointer();
    if (!hooked.has(setCooperativeLevel.toString())) {
      hooked.add(setCooperativeLevel.toString());
      Interceptor.attach(setCooperativeLevel, {
        onEnter(args) {
          const flags = args[2].toUInt32();
          if ((flags & (DDSCL_EXCLUSIVE | DDSCL_FULLSCREEN)) !== 0) {
            if (fullScreenPasses) {
              log('INFO', `DirectDraw's exclusive full-screen level (0x${flags.toString(16)}), dgVoodoo2's`);
            } else {
              end(3, `DirectDraw's exclusive full-screen level (0x${flags.toString(16)}): FULLSCREEN is not 0?`);
            }
          }
        },
      });
    }
    if (!hooked.has(setDisplayMode.toString())) {
      hooked.add(setDisplayMode.toString());
      Interceptor.attach(setDisplayMode, {
        onEnter(args) {
          const mode = `${args[1].toUInt32()}x${args[2].toUInt32()}`;
          if (fullScreenPasses) {
            log('INFO', `DirectDraw's SetDisplayMode ${mode}, dgVoodoo2's: no display mode changes`);
          } else {
            end(3, `DirectDraw's SetDisplayMode ${mode}`);
          }
        },
      });
    }
  }
  for (const name of ['DirectDrawCreate', 'DirectDrawCreateEx']) {
    Interceptor.attach(ddraw.getExportByName(name), {
      onEnter(args) {
        this.out = args[1];
      },
      onLeave(result) {
        if (result.toInt32() >= 0 && !this.out.isNull() && !this.out.readPointer().isNull()) {
          guardInterface(this.out.readPointer());
        }
      },
    });
    guards[name] = true;
  }
}

// --- The agent's input ---------------------------------------------------------------------------------------------

// Virtual-key codes by the names of opensacred-game's `opensacred/input` (its keys by their place), and the
// character each types in an English layout.
const KEYS = {
  Escape: [0x1b, '\x1b'], Enter: [0x0d, '\r'], Tab: [0x09, '\t'], Space: [0x20, ' '], Backspace: [0x08, '\b'],
  Delete: [0x2e], Home: [0x24], End: [0x23], PageUp: [0x21], PageDown: [0x22], Insert: [0x2d],
  ArrowUp: [0x26], ArrowDown: [0x28], ArrowLeft: [0x25], ArrowRight: [0x27], Backquote: [0xc0, '`'],
  Control: [0x11], Ctrl: [0x11], Shift: [0x10], Alt: [0x12], PrintScreen: [0x2c], Pause: [0x13],
  NumpadAdd: [0x6b, '+'], NumpadSubtract: [0x6d, '-'], Minus: [0xbd, '-'], Equal: [0xbb, '='],
};
for (let n = 1; n <= 12; n += 1) {
  KEYS[`F${n}`] = [0x6f + n];
}
for (let c = 0; c < 26; c += 1) {
  const letter = String.fromCharCode(65 + c);
  KEYS[letter] = [65 + c, letter.toLowerCase()];
  KEYS[`Key${letter}`] = KEYS[letter];
}
for (let d = 0; d < 10; d += 1) {
  KEYS[String(d)] = [48 + d, String(d)];
  KEYS[`Digit${d}`] = KEYS[String(d)];
  KEYS[`Numpad${d}`] = [0x60 + d, String(d)];
}
const MAPVK_VK_TO_VSC = 0;
const mapVirtualKey = new NativeFunction(user32.getExportByName('MapVirtualKeyA'), 'uint', ['uint', 'uint'], 'stdcall');

// Each button's press, release and double click (`WM_LBUTTONDBLCLK` and its kin, which the window's class `Sacred`
// takes by its style `CS_DBLCLKS`, docs/re/window.md, "The start"), its virtual key and its flag of `wParam`.
const BUTTONS = {
  left: { down: 0x201, up: 0x202, double: 0x203, key: 0x01, flag: 0x0001 },
  right: { down: 0x204, up: 0x205, double: 0x206, key: 0x02, flag: 0x0002 },
  middle: { down: 0x207, up: 0x208, double: 0x209, key: 0x04, flag: 0x0010 },
};

const input = {
  pending: new Map(),  // the agent's messages posted, by their number
  next: 1,
  schedule: [],        // {frame, deadline, run}: an input waiting for its frame, or its time if no frame comes
};

// Posts one message of the agent's to the game's window; the window procedure turns it into `message`.
function post(message, wParam, lParam) {
  if (state.window === null) {
    throw new Error('no window yet');
  }
  const id = input.next++;
  input.pending.set(id, { message, wParam: wParam >>> 0, lParam: lParam >>> 0 });
  native.postMessageA(state.window, AGENT_MESSAGE, ptr(id), ptr(0));
}

function later(frames, run) {
  input.schedule.push({ frame: state.frames + frames, deadline: Date.now() + frames * 50 + 20, run });
}

function runSchedule() {
  if (input.schedule.length === 0) {
    return;
  }
  const time = Date.now();
  const due = input.schedule.filter((a) => state.frames >= a.frame || time >= a.deadline);
  input.schedule = input.schedule.filter((a) => !due.includes(a));
  for (const action of due) {
    action.run();
  }
}

// The state that a message of the agent's sets as the window procedure takes it, as the system's would.
function applyInput(entry) {
  const { message, wParam, lParam } = entry;
  if (message === 0x100) {        // WM_KEYDOWN
    if ((virtualInput.keys[wParam & 0xff] & 0x80) === 0) {
      virtualInput.keys[wParam & 0xff] ^= 1;  // the toggle, as the system keeps it
    }
    virtualInput.keys[wParam & 0xff] |= 0x80;
    virtualInput.pressed[wParam & 0xff] = 1;
  } else if (message === 0x101) { // WM_KEYUP
    virtualInput.keys[wParam & 0xff] &= ~0x80;
  } else if (message >= 0x200 && message <= 0x209) {
    virtualInput.cursor = { x: lParam << 16 >> 16, y: lParam >> 16 };
    for (const button of Object.values(BUTTONS)) {
      if (message === button.down || message === button.double) {
        virtualInput.keys[button.key] |= 0x80;
        virtualInput.pressed[button.key] = 1;
      } else if (message === button.up) {
        virtualInput.keys[button.key] &= ~0x80;
      }
    }
  }
}

function keyLParam(vk, up) {
  const scan = mapVirtualKey(vk, MAPVK_VK_TO_VSC) & 0xff;
  return (1 | (scan << 16) | (up ? 0xc0000000 : 0)) >>> 0;
}

function buttonsHeld() {
  let flags = 0;
  for (const button of Object.values(BUTTONS)) {
    if ((virtualInput.keys[button.key] & 0x80) !== 0) {
      flags |= button.flag;
    }
  }
  if ((virtualInput.keys[0x10] & 0x80) !== 0) {
    flags |= 0x4;  // MK_SHIFT
  }
  if ((virtualInput.keys[0x11] & 0x80) !== 0) {
    flags |= 0x8;  // MK_CONTROL
  }
  return flags;
}

function point(x, y) {
  const cx = Math.round(x);
  const cy = Math.round(y);
  if (cx < 0 || cy < 0 || cx >= 1024 || cy >= 768) {
    throw new Error(`${x},${y} is outside the window's 1024 x 768`);
  }
  return [cx, cy, ((cy & 0xffff) << 16 | (cx & 0xffff)) >>> 0];
}

// A move of the cursor, posted twice (#1340). The game keeps the mouse's point and the one before it: the play's
// window procedure moves them on `WM_MOUSEMOVE` alone (`cMouse_setPosition`, 0x6554E0, the point before taking the
// last one), and the interface tests a click at the point before (the items' page 0x6C0150 through 0x655810), so a
// single move leaves that point where the cursor was. A real mouse's many small moves keep the two within a pixel;
// two moves to the target make both the target.
function moveTo(lParam) {
  post(0x200, buttonsHeld(), lParam);
  post(0x200, buttonsHeld(), lParam);
}

// The player's input of `opensacred/input`, as opensacred-game takes it: a key (or keys held together), text, a
// move, a click held `hold` frames, the wheel by lines; and a double click (`double`), which opensacred-game takes not.
function sendInput(params) {
  if (params.key !== undefined) {
    const chord = params.key.split('+').map((name) => {
      const key = KEYS[name];
      if (key === undefined) {
        throw new Error(`no key ${name}`);
      }
      return key;
    });
    const typing = chord.slice(0, -1).every(([vk]) => vk === 0x10);
    for (const [vk, character] of chord) {
      post(0x100, vk, keyLParam(vk, false));
      if (typing && character !== undefined) {
        const shifted = chord.length > 1 && character.length === 1 ? character.toUpperCase() : character;
        post(0x102, shifted.charCodeAt(0), keyLParam(vk, false));
      }
    }
    later(Math.max(1, params.hold ?? 2), () => {
      for (const [vk] of chord.slice().reverse()) {
        post(0x101, vk, keyLParam(vk, true));
      }
    });
  } else if (params.text !== undefined) {
    for (const character of params.text) {
      const code = character.charCodeAt(0);
      if (code > 0xff) {
        throw new Error(`the character ${character} is not in the game's code page`);
      }
      post(0x102, code, 1);
    }
  } else if (params.move !== undefined) {
    const [, , lParam] = point(params.move[0], params.move[1]);
    moveTo(lParam);
  } else if (params.click !== undefined) {
    const button = BUTTONS[params.button ?? 'left'];
    if (button === undefined) {
      throw new Error(`no button ${params.button}`);
    }
    const [, , lParam] = point(params.click[0], params.click[1]);
    const hold = Math.max(1, params.hold ?? 2);
    // A press held `hold` frames, then its release; a double click's second press is the double click's message,
    // a frame after the first release, as Windows sends it within its double click's time.
    const press = (message, then) => {
      post(message, buttonsHeld() | button.flag, lParam);
      later(hold, () => {
        post(button.up, buttonsHeld() & ~button.flag, lParam);
        then();
      });
    };
    moveTo(lParam);
    later(1, () => press(button.down, () => {
      if (params.double === true) {
        later(1, () => press(button.double, () => {}));
      }
    }));
  } else if (params.wheel !== undefined) {
    const delta = Math.round(params.wheel * 120);
    const screen = Memory.alloc(8);
    screen.writeS32(virtualInput.cursor.x);
    screen.add(4).writeS32(virtualInput.cursor.y);
    native.clientToScreen(state.window, screen);
    post(0x20a, ((delta & 0xffff) << 16) | buttonsHeld(),
      ((screen.add(4).readS32() & 0xffff) << 16) | (screen.readS32() & 0xffff));
  } else {
    throw new Error('no input: key, text, move, click or wheel');
  }
}

// The program's screen: the menus before a game (no engine yet), the loading screen, the game, or the game's time
// standing (the original's menu over a game).
function screen() {
  const engine = ADDRESSES.engine.readPointer();
  if (engine.isNull()) {
    return 'menu';
  }
  if ((engine.add(ENGINE_STATE).readU32() & ENGINE_LOADING) !== 0) {
    return 'loading';
  }
  const timer = ADDRESSES.timer.readPointer();
  if (!timer.isNull() && timer.readU8() !== 0) {
    return 'paused';
  }
  return 'game';
}

// --- The interface -------------------------------------------------------------------------------------------------

// What the original's interface sees (#1340, docs/re/window.md, "The interface's controls"): the mouse's two points,
// what the cursor holds, the windows shown and the control under the cursor. The manager (`cUI_Manager_instance`,
// 0x756F40) holds its windows in fields of its object and in a vector; each control (`cUI_Control2`, 0x731B00) has
// its flags at +0x10 (bit 0 shown), its place against its parent's at +0x24 and +0x28, its width and height at +0x2C
// and +0x2E, its name at +0x30 and its parent at +0x50, and a window (`cUI_Window2`) its children in a vector at +0x78.
const UI = {
  manager: ptr('0x17eebbc'),   // the manager, 0 until it is made
  // The fields that hold windows: the game's, which `cUI_Manager_isCursorOverUi` (0x75AA90) tests, from the taskbar
  // (+0x80) to +0xD8, and the menus' from the main menu (+0x130). Only these are read: a start of the original hung
  // once while `state` read every word of the manager, in a race of the original's own at the end of the menus' UI
  // thread, whose flag of its end the waiting thread can write over (**hypothesis**: the reads, which raise Frida's
  // exceptions on the words that are no pointers, slowed the threads into it).
  fields: [[0x80, 0xdc], [0x130, 0x144]],
  windows: 0x124,              // the manager's vector of windows besides those of its fields
  focus: 0x148,                // the control that takes the keyboard's text (0x75AF80), or 0
  mouse: ptr('0xcddb5c'),      // cMouse (0x654F60)
};
const MOUSE = { point: 0x04, before: 0x0c, holds: 0x68 };   // what the cursor holds: its kind (1 an item), its id at +4
const CONTROL = { flags: 0x10, x: 0x24, y: 0x28, width: 0x2c, height: 0x2e, name: 0x30, parent: 0x50, children: 0x78 };
const MOST_CONTROLS = 4000;
const uiClasses = new Map();   // a vtable -> its class's name and its bases' names, by its RTTI

// A control's class and whether it is a control and a window, by its vtable's RTTI, or null for no such object.
function uiClass(object) {
  let vtable;
  try {
    vtable = object.readPointer();
  } catch (e) {
    return null;
  }
  const key = vtable.toString();
  let known = uiClasses.get(key);
  if (known === undefined) {
    known = null;
    try {
      const locator = vtable.sub(4).readPointer();
      const nameOf = (descriptor) => descriptor.add(8).readCString().replace(/^\.\?AV/, '').replace(/@@$/, '');
      const hierarchy = locator.add(0x10).readPointer();
      const count = hierarchy.add(8).readU32();
      const array = hierarchy.add(0xc).readPointer();
      const bases = [];
      for (let i = 0; i < count && i < 32; i += 1) {
        bases.push(nameOf(array.add(4 * i).readPointer().readPointer()));
      }
      known = { name: nameOf(locator.add(0xc).readPointer()), control: bases.includes('cUI_Control2'),
        window: bases.includes('cUI_Window2') };
    } catch (e) {
      known = null;
    }
    uiClasses.set(key, known);
  }
  return known;
}

// The classes whose controls are never named: their makings go through `cUI_Control2`'s default making (0x731A60),
// which writes nothing at +0x30, so that its 32 bytes hold what the heap held (#5335, docs/re/window.md, "The
// interface's controls").
const UNNAMED_CLASSES = new Set(['cUI_NetPortrait', 'cUI_DigitEdit']);

// A control's name, up to its first NUL within its 32 bytes, or null for a control of a class never named.
function controlName(control) {
  const kind = uiClass(control);
  if (kind !== null && UNNAMED_CLASSES.has(kind.name)) {
    return null;
  }
  const bytes = new Uint8Array(control.add(CONTROL.name).readByteArray(32));
  const end = bytes.indexOf(0);
  return String.fromCharCode(...bytes.slice(0, end < 0 ? 32 : end));
}

// A control's place on the screen: its own against its parent's, summed up its parents.
function controlRect(control) {
  let x = 0;
  let y = 0;
  for (let c = control, depth = 0; !c.isNull() && depth < 16; c = c.add(CONTROL.parent).readPointer(), depth += 1) {
    x += c.add(CONTROL.x).readS32();
    y += c.add(CONTROL.y).readS32();
  }
  return [x, y, control.add(CONTROL.width).readU16(), control.add(CONTROL.height).readU16()];
}

// The links of a tooltip's window (`cUI_Tooltip`, its click 0x6E74E0), the tutorial's and the notices' green words
// (OK, Skip Tutorial): up to four records of 20 bytes from +0x2180, each the index of the scripts' function it runs
// (through 0x499DA0 and the runner 0x46BA90), its place against the window's (+4, +8), its width and height (+0x0C,
// +0x0E); each named by its function, whose names the records of 0x54 bytes from `sdk_TRIGGER_NAME_BEGIN` hold.
const TOOLTIP_LINKS = { first: 0x2180, size: 20, count: 4 };
const FUNCTION_NAMES = { begin: ptr('0xaab708'), end: ptr('0xaab70c'), size: 0x54 };

function functionName(index) {
  const begin = FUNCTION_NAMES.begin.readPointer();
  const count = FUNCTION_NAMES.end.readPointer().sub(begin).toInt32() / FUNCTION_NAMES.size;
  return index < count ? begin.add(index * FUNCTION_NAMES.size).readCString() : null;
}

function tooltipLinks(tooltip, [x, y]) {
  const links = [];
  for (let i = 0; i < TOOLTIP_LINKS.count; i += 1) {
    const link = tooltip.add(TOOLTIP_LINKS.first + TOOLTIP_LINKS.size * i);
    const width = link.add(0x0c).readU16();
    const height = link.add(0x0e).readU16();
    if (width > 0 && height > 0) {
      const index = link.readU32();
      links.push({ name: functionName(index) ?? `link${i}`, class: `link ${i}, function ${index}`,
        rect: [x + link.add(4).readS32(), y + link.add(8).readS32(), width, height], children: [] });
    }
  }
  return links;
}

// The controls of a vector of a window's (its begin and end), each a pointer.
function vectorControls(window, offset) {
  const begin = window.add(offset).readPointer();
  const end = window.add(offset + 4).readPointer();
  const n = begin.isNull() ? 0 : Math.min(end.sub(begin).toInt32() / 4, 64);
  return Array.from({ length: n }, (_, i) => begin.add(4 * i).readPointer());
}

// The windows that keep controls of theirs apart from their children (+0x78), which `ui` lists among them (#4613,
// #5327), each as `{ control, field, alias }`, the alias a second name where several share the name or theirs is the
// buttons' default: the choice of the hero its panel's and its pedestals (`choiceOwn`); the menu over a game its five
// items, in its vector +0x158 (0x6BBBD0); and the controls of the busy dialog, the main menu, the bar, the portraits'
// column, the inventory, its tab sheet and its pages, the equipment and the statistics window below (#5334).
const ESC_MENU_ITEMS = 0x158;

// A control held in a window's object at `field` (`embedded`) or pointed to from it, as `{ control, field, alias }`,
// with `takes` where the window's own input tests it for a press by its rectangle (true) or never (false); without
// it the control's own class decides (`pressTaker`). A caller may add `unshown` where the window tests it shown or
// not, which `ui` leaves out of its list while it does not show, and `drawn: false` where the window draws it not,
// which a point's search then passes by (`controlsAt`).
function own(window, field, alias = null, embedded = false, takes = undefined) {
  return { control: embedded ? window.add(field) : window.add(field).readPointer(), field, alias, takes };
}

// The busy dialog's (docs/re/menus.md, "The busy dialog"): its two buttons, held in it, the first at +0x238 and the
// second at +0x17C, each offered a left press by its own input in the dialog's modes listed alone (0x721380), its
// mode at +0x154 (0x7208F0).
const BUSY = { mode: 0x154, buttons: [[0x238, 'first', [1, 3, 7, 8]], [0x17c, 'second', [2, 3, 5, 6, 8]]] };

function busyOwn(window) {
  const mode = window.add(BUSY.mode).readS32();
  return BUSY.buttons.map(([field, alias, modes]) => own(window, field, alias, true,
    modes.includes(mode) ? undefined : false));
}

// The main menu's (docs/re/menus.md, "The main menu's controls"): the labels of the page shown (+0x154), from its
// vector, the page 0's at +0x158, the Multiplayer's at +0x164, the Extras' at +0x170 (0x713670), each label shown on
// every page by its flags; and on the credits' page, 3, their Cancel, embedded at +0x18C.
const MAIN_MENU = { page: 0x154, pages: [0x158, 0x164, 0x170], cancel: 0x18c, credits: 3 };

function mainMenuOwn(window) {
  const page = window.add(MAIN_MENU.page).readS32();
  if (page === MAIN_MENU.credits) {
    return [own(window, MAIN_MENU.cancel, 'cancel', true)];
  }
  const vector = MAIN_MENU.pages[page];
  return vector === undefined ? [] : vectorControls(window, vector).map((control) => ({ control }));
}

// The bar's (docs/re/interface.md, "The bar's controls"): its five weapon slots, all `UI_TB_SKILL1`, at +0x164 and on,
// and its five art slots, all `UI_TB_SPELL1`, at +0x178 and on; the points' "+" embedded at +0x18C; and the belt's
// five slots, each a potion's button embedded at +0x258 and an empty flask's at +0x604, 0xBC apart, and its two
// clips embedded at +0x9B0 and +0xA2C (0x6E4DF0).
const TASKBAR = { weapons: 0x164, arts: 0x178, slots: 5, points: 0x18c, potions: 0x258, flasks: 0x604, belt: 0xbc,
  clips: [[0x9b0, 'left-clip'], [0xa2c, 'right-clip']] };

// Whether the belt shows, as the bar's input and its draw ask it (0x81B280, a method of the object at 0x182EE78, which
// it does not read): the setting `SHOWPOTIONS` not 0, without which the bar neither draws its belt nor offers its
// potions a press, whatever their flags (docs/re/window.md, "The windows' own controls").
const BELT_SHOWS = { method: ptr('0x81b280'), object: ptr('0x182ee78') };
const beltShows = new NativeFunction(BELT_SHOWS.method, 'uint8', ['pointer'], 'thiscall');

function taskbarOwn(window) {
  const controls = [];
  for (let i = 0; i < TASKBAR.slots; i += 1) {
    controls.push(own(window, TASKBAR.weapons + 4 * i, `weapon${i}`, false, true),
      own(window, TASKBAR.arts + 4 * i, `art${i}`, false, true));
  }
  controls.push(own(window, TASKBAR.points, 'points', true, true));
  const drawn = beltShows(BELT_SHOWS.object) !== 0;
  for (let i = 0; i < TASKBAR.slots; i += 1) {
    controls.push({ ...own(window, TASKBAR.potions + TASKBAR.belt * i, `potion${i}`, true, drawn), drawn },
      { ...own(window, TASKBAR.flasks + TASKBAR.belt * i, `flask${i}`, true, false), drawn });
  }
  controls.push(...TASKBAR.clips.map(([field, alias]) => ({ ...own(window, field, alias, true, false), drawn })));
  return controls;
}

// The portraits' column's (docs/re/interface.md, "The portraits' column"): of each of its five entries, 0x194 apart
// (0x6D6430), the portrait and the horse's button embedded at +0x158 and +0x1D4, the bonuses' "+" embedded at +0x26C,
// and the ring's red and grey parts, the experience bar's frame and fill and the mount's bar's frame and fill at
// +0x250 to +0x264; each named by its entry. A left press is taken by the hero's horse's button and the followers'
// portraits alone, the hero's portrait taking the right button's (0x6D6C70).
const MERC = { entries: 5, entry: 0x194, embedded: [[0x158, 'portrait'], [0x1d4, 'horse'], [0x26c, 'bonuses']],
  fields: [[0x250, 'ring'], [0x254, 'ring-grey'], [0x258, 'experience-frame'], [0x25c, 'experience'],
    [0x260, 'mount-frame'], [0x264, 'mount']] };

function mercOwn(window) {
  const controls = [];
  for (let k = 0; k < MERC.entries; k += 1) {
    const at = MERC.entry * k;
    for (const [field, alias] of MERC.embedded) {
      const takes = alias === 'horse' ? k === 0 : alias === 'portrait' && k > 0;
      controls.push(own(window, field + at, `${alias}${k}`, true, takes));
    }
    for (const [field, alias] of MERC.fields) {
      controls.push(own(window, field + at, `${alias}${k}`, false, false));
    }
  }
  return controls;
}

// The inventory's (docs/re/inventory.md, §2): its tab sheet at +0x154 and its sort button embedded at +0x158.
const INVENTORY = { sheet: 0x154, sort: 0x158 };

// A tab sheet's (`cUI_TabSheet`, the inventory's, the combat master's and the merchant's): of each entry of its tab
// control (`cUI_TabControl`, which the sheet's making 0x729640 allocates and points to from +0x78; its entries of 24
// bytes from its +0x78 to +0x7C), the tab's picture (+0x10), which takes the page's name as its second name, so that
// `ui press` finds the tab by the page's name; and before it the page (+0x14) of the entry selected alone (+0x84, a
// u16 that the selection 0x729260 writes, the pages' largest width beside it at +0x86), which the sheet draws: every
// page keeps its flag 1, and a page not drawn would stand under the cursor. A tab takes a press within its picture's
// rectangle moved 4 pixels down (`cUI_TabControl`'s 0x728350), before the page is offered it.
const TAB_SHEET = { control: 0x78, entries: 0x78, entry: 24, picture: 0x10, page: 0x14, selected: 0x84,
  press: [0, 4] };

function tabSheetOwn(sheet) {
  const tabs = sheet.add(TAB_SHEET.control).readPointer();
  if (tabs.isNull()) {
    return [];
  }
  const begin = tabs.add(TAB_SHEET.entries).readPointer();
  const end = tabs.add(TAB_SHEET.entries + 4).readPointer();
  const n = begin.isNull() ? 0 : Math.min(end.sub(begin).toInt32() / TAB_SHEET.entry, 16);
  const selected = tabs.add(TAB_SHEET.selected).readU16();
  const controls = [];
  for (let i = 0; i < n; i += 1) {
    const entry = begin.add(TAB_SHEET.entry * i);
    const page = entry.add(TAB_SHEET.page).readPointer();
    if (i === selected) {
      controls.push({ control: page, field: null, alias: `page${i}` });
    }
    const name = uiClass(page) === null ? `tab${i}` : controlName(page);
    controls.push({ control: entry.add(TAB_SHEET.picture).readPointer(), field: null, alias: name, takes: true,
      shift: TAB_SHEET.press });
  }
  return controls;
}

// The tab sheet's pages' (docs/re/inventory.md, §2): the spells' page its three grounds embedded at +0x158, +0x1D4
// and +0x250; the combos' page its four slots `UI_IV_COMBO0` to `UI_IV_COMBO3` at +0x154 to +0x160.
const SPELL_TAB = [[0x158, 'ground0'], [0x1d4, 'ground1'], [0x250, 'ground2']];
const COMBO_TAB = { slots: 0x154, count: 4 };

function comboTabOwn(page) {
  return Array.from({ length: COMBO_TAB.count },
    (_, i) => own(page, COMBO_TAB.slots + 4 * i, `combo${i}`, false, true));
}

// The equipment's (docs/re/inventory.md, §4): its 32 slots' fields at +0x15C + 4 · slot, each `slot<N>` by the
// creature's slot of equipment (0x6B7700), which its input tests by their rectangles alone, shown or not
// (0x6B685D–0x6B688E); the static embedded at +0x1DC; and the Dwarf's smithing button embedded at +0x258, which takes
// a press for a Dwarf (the type 8) with the skill 33 (`SMITHING`) alone (0x6B689C).
const EQUIPMENT = { slots: 0x15c, count: 32, ground: 0x1dc, smith: 0x258 };
const SMITHING = { type: 8, skill: 33 };

// Whether the hero is a Dwarf holding the skill 33 in a slot, at a base or an items' bonus above 0.
function smithing() {
  const object = hero();
  if (object === null || object.add(CREATURE.type).readU32() !== SMITHING.type) {
    return false;
  }
  const stats = object.add(STATS);
  return [...Array(SKILL_SLOTS).keys()].some((i) => stats.add(STAT.skills + i).readU8() === SMITHING.skill
    && stats.add(STAT.skillBases + i).readU8() + stats.add(STAT.skillBonuses + i).readU8() > 0);
}

function equipmentOwn(window) {
  const controls = [];
  for (let slot = 0; slot < EQUIPMENT.count; slot += 1) {
    controls.push({ ...own(window, EQUIPMENT.slots + 4 * slot, `slot${slot}`, false, true), unshown: true });
  }
  controls.push(own(window, EQUIPMENT.ground, null, true, false),
    own(window, EQUIPMENT.smith, 'smith', true, smithing()));
  return controls;
}

// The statistics window's (docs/re/character.md, "The window"), all embedded: the header's bar at +0x154, the close
// button at +0x210, the eight "+" buttons from +0x2CC and eight more buttons from +0x8AC, 0xBC apart (0x6AC470), and
// the two backgrounds at +0xE8C and +0xF08.
const STATS_WINDOW = { header: 0x154, close: 0x210, plus: 0x2cc, more: 0x8ac, pluses: 8, step: 0xbc,
  backgrounds: [[0xe8c, 'background0'], [0xf08, 'background1']] };

function statisticsOwn(window) {
  const controls = [own(window, STATS_WINDOW.header, 'header', true), own(window, STATS_WINDOW.close, 'close', true)];
  for (let i = 0; i < STATS_WINDOW.pluses; i += 1) {
    controls.push(own(window, STATS_WINDOW.plus + STATS_WINDOW.step * i, `plus${i}`, true, true));
  }
  for (let i = 0; i < STATS_WINDOW.pluses; i += 1) {
    controls.push(own(window, STATS_WINDOW.more + STATS_WINDOW.step * i, `more${i}`, true, false));
  }
  controls.push(...STATS_WINDOW.backgrounds.map(([field, alias]) => own(window, field, alias, true, false)));
  return controls;
}

const OWN_CONTROLS = {
  cUI_Character: (window) => choiceOwn(window),
  cUI_EscMenu: (window) => vectorControls(window, ESC_MENU_ITEMS).map((control) => ({ control })),
  cUI_BusyDlg: busyOwn,
  cUI_MainMenu: mainMenuOwn,
  cUI_Taskbar2: taskbarOwn,
  cUI_Mercenary: mercOwn,
  cUI_Inventory3: (window) => [own(window, INVENTORY.sheet), own(window, INVENTORY.sort, 'sort', true, true)],
  cUI_TabSheet: tabSheetOwn,
  cUI_SpellTab: (page) => SPELL_TAB.map(([field, alias]) => own(page, field, alias, true, false)),
  cUI_ComboTab: comboTabOwn,
  cUI_Equipment: equipmentOwn,
  cUI_StatisticsChar: statisticsOwn,
};

// The controls shown, from the manager's windows down: each with its name, class, rectangle and children shown, and
// in its press's facts (`apart`) the controls it keeps apart in their order, those it tests unshown among them.
function uiTree() {
  const manager = UI.manager.readPointer();
  if (manager.isNull()) {
    return { windows: [], focus: null };
  }
  const seen = new Set();
  let count = 0;
  const describe = (control, unshown = false) => {
    const kind = uiClass(control);
    if (kind === null || !kind.control || seen.has(control.toString()) || count >= MOST_CONTROLS) {
      return null;
    }
    seen.add(control.toString());
    count += 1;
    const bits = control.add(CONTROL.flags).readU32();
    if ((bits & 1) === 0 && !unshown) {
      return null;
    }
    const node = { name: controlName(control), class: kind.name, rect: controlRect(control),
      children: [] };
    const apart = [];
    pressFacts(node, { window: kind.window, bits, apart,
      command: kind.name === 'cUI_StaticText64' && !control.add(STATIC_TEXT_COMMAND).readPointer().isNull() });
    if ((bits & 1) === 0) {
      return node;
    }
    if (kind.name === 'cUI_Tooltip') {
      for (const link of tooltipLinks(control, node.rect)) {
        apart.push(pressFacts(link, { kept: true, takes: true }));
        node.children.push(link);
      }
    }
    const owns = OWN_CONTROLS[kind.name];
    if (owns !== undefined) {
      // The controls that the window keeps apart from its children (#4613), first, so that the point's search finds
      // them before the pictures behind them.
      for (const own of owns(control)) {
        const child = describe(own.control, own.unshown);
        if (child !== null) {
          Object.assign(child, { field: own.field ?? null, alias: own.alias });
          Object.assign(child.press, { kept: true, takes: own.takes, shift: own.shift, drawn: own.drawn });
          if (child.class === 'cUI_Button2') {
            child.enabled = (own.control.add(CONTROL.flags).readU32() & ENABLED) !== 0;
          }
          apart.push(child);
          if ((child.press.bits & 1) !== 0) {
            node.children.push(child);
          }
        }
      }
    }
    if (kind.window) {
      const begin = control.add(CONTROL.children).readPointer();
      const end = control.add(CONTROL.children + 4).readPointer();
      const n = Math.min(end.sub(begin).toInt32() / 4, MOST_CONTROLS);
      for (let i = 0; i < n; i += 1) {
        const child = describe(begin.add(4 * i).readPointer());
        if (child !== null) {
          node.children.push(child);
        }
      }
    }
    return node;
  };
  const windows = [];
  const top = (pointer, field) => {
    if (!pointer.isNull()) {
      const node = describe(pointer);
      if (node !== null) {
        node.field = field;
        windows.push(node);
      }
    }
  };
  for (const [first, last] of UI.fields) {
    for (let offset = first; offset <= last; offset += 4) {
      top(manager.add(offset).readPointer(), offset);
    }
  }
  const begin = manager.add(UI.windows).readPointer();
  const end = manager.add(UI.windows + 4).readPointer();
  const n = Math.min(end.sub(begin).toInt32() / 4, MOST_CONTROLS);
  for (let i = 0; i < n; i += 1) {
    top(begin.add(4 * i).readPointer());
  }
  // The keyboard's focus by its control's name, or by its class where it has none (a digit edit's).
  const focus = manager.add(UI.focus).readPointer();
  const focusKind = focus.isNull() ? null : uiClass(focus);
  return { windows, focus: focusKind === null ? null : controlName(focus) ?? focusKind.name,
    flags: manager.add(MANAGER_FLAGS).readU32() };
}

// A node's facts for a press, which `ui` does not send: whether it is a window, its flags, a static text's command, the
// controls it keeps apart (`apart`), and for a control that a window keeps apart whether that window tests it itself
// (`takes`), its rectangle's shift and whether that window draws it (`drawn`, false where not).
function pressFacts(node, facts) {
  Object.defineProperty(node, 'press', { value: facts, enumerable: false });
  return node;
}

// The manager's flags (+0x08): 0x1 before a game, 0x4 in a game, 0x10 the menu over a game and the vector alone
// offered a press, 0x80 every key and mouse event taken before any window; and the word that, not 0, has every event
// taken so (docs/re/window.md, "A press's way through the windows").
const MANAGER_FLAGS = 0x08;
const PRESSES_TAKEN = ptr('0x9ec530');

// The order in which the manager offers a press to its windows (`cUI_Manager_receiveEvent`, 0x757840), by their
// fields, `vector` the windows of its vector (+0x124) from first to last: the busy dialog alone while it shows, which
// takes every press, no other window offered it then (0x757B6C, 0x757BA9, 0x757C48); before a game the menus; in a
// game the row of the first window of `rows` shown, taken by that window where `taken` and none took it, else the
// vector and the fields in their order. The players' trade's accept, offered between the vector and the fields, is a
// network game's and left out.
const PRESS_ORDER = {
  busy: 0x144,
  menus: [0x130, 0x134, 0x138, 0x13c, 0x140],
  escMenuAlone: [0xb0, 'vector'],
  rows: [
    { shown: 0xac, offered: [0xac, 0xb0] },
    { shown: 0xd0, offered: [0xd0, 0xb0] },
    { shown: 0xbc, offered: [0xbc, 0xb0] },
    { shown: 0xb0, offered: [0xac, 0xd0, 0xb0] },
    { shown: 0x94, offered: ['vector', 0x94, 0xac, 0xb0] },
    { shown: 0xb4, offered: [0xb4, 0xb0], taken: true },
    { shown: 0xc4, offered: [0xc4, 0xb0], taken: true },
  ],
  fields: [0xa8, 0xa0, 0xc8, 0xd8, 0x80, 0x84, 0x88, 0x9c, 0x98, 0xa4, 0x90, 0x8c, 0xd4, 0xb4, 0xb8, 0xb0, 0x94, 0xac,
    0xbc, 0xd0, 0xc0, 0xc4, 0xcc],
};

// The classes whose own input takes a left press inside them with their bit 2 (`ENABLED`) set (docs/re/window.md, "A
// press within a window"): a static text only with its command (+0x98); a list box with its rows' bit 0x2000000 clear,
// whatever its bit 2; and the edit's, the digit edit's and the combo box's, whose inputs are not read, as a button's.
const PRESS_TAKERS = new Set(['cUI_Button2', 'cUI_RadioButton2', 'cUI_StaticText64', 'cUI_StaticText64FX',
  'cUI_Scrollbar', 'cUI_EditControl', 'cUI_DigitEdit', 'cUI_Combobox']);
const STATIC_TEXT_COMMAND = 0x98;
const LISTBOX_ROWS_OFF = 0x2000000;

// The windows and controls whose own input offers a press otherwise than `cUI_Window2`'s (docs/re/window.md, "The
// windows' own controls"): `children: false` where it offers its children none; `gated` where without its bit 2 it
// offers its own controls none either; `takersFirst` where it tests its own before the page it holds; `inside` where it
// takes a press inside its rectangle, or inside these places of it, that none of its controls took; `everywhere` where
// it takes every press, wherever its point.
const PRESS_WINDOWS = {
  cUI_Taskbar2: { gated: true },
  cUI_Mercenary: { children: false },
  cUI_TabSheet: { gated: true, takersFirst: true },
  cUI_InventoryTab: { children: false },
  cUI_SpellTab: { children: false },
  cUI_StatsTab: { children: false },
  cUI_ComboTab: { children: false, gated: true, inside: true },
  cUI_Equipment: { gated: true, inside: true },
  // The skills' button's place and the gold's line (0x6A6110).
  cUI_StatisticsChar: { inside: [[680, 50, 100, 20], [723, 368, 844, 385]] },
  cUI_EscMenu: { gated: true, everywhere: true },
  cUI_Tooltip: { inside: true },
};

// A control's name in a path: its name, its class where it has none, and its second name after it, as `ui` lists it.
function pathName(node) {
  const name = node.name ?? node.class;
  return node.alias ? `${name} (${node.alias})` : name;
}

// Whether a point lies within a rectangle `[x, y, width, height]` moved by `shift`, both edges included, as the point
// test of `cUI_Control2` (0x732420) holds it.
function holdsPoint([left, top, width, height], x, y, [dx, dy] = [0, 0]) {
  return x >= left + dx && x <= left + dx + width && y >= top + dy && y <= top + dy + height;
}

// The path of names, from `node`, to the control that takes a left press at (x, y) with the cursor empty, or null for
// none: a window's children from first to last, then the controls it keeps apart, then its own places
// (`PRESS_WINDOWS`); each control in it as `pathName` gives it.
function pressTaker(node, x, y) {
  const facts = node.press ?? {};
  const name = pathName(node);
  const kept = facts.apart ?? [];
  if (!facts.window && kept.length === 0) {
    const enabled = ((facts.bits ?? 0) & ENABLED) !== 0;
    const takes = node.class === 'cUI_Listbox2' ? ((facts.bits ?? 0) & LISTBOX_ROWS_OFF) === 0
      : node.class === 'cUI_StaticText64' ? enabled && facts.command : enabled && PRESS_TAKERS.has(node.class);
    return takes && holdsPoint(node.rect, x, y) ? [name] : null;
  }
  const rule = PRESS_WINDOWS[node.class] ?? {};
  const offers = ((facts.bits ?? 0) & ENABLED) !== 0;
  const within = (child) => {
    const path = pressTaker(child, x, y);
    return path === null ? null : [name, ...path];
  };
  if (facts.window && offers && rule.children !== false) {
    for (const child of node.children.filter((c) => !c.press?.kept)) {
      const path = within(child);
      if (path !== null) {
        return path;
      }
    }
  }
  if (rule.gated && !offers) {
    return null;
  }
  const order = rule.takersFirst
    ? [...kept.filter((c) => c.press.takes === true), ...kept.filter((c) => c.press.takes !== true)] : kept;
  for (const child of order) {
    if (child.press.takes === true && holdsPoint(child.rect, x, y, child.press.shift)) {
      return [name, pathName(child)];
    }
    if (child.press.takes === undefined) {
      const path = within(child);
      if (path !== null) {
        return path;
      }
    }
  }
  if (rule.everywhere) {
    return [name];
  }
  const places = rule.inside === true ? [node.rect] : rule.inside ?? [];
  return holdsPoint(node.rect, x, y) && places.some((place) => holdsPoint(place, x, y)) ? [name] : null;
}

// The windows of `windows` (`uiTree`'s, each with its manager's field or none for the vector's) that the manager
// offers a press, in its order (`PRESS_ORDER`), and the window that takes it where none of them does, or null.
function pressOrder(windows, flags) {
  const byField = new Map(windows.filter((w) => w.field !== undefined).map((w) => [w.field, w]));
  const vector = windows.filter((w) => w.field === undefined);
  const pick = (fields) => fields.flatMap((f) => (f === 'vector' ? vector : byField.has(f) ? [byField.get(f)] : []));
  const busy = byField.get(PRESS_ORDER.busy);
  if (busy !== undefined) {
    return { order: [busy], taker: busy };
  }
  if ((flags & 0x1) !== 0) {
    return { order: pick(PRESS_ORDER.menus), taker: null };
  }
  if ((flags & 0x4) === 0) {
    return { order: [], taker: null };
  }
  if ((flags & 0x10) !== 0) {
    return { order: pick(PRESS_ORDER.escMenuAlone), taker: null };
  }
  const row = PRESS_ORDER.rows.find((r) => byField.has(r.shown));
  if (row !== undefined) {
    return { order: pick(row.offered), taker: row.taken ? byField.get(row.shown) : null };
  }
  return { order: [...vector, ...pick(PRESS_ORDER.fields)], taker: null };
}

// The path of names, the window's first, of the control that takes a left press at a point with the cursor empty, by
// the original's order (docs/re/window.md, "A press's way through the windows"); where none that the driver knows
// takes it, the deepest control shown and drawn whose rectangle holds the point in the first window offered that
// holds it, a window's own input not read being what may take it there; empty where every press is taken before the
// windows.
function controlsAt(windows, x, y, flags) {
  if (PRESSES_TAKEN.readU32() !== 0 || (flags & 0x80) !== 0) {
    return [];
  }
  const { order, taker } = pressOrder(windows, flags);
  for (const window of order) {
    const path = pressTaker(window, x, y);
    if (path !== null) {
      return path;
    }
  }
  if (taker !== null) {
    return [pathName(taker)];
  }
  let best = [];
  const walk = (node, path) => {
    if (node.press?.drawn === false) {
      return;
    }
    const here = [...path, pathName(node)];
    if (holdsPoint(node.rect, x, y) && here.length > best.length) {
      best = here;
    }
    for (const child of node.children) {
      walk(child, here);
    }
  };
  for (const window of order) {
    walk(window, []);
    if (best.length > 0) {
      break;
    }
  }
  return best;
}

// The interface's own view of the mouse: its point and the point before, which the interface tests a click at, what
// the cursor holds, the control that a left press at each point reaches (`controlsAt`), and the keyboard's focus.
// The windows are read only in a game or with the tree asked for, not while the menus' and the loading screens' UI
// thread comes and goes.
function uiState(withTree) {
  const mouse = UI.mouse.readPointer();
  const out = { buttons: buttonsHeld() };
  if (!mouse.isNull()) {
    out.point = [mouse.add(MOUSE.point).readS32(), mouse.add(MOUSE.point + 4).readS32()];
    out.before = [mouse.add(MOUSE.before).readS32(), mouse.add(MOUSE.before + 4).readS32()];
    const holds = mouse.add(MOUSE.holds).readPointer();
    out.holds = holds.isNull() ? null : { kind: holds.readU16(), id: holds.add(4).readU32() };
  }
  if (!withTree && !['game', 'paused'].includes(screen())) {
    return out;
  }
  const tree = uiTree();
  out.focus = tree.focus;
  if (out.point !== undefined) {
    out.under = controlsAt(tree.windows, ...out.point, tree.flags);
    out.under_before = controlsAt(tree.windows, ...out.before, tree.flags);
  }
  if (withTree) {
    out.windows = tree.windows;
  }
  return out;
}

// The choice of the hero (`cUI_Character`, docs/re/menus.md, "The choice of the hero"): its mode (+0x390), the
// figure or pedestal chosen (+0x1D6, -1 none), and its panel's controls and its eight pedestals, which it keeps
// apart from its children (+0x78). Its making (0x710270) puts each panel's control into a field of its own and into
// `cUI_Window2`'s vector +0x90 (its begin and end), which nothing walks for the window's drawing or input: the
// window's own draw (0x70F760) and press (0x70EE60) take each control by its field, by the mode, where
// `cUI_Window2`'s walk the children alone (0x7277B0, 0x726FF0). One, the rename's button, keeps the buttons' default
// name, and goes here by the key of the tooltip its making gives it.
const CHOICE = { mode: 0x390, figure: 0x1d6, combo: 0x300, controls: 0x90, pedestals: 0x1b4, count: 8 };
const CHOICE_TOOLTIPS = { 0x3c0: 'UI_CHAR_RENAME' };
const CHOICE_FIELDS = [0x300, 0x398, 0x39c, 0x3a0, 0x3a4, 0x3a8, 0x3ac, 0x3b0, 0x3b4, 0x3b8, 0x3bc, 0x3c0];
const DEFAULT_BUTTON = 'DEFAULT_BUTTON';   // a button's name until its maker names it (0x72A8F0)
const ENABLED = 0x4;                 // a control's flag that takes a press (Start Game's, cleared until a choice)
// The difficulty's combo box (`cUI_Combobox`, +0x300): its levels offered are its items of 40 bytes between +0x78
// and +0x7C (0x710190 makes bronze up to the highest opened), the level chosen +0x84 (0xFFFF none), its list open
// while the flag 0x8000 of +0x10 is set, and +0x144 the row that its last drawing found under the cursor (-1 none,
// 0x72FCD0), which a press on the open list chooses (0x730280).
const COMBOBOX = { begin: 0x78, end: 0x7c, item: 0x28, chosen: 0x84, open: 0x8000, hovered: 0x144 };
// A pedestal (`cUI_NetGranny`, a window of its own, +0x1B4 + 4 * its slot): the summary of its class or saved hero
// from +0x2FC (0x6F4E60), the level a u32 and the class the next, and the hero's wins of each of six difficulties
// from bronze, a byte each from +0x3E9 (0x6F4F20).
const PEDESTAL = { level: 0x2fc, class: 0x300, wins: 0x3e9, difficulties: 6 };

// The choice's own controls, the panel's in their vector's order and then the pedestals: each its object, its field
// in the window and the driver's second name for it, the tooltip's key or `pedestalN`.
function choiceOwn(window) {
  const own = [];
  for (const control of vectorControls(window, CHOICE.controls)) {
    const field = CHOICE_FIELDS.find((f) => window.add(f).readPointer().equals(control));
    const unnamed = controlName(control) === DEFAULT_BUTTON;
    own.push({ control, field, alias: unnamed ? CHOICE_TOOLTIPS[field] ?? null : null });
  }
  for (let slot = 0; slot < CHOICE.count; slot += 1) {
    const field = CHOICE.pedestals + 4 * slot;
    const control = window.add(field).readPointer();
    if (!control.isNull()) {
      own.push({ control, field, alias: `pedestal${slot}`, slot, takes: true });
    }
  }
  return own;
}

function choiceWindow() {
  const manager = UI.manager.readPointer();
  if (manager.isNull()) {
    return null;
  }
  for (const [first, last] of UI.fields) {
    for (let offset = first; offset <= last; offset += 4) {
      const window = manager.add(offset).readPointer();
      const kind = window.isNull() ? null : uiClass(window);
      if (kind !== null && kind.name === 'cUI_Character' && (window.add(CONTROL.flags).readU32() & 1) !== 0) {
        return { window, field: offset };
      }
    }
  }
  return null;
}

function choiceState() {
  const found = choiceWindow();
  if (found === null) {
    return null;
  }
  const { window, field } = found;
  const combo = window.add(CHOICE.combo).readPointer();
  const comboKind = combo.isNull() ? null : uiClass(combo);
  const flags = comboKind === null ? 0 : combo.add(CONTROL.flags).readU32();
  const chosen = comboKind === null ? 0xffff : combo.add(COMBOBOX.chosen).readU16();
  const items = comboKind === null ? 0
    : combo.add(COMBOBOX.end).readPointer().sub(combo.add(COMBOBOX.begin).readPointer()).toInt32();
  const controls = choiceOwn(window).map((own) => {
    const kind = uiClass(own.control);
    const bits = own.control.add(CONTROL.flags).readU32();
    const out = { name: kind === null ? null : controlName(own.control), alias: own.alias,
      class: kind === null ? null : kind.name, field: own.field ?? null, rect: controlRect(own.control),
      shown: (bits & 1) !== 0, enabled: (bits & ENABLED) !== 0 };
    if (own.slot !== undefined) {
      out.slot = own.slot;
      out.level = own.control.add(PEDESTAL.level).readU32();
      out.hero_class = own.control.add(PEDESTAL.class).readU32();
      out.wins = [...new Uint8Array(own.control.add(PEDESTAL.wins).readByteArray(PEDESTAL.difficulties))];
    }
    return out;
  });
  return {
    field,
    mode: window.add(CHOICE.mode).readS32(),
    figure: window.add(CHOICE.figure).readS8(),
    controls,
    combo: comboKind === null ? null : {
      class: comboKind.name,
      rect: controlRect(combo),
      shown: (flags & 1) !== 0,
      open: (flags & COMBOBOX.open) !== 0,
      levels: items / COMBOBOX.item,
      chosen: chosen === 0xffff ? null : chosen,
      hovered: combo.add(COMBOBOX.hovered).readS32(),
    },
  };
}

// --- The world -----------------------------------------------------------------------------------------------------

// The world's objects, the hero, the clock and the view (docs/re/objects.md).
const WORLD = {
  objects: ptr('0xad5c40'),          // sdk_OM: the object manager; its +4 and +8 the vector of the objects by id
  context: ptr('0x182ebe8'),         // sdk_CTX: the game's context; its +0x14 the local player's id
  clock: ptr('0xaa4540'),            // the clock (0x417560)
  // The clock's setters of its day's and night's rates (thiscall (clock, rate), a rate outside 0.2 to 5.0 made 1.0),
  // which the local hero's stats' recomputation (0x5796A0) calls with 1.0 and then for the items' effects 851 and 850.
  setDayRate: ptr('0x417640'),
  setNightRate: ptr('0x417680'),
  creature: ptr('0x8eb660'),         // cCreature's RTTI type descriptor
  teleport: ptr('0x54d9d0'),         // sdk_ENGINE_TP: thiscall (creature, cell x, cell y, floor, effect), 1 if placed
  setZoom: ptr('0x628130'),          // cWorldView_setZoom: thiscall (view, zoom)
  tick: ptr('0x60dd20'),             // cEngine_handleZoomInput: once a frame on the render thread, the engine in ECX
  setLevel: ptr('0x549500'),         // cCreature: thiscall (creature, level, flag), its stats' level setter 0x564D60
  statsLevel: ptr('0x564d60'),       // the stats' level setter: thiscall (stats, level, a, b); a 0 scales the level by
                                     // the difficulty, b 0 holds an NPC's at its sector's highest, b 1 takes it as
                                     // asked, at most 250 (docs/re/objects.md)
  addExperience: ptr('0x549520'),    // cCreature: thiscall (creature, points), its stats' addExperience 0x57E160
  strike: ptr('0x56b130'),           // a strike's resolution: thiscall (the defender's stats, the event 5, ...)
  cheats: ptr('0x182ee3c'),          // the console's cheat flags (0x615550): bit 1 its god mode, which `lord` toggles
  makeCreature: ptr('0x480d40'),     // FillSector's creature maker: thiscall (interpreter, cell x, cell y, 0, 0, type,
                                     // level, three items, 0, flags into +0x1F4, hostility), the creature made
  hostile: ptr('0x549000'),          // cCreature: thiscall (creature, id), whether it is hostile to that living one
  drop: ptr('0x559bf0'),             // cCreature: thiscall (creature, type, bonus, value, killer's id), one drop
  sectorExists: ptr('0x634840'),     // the world: thiscall (world, sector), whether the world has it
  sectorInfo: ptr('0x63cfc0'),       // the world: thiscall (world, sector), its information (SpawnValues')
  difficulty: ptr('0x182ee44'),      // the difficulty, 0 bronze to 4 niobium
  lowestRaise: ptr('0xad4c18'),      // by the difficulty's column: what CreateNPC adds to a sector's lowest level
  highestRaise: ptr('0xad4e1c'),     // and to its highest
  strikeEvent: ptr('0x89095c'),      // the vtable of the event that 0x4EA3F0 sends a creature it hits
  create: ptr('0x5fba40'),           // sdk_CREATE: the object manager makes an object, its id returned
  addArt: ptr('0x580750'),           // the stats: thiscall (stats, an art's entry of 22 bytes on the stack), adds it
  artIndex: ptr('0x581d40'),         // the stats: thiscall (stats, art), the index of its entry
  raiseArt: ptr('0x581f80'),         // the stats: thiscall (stats, index, levels, for good, no linked arts)
  startArt: ptr('0x562470'),         // the stats: thiscall (stats, time, kind, group), a use's regeneration of its kind
  setCombo: ptr('0x5813d0'),         // the stats: thiscall (stats, index, four arts as dwords, four levels as words, id)
  // The right button's order (0x6172C0): the art of the creature's form (thiscall (creature, art, 0)), and the engine's
  // sender of an order to a creature (thiscall (engine, creature, event)), which hands it to the creature's handler.
  formArt: ptr('0x552370'),
  sendOrder: ptr('0x617030'),
  creatureEvent: ptr('0x89095c'),    // cEvent_creature's virtual table; an event of 0x44 bytes
  learnSkill: ptr('0x581120'),       // the stats: thiscall (stats, skill), into the first empty slot at the base 1, a
                                     // skill to learn (+0x44) taken, the stats made anew
  raiseSkill: ptr('0x5824a0'),       // the stats: thiscall (stats, slot, amount, 1), the slot's base raised by the
                                     // amount where that many skill points (+0x42) are left, they taken, the stats made
                                     // anew; else (or with 0 for 1) its bonus raised
  recompute: ptr('0x5796a0'),        // the stats' recomputation: thiscall (stats, ...), A, D and their multipliers
  addEffect: ptr('0x582d50'),        // the stats: thiscall (stats, id, whole, value, seconds, art, 0, 0, 0), an effect
  addGold: ptr('0x57fd80'),          // the stats: thiscall (stats, amount), the gold's handler: adds the amount (less
                                     // than 0 too) when the integrity test 0x590730 passes, else kills the hero for
                                     // good, so the gold is never written directly
  makeObject: ptr('0x5fb530'),       // the object manager: thiscall (manager, type, id, two flags), an object of the type, its id
  hire: ptr('0x54cf70'),             // sdk_HIRE: thiscall (master, creature, keep byte, network flag), as SetNPCState's
                                     // 0x4B hires (0x462A63: the keep byte 1)
  slotOf: ptr('0x54acc0'),           // cCreature: thiscall (creature, type), the slot an item of the type goes in
  putInSlot: ptr('0x555e00'),        // cCreature: thiscall (creature, slot, object's id, 1), the object put there, as a
                                     // juggler's roll of 9 takes its instrument (0x4F2A47, docs/re/ai.md)
  // The cells (docs/re/movement.md, "Which cells may be walked on"): a position is 16 bytes, the sector's number
  // (u16, 0 to look it up), x and y (i32, cells or world units) and the floor (u8 at +0x0C); a layer is 0 for the
  // ground, else the Static.PAK record of a building's floor.
  toCell: ptr('0x6224e0'),           // a position: thiscall (cell position out, world position), x and y by the side
  sectorOfCell: ptr('0x635d10'),     // the world: thiscall (world, cell position), its sector's number filled in, not 0
  cell: ptr('0x634c50'),             // the world: thiscall (world, cell position, layer), its cell of 32 bytes, or 0
  walkable: ptr('0x636c10'),         // the world: thiscall (world, cell position, layer), whether it may be walked on
  height: ptr('0x636520'),           // the world: thiscall (world, world position, layer), the height it stands at
  floorOf: ptr('0x6354d0'),          // the world: thiscall (world, cell position, n), floor n of the building there (0
                                     // the building itself), its record, or 0
  floors: ptr('0x635400'),           // the world: thiscall (world, building), the count of its floors
  record: ptr('0x635e50'),           // the world: thiscall (world, index), Static.PAK's record of 64 bytes, cached
  mayStand: ptr('0x4ebca0'),         // cCreature: thiscall (creature, cell position, layer, 1), its own test of a cell
  triggerCells: ptr('0xab44c8'),     // the root of the scripts' tree of the trigger cells (0x4BF460)
  runScript: ptr('0x46bf40'),        // cdecl (name, object or 0, 0): runs the hero's tree's function of that name, found
                                     // case aside (0x859690), through the runner 0x46BA90, as the calendar's timers do
  // The weather (docs/re/weather.md): the renderer's object, which 0x417E70 makes once, and its handler of the events
  // of the weather, which the console's `setrain` calls with an event kept on this machine.
  renderer: ptr('0xaa4544'),
  weatherEvent: ptr('0x419a70'),     // the renderer: thiscall (renderer, cEventWeather*)
  weatherVtable: ptr('0x890928'),    // cEventWeather's vtable: +8 the kind, +0x0C the value, +0x14 kept on this machine
  // The timer's pause setter, thiscall (timer, flag), which the key P, the options, the map and the scripts'
  // GameActive call on the timer (docs/re/menus.md): it writes the flag into the timer's first byte, a pause records
  // its start (+0x50), and its end the span (+0x54) and the frame's last time (+0x38) as now, so that the frame after
  // a pause takes none of its time (#4108).
  setPause: ptr('0x641720'),
  // cCreature: thiscall (creature, 1, 0), stops what it does where it is not idle: the AI's state 0 and the action 0
  // (docs/re/ai.md, "The holds that stop").
  stop: ptr('0x54e6d0'),
};
const CELL = 53.66563;               // a cell's side in world units
const CREATURE = {
  id: 0x0c, type: 0x10, x: 0x1c, y: 0x20, floor: 0x24, layer: 0x2c, ai: 0xfc, aiSub: 0xfe, target: 0x104,
  action: 0x150, actionSub: 0x152, gait: 0x1f8, dialogue: 0x245, experience: 0x3b4, level: 0x3fe, most: 0x4d4,
  health: 0x4d8,
  // Its side, its flags word and its master's id, -1 or 0 for none (docs/re/ai.md, "Followers").
  side: 0x1f0, flags: 0x1f4, master: 0x251,
  // The marks of a creature made during a sector's Enter (docs/re/spawning.md, #1103): the object's (+0x14 bit 31),
  // which CreateNPC (0x482510) and FillSector's creature maker (0x480D40) set, and by which the sector's exit handler
  // destroys it, and the maker's alone (+0x2B8 bit 0x80), by which the exit handler keeps it to put back.
  objectFlags: 0x14, marks: 0x2b8,
  // Its 19 equipment slots, an object's id each (docs/re/equipment.md).
  slots: 0x1a4,
  // Its home, a position of 13 bytes (the sector's word, x and y in world units, the floor), where an animal strolls
  // and a guard keeps its post, and where the hero rises after its death (0x5413ED): StartPosition (0x491B30) and
  // cEngine::cEngine copy the hero's position into it, SetNPCState's 0x4D sets it (docs/re/netscript.md).
  home: 0x2b9, homeX: 0x2bd, homeY: 0x2c1, homeFloor: 0x2c5,
  // Its hold (docs/re/ai.md, "A held creature"): the bit 0x40000 of +0x200 while it is held, and its timer's period
  // and count (floats, seconds), whose firing as the count passes the period clears the bit.
  holds: 0x200, period: 0x204, count: 0x208,
};
const HELD = 0x40000;
const SLOTS = 19;
const CLOCK = { dayRate: 0x10, nightRate: 0x14, hours: 0x20, minutes: 0x22, seconds: 0x24, fraction: 0x28 };
// A creature's stats at +0x3A8 (docs/re/fight.md, docs/re/items.md, "The bonus slots in the values").
const STATS = 0x3a8;
const STAT = {
  speeds: 0x3c, attributes: 0x10, base: 0x4a, level: 0x56, attack: 0x5a, defence: 0x5e, resistances: 0x66,
  most: 0x76, least: 0x86, itemMultipliers: 0x96, multipliers: 0xa6, other: 0xb6, resistanceMultipliers: 0xd6,
  attackMultiplier: 0xe6, defenceMultiplier: 0xea, mostHealth: 0x12c, health: 0x130,
  // The gold, which the gold's handler 0x57FD80 adds to and holds below 0x7FFFFFFF.
  gold: 0x46,
  // The eight skill slots (docs/re/character.md): their skills, bases and the items' bonuses, bytes each, the skill
  // points left and the skills to learn, words.
  skills: 0x24, skillBases: 0x2c, skillBonuses: 0x34, skillPoints: 0x42, toLearn: 0x44,
};
const SKILL_SLOTS = 8;
const MOST_GOLD = 0x7ffffffe;
const VIEW_ZOOM = 0xb60;
const VIEW_SCREEN_TO_WORLD = 6;      // the view's virtual function: thiscall (view, x, y, position*)

const teleport = new NativeFunction(WORLD.teleport, 'uint32', ['pointer', 'int', 'int', 'int', 'int'], 'thiscall');
const setZoom = new NativeFunction(WORLD.setZoom, 'uint32', ['pointer', 'float'], 'thiscall');
const setLevel = new NativeFunction(WORLD.setLevel, 'void', ['pointer', 'int', 'int'], 'thiscall');
const statsLevel = new NativeFunction(WORLD.statsLevel, 'void', ['pointer', 'int', 'int', 'int'], 'thiscall');
const addExperience = new NativeFunction(WORLD.addExperience, 'void', ['pointer', 'int'], 'thiscall');
const hire = new NativeFunction(WORLD.hire, 'void', ['pointer', 'pointer', 'uint8', 'uint8'], 'thiscall');
const runScript = new NativeFunction(WORLD.runScript, 'uint32', ['pointer', 'pointer', 'uint32'], 'mscdecl');
const makeCreature = new NativeFunction(WORLD.makeCreature, 'pointer',
  ['pointer', 'int', 'int', 'int', 'int', 'int', 'int', 'int', 'int', 'int', 'int', 'uint32', 'int'], 'thiscall');
const addArt = new NativeFunction(WORLD.addArt, 'void',
  ['pointer', 'uint32', 'uint32', 'uint32', 'uint32', 'uint32', 'uint32'], 'thiscall');
const artIndex = new NativeFunction(WORLD.artIndex, 'uint32', ['pointer', 'uint32'], 'thiscall');
const raiseArt = new NativeFunction(WORLD.raiseArt, 'uint32', ['pointer', 'uint32', 'uint32', 'uint32', 'uint32'],
  'thiscall');
const startArt = new NativeFunction(WORLD.startArt, 'void', ['pointer', 'float', 'uint32', 'uint32'], 'thiscall');
const learnSkill = new NativeFunction(WORLD.learnSkill, 'void', ['pointer', 'uint32'], 'thiscall');
const raiseSkill = new NativeFunction(WORLD.raiseSkill, 'void', ['pointer', 'int32', 'int32', 'uint32'], 'thiscall');
const setCombo = new NativeFunction(WORLD.setCombo, 'void', ['pointer', 'uint32', 'pointer', 'pointer', 'uint32'],
  'thiscall');
// A hero's combos (docs/re/arts.md, "A hero's combos"): entries of 38 bytes between the stats' pointers at +0x10E and
// +0x112, an id, four arts as dwords, four levels as words, the time, the speed and the time regenerated; the
// creature's +0x2B4 the combo that runs (its index plus 1) and +0x2B3 its step, the stats' +0x59 the mark of the
// combo whose step the last use of an art was (0x562470).
const COMBO = { list: 0x10e, end: 0x112, size: 38, id: 0, arts: 2, levels: 0x12, time: 0x1a, speed: 0x1e,
  regenerated: 0x22, running: 0x2b4, step: 0x2b3, mark: 0x59 };
const addEffect = new NativeFunction(WORLD.addEffect, 'void',
  ['pointer', 'uint32', 'int32', 'float', 'float', 'uint32', 'uint32', 'uint32', 'uint32'], 'thiscall');
const addGold = new NativeFunction(WORLD.addGold, 'void', ['pointer', 'int32'], 'thiscall');
// The player's statistics (`cStatsManager`, whose getter 0x425290 answers this one record whatever it is passed): the
// wins of each of six difficulties from bronze, a byte each from +0x5704, which the hero's summary takes as it is
// written (0x604300) and its load puts back (0x6058A0), and which 0x424CF0, thiscall (record, difficulty), raises by
// one up to 254, as the console's `win LEVEL` (0x615550) and the scripts' InfoPlayer of the mode 27 do.
const STATISTICS = { record: ptr('0xaa5598'), wins: 0x5704, difficulties: 6 };
const addWin = new NativeFunction(ptr('0x424cf0'), 'void', ['pointer', 'uint32'], 'thiscall');
// Four arguments past the manager, as the original's callers pass them: the type, an id of 0 for a new one and two flags of
// 0; with one alone the stack's leftover was taken for the id, and every `wear` made one object again (#3719).
const makeObject = new NativeFunction(WORLD.makeObject, 'uint32', ['pointer', 'uint32', 'uint32', 'uint32', 'uint32'], 'thiscall');
const formArt = new NativeFunction(WORLD.formArt, 'uint32', ['pointer', 'uint32', 'uint32'], 'thiscall');
const sendOrder = new NativeFunction(WORLD.sendOrder, 'void', ['pointer', 'pointer', 'pointer'], 'thiscall');
const slotOf = new NativeFunction(WORLD.slotOf, 'int32', ['pointer', 'uint32'], 'thiscall');
const putInSlot = new NativeFunction(WORLD.putInSlot, 'void', ['pointer', 'uint32', 'uint32', 'uint32'], 'thiscall');
const weatherEvent = new NativeFunction(WORLD.weatherEvent, 'void', ['pointer', 'pointer'], 'thiscall');
const setPause = new NativeFunction(WORLD.setPause, 'void', ['pointer', 'uint8'], 'thiscall');
const stopCreature = new NativeFunction(WORLD.stop, 'void', ['pointer', 'uint8', 'uint8'], 'thiscall');
// A creature's combat arts (docs/re/arts.md, "A creature's arts"): entries of 22 bytes between the pointers at
// +0x102 and +0x106 of its stats.
const ART = { list: 0x102, end: 0x106, size: 22, table: 0, id: 4, level: 6, bonus: 7, flags: 8, time: 10, factor: 14,
  remaining: 18 };
const toCell = new NativeFunction(WORLD.toCell, 'pointer', ['pointer', 'pointer'], 'thiscall');
const sectorOfCell = new NativeFunction(WORLD.sectorOfCell, 'uint8', ['pointer', 'pointer'], 'thiscall');
const cellAt = new NativeFunction(WORLD.cell, 'pointer', ['pointer', 'pointer', 'uint32'], 'thiscall');
const walkableAt = new NativeFunction(WORLD.walkable, 'uint8', ['pointer', 'pointer', 'uint32'], 'thiscall');
// The height comes back on the x87 stack, which a NativeFunction of 'double' read as 0: a stub calls the function
// and stores it. The stub's memory is held here, as Memory.alloc's block is freed once nothing in JavaScript holds it.
const heightCode = Memory.alloc(Process.pageSize);
// push ebp; mov ebp, esp; push [ebp+0x14] (the layer); push [ebp+0x10] (the position); mov ecx, [ebp+0x0C] (the
// world); call [ebp+8]; mov eax, [ebp+0x18]; fstp qword [eax]; pop ebp; ret
heightCode.writeByteArray([0x55, 0x8b, 0xec, 0xff, 0x75, 0x14, 0xff, 0x75, 0x10, 0x8b, 0x4d, 0x0c, 0xff, 0x55, 0x08,
  0x8b, 0x45, 0x18, 0xdd, 0x18, 0x5d, 0xc3]);
Memory.protect(heightCode, Process.pageSize, 'r-x');
const heightStub = new NativeFunction(heightCode, 'void', ['pointer', 'pointer', 'pointer', 'uint32', 'pointer'],
  'default');
const heightOut = Memory.alloc(8);

function heightAt(theWorld, position, layer) {
  heightStub(WORLD.height, theWorld, position, layer, heightOut);
  return heightOut.readDouble();
}

const floorOf = new NativeFunction(WORLD.floorOf, 'uint32', ['pointer', 'pointer', 'uint32'], 'thiscall');
const floorCount = new NativeFunction(WORLD.floors, 'uint16', ['pointer', 'uint32'], 'thiscall');
const staticRecord = new NativeFunction(WORLD.record, 'pointer', ['pointer', 'uint32'], 'thiscall');
const mayStand = new NativeFunction(WORLD.mayStand, 'uint8', ['pointer', 'pointer', 'uint32', 'uint32'], 'thiscall');
const sectorObject = new NativeFunction(WORLD.sectorExists, 'pointer', ['pointer', 'uint32'], 'thiscall');
// A cell of 32 bytes (docs/02 §5.2): the chain of its objects, the drawn corner heights and those a creature stands
// at (i8, left, top, right, bottom), the offsets (to the building's anchor on the ground, a stair's on a floor), the
// flags and the ground byte.
const CELL_RECORD = { objects: 0x08, heights: 0x10, standing: 0x18, offsets: 0x1c, flags: 0x1e, ground: 0x1f };
const NEXT_IN_CELL = 0x30;           // an object's next in its cell's chain, an id
const SECTOR_ORIGIN = 0x44;          // a sector: its first cell, x and y (i32)
const SECTOR_FLAGS = 0x30;           // a sector: its flags; 0x10000 its cells in memory
const SECTOR_LOADED = 0x10000;
// A Static.PAK record (docs/re/movement.md): its sector's number, the index from 1 of the inside layer of its sector
// that holds a floor's grid, and a floor's height.
const STATIC = { sector: 0x0c, layer: 0x2d, height: 0x33 };
const FLOOR_STEP = 28;               // a floor's height (+0x33) in units of the models' height
const TRIGGERS = { begin: 0x268, end: 0x26c, size: 16, mark: 0x04, state: 0x0a };   // the world's triggers' records
const isHostile = new NativeFunction(WORLD.hostile, 'uint8', ['pointer', 'uint32'], 'thiscall');
const dropOf = new NativeFunction(WORLD.drop, 'uint32', ['pointer', 'uint32', 'uint32', 'uint32', 'uint32'], 'thiscall');
const sectorExists = new NativeFunction(WORLD.sectorExists, 'uint32', ['pointer', 'uint32'], 'thiscall');
const sectorInfo = new NativeFunction(WORLD.sectorInfo, 'pointer', ['pointer', 'uint32'], 'thiscall');
// The creature maker's `this`, the script interpreter: of it, the maker reads only the byte +0x12, set while a sector's
// `Enter` runs (docs/re/spawning.md), so a creature made with it clear stays when its sector leaves the view.
const interpreter = Memory.alloc(0x100);
const GOD = 1;                       // the bit of the god mode in the console's cheat flags
const SPARED_HEALTH = 0x3fffffff;    // the health a spared defender shows its strike's resolution
const BOSS = 0x80000;                // a boss: +0x1F4 (docs/re/fight.md, "Bosses and champions")
const CHAMPION = 0x40;               // a champion: +0x2B8, with +0xB0 bit 0x400, a champion's levelling
const CHAMPION_LEVELLING = 0x400;
const DESTROYED = 0x10;              // an object destroyed: +0x14, until its slot is taken again (0x5FBDB0)
const KILL_TRIES = 30;               // the strikes `kill` sends a creature before it gives up
const MOST_LEVEL = 216;              // the highest level of an experience (0x57F8D0, docs/re/fight.md)

const world = {
  jobs: [],        // {run, resolve, reject, deadline}: run on the render thread's next frame
  engine: null,    // the engine of the last tick
  creatureVtables: new Map(),
  god: null,       // with `god on`: {id, health}, the hero and the health it keeps
  immortal: new Set(),   // the ids of the creatures `spawn --immortal` made, whose health strikes leave as it was
  fpu: {},         // by where it was read (frame, recompute, strike): {thread, word}, the x87 control word there
  made: null,      // while a command collects them: the ids of the objects sdk_CREATE makes
  daySpeed: null,  // with `day-speed` other than 1: {day, night}, the clock's rates held through the clocks made anew
};

// The calling thread's x87 control word (fnstcw), whose bits 8 and 9 give the precision of its arithmetic: 0 for 24
// bits, 2 for 53, 3 for 64 (#589). WinMain sets 24 bits on the main thread (_controlfp at 0x817E49 and 0x817F48).
// The code's memory is held here: Memory.alloc's block is freed once nothing in JavaScript holds it.
const fpuCode = Memory.alloc(Process.pageSize);
// sub esp, 4; fnstcw [esp]; movzx eax, word [esp]; add esp, 4; ret
fpuCode.writeByteArray([0x83, 0xec, 0x04, 0xd9, 0x3c, 0x24, 0x0f, 0xb7, 0x04, 0x24, 0x83, 0xc4, 0x04, 0xc3]);
Memory.protect(fpuCode, Process.pageSize, 'r-x');
const fpuControlWord = new NativeFunction(fpuCode, 'uint32', [], 'default');

// Never throws, so that the strikes' hook goes on.
function noteFpu(where) {
  try {
    world.fpu[where] = { thread: Process.getCurrentThreadId(), word: fpuControlWord() & 0xffff };
  } catch (e) {
    world.fpu[where] = { thread: Process.getCurrentThreadId(), error: String(e) };
  }
}

function objectCount() {
  const manager = WORLD.objects.readPointer();
  if (manager.isNull()) {
    return 0;
  }
  return manager.add(8).readPointer().sub(manager.add(4).readPointer()).toInt32() / 4;
}

function objectById(id) {
  const manager = WORLD.objects.readPointer();
  if (manager.isNull() || id <= 0 || id >= objectCount()) {
    return null;
  }
  const object = manager.add(4).readPointer().add(id * 4).readPointer();
  return object.isNull() ? null : object;
}

// A creature is an object whose class derives from cCreature, by the class hierarchy of its vtable's RTTI.
function isCreature(object) {
  const vtable = object.readPointer();
  const key = vtable.toString();
  let known = world.creatureVtables.get(key);
  if (known === undefined) {
    known = false;
    try {
      const locator = vtable.sub(4).readPointer();
      const hierarchy = locator.add(0x10).readPointer();
      const bases = hierarchy.add(8).readU32();
      const array = hierarchy.add(0xc).readPointer();
      for (let i = 0; i < bases && i < 32; i += 1) {
        if (array.add(4 * i).readPointer().readPointer().equals(WORLD.creature)) {
          known = true;
          break;
        }
      }
    } catch (e) {
      known = false;
    }
    world.creatureVtables.set(key, known);
  }
  return known;
}

function hero() {
  const context = WORLD.context.readPointer();
  return context.isNull() ? null : objectById(context.add(0x14).readU32());
}

function cellOf(object) {
  return [Math.floor(object.add(CREATURE.x).readS32() / CELL), Math.floor(object.add(CREATURE.y).readS32() / CELL)];
}

function readCreature(object) {
  const target = object.add(CREATURE.target).readU32();
  return {
    id: object.add(CREATURE.id).readU32(),
    type: object.add(CREATURE.type).readU32(),
    cell: cellOf(object),
    floor: object.add(CREATURE.floor).readU8(),
    inside: object.add(CREATURE.layer).readU32() !== 0,
    health: object.add(CREATURE.health).readS32(),
    most: object.add(CREATURE.most).readS32(),
    level: object.add(CREATURE.level).readU16(),
    experience: object.add(CREATURE.experience).readU32(),
    ai: [object.add(CREATURE.ai).readU16(), object.add(CREATURE.aiSub).readU16()],
    action: [object.add(CREATURE.action).readU16(), object.add(CREATURE.actionSub).readU16()],
    gait: object.add(CREATURE.gait).readU8(),
    // Its dialogue's index in the scripts' table, which sdk_STAMP_IDX writes (docs/re/ai.md), 0 or below for none.
    dialogue: object.add(CREATURE.dialogue).readS32(),
    side: object.add(CREATURE.side).readU8(),
    flags: object.add(CREATURE.flags).readU32(),
    master: object.add(CREATURE.master).readS32(),
    entered: [
      (object.add(CREATURE.marks).readU8() & 0x80) !== 0,
      (object.add(CREATURE.objectFlags).readU32() >>> 31) === 1,
    ],
    target: target > 0 && target < objectCount() && objectById(target) !== null ? target : null,
  };
}

// The creatures in the world: not those that cObjectManager::destroy (0x5FBDB0) marked destroyed, +0x14 bit 0x10,
// which stay in the table until a new object takes their slot (#1105).
function creatures() {
  const found = [];
  const count = objectCount();
  for (let id = 1; id < count; id += 1) {
    const object = objectById(id);
    if (object !== null && (object.add(0x14).readU32() & DESTROYED) === 0 && isCreature(object)) {
      found.push(object);
    }
  }
  return found;
}

function view(engine) {
  return engine.add(8 + engine.add(0x48).readU16() * 4).readPointer();
}

function phase(minutes) {
  // docs/re/daynight.md, "The phases"
  if (minutes > 320 && minutes < 1220) {
    return 'day';
  }
  if (minutes >= 1220 && minutes <= 1340) {
    return 'dusk';
  }
  if (minutes >= 200 && minutes <= 320) {
    return 'dawn';
  }
  return 'night';
}

function readClock() {
  const clock = WORLD.clock.readPointer();
  if (clock.isNull()) {
    return null;
  }
  const hours = clock.add(CLOCK.hours).readU16();
  const minutes = clock.add(CLOCK.minutes).readU16();
  return {
    time: `${String(hours).padStart(2, '0')}:${String(minutes).padStart(2, '0')}`,
    phase: phase(hours * 60 + minutes),
    rates: [clock.add(CLOCK.dayRate).readFloat(), clock.add(CLOCK.nightRate).readFloat()],
  };
}

// Screen pixels at zoom 1 by which the view raises a point per unit of the models' height: 768/400 · 2/√5, its
// ortho(±200) on 768 pixels seen down at atan(1/2) (docs/re/drawing.md, "Depth").
const PIXELS_PER_HEIGHT = 768 / 400 * 2 / Math.sqrt(5);

// The window's pixel of a world point at a height in units of the models' height (#979), as the game's pick of a
// click takes heights: the view's own screen-to-world function is affine on the ground's plane, so three of its
// answers give its inverse, and the height raises the point by the view's scale against zoom 1, where a cell along x
// is 48 pixels across and 24 down.
function pixelOf(engine, worldX, worldY, height = 0) {
  const [px, py] = groundPixelOf(engine, worldX, worldY);
  const [qx, qy] = groundPixelOf(engine, worldX + CELL, worldY);
  const scale = Math.hypot(qx - px, qy - py) / Math.hypot(48, 24);
  return [Math.round(px), Math.round(py - height * PIXELS_PER_HEIGHT * scale)];
}

// The window's pixel of a world point on the ground's plane at height 0, unrounded.
function groundPixelOf(engine, worldX, worldY) {
  const v = view(engine);
  const toWorld = new NativeFunction(v.readPointer().add(VIEW_SCREEN_TO_WORLD * 4).readPointer(), 'void',
    ['pointer', 'int', 'int', 'pointer'], 'thiscall');
  const position = Memory.alloc(16);
  const at = (px, py) => {
    position.writeByteArray(new Array(16).fill(0));
    toWorld(v, px, py, position);
    return [position.add(4).readS32(), position.add(8).readS32()];
  };
  const [x0, y0] = at(512, 384);
  const [xa, ya] = at(612, 384);
  const [xb, yb] = at(512, 484);
  const a = (xa - x0) / 100, c = (ya - y0) / 100, b = (xb - x0) / 100, d = (yb - y0) / 100;
  const det = a * d - b * c;
  if (Math.abs(det) < 1e-9) {
    throw new Error('the view gives no projection');
  }
  const dx = worldX - x0, dy = worldY - y0;
  return [512 + (d * dx - b * dy) / det, 384 + (-c * dx + a * dy) / det];
}

// The height a creature stands at in the middle of a cell of a level, in units of the models' height: the cell's on
// its layer (0x636520) plus its floor's own (+0x33 · 28), as cell-info gives it; 0 where the layer has no such cell.
function standingHeight(theWorld, cx, cy, floor, layer) {
  if (theWorld.isNull() || cellAt(theWorld, cellPosition(cx, cy, floor), layer).isNull()) {
    return 0;
  }
  let floorHeight = 0;
  if (layer !== 0) {
    const record = staticRecord(theWorld, layer);
    floorHeight = record.isNull() ? 0 : record.add(STATIC.height).readU8() * FLOOR_STEP;
  }
  const middle = Memory.alloc(16);
  middle.add(4).writeS32(Math.floor((cx + 0.5) * CELL));
  middle.add(8).writeS32(Math.floor((cy + 0.5) * CELL));
  middle.add(0x0c).writeU8(floor);
  return heightAt(theWorld, middle, layer) + floorHeight;
}

function snapshot(engine) {
  const h = hero();
  const all = creatures();
  const out = {
    objects: objectCount(), creatures: all.length, clock: readClock(), zoom: view(engine).add(VIEW_ZOOM).readFloat(),
    difficulty: WORLD.difficulty.readS32(),
  };
  if (h !== null) {
    const me = readCreature(h);
    out.hero = { ...me, gold: h.add(STATS + STAT.gold).readS32() };
    let nearest = null;
    let best = Infinity;
    for (const object of all) {
      if (object.equals(h)) {
        continue;
      }
      const [x, y] = cellOf(object);
      const distance = Math.max(Math.abs(x - me.cell[0]), Math.abs(y - me.cell[1]));
      if (distance < best && object.add(CREATURE.health).readS32() > 0) {
        best = distance;
        nearest = object;
      }
    }
    out.nearest = nearest === null ? null : { ...readCreature(nearest), distance: best };
  }
  return out;
}

// A creature's stats: the attributes (with the items' bonuses) and the base ones, the level, A and D before their
// multipliers, each kind's resistance, most and least damage before theirs, the multipliers, the attack speed and the
// words after it, and the health.
function readStats(object) {
  const s = object.add(STATS);
  const words = (at, n) => Array.from({ length: n }, (_, i) => s.add(at + 2 * i).readU16());
  // Exact, as the attack record multiplies them (a float read is a double that holds it whole; #589).
  const floats = (at, n) => Array.from({ length: n }, (_, i) => s.add(at + 4 * i).readFloat());
  return {
    id: object.add(CREATURE.id).readU32(), type: object.add(CREATURE.type).readU16(),
    attributes: words(STAT.attributes, 6), base: words(STAT.base, 6), level: s.add(STAT.level).readU16(),
    attack: floats(STAT.attack, 1)[0], defence: floats(STAT.defence, 1)[0],
    resistances: floats(STAT.resistances, 4), most: floats(STAT.most, 4), least: floats(STAT.least, 4),
    itemMultipliers: floats(STAT.itemMultipliers, 4), multipliers: floats(STAT.multipliers, 4),
    other: floats(STAT.other, 4), resistanceMultipliers: floats(STAT.resistanceMultipliers, 4),
    attackMultiplier: floats(STAT.attackMultiplier, 1)[0], defenceMultiplier: floats(STAT.defenceMultiplier, 1)[0],
    speeds: words(STAT.speeds, 3), health: [s.add(STAT.health).readS32(), s.add(STAT.mostHealth).readS32()],
  };
}

const COMMANDS = {
  snapshot: (engine) => snapshot(engine),
  stats: (engine, { id }) => {
    const object = id ? objectById(id) : hero();
    if (object === null || !isCreature(object)) {
      throw new Error(id ? `no creature ${id}` : 'no hero');
    }
    return readStats(object);
  },
  // The x87 control word of the render thread's frame, where the commands run, and of the latest stats'
  // recomputation and strike since the agent was loaded, with their threads (#589).
  fpu: () => {
    noteFpu('frame');
    return world.fpu;
  },
  creatures: (engine, { radius }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    const [hx, hy] = cellOf(h);
    const heroId = h.add(CREATURE.id).readU32();
    // With the hostility against the hero (0x549000) and the rank, as opensacred-game's lines carry them (#574).
    return creatures().filter((o) => !o.equals(h))
      .map((o) => ({ ...readCreature(o), hostile: isHostile(o, heroId) !== 0, rank: rankOf(o) }))
      .filter((c) => Math.max(Math.abs(c.cell[0] - hx), Math.abs(c.cell[1] - hy)) <= radius)
      .sort((p, q) => Math.hypot(p.cell[0] - hx, p.cell[1] - hy) - Math.hypot(q.cell[0] - hx, q.cell[1] - hy));
  },
  // The hero onto a cell as the scripts' Teleport puts a player (docs/re/objects.md), or onto the first cell it may
  // stand on in rings about it.
  cell: (engine, { x, y, floor, search }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    for (let r = 0; r <= search; r += 1) {
      for (let dx = -r; dx <= r; dx += 1) {
        for (let dy = -r; dy <= r; dy += 1) {
          if (Math.max(Math.abs(dx), Math.abs(dy)) !== r) {
            continue;
          }
          if ((teleport(h, x + dx, y + dy, floor, 0) & 0xff) !== 0) {
            return { cell: cellOf(h), asked: [x, y] };
          }
        }
      }
    }
    throw new Error(`no cell to stand on within ${search} of ${x},${y}`);
  },
  time: (engine, { hours, minutes }) => {
    const clock = WORLD.clock.readPointer();
    clock.add(CLOCK.hours).writeU16(hours);
    clock.add(CLOCK.minutes).writeU16(minutes);
    clock.add(CLOCK.seconds).writeU16(0);
    clock.add(CLOCK.fraction).writeFloat(0);
    return readClock();
  },
  // The clock's rates, held until `day-speed 1`: each engine made, a load's and a new game's, makes its clock anew
  // (0x60D540 destroys it through 0x417610, and 0x417560 makes it with both rates 1.0), so the frame writes them
  // again where they differ (#3492).
  'day-speed': (engine, { day, night }) => {
    world.daySpeed = day === 1 && night === 1 ? null : { day, night };
    holdDaySpeed();
    return readClock();
  },
  zoom: (engine, { zoom }) => {
    setZoom(view(engine), zoom);
    return view(engine).add(VIEW_ZOOM).readFloat();
  },
  // A cell's pixel at the height it stands at on the hero's own level, the ground or the hero's floor, so that a
  // click there picks it (#979); on the ground where the hero's layer has no such cell.
  point: (engine, { x, y, id }) => {
    const theWorld = WORLD.objects.readPointer().readPointer();
    if (id !== undefined && id !== null) {
      // An object's own place, an item's on the ground among them (#1340), at its cell's height on its own level.
      const object = objectById(id);
      if (object === null) {
        throw new Error(`no object ${id}`);
      }
      // An item carried, worn or held has its place cleared (0x5D9F00), at the world's corner where no item lies.
      if (object.add(CREATURE.x).readS32() <= 0 || object.add(CREATURE.y).readS32() <= 0) {
        throw new Error(`object ${id} is not in the world (carried, worn or held)`);
      }
      const [cx, cy] = cellOf(object);
      const layer = object.add(CREATURE.layer).readU32();
      let height = standingHeight(theWorld, cx, cy, object.add(CREATURE.floor).readU8(), layer);
      if (height === 0 && layer !== 0) {
        height = standingHeight(theWorld, cx, cy, 0, 0);
      }
      return pixelOf(engine, object.add(CREATURE.x).readS32(), object.add(CREATURE.y).readS32(), height);
    }
    const h = hero();
    let height = 0;
    if (h !== null) {
      const layer = h.add(CREATURE.layer).readU32();
      const floor = h.add(CREATURE.floor).readU8();
      height = standingHeight(theWorld, x, y, floor, layer);
      if (height === 0 && layer !== 0) {
        height = standingHeight(theWorld, x, y, 0, 0);
      }
    }
    return pixelOf(engine, (x + 0.5) * CELL, (y + 0.5) * CELL, height);
  },
  // The hero takes no damage (#558): the console's own god mode, which spares a player a strike's knock-down, and its
  // health kept, by the strike's resolution and at each frame (installWorld).
  god: (engine, { on }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    const want = on ?? world.god === null;
    const flags = WORLD.cheats.readU32();
    WORLD.cheats.writeU32(want ? (flags | GOD) >>> 0 : (flags & ~GOD) >>> 0);
    world.god = want ? { id: h.add(CREATURE.id).readU32(), hero: h, health: h.add(CREATURE.health).readS32() } : null;
    return { god: want, hero: readCreature(h) };
  },
  // An event of the weather of a kind and a value, kept on this machine, as the console's `setrain`, `setfog`,
  // `setsnow` and `setquake` send theirs (#1073).
  weather: (engine, { kind, value }) => {
    const renderer = WORLD.renderer.readPointer();
    if (renderer.isNull()) {
      throw new Error('no renderer');
    }
    const event = Memory.alloc(0x1c);
    event.writePointer(WORLD.weatherVtable);
    event.add(8).writeU32(kind);
    event.add(0x0c).writeU32(value);
    event.add(0x14).writeU32(1);
    weatherEvent(renderer, event);
    return { kind, value };
  },
  // The world's time stands, as under the menu over a game, without the menu (#567): the timer's first byte, which
  // the state reads as the screen `paused`, set and cleared by the timer's own pause setter, as the key P pauses the
  // game; the frames go on. A resume hands the creatures as much more time as the key P's does, their first update
  // after it taking the pause's ticks held to 0.3 s (docs/re/ai.md, "The world's tick", #4108). A switch to the state the
  // timer is in already changes nothing, since the setter's end takes the span since the last pause's start.
  pause: (engine, { on }) => {
    const timer = ADDRESSES.timer.readPointer();
    if (timer.isNull()) {
      throw new Error('no timer');
    }
    const paused = timer.readU8() !== 0;
    const want = on ?? !paused;
    if (want !== paused) {
      setPause(timer, want ? 1 : 0);
    }
    return { paused: want };
  },
  // A creature held still as a knock-back holds it, by its fields alone (#4116, docs/re/ai.md, "A hold set from
  // outside"): stopped where it is not idle, the bit 0x40000 of +0x200 set and its timer's count set back from its
  // period by the seconds, at most 150 and a period, which the creatures' update would put to 0; `off` sets the
  // count to the period, so that the next update fires the timer, wakes it and clears the bit.
  hold: (engine, { id, on, seconds }) => {
    const object = objectById(id);
    if (object === null || !isCreature(object)) {
      throw new Error(`no creature ${id}`);
    }
    const period = object.add(CREATURE.period).readFloat();
    const count = object.add(CREATURE.count);
    if (on) {
      stopCreature(object, 1, 0);
      const holds = object.add(CREATURE.holds);
      holds.writeU32((holds.readU32() | HELD) >>> 0);
      count.writeFloat(period - Math.min(seconds, 150 + period));
    } else {
      count.writeFloat(period);
    }
    return { creature: readCreature(object), held: (object.add(CREATURE.holds).readU32() & HELD) !== 0,
      period, count: count.readFloat() };
  },
  // A creature's combat arts, the hero's by default (#569); `learn` raises the hero's art by levels as runes do,
  // through the original's own functions, `ready` ends every art's regeneration, `use` starts it as a use of the
  // art does (#623), and `select` puts an art on the right button, the engine's +0x5A, with +0x58 1 for a weapon art
  // and 0 for a spell (#672, docs/re/arts.md, "The spells' objects").
  arts: (engine, { id, learn, levels, ready, use, select, make, target }) => {
    const object = id ? objectById(id) : hero();
    if (object === null || !isCreature(object)) {
      throw new Error(id ? `no creature ${id}` : 'no hero');
    }
    const stats = object.add(STATS);
    if (learn) {
      // The rune's way (0x5CD100): the entry of the table at level 0 if the list lacks it, then a level for good
      // a rune at a time; an id below 1000 is of the first table, the spells, from 1000 of the second.
      addArt(stats, learn < 1000 ? 1 : 2, learn, 0, 0, 0, 0);
      for (let i = 0; i < levels; i += 1) {
        if ((raiseArt(stats, artIndex(stats, learn), 1, 1, 0) & 0xff) === 0) {
          throw new Error(`the art ${learn} rises no further`);
        }
      }
    }
    if (ready) {
      for (const entry of artEntries(stats)) {
        entry.add(ART.remaining).writeFloat(0);
      }
    }
    if (select) {
      const game = ADDRESSES.engine.readPointer();
      if (game.isNull()) {
        throw new Error('no game');
      }
      game.add(0x5a).writeU16(select);
      game.add(0x58).writeU8(select < 1000 ? 0 : 1);
    }
    if (make) {
      // The right button's order as the engine's mouse handler makes it (0x6172C0, docs/re/arts.md, "The right
      // button"): the event 0x105 to the hero, its target's id at +0x10 and place at +0x18, +0x1C, its floor at
      // +0x24, which 0x617030 writes for the engine's own and the hero's handler copies into the order's +0x114, the
      // launch test's floor of a point (#3863), 100 at +0x28, the art's kind at +0x2C (0 a spell, 1 a weapon art), the
      // art of the hero's form at +0x30 and the floor at +0x34 too; the sector's word +0x14 left 0, so that the sender
      // hands it on as it is. Its target is any creature, a corpse among them, which the cursor's pick passes over for
      // the hostile living ones and the items (#3492).
      const goal = objectById(target);
      if (goal === null || !isCreature(goal)) {
        throw new Error(`no creature ${target}`);
      }
      const event = Memory.alloc(0x44);
      event.writePointer(WORLD.creatureEvent);
      event.add(4).writeU32(0x105);
      event.add(0x10).writeU32(target);
      event.add(0x18).writeS32(goal.add(CREATURE.x).readS32());
      event.add(0x1c).writeS32(goal.add(CREATURE.y).readS32());
      event.add(0x20).writeU32(0);
      event.add(0x24).writeU32(goal.add(CREATURE.floor).readU8());
      event.add(0x28).writeU32(100);
      event.add(0x2c).writeU32(make < 1000 ? 0 : 1);
      event.add(0x30).writeU32(formArt(object, make, 0));
      event.add(0x34).writeU8(goal.add(CREATURE.floor).readU8());
      sendOrder(ADDRESSES.engine.readPointer(), object, event);
    }
    if (use) {
      // An art's executor (0x562470, docs/re/arts.md): its time added to every art of its kind, 1 the spells (the
      // arts 1019 and 1085 to 1087 among them) and 2 the weapon arts, the art itself its group.
      const entry = artEntries(stats).find((e) => e.add(ART.id).readU16() === use);
      if (entry === undefined) {
        throw new Error(`the art ${use} is not the creature's`);
      }
      const spell = entry.add(ART.table).readU32() === 1 || use === 1019 || (use >= 1085 && use <= 1087);
      startArt(stats, entry.add(ART.time).readFloat(), spell ? 1 : 2, use);
    }
    return artEntries(stats).map((e) => ({
      table: e.add(ART.table).readU32(), id: e.add(ART.id).readU16(), level: e.add(ART.level).readU8(),
      bonus: e.add(ART.bonus).readU8(), flags: e.add(ART.flags).readU16(),
      time: e.add(ART.time).readFloat(), factor: e.add(ART.factor).readFloat(),
      remaining: e.add(ART.remaining).readFloat(),
    }));
  },
  // The hero's combos (#1531): each one's id, steps (art and level), time, speed and time regenerated, the combo that
  // runs and its step, and the stats' mark of 0x562470; `set` makes the combo INDEX of up to four ART:LEVEL steps
  // through the original's own 0x5813D0 as the combat master does, `select` puts it on the right button (the engine's
  // +0x5A its id, 0x200 and its index, +0x58 2), `ready` fills every combo's regeneration.
  combos: (engine, { set, steps, select, ready }) => {
    const object = hero();
    if (object === null) {
      throw new Error('no hero');
    }
    const stats = object.add(STATS);
    const entries = () => {
      const begin = stats.add(COMBO.list).readPointer();
      const end = stats.add(COMBO.end).readPointer();
      if (begin.isNull() || end.compare(begin) <= 0) {
        return [];
      }
      const count = Math.min(Math.floor(end.sub(begin).toInt32() / COMBO.size), 16);
      return Array.from({ length: count }, (_, i) => begin.add(COMBO.size * i));
    };
    if (set !== undefined && set !== null) {
      if (set >= entries().length) {
        throw new Error(`no combo ${set}: the hero has ${entries().length}`);
      }
      const arts = Memory.alloc(16);
      const levels = Memory.alloc(8);
      for (let i = 0; i < 4; i += 1) {
        const [art, level] = steps[i] ?? [0, 0];
        arts.add(4 * i).writeU32(art);
        levels.add(2 * i).writeU16(level);
      }
      setCombo(stats, set, arts, levels, 0x200 + set);
    }
    if (ready) {
      for (const entry of entries()) {
        entry.add(COMBO.regenerated).writeFloat(entry.add(COMBO.time).readFloat());
      }
    }
    if (select !== undefined && select !== null) {
      const game = ADDRESSES.engine.readPointer();
      if (game.isNull()) {
        throw new Error('no game');
      }
      game.add(0x5a).writeU16(0x200 + select);
      game.add(0x58).writeU8(2);
    }
    return {
      running: object.add(COMBO.running).readU8(), step: object.add(COMBO.step).readU8(),
      mark: stats.add(COMBO.mark).readU8(),
      combos: entries().map((e) => ({
        id: e.add(COMBO.id).readU16(),
        steps: [0, 1, 2, 3].map((i) => [e.add(COMBO.arts + 4 * i).readU32(), e.add(COMBO.levels + 2 * i).readU16()]),
        time: e.add(COMBO.time).readFloat(), speed: e.add(COMBO.speed).readFloat(),
        regenerated: e.add(COMBO.regenerated).readFloat(),
      })),
    };
  },
  // A creature's skills, the hero's by default (#1925): each slot's skill, base and the items' bonus, the skill points
  // left and the skills to learn; `learn` gives the hero a skill as the statistics window's learning mode does
  // (0x581120), then raises its base to `base` as the window's "+" does (0x5824A0), the points those calls take added
  // first, so that the hero's own stay as they were (docs/re/character.md, "Spending the points").
  skills: (engine, { id, learn, base }) => {
    const object = id ? objectById(id) : hero();
    if (object === null || !isCreature(object)) {
      throw new Error(id ? `no creature ${id}` : 'no hero');
    }
    const stats = object.add(STATS);
    const slots = [...Array(SKILL_SLOTS).keys()];
    const holding = (skill) => slots.find((i) => stats.add(STAT.skills + i).readU8() === skill);
    if (learn) {
      let slot = holding(learn);
      if (slot === undefined) {
        if (holding(0) === undefined) {
          throw new Error(`no empty skill slot for the skill ${learn}`);
        }
        const toLearn = stats.add(STAT.toLearn);
        toLearn.writeU16(toLearn.readU16() + 1);
        learnSkill(stats, learn);
        slot = holding(learn);
      }
      const more = base - stats.add(STAT.skillBases + slot).readU8();
      if (more > 0) {
        const points = stats.add(STAT.skillPoints);
        points.writeU16(points.readU16() + more);
        raiseSkill(stats, slot, more, 1);
      }
    }
    return {
      slots: slots.map((i) => ({
        skill: stats.add(STAT.skills + i).readU8(), base: stats.add(STAT.skillBases + i).readU8(),
        bonus: stats.add(STAT.skillBonuses + i).readU8(),
      })),
      points: stats.add(STAT.skillPoints).readU16(), toLearn: stats.add(STAT.toLearn).readU16(),
    };
  },
  // An effect on a creature's stats, the hero's by default, through the original's own 0x582D50 (#651, docs/re/arts.md,
  // "The effects"): its id, whole value, value, seconds and art, as a spell's object gives it.
  effect: (engine, { id, effect, whole, value, seconds, art }) => {
    const object = id ? objectById(id) : hero();
    if (object === null || !isCreature(object)) {
      throw new Error(id ? `no creature ${id}` : 'no hero');
    }
    addEffect(object.add(STATS), effect, whole, value, seconds, art, 0, 0, 0);
    return readStats(object);
  },
  // The creature `id` hired as the hero's follower, as a script's SetNPCState of 0x4B hires it (sdk_HIRE, the keep
  // byte 1, #1771).
  hire: (engine, { id }) => {
    const h = hero();
    const object = objectById(id);
    if (h === null || object === null || !isCreature(object)) {
      throw new Error(h === null ? 'no hero' : `no creature ${id}`);
    }
    hire(h, object, 1, 0);
    return readCreature(object);
  },
  // A creature's health to its most, or to `to` (at most its most), the hero's by default.
  heal: (engine, { id, to }) => {
    const object = id ? objectById(id) : hero();
    if (object === null || !isCreature(object)) {
      throw new Error(id ? `no creature ${id}` : 'no hero');
    }
    const most = object.add(CREATURE.most).readS32();
    const health = to ? Math.min(to, most) : most;
    object.add(CREATURE.health).writeS32(health);
    if (world.god !== null && world.god.id === object.add(CREATURE.id).readU32()) {
      world.god.health = health;
    }
    return readCreature(object);
  },
  // The hero's level: the experience the level starts at added as the kills add it, so that each level between
  // gives what a level-up gives. The original's levels only rise.
  level: (engine, { level }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    const current = h.add(CREATURE.level).readU16();
    if (level < current) {
      throw new Error(`the hero is at level ${current}: the original's levels only rise (a new game starts at 1)`);
    }
    const points = levelStart(level) - h.add(CREATURE.experience).readU32();
    if (points > 0) {
      addExperience(h, points);
    }
    return readCreature(h);
  },
  // The hero's experience set (upward only) or added, as a kill adds it (0x57E160): its level follows.
  experience: (engine, { points, add }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    const current = h.add(CREATURE.experience).readU32();
    const more = add ? points : points - current;
    if (more < 0) {
      throw new Error(`the hero has ${current} experience: the original's experience only rises`);
    }
    if (more > 0) {
      addExperience(h, more);
    }
    return readCreature(h);
  },
  // Creatures made as FillSector makes them (#559): its creature maker on cells about a cell, from it outward, then
  // the level setter: at the level asked as it is (as a horse's), or by CreateNPC's rule held at the sector's highest,
  // or with a boss's or a champion's mark at the marker level 1 as FillSector gives them (docs/re/fight.md, "Bosses
  // and champions").
  spawn: (engine, { type, x, y, count, level, rank, hostility, immortal }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    const made = [];
    for (const [cx, cy] of cellsAbout(x, y, count)) {
      const creature = makeCreature(interpreter, cx, cy, 0, 0, type, 0, 0, 0, 0, 0,
        rank === 'boss' ? BOSS : 0xffffffff, hostility);
      if (creature.isNull()) {
        throw new Error(`the creature maker made no creature of type ${type}`);
      }
      if (level !== null && level !== undefined) {
        statsLevel(creature.add(STATS), level, 1, 1);
      } else {
        setLevel(creature, rank ? 1 : scriptedLevel(creature, h), 0);
      }
      if (rank === 'champion') {
        creature.add(0x2b8).writeU8(creature.add(0x2b8).readU8() | CHAMPION);
        creature.add(0xb0).writeU32((creature.add(0xb0).readU32() | CHAMPION_LEVELLING) >>> 0);
      }
      const id = creature.add(CREATURE.id).readU32();
      if (immortal) {
        world.immortal.add(id);
      }
      made.push({ ...readCreature(creature), hostile: isHostile(creature, h.add(CREATURE.id).readU32()) !== 0 });
    }
    return made;
  },
  // The hostile creatures within a radius die as the hero's kills (#559): the hero's strike's event sent to each
  // (0x4EA3F0's) at a health of 1, again while the strikes miss, so that the creature's own handler makes its death,
  // its drops and the hero's experience; one still alive after KILL_TRIES strikes gets its health back.
  // (A function called from the agent's own hook of the frame runs past the agent's other hooks, so the strike's
  // resolution cannot be changed from inside it for these strikes.)
  kill: (engine, { radius }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    const heroId = h.add(CREATURE.id).readU32();
    const [hx, hy] = cellOf(h);
    const victims = creatures().filter((o) => {
      if (o.equals(h) || isHostile(o, heroId) === 0 || o.add(CREATURE.health).readS32() <= 0) {
        return false;
      }
      const [x, y] = cellOf(o);
      return Math.max(Math.abs(x - hx), Math.abs(y - hy)) <= radius;
    });
    return victims.map((victim) => {
      const health = victim.add(CREATURE.health).readS32();
      let strikes = 0;
      while (strikes < KILL_TRIES && !isDying(victim)) {
        victim.add(CREATURE.health).writeS32(1);
        strike(h, victim);
        strikes += 1;
      }
      if (!isDying(victim)) {
        victim.add(CREATURE.health).writeS32(health);
      }
      return { ...readCreature(victim), strikes };
    });
  },
  // The drop of a creature as its death makes it, the hero its killer (#559): the nearest hostile creature, or ID.
  drop: (engine, { id, times }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    const heroId = h.add(CREATURE.id).readU32();
    const creature = id ? objectById(id) : nearestHostile(h);
    if (creature === null || !isCreature(creature)) {
      throw new Error(id ? `no creature ${id}` : 'no hostile creature alive near the hero');
    }
    const made = [];
    for (let i = 0; i < times; i += 1) {
      made.push(madeBy(() => dropOf(creature, 0, 0, 0, heroId)).map(describeMade).filter((m) => m !== null));
    }
    return { creature: readCreature(creature), made };
  },
  // An item of a type, as a drop forced to it makes it (#559): the hero's drop of the type, at the hero's place and
  // level, thrown as a death's drop is.
  item: (engine, { type }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    const made = madeBy(() => dropOf(h, type, 0, 0, h.add(CREATURE.id).readU32()));
    return { made: made.map(describeMade).filter((m) => m !== null) };
  },
  // A function of the hero's script tree run by its name, as the calendar's timers run theirs (0x4171A8, #1100): its
  // records act at once, and its answer is the runner's, 1 where the function ran to its end.
  script: (engine, { name }) => {
    if (typeof name !== 'string' || name.length === 0 || name.length >= 64) {
      throw new Error('a name of 1 to 63 characters');
    }
    const ran = runScript(Memory.allocAnsiString(name), ptr(0), 0) & 0xff;
    return { name, ran: ran !== 0 };
  },
  // The hero's gold (#973), or brought to `to` through the gold's handler, as a pile picked up or a price paid
  // changes it: written directly, it fails the handler's integrity test, which then kills the hero for good.
  gold: (engine, { to }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    const gold = h.add(STATS + STAT.gold);
    if (to !== null && to !== undefined) {
      addGold(h.add(STATS), Math.min(to, MOST_GOLD) - gold.readS32());
    }
    return gold.readS32();
  },
  // The local player's wins of each difficulty, or each of `add` raised by one first as the console's `win LEVEL`
  // raises it (#4614, docs/re/fight.md, "What opens the levels").
  wins: (engine, { add }) => {
    const record = STATISTICS.record;
    for (const difficulty of add ?? []) {
      addWin(record, difficulty);
    }
    return [...new Uint8Array(record.add(STATISTICS.wins).readByteArray(STATISTICS.difficulties))];
  },
  // The hero's home, where it rises after its death (#973), or set to a cell's centre on a floor, its sector's number
  // filled in as a position's is.
  home: (engine, { x, y, floor }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    if (x !== null && x !== undefined) {
      const theWorld = WORLD.objects.readPointer().readPointer();
      const position = cellPosition(x, y, floor);
      if (theWorld.isNull() || sectorOfCell(theWorld, position) === 0) {
        throw new Error(`${x},${y} lies in no sector of the world`);
      }
      h.add(CREATURE.home).writeU16(position.readU16());
      h.add(CREATURE.homeX).writeS32(Math.floor((x + 0.5) * CELL));
      h.add(CREATURE.homeY).writeS32(Math.floor((y + 0.5) * CELL));
      h.add(CREATURE.homeFloor).writeU8(floor);
    }
    return {
      sector: h.add(CREATURE.home).readU16(),
      cell: [Math.floor(h.add(CREATURE.homeX).readS32() / CELL), Math.floor(h.add(CREATURE.homeY).readS32() / CELL)],
      floor: h.add(CREATURE.homeFloor).readU8(),
    };
  },
  // What the hero holds and wears, by its 19 slots (#973); with a type, an item of it made and put into the hero's
  // slot for it, or into `slot`, as a juggler takes its instrument: what the slot held is put aside.
  wear: (engine, { type, slot }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    let put = null;
    if (type !== null && type !== undefined) {
      const into = slot ?? slotOf(h, type);
      if (into < 0 || into >= SLOTS) {
        throw new Error(`an item of type ${type} goes in no slot of the hero: give --slot`);
      }
      const id = makeObject(WORLD.objects.readPointer(), type, 0, 0, 0);
      if (id === 0 || objectById(id) === null) {
        throw new Error(`no object of type ${type} was made`);
      }
      putInSlot(h, into, id, 1);
      put = { slot: into, id };
    }
    const slots = [];
    for (let i = 0; i < SLOTS; i += 1) {
      const id = h.add(CREATURE.slots + 4 * i).readU32();
      const object = id > 0 ? objectById(id) : null;
      if (object !== null) {
        slots.push({ slot: i, id, type: object.add(CREATURE.type).readU32() });
      }
    }
    return { put, slots };
  },
  // What a cell is, the hero's by default (#568): on the ground, on each floor of the building there and on the
  // hero's own layer, its cell's bytes, whether it may be walked on, whether the hero may stand there (as the
  // teleport tests it), the height it stands at, a door's trigger and the objects of the cell's chain.
  'cell-info': (engine, { x, y }) => {
    const h = hero();
    if (h === null) {
      throw new Error('no hero');
    }
    const theWorld = WORLD.objects.readPointer().readPointer();
    if (theWorld.isNull()) {
      throw new Error('no world');
    }
    // The hero's cell as the original takes it from its position (+0x18); the block is held here, as Memory.alloc's
    // is freed once nothing in JavaScript holds it.
    const own = Memory.alloc(16);
    toCell(own, h.add(0x18));
    const cx = x ?? own.add(4).readS32();
    const cy = y ?? own.add(8).readS32();
    const position = cellPosition(cx, cy, 0);
    if (sectorOfCell(theWorld, position) === 0) {
      throw new Error(`${cx},${cy} lies in no sector of the world`);
    }
    const sector = sectorObject(theWorld, position.readU16());
    if (sector.isNull() || (sector.add(SECTOR_FLAGS).readU32() & SECTOR_LOADED) === 0) {
      throw new Error(`the sector of ${cx},${cy} is not in memory: the hero nearer first`);
    }
    // The building whose cells the ground cell's offsets lead to, and its floors (0x6354D0, as the teleport finds a
    // floor's layer).
    const building = floorOf(theWorld, cellPosition(cx, cy, 0), 0);
    const count = building === 0 ? 0 : floorCount(theWorld, building);
    const levels = [{ floor: 0, layer: 0 }];
    for (let n = 1; n <= count; n += 1) {
      levels.push({ floor: n, layer: floorOf(theWorld, cellPosition(cx, cy, 0), n) });
    }
    const heroLayer = h.add(CREATURE.layer).readU32();
    if (heroLayer !== 0 && !levels.some((level) => level.layer === heroLayer)) {
      levels.push({ floor: h.add(CREATURE.floor).readU8(), layer: heroLayer, heroOnly: true });
    }
    const heroId = h.add(CREATURE.id).readU32();
    return {
      cell: [cx, cy], sector: sectorCoordinates(sector), building, floors: count,
      // The hero's own layer where its grid holds the cell.
      levels: levels.map((level) => describeLevel(theWorld, h, heroId, cx, cy, level))
        .filter((level) => !level.heroOnly || level.cell !== null),
    };
  },
};

// A cell's position: no sector's number (the functions look it up), the global cell and the floor.
function cellPosition(x, y, floor) {
  const position = Memory.alloc(16);
  position.writeU16(0);
  position.add(4).writeS32(x);
  position.add(8).writeS32(y);
  position.add(0x0c).writeU8(floor);
  return position;
}

// A sector's coordinates, by its first cell.
function sectorCoordinates(sector) {
  return [Math.floor(sector.add(SECTOR_ORIGIN).readS32() / 64), Math.floor(sector.add(SECTOR_ORIGIN + 4).readS32() / 64)];
}

// A level of a cell: its cell's bytes and what the original's functions say of it.
function describeLevel(theWorld, h, heroId, cx, cy, { floor, layer, heroOnly }) {
  const out = { floor, layer, heroOnly: heroOnly === true, inside: null, cell: null };
  let floorHeight = 0;
  if (layer !== 0) {
    const record = staticRecord(theWorld, layer);
    if (!record.isNull()) {
      const index = record.add(STATIC.layer).readU8();
      floorHeight = record.add(STATIC.height).readU8() * FLOOR_STEP;
      const sector = sectorObject(theWorld, record.add(STATIC.sector).readU16());
      out.inside = sector.isNull() ? null : [...sectorCoordinates(sector), index];
    }
  }
  const cell = cellAt(theWorld, cellPosition(cx, cy, floor), layer);
  if (cell.isNull()) {
    return out;
  }
  const bytes = (at, n) => Array.from({ length: n }, (_, i) => cell.add(at + i).readS8());
  const flags = cell.add(CELL_RECORD.flags).readU8();
  out.cell = {
    flags, ground: cell.add(CELL_RECORD.ground).readU8(), heights: bytes(CELL_RECORD.heights, 4),
    standing: bytes(CELL_RECORD.standing, 4), offsets: bytes(CELL_RECORD.offsets, 2),
  };
  out.walkable = walkableAt(theWorld, cellPosition(cx, cy, floor), layer) !== 0;
  out.stand = mayStand(h, cellPosition(cx, cy, floor), layer, 1) !== 0;
  // 0x636520 at the cell's middle, plus the floor's own height as 0x636310 adds it.
  const middle = Memory.alloc(16);
  middle.add(4).writeS32(Math.floor((cx + 0.5) * CELL));
  middle.add(8).writeS32(Math.floor((cy + 0.5) * CELL));
  middle.add(0x0c).writeU8(floor);
  out.height = heightAt(theWorld, middle, layer) + floorHeight;
  if ((flags & 4) !== 0) {
    out.door = doorTrigger(theWorld, cx, cy, floor);
  }
  out.objects = cellObjects(cell.add(CELL_RECORD.objects).readU32()).map((o) => describeOccupant(o, heroId));
  return out;
}

// The words of the trigger `index` of the world's table (0x634150): +4, of the mark's bit 0x2000, and the state +0x0A,
// bit 0 open; null for an index beyond the table, none's.
function triggerWords(index) {
  const theWorld = WORLD.objects.readPointer().readPointer();
  const begin = theWorld.add(TRIGGERS.begin).readPointer();
  const count = theWorld.add(TRIGGERS.end).readPointer().sub(begin).toInt32() / TRIGGERS.size;
  if (index >= count) {
    return null;
  }
  const record = begin.add(index * TRIGGERS.size);
  return { mark: record.add(TRIGGERS.mark).readU16(), state: record.add(TRIGGERS.state).readU16() };
}

// The trigger of a door's cell: the scripts' tree of trigger cells, keyed by `((x << 14 | y) << 4) | floor` (the
// floor 0 below 2), each node's key at +4, its trigger's index at +8 and the lower and higher nodes at +0x0C and
// +0x10; the trigger's state is the word +0x0A of its record in the world's table, bit 0 open (0x636C10).
function doorTrigger(theWorld, x, y, floor) {
  const key = ((((x << 14) | y) << 4) | (floor >= 2 ? floor : 0)) >>> 0;
  let node = WORLD.triggerCells.readPointer();
  for (let depth = 0; !node.isNull() && depth < 64; depth += 1) {
    const at = node.add(4).readU32();
    if (at === key) {
      const index = node.add(8).readU32();
      const begin = theWorld.add(TRIGGERS.begin).readPointer();
      const count = theWorld.add(TRIGGERS.end).readPointer().sub(begin).toInt32() / TRIGGERS.size;
      return { trigger: index, state: index < count ? begin.add(index * TRIGGERS.size + TRIGGERS.state).readU16() : null };
    }
    node = node.add(key < at ? 0x0c : 0x10).readPointer();
  }
  return { trigger: null, state: null };
}

// The objects of a cell's chain: the id at its +0x08, then each object's next (+0x30).
function cellObjects(first) {
  const found = [];
  const seen = new Set();
  let id = first;
  while (id !== 0 && !seen.has(id) && found.length < 64) {
    seen.add(id);
    const object = objectById(id);
    if (object === null) {
      break;
    }
    found.push(object);
    id = object.add(NEXT_IN_CELL).readU32();
  }
  return found;
}

function describeOccupant(object, heroId) {
  const id = object.add(CREATURE.id).readU32();
  const type = object.add(CREATURE.type).readU32();
  if (!isCreature(object)) {
    return { id, type, gold: type >= 5132 && type <= 5135 ? object.add(0x120).readU32() : null };
  }
  return {
    id, type, creature: true, hero: id === heroId, level: object.add(CREATURE.level).readU16(),
    health: object.add(CREATURE.health).readS32(), most: object.add(CREATURE.most).readS32(),
    hostile: id === heroId ? null : isHostile(object, heroId) !== 0, floor: object.add(CREATURE.floor).readU8(),
  };
}

// The entries of a creature's arts.
function artEntries(stats) {
  const begin = stats.add(ART.list).readPointer();
  const end = stats.add(ART.end).readPointer();
  if (begin.isNull() || end.compare(begin) <= 0) {
    return [];
  }
  const count = Math.floor(end.sub(begin).toInt32() / ART.size);
  return Array.from({ length: Math.min(count, 256) }, (_, i) => begin.add(ART.size * i));
}

// The cells of `count` creatures about a cell: the cell, then the rings about it.
function cellsAbout(x, y, count) {
  const cells = [];
  for (let r = 0; cells.length < count; r += 1) {
    for (let dy = -r; dy <= r && cells.length < count; dy += 1) {
      for (let dx = -r; dx <= r && cells.length < count; dx += 1) {
        if (Math.max(Math.abs(dx), Math.abs(dy)) === r) {
          cells.push([x + dx, y + dy]);
        }
      }
    }
  }
  return cells;
}

// The level CreateNPC gives a creature without a level of its own (docs/re/spawning.md, "`CreateNPC`'s level"): the
// hero's, held within its sector's lowest and highest raised by the difficulty's additions, or one more between them;
// the difficulty's scaling of the levels (0x552230) and a horse's riding are left out, which bronze's first quarter
// hour of play does too.
function scriptedLevel(creature, h) {
  let level = h.add(CREATURE.level).readU16();
  const world_ = WORLD.objects.readPointer().readPointer();
  const sector = creature.add(0x18).readU16();
  if (world_.isNull() || sectorExists(world_, sector) === 0) {
    return level;
  }
  const info = sectorInfo(world_, sector);
  if (info.isNull() || info.add(0xd3).readU16() === 0 || info.add(0xd5).readU16() === 0) {
    return level;
  }
  // The column of the additions by the difficulty (CreateNPC at 0x48440E): 3, 2, 1 and 0 for 4 down to 1, else 5.
  const difficulty = WORLD.difficulty.readS32();
  const column = { 4: 3, 3: 2, 2: 1, 1: 0 }[difficulty] ?? 5;
  const lowest = info.add(0xd3).readU16() + WORLD.lowestRaise.add(4 * column).readS32();
  const highest = info.add(0xd5).readU16() + WORLD.highestRaise.add(4 * column).readS32();
  if (level < lowest) {
    level = lowest;
  } else if (level > highest) {
    level = highest;
  } else {
    level += Math.floor(Math.random() * 2);
  }
  return Math.max(1, level);
}

// A creature's rank: a boss (+0x1F4 bit 0x80000), a champion (+0x2B8 bit 0x40) or none (docs/re/fight.md).
function rankOf(creature) {
  if ((creature.add(0x1f4).readU32() & BOSS) !== 0) {
    return 'boss';
  }
  return (creature.add(0x2b8).readU8() & CHAMPION) !== 0 ? 'champion' : null;
}

// Whether a creature is dead or dying: its AI's state 9, its action 6 or its health 0 (0x549080's test).
function isDying(creature) {
  return creature.add(CREATURE.ai).readU16() === 9 || creature.add(CREATURE.action).readU16() === 6 ||
    creature.add(CREATURE.health).readS32() <= 0;
}

// The hostile creature alive nearest the hero.
function nearestHostile(h) {
  const heroId = h.add(CREATURE.id).readU32();
  const [hx, hy] = cellOf(h);
  let nearest = null;
  let best = Infinity;
  for (const o of creatures()) {
    if (o.equals(h) || o.add(CREATURE.health).readS32() <= 0 || isHostile(o, heroId) === 0) {
      continue;
    }
    const [x, y] = cellOf(o);
    const distance = Math.hypot(x - hx, y - hy);
    if (distance < best) {
      best = distance;
      nearest = o;
    }
  }
  return nearest;
}

// The hero's strike at a creature as 0x4EA3F0 sends it, unarmed: the event 5 from the attacker to the target, the
// strike's record of no weapon and a factor of 1, through the target's handler (+0x18 of its vtable).
function strike(attacker, target) {
  const event = Memory.alloc(0x44);        // the game's cEvent_creature, made on 0x4EA3F0's stack
  const attackerId = attacker.add(CREATURE.id).readU32();
  const targetId = target.add(CREATURE.id).readU32();
  event.writePointer(WORLD.strikeEvent);
  event.add(0x04).writeU32(5);
  event.add(0x08).writeU32(attackerId);
  event.add(0x0c).writeU32(targetId);
  event.add(0x10).writeU32(targetId);
  event.add(0x1c).writeU32(attackerId);   // the record: the weapon's type and id (none), the attacker, ...
  event.add(0x30).writeFloat(1.0);        // ... and the factor
  const handler = new NativeFunction(target.readPointer().add(0x18).readPointer(), 'uint32', ['pointer', 'pointer'],
    'thiscall');
  handler(target, event);
}

// The objects that sdk_CREATE makes while `call` runs on this thread (#594): what a drop makes, which its return value
// tells only at times (0 for gold and most items).
function madeBy(call) {
  world.made = [];
  try {
    call();
    return world.made;
  } finally {
    world.made = null;
  }
}

// The rates `day-speed` holds, written back as the stats' recomputation sets the clock's (#3492): at once, before the
// renderer's next advance of the clock, which the frame's own rewrite (holdDaySpeed) would follow by a frame.
function installDaySpeed() {
  for (const [setter, offset, which] of [[WORLD.setDayRate, CLOCK.dayRate, 'day'],
    [WORLD.setNightRate, CLOCK.nightRate, 'night']]) {
    Interceptor.attach(setter, {
      onEnter() {
        this.clock = this.context.ecx;
      },
      onLeave() {
        if (world.daySpeed !== null) {
          this.clock.add(offset).writeFloat(world.daySpeed[which]);
        }
      },
    });
  }
}

function installMade() {
  Interceptor.attach(WORLD.create, {
    onLeave(result) {
      if (world.made !== null && result.toInt32() > 0) {
        world.made.push(result.toUInt32());
      }
    },
  });
}

// An object a drop made: its id, type, cell and, for gold, its amount.
function describeMade(id) {
  const object = id > 0 ? objectById(id) : null;
  if (object === null) {
    return null;
  }
  const type = object.add(CREATURE.type).readU32();
  return { id, type, cell: cellOf(object), gold: type >= 5132 && type <= 5135 ? object.add(0x120).readU32() : null };
}

// The experience a level starts at: the end of the level before, `X(L) = ⌊(L⁴ + 40L³ + 150L² + 200L − 90)/100⌋·100`
// (0x57F6E0, docs/re/fight.md, "The hero's levels").
function levelStart(level) {
  if (level < 1 || level > MOST_LEVEL) {
    throw new Error(`a level from 1 to ${MOST_LEVEL}`);
  }
  const l = level - 1;
  return l === 0 ? 0 : Math.floor((l ** 4 + 40 * l ** 3 + 150 * l ** 2 + 200 * l - 90) / 100) * 100;
}

// The strikes' resolution as the commands want it:
// - the god mode's hero: a strike leaves its health as it was (the resolution sees a health no damage reaches, so that
//   it takes no death's branch), and any other loss is given back at the next frame, the regeneration's rise kept;
// - an immortal creature (`spawn --immortal`): the strike takes its damage, which the log tells, and its health is
//   put back as the resolution returns, before anything sees it fall.
// Each strike and each stats' recomputation also notes its thread's x87 control word for `fpu` (#589).
function installStrikes() {
  Interceptor.attach(WORLD.recompute, {
    onEnter() {
      noteFpu('recompute');
    },
  });
  Interceptor.attach(WORLD.strike, {
    onEnter() {
      noteFpu('strike');
      if (world.god === null && world.immortal.size === 0) {
        return;
      }
      const defender = this.context.ecx.add(4).readPointer();
      if (defender.isNull()) {
        return;
      }
      const id = defender.add(CREATURE.id).readU32();
      if (world.god !== null && id === world.god.id) {
        this.kept = defender;
        this.health = defender.add(CREATURE.health).readS32();
        defender.add(CREATURE.health).writeS32(SPARED_HEALTH);
      } else if (world.immortal.has(id)) {
        this.immortal = defender;
        this.health = defender.add(CREATURE.health).readS32();
      }
    },
    onLeave() {
      if (this.kept !== undefined) {
        this.kept.add(CREATURE.health).writeS32(this.health);
      } else if (this.immortal !== undefined) {
        const after = this.immortal.add(CREATURE.health).readS32();
        if (after < this.health) {
          log('INFO', `immortal ${describeObject(this.immortal)}: hit ${this.health - after}` +
            (after === 0 ? ' or more (its health reached 0)' : ''));
        }
        this.immortal.add(CREATURE.health).writeS32(this.health);
      }
    },
  });
}

// The clock's rates that `day-speed` holds, written where the clock's differ (the clock 0x417560 makes, at 0xAA4540).
function holdDaySpeed() {
  const clock = WORLD.clock.readPointer();
  if (clock.isNull()) {
    return;
  }
  const { day, night } = world.daySpeed ?? { day: 1, night: 1 };
  if (clock.add(CLOCK.dayRate).readFloat() !== day || clock.add(CLOCK.nightRate).readFloat() !== night) {
    log('DEBUG', `day-speed: the clock ${clock} at ${readClock().time} ran at ${clock.add(CLOCK.dayRate).readFloat()}, ` +
      `${clock.add(CLOCK.nightRate).readFloat()}: ${day}, ${night} written again`);
    clock.add(CLOCK.dayRate).writeFloat(day);
    clock.add(CLOCK.nightRate).writeFloat(night);
  }
}

// A load or a new game makes a new hero of the same id (#565): the health kept is then the new one's own.
function keepGodHealth() {
  const god = world.god;
  const h = hero();
  if (god === null || h === null) {
    return;
  }
  const health = h.add(CREATURE.health).readS32();
  if (!h.equals(god.hero) || h.add(CREATURE.id).readU32() !== god.id) {
    Object.assign(god, { id: h.add(CREATURE.id).readU32(), hero: h, health });
    return;
  }
  if (health < god.health) {
    h.add(CREATURE.health).writeS32(Math.min(god.health, h.add(CREATURE.most).readS32()));
  } else {
    god.health = health;
  }
}

// Runs a command on the render thread's next frame, where the game updates its world, so that a read never sees an
// object halfway through its update and a change is made where the game makes its own.
function worldCommand(name, args) {
  const command = COMMANDS[name];
  if (command === undefined) {
    return Promise.reject(new Error(`no world command ${name}`));
  }
  if (ADDRESSES.engine.readPointer().isNull()) {
    return Promise.reject(new Error('no game: the engine is made when a game starts'));
  }
  return new Promise((resolve, reject) => {
    world.jobs.push({ run: (engine) => command(engine, args ?? {}), resolve, reject, deadline: Date.now() + 2000 });
  });
}

function runWorldJobs(engine) {
  const jobs = world.jobs;
  world.jobs = [];
  for (const job of jobs) {
    try {
      job.resolve(job.run(engine));
    } catch (e) {
      job.reject(e);
    }
  }
}

// The frame's function is replaced rather than hooked, the original called at the end: a function the jobs call from
// within a hook's callback would run past every hook of the agent (Frida's guard against recursion), the traces' and
// the strikes' too, while from a replacement it runs through them (`kill`'s drops and experience in the traces).
function installWorld() {
  const tick = new NativeFunction(WORLD.tick, 'uint32', ['pointer', 'uint32'], 'thiscall');
  world.tick = new NativeCallback((engine, argument) => {
    world.engine = engine;
    try {
      if (world.jobs.length > 0) {
        runWorldJobs(engine);
      }
      if (world.god !== null) {
        keepGodHealth();
      }
      if (world.daySpeed !== null) {
        holdDaySpeed();
      }
    } catch (e) {
      log('ERROR', `the frame's jobs: ${e.stack ?? e}`);
    }
    return tick(engine, argument);
  }, 'uint32', ['pointer', 'uint32'], 'thiscall');
  Interceptor.replace(WORLD.tick, world.tick);
  installStrikes();
  installMade();
  installDaySpeed();
  setInterval(() => {
    const now = Date.now();
    const late = world.jobs.filter((job) => now > job.deadline);
    world.jobs = world.jobs.filter((job) => now <= job.deadline);
    for (const job of late) {
      job.reject(new Error('the render thread ran no frame of the world in 2 s'));
    }
  }, 250);
  guards.worldTick = true;
}

// --- Traces --------------------------------------------------------------------------------------------------------

// A trace logs every call of a function of the original (or of mss32.dll), with the wall clock's time, the frame, the
// game's clock and the thread, its arguments read as their kinds say and its return value
// (.agents/skills/original/references/traces.md).
const traces = new Map();   // name -> {listeners, count, dropped, second, limit}
const scratch = Memory.alloc(8);

function asFloat(value) {
  scratch.writeS32(value.toInt32());
  return scratch.readFloat();
}

function describeObject(object) {
  if (object === null || object.isNull()) {
    return 'none';
  }
  try {
    const id = object.add(CREATURE.id).readU32();
    const [x, y] = cellOf(object);
    let text = `${id} type ${object.add(CREATURE.type).readU32()} cell ${x},${y}`;
    if (isCreature(object)) {
      text += ` health ${object.add(CREATURE.health).readS32()}/${object.add(CREATURE.most).readS32()}`;
    }
    return text;
  } catch (e) {
    return `${object}`;
  }
}

function describeId(id) {
  const object = id > 0 && id < objectCount() ? objectById(id) : null;
  return object === null ? `${id}` : describeObject(object);
}

// An argument by its kind: int, uint, hex, u16, i16, float, ptr, object (a pointer to an object), id (an object's id),
// cstr (a C string), out-float (a pointer whose float is read as the call returns).
function readArgument(kind, value) {
  switch (kind) {
    case 'int': return String(value.toInt32());
    case 'uint': return String(value.toUInt32());
    case 'hex': return `0x${value.toUInt32().toString(16)}`;
    case 'u16': return String(value.toUInt32() & 0xffff);
    case 'i16': return String((value.toInt32() << 16) >> 16);
    case 'float': return String(asFloat(value));
    case 'object': return describeObject(value);
    case 'id': return describeId(value.toUInt32());
    case 'cstr': return value.isNull() ? 'null' : JSON.stringify(value.readCString());
    default: return value.toString();
  }
}

function clockText() {
  try {
    const clock = WORLD.clock.readPointer();
    if (clock.isNull()) {
      return '';
    }
    const two = (n) => String(n).padStart(2, '0');
    return `${two(clock.add(CLOCK.hours).readU16())}:${two(clock.add(CLOCK.minutes).readU16())}:` +
      `${two(clock.add(CLOCK.seconds).readU16())}`;
  } catch (e) {
    return '';
  }
}

function record(trace, text) {
  const second = Math.floor(Date.now() / 1000);
  if (second !== trace.second) {
    if (trace.dropped > 0) {
      send({ type: 'trace', name: trace.name, message: `${trace.dropped} calls not logged (over ${trace.limit} a second)` });
    }
    trace.second = second;
    trace.inSecond = 0;
    trace.dropped = 0;
  }
  trace.inSecond += 1;
  trace.count += 1;
  if (trace.inSecond > trace.limit) {
    trace.dropped += 1;
    return;
  }
  send({
    type: 'trace', name: trace.name,
    message: `${text} | t ${now().toFixed(1)} ms, frame ${state.frames}, ${clockText()}, thread ${Process.getCurrentThreadId()}`,
  });
}

// The `this` (ECX) and the stack's arguments of a call by its ABI.
function callArguments(abi, context, args, count) {
  const out = [];
  if (abi === 'thiscall') {
    out.push(context.ecx);
    for (let i = 0; i < count - 1; i += 1) {
      out.push(args[i]);
    }
  } else if (abi === 'fastcall') {
    out.push(context.ecx, context.edx);
    for (let i = 0; i < count - 2; i += 1) {
      out.push(args[i]);
    }
    out.length = count;
  } else {
    for (let i = 0; i < count; i += 1) {
      out.push(args[i]);
    }
  }
  return out;
}

function objectOfFirst(abi, context, args) {
  return abi === 'cdecl' || abi === 'stdcall' ? args[0] : context.ecx;
}

// A trace of a function by its address: the kinds of its arguments (the first is ECX for thiscall and fastcall), of
// its return, and the ids of the objects whose calls are logged (the first argument's object), all if none.
function genericTrace(spec) {
  const kinds = spec.args ?? [];
  const ids = spec.ids?.length ? new Set(spec.ids) : null;
  return (trace) => ({
    onEnter(args) {
      this.skip = false;
      if (ids !== null) {
        try {
          const object = objectOfFirst(spec.abi, this.context, args);
          this.skip = !ids.has(object.add(CREATURE.id).readU32());
        } catch (e) {
          this.skip = true;
        }
      }
      if (this.skip) {
        return;
      }
      this.values = callArguments(spec.abi, this.context, args, kinds.length).map((v) => ptr(v.toString()));
      this.text = kinds.map((kind, i) => (kind === 'out-float' ? null : readArgument(kind, this.values[i])));
    },
    onLeave(result) {
      if (this.skip) {
        return;
      }
      const shown = kinds.map((kind, i) => {
        if (kind !== 'out-float') {
          return this.text[i];
        }
        return this.values[i].isNull() ? 'null' : `->${this.values[i].readFloat()}`;
      });
      const ret = spec.ret && spec.ret !== 'void' ? ` = ${readArgument(spec.ret, result)}` : '';
      record(trace, `(${shown.join(', ')})${ret}`);
    },
  });
}

// A creature's health, which a preset reads before and after the call it traces.
function healthAround(object) {
  return object.add(CREATURE.health).readS32();
}

// A probe at an instruction, inside a function too: as it is reached, each value by its kind at a register, at ESP
// plus an offset, or in memory at a register plus an offset (`--stack KIND@REGISTER|OFFSET|REGISTER+OFFSET,...`): a
// register read as an argument of that kind; a stack slot or the memory read so, or as a `double`. A probe has no
// return to wait for, so it never touches the stack as a call's trace does.
const REGISTERS = ['eax', 'ebx', 'ecx', 'edx', 'esi', 'edi', 'ebp', 'esp'];

function stackProbe(spec) {
  const reads = spec.stack.map((item) => {
    const [kind, place] = item.split('@');
    const [base, offset] = (place ?? '').split('+');
    const register = REGISTERS.includes(base) ? base : null;
    const at = Number(register === null ? place : (offset ?? 'none'));
    const valid = kind !== undefined && place !== undefined
      && ((register !== null && offset === undefined && kind !== 'double') || (Number.isInteger(at) && at >= 0));
    if (!valid) {
      throw new Error(`--stack ${item}: not KIND@REGISTER, KIND@OFFSET or KIND@REGISTER+OFFSET`);
    }
    return { kind, register, memory: register === null || offset !== undefined, at };
  });
  return (trace) => function probe() {
    const shown = reads.map(({ kind, register, memory, at }) => {
      if (!memory) {
        return readArgument(kind, this.context[register]);
      }
      const slot = (register === null ? this.context.esp : this.context[register]).add(at);
      return kind === 'double' ? String(slot.readDouble()) : readArgument(kind, slot.readPointer());
    });
    record(trace, `(${shown.join(', ')})`);
  };
}

// A probe of an address's reaches alone, a plain `trace ADDRESS` (#3374): it waits for no return either, so that an
// instruction inside a function is safe to trace, where a call's trace would take the slot at ESP for its return
// address and crash the game as that slot is read.
function reachProbe() {
  return (trace) => function probe() {
    record(trace, 'reached');
  };
}

// The presets, by the functions of docs/re (.agents/skills/original/references/traces.md lists them with their docs).
const PRESETS = {
  // A strike's resolution (docs/re/fight.md): the defender is the creature of `this`'s +4, the attacker the id at the
  // event's +8; the health before and after gives the damage, 0 a miss or a strike that did nothing.
  strike: { address: '0x56b130', make: (trace) => ({
    onEnter(args) {
      this.defender = this.context.ecx.add(4).readPointer();
      this.attacker = args[0].add(8).readU32();
      this.before = healthAround(this.defender);
      this.spared = this.before === SPARED_HEALTH;
    },
    onLeave() {
      if (this.spared) {
        record(trace, `attacker ${describeId(this.attacker)} -> defender ${describeObject(this.defender)}: ` +
          'spared by the god mode');
        return;
      }
      const after = healthAround(this.defender);
      record(trace, `attacker ${describeId(this.attacker)} -> defender ${describeObject(this.defender)}: health ` +
        `${this.before} -> ${after}, ${this.before > after ? `hit ${this.before - after}` : 'no damage'}`);
    },
  }) },
  // The hit chance and a kind's damage through a resistance (0x43EEE0, cdecl): x, y, the base c, p, the share w out.
  chance: { address: '0x43eee0', abi: 'cdecl', args: ['float', 'float', 'float', 'float', 'out-float'] },
  // The dead creature's state (the AI's 9, on the world's tick while dead): its first call for each creature.
  death: { address: '0x53e7c0', make: (trace) => {
    const seen = new Set();
    return {
      onEnter() {
        const creature = this.context.ecx;
        const id = creature.add(CREATURE.id).readU32();
        if (!seen.has(id)) {
          seen.add(id);
          record(trace, `dead ${describeObject(creature)} level ${creature.add(CREATURE.level).readU16()}`);
        }
      },
    };
  } },
  // A kill's experience (0x57D860), its return the experience earned.
  experience: { address: '0x57d860', abi: 'thiscall', args: ['ptr', 'u16', 'u16', 'object'], ret: 'int' },
  // One call of a killed creature's drop (docs/re/items.md): the creature (ECX), then on the stack the type asked (0
  // any), the bonus, the value and the killer's id; the objects it makes (sdk_CREATE) with their types and, for gold,
  // its amount (+0x120).
  drop: { address: '0x559bf0', make: (trace) => {
    const making = new Map();   // thread -> ids made
    const create = Interceptor.attach(ptr('0x5fba40'), {
      onLeave(result) {
        const made = making.get(Process.getCurrentThreadId());
        if (made !== undefined && result.toInt32() > 0) {
          made.push(result.toUInt32());
        }
      },
    });
    trace.listeners.push(create);
    return {
      onEnter(args) {
        this.creature = ptr(this.context.ecx.toString());
        this.text = `${describeObject(this.creature)}: type ${args[0].toUInt32()}, bonus ${args[1].toUInt32()}, ` +
          `value ${args[2].toUInt32()}, killer ${args[3].toUInt32()}`;
        making.set(Process.getCurrentThreadId(), []);
      },
      onLeave() {
        const made = making.get(Process.getCurrentThreadId()) ?? [];
        making.delete(Process.getCurrentThreadId());
        const items = made.map((id) => {
          const object = objectById(id);
          if (object === null) {
            return `${id}`;
          }
          const type = object.add(CREATURE.type).readU32();
          return type >= 5132 && type <= 5135 ? `${id} gold ${object.add(0x120).readU32()} (type ${type})`
            : `${id} type ${type}`;
        });
        record(trace, `${this.text} -> ${items.length ? items.join('; ') : 'nothing'}`);
      },
    };
  } },
  // The item maker (docs/re/items.md, 0x5D5080, cdecl): level, quality key, type, unused int.
  item: { address: '0x5d5080', abi: 'cdecl', args: ['uint', 'uint', 'uint', 'uint'] },
  // The regeneration (docs/re/fight.md, "Health", on the world's tick of every living creature): a creature's health
  // as it changes.
  regen: { address: '0x562730', make: (trace, spec) => {
    const ids = new Set(spec.ids?.length ? spec.ids : [1]);
    return {
      onEnter() {
        const creature = this.context.ecx.add(4).readPointer();
        if (creature.isNull()) {
          this.watch = false;
          return;
        }
        this.watch = ids.has(creature.add(CREATURE.id).readU32());
        if (this.watch) {
          this.creature = ptr(creature.toString());
          this.before = healthAround(creature);
        }
      },
      onLeave() {
        if (this.watch) {
          const after = healthAround(this.creature);
          if (after !== this.before) {
            record(trace, `${describeObject(this.creature)}: ${this.before} -> ${after}`);
          }
        }
      },
    };
  } },
  // The creatures' decisions (docs/re/ai.md): woken by sdk_WAKE, the hero's look about, the idle action's roll.
  wake: { address: '0x59f580', abi: 'fastcall', args: ['object'] },
  look: { address: '0x547070', abi: 'thiscall', args: ['object', 'hex'], ret: 'hex' },
  idle: { address: '0x54ea30', abi: 'thiscall', args: ['object'] },
  // A creature's search for a door in its way (docs/re/fight.md, "Doors in the way"), and a door's turn by an event:
  // the event's type (+4) and its sender's id (+8), and the door's trigger, its index (+0x34) into the world's table
  // of triggers as 0x634150 finds it, its words +4 (the mark's bit 0x2000) and +0x0A (the state) before and after.
  'door-search': { address: '0x4d4800', abi: 'fastcall', args: ['object'], ret: 'int' },
  door: { address: '0x44bcd0', make: (trace) => ({
    onEnter(args) {
      // The objects' event handler: the doors alone, items.pak's 5650 to 5766 (docs/re/ai.md, "Houses and doors").
      const type = this.context.ecx.add(CREATURE.type).readU32();
      this.skip = type < 5650 || type > 5766;
      if (this.skip) {
        return;
      }
      this.door = ptr(this.context.ecx.toString());
      this.event = args[0].add(4).readU32();
      this.sender = args[0].add(8).readU32();
      this.trigger = this.door.add(0x34).readU32();
      this.before = triggerWords(this.trigger);
    },
    onLeave() {
      if (this.skip) {
        return;
      }
      const after = triggerWords(this.trigger);
      const words = (w) => (w === null ? 'none' : `mark 0x${w.mark.toString(16)} state 0x${w.state.toString(16)}`);
      record(trace, `door ${describeObject(this.door)} event 0x${this.event.toString(16)} from ${this.sender}: ` +
        `trigger ${this.trigger} ${words(this.before)} -> ${words(after)}`);
    },
  }) },
  // A trigger's state set or reset (cTrigger's 0x415F00 and 0x416280, thiscall: the bits, whether to send it on),
  // which turns a door whatever turns it: the objects' events (0x44BCD0, which the hero's click reaches and which
  // calls 0x415F00 within it; docs/re/fight.md, "Doors in the way"). The trigger's id (+0), the object it serves
  // (+6), the bits, its word (+0x0A) before and after.
  'trigger-set': { address: '0x415f00', make: (trace) => triggerState(trace, 'sets') },
  'trigger-reset': { address: '0x416280', make: (trace) => triggerState(trace, 'resets') },
  // The sounds (docs/re/sound.md): a variant of a profile's group, its id returned; the sound manager's events; the
  // samples and streams mss32.dll opens and starts.
  'sound-pick': { address: '0x4261d0', abi: 'thiscall', args: ['ptr', 'int', 'int'], ret: 'uint' },
  'sound-event': { address: '0x67a7a0', abi: 'thiscall', args: ['ptr', 'int', 'int', 'int', 'int'], limit: 20 },
  'sample-file': { module: 'mss32.dll', export: '_AIL_set_named_sample_file@20', abi: 'stdcall', args: ['ptr', 'cstr', 'ptr', 'uint'] },
  'sample-3d-file': { module: 'mss32.dll', export: '_AIL_set_3D_sample_file@8', abi: 'stdcall', args: ['ptr', 'ptr'] },
  'sample-start': { module: 'mss32.dll', export: '_AIL_start_sample@4', abi: 'stdcall', args: ['ptr'] },
  'sample-3d-start': { module: 'mss32.dll', export: '_AIL_start_3D_sample@4', abi: 'stdcall', args: ['ptr'] },
  stream: { module: 'mss32.dll', export: '_AIL_open_stream@12', abi: 'stdcall', args: ['ptr', 'cstr', 'int'], ret: 'ptr' },
};
// The listeners of a trigger's state set or reset (`verb`): the trigger, the object it serves, the bits and the
// state's word before and after.
function triggerState(trace, verb) {
  return {
    onEnter(args) {
      this.trigger = ptr(this.context.ecx.toString());
      this.bits = args[0].toUInt32() & 0xffff;
      this.before = this.trigger.add(0x0a).readU16();
    },
    onLeave() {
      const id = this.trigger.readU32();
      const object = this.trigger.add(6).readU32();
      const after = this.trigger.add(0x0a).readU16();
      record(trace, `trigger ${id} of object ${object} ${verb} 0x${this.bits.toString(16)}: state ` +
        `0x${this.before.toString(16)} -> 0x${after.toString(16)}`);
    },
  };
}

const GROUPS = {
  fight: ['strike', 'chance', 'death', 'experience'],
  drops: ['drop', 'item'],
  ai: ['wake', 'look', 'idle'],
  doors: ['door-search', 'door', 'trigger-set', 'trigger-reset'],
  sound: ['sound-pick', 'sample-file', 'sample-3d-file', 'sample-start', 'sample-3d-start', 'stream'],
};

// A loaded module by its name, whatever its case.
function moduleNamed(name) {
  const module = Process.enumerateModules().find((m) => m.name.toLowerCase() === name.toLowerCase());
  if (module === undefined) {
    throw new Error(`no module ${name}`);
  }
  return module;
}

function startTrace(spec) {
  const preset = PRESETS[spec.target];
  const name = spec.name ?? (preset ? spec.target : String(spec.target));
  if (traces.has(name)) {
    throw new Error(`a trace ${name} runs already`);
  }
  let target;
  let make;
  if (preset !== undefined) {
    target = preset.module !== undefined ? Process.getModuleByName(preset.module).getExportByName(preset.export)
      : ptr(preset.address);
    make = preset.make ?? genericTrace({ ...preset, ids: spec.ids });
  } else {
    // An address, or a module's export as `MODULE!EXPORT`.
    const [module, exported] = String(spec.target).split('!');
    const address = exported === undefined ? ptr(module) : moduleNamed(module).getExportByName(exported);
    if (Process.findModuleByAddress(address) === null) {
      throw new Error(`${spec.target} is neither a preset nor an address of a module`);
    }
    target = address;
    // A call's trace where its arguments, its return or its objects are asked, at a function's start alone.
    const asksCall = (spec.args?.length ?? 0) > 0 || spec.ret !== undefined || (spec.ids?.length ?? 0) > 0;
    make = spec.stack?.length ? stackProbe(spec)
      : asksCall ? genericTrace({ abi: spec.abi ?? 'cdecl', args: spec.args ?? [], ret: spec.ret, ids: spec.ids })
        : reachProbe();
  }
  const limit = spec.limit ?? preset?.limit ?? 200;
  const trace = { name, target, listeners: [], count: 0, dropped: 0, second: 0, inSecond: 0, limit };
  trace.listeners.push(Interceptor.attach(target, make(trace, spec)));
  traces.set(name, trace);
  return { name, target: target.toString() };
}

function stopTrace(name) {
  const trace = traces.get(name);
  if (trace === undefined) {
    return false;
  }
  for (const listener of trace.listeners) {
    listener.detach();
  }
  traces.delete(name);
  return true;
}

// --- The mute ------------------------------------------------------------------------------------------------------

// With the host's --mute, the game keeps its volumes and so plays its sounds, for their traces, while Windows' mixer
// silences the process: its default audio session on every active render endpoint is muted as the agent loads, before
// the game opens its sound, and mss32.dll's volumes are left as the game sets them, so that its MP3 samples decode and
// end by their length, where volumes of 0 kept them playing for minutes (#3944; docs/03 §3.8). Windows keeps a
// program's mute from one run to the next: a run without --mute unmutes the session as it loads, and a muted run
// unmutes it as the game exits, or before the host ends it.
const mute = { sessions: 0 };

// Sets the mute of the process's default audio session on every active render endpoint (Core Audio:
// MMDeviceEnumerator, IMMDeviceEnumerator::EnumAudioEndpoints, IMMDevice::Activate of IAudioSessionManager, its
// GetSimpleAudioVolume(NULL, FALSE), ISimpleAudioVolume::SetMute), and answers the mutes found before and read back.
function setSessionsMute(on) {
  const ole32 = Module.load('ole32.dll');
  const coInit = new NativeFunction(ole32.getExportByName('CoInitializeEx'), 'int', ['pointer', 'uint'], 'stdcall');
  const coCreate = new NativeFunction(ole32.getExportByName('CoCreateInstance'), 'int',
    ['pointer', 'pointer', 'uint', 'pointer', 'pointer'], 'stdcall');
  const guid = (text) => {
    const hex = text.replace(/-/g, '');
    const m = Memory.alloc(16);
    m.writeU32(parseInt(hex.slice(0, 8), 16));
    m.add(4).writeU16(parseInt(hex.slice(8, 12), 16));
    m.add(6).writeU16(parseInt(hex.slice(12, 16), 16));
    for (let i = 0; i < 8; i++) {
      m.add(8 + i).writeU8(parseInt(hex.slice(16 + 2 * i, 18 + 2 * i), 16));
    }
    return m;
  };
  // A COM object's method by its slot in the vtable, failing on a failed HRESULT.
  const call = (object, slot, types, args) => {
    const method = new NativeFunction(object.readPointer().add(4 * slot).readPointer(), 'int', ['pointer', ...types],
      'stdcall');
    const hr = method(object, ...args);
    if (hr < 0) {
      throw new Error(`HRESULT 0x${(hr >>> 0).toString(16)} at slot ${slot}`);
    }
    return hr;
  };
  coInit(ptr(0), 0);
  const out = Memory.alloc(4);
  // CLSCTX_ALL (23); CLSID_MMDeviceEnumerator, IID_IMMDeviceEnumerator.
  const hr = coCreate(guid('BCDE0395-E52F-467C-8E3D-C4579291692E'), ptr(0), 23,
    guid('A95664D2-9614-4F35-A746-DE8DB63617E6'), out);
  if (hr < 0) {
    throw new Error(`CoCreateInstance 0x${(hr >>> 0).toString(16)}`);
  }
  const enumerator = out.readPointer();
  // EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE).
  call(enumerator, 3, ['int', 'uint', 'pointer'], [0, 1, out]);
  const collection = out.readPointer();
  const count = Memory.alloc(4);
  call(collection, 3, ['pointer'], [count]);
  const mutes = [];
  const before = [];
  for (let i = 0; i < count.readU32(); i++) {
    call(collection, 4, ['uint', 'pointer'], [i, out]);
    const device = out.readPointer();
    // Activate(IID_IAudioSessionManager, CLSCTX_ALL).
    call(device, 3, ['pointer', 'uint', 'pointer', 'pointer'],
      [guid('BFA971F1-4D5E-40BB-935E-967039BFBEE4'), 23, ptr(0), out]);
    const manager = out.readPointer();
    call(manager, 4, ['pointer', 'int', 'pointer'], [ptr(0), 0, out]);
    const volume = out.readPointer();
    const muted = Memory.alloc(4);
    call(volume, 6, ['pointer'], [muted]);
    before.push(muted.readU32());
    call(volume, 5, ['int', 'pointer'], [on ? 1 : 0, ptr(0)]);
    call(volume, 6, ['pointer'], [muted]);
    mutes.push(muted.readU32());
  }
  return { before, mutes };
}

// Sets the sessions' mute and logs it: the endpoints set, −1 where it failed, which is logged.
function sessionsMuted(on, why) {
  try {
    const { before, mutes } = setSessionsMute(on);
    log('INFO', `mute: the process's audio session ${on ? 'muted' : 'unmuted'} ${why} on ${mutes.length} ` +
      `endpoint(s), ${JSON.stringify(before)} before, ${JSON.stringify(mutes)} read back`);
    return mutes.length;
  } catch (e) {
    log('WARN', `mute: the process's audio session not ${on ? 'muted' : 'unmuted'} ${why}: ${e.message}`);
    return -1;
  }
}

function installMute() {
  mute.sessions = sessionsMuted(true, 'as the agent loads');
  // Unmuted as the game exits, which Windows would keep for the next run, the player's own too.
  Interceptor.attach(kernel32.getExportByName('ExitProcess'), {
    onEnter() {
      sessionsMuted(false, 'as the game exits');
    },
  });
  // In place where it took, on no endpoint too, which plays nothing.
  guards.mute = mute.sessions >= 0;
}

// --- The game's own functions ---------------------------------------------------------------------------------------

// The window procedure sees itself active and never loses the focus (the render thread skips its frames while
// inactive, docs/re/window.md), and drops the input the agent did not send.
function installWindowProcedure() {
  const procedure = {
    onEnter(args) {
      let message = args[1].toUInt32();
      if (message === AGENT_MESSAGE) {
        const entry = input.pending.get(args[2].toUInt32());
        input.pending.delete(args[2].toUInt32());
        if (entry === undefined) {
          args[1] = ptr(WM.NULL);
          this.message = WM.NULL;
          return;
        }
        applyInput(entry);
        args[1] = ptr(entry.message);
        args[2] = ptr(entry.wParam);
        args[3] = ptr(entry.lParam);
        this.message = entry.message;
        return;
      }
      this.message = message;
      if (FOCUS_MESSAGES[message] !== undefined && focusSeen < 50) {
        focusSeen += 1;
        log('DEBUG', `window procedure: ${FOCUS_MESSAGES[message]}(${args[2]}, ${args[3]}) as the system sent it`);
      }
      // In the maintainer's play the game takes its first activation and no other: full screen, it answers each with
      // its surfaces restored, the display mode set again and its textures and models flushed, which took the
      // foreground back from the first Alt-Tab and ended the game after a few (#551); dgVoodoo2 loses no surface.
      // The system's input passes, as the keys come to the window with the foreground alone.
      if (config.interactive) {
        if (message === WM.ACTIVATEAPP) {
          if (activated || args[2].toUInt32() === 0) {
            args[1] = ptr(WM.NULL);
          } else {
            activated = true;
          }
        } else if (message === WM.KILLFOCUS) {
          args[1] = ptr(WM.NULL);
        }
        return;
      }
      switch (message) {
        case WM.ACTIVATEAPP:
        case WM.NCACTIVATE:
          args[2] = ptr(1);
          break;
        case WM.ACTIVATE:
          args[2] = ptr(1);  // WA_ACTIVE, not minimized
          break;
        case WM.KILLFOCUS:
          args[1] = ptr(WM.NULL);
          break;
        case WM.MOUSEACTIVATE:
          args[1] = ptr(WM.NULL);
          break;
        default:
          if (isInput(message)) {
            args[1] = ptr(WM.NULL);
          }
      }
    },
    onLeave(result) {
      if (this.message === WM.MOUSEACTIVATE && !config.interactive) {
        result.replace(ptr(MA_NOACTIVATEANDEAT));
      }
    },
  };
  Interceptor.attach(ADDRESSES.sacredWndProc, procedure);
  Interceptor.attach(ADDRESSES.playWndProc, procedure);
  guards.sacredWndProc = true;
  guards.playWndProc = true;
}

const FOCUS_MESSAGES = { 0x6: 'WM_ACTIVATE', 0x7: 'WM_SETFOCUS', 0x8: 'WM_KILLFOCUS', 0x1c: 'WM_ACTIVATEAPP',
  0x21: 'WM_MOUSEACTIVATE', 0x86: 'WM_NCACTIVATE' };
let focusSeen = 0;
let activated = false;  // in the maintainer's play, whether the game has taken its one activation

// Each flip is a frame; a screenshot asked for is taken by the flip itself, from the back buffer (captureScreenshot,
// docs/re/window.md).
function installFlip() {
  Interceptor.attach(ADDRESSES.dxDriver7_flip, {
    onEnter() {
      this.driver = this.context.ecx;
      this.shot = false;
      if (state.shotsWanted > 0 && this.driver.add(DRIVER_SHOTS).readU32() === 0) {
        state.shotsWanted -= 1;
        this.shot = true;
        this.captured = this.driver.add(DRIVER_FRAMES_CAPTURED).readU32();
        this.driver.add(DRIVER_FRAMES_CAPTURED).writeU32(0);
        this.driver.add(DRIVER_SHOTS).writeU32(1);
        ADDRESSES.screenshotName.writeU8(0);
      }
    },
    onLeave(result) {
      state.frames += 1;
      runSchedule();
      state.flipError = result.toInt32();
      const time = now();
      state.flipTimes.push(time);
      if (state.flipTimes.length > 240) {
        state.flipTimes.splice(0, state.flipTimes.length - 240);
      }
      if (this.shot) {
        this.driver.add(DRIVER_FRAMES_CAPTURED).writeU32(this.captured);
        const file = ADDRESSES.screenshotName.readCString();
        send({ type: 'shot', file, frame: state.frames });
      }
    },
  });
  guards.dxDriver7_flip = true;
}

// The game's own end. Frida unloads the script in its own hook of ExitProcess, before any of the agent's, so the
// agent marks the end earlier: when WinMain returns, or when the C runtime's exit is called.
// The saves' window's Load (0x71CC90, at 0x71D41D), the main menu's new game and the network's start run
// cCommand_armaPlay::execute, its mode 1 a save's load from the slot at +8 (`GAME%.2d.PAK`), before the engine is made
// anew: the host's `load` tells by it that the load started, and which save it took (#3492).
function installPlays() {
  Interceptor.attach(ADDRESSES.armaPlay, {
    onEnter() {
      const command = this.context.ecx;
      state.plays = { count: state.plays.count + 1, mode: command.add(4).readU16(), slot: command.add(8).readS32() };
    },
  });
}

function installExit() {
  Interceptor.attach(ADDRESSES.WinMain, {
    onLeave(result) {
      state.exiting = true;
      log('INFO', `WinMain returned ${result.toInt32()}`);
    },
  });
  // The process's exceptions, the first ones logged with where they happened, so that a crash shows in the log before
  // the process goes; the game's own handlers still take them. Those of no kind Frida names (`system`) are raised on
  // purpose, at each start too (KERNELBASE's RaiseException).
  let exceptions = 0;
  Process.setExceptionHandler((details) => {
    if (exceptions < 20) {
      exceptions += 1;
      const module = Process.findModuleByAddress(details.address);
      const where = module === null ? `${details.address}` :
        `${module.name}+0x${details.address.sub(module.base).toString(16)}`;
      const memory = details.memory ? `, ${details.memory.operation} at ${details.memory.address}` : '';
      log(details.type === 'system' ? 'DEBUG' : 'WARN', `exception ${details.type} at ${where}${memory}`);
    }
    return false;
  });
  // The game or a library of its may end the process past the C runtime, as the full screen's way out does.
  Interceptor.attach(kernel32.getExportByName('ExitProcess'), {
    onEnter(args) {
      if (!state.ending) {
        state.exiting = true;
        log('INFO', `ExitProcess(${args[0].toUInt32()})`);
      }
    },
  });
  Process.attachModuleObserver({
    onAdded(module) {
      if (module.name.toLowerCase() !== 'msvcrt.dll') {
        return;
      }
      for (const name of ['exit', '_exit']) {
        Interceptor.attach(module.getExportByName(name), {
          onEnter() {
            state.exiting = true;
          },
        });
      }
    },
  });
  guards.exit = true;
}

// The game's log (logPrintf), formatted here, whatever its own LOG key says.
function format(text, stack) {
  let slot = 0;
  const word = () => stack.add(4 * slot++).readU32();
  return text.replace(/%([-+ #0]*)(\d+|\*)?(?:\.(\d+|\*))?(hh|h|ll|l|L|I64)?([diouxXcsSfFeEgGp%])/g,
    (whole, flags, width, precision, size, kind) => {
      if (kind === '%') {
        return '%';
      }
      if (width === '*') {
        width = String(word() | 0);
      }
      if (precision === '*') {
        precision = String(word() | 0);
      }
      let value;
      switch (kind) {
        case 'd': case 'i': {
          value = size === 'll' || size === 'I64' ? stack.add(4 * (slot += 2) - 8).readS64().toString()
            : String(word() | 0);
          if (precision !== undefined) {
            const negative = value.startsWith('-');
            value = (negative ? '-' : '') + value.replace('-', '').padStart(Number(precision), '0');
          }
          break;
        }
        case 'u': value = String(word() >>> 0); break;
        case 'o': value = (word() >>> 0).toString(8); break;
        case 'x': value = (word() >>> 0).toString(16); break;
        case 'X': value = (word() >>> 0).toString(16).toUpperCase(); break;
        case 'p': value = (word() >>> 0).toString(16).toUpperCase().padStart(8, '0'); break;
        case 'c': value = String.fromCharCode(word() & 0xff); break;
        case 's': case 'S': {
          const pointer = ptr(word());
          value = pointer.isNull() ? '(null)' : (kind === 'S' || size === 'l' ? pointer.readUtf16String()
            : pointer.readCString());
          if (precision !== undefined) {
            value = value.slice(0, Number(precision));
          }
          break;
        }
        default: {
          const number = stack.add(4 * slot).readDouble();
          slot += 2;
          const digits = precision === undefined ? 6 : Number(precision);
          value = kind === 'e' || kind === 'E' ? number.toExponential(digits)
            : kind === 'g' || kind === 'G' ? String(Number(number.toPrecision(Math.max(digits, 1))))
              : number.toFixed(digits);
        }
      }
      const pad = flags.includes('0') && !flags.includes('-') && kind !== 's' ? '0' : ' ';
      if (width !== undefined && value.length < Number(width)) {
        value = flags.includes('-') ? value.padEnd(Number(width)) : value.padStart(Number(width), pad);
      }
      return value;
    });
}

function installGameLog() {
  Interceptor.attach(ADDRESSES.logPrintf, {
    onEnter() {
      const time = Date.now();
      if (time - logWindowStart > 1000) {
        if (logSuppressed > 0) {
          log('WARN', `game log: ${logSuppressed} records dropped (over 2,000 a second)`);
        }
        logWindowStart = time;
        logInWindow = 0;
        logSuppressed = 0;
      }
      logInWindow += 1;
      if (logInWindow > 2000) {
        logSuppressed += 1;
        return;
      }
      try {
        const stack = this.context.esp;
        const text = stack.add(4).readPointer().readCString();
        const line = format(text, stack.add(8)).replace(/[\r\n]+$/, '');
        if (line.length > 0) {
          send({ type: 'game', message: line });
        }
      } catch (e) {
        log('WARN', `game log: ${e.message}`);
      }
    },
  });
  guards.logPrintf = true;
}

// --- The host's calls -----------------------------------------------------------------------------------------------

function frameStats() {
  const times = state.flipTimes;
  const last = times.length > 0 ? times[times.length - 1] : 0;
  const recent = times.filter((t) => last - t < 1000);
  let slowest = 0;
  for (let i = 1; i < recent.length; i += 1) {
    slowest = Math.max(slowest, recent[i] - recent[i - 1]);
  }
  const stale = times.length === 0 || now() - last > 1000;
  const fps = stale ? 0 : recent.length;
  return { fps, frame_ms: fps > 0 ? 1000 / fps : 0, slowest_ms: slowest };
}

function windowRect() {
  if (state.window === null || native.isWindow(state.window) === 0) {
    return null;
  }
  const rect = Memory.alloc(16);
  native.getWindowRect(state.window, rect);
  return [rect.readS32(), rect.add(4).readS32(), rect.add(8).readS32(), rect.add(12).readS32()];
}

rpc.exports = {
  // Installs every guard, before the game's first instruction; the host resumes the game only if all are in place.
  init(options) {
    Object.assign(config, options);
    const sacred = Process.findModuleByName('Sacred.exe');
    if (sacred === null || !sacred.base.equals(SACRED_BASE)) {
      throw new Error(`Sacred.exe is not at ${SACRED_BASE}: ${sacred === null ? 'not found' : sacred.base}`);
    }
    installHookGuards();
    installFocusGuards();
    installWindowGuards();
    installCursorAndDisplayGuards();
    installInputGuards();
    installDirectDrawGuards();
    installWindowProcedure();
    installFlip();
    if (config.muted) {
      installMute();
    } else {
      // A mute that a run killed past the agent's exit left in the mixer (#3944).
      sessionsMuted(false, 'as the agent loads');
    }
    installWorld();
    installPlays();
    installExit();
    if (config.gameLog !== false) {
      installGameLog();
    }
    setInterval(runSchedule, 10);
    state.lastBeat = Date.now();
    // The host's beats and this check both wait for the script's thread, which a load's flood of the game's log
    // through the hooks keeps from running for seconds (#3492): the time the check itself ran late is the
    // script's, not the host's silence, and the beats waiting behind it are counted as come.
    let lastCheck = Date.now();
    setInterval(() => {
      const now = Date.now();
      const late = now - lastCheck - 500;
      lastCheck = now;
      if (late > 500) {
        state.lastBeat += late;
        log('DEBUG', `the script's thread ran ${late} ms late: the heartbeat's wait put off as long`);
      }
      if (now - state.lastBeat > config.heartbeatTimeout) {
        end(4, `no heartbeat from the host for ${config.heartbeatTimeout / 1000} s`);
      }
    }, 500);
    return { guards, arch: Process.arch };
  },
  heartbeat() {
    state.lastBeat = Date.now();
  },
  // The process's audio session unmuted, before the host ends the game past its exit (#3944).
  unmute() {
    return sessionsMuted(false, 'before the host ends the game');
  },
  state() {
    return {
      window: state.window === null ? null : state.window.toString(),
      rect: windowRect(),
      frames: state.frames,
      flip_error: state.flipError,
      focused: (ADDRESSES.engineFlags.readU32() & INACTIVE) === 0,
      screen: screen(),
      cursor: [virtualInput.cursor.x, virtualInput.cursor.y],
      interactive: config.interactive,
      player_has_window: playerHasWindow(),
      refusals,
      muted: config.muted ? mute.sessions : null,
      plays: state.plays,
      ...frameStats(),
    };
  },
  screenshot() {
    state.shotsWanted += 1;
  },
  input(params) {
    sendInput(params);
  },
  ui(withTree) {
    return uiState(withTree === true);
  },
  choice() {
    return choiceState();
  },
  world(name, args) {
    return worldCommand(name, args);
  },
  trace(spec) {
    const group = GROUPS[spec.target];
    if (group !== undefined && spec.name === undefined) {
      return group.filter((name) => !traces.has(name)).map((name) => startTrace({ ...spec, target: name }));
    }
    return [startTrace(spec)];
  },
  untrace(name) {
    if (name === 'all') {
      const names = [...traces.keys()];
      names.forEach(stopTrace);
      return names;
    }
    const group = GROUPS[name];
    if (group !== undefined) {
      return group.filter(stopTrace);
    }
    return stopTrace(name) ? [name] : [];
  },
  traces() {
    return [...traces.values()].map((t) => ({ name: t.name, target: t.target.toString(), calls: t.count }));
  },
  presets() {
    return { presets: Object.keys(PRESETS), groups: GROUPS };
  },
  // The game closes as its window is closed, but for its Granny teardown: after creatures' deaths in the game (the
  // driver's `kill` or the game's own strikes alike) that teardown breaks the heap, and the end then hangs in
  // ntdll's heap or crashes past WinMain, so the call that makes it does nothing, and the process's exit frees
  // what it held (#3378, docs/re/window.md, "The game's end").
  close() {
    if (state.window === null) {
      return false;
    }
    if (state.grannyKept === undefined) {
      state.grannyKept = new NativeCallback(() => {
        log('INFO', "the game's Granny teardown left out at the quit");
      }, 'void', []);
      Interceptor.replace(ADDRESSES.grannyTeardown, state.grannyKept);
    }
    native.postMessageA(state.window, WM.CLOSE, ptr(0), ptr(0));
    return true;
  },
  // The script is unloaded: the host is gone, and the game goes with it, unless it is ending itself.
  dispose() {
    if (!state.exiting) {
      end(5, 'the agent is unloaded');
    }
  },
};
