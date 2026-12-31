# The evidence of docs/re/movies.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## New Ancaria game movie and Pre_Tutorial order

**Seen** 2026-12-27 for #6961 in the original `Sacred.exe` (GOG 2.28) under the driver (`tools/original/host.py --mute --holder movies-audit-researcher`, docs/03 §3.8).

Setup: a fresh Ancaria Seraphim new game (`new-game --class seraphim --leave-open`) with `SHOWMOVIE : 0` and volumes 64; Frida traces installed on `0x6A16E0` (`thiscall`, `ptr,int -> uint`), `0x4A7760` (`Popup`), `0x8139A7` (clearing loading bit `0x10000`), `0x52C758` (hero self-talk entry), `0x75AF90` (`UI_WND_TOOLTIP` create), `0x6846E3` (sound command `0xC` sub-command 8, `int@esp+0xe0`), `0x697410` (`stopSFX`, `thiscall`, `ptr,u16`), and `mss32.dll!_AIL_pause_stream@8` (`stdcall`, `ptr,int`).

What was seen (main thread `10004` during `cEngine_ctor`, render/world thread `9652` after loading):

1. `76.486 s`, frame 2797, thread `10004`: `sound-c8(1)` ran at `cEngine_ctor` entry, immediately invoking `0x697410` across all 28 SFX channels `0..27` and `AIL_pause_stream(0xdc0fe60, 1)` on the playing menu stream.
2. `77.560 s`, frame 2819, thread `10004`: during `StartCode.bin`, `0x6A16E0(0x7112168, 1)` (`INTRO.WMV`, `InfoPlayer 23`) ran first and returned with bit `0x100` set (`SHOWMOVIE : 0`).
3. `77.562 s`, frame 2819, thread `10004`: `cEngine::setFadeMode (1,0)` (`InfoPlayer 5`) ran next, followed by `Popup` (`0x4A7760`, `Pre_Tutorial`), with no `Dialog:Pre_Tutorial` execution during load.
4. `77.580 s`, frame 2819, thread `10004`: at `cEngine_ctor` exit, `sound-c8(0)` called `AIL_pause_stream(0xdc0fe60, 0)` with zero `0x697410` calls, and `0x8139A7` cleared loading bit `0x10000`.
5. `77.731 s`, frame 2821, thread `9652`: on the first world tick, `0x52C758` entered `Dialog:Pre_Tutorial`, which called `0x6A16E0(0x7112168, 3)` (`act1.WMV`, `InfoPlayer 100`), then `cEngine::setFadeMode (0,0)` (`InfoPlayer 7`), and only then `0x75AF90` to open `Pre_Tutorial`'s dialogue window.

The claims it bears: docs/re/movies.md, "Where each plays"; docs/re/sound.md, "The switch (`SOUND`)".
