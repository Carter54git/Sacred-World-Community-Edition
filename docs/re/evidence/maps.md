# The evidence of docs/re/maps.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The people at a new game's start

**Seen** 2026-12-13 for #5147 under the driver of #448 (a Seraphim's new game on bronze, then the main menu and a Daemon's new game in the same run):
- the traces: the area's flag's setter `0x61DED0` (`thiscall`, its area, its bits and its network byte) and the walk `0x6263B0` with the view's point (`+0x1C`, `+0x20`) and its return, both from the main menu on;
  in the map's people (`0x49A350`), the probe `0x49A41B` reading the `+8` word of each of the table's 256 entries, and the probe `0x49A432` reading the 16 bytes of each entry it keeps;
- the Seraphim's new game: the first walk began with the view at (−18432, 112151), its return `0x62AC21`, and flagged the areas 24 and then 6, each with the bit 1; the next walk, the view at (34799, 137951), flagged the area 1;
- the world map opened at once (M), before a step: the words `+8` read 1 for the areas 1, 6 and 24 and 0 for every other;
  the map kept 12 entries each frame, five of the area 1 at (3360, 2513) of the kind 3 and (3374, 2541), (3423, 2550), (3253, 2573) and (3259, 2713) of the kind 0, and seven of the area 6 at (1652, 2395) of the kind 3, (1734, 2391), (1713, 2485) and (1801, 2453) of the kind 0, (1762, 2395) and (1747, 2503) of the kind 2 and (1813, 2393) of the kind 1;
- the frames: about the monastery five icons, four traders' bags and the horse trader's horseshoe, whose picture holds a bag beside it; scrolled to the north-west, seven in the walled town, three traders' bags, two combat masters, a smith and the horse trader, and the frontier's eight red dots about the sector 33,39, on empty land with no place's name;
- the Daemon's new game (the hero at 352,1722, the sector 5,26): the same first walk at (−18432, 112151), flagging the areas 24 and 6 (`initRegion(110)`, `initRegion(10)`), then the walk about the hero, flagging the areas 0 and 59 (`initRegion(0)`, `initRegion(60)`);
  the words `+8` read 1 for the areas 0, 6, 24 and 59 alone, and the map kept 8 entries, the seven of the area 6 and the area 59's (5414, 5168) of the kind 0, which lies below the map's pictures; no icon showed about the hero.

The claims it bears: docs/re/maps.md, "The places, the people, the portals, the frontier and the pacified areas"; docs/re/spawning.md, "The sectors' functions".

## Portal icons on the world map and detailed maps

**Seen** 2026-12-25 for #6362 under the driver (`--mute`, docs/03 §3.8) in the Ancaria Seraphim and Underworld Dwarf runs of `docs/re/evidence/netscript.md`, "Quick-travel portals in Ancaria and the Underworld", opening `UI_WND_MEGAMAP` via `UI_TB_MAP`.

- In Ancaria with portals 0 and 1 unlocked (`portals[3]`), moving into Hedgenton's sector `(48, 34)` without unlocking portal 9 (bit 9 clear) and opening `UI_WND_MEGAMAP` drew the same blue-white arch icon (image `125`) at Hedgenton under the hero cross as at unlocked portals 0 and 1.
- In Underworld `uw-start-4868` after visiting and unlocking both `UW_01` at `(1778, 1463)` (`hex=4000`) and `UW_02` at `(1027, 996)` (`hex=8000`), opening `UI_WND_MEGAMAP` showed the white hero cross at `(1778, 1463)` and frontier dots with no portal icon anywhere on the world map.

The claims it bears: docs/re/maps.md, "The places, the people, the portals, the frontier and the pacified areas".

## Cave entrance and pin in the lens

**Seen** 2026-11-21 under the driver: the cave's entrance of (3084, 2549), the image 126, on its cliff in the lens about the Seraphim set at (3086, 2551), and the pin in the lens with its needle's point 16 pixels left of and above its point, as the cursor's.

The claims it bears: docs/re/maps.md, "The overview map (`UI_WND_OVERVIEWMAP`, `cUI_OverviewMap`)".

## Region kill counter at the Seraphim's start

**Seen**: the southern core's line with 7500/7500 at the Seraphim's start.

The claims it bears: docs/re/maps.md, "The overview map (`UI_WND_OVERVIEWMAP`, `cUI_OverviewMap`)".

## RegionCounterZero1 run through the driver

**Seen** in part 2026-11-23 for #3480 (the driver of #448, the Seraphim's new game): the driver's `script RegionCounterZero1`, run as the engine's case runs it (`0x46BF40` with no object), ran `QIS_OnSetUp5081`, `QIS_Trigger5081` and `QIS_OnEnter5081` in its frame, the quest set up, triggered and entered at once; the count's fall, the warning's info line and the engine's event `0x1A` were not staged, the driver writing no region's count.

The claims it bears: docs/re/maps.md, "The overview map (`UI_WND_OVERVIEWMAP`, `cUI_OverviewMap`)".

## World map quest tooltip at the Seraphim's start

**Seen** 2026-10-30 for #1561 in the running original at 1024 × 768 (a Seraphim at the start): opening `UI_WND_MEGAMAP` and hovering the first quest's icon showed its title in font 2 at the pointer's right over grey `0x7F7F7F7F`.

The claims it bears: docs/re/maps.md, "The render (`0x6C9F60`)".

## Overview creature dots and single-player party list

**Seen** 2026-10-30 for #1571 in the running original (a single-player Seraphim game, holding Tab for `UI_WND_OVERVIEWMAP`):
- the hero dot showed `0xFFFFE400` (`ffe400`), townsfolk blue, traders yellow, wolves red and grey once killed, a dialogue's townsperson white, and no animal of the farm was drawn;
- in a game of one, the party list (`0x601EF0`) did not hold the hero.

