# The evidence of docs/re/blacksmith.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The smith's window and socket work at 50,44

**Seen** 2026-11-01 for #1067 and #1662 in the running original under the driver (#448, docs/03 §3.8), at the smith of 50,44 (creature 464, type 688, level 4, tier 0), the Seraphim at level 1.

- Opening the window showed it at (0, 0), 640 × 352, with its grid at the left (image 169, 96 × 160), the smith's portrait and the three round buttons at the right, and neither the sockets nor the work's button shown while the grid was empty.
- The title `UI_BLACKSMITH_MAKE` drew its letters from y 37 to 53.
- Placing a dagger of two sockets in the grid showed its sockets' frames and the arrow between them, with the work's button dark.
- Putting button 0's upgrade into the first socket lit the work's button and showed the price 2,744 under it, which the work took from the hero's gold exactly.
- After the work, the socket showed filled and the work's button was dark again.

The claims it bears: docs/re/blacksmith.md, "The window (`cUI_Blacksmith`)".

## Frame thread x87 control word for blacksmith price

**Seen** 2026-11-21 for #2844 in the running original under the driver (docs/03 §3.8), using `exec fpu`.

- The window's draw (`0x6A33A0`, each frame) and its input (`0x6A4380`, on a click into it), which call the price calculation, ran on the frame's thread, whose x87 control word read `0x027F` (53 bits).

The claims it bears: docs/re/blacksmith.md, "The price (`0x6A2B20`)".

## Blacksmith window sounds and grid refusal at 50,44

**Seen** 2026-11-03 for #1821 in the running original under the driver (docs/03 §3.8), muted, `playSFX` traced, the Seraphim at the smith of 50,44.

- Showing the window by clicking the smith played the inventory's four sounds (7112, 7000, 7000, 7112), then the smith's show's event `0x32` selecting the items page (7112), then the smith's 7108, all in one frame; three runs matched alike.
- Doing the work of an upgrade waiting for the one socket of a sword played the gold's 7100 (`0x57FD80`, docs/re/sound.md) and the smith's 7108.
- Silent actions: placing an item into the grid and taking it out onto the cursor, clicking an upgrade's button, clicking a second button with an upgrade held, clicking on the window's ground to drop it, placing an upgrade into an empty socket, and clicking on the filled socket.
- The grid refused the Seraphim a bow (1732) and her wings (2149), tinting the grid and the equipment's slots red as she held them, and took her sword (7901), matching query `0xE` because the bow and the wings have no sockets and the sword has one.

The claims it bears: docs/re/blacksmith.md, "Who opens it" and "The work".

## Dwarf smithing button, tooltip and window at level 1 with skill 33 at 5

**Seen** 2026-11-03 for #1820 in the running original under the driver (docs/03 §3.8), a Dwarf at level 1 given skill 33 at 5 (`skills learn 33 5`, #1925).

- In the equipment window, the smithing button appeared darker while the smith's window was shown.
- Resting on the button showed its tooltip with lines 2, 20 and 1.19 at skill 5, its panel centred 48 along and 16 above the control's corner.
- Left-clicking the button opened the smith's window with the Dwarf's own portrait and his third button's picture 1606.
- A second press hid the smith's window while leaving the inventory open.

The claims it bears: docs/re/blacksmith.md, "The Dwarf's smithing".

## Blacksmith tooltips and waiting lines at 50,44

**Seen** 2026-11-03 for #1821 in the running original under the driver (docs/03 §3.8), the Seraphim at level 1 at the smith of 50,44, with a sword of one socket in the grid and button 0's upgrade waiting for it.

- Hovering upgrade 8000 showed an empty first line, then its level, its `A`, the level it asks and its two bonuses, because no text for its type's number exists in `global.res`.
- Hovering the grid's item with the pointer in cell (1, 2) showed its tooltip at (96, 144).
- The waiting upgrade's lines appeared beside the grid as five lines, 20 pixels apart, with their letters starting from y 66.

The claims it bears: docs/re/blacksmith.md, "The window (`cUI_Blacksmith`)".

## Equipment slots and weapon sets while holding a smith upgrade

**Seen** 2026-12-27 for #6970 in the running original under its driver (docs/03 §3.8, `--mute`).

