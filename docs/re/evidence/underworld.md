# The evidence of docs/re/underworld.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## Export, delete and Underworld choice on pedestals

**Seen** 2026-11-08 and 2026-11-11 for #1675, #2552 and #2554 in the original `Sacred.exe` (GOG 2.28) under its driver (docs/03 §3.8), in a 1024 × 768 window.

- Exporting a new Ancaria game's level-1 Seraphim from the menu over a game into slot 0 wrote `save/Hero00.pax` (19,094 bytes, mixed-case filename against the installation's lowercase `save/hero06.pax` and `save/hero07.pax`).
- Export mode showed the pedestals with saved and free slots (`UI_SAVE_EMPTY`), a local-export title (`UI_CHAR_EXPORT_LOKAL`), Back, and Export (`UI_EXPORT`, greyed until a pedestal was chosen); any pedestal could be chosen, clicking a free pedestal's `<empty>` word selected it as its window did, and figures idled on.
- A chosen pedestal in export mode showed neither the name field nor the difficulty bar, and the water had no reflection.
- On the pedestals, slot 0 stood at the front left (where the Ancaria campaign's Gladiator stands, holding the exported Seraphim), slot 1 behind it, slot 6 at the middle right (holding the shipped Dwarf, where the Dark Elf stands), and slot 7 at the front right (holding the shipped Daemon, where the Vampiress stands); figures stood dark until hovered or chosen, wearing their summary equipment.
- Exporting onto a taken pedestal opened `UI_MSG_OVERWRITE_CHAR` with OK and Cancel: OK overwrote the slot and returned to export mode with the new hero on its pedestal, while Cancel returned to export mode writing nothing.
- Deleting a hero freed its pedestal, left that pedestal chosen with its `<empty>` label yellow (`0xFFFFFF80`), and kept the deleted hero's name, difficulty bar, and lit Start Game in the panel until another pedestal was chosen (seen in both Ancaria Import and the Underworld choice).
- In the Underworld campaign's choice, no Import or toggle button showed; clicking a free pedestal did nothing; clicking the exported level-1 Seraphim showed the red level-25 title (`UI_ADDON_MINREQ`) and chose nothing with Start Game greyed; the shipped level-29 Dwarf and Daemon and an exported level-25 Seraphim were selectable and each offered bronze and silver.
- In the Ancaria campaign's choice, Import enabled while `save/` held a hero, switched to the saved heroes on the pedestals where any level (including the level-1 Seraphim) could be chosen, and Back returned to the classes.

The claims it bears: docs/re/underworld.md, "The eight slots", "The pedestals", "When the original writes one", "Import and Delete" and "The choice".

## Shipped Dwarf start in the Underworld campaign

**Seen** 2026-11-08 and 2026-11-09 for #1675, #2360, #2362 and #2370 in the original `Sacred.exe` (GOG 2.28) under its driver (docs/03 §3.8): the shipped Dwarf (`save/hero06.pax`, slot 6) started in the Underworld campaign.

- The game's log recorded `cCommand_armaPlay` with `0x80070000` (slot 6).
- The Dwarf stood on cell `(6265, 3864)` in sector `(97, 60)` on the ground with his home set there; three cells west stood a peaceful creature of type 224 (dialogue 618, with a new-quest icon above it) and a type 271 beside it.
- Start script quests `7609` and `7625` were set up in order after the shared Underworld start quests, and the log book opened empty (no quests taken yet).
- The clock read `08:02`, and neither the new-game first window nor the tutorial opened.
- The loaded Dwarf matched `save/hero06.pax`: level 29, 1,800,000 experience, 977,384 gold, full health, attributes, skills and skill points, combat arts (weapon arts 1080, 1082, 1085 and 1087 in the bar's art slots with 1082 selected), attack `240`, defence `179`, and all 52 items keeping their object ids (15 worn, 33 in the backpack grid, a healing potion in the belt, and the weapon sets).

The claims it bears: docs/re/underworld.md, "`IMPORT_DO` (`0x70DC20`)", "The engine's start", "What the start script sets" and "What the hero's file carries".

## Single-player Export while mounting refuses silently

**Seen** 2026-12-27 for #6838 in the original `Sacred.exe` (GOG 2.28) under `tools/original/host.py` (`--holder underworld-researcher`, `Settings.cfg` `PICKUPANIM : 1`).

- Setup: new single-player Ancaria game as Vampiress, teleported to `(3295, 2529)`, hostile creatures cleared (`kill 15`), peaceful horse type 551 spawned at `+2,+0` (`spawn 551 --at +2,+0 --peaceful`), mounted once and dismounted via `horse0` so the hero stood beside her owned horse (`health 129/129`).
  Traced `0x604690` (`--abi thiscall --args ptr,uint --ret uint`), `0x6047F2` (the `query(0x26, 0) != 0` refusal branch), and `0x61CD00` (`--abi cdecl --args cstr --ret uint`).
  Clicked `UI_WND_MERC horse0` to start mounting, pressed `Escape` at `+0.307 s`, clicked `UI_ESC_EXPORT` at `+0.417 s`, chose empty `pedestal2` and clicked `UI_BTN_ACCEPT` at `+0.531 s`, then chose occupied `pedestal0` (`Hero00.pax`), clicked `UI_BTN_ACCEPT` at `+0.690 s`, and confirmed `DEFAULT_BUSYDLG first` at `+0.837 s`.
- Seen: both export attempts reached `0x6047F2`, returned low byte `0` from `0x604690` (`0x27FB4800`, compared with `0x27FB4801` when idle) and `0` from `0x61CD00` (`Save\Hero02.pax` at frame 22550 and `Save\Hero00.pax` at frame 22568), and each immediately reloaded pedestals (`LoadHero (0)` four times) with no dialog or error message.
  `save/Hero02.pax` was not created, and `save/Hero00.pax` kept its exact previous modification timestamp and byte size.

The claims it bears: docs/re/underworld.md, "When the original writes one".

## Explored fog-of-war and visited sectors carried through import

**Seen** 2026-12-27 for #6838 in the original `Sacred.exe` (GOG 2.28) under `tools/original/host.py` (`--holder underworld-researcher`) and read-only Python inspection of `save/hero06.pax`, `save/hero07.pax`, and exported `Hero00.pax`/`Hero01.pax`.

- Setup (Underworld import of shipped Dwarf): from main menu opened `UI_LABEL_NEWADDON`, selected `pedestal6` (`hero06.pax`), traced `0x4249C0` (`*(stats + 0x56EC) += 1`), pressed `UI_BTN_ACCEPT`, waited ready at `(6265, 3864)` sector `(97, 60)`, and opened the quest book's Statistics tab.
- Seen (shipped Dwarf): `0x4249C0` fired 5 times at frame 1999 inside `0x6058A0` (matching `hero06.pax`'s 5 non-zero Ancaria sectors `2582, 2656, 2852, 3180, 3255`) and once more at frame 2005 on entering `(97, 60)`; the Statistics tab displayed `0.10%` discovered (`6 / 6050 = 0.0992%`, against `0.02%` for 1 sector).
- Setup (Ancaria export and import round-trip): new Ancaria Vampiress (`(54, 38)`), teleported to `(3295, 2529)` `(51, 39)`, `(2655, 3103)` `(41, 48)`, and `(2000, 2000)` `(31, 31)`, exported to slot 0 (`Hero00.pax`), returned to main menu, traced `0x4249C0`, ran `new-game --import 0`, immediately re-exported to slot 1 (`Hero01.pax`) without leaving `(54, 38)`, and opened the Statistics tab.
- Seen (Ancaria round-trip): `Hero00.pax` held 4 non-zero sectors in `0xCD` (`1972` 30 B, `2505` 34 B, `2580` 30 B, `3180` 30 B).
  On import, `0x4249C0` fired 4 times at frame 12336 during `0x6058A0` and did not fire again on spawning at already-visited `(54, 38)`.
  The Statistics tab displayed `0.07%` discovered (`4 / 6050 = 0.0661%`), and `Hero01.pax`'s uncompressed 822,824-byte `0xCD` section was byte-for-byte identical to `Hero00.pax`'s.

The claims it bears: docs/re/underworld.md, "What the hero's file carries"; docs/re/questbook.md, "The statistics' book".

## Active timed effects and night-form day-art cooldowns through export and import

**Seen** 2026-12-27 for #6838 in the original `Sacred.exe` (GOG 2.28) under `tools/original/host.py` (`--holder underworld-researcher`) and read-only Python inspection of exported `Hero00.pax` and `Hero01.pax`.

- Setup: new single-player Ancaria game as Vampiress (`god on`), learned arts `1022, 1024, 1026, 1028, 1073, 1074, 1075, 1076, 1029` (giving all 16 day and night arts), froze clock at `22:00` (`day-speed 0`), transformed into night form (`type 7`) via art `1022`, readied all arts (`arts ready`, every art at `0.0 s` to run), applied five 300 s effects (`effect 1 50`, `effect 2 40`, `effect 30 10`, `effect 33 1 --whole 4`, `effect 40 1`), verified `stats` (`type 7`, `A 36 times 51`, `D 34.399998 times 41`), exported to slot 0 (`Hero00.pax`).
  Returned to main menu, traced `0x557040` (`--abi thiscall --args uint,uint`), imported slot 0 (`new-game --import 0`), inspected `arts` and `stats`, and immediately re-exported to slot 1 (`Hero01.pax`).
- Seen (effects): `Hero00.pax` `0xC7` held 6 timed effects (`22` at 67.67 s, `1` val 50 at 296.3 s, `2` val 40 at 296.4 s, `30` val 10 at 296.5 s, `33` whole 4 at 296.7 s, `40` whole 1093 at 296.8 s).
  After import, `stats` showed `type 6`, `A 32.5 times 51`, `D 33 times 41` (effects `1` and `2` active).
  `Hero01.pax` `0xC7` was 84 bytes shorter (3 × 28 bytes) and held exactly 3 effects (`30` at 257.8 s, `1` at 257.6 s, `2` at 257.7 s); effects `22`, `33`, and `40` had been stripped while `1`, `2`, and `30` remained running.
- Seen (day-art cooldowns): `0x557040(this, 0)` fired at frame 12336 during `new-game --import 0`.
  Immediately after entering the world (4.9 s elapsed during intro-window dismissal), all 8 day arts ran from full cooldown (`1022`: 37.1 / 42.0 s, `1024`: 27.1 / 32.0 s, `1026`: 43.1 / 48.0 s, `1028`: 5.1 / 10.0 s, `1073`/`1074`/`1076`: 3.1 / 8.0 s, `1075`: 11.1 / 16.0 s), while all 8 night arts (`1023, 1025, 1027, 1029, 1038–1041`) stayed at `0.0 s`.

The claims it bears: docs/re/underworld.md, "What the hero's file carries"; docs/re/arts.md, "The regeneration".

## Underworld choice free labels and erase tooltip

**Seen** 2026-12-27 for #6838 in the original `Sacred.exe` (GOG 2.28) under `tools/original/host.py` (`--holder underworld-researcher`).

- Setup: from the main menu clicked `UI_LABEL_NEWADDON` to open `UI_CHARACTER` (mode 7), queried `exec ui` for all control rectangles, captured a frame of the initial screen (`pedestal0`–`pedestal5` free, `pedestal6` Dwarf, `pedestal7` Daemon), clicked `pedestal6` so `UI_CHAR_ERASE_TOOLTIP` (`+0x3B4`, `(680, 578)`, `16 × 16`) appeared, traced `0x75B430` (`cUI_Manager::showTooltipByKey`, `--abi thiscall --args int,int,uint,uint,uint,uint`), moved the cursor to `(688, 586)`, waited `0.6 s`, and captured a second frame.
- Seen (free labels): bright white ink rows of `UI_SAVE_EMPTY` on pedestals 0–5 lay at `y = [489..506]` (`mid 497.5`, `+17.5` px below `y + h/2 = 480`), `[374..390]` (`mid 382.0`, `+17.0` px below `365`), `[384..401]` (`mid 392.5`, `+17.5` px below `375`), `[438..456]` (`mid 447.0`, `+17.0` px below `430`), `[363..381]` (`mid 372.0`, `+17.0` px below `355`), and `[418..436]` (`mid 427.0`, `+17.0` px below `410`), matching font 3 top-aligned at `window_y + window_h / 2`.
- Seen (erase tooltip): `0x75B430` first fired `~0.34 s` after the cursor reached `(688, 586)` (frame 1518) with arguments `(mgr, 712, 546, 4007818601, 0, 11)` (`0xEEE2AD69` = `UI_CHAR_ERASE_TOOLTIP`, `style = 0x0B`).
  The captured frame showed the bordered tooltip panel with its top-left corner anchored at `(712, 546)`, extending right and down above-right of the red cross at `(680, 578)`.

The claims it bears: docs/re/underworld.md, "The pedestals" and "Import and Delete".