The claims it bears: docs/re/maps.md, "The lens and the fog of war".

## World map pin and close buttons under the pointer

**Seen** 2026-11-21 for #2933 in the running original (`UI_WND_MEGAMAP`): hovering the pin and close buttons made each glow (`0x8000000`) and show its tooltip (`UI_TOOLTIP_MAP1` or `UI_TOOLTIP_MAP2`) centred 20 pixels above its top's middle as the bar's are; the pin's button showed its second image, 231, while the pin's mode held, and the close button hid the map as it was pressed so that image 233 was not seen.

The claims it bears: docs/re/maps.md, "The pin".

## Overview map gating, click pass-through and window order

**Seen** 2026-10-30 for #1562 in the running original (`UI_WND_OVERVIEWMAP`):
- holding Tab while the world map (`UI_WND_MEGAMAP`) was shown did not show the overview map;
- clicking inside the overview map walked the hero (it took no click);
- the inventory's windows drew under the overview map and the quest book over it.

The claims it bears: docs/re/maps.md, "The overview map (`UI_WND_OVERVIEWMAP`, `cUI_OverviewMap`)".

## Overview view point and hero dot offset

**Seen** 2026-11-25 for #3730 (#3609) in the running original under the driver (a Seraphim's new game, probing `0x6113C0` and `0x6113D0`):
- at the start of a new game with the hero standing at the middle of cell (3241, 2511), the world view's current point read (35039, 138072);
- on the overview map the hero's dot lay off the cross at the lens's twelfth of the plane while the view caught up with a walking hero, 5 pixels below the cross after hiding the equipment window (the view 60 above the hero), 43 pixels above the cross at the middle of sector 20,94 (whose upper side has no neighbour), and about 47 aside at the middles of sectors 20,95 and 22,95 (561 of the plane over the lens's twelfth).

The claims it bears: docs/re/maps.md, "The overview map (`UI_WND_OVERVIEWMAP`, `cUI_OverviewMap`)".

## Overview compass edge arrows at 0x6CFB56

**Seen** 2026-11-21 for #3245 in the running original (`UI_WND_OVERVIEWMAP`, probing marker direction at `0x6CFB56`):
- the main quest's edge arrow showed on the left edge at (165, 513) to (175, 523);
- at the Seraphim's start it showed on the bottom edge at (366, 632) to (376, 642), with the direction (−188, 341) probed at `0x6CFB56`.

The claims it bears: docs/re/maps.md, "The overview map (`UI_WND_OVERVIEWMAP`, `cUI_OverviewMap`)".

## World map key and taskbar button over a dialogue

**Seen** 2026-12-27 for #6874 under the driver (`--mute`, docs/03 §3.8): a Seraphim's new game on bronze started with `exec "new-game --class seraphim --leave-open"` so `UI_WND_TOOLTIP` (`Pre_Tutorial`, `(192, 130)`, `640 × 508`, links `Tutorial_Trigger` and `TT_KEINEMEHR`) stayed open.

- `key M`: `exec ui` listed `UI_WND_TASKBAR`, `UI_WND_MERC`, and `UI_WND_TOOLTIP`, with `UI_WND_MEGAMAP` still hidden.
- `exec "ui press UI_WND_TASKBAR UI_TB_MAP"` (click at `575, 746`, outside `UI_WND_TOOLTIP`): `exec ui` listed `UI_WND_MEGAMAP` (`0, 0`, `1024 × 768`, `+0x94`) shown alongside `UI_WND_TOOLTIP`.
- A second `key M`: `exec ui` showed `UI_WND_MEGAMAP` hidden again while `UI_WND_TOOLTIP` remained shown.
- `key I`: `exec ui` showed `UI_WND_INVENTORY`, `UI_WND_EQUIPMENT`, and `UI_WND_STATS_CHAR` open while `UI_WND_TOOLTIP` remained shown.

The claims it bears: docs/re/maps.md, "The window"; docs/re/netscript.md, "The talk's own end, and the world meanwhile".

## Region kill counts across loads

**Seen** 2026-12-27 for #6874 under the driver (`--mute`, docs/03 §3.8): a Seraphim's new game on bronze, tutorial dismissed, saved by `key F9` and `exec "save q8-test"`, then `exec "god on"`, `exec "spawn 313 --at +2,+0 --count 3 --hostile"`, and `exec "kill 10"` (3 kills in region 1, southern core, total `7500`).

- Traces: `0x6C707B` (`--stack int@eax,int@0x14`, logging `(remaining, total)` returned by `0x425430` in `cUI_OverviewMap::render` while holding `Tab`), `0x61B6F0` (in-game load), and `0x4252F0` (`cEngine::~cEngine` stats teardown).
- `key F8` (quick load): `0x61B6F0` ran at frame `12649`, `0x4252F0` did not run, and `key Tab --hold 3` logged `(7497, 7500)` at `0x6C707B` (frames `13280`–`13281`).
- `exec "load q8-test"` (in-game Esc menu `UI_WND_SAVEGAME` load): `0x61B6F0` ran at frame `14483`, `0x4252F0` did not run, and `key Tab --hold 3` logged `(7497, 7500)` at `0x6C707B` (frames `14578`–`14579`).
- `exec main-menu` followed by `exec "load q8-test"` (main-menu load): `0x4252F0` ran during `main-menu` at frame `15715`, `0x61B6F0` ran at frame `17492`, and `key Tab --hold 3` logged `(7500, 7500)` at `0x6C707B` (frames `17510`–`17511`).

The claims it bears: docs/re/maps.md, "The overview map (`UI_WND_OVERVIEWMAP`, `cUI_OverviewMap`)".