- Setup: new Bronze game as a Seraphim at the smith of 50,44 (creature 464, type 688), then a new Bronze game as a level 1 Dwarf at 3470,2779 (sector 54,43) with `god on`, `gold 50000`, `skills learn 33 1` and the Dwarf's smith window opened via `ui press UI_WND_EQUIPMENT smith`.
  Traced `0x693510` (`playSFX`, `thiscall`, `ptr,int`) and `0x67A7A0` (`thiscall`, `ptr,int,int,int,int`).
- With the Seraphim's smith window open, clicking button 0 (544, 224) held upgrade 8000 (cursor kind 5, item id 0) and tinted every equipment slot in `UI_WND_EQUIPMENT` red.
  Left-clicking occupied `UI_EQ_HELMET` (784, 426, holding type 4007) left slot 0 unchanged, kept cursor kind 5, and emitted no interface or voice sound.
  Left-clicking occupied `weapon0` (360, 723, holding item 18) lifted item 18 onto the cursor, emptied slot 13, and played 7005.
- With the Dwarf's `weapon0` emptied into the backpack (slots 12 and 13 empty), clicking button 0 (544, 224) held cursor kind 5 (8000) and left-clicking empty `weapon0` (360, 723) kept cursor kind 5 and logged `getSndType() Unknown sndtype: SOUND_FX_NOTMYITEM06_DWARF` from the `(9, 4)` `NOTMYITEM` refusal.

The claims it bears: docs/re/blacksmith.md, "The window (`cUI_Blacksmith`)".

## Dwarf smithing live skill 33 updates, waiting upgrade check and filled-socket tooltips

**Seen** 2026-12-27 for #6970 in the running original under its driver (docs/03 §3.8, `--mute`).

- Setup: new Bronze game as a level 1 Dwarf at 3470,2779 (sector 54,43) with `god on`, `gold 50000`, `skills learn 33 1`, `wear 4864 --slot 8` (ring 4864), `wear 1719 --slot 13` (level 10 mace 1719 with two static bronze sockets), and the Dwarf's `UI_WND_BLACKSMITH` opened via `ui press UI_WND_EQUIPMENT smith`.
  Traced `0x6A2230` (`thiscall`, `ptr -> int`), `0x5C8E90` (`thiscall`, `ptr,int,int -> int`), `0x6A2DF0` (`thiscall`, `ptr -> int`) and `0x6A2B20` (`thiscall`, `ptr -> int`).
- At skill 33 = 1, hovering buttons 0, 1 and 2 showed upgrades 8000 (`A` 6), 8020 (`D` 6) and 8042, all displaying own level 1 and asked level 1.
  Raising skill 33 to 25 while the window stayed open did not call `0x6A2230` and left button 0 at tier 0 (8000, `A` 6).
  Closing and reopening the smith window called `0x6A2230` once returning 1 and switched button 0 to tier 1 (8001, `A` 8).
- With mace 1719 (level 10) in the smith grid and upgrade 8001 waiting in socket 0 at skill 33 = 25 (cap `1 + ⌊25/4⌋ = 7`), `0x5C8E90(mace, 1, 25)` returned 0, `0x6A2DF0` returned 0, the mace's tooltip displayed level 10 in red, the work button stayed dark and no price appeared.
- Raising skill 33 to 65 while the window stayed open (cap 17, without closing or calling `0x6A2230`) gave `0x5C8E90(mace, 1, 65) = 1`, `0x5C8E90(upgrade_8001, 1, 65) = 1` and `0x6A2DF0 = 1`: the mace's level turned white, the work button lit up and `0x6A2B20` returned 1,393.
  Raising skill 33 to 105 while still open dropped the displayed price live to 1,090 (`1393 · 144 / 184 = 1090`), while button 0 remained tier 1 (8001, `A` 8).
  Closing and reopening the window updated button 0 to tier 3 (8003, `A` 12).
- Adding ring 4864 (level 3, 6 waiting lines) to socket 1 alongside waiting upgrade 8001 (5 lines; 11 lines total, above 7) switched the waiting lines beside the grid from font 1 to font 7.
  Clicking the work button at gold 50,000 deducted 1,392 (gold 48,608) and filled both sockets.
  Hovering filled socket 0 (8001) showed a blank line 1 followed by level, `A`, asked level and two bonuses (no price or damage line).
  Hovering filled socket 1 (4864) showed the plain white base-type name of type 4864 on line 1 (no quality square, no colour prefix) followed by level 3, physical damage 2–3, asked level 1 and two bonuses (no price or damage summary line).

The claims it bears: docs/re/blacksmith.md, "The window (`cUI_Blacksmith`)" and "The Dwarf's smithing".
