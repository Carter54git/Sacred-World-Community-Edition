# The window, the focus and the frames

Recovered from the GOG `Sacred.exe` 2.28 with Ghidra 12.1.4 on 2026-10-21, for the original's driver (#448, #449, #450; docs/03 §3.8).
Status: **confirmed** on the code unless marked otherwise; "observed" marks what the driver saw in the running original on 2026-10-21.
Implemented in no module (generated from the code's citations of this note).

## The start

`WinMain` (`0x817B30`) first takes the named mutex `SACRED_INSTANCE`: if it exists, a message box says that the game runs already and the program ends.
It then reads `Settings.cfg` and the text table, and the words of its command line through `0x813A90`, which finds a word whole and logs it as `cmd: <word>` (observed).

Two words concern the window:

- **`win`**: the window is created with a size of zero instead of the screen's, and the keyboard hook below is not installed.
- **`tabblocker`**: without `win`, `0x810C70` installs a low-level keyboard hook (`WH_KEYBOARD_LL`, the procedure `0x810BC0`, the handle kept at `0x182ED68`), and `0x810CB0` removes it again at the end of the same block of `WinMain`, as a local object's destructor: the hook lives only between two calls, before the window exists (observed with the word: the call came, and the driver refused it).
  Without the word, as the GOG shortcut starts the game, no hook is installed at all.
  The "tabblocker" that swallows Win and Alt-Tab (docs/09 §2.1) therefore does not outlast its block in 2.28; whether another build keeps it is not known.

`0x813B90` registers the class `Sacred` (the styles `CS_VREDRAW | CS_HREDRAW | CS_DBLCLKS`, the window procedure `0x812BF0`, the arrow cursor, a black brush) and creates its one window: `WS_POPUP | WS_VISIBLE`, no extended style, at 0,0 with the size of the primary screen (`GetSystemMetrics` 0 and 1), then `ShowWindow` with `WinMain`'s `nCmdShow`.
With `FULLSCREEN : 0` the window ends up 1024 × 768 at its corner, and `dxDriver7::init` logs `windowed` (observed).

## The wait for the foreground

`sdk_FORCE_FG_WAIT` (`0x811440`) makes the window the foreground's, and `WinMain` calls it twice, after the window is created and after `initApp` (`0x815F70`): unless the window is minimized, it shows it (`SW_SHOW`), calls `SetForegroundWindow` until `GetForegroundWindow` returns the window, then `SetFocus` until `GetFocus` does, and updates it.
`WinMain` passes the timeout that the function takes for "none", so the wait has no end: a game that Windows does not let into the foreground, as one started from the background, spins there at a full core (observed: "Not Responding", 30 s of the processor in 40 s, while the driver's focus answers were wrong).

## The window procedure and the focus

The window procedure (`0x812BF0`; Ghidra has it as a label, not a function) first gives the message to the input method's object (`0x80C140` makes it), then handles:

| Message | What it does |
|---|---|
| `WM_CREATE` | (not read) |
| `WM_DESTROY` | logs `message: WM_DESTROY` (observed) and posts the quit with 0 |
| `WM_CLOSE` | logs, then `terminateApp` (`0x817580`): stops the threads and subsystems, destroys the display (`dxDriver7::~dxDriver7`), and, in full screen, restores the display mode (`ChangeDisplaySettingsA(NULL, 0)`); the window is then destroyed ("The game's end" below) |
| `WM_ACTIVATEAPP` | logs `WindowProc_engine(%d, %d) WM_ACTIVATEAPP`; active: clears the flag `0x20000` of the engine's flags word `0x182EE38` and calls `SetFocus` on its window; inactive: sets the flag; either way posts a sound event, and in full screen (the display's `+0x90` is 1) sets the display mode again |
| `WM_SETCURSOR` | hides the system's cursor (`SetCursor(NULL)`) and answers 1 |

The keys and the mouse are in "The input" below.
The message loop of `WinMain` waits with `WaitMessage`, takes the window's messages with `GetMessageA` and ends when it fails; `WinMain` then returns, and with it the program (observed: 0 after `WM_CLOSE`).

**The focus's effect.**
The render thread (`cEngine::renderThread::run`, `0x60E350`) tests the flag `0x20000` at the top of every loop: while it is set, it skips its whole frame, the world's updates it runs as well as the drawing and the flip, and sleeps 100 ms instead.
The simulation thread (`cEngine::simThread::run`, `0x60F060`), which only measures its own time between sleeps, does not read it.
So the game stands still without the focus rather than spinning, and it draws and moves again when `WM_ACTIVATEAPP` comes back active.
A window that is never activated never receives the inactive message, and the flag stays clear (observed: the driver's window, opened without activation and to the right of every monitor, drew 47 frames a second for a minute while another program had the foreground).
Full screen, each `WM_ACTIVATEAPP`, active or not, costs more (observed 2026-10-22 through dgVoodoo2, #551): the log's `- restoreSurfaces`, the display mode set again (`SetDisplayMode` 1024 × 768), `- flushTextures` with `cResourceMgr::disposeAll()` and `- flushModels` with `cGrannyModelManager::flushCache()`; a run that turned each deactivation into an activation ended by itself after the second such round.
Full screen, the process holds the cursor in the game's screen, `ClipCursor(0,0,1024,768)` as the game is activated (and `ClipCursor(NULL)` now and then while it is not, by whom is not read), and the game moves it with `SetCursorPos` in its own pixels (observed, #551).

## Two window procedures

The procedure above serves the menus.
A game is started or loaded by `cCommand_armaPlay::execute` (`0x7561E0`), which posts the message `0x8002` to the window (its `wParam` 1 or 4 for a load, else a new game); the menus' procedure, on `0x8002`, puts a second procedure in its place (`SetWindowLongA` with `GWL_WNDPROC`, `0x811A20`) and makes the engine, `cEngine` at `0xAD6EF8` (`0x60D6C0`).
The second procedure serves the game: it handles `WM_ACTIVATEAPP` as the first does (the same log, the same flag, `SetFocus`), and the keys and the mouse of its own (below); it puts the first back (`0x81290C`) when the game ends.
Observed: every message of a game, the clicks of the menu over it among them, comes to `0x811A20`.

## The input

The game reads its input in three ways (observed with the driver's own messages, and in the code):

- **The key's state**, polled: `GetAsyncKeyState` (39 calls, docs/01 §4.5) for the keys the game holds, the zoom's keypad `+` and `-` without Shift among them (`cEngine_handleZoomInput`, `0x60DD20`), the left button in the render thread, and Escape, Space and the buttons that end a video (`0x6A0EA0`); `GetKeyState` and `GetKeyboardState` are imported as well.
- **The keys' messages.**
  In the menus' procedure, `WM_KEYDOWN` only keeps the modifiers (`0x182EE70`: Shift `0x3`, Control `0xC`, Alt `0x30`) and gives Escape to the menu (`0x6A1660`, `0x6A1FB0`), but for one language (the language index 5) that types through `ToAscii`; `WM_KEYUP` clears the modifiers, takes a screenshot on Print Screen (`dxDriver7_startCapture`, `0x648660`), and posts every other key but Escape as an event of the game's kernel (`sdk_SACRED_KERNEL_GET`, `0x808E50`, and `sdk_SACRED_KERNEL_RECV`, `0x8092F0`).
  In the game's procedure, `WM_KEYDOWN` translates the key into the game's own code (`0x65DD10`: the arrows, the function keys, the keypad and the modifiers to codes from `0x100` on, letters and digits as they are, the rest 0), keeps the modifiers (`0x182EE6C`), and posts a few keys of its own (Tab, the arrows, the digits with Control); `WM_KEYUP` posts every key with its character (`0x65E130`, Shift and Control taken into account).
  The game's codes of the function keys are F1 `0x10F` to F12 `0x11A`; the keypad's `*` is `0x12E`.
- **The game's keys** (`cEngine_receiveEvent`, `0x618090`, read 2026-10-30, #1536).
  On a key's release (the event of its code, its flag's bit 0 clear; **hypothesis**: the release's, as the latch of Space that this event clears and the character's sets tells): F1 to F12 go to the interface's windows, the hidden ones too (the spells page's F1 to F6, docs/re/arts.md); F9 saves the quick save where the interface allows it, F8 loads it outside a network game, and Space clears its latch.
  That branch ignores `cUI_Manager_receiveEvent`'s (`0x757840`) return value, so F9 and F8 bypass `cUI_EscMenu` (`+0xB0`), `cUI_BusyDlg` (`+0x144`), `cUI_Savegame` (`+0xAC`) and `cUI_Options` (`+0xBC`), whereas Control+Z, Control+X and S on the character branch are swallowed while those modal windows show (`0x6BBA80`, `0x757840`; **confirmed** by code).
  On a character (its flag's bit 0 set), once the interface's windows have not taken it, by the character in upper case: Space, Q, W, E, R and B the potions (docs/re/inventory.md, §7); then without Control the key under Esc the console (where the build allows it), Esc, A the collect of the items about the hero (refused in a network game within 100 of its last), P the pause outside a network game, and the keypad's `*` the zoom back to 1; with Control, B a screenshot, F the toggle at `0x182EE38`, X the quick load and Z the quick save.
  The zoom's keypad, polled while the game's time runs and no Shift is held (`cEngine_handleZoomInput`, `0x60DD20`, read 2026-11-01, #1596): `+` adds −1.5 times the frame's time to the zoom (`cWorldView_addZoom`), `-` +1.5; then, every frame, a zoom other than 0.5, 1 and 2 goes on by 2.5 times the frame's time (half that at 1 and below) away from the last of the three it stood at until it reaches the next, which it is set to.
  **Seen** 2026-11-01: `-` held for half a second came to 2; P showed the pause's window `DEFAULT_BUSYDLG` (#1687); F and C the inventory's windows on their combat arts' and combos' pages, again closing them; O the options' window.
  Since #1596 the game follows F, C and the keypad's zoom (`inventory::toggle`, `iso::zoom_keys`), the settling left out as the wheel's (docs/decisions/interface.md, "Zoom kept between its steps"), since #1687 P and its window (`busy_dialog`, docs/re/menus.md, "The busy dialog"), and since #2340 O and the options' window (`options`, docs/re/menus.md, "The options window").
  The game has no key that toggles walking and running: its moving action (`0x4F4770`, at `0x4F5193` and `0x4F6155`) makes a hero's run (gait 2) a walk (1) at every step while Shift is held, and its walk a run once Shift is let go, a horse its player rides too.
  Since #1536 the game follows it (`hero::pace`), its R no longer toggling the gait; **seen** in the game: the hero walked while Shift was held and ran again once it was let go.
- **The characters**: `WM_CHAR` is posted as an event in both procedures; the menus, the text fields and the game's keys take their letters from it, Escape too (its character 27): with `WM_KEYDOWN` and `WM_KEYUP` alone, Escape opens nothing in the game (observed), with its `WM_CHAR` it opens the menu over the game.

The mouse's messages read the cursor themselves: `getClientCursorPos` (`0x66E280`) takes `GetCursorPos` less the corner of the window's client area (`ClientToScreen` of 0,0), into `0x182EE10`/`0x182EE14` (the previous position at `0x182EDB0`); `lParam` is not read.
`WM_LBUTTONDOWN`, `WM_LBUTTONUP` and the right button's, their double clicks, and `WM_MOUSEWHEEL` (its turn, `wParam`'s high word) are posted as mouse events of the kernel; the middle button is not handled.
The UI thread (`cUI_Manager::runThread`, `0x757060`), which draws the menus and flips for them, also skips its frames while the application is inactive, as the render thread does.

**The mouse's two points** (**confirmed** by code and by probes of the maintainer's real clicks and the driver's, 2026-10-28, #1340).
The mouse object (`cMouse`, `0x654F60`, the instance at `0xCDDB5C`) keeps the cursor's point at `+0x04` and `+0x08` and the point before it at `+0x0C` and `+0x10`.
`cMouse_setPosition` (`0x6554E0`) copies the point into the point before, then takes the new one; in a game only the play's procedure calls it, on `WM_MOUSEMOVE` (`0x8123E0`), and the buttons' messages read the cursor for their event without moving the mouse object (`0x81230F`).
A press reaches the interface as one mouse event (kind 2) that carries the press's point, its sub-kind 0 for the left button and 2 for the right; no event of a release reaches the items' page.
The items' page (`0x6C0150`) does not test the event's point: it takes the point before, less the held item's offset (`0x655810`), and tests the grid's cell there (`0x5D9D60`); a tooltip's links, below, test the event's own point.
A real mouse sends many small moves before a press, so the point before lies within a pixel of the press (seen); a single move before a press leaves it where the cursor was before, and the click lands there.
What the cursor holds is at `+0x68`: its kind (1 an item) and, at `+4`, the item's id.

## The interface's controls

The interface's manager (`cUI_Manager_instance`, `0x756F40`, the instance at `0x17EEBBC`) holds the game's windows in its fields from `+0x80` to `+0xD8`, those that `cUI_Manager_isCursorOverUi` (`0x75AA90`) tests: the taskbar `+0x80`, the inventory `+0x84`, the equipment `+0x88`, the portraits' column `+0x9C`, the character's statistics `+0xA0` (seen); the blacksmith `+0x8C` (seen), the merchant `+0x90`, the town stash `+0xC0` (`UI_WND_CHEST`) and the players' trade `+0xD8` (`UI_WND_TRADE`), as `cUI_Manager_createGameWindows` stores them (`0x75A07F`, `0x75A220`); the main menu at `+0x130`; others in a vector at `+0x124`; the control that takes the keyboard's text at `+0x148` (`0x75AF80`).
A control (`cUI_Control2`, `0x731B00`) has its flags at `+0x10` (bit 0 shown), its place against its parent's at `+0x24` and `+0x28`, its width and height at `+0x2C` and `+0x2E` (16 bits each), its name at `+0x30` (32 bytes) and its parent at `+0x50`; `cUI_Control2_getAbsoluteRect` (`0x732350`) adds its parents' places.
A window (`cUI_Window2`) keeps its children in a vector at `+0x78` (`cUI_Window2_addChild`, `0x727890`).

Many windows keep controls of theirs apart from their children, in their fields, in vectors of their own or embedded in their objects, and draw and press them by their own code, as these notes tell:

- the main menu's items and the choice's panel (docs/re/menus.md, "The main menu's controls", "The choice's controls");
- the bar's slots and belt and the column's entries (docs/re/interface.md, "The bar's controls", "The portraits' column (`cUI_Mercenary`)");
- the inventory's tab sheet, its pages' grounds and combos' slots, and the equipment's slots (docs/re/inventory.md, §2 and §4);
- the statistics window's buttons and backgrounds (docs/re/character.md, "The window (`cUI_StatisticsChar`, `UI_WND_STATS_CHAR`)").

A control's name is what its making or the setter `0x732770` writes at `+0x30`, nothing clearing the 32 bytes before:

- the making with a name (`0x731B00`) copies it by `strncpy` of 31 bytes, zeros after a shorter name, and never writes `+0x4F`;
- the setter copies a name by `strncpy` of 32 bytes;
- the default making (`0x731A60`) sets the flags, the place, the size and the parent to 0 and writes nothing at `+0x30`, so that the 32 bytes keep what the heap's block held: `operator new` (`0x849842`) clears nothing.

`cUI_Control2`'s table (`0x897488`) is written by these two makings and its destructor (`0x731BF0`) alone, so every control is made through one of them.
The default making's callers are three classes' makings:

| Class | Its making | The name it is given | Its name written |
|---|---|---|---|
| `cUI_NetPortrait` | `0x6D86C0`, through `cUI_Window2`'s default making `0x724750`, whose one caller it is | `UI_WND_NETPORTRAIT`, with a rectangle and the flags 5, by the manager (`0x75A103`–`0x75A127`); the making drops all six words (`RET 0x18`) and sets its flags to 1 (`0x732550`) | never |
| `cUI_DigitEdit` | `0x7361E0`, through `cUI_EditControl`'s `0x7370D0`, whose one caller it is | `DEFAULT_DIGIT_EDIT`, which `0x7370D0` drops | never |
| `cUI_Frame` | `0x73A7A0`, `0x73A8A0` | its caller's, or `UI_FRAME_UNNAMED` | at once, by the setter |

- No call of the setter names the net portrait or a digit edit (**hypothesis**: a scan of its 59 calls found none whose 16 bytes before it hold the manager's `+0xCC` or a digit edit's field, `cUI_Trade`'s `+0x4B8`, `cUI_NetLan`'s `+0x4BB8` or `cUI_NetLobby`'s `+0x5504`).
- The net portrait's 32 bytes change from game to game: in two new games they held the names `BUTTON` and `UI_WND_NETACCOUNT`, zeros after them and other bytes at `+0x4E` and `+0x4F` (**seen**, docs/re/evidence/window.md, "The net portrait's name bytes").

A tooltip's window (`cUI_Tooltip`, `UI_WND_TOOLTIP`), the first window of a new game and the tutorial's tips among them, draws its buttons as green words of its text, not as controls: up to four links of 20 bytes from `+0x2180`, each the index of the scripts' function it runs, its place against the window's (`+0x04`, `+0x08`) and its width and height (`+0x0C`, `+0x0E`).
A press inside a link (`0x6E74E0`, at the event's own point) runs its function by its index (`0x499DA0`, through the runner `0x46BA90`, after the creature event `0x10C` to the objects 1 to 16) and posts `(9, 0x5D)` (`0x67ED45`, stopping any active voice-over via `0x693FB0` with no click sample, **confirmed** by code).
A press elsewhere inside the window is taken and goes no further.
The functions' names are the records of `0x54` bytes from `sdk_TRIGGER_NAME_BEGIN` (`0xAAB708`), a name each, by the index.
Seen on the Daemon's first window (2026-10-28): its OK runs `Tutorial_Trigger` and its Skip Tutorial `btn_Deamonstart`, which then runs `TT_KEINEMEHR`.
A tooltip's window stays listed as shown under the menu over a game, which is drawn without it, and takes none of the menu's presses: with a hero's first window open, the menu's Continue, which lies inside the window's rectangle, closes the menu, and its Save Game does nothing because no save is made while the window shows (**seen** 2026-11-18, #2877; docs/re/netscript.md, "The talk's own end, and the world meanwhile").

### A press's way through the windows

The manager's input (`cUI_Manager_receiveEvent`, `0x757840`) offers an event to its windows one after another, each by its input (its table's `+0x10`), and stops at the first that returns non-zero, the event then taken (`0x758CEB`).

- While the word at `0x9EC530` is not 0, every event is taken before any window sees it.
- While bit 7 (`0x80`) of the manager's flags (`+0x08`) is set, every key and mouse event (the kinds 1 to 4) is taken so.
- The busy dialog (`+0x144`, `cUI_BusyDlg`) is offered every event first, shown or hidden; while it is shown it takes every key and mouse event, whatever its input returns.
- Once the busy dialog has taken an event, no other window is offered it: each branch below tests the taken byte first (`0x757B6C`, `0x757BA9`, `0x757C48`).
  **seen**: under the pause's dialog a press on the bar's `UI_TB_INVENTORY` opened nothing (docs/re/evidence/window.md, "The busy dialog's buttons by its mode").
- While bit 4 (`0x10`) of the flags is set in a game, an event goes to the menu over a game (`+0xB0`) and then to the vector `+0x124` alone.
- Before a game (bit 0), it goes to the main menu (`+0x130`, `cUI_MainMenu`), the hero's choice (`+0x134`, `cUI_Character`), the options (`+0x138`, `cUI_Options`), the saves (`+0x13C`, `cUI_Savegame`) and the network's window (`+0x140`, `cUI_Network`), in this order.

In a game (bit 2), the first of these windows found shown (`0x75893C`–`0x758A9D`, in the table's order) has the event offered to its row's windows alone:

| Shown | Offered, in order |
|---|---|
| the saves (`+0xAC`, `cUI_Savegame`) | `+0xAC`, `+0xB0` |
| the hero's window (`+0xD0`, `cUI_Character`) or the options (`+0xBC`, `cUI_Options`) | the one shown, `+0xB0` |
| the menu over a game (`+0xB0`, `cUI_EscMenu`) | `+0xAC`, `+0xD0`, `+0xB0` |
| the world map (`+0x94`, `cUI_Megamap`) | the vector `+0x124`, `+0x94`, `+0xAC`, `+0xB0` |
| the purchase (`+0xB4`, `cUI_Purchase`) | `+0xB4`, `+0xB0`, the event taken whatever they return |
| the horse's window (`+0xC4`, `cUI_Horse`) | `+0xC4`, `+0xB0`, a mouse event taken whatever they return |

With none of them shown, the event goes to the windows of the vector `+0x124` from first to last (`0x7577E0`), then to the players' trade's accept (`0x6EC540`: the object at `+0x110`, its rectangle at `+0x114` to `+0x11E`, tested at the mouse's point), then to the fields in this order (`0x758B1E`–`0x758CC4`):

| Order | Field | Class |
|---|---|---|
| 1 | `+0xA8` | `cUI_Diary`, the quest book |
| 2 | `+0xA0` | `cUI_StatisticsChar` |
| 3 | `+0xC8` | `cUI_NetworkInfo` |
| 4 | `+0xD8` | `cUI_Trade` |
| 5 | `+0x80` | `cUI_Taskbar2` |
| 6 | `+0x84` | `cUI_Inventory3` |
| 7 | `+0x88` | `cUI_Equipment` |
| 8 | `+0x9C` | `cUI_Mercenary` |
| 9 | `+0x98` | `cUI_OverviewMap` |
| 10 | `+0xA4` | `cUI_Console` |
| 11 | `+0x90` | `cUI_Merchant` |
| 12 | `+0x8C` | `cUI_Blacksmith` |
| 13 | `+0xD4` | `cUI_Cube` |
| 14 | `+0xB4` | `cUI_Purchase` |
| 15 | `+0xB8` | `cUI_Master` |
| 16 | `+0xB0` | `cUI_EscMenu` |
| 17 | `+0x94` | `cUI_Megamap` |
| 18 | `+0xAC` | `cUI_Savegame` |
| 19 | `+0xBC` | `cUI_Options` |
| 20 | `+0xD0` | `cUI_Character` |
| 21 | `+0xC0` | `cUI_Chest` |
| 22 | `+0xC4` | `cUI_Horse` |
| 23 | `+0xCC` | `cUI_NetPortrait` |

- So the statistics window is offered a press before the equipment and the bar, and the trade before the bar, whatever their fields' order.
- `cUI_Manager_isCursorOverUi` (`0x75AA90`) asks only whether a window shown holds the point; its order decides nothing.
- **seen**: presses on the bar, the combos' page and the equipment went to the busy dialog, a tooltip's window of the vector, the statistics window once shown, the trade, the bar, the inventory and the equipment in this order (docs/re/evidence/window.md, "A press at the bar, the combos' page and the equipment").
- **seen**: a release that none took went on to the overview map, the blacksmith, the cube, the master, the world map and the stash, in this order (docs/re/evidence/window.md, "A press at the bar, the combos' page and the equipment").

### A press within a window

`cUI_Window2`'s input (`0x726FF0`) takes nothing itself:

- it first gives the event to `cUI_Control2`'s (`0x731CE0`), which acts on the named events of the interface alone (`0x11` show, `0x12` hide, `0x13` toggle, on the flags) and never on a press;
- without bit 2 (`0x4`) of its flags it returns not taken;
- a named event (the category `0x10`) goes to every child, unless it names the window itself;
- a key goes first to the window's own keys: Tab moves the focus (`0x724B70`), Esc and Enter go to its table's `+0x34` and `+0x38` while it is shown;
- any other event, and a key not taken, goes to every child of its vector `+0x78`, from first to last (`0x7270DF`–`0x7270F9`), and the window returns whether any child took it.

The children's loop does not stop at a taker: every child is offered the event, so two children that hold the point both act on a press.
The loop tests neither the point nor the children's flags, which each child's own input tests.
Bit 0 (shown) is not tested: a hidden window whose bit 2 is set offers a press to its children all the same.
**seen**: the hidden busy dialog, trade, overview map, blacksmith, cube, master, world map and stash offered presses to their children, every one of which was a `cUI_Static2` (docs/re/evidence/window.md, "A press at the bar, the combos' page and the equipment").

A control takes a press by its class's input (its table's `+0x10`):

| Class | Its input | Takes |
|---|---|---|
| `cUI_Control2` | `0x731CE0` | nothing |
| `cUI_Static2` | `0x753A80` | nothing: it returns 0 |
| `cUI_Frame` | `0x73AD40` | nothing: it returns 0 |
| `cUI_Window2`, `cUI_TextLines` | `0x726FF0` | what its children take, with its bit 2 set |
| `cUI_Button2` | `0x72B560` | with bit 2 set, a press of the left button (0) that its point test holds, and a release that it holds |
| `cUI_RadioButton2` | `0x72CB60` | with bit 2 set, a press inside one of its buttons (its vector `+0x80`) |
| `cUI_StaticText64` | `0x754390` | with bit 2 set and a command at `+0x98`, a press inside it, which runs the command |
| `cUI_StaticText64FX` | `0x754D30` | with bit 2 set, a press inside it; it runs its command `+0x88` but in its sub-kind 3 |
| `cUI_Listbox2` | `0x74FBA0` | while shown, what its scroll bar (`+0x78`) takes, then a left press inside its rows unless its bit 25 (`0x2000000`) is set |
| `cUI_Scrollbar` | `0x752A60` | with bit 2 set, a left press inside it |

- A button's press plays its sound (`0x6770E0`), toggles its bit 4 (`0x10`, pushed) and runs its command, `+0x88` where the bit was clear and `+0x8C` where it was set.
- The point test of `cUI_Control2` (`0x732420`, the table's `+0x1C` of `cUI_Static2` and `cUI_Button2` too) holds a point from the control's absolute left to its left plus its width and from its top to its top plus its height, both edges included; it tests no flag.
- **seen**: the bar's children were offered a press at (416, 722) in their vector's order, its housing's `cUI_Static2` (397, 680, 231 × 87) first, and `UI_TB_INVENTORY` (`cUI_Button2`, 399, 705, 34 × 34) took it, the buttons after it offered it too (docs/re/evidence/window.md, "A press at the bar, the combos' page and the equipment").

### The windows' own controls

A window that keeps controls apart offers a press to them by its own input, before or after its children and in the order that the list tells:

- the bar (`cUI_Taskbar2`, `0x6E1BC0`): its children first; then, with bit 2 set, a press over the bar's shape while the cursor holds something (`0x6DFD60`), the art slots (`+0x178`), the weapon slots (`+0x164`), the points' "+" (`+0x18C`) and, while the belt shows, the potions (`+0x258`); the flasks (`+0x604`) and the clips take none (docs/re/interface.md, "Input (`0x6E1BC0`, `0x6DFD60`)");
  a slot is tested only while its flag 1 is set, and the first that holds the point ends the bar's own part; where the "+" holds the point, its own input answers for the bar;
  else, while the setting `SHOWPOTIONS` is not 0 (`0x81B280`, at `0x6E1FC2`), every potion whose point test holds takes the press, whatever its flags;
- the portraits' column (`cUI_Mercenary`, `0x6D6C70`): no child is offered; while it is shown, the hero's horse's button (`+0x1D4`), the hero's portrait (`+0x158`, the right button alone, `0x6D60E0`) and the followers' portraits (`+0x158 + 0x194·k`, k 1 to 4); its rings, bars and bonuses take none;
- the inventory (`cUI_Inventory3`, `0x6C61C0`): its children first; then its tab sheet (`+0x154`), whose answer stands for the window's; then, where nothing took it, a left press on the sort button (`+0x158`), which sorts on the items' page alone and is taken whatever page is selected;
- the tab sheet (`cUI_TabSheet`, `0x729770`), a control: it offers the event to its tab control (`+0x78`) alone, with its bit 2 set;
- the tab control (`cUI_TabControl`, `0x728350`): a left or right press inside a tab's picture (the entry's `+0x10`), its rectangle moved 4 pixels down, selects that page (`0x729260`) and is taken; else the selected page (the entry's `+0x14`) has it;
- the combos' page (`cUI_ComboTab`, `0x6BF420`): no child is offered; with its bit 2 set a press inside the page is taken, and a left press on a slot (`+0x154`, four) acts on it (docs/re/arts.md, "The combos page");
- the spells' page (`cUI_SpellTab`, `0x6C1F30`), the items' page (`cUI_InventoryTab`, `0x6C0150`) and `cUI_StatsTab` (`0x6DDCB0`): no child is offered; the spells' page's grounds take none (docs/re/arts.md, "The spells page"; docs/re/inventory.md, "The clicks on the items' page (`0x6C0150`)");
- the equipment (`cUI_Equipment`, `0x6B6690`): its children first; then, with bit 2 set, every press inside its rectangle is taken (docs/re/inventory.md, "The clicks on the equipment window (`0x6B6690`)");
  a left one takes the mouse's own point (`0x655850`, `0x655860`) for the event's, and the first of its 32 slots' fields (`+0x15C` to `+0x1D8`) that holds a control whose point test holds it acts, shown or not: no flag is tested (`0x6B685D`–`0x6B688E`);
  else the smith's button (`+0x258`) acts for the Dwarf with the skill 33; its static `+0x1DC` takes none;
- the statistics window (`cUI_StatisticsChar`, `0x6A6110`): its children first, a taker ending it; then, while it is shown, its close button (`+0x210`) alike;
  then a press inside its rectangle goes to its header (`+0x154`), then to the skills' button's place at x 680 to 780 and y 50 to 70, which toggles the header's bit 4, either taking it (docs/re/character.md, "Spending the points (`0x6A6110`)");
  then the first "+" shown (`+0x2CC`, eight, `0xBC` bytes apart) whose point test holds acts on it and leaves it not taken, but where it calls `0x580E90`;
  elsewhere it takes a press only at the gold's line (docs/re/inventory.md §8); its buttons from `+0x8AC` and its backgrounds take none;
- the main menu (`cUI_MainMenu`, `0x7125B0`): its children first; then, while it is shown, the credits' cancel (`+0x18C`) and the labels of its page (the vectors `+0x158`, `+0x164`, `+0x170`), the first taker stopping;
- the menu over a game (`cUI_EscMenu`, `0x6BBA80`): its children first; then, with bit 2 set and while it is shown, it takes every event wherever its point lies (`0x6BBBB1`), a left press first going to the button embedded at `+0x168` by its rectangle and to each item of its vector `+0x158` by the item's own input;
- the busy dialog (`cUI_BusyDlg`, `0x721380`): its children first; then, while it is shown, a left press goes by its mode (`+0x154`, docs/re/menus.md, "The busy dialog") to its first button's own input (`+0x238`) in the modes 1, 3, 7 and 8, then to its second's (`+0x17C`) in the modes 2, 3, 5, 6 and 8, the first taker hiding the dialog and running its reaction (`0x7210E0`);
  then, shown in the modes 5 and 6, a left press inside a row whose bit of `+0x170` is set (the bit k of the row k in the mode 5, k + 14 in the mode 6) is taken, and runs the reaction 4 with that bit's number where it is 0 to 20 or 27: 13 rows, 14 in a network game, down the dialog's rectangle (`+0x158`, `+0x15C`, its width `+0x160`), each as high as the font's `A` and 4 apart;
  then, where `+0x640` is set (the mode 9), the control at `+0x3BC` is offered the event (**hypothesis**: a list's scroll bar, by the log's `lbxScroll` of the layout `0x722500`);
- the hero's choice (`cUI_Character`, `0x70EE60`): its children first; then its panel's controls and its pedestals (`+0x1B4`, eight) (docs/re/menus.md, "The choice's controls");
- a tooltip's window (`cUI_Tooltip`, `0x6E74E0`): its children first; then its links, and a press elsewhere inside it is taken.

- A window's children may lie outside its own rectangle, the one that its own code tests: the statistics window's background static (656, 306, 256 × 256) reaches into the equipment (656, 388) below the window's rectangle (656, 0, 256 × 388), and as a static takes nothing there.
- **seen**: a left press on the combos' page's first slot at (64, 452) was taken by the page, its slot 0 acting, the page's backgrounds never offered it, and the cursor then held a combo (docs/re/evidence/window.md, "A press at the bar, the combos' page and the equipment").
- **seen**: a left press on the equipment's helmet's slot at (784, 426), under the statistics window's background, was refused by the statistics window and taken by the equipment, its slot 0 acting (docs/re/evidence/window.md, "A press at the bar, the combos' page and the equipment").
- **seen**: a left press at (100, 100), outside the menu over a game's rectangle (380, 284, 264 × 200), went to the menu's left press and was taken, its release too (docs/re/evidence/window.md, "A press beside the menu over a game").
- **seen**: under the pause's dialog, in its mode 7, a left press on the second button's place (474, 400, 76 × 37), which the button's flag 1 leaves listed but the dialog does not draw, did nothing, and one on the first button resumed the game (docs/re/evidence/window.md, "The busy dialog's buttons by its mode").
- **seen**: a left press on the helmet's slot whose flag 1 the driver had cleared, the slot then not drawn, reached the equipment's slot 0 and changed its item (docs/re/evidence/window.md, "A hidden equipment slot").
- **seen**: with `SHOWPOTIONS : 0` in `Settings.cfg` the belt was not drawn, its ten buttons kept their flag 1, and a left press on the first slot's place found the belt hidden and sent the engine no event `0x17`; with `SHOWPOTIONS : 1` the same press sent it (docs/re/evidence/window.md, "The belt hidden by its setting").

### Open

- What sets the manager's bit 4 (`0x10`) other than its own named event, and what the word at `0x9EC530` is.
- The inputs of `cUI_EditControl` (`0x737AC0`) and `cUI_Combobox` (`0x730280`), not read.
- Whether the menu over a game's button embedded at `+0x168` (its log names it the exit button, `0x9E0AE8`) is drawn and where.
- What keeps the equipment's input from taking the presses inside its rectangle while the window is hidden: past its show's test it tests its bit 2 alone (`0x6B67D5`), and the hidden busy dialog kept its bit 2.

## The program's screen

What the driver reports as the screen (observed on the main menu, a new game, the menu over it, the tutorial's windows, saving and loading):

- **the menus** before a game: no engine (`0xAD6EF8` is 0);
- **loading**: the engine's state (`+0x54`) has `0x10000`, while the render thread draws the loading screen (`dxDriver7_drawLoadingScreen`); on this machine a new game or a load comes in less than a second, and the state is rarely seen;
- **the game's time standing**: the first byte of the game's timer (`0xCD7A4C`, made by `0x6413E0`; the render thread updates the hero only while it is 0, `cEngine_handleZoomInput` zooms only then) is set while the menu over a game is open, the saves' list too, and while a window of the tutorial waits (observed); the first window of a new game does not stop it;
- **the game** otherwise.

## The menus that the driver clicks

Observed on 2026-10-21 (the window's pixels, 1024 × 768; the host's `new-game`, `save` and `load`):

- The main menu: Ancaria Campaign, Underworld Campaign, Multiplayer, Options, Load Game, Extras and Quit, centred, one under another; it takes clicks a few seconds after it first appears.
- The Ancaria campaign's hero choice: eight figures, left to right the Gladiator, the Seraphim, the Daemon, the Dwarf, the Wood Elf, the Battle Mage, the Dark Elf and the Vampiress; the one clicked lights up and gives its name to the name's field below (the name is the class's until typed); the difficulty's drop-down list offers the levels the hero has unlocked (bronze and silver to a new hero, **seen**; docs/re/fight.md, "What opens the levels", #1747); Import, Back and Start Game.
- A new game opens on a window with OK and Skip Tutorial, centred, of a height that depends on the class's text (its buttons 573 pixels down for the Dwarf, 624 for the Seraphim, 497 for the Daemon); Enter is its OK; after OK the tutorial's first tip has OK and No more Tips, its buttons 462 pixels down.
  These are a tooltip's links (above): the host's `ui` lists them by their functions, and `ui press` presses one.
- Escape in a game opens the menu over it: Options, Save Game, Export, Quit, Continue.
  Save Game opens the saves' list, which also loads (the main menu's Load Game opens the same list with Save greyed): the quick save (`GAME00.PAK`) in a box of its own above the list, then the other saves in the order of their files' names, then one empty row, three rows shown and arrows to scroll a row at a time (the list keeps where it was scrolled); a row has a picture, the name's field (`<empty>` until a name is typed, and a typed name goes after what the field holds), the file's name and the date.
  Load and Save ask "OK" or "Cancel" when a save would be loaded or overwritten.

## The frame and the screenshot

`dxDriver7::flip` (`0x645E40`, the driver in `ECX`; the one driver is also at `sdk_DXDISPLAY`, `0xCDCA1C`) ends every frame of the render thread.
In a window it copies the back buffer (`+0xBC`) to the primary surface (`+0xB8`) within the window's rectangle (`Blt`), restoring the surfaces when they are lost; in full screen it flips them.
The copy takes the window's client rectangle in the screen's pixels for its source as well as its destination, so it holds only for a window of 1024 × 768, the back buffer's size (observed 2026-10-22, #551: a window that dgVoodoo2 made 3840 × 2160 gave both rectangles `0,0,3840,2160`, and every copy failed with `DDERR_INVALIDRECT`, the window black).
Full screen, the game takes DirectDraw's cooperative level with the flags `0xC11` (`DDSCL_FULLSCREEN`, `DDSCL_EXCLUSIVE`, `DDSCL_MULTITHREADED`, `DDSCL_FPUSETUP`) and sets the display mode to 1024 × 768 (observed, #551).
In a window it takes `0xC08` (`DDSCL_NORMAL`, `DDSCL_MULTITHREADED`, `DDSCL_FPUSETUP`): the two calls of `SetCooperativeLevel` side by side at `0x6451FF` and `0x64522A` (read 2026-10-23, #589).
With `DDSCL_FPUSETUP` Direct3D leaves the x87 unit's precision as it finds it; `WinMain` sets 24 bits on the main thread alone, and the render thread, which runs the world's frame, keeps 53 (measured, #589; docs/04, "Open questions").
A window outside every monitor still draws its back buffer (observed: the copy to the screen goes nowhere, and the flip reports no failure).
A locked desktop stops the frames (observed 2026-10-22 through the system's D3D7, #546): the surfaces are lost at the lock, the flip is not reached and the frames counted stand until the lock ends.
About 15 s after the unlock the scene's begin and end restore the surfaces (the log's `dxDriver7::BeginScene() surface restored`, then `EndScene()`'s complaint that the surface is gone), and the frames go on; the day's clock, which follows the wall clock, has moved on by the lock's length.
Through dgVoodoo2 (D3D7 → D3D11) the surfaces are not lost and the frames go on through a lock (docs/03 §3.8).

Before the copy, the flip takes screenshots: the driver's `+0xA8` counts the frames still to capture and `+0xAC` the frames captured.
When `+0xA8` is set, the flip locks the back buffer and calls `captureScreenshot` (`0x6487D0`) with its pixels and pitch:

- with `+0xA8` 1 and `+0xAC` 0, a single shot: the first name `.\Capture\shot%.4d.tga` that does not exist yet (formatted into `0xCDC918`), 1024 × 768 at 32 bits, 3,145,746 bytes, written at once; a thread of its own (`0x648430`) then writes a JPEG of it beside it (observed: `shotNNNN.jpg`);
- with a larger count, a run of frames into a mapped file (`vidobj`), written out afterwards as `.\Capture\cap%.4d.tga`; Escape held stops the run.

The flip then adds 1 to `+0xAC` and takes 1 from `+0xA8`.
The keys that ask for a shot are in "The input" above (Print Screen in the menus' procedure, `dxDriver7_startCapture`, and Control with B in a game); the driver sets `+0xA8` and `+0xAC` itself.

## The game's log

`logPrintf` (`0x66EF40`, `printf`'s arguments) writes the game's log: when the log is on (`0x17E7F60`), into `DEBUG.LOG` (and `ExpLog.LOG`) and to the debugger's output.
With the GOG installation's settings the files stay empty but for `log closed`; the driver formats the calls itself (observed: about 330 records from the start to the main menu, the display modes of the two Direct3D devices among them).

## The game's end

Read 2026-11-22 for #3378 (**confirmed** by code unless marked otherwise; "seen" in the running original under the driver).
`terminateApp` (`0x817580`) ends the program's parts in this order, most of them named in the game's log:

1. the engine (`0x60D740`, its virtual destructor; `cEngine::~cEngine()`): the interface's thread and the render thread ended, the stats' manager, the objects' manager with every object deleted (`cObjectManager::~cObjectManager()`), the kernel's listeners, and Granny's statistics (`0x404940`: the sequences still queued for closing, and each control still listed by its three ids);
2. the menus (`0x6A16B0`), the interface's manager (`0x756FB0`) and the cache of models (`0x411650`, `cGrannyModelManager::flushCache()`, each model freed with its count of instances);
3. Granny (`0x4016D0`, which destroys `cGranny`, `0xAA42C4`, by `0x401410` and frees it): under its critical section (`+0x10`) the sequences still queued closed (`GrannyCloseSequence`), the expired textures taken, five poses closed (`GrannyClosePose`) and Granny itself (`GrannyClose`);
4. the sound (`0x677190`, its manager at `0x17E9FA4`, destroyed by `0x676770`): its 64 buffers (`+0xB804`, 20 bytes apart) freed without a lock (`0x692CF0`), then `Terminate MSS` (`0x676B10`) under the sound's mutex: the six streams, the 28 samples' handles, the sound pak's handle, the 3D provider and `AIL_shutdown`;
5. then the other managers (the particle systems', `cParticleSystemManager::~cParticleSystemManager()`, among them), the fonts, the game's own heap (`HeapDestroy` of `0x182EE58`) and the display (`dxDriver7::~dxDriver7()`), and in full screen the display mode.

The sound's mutex is a Win32 mutex at the sound manager's `+0x60`, taken by `0x66FA00` (`WaitForSingleObject` with no timeout) and given back by `0x66FA10` (`ReleaseMutex`), in the sound's functions only (the frame's sound update `0x67A7A0` among them, which the render thread calls).
Granny's critical section is taken by `0x66FA40` and left by `0x66FA50`, as is the kernel's (`+0x30`, docs/re/objects.md, "The render thread's frame").
Granny's update of a frame (`0x401920`, from the render loop, and from the interface's thread in the frames it draws itself) advances Granny's time by the frame's when that is below 1 s, while the game's time runs, and takes the frame's time off a countdown (`+0x00`); once that is below 0 it closes, under the critical section, every sequence queued in its list `+0x28` (8 bytes each) and sets the countdown back from `+0x04`.
A sequence is queued by `0x403E10`, under the critical section, which halves the countdown while more than 32 wait.

**The end that breaks after deaths** (**seen** 2026-11-22, the driver's runs of #3378, each a new game of the Seraphim with eight ogres 39 and four trolls 49 made about her, then their deaths, then the driver's `quit`).

- Where the end breaks: inside Granny's teardown, after `cGranny::~cGranny()` is logged.
  In a run that hung, the main thread stayed busy there, running and not waiting, in ntdll's heap code under granny.dll's call of msvcrt's `free`, until the host ended it 15 s on; in others an access violation in ntdll's heap code, reading a garbage address, was taken inside it, the end went on through `Terminate MSS` to `WinMain`'s return, and the process crashed past `ExitProcess` (`0xC0000005`), or, in two runs, hung there.
  At the hang the sound's mutex was free (a wait of 0 from another thread took it), so the hang is not the sound's, as #3378 first read it, but Granny's, whose next line, `Terminate MSS`, never came.
  Every heap of the process was valid (`HeapValidate`) at each line of the end's log up to `cGranny::~cGranny()` in a run whose end then hung: the heap breaks within Granny's own teardown.
- What leads to it: the creatures' deaths in the game, however they come.
  The ends broke after the driver's `kill` in 28 runs of 53, whether its strikes were made in the frame's function or right after the world's tick, through the hero's own strike function (`0x4EA3F0`) or the driver's event, one victim a frame or all at once, with the drops left out, under the kernel's lock or with the game's time standing, the quit at once or 30 s on, the game's volumes 0 or 64 (`--mute`), and with eight goblin warriors 76 killed (2 of 3), eight ogres (1 of 3) or four trolls (0 of 3) in place of the twelve; after deaths that the creatures' own update made from a health of 0, with no killer, in 3 of 3; and after the game's own strikes, the Seraphim's own spin attack (1069) killing three to five of them, in 3 of 5.
  They never broke where nobody died: the driver's strikes that killed none in 3 runs, the spin attack that killed none in 2, and quits made before the creatures set to a health of 0 had begun their dying actions (but for two in one run) in 3; nor after the hero's own strikes by clicks, three ogres killed one by one and the quit at once in 2 runs, eight creatures killed over a minute in 1.
- **Hypothesis** for the link: a death's model loaded anew (docs/re/fight.md, "The bodies' end"), which adds an instance to its model in the cache, leaves a Granny object that the cache's flush (step 2) frees under it, so that `GrannyClose` (step 3) walks freed memory; neither the object nor the count's meaning was read.
- With the call of step 3 made to do nothing (the driver's `quit`, docs/03 §3.8), the same runs ended cleanly in 14 of 14, the twelve deaths by the driver's `kill` (in 12, two of them with `--mute`, one with the drops and the experience traced) and those of the spin attack (in 2) alike: the sound's and the display's ends ran as ever, and the process exited with 0, in 4 of them some 3 s after `WinMain`'s return rather than at once (**hypothesis**: Granny's own cleanup as its library is unloaded).
