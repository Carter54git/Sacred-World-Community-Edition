# The evidence of docs/re/containers.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The start's book stand on the pond's island

**Seen** 2026-11-03 for #1877 in the running original.
The hero walked over the bridge to the start's book stand on the pond's island, the way ending at the first cell beside its closed cell.

The claims it bears: docs/re/containers.md, "The hero's order".

## Container item levels on bronze at hero level 30

**Seen** 2026-11-19 for #2858 in the running original on bronze with the Seraphim raised to level 30, tracing the item maker `0x5D5080`.
- The start's `chest_sera2` in the sector 50,39 of the levels 1 to 4 made its 2149 at the level 1, of the key 0.
- The chest of `fillchest_chestR13_120` in the sector 97,10 of the levels 18 to 31 made its random item 6534 at the level 18, of the key 0.

The claims it bears: docs/re/containers.md, "The contents (`FillChest`)".

## The Dwarf's start chest cannon

**Seen** in a frame of the original: the Dwarf's start's chest gave a cannon 3015 (the category 33), his attack and resistance with it 33 and 17.

The claims it bears: docs/re/containers.md, "The contents (`FillChest`)".

## Palisade gate Tyr_Orcs_1_A trigger latch

**Seen** 2026-11-04 for #2004 under the driver of #448, in the Daemon's game with `bt_torauf6002` run, tracing `trigger-set` and `trigger-reset`.
- The gate `Tyr_Orcs_1_A` (5678, cell 870,2953) unbarred (`0x8000` → 0), a click opened it (0 → `0x4001`, latched), and a second later a reset of `0x4000` alone freed the latch (`0x4001` → 1), so that the gate stood open as any door.
- A click on the open gate then closed nothing within 8 s (no reset traced), which one try does not explain.

The claims it bears: docs/re/containers.md, "The triggers' keys".

## The town stash window at (3435, 2580)

**Seen** 2026-10-30 for #1411 in the running original at the town stash at (3435, 2580).
- The window opened with its grid's cells drawn from (0, 20).
- A potion put into the town stash was found there again after the window closed and opened.

The claims it bears: docs/re/containers.md, "The town stash (5200)".

## Town stash isolation across saves and new games

**Seen** 2026-11-03 for #1970 in the running original at the town stash at (3435, 2580).
- A Seraphim's potion was put into the stash and the game saved; a Gladiator's new game after a restart found none.
- The Gladiator's potion was put in, then the Seraphim's save was loaded and found hers alone.
- A new Seraphim's game in the same process then found none.

The claims it bears: docs/re/containers.md, "The town stash (5200)".

## Hidden stashes in the Seraphim's new game

**Seen** 2026-10-30 for #1478 under the driver of #448, in the Seraphim's new game.
- The client logged `versteck x, y, floor` for 30 places about the start among some 800 lines in all.
- Hovering a stash showed the text of `VERSTECKMOUSEOVER` beside the hand cursor.
- Clicking a stash logged `WorkFunktion` of `VERSTECK` and dropped an item at the hero's feet.
- Afterwards the stash was gone, its blink stopped and the cursor over its cell showed nothing.

The claims it bears: docs/re/containers.md, "The hidden stashes (`MachVersteck`)" and "The mark of an event's cell".

## Cursed gold sparks and hidden stash blink timing

**Seen** in the running original under the driver of #448.
- At the cursed gold of (1050, 3500), an event of neither flag: the coloured squares with their grey stars over the gold.
- About a hidden stash's bush: a pale flash appeared in one frame of each 15 of a burst taken 0.56 s apart, so every 8.4 s or so (**estimate**), matching the 8.192 s of the code.

The claims it bears: docs/re/containers.md, "The hidden stashes (`MachVersteck`)".

## Well pick box at the Seraphim's start

**Seen** 2026-11-03 for #1586 in the running original at the well at the Seraphim's start (its box (−53, −47) to (52, 50), its cell's point at (560, 505) at the zoom 1).
- The cursor showed the hand from x 507 to 612 and from y 458 to 555, and the arrow at 505, 614, 456 and 557.

