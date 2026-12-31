# Movies

Where the original plays its movies, and how (**confirmed** by code unless marked otherwise).
The files and their conversion are in docs/02 §10.3.
Implemented in `opensacred-game` (`menu`, `movies`) (generated from the code's citations of this note).

## The player

The movies' player is one object (`0x6A1660` makes it the first time it is asked for and keeps it at `0x17E9FC8`), whose `0x6A16E0` plays a movie by its number, 1 to 13.
It returns immediately while its flags' bit `0x100` is set, and otherwise blocks synchronously in the calling thread.
On entry it sets the application-inactive flag `0x20000` (`0x182EE38`, stalling `cEngine_renderThreadRun` at `0x60E415` and `cUI_Manager_runThread` at `0x7570B9`, which halts world ticks, menu rendering, menu water drops, and `0x69B770` idle SFX) and its own flags' bit 2 (never read).
It then waits half a second (`Sleep(500)`), toggles the global timer's pause flag (`0x641720` on `0xCD7A4C`), and posts `(0xC, 8, 1)` to `0x67A7A0` (stopping all 28 SFX channels and pausing all playing streams, including `MENU_ADDON.mp3` in the menus; docs/re/sound.md, "The switch (`SOUND`)").
After `0x6A0EA0` finishes its playback and `0.25 s` post-wait ("Its play" below), `0x6A16E0` toggles `0x641720` back (shifting engine timers forward via `0x640B10`), posts `(0xC, 8, 0)` (resuming paused streams without restarting stopped SFX), and clears bit 2 and `0x20000`.

`initApp` sets the bit `0x100` where `Settings.cfg`'s `SHOWMOVIE` is 0 and clears it otherwise (`0x816BAB`); `SHOWMOVIE` is read by `0x81C6C0`, which writes it as 1 where the file lacks it.
So with `SHOWMOVIE : 0` no movie plays but the Extras': the start's logos, the scripts' and `GameEnd`'s are all skipped, and the extros' marks below are not written, as they are written after the bit's test.

Each name is a path under `.\MOVIE\`, from the table at `0x9DFED0`, and a movie whose file is not there (`_access` of the mode 4) is skipped silently:

| Number | Movie | Notes |
|---|---|---|
| 1 | `INTRO.WMV` | |
| 2 | `EXTRO.WMV` | writes `SHOWEXTRO : 1` into `Settings.cfg` (`0x81A840`) after the bit `0x100` test and before `_access` |
| 3 to 6 | `act1.WMV` to `act4.WMV` | |
| 7 to 10 | `act5.WMV` to `act8.WMV` | not shipped |
| 11 | `EXTROUW.WMV` | writes `SHOWEXTRO_UW : 1` (`0x81AA90`) after the bit `0x100` test and before `_access` |
| 12 | `INTROUW.WMV` | |
| 13 | `ASCARON.WMV`, then the publisher's, then `OEM.WMV` | the publisher's is `Take2.WMV` where that file is there, else `PUBLISHER.WMV` (neither shipped) |

## Where each plays

- **The start** (`initApp` at `0x816D6C`): the number 13, the three logos one after another, before the main menu.
- **The scripts' `InfoPlayer`** (132, `0x4AE350`; docs/re/netscript.md), not in a network game (`0x182EBEC`): mode 23 plays the intro (1), 24 the Underworld's intro (12), 25 the Underworld's extro (11), and 100 to 107 the chapters' movies `act1` to `act8` (3 to 10).
  Modes 23 to 25 also set bit 8 of the script runner's `+0xA45C` (read by `0x44A9D0` for vision styles; docs/re/drawing.md, "The visions").
  Every `0x6A16E0` call blocks synchronously in its calling thread: on a new Ancaria game, `StartCode` runs inside `cEngine_ctor` (`0x60C2DC` → `0x46F9B0`) on the main thread, playing `INTRO.WMV` (mode 23) to completion before `InfoPlayer 5` (fade to black) and `Popup Pre_Tutorial` (`0x4A7760` → `0x54CBB0`) stamp the dialogue onto the hero's AI state 10 sub-state 5.
  Once loading bit `0x10000` clears (`0x8139A7`), the first world tick (`0x52C758`) runs `Dialog:Pre_Tutorial`, playing `act1.WMV` (mode 100) synchronously before `InfoPlayer 7` (fade from black) and `0x75AF90` open `Pre_Tutorial`'s dialogue window (**seen**, docs/re/evidence/movies.md, "New Ancaria game movie and Pre_Tutorial order").
- **The scripts' `GameEnd`** (120, `0x475C3A`): plays the extro (2) and nothing else, synchronously in the calling thread (`0x6A16E0`), so that the Ancaria campaign's `InfoPlayer` 6 after it leaves for the main menu once it has played (docs/re/netscript.md).
- **The main menu's Extras** (`0x7125B0`): their rows 1 to 4 play the intro (1), the extro (2), the Underworld's intro (12) and its extro (11); the menu (`0x713670`) adds the extros' rows where `SHOWEXTRO` and `SHOWEXTRO_UW` read set (`0x81A970`, `0x81ABC0`), so a campaign's extro is offered there once it has been seen at its end.
  The rows stand 32 pixels apart in this order: Credits, Intro, the extro where it is offered, Underworld Intro, the Underworld's extro where it is offered, an empty row and Back (`0x713670`).
  The Extras play their movie whatever `SHOWMOVIE` says: where the player's bit `0x100` is set, they clear its bits `0x80` and `0x100` for the play and set them again after it.

## Its play

`0x6A0EA0` plays each opened file through DirectShow's multimedia stream into a DirectDraw surface, frame by frame, until the stream ends or a key or a button stops it, once `0x6A0D80` has made the stream and opened the file (docs/01 §4.5; `0x6A16E0` calls the two in turn for each existing file, including each existing logo of movie 13, and through `0x6A1590` for movies 7 to 12).
At each frame it tests, by `GetAsyncKeyState`, Escape (`0x1B`), Space (`0x20`), the left mouse button (`0x01`) and the right one (`0x02`): any held stops the movie, increments the player's skip count at `+4`, and loops `Sleep(1)` while Escape or Space alone is still held (never waiting on mouse buttons; a natural end skips both).
On every exit path, after stopping the stream and releasing its COM objects, `0x6A0EA0` waits a quarter of a second (`Sleep(250)`, giving `held + 0.25 s` after an Escape or Space skip, and running after each opened logo of movie 13) and drains pending keyboard messages (`PeekMessageA`, `0x100` to `0x108`, `WM_KEYFIRST` to `WM_KEYLAST`, sleeping 1 ms between removals).
At each frame during playback it likewise drains keyboard messages `0x100` to `0x108` alone, leaving mouse messages untouched.
It reads `COMPAT_VIDEO` (the GOG release's 1) and draws by one of two paths (**hypothesis** for which the key picks): each frame as a quad over the whole screen, 1024 × 768, from the 640 × 480 frame in a 1024 × 512 surface, or copied to the window's rectangle; either way the 4:3 movie fills the 4:3 screen.
