# The evidence of docs/re/window.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The net portrait's name bytes

**Seen** 2026-12-15 for #5335 under the driver (docs/03 §3.8): two new games of the Seraphim on bronze in one run of the original, the second made from the main menu after the first; in each, nothing open, a probe at `0x6D9020`, a method of `cUI_NetPortrait`'s table alone (`0x896918`), read the eight words from its `ECX` plus `0x30` for a second.

- The first game: the object at `0x1D6721D0`, its 32 bytes from `+0x30` `42 55 54 54 4F 4E` (the text `BUTTON`), 24 zeros, then `3C 3E` at `+0x4E` and `+0x4F`; the driver's `ui` named the window of the manager's `+0xCC` `BUTTON`.
- The second game: the object at `0x1D8DB778`, its bytes from `+0x30` the text `UI_WND_NETACCOUNT` (17 bytes), 14 zeros, then `43` at `+0x4F`; `ui` named the window `UI_WND_NETACCOUNT`.
- Both were 0 × 0 at (0, 0) and listed shown.

The claims it bears: docs/re/window.md, "The interface's controls".

## A press at the bar, the combos' page and the equipment

**Seen** 2026-12-15 for #5338 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze, at its start; probes set only around each click: `0x7270E5` (`cUI_Window2`'s input as it offers a child the event: the event's table, its button and point, the window's and the child's names, the child's table and flags), `0x72B5F4` (a `cUI_Button2` that holds the press: its name and the event's point), `0x6E1BC0` (the bar's input and its answer), `0x6BF47F` and `0x6BF4BA` (the combos' page holding the press, its slot), `0x6B6807` and `0x6B6B3F` (the equipment's point, its slot) and `0x758CEB` (the manager's event taken).

- Nothing open, the driver's `under` at (416, 722) named the bar's housing, a `cUI_Static2` at (397, 680), 231 × 87, which its list holds before `UI_TB_INVENTORY` (`cUI_Button2`, (399, 705), 34 × 34).
- A left click there: the press went to the hidden busy dialog's 42 children, a hidden tooltip's window's 8, the hidden trade's 41, then the bar's 8 in their vector's order: the housing, the compass and the day's clock (statics of the flags 0), `UI_TB_INVENTORY`, which the button's probe saw hold the press at (416, 722), and the four buttons after it.
- The bar's input answered 1, the manager took the event, and the inventory, the equipment and the statistics window showed; the release went the same way, the statistics window's 30 children offered it after the tooltip's window's, and the bar took it.
- The combos' page selected by `ui press` on its tab, `under` at (64, 452) named the tab sheet, the page and its first slot.
- A left click there: the press went to the busy dialog, the tooltip's window, the statistics window, the trade, the bar (not taken) and the inventory's 29 children; the page's probe saw it at (64, 452), the slot's probe the slot 0, and the manager took it; none of the page's backgrounds was offered it; the cursor then held the kind 4 and the id 512.
- The release, taken by none, went on after the inventory to the equipment's 16 children, then to the hidden overview map's 8, blacksmith's 71, cube's 41, master's 52, world map's 104 and stash's 40; every child of these windows offered it was a `cUI_Static2` of the flags 5.
- A second left click on the slot emptied the cursor.
- `under` at (704, 516) and at (784, 426) named the statistics window's background static at (656, 306), 256 × 256, over the equipment at (656, 388), 256 × 256; the statistics window's own rectangle was (656, 0), 256 × 388.
- A left click at (784, 426), on the helmet's slot (752, 394, 64 × 64): the press went to the busy dialog, the tooltip's window, the statistics window (not taken), the trade, the bar, the inventory and the equipment's 16 children; the equipment's probe saw (784, 426), the slot's probe the slot 0, and the manager took it.
- `wear` before the click: the slot 0 held the item 17 of the type 4007; after it the item 1370 of the same type, the cursor empty, and the slot showed its empty frame and its own tooltip.

The claims it bears: docs/re/window.md, "The interface's controls", "A press's way through the windows", "A press within a window" and "The windows' own controls".

## A press beside the menu over a game

**Seen** 2026-12-15 for #5338 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze, the inventory opened and closed, then the menu over a game opened by Esc, its rectangle (380, 284), 264 × 200; a call's trace of `0x6BBA80` (the menu's input, its return) and a probe at `0x6BBB2E` (its left press's branch: the event's point and button) set only around one click.

- A left click at (100, 100): the probe saw (100, 100) and the button 0, and the menu's input returned 1 for the press and for the release, its only two calls.
- The menu stayed open.

The claims it bears: docs/re/window.md, "The windows' own controls".

## The busy dialog's buttons by its mode