The claims it bears: docs/re/containers.md, "The mouse events (`MouseEvent`)".

## The well at the Seraphim's start

**Seen** in the original across new games: the well at the Seraphim's start (3252, 2524) gives one healing potion a game and does not blink.

The claims it bears: docs/re/containers.md, "The mouse events (`MouseEvent`)".

## The statue at 3236,2529: walks and closing

**Seen** 2026-11-26 under the driver of #448: the Seraphim's start, the statue in the middle of the square of four braziers south-west of the chapel's steps, its event at 3236,2529 of 50,39.
Traced: the functions' run (`0x46BF40`), `Popup` (`0x4A7760`), the talk's handler (`0x52AB70`) and the arrival (`0x53BA29`).
- From 3240,2534, south-east of the statue, the hero stepped onto the event's point, the cell's centre moved by 277 along both axes, in the cell 3241,2534, and the window opened 0.4 s after the click.
- From 3236,2541, south of it, its walk toward the point stopped against a brazier's closed cell (3239,2536) at 3239,2537, and the straight way from there to the point being clear, the window opened.
- From 3231,2524, behind the statue, the hero ran the diagonal toward the point and stopped against the pedestal at 3237,2530, and with neither a straight way to the point nor the cramped place, no function ran and no window opened.
- Closing: OK closed the window and ran `stein_ok`; Enter closed it and ran one function; Esc opened the menu over the game with the window staying; a left click on the ground beside it neither moved the hero nor closed it; the game's clock went on while it showed (11:01 to 11:04).

The claims it bears: docs/re/containers.md, "The mouse events (`MouseEvent`)", "The walk" and "The stones, the statues and the gravestones".

## Cursor hand edges on sloped ground and upper floors

**Seen** 2026-11-23 for #3525 in the running original under the driver of #448, moving the cursor a pixel at a time and taking a frame at each.
- A stash of the Seraphim's start on a slope, its ground's cell (3201, 2468) of the corner heights 10, 15, 15 and 10, standing at 3.8, the hero some four cells off at the zoom 1: down the column of the cell's centre the hand showed from y 194 to 240, the arrow at 193 and 241.
  The flat cells about it put that cell's rhombus at the height 0 from about y 191 to 240, where the driver's `point` put the cell's centre at its own height at y 210, 5 pixels above the height 0's 215.
- Quest 61's four events of the element of air on the floor 2 of the building at 857,1755 (their places of the level 2, `Init61` run by the driver's `script`; the floor's cells of the four took the bit `0x80`, by the driver's `cell-info`), the Seraphim on that floor at 861,1757: the hand showed over the 2 × 2 cells' rhombus at the height 0, from x 326 to 506 and from y 410 to 504 (sweeps 10 and 7 pixels a step), centred at (416, 457), 192 pixels below the four cells' centre as the floor drew them (416, 265), over the hall below, and the arrow over the floor's own cells.
- The same events laid by the Vampiress's `Init61`, she on the floor 1 under them at 862,1758 (its cells at the height 0 under the cursor): the arrow showed over the four cells, the floor 2's cells keeping their bit `0x80`.

The claims it bears: docs/re/containers.md, "The mark of an event's cell".

## Opening a chest and a barrel in start-seraphim

**Seen** 2026-10-28 for #1379 under the driver of #448, from the save `start-seraphim`, tracing `0x5C9840`, `0x4A02A0`, `0x5C9BA0`, `0x5D57C0` and the item maker.
- A click on the chest `chest_sera2` (5201, cell (3232, 2512) on the floor 1, four cells from the hero) walked the hero beside it and opened it, its lid up.
  Its receive ran `fillchest_sera` with the chest's id, whose two `FillChest`s of `0x02` made the rune 5394 and the item 2149 (the item maker, `0x5D57C0`, the sub-kind 4 each), then `dropItems` threw both to points beside the hero (the log's `(−1000, 80, 0)`), where they lay.
- A click on the barrel 5207 of `chestR1_30` (cell (3225, 2522)) ran `fillchest_chestR1_30`, its `FillChest` of the value 350 making one item, thrown to the hero; the barrel stayed, open.

