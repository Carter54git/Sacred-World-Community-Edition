# The evidence of docs/re/questbook.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## Quest 9 and quest 1111 compass pictures

**Seen** 2026-11-23 for #3480: the quest 9 of the Seraphim's tree, entered by the driver's `script SelfTriggerQuest9`, its compass the cell (3201, 2473), showed its picture of the river bank by that cell and its icon there on the world map; the quest 1111, its compass a cell inside a dungeon, showed the dungeon's mouth outside, the way's cell (docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)").

The claims it bears: docs/re/questbook.md, "The right page".

## Dwarf overview at sector 56,39 and Upper Underworld dungeon island

**Seen** 2026-11-23 for #3479 (#3601; the driver of #448, the Dwarf of a new game, frames kept):
- the sector 56,39 has no cell to stand on within 24 of its middle, nor 56,40 and 57,40 (the hole of x 55 to 66), so the overview was taken from 55,39 and from its east side at x 3,555 to 3,560, where the cells nearer the hole may not be stood on: the fog of war covered every place but the discs about the cells the hero stood on, and none of them reached the hole's side, so no fade toward the missing neighbours showed;
- on the island of the dungeon's sectors 92 to 94, 16 to 19 (the Upper Underworld), the overview showed its ground in the discs the hero had explored, while the world map's lens held there over the hero's place was black all over, its pointer alone drawn: the island's sectors hidden, as the code has it;
- so the fades themselves were not seen there, the fog of a new game lying over the places where they fall (seen since, below).

The claims it bears: docs/re/questbook.md, "The lens's ground (`0x6CCBD0`)".

## Lens fades on island 20 to 22, 94 to 96 and switch outcodes

