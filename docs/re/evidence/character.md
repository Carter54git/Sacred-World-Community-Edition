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

## Skill-level effects in font 7 at Seraphim level 14

**Seen** 2026-11-01 for #1715 in the original under its driver (docs/03 §3.8): the Seraphim at level 14.

- Magic Lore 5 showed four lines of +39 % and the next level's four lines of +46 %, and Weapon Lore 7 showed +52 % and +58 %, drawn in a smaller font (font 7) than the descriptions'.

The claims it bears: docs/re/character.md, "The hovered lines and their panels" and "The skills' effects".

## Selected art 1071 damage at Seraphim level 15

**Confirmed** 2026-11-01 for #1545 on the original's numbers at the Seraphim's level 15 with art 1071 at level 3 (`f` 0.9), from her `stats`' damages and multipliers.

- The panel showed 59-82 physical, 0-0 fire and magic, 65-81 poison and 124-163 total, and the lower panel's line showed 126-166.

The claims it bears: docs/re/character.md, "The hovered lines and their panels" and "The combat art's damage".

## Point spending and skill learning at Seraphim levels 3 and 5

**Seen** 2026-10-30 for #1522 in the original under its driver (docs/03 §3.8): the Seraphim at levels 3 and 5.

- The skills list showed her two starting skills, the "New Skill" row and its count, and the learning mode's eight skills (`12, 25, 1, 3, 4, 10, 9, 22`); Magic Lore was raised to 3 and refused at the hero's level, and Long-handled Weapons was learnt into the third slot.
- Two points on `a0` at level 3 made `A` 34, `D` 31.6 and health 155/155 become 155/161 (most health 161, current health kept).
- At level 5 a point each on `a1` and `a3` made the most health 204 and the resistances' factors 1.2299, 1.2299, 1.2012 and 1.2476 times their sums in `stats`.
- The taskbar's "+" pulsed while points waited.

The claims it bears: docs/re/character.md, "Spending the points (`0x6A6110`)".

## Statistics window values at the Seraphim's start

**Seen** 2026-10-30 for #1521 in the original under its driver (docs/03 §3.8): a new game of the Seraphim on bronze.

- The statistics window showed the name, the level, the two skills of level 1 in tomato red, health 119/119, 300 to the next level, `A` 28, `D` 26, 0 %, weapon damage 30-33 with its icon, resistances 8 with their four icons, and the gold.

The claims it bears: docs/re/character.md, "The window (`cUI_StatisticsChar`, `UI_WND_STATS_CHAR`)".

## Hovered panels and killed goblin warrior at the Seraphim's start

**Seen** 2026-10-30 for #1525 in the original under its driver (docs/03 §3.8): a new game of the Seraphim on bronze.

- Hovering the lower panel lines showed each panel in its upper-panel place: the attributes list under the health line, the empty foe panel before any kill, the weapon kinds' `0-0`, the bonuses 41 % and 20 %, pace 132, and attack speed 154.
- After striking and killing a level-2 goblin warrior, the foe's record stayed empty after a strike and filled at the kill with 61 health (its most) and hit chances 67 % and 31 %.

The claims it bears: docs/re/character.md, "The hovered lines and their panels".

## Dark Elf fixed weapon damage line against level-1 thief strikes

**Seen** 2026-11-21 for #2935 in the original under its driver (docs/03 §3.8): a new game of the Dark Elf on bronze.

- At her start, the statistics window's weapon damage line showed `11-19` for her fixed right-hand weapon (class 0, item 7903, `Weapon.pak +0x1E` 0), while her strikes on a thief of level 1 took 23 to 25 of its health.

The claims it bears: docs/re/character.md, "The window (`cUI_StatisticsChar`, `UI_WND_STATS_CHAR`)".

## Skill and attribute descriptions at Seraphim level 14

**Seen** 2026-11-01 for #1714 in the original under its driver (docs/03 §3.8): the Seraphim at level 14.

- Hovering Magic Lore's name, Concentration in the learning mode, and Strength showed each description in the lower panel's place, wrapped at width 234 and justified in font 1.

The claims it bears: docs/re/character.md, "The hovered lines and their panels".

## Item skill bonuses at Seraphim level 14

**Seen** 2026-11-01 for #1717 in the original under its driver (docs/03 §3.8): the Seraphim at level 14 wearing four pieces of her set and holding the two-hander 2024.

- The statistics window showed Magic Lore 5 and Weapon Lore 7 in blue where item and set bonuses raised them.

The claims it bears: docs/re/character.md, "The hovered lines and their panels".

## Close button sparkle at a level-up

**Seen** 2026-11-01 for #1720 in the original under its driver (docs/03 §3.8): a hero levelling up while the inventory's windows are open.

- The close button (`UI_STAT_BTN_BASE`) sparkled for about a second at the level-up.

The claims it bears: docs/re/character.md, "The hovered lines and their panels".
