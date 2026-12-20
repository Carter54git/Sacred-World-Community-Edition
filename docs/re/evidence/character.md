# The evidence of docs/re/character.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The interface's list of the statistics window

**Seen** 2026-12-15 for #5322 under the driver (docs/03 §3.8), with the inventory's windows open in two new games of the Seraphim, as docs/re/evidence/inventory.md, "The interface's lists of the inventory's windows" tells.

- The driver's `ui` listed `UI_WND_STATS_CHAR` at (656, 0) 256 × 388 and its 30 `UI_STATIC`: eight along the top from (652, 11), ten rows of two down the sides at the columns 652 and 911 from the row 28, and two at the row 348.
- The copy of the agent found embedded in the window, the window their parent: `DEFAULT_BUTTON` at `+0x154`, (665, 49) 203 × 21; `UI_STAT_BTN_BASE` at `+0x210`, (898, 10) 34 × 33, both of the flags `0x8000005`; eight `DEFAULT_BUTTON` from `+0x2CC`, `0xBC` apart, at (888, 72 + 19i) 16 × 16, hidden (`0x8000000`); `STATIC` at `+0xE8C`, (656, 20) 256 × 286, and at `+0xF08`, (656, 306) 256 × 256, of the flags 1.
- Eight more `DEFAULT_BUTTON` from `+0x8AC`, `0xBC` apart, hidden, 0 × 0 at (0, 0) with no parent.
- At the field `+0xE48` a `cUI_BusyDlg` named `DEFAULT_BUSYDLG`, hidden (the flags 4), its two buttons at (346, 400) and (474, 400) 76 × 37.
- The field `+0x100` pointed at another window's control in each game, a busy dialog in one and a merchant's page in the other: no control of this window's.

The claims it bears: docs/re/character.md, "The window (`cUI_StatisticsChar`, `UI_WND_STATS_CHAR`)".

## The driver's list of the statistics window

**Seen** 2026-12-15 for #5327 under the driver (docs/03 §3.8), with the inventory's windows open in a new game of the Seraphim, as docs/re/evidence/inventory.md, "The driver's list of the inventory's windows" tells.

- At the level 1 `ui` listed under `UI_WND_STATS_CHAR` `DEFAULT_BUTTON` as `header` (`+0x154`) at (665, 49) 203 × 21 and `UI_STAT_BTN_BASE` as `close` (`+0x210`) at (898, 10) 34 × 33, then the 30 statics; no "+".
- After the driver's `level 2`, the skills' panel shown: `DEFAULT_BUTTON` as `plus0` (`+0x2CC`) at (888, 72) and `plus1` (`+0x388`) at (888, 91), 16 × 16, and no other "+".
- `ui press UI_WND_STATS_CHAR header` (766,59) turned the panel to the attributes: `plus0` to `plus7` listed at (888, 72 + 19i), and the frame showed the six attributes, each with its "+", and the points 1.
- `ui press UI_WND_STATS_CHAR close` (915,26) hid the inventory, the equipment and this window: `ui` then listed the bar, the column and the window of `+0xCC` alone.

The claims it bears: docs/re/character.md, "The window (`cUI_StatisticsChar`, `UI_WND_STATS_CHAR`)".

## The driver's list of the statistics window's backgrounds

**Seen** 2026-12-15 for #5334 under the driver (docs/03 §3.8): a new game of the Seraphim on bronze at the level 1, the first windows closed, `ui press UI_WND_TASKBAR UI_TB_INVENTORY`.

- Under `UI_WND_STATS_CHAR`, `ui` listed `DEFAULT_BUTTON` as `header` (`+0x154`) and `UI_STAT_BTN_BASE` as `close` (`+0x210`) at their places, then `STATIC` as `background0` (`+0xE8C`) at (656, 20) 256 × 286 and `STATIC` as `background1` (`+0xF08`) at (656, 306) 256 × 256, then the 30 statics.
- It listed no "+" and none of the eight buttons of `+0x8AC`.

The claims it bears: docs/re/character.md, "The window (`cUI_StatisticsChar`, `UI_WND_STATS_CHAR`)".

## `DEFAULT_SKILLS` 0: a new Seraphim, a load and an import

**Seen** 2026-12-17 for #5656 under the driver (docs/03 §3.8): `Settings.cfg`'s line `DEFAULT_SKILLS : 1` set to 0 before the host's start and set back after; the traces `0x81F5F0` with its answer and `0x60C8ED` reached.

- A new game of the Seraphim on bronze: the getter answered once, its low byte 0, and `0x60C8ED` was reached in the same frame; the driver's `skills` then read no slot, 0 skill points and 2 to learn, at the level 1 and the experience 0.
- The driver's `ui` listed no `points` on the taskbar; with the inventory open it listed `plus0` alone under `UI_WND_STATS_CHAR`, and the frame showed the skills' panel with the points 0 and no skill, the first row text 1099 in yellow with the count 2 and its "+".
- `ui press UI_WND_STATS_CHAR plus0` turned the panel to the learning mode: `plus0` to `plus7` listed and eight skills drawn, by their names 14, 2, 12, 25, 1, 3, 4, 10, each with its "+".
- `plus2` learnt 12 into the slot 0 at the base 1, 1 left to learn, the panel back to the skills with the slot 1's row text 1099 and the count 1 and `plus1` alone listed; `plus1` showed 14, 2, 25, 1, 3, 4, 10, 9, and `plus7` learnt 9 into the slot 1, none left to learn.
- `save r5656-l1`, then `load r5656-l1` from within the game: the getter did not run again, and the slots held 12 and 9.
- `main-menu`, then `load r5656-l1` from the main menu: the getter answered 0 and `0x60C8ED` was reached; the slots held none, 2 to learn.
- 25 and 14 learnt through the window, `export 0`, `main-menu`, `new-game --import 0`: the getter answered 0 and `0x60C8ED` was reached; the imported Seraphim of the level 1 and the experience 0 held no skill, 2 to learn.
- 14 and 2 learnt through the window, `experience +1`, `save r5656-xp1`, `main-menu`, `load r5656-xp1`: the getter answered 0, `0x60C8ED` was not reached, and the slots held 14 and 2.
- `main-menu`, `load r5656-l1`, then `level 2`: 1 skill point and 2 to learn; `level 3`: 3 skill points and 3 to learn.

The claims it bears: docs/re/character.md, "The setting `DEFAULT_SKILLS`" and "The window (`cUI_StatisticsChar`, `UI_WND_STATS_CHAR`)".