**Seen** 2026-11-25 for #3609 (the driver of #448, the Seraphim of a new game in god mode, the frames kept in the scratchpad):
- The island of the nine sectors 20 to 22, 94 to 96, no dungeon's and with no sector about it, was explored whole by the driver's teleports 15 cells apart, each stamping the day's disc, and the overview framed at each of its sectors' middles with the world's time stopped, beside a frame of the same scene without the overview.
- The lens's ground is such a frame less the world under it at the overview's alpha (128 of 255); over each square it was fitted as the converted picture times six vertex colours blended across the strip's triangles, by least squares where the fog of war was clear.
- Every vertex of the nine squares came out 0 or 1 within 0.05, as docs/re/questbook.md, "Per vertex" above gives, for the outcodes `0x00`, `0x07`, `0x1C`, `0x1F`, `0x30`, `0x3C`, `0x41`, `0x47` and `0x71`, but the top left of the three western squares, where their pictures are black; `0x1C` and `0x1F`, no values of the switch, black only what their links black, the right middle white.
- The fit's residual stayed at the frames' rounding, 1.5 to 1.8 a pixel over its three channels, so the blend is linear across each triangle and the alpha unchanged, a black vertex showing the world under the overview at 1 − alpha; with the lower half split from the left middle to the bottom right instead, the residual rose to 8 to 15 on the squares whose lower half fades, and a blend in linear light missed the ramps by 15 a channel against 0.7 to 3.
- The switch's other values were seen where the hero could stand on the vertex they black, the overview about it: the top left of `0x01` (4,18 and 63,46), the bottom left of `0x10` (10,23, 13,54, 34,23 and 74,45), the right middle of `0x20` (60,46), `0x38` (35,23), `0x40` (55,18), `0x43` (56,45 and 62,46), `0x61` (50,15, and 68,26 with its top left), `0x63` (58,17) and `0x70` (9,27, with its bottom left), each black within 0.08; the other vertices of those squares that the fog let be seen came out as the rule gives, the white ones at 0.65 to 1.15 where the fog's soft edge lay near; `0x21` and `0x60` (the sectors 8,26, 10,30 and 11,31, with no cell to stand on near their vertices) and `0x73`, which no sector has, were not seen.
- An unexplored neighbour is not a missing one: at the cell 3840,3840 in the middle of the continent, the corner of the sectors 59 and 60 by 59 and 60, explored only by the hero's disc there, the ground under the disc was its pictures' own (1.00 to 1.03 of them), where the three squares' vertices that meet there would be black if the fog counted; the lens reads the links alone, as the code has it.
- The lens kept its one scale, a twelfth of the iso plane, at the game's zooms 0.5, 1 and 2 (the same ground and fit at each), so the ramps of docs/re/questbook.md, "Per vertex" are 256 pixels across and 128 down on the screen whatever the zoom.
- The overview's point is the engine's world view's, which near the grid's rim stood off the hero (47 pixels of the lens aside of it, 564 of the iso plane, at the island's side sectors), so the overview there is not about the hero (the view's stop at the grid's rim, docs/re/drawing.md, "The view's point", #3730).
- At the overview's alpha a place without a sector showed the world at a quarter of its light where two blacks lie over each other (a place's square and its own diamond, or its diamond's right half under the next column's square, black there by its links and its picture) and at a half under one (a picture's corner that its vertices black whole), a step along the island's edge, as the order above has it.

The claims it bears: docs/re/questbook.md, "The lens's ground (`0x6CCBD0`)".

## Survival counter and time played probed at 0x424A60

**Seen** 2026-11-25 (the driver of #448, the Seraphim's new game, a probe of `0x424A60` reading `ECX` plus `0x570C`, `0x5700`, `0x56FC` and `0x56F4` once a second):
- the time played rose 961 to 965 milliseconds a real second; the counter stood at 0 while no hostile came near, rose as fast with a goblin beside her, stood through the driver's pause (no tick in 4.4 s) and again once she was teleported 50 cells from the goblin, while the time played went on;
- at her death by two goblins of the level 15, in the frame of the death's `changeDefPos(MULTI_START_WP, …)` line, the counter went from 34,106 to 0 and the resurrections from 0 to 1;
- a quick save at 19,846 and F8 gave 19,000, the time played the save's 46,088, and the next probe 0.37 s later 21,239, the load's own time in its first frame;
- a save through the menu at about 340,100, loaded from the main menu of a new run of the game, gave 340,525 at the first probe, with the time played at 49,700 against the save's 49,175: 340,000 and the 525 ms played since, foes beside her.

The claims it bears: docs/re/questbook.md, "The statistics' book (type 3, `cUI_StatsTab`)".

## Latest foes portrait tooltip hover hitbox

**Seen** 2026-11-23 in the running original (#3525, the driver of #448, the Seraphim's start, two goblin warriors of the level 3 spawned and killed by the driver, the book's statistics tab, the pointer moved a pixel at a time): the goblin warrior's name in white on the tooltips' dark panel with its border, the panel from about (585, 212) to (738, 242) for the first row (y 210), 13 pixels left of and 4 above the corner (598, 216) that the code gives (**hypothesis**: the window's border drawn out about its rectangle, not measured further), while the pointer stood within x 550 to 574 and y 208 to 224, the edges in (none at x 549 or 575, at y 207 or 225); the second row's portrait showed its own the same way, and the most frequent foes' portrait none.

The claims it bears: docs/re/questbook.md, "The statistics' book (type 3, `cUI_StatsTab`)".

## Level-4 history graph system font glyphs

**Seen** 2026-11-22 for #3418 (the Seraphim raised to level 4 by the driver): the graph's three maxima at x 400 and the count of levels kept, 3, at (400, 577) in the bitmap's glyphs 8 pixels apart, two digits of the red maximum 8 pixels from each other, square-cut and unsmoothed.

The claims it bears: docs/re/questbook.md, "The statistics' book (type 3, `cUI_StatsTab`)".

## Main-tab tooltip, class page, tab sounds and Silver statistics

**Seen** 2026-12-26 for #6686 (the original under its driver, docs/03 §3.8, `--mute --holder questbook-open-readings`).

- **Setup**: new Ancaria game on Silver (`new-game --class seraphim --difficulty silver`), teleported outside the monastery (`cell 3236,2530 0`), `god on`, spawned and killed one hostile level-5 goblin warrior (`spawn 76 --at +2,+0 --level 5 --hostile`, `kill 5`), opened the quest book (`L`), hovered main tab 1 at `(260, 110)` (unselected tab 1 corner `(236, 96)`), clicked tab 1 to inspect chapter 0, switched to tab 3 and hovered row 0's portrait at `(562, 215)`.
  Traced `0x6AF440` and `0x6B3F90` across `new-game`, ran `fpu`, and traced `0x6AEAC0`, `0x6AF0E0` and `0x6B1880` across tab clicks, close and reopen on tab 3 and tab 0.
- **Main-tab tooltip (`Q1`)**: hovering tab 1 at `(260, 110)` showed the borderless dark tooltip box of `UI_TOOLTIP_QBOOK_HERO` spanning pixels `x = 268..314`, `y = 96..119` (`47 × 24`), its top-left corner at `(268, 96) = (236 + 32, 96)` with no border drawn around it.
- **Window-init thread (`Q3`)**: `trace 0x6af440` and `trace 0x6b3f90` armed on the main menu fired during `new-game` on OS thread `46924` (the process's first/main thread, where `WinMain` sets 24-bit x87 precision), whereas `fpu` reported the render thread `23288` (`0x5AF8`) holding x87 control word `0x027F` (53 bits).
- **Right-page top and Hero's Book class page (`Q4`, `Q11`)**: on tab 0 (one-line title of quest 1), the `256 × 256` minimap occupied exact rows `y = 204..459` (`y = 203` and `y = 460` were parchment).
  On tab 1 chapter 0 (Hero's Book class page), the Seraphim's class title (text `9010`) appeared in red font 6 at the top of both the left page and the right page above the class description and class portrait.
  Every full line of the Seraphim's class description stretched flush to both margins of the left page with expanded word spacing, while the paragraph's final short line stood left-aligned.
- **Tab clicks and reopen on tab 3 (`Q10`)**: tracing `0x6AEAC0`, `0x6AF0E0` and `0x6B1880` showed:
  - clicking tab 3 from tab 0 at `(400, 110)` invoked `0x6AF0E0` (tab changed, playing `(14, 2, 9)`) and `0x6B1880` (playing `(14, 2, 10)`);
  - clicking tab 3 again at `(400, 90)` invoked `0x6AF0E0` (unchanged, returning early) and `0x6B1880` (`(14, 2, 10)`);
  - closing on tab 3 (`L`) invoked `0x6AEAC0` alone (`(14, 2, 8)`);
  - reopening on tab 3 (`L`) invoked `0x6AF0E0` and `0x6B1880`, then `0x6AEAC0`, `0x6AF0E0` and `0x6B1880` (one `(14, 2, 8)` and two `0x6B1880` / `(14, 2, 10)` calls);
  - clicking tab 0 from tab 3 at `(184, 110)` and clicking tab 0 again at `(184, 90)` produced the same `0x6AF0E0` and `0x6B1880` sequence as tab 3.
- **Silver bronze-level conversion (`Q14a`)**: spawning a level-5 hostile goblin warrior (type 76, health `112/112`, level 5) on Silver and killing it in one strike recorded `4` in the Most Frequent Opponents `UI_STATS_MAX_LEVEL` column (matching `0x5522D0(5) = 4` on Silver).
- **Latest-foe tooltip (`Q15`)**: hovering row 0's portrait at `(562, 215)` displayed the goblin warrior's name left-aligned inside the bordered dark panel (style `0x1B`).
- **Frequent-foes column headers (`Q18`)**: on tab 3, all three headers rendered on a single line centred over their columns without wrapping, spanning `x = 585..676` (92 px, centre `630.5`) for `UI_STATS_MAX_LEVEL`, `x = 689..742` (54 px, centre `715.5`) for `LOG_1078_2HIT`, and `x = 769..845` (77 px, centre `807.0`) for `UI_STATS_COUNT`.

Cites: docs/re/questbook.md, "The window", "The main tabs", "The books", "Its chapters and their bookmarks", "The right page", "Sounds and keys", "What the hero's and the information's books share", "The hero's book (type 1, `0x6B0E00`)" and "The statistics' book (type 3, `cUI_StatsTab`)".
