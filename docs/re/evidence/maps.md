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