The claims it bears: docs/re/containers.md, "The hero's order", "The container (`cChest3D`)" and "The contents (`FillChest`)".

## World clicks while UI_WND_CHEST is shown

**Seen** 2026-12-27 for #6783 under the driver of #448, in a new bronze Seraphim game (`god on`) at town stash 211 (type 5200, cell 3435,2580, trigger 4093), tracing `trigger-set`, `trigger-reset`, `0x5C9840`, `0x6ACD80`, `0x618090` and `0x6172C0`.
- Clicking stash 211 opened `UI_WND_CHEST` (`trigger 4093` `0x0` → `0x1`, with `UI_WND_INVENTORY`, `UI_WND_EQUIPMENT` and `UI_WND_STATS_CHAR` shown), and moving the hero via `cell 3431,2581` projected stash 211 to `(551, 376)` in the uncovered gap between `UI_WND_CHEST` (`y` 0–354) and `UI_WND_INVENTORY` (`y` 379–658), right of the tabs (`x` 456–638); `state` at `(551, 370)` reported no UI control under the cursor.
- Left-clicking `(551, 370)`, `(551, 374)` and uncovered ground `(600, 368)` reached `0x618090` on every click, never called `0x6172C0`, never moved the hero, never fired `trigger-reset` or `0x5C9840`, and left `UI_WND_CHEST` open with trigger 4093 at `0x1`.
- Closing the windows (`UI_STAT_BTN_BASE` close / `Escape`) ran `0x6ACD80`, `0x5C9840` and `trigger-reset` on trigger 4093 (`0x1` → `0x0`).

The claims it bears: docs/re/containers.md, "The town stash (5200)".

## Dwarves' chests 5195 and shared chestTrigger

**Seen** 2026-12-27 for #6783 under the driver of #448, in two new bronze Seraphim games (`god on`), tracing `trigger-set`, `trigger-reset`, `0x46BF40`, `0x4AC940` (`Gewinn`) and `0x5C9840`.
- Before any dwarves' chest opened, barrel `chestR1_30` (1356, type 5207, cell 3225,2522) and dwarves' chest 1325 (type 5195, cell 744,3989, sector 11,62) both carried trigger 2268, state `0x0000`, closed and not walkable.
- Clicking chest 1325 logged `trigger-set` on trigger 2268 (`0x0` → `0x1`), `0x5C9840`, `WorkFunktion (2 "super_kiste", 1325, 0)`, four calls to `0x4AC940` and a second `0x5C9840` (sub-kind 1); both 744,3989 and barrel 3225,2522 changed to trigger 2268, state `0x0001`, open and walkable.
- Entering unloaded sector 13,69 while trigger 2268 was `0x0001` spawned dwarves' chest 1027 (cell 835,4437) already open with its lid off, and clicking it logged no `trigger-reset`, no `super_kiste` and no `0x5C9840`.
- In the second game, teleporting to 846,4361 (sector 13,68) loaded chest 1412 (cell 844,4359, sector 13,68) and chest 1387 (cell 835,4437, sector 13,69) together at trigger 2268 state `0x0000`; clicking 1412 set trigger 2268 (`0x0` → `0x1`), ran `super_kiste` (four `0x4AC940` calls) and emptied 1412.
- Moving to 837,4439 with sector 13,69 still loaded and clicking 1387 once logged `trigger-reset` on trigger 2268 (`0x1` → `0x0`, 835,4437 closed and not walkable), `super_kiste` (four `0x4AC940` calls) and a second `0x5C9840` (sub-kind 2), leaving 1387 unemptied.
- Clicking 1387 a second time logged `trigger-set` on trigger 2268 (`0x0` → `0x1`, 835,4437 open and walkable), `super_kiste` (four more `0x4AC940` calls) and a second `0x5C9840` (sub-kind 1), emptying 1387; a third click logged nothing.

The claims it bears: docs/re/containers.md, "The contents (`FillChest`)" and "The triggers and the locks".