**Seen** 2026-12-16 for #5340 under the driver (docs/03 §3.8): two runs of a new game of the Seraphim on bronze, the belt hidden ("The belt hidden by its setting" below); a probe at `0x721380` (the dialog's input: its `+0x154` and its flags `+0x10`), then one at `0x7210E0` (its buttons' click), each set only around its clicks; the driver's `under` read at each point.

- P showed the pause's dialog; `ui` listed its first button at (474, 424) and its second at (474, 400), both 76 × 37 and shown; the frame drew the line and the OK alone, centred, under it.
- At its presses the dialog's `+0x154` read 7 and its flags 5.
- A left click at (512, 410), inside the second button's place alone: `0x7210E0` was not reached and the game stayed paused; `under` named the dialog alone.
- A left click at (512, 440), on the first button: `0x7210E0` was reached and the game ran again; `under` named the dialog and its first button.
- Under the pause, `under` at (416, 722) named the dialog alone, and a left click there on the bar's `UI_TB_INVENTORY` opened no inventory.
- The menu over a game's Quit showed the dialog with its first button at (384, 424) and its second at (564, 424), 76 × 37 each; at its presses `+0x154` read 3.
- Under it `under` named the first button at (422, 442), the second at (602, 442), and the dialog alone at (512, 442), over the menu's Continue, and at (512, 300).
- A left click on the second button hid the dialog, its flags then 4, and the menu stayed.

The claims it bears: docs/re/window.md, "A press's way through the windows" and "The windows' own controls"; docs/re/menus.md, "The busy dialog".

## A hidden equipment slot

**Seen** 2026-12-16 for #5340 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze, the inventory opened by `ui press` on `UI_TB_INVENTORY`; the flag 1 of the helmet's slot (the equipment's `+0x15C`) cleared by a second Frida session's write of its `+0x10`, from `0x4005` to `0x4004`, and set again after; a probe at `0x6B6B3F` (the equipment's slot that acts, `EDI`) set around one click.

- The frame drew nothing of the helmet's slot at (752, 394), the background there, and the other slots' frames; `ui` listed the equipment's other slots and not this one.
- `under` at (784, 426) named the equipment and the helmet's slot.
- `wear` before the click: the slot 0 held the item 17 of the type 4007.
- A left click at (784, 426): the probe saw the slot 0; after it the slot 0 held the item 1364 of the same type and the cursor was empty, as after a click on the slot shown ("A press at the bar, the combos' page and the equipment" above).

The claims it bears: docs/re/window.md, "The windows' own controls".

## The belt hidden by its setting

**Seen** 2026-12-16 for #5340 under the driver (docs/03 §3.8): two runs of a new game of the Seraphim on bronze, the first with the line `SHOWPOTIONS : 0` written into `Settings.cfg` before the start, the second with it back at 1; a probe at `0x6E1FC7` (the bar's input after its call of `0x81B280`, `EAX`) and one at `0x612FA0` (the engine's event `0x17`) set around one left click at (451, 683), on the first slot's potion (435, 667, 32 × 32).

- `SHOWPOTIONS : 0`: the frame drew neither the belt nor its clips; `ui` listed the ten buttons of the belt and its two clips as shown, at their places of the bar's table; at the click `AL` read 0 and `0x612FA0` was not reached.
- `SHOWPOTIONS : 1`: the frame drew the belt; at the click `AL` read 1 and `0x612FA0` was reached.

The claims it bears: docs/re/window.md, "The windows' own controls"; docs/re/interface.md, "Input (`0x6E1BC0`, `0x6DFD60`)".

## Unactivated offscreen window drawing while unfocused

A window that is never activated never receives the inactive message, and the flag stays clear (observed: the driver's window, opened without activation and to the right of every monitor, drew 47 frames a second for a minute while another program had the foreground).

The claims it bears: docs/re/window.md, "The window procedure and the focus" and "The frame and the screenshot".

## Keypad zoom, pause, pages and options hotkeys

**Seen** 2026-11-01: `-` held for half a second came to 2; P showed the pause's window `DEFAULT_BUSYDLG` (#1687); F and C the inventory's windows on their combat arts' and combos' pages, again closing them; O the options' window.

The claims it bears: docs/re/window.md, "The input".

## Daemon first tooltip window links

Seen on the Daemon's first window (2026-10-28): its OK runs `Tutorial_Trigger` and its Skip Tutorial `btn_Deamonstart`, which then runs `TT_KEINEMEHR`.

The claims it bears: docs/re/window.md, "The interface's controls".

## Locked desktop under system D3D7

A locked desktop stops the frames (observed 2026-10-22 through the system's D3D7, #546): the surfaces are lost at the lock, the flip is not reached and the frames counted stand until the lock ends.
About 15 s after the unlock the scene's begin and end restore the surfaces (the log's `dxDriver7::BeginScene() surface restored`, then `EndScene()`'s complaint that the surface is gone), and the frames go on; the day's clock, which follows the wall clock, has moved on by the lock's length.

The claims it bears: docs/re/window.md, "The frame and the screenshot".

## Granny teardown heap corruption after creature deaths

**The end that breaks after deaths** (**seen** 2026-11-22, the driver's runs of #3378, each a new game of the Seraphim with eight ogres 39 and four trolls 49 made about her, then their deaths, then the driver's `quit`).

- Where the end breaks: inside Granny's teardown, after `cGranny::~cGranny()` is logged.
  In a run that hung, the main thread stayed busy there, running and not waiting, in ntdll's heap code under granny.dll's call of msvcrt's `free`, until the host ended it 15 s on; in others an access violation in ntdll's heap code, reading a garbage address, was taken inside it, the end went on through `Terminate MSS` to `WinMain`'s return, and the process crashed past `ExitProcess` (`0xC0000005`), or, in two runs, hung there.
  At the hang the sound's mutex was free (a wait of 0 from another thread took it), so the hang is not the sound's, as #3378 first read it, but Granny's, whose next line, `Terminate MSS`, never came.
  Every heap of the process was valid (`HeapValidate`) at each line of the end's log up to `cGranny::~cGranny()` in a run whose end then hung: the heap breaks within Granny's own teardown.
- What leads to it: the creatures' deaths in the game, however they come.
  The ends broke after the driver's `kill` in 28 runs of 53, whether its strikes were made in the frame's function or right after the world's tick, through the hero's own strike function (`0x4EA3F0`) or the driver's event, one victim a frame or all at once, with the drops left out, under the kernel's lock or with the game's time standing, the quit at once or 30 s on, the game's volumes 0 or 64 (`--mute`), and with eight goblin warriors 76 killed (2 of 3), eight ogres (1 of 3) or four trolls (0 of 3) in place of the twelve; after deaths that the creatures' own update made from a health of 0, with no killer, in 3 of 3; and after the game's own strikes, the Seraphim's own spin attack (1069) killing three to five of them, in 3 of 5.
  They never broke where nobody died: the driver's strikes that killed none in 3 runs, the spin attack that killed none in 2, and quits made before the creatures set to a health of 0 had begun their dying actions (but for two in one run) in 3; nor after the hero's own strikes by clicks, three ogres killed one by one and the quit at once in 2 runs, eight creatures killed over a minute in 1.

The claims it bears: docs/re/window.md, "The game's end".

## Clean exit with Granny teardown skipped

With the call of step 3 made to do nothing, the same runs ended cleanly in 14 of 14, the twelve deaths by the driver's `kill` (in 12, two of them with `--mute`, one with the drops and the experience traced) and those of the spin attack (in 2) alike: the sound's and the display's ends ran as ever, and the process exited with 0, in 4 of them some 3 s after `WinMain`'s return rather than at once (**hypothesis**: Granny's own cleanup as its library is unloaded).

The claims it bears: docs/re/window.md, "The game's end".

## Fullscreen activation, cursor confinement and scaled window under dgVoodoo2

**Seen** 2026-10-22 for #551 under dgVoodoo2 and the driver (docs/03 §3.8):

- Full screen, each `WM_ACTIVATEAPP`, active or not, logged `- restoreSurfaces`, `SetDisplayMode` 1024 × 768, `- flushTextures` with `cResourceMgr::disposeAll()` and `- flushModels` with `cGrannyModelManager::flushCache()`; a run that turned each deactivation into an activation ended by itself after the second such round.
- Full screen, the process called `ClipCursor(0,0,1024,768)` on activation (and `ClipCursor(NULL)` intermittently while inactive, caller not read) and moved the cursor with `SetCursorPos` in its own pixels.
- Full screen, DirectDraw took cooperative level `0xC11` (`DDSCL_FULLSCREEN`, `DDSCL_EXCLUSIVE`, `DDSCL_MULTITHREADED`, `DDSCL_FPUSETUP`) and set display mode 1024 × 768.
- Windowed under dgVoodoo2 stretched to 3840 × 2160, `dxDriver7::flip` passed `0,0,3840,2160` as both source and destination rectangles to `Blt`, failing every copy with `DDERR_INVALIDRECT` and leaving the window black.

The claims it bears: docs/re/window.md, "The window procedure and the focus" and "The frame and the screenshot".

## Startup, foreground wait, input messages, menus and log

**Seen** 2026-10-21 for #448, #449 and #450 under the driver (docs/03 §3.8):

- Command line and startup: `0x813A90` logged command-line words as `cmd: <word>`; with `tabblocker`, the `WH_KEYBOARD_LL` install call (`0x810C70`) fired before window creation (refused by the driver); with `FULLSCREEN : 0`, the window stood 1024 × 768 at (0, 0) and `dxDriver7::init` logged `windowed`.
- Foreground wait (`sdk_FORCE_FG_WAIT`): while the driver returned wrong focus answers, the process hung as "Not Responding", consuming 30 s of CPU in 40 s.
- Window messages and exit: `WM_DESTROY` logged `message: WM_DESTROY`; `WinMain` exited with 0 after `WM_CLOSE`; every message of a game, including clicks of the menu over it, reached `0x811A20`.
- Input messages: with `WM_KEYDOWN` and `WM_KEYUP` alone, Escape opened nothing in a game; with its `WM_CHAR` (character 27), it opened the menu over the game.
- Screen state and menus (1024 × 768, via `new-game`, `save` and `load`): the timer's first byte (`0xCD7A4C`) stood set while the menu over a game, the saves' list or a tutorial window waited, and remained clear on a new game's first window; the first window's buttons stood 573 pixels down for the Dwarf, 624 for the Seraphim and 497 for the Daemon, and the tutorial's first tip buttons stood 462 pixels down.
- Screenshots and log: a single capture wrote `shotNNNN.jpg` beside `shotNNNN.tga`; with GOG settings `DEBUG.LOG` stayed empty except for `log closed`, while `logPrintf` emitted about 330 records from start to the main menu, including the display modes of the two Direct3D devices.

The claims it bears: docs/re/window.md, "The start", "The wait for the foreground", "The window procedure and the focus", "Two window procedures", "The input", "The program's screen", "The menus that the driver clicks", "The frame and the screenshot" and "The game's log".

## H, Escape, I and P under UI_WND_PURCHASE and UI_WND_HORSE

**Seen** 2026-12-27 for #7000 under the driver (docs/03 §3.8, `--mute`).

- Setup: new Bronze game as a level 1 Seraphim (`god on`, `gold 50000`), tracing `0x7572c0` (`cUI_Manager::handleEsc`, `fastcall`, `ptr -> uint`), `0x75b4d0` (`thiscall`, `ptr,int`), and probing `0x75878c` (`hex@esi+0x8`, manager flags before `XOR 0x200`).
- Under `UI_WND_PURCHASE` (`+0xB4`, opened over `UI_WND_MERCHANT` and `UI_WND_INVENTORY` at merchant 992 in 50,40 `3255,2573` floor 1):
  - Opening `UI_WND_PURCHASE` called `0x75b4d0(mgr, 0)` (setting bit `0x100`; frame 4261).
  - Pressing `Escape` with help off called `0x7572c0` (frame 4291) yet left `UI_WND_PURCHASE`, `UI_WND_MERCHANT`, and `UI_WND_INVENTORY` open, did not open `UI_WND_ESCMENU`, and kept state `game` (unpaused); pressing `I` also left all three windows open.
  - Pressing `H` hit `0x75878c` with flags `0x14c` (toggling to `0x34c`, frame 4367); `ui` listed the five mode-5 help tooltips as shown, yet the screenshot showed no help boxes drawn over `UI_WND_PURCHASE`.
  - Pressing `Escape` while help bit `0x200` was set called `0x7572c0` (frame 4422), leaving `UI_WND_PURCHASE`, `UI_WND_MERCHANT`, and `UI_WND_INVENTORY` open and state `game`, and cleared bit `0x200` back to `0x14c` (confirmed by the next `H` reading `0x14c` at frame 4458 and a second `H` reading `0x34c` at frame 4479).
  - Toggling `H` on (`0x14c -> 0x34c`, frame 5408) and clicking No on `UI_WND_PURCHASE` called `0x75b4d0(mgr, 1)` (frame 5431), and the five mode-5 merchant help boxes appeared immediately on screen.
- Under `UI_WND_HORSE` (`+0xC4`, opened by clicking horse trader 64 at `3180,2788` from `3183,2788` floor 0):
  - Pressing `H` hit `0x75878c` with flags `0x4c` (toggling to `0x24c`, frame 9480), and the three mode-1 world help boxes drew on screen directly over `UI_WND_HORSE`.
  - Pressing `Escape` with help on called `0x7572c0` (frame 9547), clearing help while leaving `UI_WND_HORSE` open and state `game`.
  - Pressing `I` did not open `UI_WND_INVENTORY`.
  - Pressing `P` paused the game under `DEFAULT_BUSYDLG` (`+0x144`) over `UI_WND_HORSE`, and pressing `P` again resumed state `game`.
  - Pressing `Escape` with help off called `0x7572c0` (frame 9699), called `0x75b4d0(mgr, 0)` (from `cUI_EscMenu::onShow`), paused the game, and drew `UI_WND_ESCMENU` (`+0xB0`) on top of the still-open `UI_WND_HORSE`.

The claims it bears: docs/re/window.md, "A press's way through the windows"; docs/re/interface.md, "The help screen (`cUI_Manager_showHelp`, `0x75B4F0`)" and "Its toggle and its end".
