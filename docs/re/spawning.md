# Spawning: how the world is peopled

Recovered from the GOG `Sacred.exe` 2.28 with Ghidra 12.1.4 on 2026-10-20 (#215).
The record formats are in [docs/02 §7.3](../02-data-formats.md#73-the-opcode-space-141-and-113); the record walker in [docs/re/netscript.md](netscript.md).
Status: **confirmed** on the code and on the trees' listings unless marked otherwise.
Implemented in `opensacred-convert` (`text_repairs`), `opensacred-game` (`banishing_runes`, `npcs`, `npcs/fills`, `npcs/kept`, `npcs/levels`, `npcs/placing`, `npcs/reading`, `npcs/records`, `npcs/tests/arming`, `scripts`, `sectors`, `spells`, `spells/chains`) and `opensacred-rules` (`explored`, `fight/base`, `fight/levels`, `fight/rules`, `fight/templates`, `quests`, `spawning`) (generated from the code's citations of this note).

## The sectors' functions

Every NetScript tree has a function `Sector<x><yyy>Init` and a function `Sector<x><yyy>Enter` for nearly every sector of the world (5,694 and 5,720 of them, the same in every tree; the engine builds the names with `Sector%d%3.3dInit` and `…Enter`, `…Exit`, strings at `0x94F088`, `0x94F0C0`, `0x94F0F8`; no tree has an `Exit` function).
48 of them are named another way, `Sector28Enter` for sector 0,28, which the engine's format names `Sector0028Enter`; **hypothesis**: they never run.

When the sector at the centre of the view changes (`0x6288F0`, `0x62A5C0`, both calling `0x6263B0`), the engine walks that sector and its eight neighbours in two passes.
Each pass takes the nine places in the order of a sector's neighbours (docs/02 §5.1: (x − 1, y − 1), (x, y − 1), (x + 1, y − 1), (x + 1, y), (x + 1, y + 1), (x, y + 1), (x − 1, y + 1), (x − 1, y)) and the centre last.

- The first pass: each sector of the new 3 × 3 whose record (`+0x30`) lacks bit `0x400` gets it and runs its `Init` function, once (`0x626430` to `0x62643B`, `0x493680`; `0x626130` does the same for a sector that a network game's message names, `0x7E57A1`);
  before it, the runner runs its region's `Init` (`0x492880`, #585): the region of the sector's area (the byte `+0xD7` of its information, `0x622D50`, by the table at `0x95CBFC`, `0x602250`), named `Region%dInit`, once per region in a game of one player, whichever of its areas' sectors comes first (the regions run kept in a tree at the interpreter's `+0x350`), and none for a region that the tree has no function of;
  of a name that the tree holds more than once (`Region2Init` and `Region2Init#2` of the converter), the cache of the sectors' and the regions' names (`+0x7534`, filled at `0x46A5C3`) keeps the first in its low word and the last in its high, and the runner runs the high one first, then the low; a sector's own runner runs only the low one;
  the regions' `Enter` and `Exit` (below, "The regions' `Enter` and `Exit`") run theirs the same way, so that a name held three times runs its last and its first and never its middle one (`Region13Enter#2` of the converter);
  **seen**: `Region110Init` ran its second function and then its first, and `Region21Enter` its `#2` and then its first (docs/re/evidence/spawning.md, "Regions entered and left");
  the first `Init` of each area not flagged before sets the area's flag (below, "The areas' flag") and logs `cInterpretSQW::initRegion(%d)` with the region, a region already run or not;
  the runner sets neither the current sector (`0x94E08C`, `0x94E090`) nor the `Init`'s byte `+0x13`, which the sector's own `Init` sets after it, so a region's `Init` runs outside any sector's (all **confirmed** by code 2026-10-25);
- The second pass, place by place: the new 3 × 3's sector at the place runs its `Enter` function where it comes into the 3 × 3 (`0x6261A0`, `0x4939F0`, which sets bit `0x800` and posts a weather event), then the old 3 × 3's sector at the same place runs the exit handler where it leaves it (`0x6262A0`, `0x4954C0`).

So every `Init` of a walk, its regions' among them, runs before the walk's first `Enter`, and the `Enter`s and the exits alternate by place.
**Seen** (docs/re/evidence/spawning.md, "Regions entered and left"): a teleport ran the nine `Init`s and then the `Enter` of (x − 1, y − 1) of the new 3 × 3, the exit of (x − 1, y − 1) of the old, and so on; a step from 55,31 to 55,30 ran its three `Enter`s before its three exits, the step back its three exits first.

**The areas' flag** (bit 0 of `+8` of an area's entry of 24 bytes in the areas' table, `0x61D450`, kept at `0xAD7738`): the area initialised, whose people the world map and its lens show (docs/re/maps.md, "The places, the people, the portals, the frontier and the pacified areas").

- The table is made with every flag clear as the engine is made (`0x60ADF2`) and freed as it is destroyed (`0x60D540`, `0x61D4F0`), so a new game starts with none.
- The region's runner sets it (`0x61DED0` with the bit 1, at `0x4929A3`) before its log, at the first `Init` of a sector of an area whose flag is clear; it is the only setter in a game of one player.
- So an area is flagged once a walk's first pass marks a sector of it seen (`0x400`), and the flags follow the sectors' bits: no other code marks a sector seen in a game of one player (the other two sets of `0x400`, `0x626130` and `0x626657`, are a network game's).
- A load reads the table whole with the save (`0x61B6F0`, `0x61DE30`; docs/re/saves.md, "The file"), as it reads the sectors' flags.
- A network game also sets and clears a flag by its events `0x185` and `0x186` (`0x7DF1B7`, `0x7DF1D2`) and sends and takes the table whole (`0x7E70C0`, `0x7E8EA0`); the other callers of `0x61D450` read the flags or write the entries' other fields.

**Seen** (docs/re/evidence/maps.md, "The people at a new game's start"): at the Seraphim's start the flags of the areas 24, 6 and 1 alone, set in that order by the two walks of the new game (below, "The new game's first walk"); at the Daemon's those of 24, 6, 0 and 59.

While they run, the script's current sector is in the globals `0x94E08C` and `0x94E090`, the interpreter's byte `+0x13` is set during an `Init` and `+0x12` during an `Enter`, the ten values of `SpawnValues` (`0xAB785C`) are cleared before each, and the `MakeGroup` rules (`0xAB7850`) before each `Enter`.

What they hold:

- `Init`: the sector's `SpawnValues`, its placed monsters (1,053 `CreateNPC` records, 909 of them hostile with tag `0x08`), which persist, and closed triggers with their cells (`CreateTrigger`, `TriggerPatch`, docs/re/movement.md, "The chests' cells");
- `Enter`: the sector's `SpawnValues`, its villagers and animals (1,764 `CreateNPC` records and `CreateObj` records), made again at every `Enter`, its `MakeGroup` rules and its `FillSector` records.

`FillSector`'s creature maker `0x480D40` (its one caller is `0x47E6A8`) marks a creature made during an `Enter` with `+0x2B8` bit `0x80` and `+0x14` bit `0x80000000` (`0x4811B7`), and `CreateNPC` (`0x482510`) marks its own with `+0x14` bit `0x80000000` alone (`0x485022`); the objects made during an `Enter` carry `+0x14` bit `0x10000000` too (seen in the original, #1103).
The maker's object takes that bit from `sdk_CREATE`'s last argument, which the maker gives the interpreter's `Enter` byte (`0x480DE1`; the bit set at `0x5FB695`).
`CreateObj` gives `sdk_CREATE` the same byte (`0x48728B`–`0x48729D`) and marks its object of an `Enter` with `+0x14` bit `0x80000000` too (`0x48877D`).
An effect of an `Enter` so carries both bits, whatever its type: `sdk_CREATE` sets `0x10000000` after the FX set-up has cleared it for a persistent type (docs/re/effects.md, "The set-up: one system per type").
**Seen**: at their sectors' exits the fires 886 of the `Enter`s about the Seraphim's start carried `+0x14` `0x90000006`, and a gate 802 `0x90000002` (docs/re/evidence/spawning.md, "Effects at their sectors' exits").
For a dryad ghost (the type 1162, docs/re/effects.md, "The dryad ghost") the maker returns the ghost's dummy at `0x4812FD`, past the marks of `0x4811AE`–`0x4811BE`, and the ghost's event `0xA6` makes that dummy with the argument 0 (`0x5A597F`): the dummy carries none of the three marks, the ghost object the bit `0x10000000` alone.

The exit handler (`0x4954C0`) first empties the list of kept creatures (`+0x5A0`) of the leaving sector's record (`0x634970` at the sector's first cell), then walks every object of the object manager from the id 17 on (`0x5FE6D0`, `0x5FE000`), the players' heroes below it left out.
An object is the leaving sector's by where it stands as the sector leaves: in the world (`+0x14` bit 2 clear), its own `+0x18`, the sector's word of the object's position, is the leaving sector's (`0x495664`, against `0x6342C0` at the sector's first cell, `0x4955C9`).
Every move of an object (`0x5FCCB0`) writes that word for its new place (`sdk_SECTOR_RESOLVE`, `0x635C40`), so that an object that walks, or is carried, out of the sector that made it belongs to the sector it stands in from its first step there.
No trace of the sector that made an object counts: the exit reads neither a creature's home (`+0x2B9`, a position with its sector's word, which its maker sets, docs/re/ai.md) nor the object manager's lists of each sector's objects (its `+0x10`), which each move keeps by the place too (`0x5FCB70`).
An object out of the world (`+0x14` bit 2) counts as the leaving sector's at every sector's exit, whatever its word, where its query `0x52` answers other than 0 (`0x49567C`): a creature's `+0x200` bit 1 (`0x55D260`'s case at `0x55DEA9`, of the virtual table `0x891184` that every creature takes), every other class 0.
Nothing in `Sacred.exe` sets that bit: the creature's constructor clears the word (`0x52DE40`), and of the 315 stores at the displacement `0x200` none sets it (a scan of the executable, each store of a register traced to its value).
The word is otherwise only copied whole from a creature's own: from a sector's kept record (`0x493C87`, `0x493EFD`) and from a creature's stream as it is read (`0x54B6F1`, and `0x54C06F`, `0x54C9EC`, which take every bit but those of `0xE2009C` from the stream).
So the query answers 0 for every creature, and no creature out of the world is ever the leaving sector's by it: a rider in the saddle, out of the world (docs/re/horses.md, "The types and the links"), goes with his mount alone (below).
Of its objects the exit destroys (`0x5FC8B0`, `sdk_DESTROY` at `0x495E7B`) each that carries one of the three marks, each creature's body that has no dialogue and lacks `+0x1F4` bit `0x2000` (`0x4956D2`–`0x4956F1`; docs/re/ai.md, "The kept body's bit"), and each object of the types 771, 787, 810 to 813, 876 to 879, 881, 882 and 884 to 886 (`0x495711`).
It spares a creature whose master is a player (`+0x251` 1 to 16, `0x4956AE`), an object of `+0x14` bit 1 (`0x495687`; `CreateObj`'s `Take:`, docs/re/containers.md, "The contents (`FillChest`)"), a player's horse or boat (`0x4266F0`, the type 1879, `0x55C630` 1 to 16; `0x4957E6`–`0x49582D`), whose marks it clears, and an effect whose system has a flag of `0x1200` (`0x5B69D0`).
The effect's test comes after the marks' (`0x495C25`): of the objects that carry a mark, it spares an FX object whose system holds `0x200` or `0x1000` as the sector leaves, and it destroys one whose system's index lies past the systems' manager's vector (`0x495C4E`).
An object of no mark only the type list above destroys (`0x495711`).
Before it destroys a living creature of `+0x2B8` bit `0x80` it keeps it, in a game of one player (`0x182EBEC` 0), as a record of `0x30` bytes in the leaving sector's list (its type, `+0x1F4`, `+0x200`, `+0x249`, `+0x2B7`, its three items, its place, side, level and `+0x2B6`; no health and no key `+0x3C`, `0x495884`–`0x495994`) and writes the time at `+0x59C`.
A horse's rider (`+0x1EC`) is kept and destroyed with it.
So a creature put back (`0x4939F0`, `0x493C31`–`0x493CC4`) has lost the name that a `MakeGroup` rule gave it at its fill ("`MakeGroup`" below): its key is 0, its panel shows its type's name, and it takes the idle action (docs/re/ai.md, "The idle action").
**Seen**: two soldiers 279 of a fill of 48,38, of the key 17554, came back after their sector's exit and a coming back within its area at the same cells, levels and health with the key 0 (docs/re/evidence/ai.md, "Named and unnamed fill creatures at the idle action about 48,38").
That creature is one of a health (`+0x4D8`) above 1 (`0x495848`), not of the `Creature.pak` class 5 with its most health (`+0x4D4`, `0x549460(1)`) above 0 (`0x426A80` of its type, `0x49585A`–`0x49586F`), and alive (`0x549080`).
A creature of the class 5, the undead, keeps its most health above 0 for as long as it lives, its last death alone setting it to 0 (docs/re/fight.md, "The undead that rise again"), so that the exit keeps none of the fills' living undead: it destroys each unkept, as it does the dead (`0x49586F` to `0x495C25`).
The class 5 holds 49 types (`Creature.pak`'s class byte, docs/02 §6.2):

| Types | Of the class 5 |
|---|---|
| 32, 48, 80, 81, 112 to 117, 131, 355, 709, 710, 713, 714 | the skeletons, the dwarves' among them |
| 33, 34, 119 to 123, 170, 711, 712 | the zombies |
| 36, 50 | the ghouls |
| 44, 64 to 66; 192, 329, 342, 343, 363 | the mummies; the small mummies |
| 142, 143 | the undead goblins |
| 178 to 181, 356 | the undead pirates and their captain |
| 256 | the black rider |
| 325 | a female vampire |
| 524, 526, 528 | three of the six cows |

A rider, out of the world and no fill's creature himself (`FillSector` sets `+0x2B8` bit `0x80` at the maker alone, `0x4811B7`, by a scan of the stores at that displacement), is kept with his horse whatever his class: the black rider 256 on a fill's horse 261, of the class 4, comes back with it (docs/re/horses.md, "The black riders").
The time is the real clock in milliseconds that the respawn's gate reads too (below, "The respawn's gate"), written as each creature is kept (`0x495A12`, the one store of `+0x59C` in the exit handler by a scan of the stores at that displacement), so that an exit that keeps none leaves the time of an earlier one as it was (**confirmed** by code 2026-11-25, #3786).
The other objects of the sector stay: an `Init`'s and the start script's living creatures and objects, and a dryad ghost's living dummy, among them.
A creature so spared stands off the timer until its sector comes back into the 3 × 3, its walk, its decisions, its script's queue and its effects' seconds with it, and takes up its doings there with its time away lost; a hero's follower or summoned creature runs on (docs/re/movement.md, "The active sectors").
At any sector's exit it also destroys each object of the types above that lies in a sector not about the hero (the sector record's `+0x30` bit `0x800` clear, `0x634840`; `0x495D7F`–`0x495DC4`), whatever sector leaves.
So a fill's creature that has walked from the sector that filled it into a neighbour is the neighbour's: the neighbour's exit keeps it in the neighbour's list with the neighbour's time, and the neighbour's next `Enter` makes it again at its place; the exit of the sector that filled it neither keeps nor destroys it.
So an `Enter`'s `CreateNPC`s are destroyed as the sector they stand in leaves and made again by their own sector's next `Enter`, and only the fills' living creatures but the undead come back, each with the sector it stood in.

So of the FX objects standing in the leaving sector, in a game of one player:

| The FX object | Its fate at the exit |
|---|---|
| Of a type off the persistent list (docs/re/effects.md, "The set-up: one system per type"), its system following nothing at its FX event: the bit `0x10000000` alone | destroyed, unless its system follows something as the sector leaves |
| Of that row, its system following nothing through its life: the summonings (777, 918), the chain lightning's segments and impact (799, 872), the banishing circle's runes (805) and the battle fog (868) (**confirmed**: docs/re/effects.md, "The set-up: one system per type") | destroyed; the zones they show count on (docs/re/arts.md, "The spells' lock and their objects' tables") |
| Made by a `CreateObj` of an `Enter`: the bits `0x10000000` and `0x80000000` | destroyed, unless its system follows something; the next `Enter` makes it again |
| Of the 15 types above, of no mark | destroyed |
| Its system following something at its FX event, whose handler clears the bit `0x10000000` (docs/re/effects.md), of no other mark | spared |
| Of a persistent type made outside an `Enter` (the start's, a quest's, a function's) | spared |

The sector's leave then takes what the exit spared off the timer (docs/re/movement.md, "The active sectors"), so that a spared effect waits there until the sector's return (docs/re/effects.md, "The set-up: one system per type").
So a spell's effect on the ground that follows nothing (a pentagram, the ground's poison, a demon fire, a mine, the banishing circle's runes, a battle fog) ends as its sector leaves the 3 × 3 about the hero, and one that follows its bearer waits at the place it was made, which its bearer may have left (docs/re/effects.md).
**Seen** (docs/re/evidence/spawning.md, "Effects at their sectors' exits"): the Seraphim's holy light (804, of the system flags `0x400`) was destroyed as the sector it stood in left, its `+0x14` `0x10000002`; her blades of light (814, `0x600`) were spared and taken off the timer.
Of the scripts' objects, the sectors' `Enter`s alone make those of the 15 types above (**confirmed** by the scripts' trees, docs/re/netscript.md).
The persistent types that a script makes outside an `Enter` are the gates 802 and 1180, the prisons 853 and 854, the hell gates 1160 and 1161 and the glyphs 1175 to 1179: the start's, the quests' and other functions', and one region's `Init`'s gate 802 (**confirmed**, the same reading).

Past its gate of the respawn (below, "The respawn's gate"), `FillSector` returns at once where its sector kept a time (`+0x59C` not 0) and the sector's area is the area last filled (`0x94E080`, `0x47CCEC`…`0x47CDEF`); else it empties the sector's list, and where the area is another, the lists and the times of every sector of another area too, takes the area for the last filled, and fills (**confirmed** by code).
The area is the byte `+0xD7` of the sector's information (`0x622D50`, keyx `+0x2C0`, docs/02 §5.1), not the region that the table at `0x95CBFC` makes of it (`0x602250`): a region of several areas counts as several.
**Seen**: the test read the area 15 for 53,49 and 18 for the other sectors about 54,48, all nine of the region 24 (docs/re/evidence/spawning.md, "A fill's undead and wounded at a sector's exit").
At the next `Enter`, after the sector's function, `0x4939F0` makes the list's creatures again (below, "The waters' crabs and fish", for a sector of none).
So a sector whose fills were all killed after one of them had been kept stays without them, its waters' crabs and fish made instead, until a sector of another area is filled.
So too a sector whose living fills were all undead as it left keeps none and no new time: one that never kept a creature fills anew at its next coming, with new rolls, and one that kept a time at an earlier exit, its area still the last filled, comes back without them.
A sector of the undead and of other fills comes back with the others alone, whole, until a sector of another area is filled.
**Seen** (docs/re/evidence/spawning.md, "A fill's undead and wounded at a sector's exit"): as 55,48 left, its fill's five living skeleton warriors 32, one at 200 of 485, were refused at the test of the class and its crow 513 at 1 health at the test of the health, while its crows at 2 and 50 health, its other crows and an orc champion 37 at 600 of 1,343 were kept.
  At its coming back, within the area last filled, the sector made no fill and put back the kept ones alone, each a new object of a fill's marks at its place, level and rank, and at its most health; no skeleton stood within 60 cells.
Seen in the original with the driver (#1103): at 37,32, the same 15 creatures within 40 cells at each of three comings from 52,39, all of them `CreateNPC`s' of the `Enter`s, made anew each time, while the exits of the 3 × 3 about it kept three rabbits (516) of the fills alone; what the driver had listed as two of each was the destroyed objects of the coming before, which stay in the object manager's table until new objects take their slots (`cObjectManager::destroy`, `0x5FBDB0`, sets `+0x14` bit `0x10`; #1105).
A sector entered without such a list gets crabs and fish (the types 163 to 165) in its waters (below, "The waters' crabs and fish").

Through a save (read 2026-11-25 for #3750, **confirmed** by code and **seen**; docs/re/saves.md, "A creature killed far away"): the world's save writes a sector's list and its age by the real clock only where the list is not empty, holds fewer than 5,000 records and left less than `Respawn` ago (300 s, `0xAD4C30`, for a dungeon's sector too), and otherwise empties the list and clears its time in the running game as well (`0x623240`); the load sets the time again from the age.
So a save made within 300 s of a sector's exit keeps its living fills, which its next `Enter` puts back where they stood, as new objects; a later save drops them, and the sector fills anew at its next `Enter`, with whatever the rolls give.
The load reads the sectors' information again, which clears the respawn gate's times (below, "The respawn's gate", **seen**).
The `Init`s' and the start script's creatures are objects that stay as their sectors leave, so a killed one stays dead through a save and a load, as its object does.
**Seen**: a fill's creature killed by the driver's effect 55 just before its sector left lay dead where it fell after a save and a load in a new run, its object kept.
The exit destroys a fill's body that lies in the leaving sector (above), so that body lay in another sector as its own left, or died after the exit (**hypothesis**).

The area last filled (`0x94E080`, 0xFFFF as the program starts, read and written by `FillSector` alone) is no part of the save, so that a load in a new run empties, at its first fill, the lists of every sector of another area than the one filled (**confirmed** by code).
After the first load above, which put the hero in 53,38, the list of 50,38 came back, both sectors of the area 1.

### The regions' `Enter` and `Exit`

**Confirmed** by code, and **seen** where marked (docs/re/evidence/spawning.md, "Regions entered and left").

- **Where they run.** A region's `Enter` (`0x492C90`, a `__thiscall` on the interpreter, the sector's word and the world on the stack) runs first in every sector's `Enter` (`0x4939F0`, at `0x493A27`), before the current sector, the `Enter`'s byte `+0x12` or anything of the sector's own is set.
  A region's `Exit` (`0x493040`) runs first in every sector's exit (`0x4954C0`, at `0x4954E2`), before the handler touches the leaving sector.
- **Whose region.** Both take the region of the local hero's sector (`0x603E30`, the object manager's entry at the active class's `+0x14`, its `+0x18` through `0x634840`, `0x622D50` and the table at `0x95CBFC`), not the entering or the leaving sector's, which counts only where there is no hero.
  The `Enter` returns where the entering sector or the hero's sector has no record (`0x634840`).
- **What they keep.** Each entry of the tree of the regions run (the interpreter's `+0x350`) holds the region, a byte of its `Init` run and a byte entered (`+5` of the entry's value).
  The engine keeps one current region (`0x94E088`): −1 as the program starts and at each new game and each load (the interpreter's reset `0x461040`, from `0x46F9B0` through `0x470DF0`, which also empties the tree, for the load to read it back).
- **The `Enter`** runs nothing where the hero's region is not in the tree, its `Init` not run, or where its byte entered is set.
  Else it sets the region's global (`0x94E084`) and the interpreter's byte `+0x10` for its time, logs `cInterpretSQW::enterRegion(%d)`, runs `Region<n>Enter` by the cache of names as a region's `Init` runs its own (above), and sets the byte entered.
  Before it sets that byte, where the current region is −1, it takes for the current region the lowest-numbered region of the tree whose byte entered is set, and where none is the current region stays −1.
- **The `Exit`** runs nothing where the current region is the hero's region or is not in the tree, −1 among them.
  Else it logs `cInterpretSQW::exitRegion(%d)` with the current region, runs that region's `Region<n>Exit`, clears its byte entered, and makes the hero's region the current region.
- **A region without functions.** A region's `Init` enters its region into the tree whether the tree defines its function or not (`0x492880`, the missing name's index 0xFFFF run as nothing), so that its `Enter` and `Exit` keep its bytes and the current region all the same.
  The region 0, of the areas 0, 12, 19, 23, 25, 26, 28, 29, 35, 40 and 41 by the table, is such a region: no tree defines `Region0Init`, `Region0Enter` or `Region0Exit`.
  **Seen** (docs/re/evidence/spawning.md, "Regions entered and left"): the `Exit` of the region 1, which no tree defines, logged and ran the index 65535 twice.
- **In a network game** a client (the active class's `+1` 0) runs a region's `Enter` only where the entering sector's region is 20, 21 or 26, and no region's `Exit` (**confirmed** by code, not seen).

So, in a game of one player:

- The walk (above) runs the regions' `Init`s of its new 3 × 3 in its first pass, so that the hero's new region is in the tree before the second pass, whose first sector's `Enter` runs the region's `Enter` and whose first sector's exit runs the `Exit` of the current region.
  **Seen** (docs/re/evidence/spawning.md, "Regions entered and left"): a teleport to 3554,2001 ran the `Init`s of the regions 20 and 21, nine sectors' `Init`s, then `Region21Enter`, the `Enter` of 54,30 and the `Exit` of the region 1 before the exit of 49,38.
- Which of the two runs first follows the places of the second pass: a step of one sector by (−1, 0), (0, −1), (−1, −1), (+1, −1) or (−1, +1), and a jump of three sectors or more, enters before it leaves, the region's `Enter` first; a step by (+1, 0), (0, +1) or (+1, +1) leaves first, the `Exit` first.
  **Seen** (docs/re/evidence/spawning.md, "Regions entered and left"): a step from 55,31 (the region 21) to 55,30 (the region 20) ran `Region20Enter`, three `Enter`s, then `Region21Exit` and three exits; the step back ran `Region20Exit` at its first exit and `Region21Enter` at its first `Enter`, after the three exits.
- A region's `Enter` runs again at each entry after its `Exit`: its byte entered keeps it to once while the hero stays.
  **Seen** (docs/re/evidence/spawning.md, "Regions entered and left"): `Region21Enter` ran at each of four entries into the region 21, `Region20Enter` at each of two into the region 20.
- From a new game or a load until a region's `Enter` takes a current region, an exit runs no region's `Exit`, so that a walk that leaves before it enters runs only the new region's `Enter`, and the region left runs its `Exit` at the first exit of a later walk.
  **Seen** (docs/re/evidence/spawning.md, "Regions entered and left"): after a load in 55,30, of the region 20, a step to 55,31, of the region 21, ran `Region21Enter` and no `Exit`, and the next step, to 56,31, ran `Region20Exit` at its first exit.
- At a new game the hero's region becomes the current one only at the first `Enter` of another region, since no region but its own has its byte entered: that walk, or the next where it leaves first, runs the first region's `Exit`.
  **Seen** (docs/re/evidence/spawning.md, "Regions entered and left"): the Seraphim's `Region1Enter` ran at the new game's second walk and no `Exit`; the teleport above ran the region 1's `Exit`.
- Where the hero steps back from the region entered into the region left before the left one's delayed `Exit` has run, the region entered runs no `Exit`, its byte entered stays set, and its next entry runs no `Enter` (**confirmed** by code, not seen).
- A region's `Enter` runs while the interpreter's `Enter` byte `+0x12` is clear, so that `CreateNPC` and `CreateObj` mark nothing of what it makes (`0x485022`, `0x485C10`), and the exits keep it as they keep an `Init`'s.
  **Seen** (docs/re/evidence/spawning.md, "Regions entered and left"): the camp of `Region21Enter` stood with the same objects on the same cells after the hero had left the region and come back, and after a save and its load.

**The camp of quests 5001 to 5003** (**seen**, docs/re/evidence/spawning.md, "Regions entered and left"): `Region20Enter` and `Region21Enter`, which hold the same records, make it at the first entry into either region, behind bit 2 of the variable `plusversion`.
At 3554,2001 a guard of the type 690 with a dialogue, at 3554,1999 one of the type 108, and by 3486 to 3494, 2014 to 2042 the types 43 with a dialogue, 671, 327 and 315, all peaceful, of the side 3, at the level 29 for a hero of the level 1 on bronze, the lowest level of their sectors 55,31 and 54,31.
Beside them stand five hostile creatures of the types 125 and 126 at the level 29, which `Sector55031Init` makes, and the boss of the type 103.

**The new game's first walk** (**seen** for the Seraphim and the Gladiator, docs/re/evidence/spawning.md, "Regions entered and left"): it is about the sector 33,39, of the areas 24 and 6, before the walk about the hero's sector (50,39 for the Seraphim, 59,5 for the Gladiator).
It runs the `Init`s of the regions 110 and 10 and the `Init`s and `Enter`s of the nine sectors 32 to 34 by 38 to 40, the hero's region being none of them, so that no region's `Enter` runs; the next walk's exits leave those sectors.
It is the walk about the world's default view (**confirmed** by code): in the campaign the engine's set-up of a new game (`0x60DB60`) makes the world view (`0x6100D0`) at the world's default point (`+0x27C`, `+0x280`; the log's `theWorld->getDefaultView`), then places the hero.
The world's loader takes that point from `World/sectors.keyx`'s header (`0x638160`; `0x637D30` for the older `SECTORS.KEY`): (−18432, 112152) on the iso plane, the cell (2144, 2528) of the sector 33,39 (docs/02 §5.1).
The view's first update (`0x62A5C0`) walks about it (`0x62AC1C`) before the view follows the hero; a network game's engine makes the view there too (`0x60B14F`), and a load makes it at the saved place (`0x61C09E`).
**Seen** (docs/re/evidence/maps.md, "The people at a new game's start"): the first walk of the Seraphim's and of the Daemon's new game began with the view at (−18432, 112151), called from `0x62AC1C`.
The walk marks the nine sectors seen, and 33,39 entered and visited, as any walk marks its own (docs/re/maps.md, "The places, the people, the portals, the frontier and the pacified areas").
**The world map's people** (docs/re/maps.md, "The places, the people, the portals, the frontier and the pacified areas"): an area's flag, set at the first `Init` of its sectors (above, "The areas' flag"), shows its traders on the map, so that a new game shows those of the areas 24 and 6 beside those of the hero's 3 × 3.
**Seen** (docs/re/evidence/maps.md, "The people at a new game's start"): at the Seraphim's start 12 icons, the 5 records of `bin/merc.bin` of the area 1 about the monastery and the 7 of the area 6 in the walled town, the area 24 holding none; at the Daemon's the same 7 and the area 59's one.
After the teleport to the camp the map showed six more: three at the camp (the area 48), two to its right (the area 37) and one below it (the area 38).

**Through a save**: the tree of the regions run is saved whole, each region with its byte run and its byte entered (`sdk_SAVELOAD_SERIAL`, the tag `NGRQ` after the table of `RegionChange`, from `0x467089`), and read back by the load (`0x469F82` to `0x469FFB`); the current region is not saved.
A sector's flags (`+0x30`) are saved and loaded whole with its record (`0x623240`), its `Init`'s bit `0x400` and the 3 × 3's `0x800` among them, and the areas' flags with the areas' table (docs/re/saves.md, "The file").
**Seen** (docs/re/evidence/spawning.md, "Regions entered and left"): a load ran no `Init` or `Enter` of a sector or a region; the next step left and entered sectors as from the 3 × 3 saved, with the new region's `Enter` and no `Exit` (above).

### The respawn's gate

Read 2026-11-25 for #3786 (**confirmed** by code, and **seen** where marked in the running original: the driver of #448, a Seraphim's new game, probes at `0x47CC1E`, `0x47CC8C`, `0x47CCC3` and `0x47CD02` through the new game's first fills, a teleport four sectors away and back, and a save and its load in the same run).

- **Where it stands.** `FillSector` tests it once it has read its record's tags and taken its area, before the test of the time kept and the area last filled above (`0x47CC1E`…`0x47CCC3`), and only while an `Enter` runs (the interpreter's byte `+0x12`) and where the sector of the area's first cell, the record's own sector, has its information (`0x63D010`).
  So a `FillRegion` of a quest's or a region's function, run outside an `Enter`, meets no gate.
- **The clock.** The engine's timer (`0x6413E0`) holds the performance counter's count at its last tick (`+0x10`, taken from `QueryPerformanceCounter` at each tick, `0x641520`) and its frequency (`+0x20`); the gate makes them milliseconds, keeps the low 32 bits and takes the whole seconds of them.
  It is the machine's real time since its boot, which runs on while the game is paused, in its menus and while it loads: no clock of the game's (not `m_SimSec`, nor the time played).
  **Seen**: the gate read 86,551 s at the new game's first fills and 86,712 s some three minutes later, the machine having been up 86,763 s just after.
- **What it keeps.** The sector information's `+0x9A`, a `u32`: the clock in milliseconds at the gate's last pass, written right after the gate passes (`0x47CCC3`) and before the test of the time kept, so that a coming whose sector then puts back its kept creatures writes it as well as one that fills anew; nothing else writes it (a scan of the stores at the displacement `0x9A`).
  The information is the 256 bytes from `+0x1E9` of the sector's record of `World/sectors.keyx`, copied as the world is read (`0x638160`), whose `+0x283`, the information's `+0x9A`, is 0 in every record (docs/02 §5.1).
  The world's load reads the file again (`0x63B580` through `0x633AE0`), and the world's save writes the sector's record and not its information (`0x623240`), so no save keeps the gate's time and every load clears it.
  **Seen**: after a save and its load in the same run, each sector's first fill read `+0x9A` 0.
- **What it compares.** The seconds kept (`+0x9A` over 1,000) plus the dungeon's test of the area's first cell (`0x63D1C0`, 1 for a dungeon's sector, below) choose the bound: `DungeonRespawn` (1,000 s, `0xAD4E5C`) where that sum is not 0, else `Respawn` (300 s, `0xAD4C30`), made whole.
  The fill goes on only where the clock in seconds is above the bound, the two compared unsigned (`0x47CC8C`), and else `FillSector` returns at once (`0x47F673`).
  So the bound is a constant, 300 for a sector not a dungeon's whose gate has not passed since the world was read and 1,000 for any other, and the clock is compared with it alone, never with the time kept.
  The gate holds only while the machine has been up no more than 300 or 1,000 s, and for as long after each wrap of the 32-bit milliseconds, every 49.7 days; else it passes at every `Enter`, every `FillSector` record of the `Enter` passing it.
  **Seen**: each sector's first record read `+0x9A` 0 and the bound 300; its second and third records of the same `Enter` read the first's time and the bound 1,000; at the coming back 31 s after the first fills, each record read the bound 1,000 against 86,582 s, passed, wrote the new time and went on to the test of the time kept, which found the time of the sector's exit.
- **What was meant** (**hypothesis**): a slip in the bound's expression, the choice taken over the sum of the time kept and the dungeon's test where the time kept was meant to be added to the bound chosen by the test: a sector would fill again only more than `Respawn` seconds after its gate's last pass, more than `DungeonRespawn` for a dungeon's.
  The reading fits the constants' names, the time kept beside them and the otherwise idle sum; nothing in the program confirms it, as the gate built holds nothing in play.
  Read literally, record by record, that gate would hold every `FillSector` of an `Enter` after the first, whose pass has just written the time: 1,460 of the Seraphim's tree's 2,740 sectors with fills have two or three records (a monsters' and the animals'), which would fill by their first alone (**hypothesis**: unmeant too, a gate meant once a coming).
- **A dungeon's sector.** The dungeon's test (`0x622E20`) of the sector of the area's first cell: a sector whose information's mask (`+4`, keyx `+0x1ED`) sets the bit of one of its four entries of 28 bytes (from `+5`, keyx `+0x1EE`) whose type word is 4 (docs/02 §5.1: 2,428 sectors, `world.ron`'s `dungeon`); a sector found to be none is marked so by bit `0x8000` of its record's flags and not tested again.
- **Where it holds.** `FillSector` returns before it touches anything: the record makes nothing, the sector's list of kept creatures and its time stay, the area last filled and the other areas' lists and times stay, and `+0x9A` keeps the time of the last pass, so that the bound counts from the last pass and not from the last coming.
  The `Enter`'s other records run as ever, and after its function the runner puts back the list's creatures, or, where the list is empty, makes crabs and fish in the sector's waters (`0x4939F0`, "The waters' crabs and fish" below).
  A sector that keeps a time and whose area filled last fills nothing either way.
  So under the gate meant, a sector that keeps no time, its fills all killed before an exit kept one or its list and time cleared by the fill of another area, would come back within the bound of its last pass without its fills, its crabs and fish made instead, and fill anew only once the bound had passed, where the gate built fills it anew at once (neither seen, the gate built never holding).

## The sector's level

`SpawnValues` (type 100, `0x4A9670`), the first record of every sector function, sets three words of the sector's information (`0x63D010`, the world record's `+0x17C`): `+0xD1` a density in percent (50 in every record), `+0xD3` and `+0xD5` the lowest and the highest level of the sector's creatures (1 to 45, 4 to 80).
`CreateNPC`, `CreateObj`, `0x564D60` and the message of an area's danger (`0x622D70`) read them.
The difficulty adds to them from the balance table (its image's `+0x788` and `+0x98C`, indexed 0 to 3 for the difficulties 1 to 4, silver to niobium, and nothing on bronze; docs/re/fight.md, "What the difficulty changes"): 0, 35, 70 and 128 to the lowest, 50, 120, 190 and 250 to the highest.
A creature's level is the hero's (`+0x3FE`) held within those bounds.
`SpawnValues` writes the information of the sector whose function runs (the globals `0x94E08C`, `0x94E090`); a sector's `Init` and `Enter` give the same values, in all 5,666 sectors of the Seraphim's tree that have them, whether the `Enter` has a `FillSector` or not.

### `CreateNPC`'s level

`CreateNPC` (`0x482510`) gives its creature a level by the record's level tag `0x1F`, the last of its tags, `T` (`0x4843C2` to `0x484761`, read 2026-10-22, #530, #540):

- `T` of 1000 (`0x4843C9`) makes the creature a boss (`+0x1F4` bit `0x80000`, docs/re/fight.md, "Bosses and champions") of the marker level 1, set by the level's setter without its scaling (`0x549500`), which its first fight levels (`0x550E50`);
- any other `T` above 0 (`0x4843F1`, compared without its sign; 1 to 165 in the scripts) is given to the level's setter with its scaling (below), without the hero's level, the sector's lowest or the time played;
- `T` of 0, or no tag, gives it its level so:

1. `L` is the local hero's level, in a network game the highest of the party's;
2. where the sector of the creature's position (its `+0x18`, `0x63CFC0`) has its information with both `+0xD3` and `+0xD5` above 0, `L` is held within them, each raised by the difficulty's addition: their lowest below them, their highest above, and between them `L + rand() % 2`, the hero's level or one more (so a hero at the highest makes one of one more, which the setter holds at the highest);
3. a horse (`Creature.pak` class 4, `0x4266F0`) takes that plus an eighth of the level of the hero's skill 22 (`0x582450`), the riding (docs/re/horses.md, "The price and the horse data");
4. any other creature takes it through the difficulty's scaling of the levels (`0x552230`): `⌊L·(1 + (P + x)/100) + B + 0.5⌋`, at least 1, with `P` and `B` the difficulty's `OffLevelProz` and `BaseOffLevel` (0 and 0 on bronze, docs/re/fight.md) and `x` the tenth of the curve `0x565D70` of the survival counter's minutes `m` (the statistics' `+0x570C` over 1,000 and over 60: the time that the hero has stood in its fight stance since its last death, docs/re/questbook.md, "The statistics' book"; **confirmed** by code and **seen** 2026-11-25 for #3749), `100·(1 − 1/(1 + (m − 1)/120))` from a minute on, truncated: 0 below 15 minutes, 1 from 15, 5 from 121, never 10.
   A local hero whose count of `+0x4F8` at `0x1C` is 6 or more, six pieces of set 28 worn (docs/re/sets.md, M12), adds the difficulty's factor `D`, 1 to 2.34, to the whole `x`, the sum truncated (`0x47D2E2`–`0x47D339`, **confirmed** by code 2026-11-02): one more per cent up to gold, two above;
5. the level's setter `0x564D60` takes it without its scaling.

**The level's setter** `0x564D60` (`0x565326` to `0x565523`, read 2026-10-22, #540) takes a level, and two flags that turn off its scaling and its hold; for an NPC (an id above 16):

1. a level of 0 becomes 1 unless the creature is a boss or a champion;
2. its scaling, unless the creature is a boss or a champion set to 1 or 1000: the level plus the difficulty's `OffLevel` (the balance image's `+0x788`, 0 in bronze's column) through the difficulty's scaling `0x552230` with no time played, plus the global `0xAB4680`, which nothing writes, for one neither a boss nor a champion; on bronze the level itself;
3. its hold: at most the difficulty's addition to the highest (`+0x98C`, `LevelKap`, 0 in bronze's column) plus the highest of the sector's information at the creature's position (`+0xD5`, `0x63D0C0`) where that is above 0, else that addition alone; 300 for the type 701; for a boss or a champion that plus `LevelUpBoss` or `LevelUpChamp`, and no hold for one of a big type (`Creature.pak` flag `0x02`);
4. a horse instead keeps the level it was given, at most 250.

`FillSector`'s creature maker `0x480D40` sets the level it is given through `0x549500` (at `0x4812F8`), the setter without its scaling; `FillSector` sets its bosses' and champions' marker level 1 likewise (`0x47E6FE`…`0x47EA52`).
So on bronze a tag is its creature's level up to its sector's highest, and a creature of the rule above or of a fill is at most at its sector's highest; where the sector's information has no highest the hold is 0 on bronze, which no tagged record's sector of the scripts meets, and 16 untagged records of the Seraphim's tree stand in such sectors (8 of the start script's at 4877,2905 in 76,45, 2 of a quest's in 25,95, 6 of the `Enter` of 83,54, which has no `SpawnValues`).
**Seen** 2026-11-21 in the running original (#2870): the six of 83,54 at level 0, their attributes `b + (L − 1)·b/10` truncated toward 0, a tenth of each less (21 is 19, 8 stays 8), their most health of them (55 for the type 307), and their strikes at a player held at the player's cap, the levels' factor infinite at level 0 (docs/re/fight.md, "A strike's resolution").
**Confirmed** in the original (2026-10-23, a fresh start of the Seraphim on bronze): the start script's garrison of 52,39 (1 to 4) with the tag 5, the four 288 and the 295 of 3383 to 3388, 2524 to 2529, the captain 297 of 3349,2534 and the 295 of 3347,2535, is at level 4; by the code the 692 of 60,75 (6 to 10) with the tag 6 is at 6.
**Confirmed** too, the hold of the rule's level: the `Enter`'s untagged 297 of 3378,2517 in that sector is at level 2 with the hero at level 1, and made again at 4 with the hero at level 4 and at 4, held, with the hero at level 6.

The record's tag `0x90` (the stables' horses', 1 to 9) raises the creature's level to its value earlier in the handler and is kept in its byte `+0x400`; the rule above sets the level again after it.
The start script's creatures take the bounds of their sectors however far from the hero's start, so their sectors' information holds the values by then (which code writes it first is not read).
**Confirmed** in the original's fresh start of the Seraphim, the hero at level 1 (#530): the blacksmith 688 and the 692 of the start script in 50,44 (4 to 7), a sector without a `FillSector`, are at level 4, and the trader 656 of the start script in 64,41 (29 to 45) at 29; in the start's sector 50,39 (1 to 4), where a teleport away and back left two of each of an `Enter`'s novices 677 and chicken 560 on the same cells, one of each pair is at level 1 and the other at 2.

### `SetNPCState`'s level

`SetNPCState` (type 3, the handler `0x48BB40`, which applies its tags through `0x461540`; read 2026-10-23, #541) sets the level of the creature its `01` names by its level tag `0x1F` as `CreateNPC`'s tag does: 1000 makes it a boss of the marker level 1 (`+0x1F4 |= 0x80000`, its bit `0x200` cleared, `0x549500(1, 0)`), any other level goes to the level's setter with its scaling and its hold (`(L, 0, 0)`, at `0x46213D`): on bronze a horse takes it as it is, at most 250, and any other creature at most its sector's highest.
The class trees and `netscriptcamp` have 156 `SetNPCState` records with a level tag, 89 of them of 1000, the others of 1 to 35 (`netscript` 156 and 86, the add-on's trees 79 and 11, up to 40); in the Seraphim's tree the start script has 62, the levels 1 to 25 of the stables' horses and a few others', each after the horse's `CreateNPC` (its tag `0x90` and the rule) and `EquipNPC`, and the quests' `OnEnter` functions 2 of 1000.
So a stable's horse takes its level last from its `SetNPCState`, and one whose `SetNPCState` has no level keeps the rule's.
**Confirmed** in the original (2026-10-23, a fresh start of the Seraphim on bronze): the horses of the stable of 64,41, 551, 550, 558, 552, 555 and 554, are at 13, 16, 19, 25, 10 and 22, their `SetNPCState`s' levels, by the trader 656 at the rule's 29.

## `FillSector`

`FillSector` (type 51, `0x47C610`) makes creatures at random over a sector when its record runs:

1. the density: the record's `35:(a, b, area)` is `a` to `b` creatures per `area` cells (4,096, a sector, in every record), each raised by the sector's density (50 %, 25 % for the lowest when `a = b`); a hero at or below the sector's lowest level gets the lowest, at or above its highest the highest, between them a random one;
2. times the balance variable `SpawnAnimalsSP` (0.8) when the record's first type's `Creature.pak` class is 3, 4 or 6, else `SpawnEnemysSP` (1.2) (the network game's `…MP` by the players' count);
3. the count: the area's cells times the density over `area`, at least 1;
4. each creature a type at random by the weights of the record's `19:(type, weight, hostile)` entries (a bare `02:type` weighs 100 and is peaceful; `08` and `0E` make every entry hostile or peaceful): `r` at random below their sum, then the first entry whose weights so far reach `r`, which gives the first one more chance than its weight;
   The roll, the weights' sum, the side and a `ReplaceSpawn`'s changes all walk the record's lines from its first by the count of its `19` lines alone (`0x47C8F3`, `0x47D55D`, `0x47D112`, `0x47D13F`, `0x47D00B`), so that a record's last lines, as many as it has bare `02` ones, would never be reached, and a record of bare lines alone makes nothing (`0x47D176`); no fill of the 20 trees has a bare line (5,309 `FillSector`s a tree and at most three `FillRegion`s, every line a `19`; read 2026-11-22 for #3073, **confirmed** by code and on the files).
5. whether it leads a pack (read 2026-10-20, #229, `0x47D755` to `0x47DD6B`): three counters of the run, at 0 when it starts, each count down the creatures of their kinds, and the one that finds its counter spent leads and sets it to its slots: the counter of the classes 9 and 14 (the thieves, the black magicians, the priests, the prince's guards, the pirates, some demons and spiders) with three or four slots, that of the dark and the ice elves (319 to 321, 327, 140, 141; four to eight) and of the goblin warriors (76, 118; four or five), and that of the wolves (512, 568 to 570; two to four); the elves' champions (326, 146; four to eight), the wolf 567 (three or four) and the types 37, 43, 48, 67, 258, 342, 343, 349 and 212 (three to six) always lead; in a dungeon (`0x63D1C0`, the dungeon test of the area's corner) the slots and the counter are halved;
6. a cell at random of the area, tried up to 50 times: one that may be walked on (`0x636C10`) with three more in a row after it along `+x`, `-x`, `+y` or `-y`, tried in that order (`0x45EF70`), whose flags' bit 1 is clear unless the creature's class has a low nibble of 0; a leader's also no nearer than 2,000 to an earlier leader of the run, a distance in cells (`0x47DEE5`), which no two cells of a sector are, so that a run places its first leader alone and drops the later ones; a creature that finds no cell is dropped;
7. then each creature that does not lead goes by the first leader of its class (`0x43ADC0`) with slots left, on one of 50 cells tried within two cells of it that may be walked on and that its flags allow, taking a slot and joining its group (`+0x249`, a group's number at random from 5,000 to 10,000, `0x4A9EF0`); else on one of 50 cells of the area that may be walked on; else it stays (`0x47E120` to `0x47E4C0`);
8. last (`0x47E551`), a quarter of the rabbits (516) become one of their variants 592 and 593, a sixth of those another of the three, and a ninth of the crows (513) their variants 589 and 590; the creature maker turns a fifth of the type 344 into 359, for `CreateNPC` too (`0x480D68`: `rand() % 5` 0; read 2026-11-08 for #1370, **confirmed** by code);
9. a hostile entry sets bit 0 of the creature's flags word (`+0x1F4`, docs/re/movement.md, "The objects in the way"), a peaceful one clears it, and the farm and wild animals take bit `0x20` of `+0x200` and bit `0x40` or `0x10` of `+0x1F4`; each faces a heading at random (`rand() % 361`);
   Before that the maker adds the run's flags word to the creature's (`0x480FB2`–`0x480FBE`, a word of −1 left out): the word of the record's own mode tags, one mode in its low half as `CreateNPC`'s (`12` 1, `14` none, `2B` 8, `2E` `0x10`, `30` `0x20`, `31` `0x40`, `32` `0x80`, `42` `0x400`, `43` `0x800`, `44` `0x1000`, `46` `0x4000`, `4C` `0x8000`, with `13` 2, `45` `0x2000` and `74` `0x8000000` added to it; `0x47C7FD`–`0x47CA85`), which is 0 in every `FillSector` of the 20 trees and 1 in their `FillRegion`s, of `08 12`, or the word of the `ReplaceSpawn` entry that changed the run ("A run that a `ReplaceSpawn` changes" below).
   A peaceful creature of a word above 0 takes neither animals' bit of `+0x1F4` (`0x481048`), and the maker's choice of a side reads no word (read 2026-11-22 for #3073, **confirmed** by code).
10. at the `DETAILLEVEL` 0 (`0x182EE78`), 30 types of farm and wild animals (513 to 593: crows, bats, rabbits, pigs, cows, deer, bulls, sheep, chickens; listed in docs/re/menus.md, "What the settings change in play") are left out unless the record has `08`.

`34:(x, y)` names the record's sector, always its own function's; `33:(lowest, highest)` a level range, which the sector's `SpawnValues` overrides (always, in the files); `36:n`, 100 for the animals' records and 310 for the monsters', goes to the creature's `+0x255`, whose one reader, a branch of the group's alarm (`0x46AE70`), none of its callers takes: it serves nothing in 2.28.

A group's alarm (`0x46AE70`, called at `0x54EB19`, `0x5337CE`, `0x535DD3` and `0x5442DC`: as a member stands while another fights, dies of a strike, lives through one in one case of three, or takes a target up in one case of two, docs/re/ai.md, "Groups") sends the group's other idle members to the alerter's target (the creature event `0x100`) or wakes them.
A run's creatures share one level, which `FillSector` takes before its loop over them (from `0x47D187`, read 2026-10-23, #582): the hero's, raised to the sector's lowest when below it (to the highest where the lowest is not below it), but not held at the highest; moved once by a roll of its band, `rand() % 2` below 6, then two rolls averaged, `(r % 4 + r % 4)/2 − 1` below 30 (0 in 7 cases of 16), `(r % 6 + r % 6)/2 − 2` below 90 and `(r % 10 + r % 10)/2 − 3` below 250, none from 250; then raised by the survival counter's minutes through the difficulty's scaling `0x552230`, as `CreateNPC`'s rule, and at most 300, the level of the run's items too (docs/re/items.md).
Each creature that its rank's roll leaves common takes that level through the level's setter (`0x47E7FE`, `(L, 1, 0)`), which holds it at the sector's highest ("`CreateNPC`'s level"); on a dungeon's sector (`0x63D260`, the sector of the creature's position, as `0x63D1C0`'s) it takes one or two more by a roll of its own after its rank's (`0x47E7C0`…`0x47E7F7`; #570), held so too.
**Confirmed** in the original (2026-10-23, the setter's calls from `FillSector` probed, #582): one level a run, 14 bandits 279 at 24, the thieves 307 of two runs at 24 and 25, each run of rabbits at one of 24 to 27 in sectors of 25 to 38, the ranks' creatures at the marker level 1.
Some types and about 2 % of the creatures hostile to a living hero are made champions (`HarteSau`, 20 in 1,001), the types 37, 48, 55 and 84 a boss or a champion by a coin, 127 and 49 so in one case of two; they are made at the level 1, which their first fight raises (docs/re/fight.md, "Bosses and champions").
A black rider's horse (261) brings its rider (256), hostile, a boss, with the magic short bow 1811 or the tribal axe 1778 (docs/re/horses.md, "The black riders").

**A run that a `ReplaceSpawn` changes** (read 2026-11-22 for #3073 in Ghidra alone, **confirmed** by code; the entries are docs/re/netscript.md, "`ReplaceSpawn`: the fills of an area"): while an `Enter` runs, the fill walks the interpreter's entries in their order (`0x47CF39`–`0x47D10C`), and an entry of its sector, or of its sector's area, changes each line whose type is one of the entry's replaced types and has a replacement there.
The line takes the replacement, and the entry's weight and hostile flag where it gives them, which a pair does not; and the run takes the entry's side and its flags word in place of its own (`0x47D096`–`0x47D0A6`), those of the last entry that changed a line.
Only a run with a line changed takes them: an entry of the area that names none of the run's types leaves the run as its record has it.
The entries change only the runs of an `Enter` that fills, so a sector that puts its kept creatures back keeps them as they were until its fill runs anew ("The sectors' functions" above).
The side, 1 or 0 and never the record's −1, then makes every line of the run hostile or peaceful as the record's own `08` or `0E` would (`0x47D137`–`0x47D152`), the lines that no entry changed among them.
The word reaches each creature as in 9, bit 0 by its line: a hostile run's creatures carry `0x4001` for an entry of `08 46`, a peaceful run's `0x4000` for one of `0E 46`, the guards' mode either way (docs/re/ai.md, "The guards' mode on a hostile creature").
The tag `12` gives the word 1, bit 0, which a hostile creature takes anyway, so that an entry of `08 12` changes the types and the side alone; and an entry of no tag makes its runs peaceful with the word 0.
The entries of the 20 trees carry no other tag of the word than `46` and `12` (docs/re/netscript.md, "In the Seraphim's tree").
**Seen** 2026-11-22 in the running original: after `script Init58` and a coming into 52,44 anew, the driver's `creatures` gave every hostile creature of the area's fills the word `0x4001`, 18 of them of the types 32, 34, 80, 313 and 567, and a hostile one of the next sector's fill the word `0x1` (docs/re/ai.md, "The guards' mode on a hostile creature").

## `MakeGroup`

`MakeGroup` (type 115, `0x4AB940`) is not a group of creatures but a rule of their equipment: its record adds an entry of `0xA0` bytes, up to 20 creature types (`02`), three items each by a pool and a chance in percent (`87`, `88`, `89`), a byte for the item maker (`8B`), a name (`1D`, `1E` or `16`) and up to ten spells (`67`), of which a creature takes one at random (`+0x2B6`, `+0x261`).
A spell's `+0x261` is a summon's type, named after an `ECS_BIGSUMMON` (docs/re/ai.md, "The creatures' spells"), which no rule of any tree names.
The name becomes the creature's key `+0x3C` (below), which its panel and its labels show and by which it takes no idle action (docs/re/ai.md, "The idle action"): the 260 functions whose `FillSector` makes the type 146, which has no name of its own, all name it in their first rule for it, and the 1,000 that make the 140 name it by the 140's own name (docs/02 §8, #684).
Its one reader is `0x47F8E0`, which `FillSector` calls for each creature it makes of those types; the items come from the start script's `Waffenpool` pools, which `wea.bin` then replaces (below).

Read 2026-10-20 (#228):

- `Waffenpool` (type 114, inline in the record walker at `0x475F1A`) adds its record's last `02` item to its `0B` pool (0 to 254) of the interpreter (`+0x448 + pool · 0xC`), duplicates kept, so a repeated item weighs more; the Seraphim's start script makes 114 pools of 1 to 32 items (706 weapons, 158 pieces of armour, 38 shields, 2 helmets, 2 arm pieces) by 906 records, the same in every tree.
- Once the start script has run, the engine's start (`0x46F9B0`, a new game's and a load's) reads `bin\wea.bin` over the pools (`0x470B20`; read 2026-11-13, #2651): each of its 256 lists `{u32 k; u32 items[k]}` becomes the whole of its pool, the vector sized to `k` and overwritten, so an empty list empties its pool.
  Its other path, where the start script does not run (`0x470CC8`), and `0x4A9C70` read it the same way; nothing writes it.
  In 2.28 it differs from the 16 trees' start scripts in pool 200 alone: the item 1833 for their 1773, which the rules of the types 210 and 346 give as the first item at 30 % (139 rules in the Seraphim's tree).
- A rule's slots default to the pool −1 for the first and the third, 0 for the second, all of chance 0.
- For a creature of the first rule in the sector's order that names its type (the rules of the `Enter` that runs; a later rule for the same type gives nothing), `0x47F8E0` rolls each of the three slots in order, `rand() % 100` below its chance, and takes an item of its pool at random among its entries; after a matching rule, the creature takes no item of the general maker even with all its chances 0.
- The first item: a crossbow or a musket (kinds 12 and 14, `0x427E80`) whose wielder's model lacks the motion slot `0x8B` is replaced by a random weapon of kind 1, or 7 where the model has the slot `0x72` (`0x5C7FA0`); then, for a first item made, the type's own list (`0x4805E0` to `0x480787`, read 2026-11-20, #3070, **confirmed** by code), each choice a draw of `rand()`:
  - the ogres 39 and 40 (`TYPE_NPC_OGRE_CLOTH`, `_METAL`): whatever the first item, one of the ogres' weapons 1800 to 1804 (`rand() % 5`);
  - the trolls 49 and 51: the ogres' club 1801 for an odd draw, else their mace 1802 (`rand()` odd or not);
  - the Fetzer 202 and its champions 344 and 359: the ogres' axe 1800 or a sword, 1803 or 1804 (`rand() % 3`), the 202 drawing once more before (its draw's club or mace is never used);
  - the princes' guards and the hell golem (187, 204 to 208, 253 to 255, 330 to 332): a first item of the guards' weapons (3651, 3652, 3655, 3656, 3657) kept, else one of them (`rand() % 5`), and a second item of their shields (3653, 3654) kept, else one of them (`rand()` odd or not);
  - the goblins 76, 118 and 127 to 129: the items as they are;
  - every other type: the ogres' weapons 1800 to 1804 become 1723, 1720, 1759, 1729 and 1752 (`TYPE_WEAPON_AXE_BARBARIAN`, `_HAMMER_WAR`, `_HAMMER_RABENSCHNABEL`, `_SWORD`, `_SWORD_SKLAVENTODE`).
  The list follows the crossbows' change, so an ogre's crossbow becomes an ogre's weapon; in the Seraphim's tree the 372 rules whose first pool holds the ogres' weapons (75 and 130) name the ogres and the trolls alone.
- The second is made only after a first item that is a weapon of a kind other than 2, 3, 4, 7 and 12.
- The third, a worn piece, goes through the armour switch (`0x43CA20`, the lists of `Rust.bin`, `tables/armour_switches.ron`), by the creature's type folded (304 to 306 as 314, 307 and 308 as 313, and others): the type's piece where the item's list names it, nothing where the list lacks the type, the item itself where it has no list.
- The creature maker equips them in order as `CreateNPC`'s items (`0x54B130`, the hand by `0x54ACC0`), and an item left without a place is destroyed; `8B`, passed to the items' maker (`0x5D5080`), is never read (**hypothesis**: it does nothing in 2.28).
- `FillSector` gives each creature one spell at random of every rule that names its type, the last rule's counting, and the rule's name (`0x47EFE7` to `0x47F0E2`).
  A rule's spells count only where its first is not 0; one of them is drawn by `rand() % n`, no draw for one alone, and a drawn 255, a name the reader does not know, clears the creature's mark instead (`+0x25F` 0, `0x47F08A`; docs/re/ai.md, "The creatures' spells").
  The name is the text that the rule's `1D` (a `res:` number), `1E` or `16` names, kept at the rule's `+0x74` as the field reader's value (`sdk_FIELD_READER`, `0x472BC0`): a `1D`'s number itself, a `1E`'s text's id with the bit `0x80000000` (`sdk_QB_RESOLVE`, `0x672740`, 0 where the texts lack it), a `16`'s 0, no name.
  Walking every rule, `FillSector` puts a matching rule's name, where it has one, in the creature's key `+0x3C` (`0x44A1B0` at `0x47F0C2`), so that the last named rule of the type wins and a later rule of no name leaves it (read 2026-11-20, #3071, **confirmed** by code).
  `sdk_REFKEY` (`0x44A1C0`) answers that key before the type's name, so the foe's panel, the labels and the character sheets show the rule's name (docs/re/cursor.md, "The foe's panel"): 3,320 of the Seraphim's tree's 22,762 rules carry one, the ice elf champion 146, which has no name of its own, among them.
- `CreateNPC` takes items by the rules too when its record has an operand `54` of 0 or more (23 records of the quest functions), by the rules the last `Enter` left.
  The rules' vector (`0xAB7850`) is the last `Enter`'s: the sectors' runner (`0x4939F0`) empties it before it runs a sector's `Enter`, whose `MakeGroup` records fill it again, and `sdk_CREATENPC` calls `0x47F8E0` with it at `0x484903` once the creature is made.
  So the bounty targets of `Kopfgeldauswahl`, made far away, take the rules of a sector about the bounty's object (**confirmed** by code).
  `FillSector` calls `0x47F8E0` for every creature it makes (`0x47D625`), and a creature whose type no rule of the vector names takes its items by a general maker of its own, by its model's motion slots (#3185).
- The two levels that both callers pass `0x47F8E0` (**confirmed** by code), its fifth and sixth arguments on the stack:
  - `h`, the hero's level: `FillSector`'s the local hero's (`+0x3FE`), in a network game the highest of the party's (`0x47C6BA`–`0x47C78E`), `CreateNPC`'s the local hero's alone (`0x4848AB`);
  - `L`, the items' level: `FillSector`'s the run's level, held at 300 (`0x47D34B`); `CreateNPC`'s a byte of its tag `0x33`'s pair `(a, b)` against `h`, `a` where `a ≥ h`, else the least of `b` and `h` (`0x4848AB`–`0x4848E9`).
  - The pair defaults to `(−1, 0)` (`0x4825F3`), and no `CreateNPC` of the 20 trees carries the tag `0x33`, so that `CreateNPC`'s `L` is 0.

**The general maker** (`0x47F8E0` from `0x47FD20` to `0x4807D6`, read 2026-11-23 for #3185, **confirmed** by code; not seen), for a creature whose type no rule of the vector names, `L` the level passed (the run's, held at 300, or `CreateNPC`'s):

- First a log line alone, `Spawncreature ohne Waffenpool` with the type's name and the fill's sector, where `0x423460` of the sides' table (`0x422820`) answers no for the type's class (`0x43ADC0`) and 1, `0x47F7E0` passes the type and the fill's sector (`0x94E08C`, `0x94E090`) is set (none of the three read further); nothing of the items depends on it, and the rule's path has a log line of its own, alike, where its three slots gave nothing.
- The model's slots (`0x426250` of the type, `0x4117B0`): `0x8B` (139, the crossbow's attack), `0x54` (84), `0x59` (89), `0x5E` (94), `0x68` (104), `0x6D` (109), `0x72` (114, the bow's) and `0x77` (119), the first attacks of the classes 12, 1, 2, 3, 5, 6, 7 and 8 (docs/re/motions.md, "The slots of the actions"); `0x4F` and `0x63` are asked and not used.
- The kind, by `rand()` draws taken in this order and only where the slot asks them, the first that holds winning:
  1. with `0x8B`, `rand() % 7` 2: the kind 12, a crossbow;
  2. with `0x72`: where the type's name (`0x43CED0`, the types' catalogue, `tables/type_names.ron`) holds `ELVE` (the elves: 4, 5, 105, 108, 133, 134, 319 to 321, 326, 327, 693), an odd `rand()` gives the kind 7, a bow; then `rand() % 7` 2 gives it;
  3. with `0x54`, `rand() % 5` 2: the kind 1;
  4. else with `0x59`: `rand() % 5` 2 the kind 2; else `rand() % 3` 2 with `0x54` the kind 1; else on to 5;
  5. with `0x77`, an odd `rand()`: the kind 8, two weapons; else with `0x5E`, an odd one: the kind 3; else with `0x68`, an odd one: the kind 5, or else, `0x6D` asked only there, with `0x6D` an odd one: the kind 5;
  6. none: no weapon.
- The weapon: `0x5C7FA0` of the category 5 and the kind chosen at the level `L`, any class, set pieces left out and the quality 14 (`0x47FFAF`–`0x480133`), as the crossbows' change asks it below.
  Its third argument, 100 where `L` is above 2 and else `L`, only the chooser's log line of a choice that finds no type reads (docs/re/items.md, "A pass: what it makes"): `L` alone bounds the choice.
  For the kind 1 a shield too (`0x5C7FA0` of the category 13, any kind, at `L`, its third argument 100) where `rand() % 4` is 1, else where `L` is below the hero's level `h` and a second `rand()` is odd (`0x47FFDF`–`0x480017`), so in 5 cases of 8 where `L < h` and in 1 of 4 where not.
  For the kind 8 a weapon of the kind 1 at `L` (`0x480040`), the second item the same type, a weapon in each hand.
- A worn piece of the type's own list, `rand() % 21` drawn among its pieces, nothing for the rest of the 21: the types 259 and 304 to 306 one of 3810 to 3825 (16), 260, 307 and 308 one of 3826 to 3836 (11), 4 and 319 to 321 one of 3754 to 3761 and 3160 to 3164 (13), 38 one of 3785 to 3792 (8), 39 and 40 one of 3776 to 3784 (9), 76, 118 and 127 to 129 one of 3089 to 3094 (6); every other type none.
- Then the paths join: the crossbows' change and the types' own lists of the first item (above), the second item only after a first of a kind other than 2, 3, 4, 7 and 12, the worn piece through the armour switch, and the items' maker at `L` with the quality key 0 and the rule's byte, 0 here (`0x4808E3`, `0x480969`, `0x4809E9`).

**At `CreateNPC`'s items' level 0** (**confirmed** by code and on the converter's tables):

- At `L` = 0 the chooser holds the level 0, its jitter 1, and wants each type's record levels `+0x94` and `+0x99` below 1, a test that the general maker's calls never leave out (their flags 0, docs/re/items.md, "A pass: what it makes").
- Every type of its lists of weapons (1,199) and shields (168) has a record level `+0x99` of 1 or more, and `+0x94` too, so that no kind finds a type at 0 and no shield is found.
- So a creature that the general maker arms at `CreateNPC`'s `L` takes no weapon and no shield, whatever its model's slots and the draws, and with no first item no second one; it takes only the worn piece of its type's own list, which no level bounds.
  **Seen**: the general maker's 31 choices for two games' bounty targets, of the kinds 1, 2, 5, 7 and 12 and the shield, all at the level 0, found no type (docs/re/evidence/spawning.md, "`CreateNPC`'s items at the items' level 0").
- The crossbows' change of a rule's first item finds no type at 0 either, so a rule's crossbow or musket that its wielder's model cannot shoot leaves no first item, and so no second.
- The joining maker makes each item at the level 0, whose factor `f` is the maker's least, 25 (docs/re/items.md, "The item maker `0x5D5080`").

**`CreateNPC`'s second making** (`sdk_CREATENPC`, `0x484908`–`0x484C15`; **confirmed** by code):

- For each of the three items that `0x47F8E0` gave, in their order, `CreateNPC` takes the item's object, makes an item anew where the `CreateNPC` record's tag `0x7B` sets no flag and the creature is no hero (an id above 16), and equips the item's own object (`0x54B130`).
- The item made anew is the first item in each of the three blocks (its id `[esp+0x2C]` read at `0x484957`, `0x484A5A` and `0x484B5D`), by its own record (`0x5BEB30` with −1), at the creature's level brought back to bronze (`0x5522D0` of `+0x3FE`) with a quality key `rand() % 4` and the unread fourth argument `rand() % 4` drawn before it.
- So the first item is made anew once for each item given, its last making standing, and the second item and the worn piece keep their making at `L` with the key 0.
- Without a first item nothing is made anew: at `CreateNPC`'s `L` of 0 a worn piece or a rule's second or third item keeps the level 0's values.
  **Seen**: a golem's first item made at the level 0 with the key 0, then at the level 1 with the key 2; a thief's worn piece made at the level 0 and not again, its block reaching the equipping without the maker (docs/re/evidence/spawning.md, "`CreateNPC`'s items at the items' level 0").
- Every `CreateNPC` of the operand `54` in the Seraphim's tree is a boss of the level tag 1000 (21 of `Kopfgeldauswahl`, 2 of `grab_uw`), whose first raise brings its items to its new level (docs/re/fight.md, "Bosses and champions"); the add-on's quest 54 has four that are no boss, two of the type 184 and two of 197.

**How many go by it** (counted 2026-11-23 for #3185 over the converted trees, `assets-src/netscript/<tree>/sectors/*.luau`, each `Enter`'s records in their order: a fill's line goes by a rule where a `MakeGroup` before it in that `Enter` names its type, and every rule of the trees comes before its fills; the models' slots of the converted models, the union of each glb's animations' slots; **estimate** of the creatures by each record's density, `(a + b)/2` times the sector's 50 % times 1.2, or 0.8 for the animals' records, shared by the lines' weights): in the Seraphim's tree, the same in the Underworld's, the 5,309 fills hold 14,000 lines, some 16,300 creatures; 5,294 lines, some 6,500 creatures, go by a rule, and 8,706, some 9,700, by the general maker, of which 8,226 (some 9,250, the animals and the beasts, whose models have none of the eight slots and whose types have no list) take nothing and 480, some 480 creatures, of a model with one of the slots or a type with a list, may take items by the draws: among them the soldiers 274 to 277 and 290, the princes' guards 187, 253 and 254, the black rider 256, the dryad 238, the dark elves 319, 320, 327 and 693, the Fetzer 202 and 344, the terror sprinters 211, 212 and 349, the magic skeletons 48 and 80, the zombies 33, 34, 711 and 712, the skeleton warriors 713 and 714, the orc warrior 85, the minotaur 43, the thieves 260 and 308, the black magicians 272 and 273, the priests 311 and 312, the nobles 597 and 598, the goblin 127 and the type 199.

The weapon that replaces the first item is `0x5C7FA0`'s (the client's `TypeManager::getRandomItem`, the drops' choice of a type, docs/re/items.md, "Drops") of the category 5 at the items' level `L` that `0x47F8E0` is given (`FillSector`'s run level held at 300, `0x47D34F`, or `CreateNPC`'s), of the kind asked, the quality 14, any class and no set piece (`0x480547`–`0x4805C6`); none where no type fits, and then no item at all, the second item following the new first's kind.

`CreateNPC` (`sdk_CREATENPC`, `0x484C44` to `0x484CE8`) changes each of its record's items so too, after the creature's level is set (`+0x3FE`, `0x48475B`; a boss's raise comes at its first fight, `0x550E50`), read 2026-10-27 (#1217):

- a crossbow or a musket (`0x427E80`) whose model lacks the slot `0x8B` becomes a bow, `0x5C7FA0`'s weapon of kind 7 at the creature's level;
- then a ranged weapon (`0x427ED0`, kinds 7, 12, 13 and 14), the new bow among them, whose model lacks the slot `0x72` becomes a weapon of kind 1;
- the thieves' models (`THIEF_MAL`, `THIEF_FEM`, `THIEF2_MAL`, `THIEF2_FEM`) have `0x72` and not `0x8B`, so a thief of a record's crossbow holds a bow and shoots arrows: the bandit of 54,39 (`create_npc { _02 = { 260, 1730 } }` of `Sector54039Init`) among them.

About the start, the thieves of 48,37, 48,38, 49,37 and 50,37 take a bow, half of them a shirt; those of 48,39 to 48,41 a sword or a bow, the swordsmen sometimes a round shield, and the black magicians a staff.

## The waters' crabs and fish

Status: **confirmed** by code (`0x4939F0`, read 2026-10-23, #575) unless marked otherwise.
After the sector's `Enter` function, the runner looks at the sector's list of kept creatures: with none, or more than 4,999, or the network-game flag `0x182EBEC` set (docs/re/netscript.md, "In the Seraphim's tree"; docs/re/saves.md, "The file"), it puts crabs and fish in the sector's waters; else it puts the kept ones back.
A sector with no `Enter` function does the same.

- None in a sector one of whose two liquid materials (keyx `+0x2E0`, `+0x2E1`, docs/02 §5.1) is 4, 5 or 6, `A_LAVA`, `B_LAVA` or `C_LAVA`.
- It walks every other row of the sector's 64, from the row 0, 1 or 2 at random (`rand() % 3`), and in each row every other cell, from the cell 0, 1 or 2 drawn anew.
- A cell fits when its nature is a liquid's (`0x90` or `0xA0`) and its four first corner heights (`+0x10`, its bed) all lie between −14 and −2, exclusive: −5 or −10, the heights being multiples of 5 (`0x47C5B0`, which takes the two bounds).
- A fitting cell takes a creature in 11 (`rand() % 11`) when its eight neighbours are liquid cells whose beds lie between −25 and −2 and fewer than 14 of the 16 cells two away are: a shallow cell near a shore, none in open water.
  The cells about it may lie in the next sectors: the position names the global cell, and the world loads their sectors if it must (`0x634340`).
- The area of the sector (keyx `+0x2C0`, through the sector information's `+0xD7`) and the dungeon test of the cell's sector (`0x63D260`, `0x622E20`) decide the type.
  In a dungeon out of the areas 13, 16, 17 and 55 it makes none.
  Otherwise it makes a 164 in three (`rand() % 3`), else a 165, after one more `rand()` whose number is not used.
  In those four areas it makes a crab, the type 163, in their dungeons always and elsewhere in three.
- The object maker `0x5FBA40` makes it on the ground at the cell's centre, `(cell + 0.5) · 53.66563` truncated, with the bits `0x90000000` of `+0x14`, bit 31 the mark of a creature made during an `Enter`, which the exit handler keeps.
  It faces `((s − 50) · 0.02, (r − 50) · 0.02)` on the grid, `r` and `s` two rolls of 0 to 100 (`0x44DD90`).
- The crab's type 163 is `items.pak`'s `krabbe.grn`, which no record of `Creature.pak` describes (#603, "A type without a record" below).
  The fish 164 and 165 are `fisc_01.grn` and `fisc_02.grn`, of class 6, the base 5, 10, 20, 10, 0, 3 and the skills 8 and 9; the 166 of `fisc_03.grn` is never made.

Seen in the original on 2026-10-23, at the Seraphim's start with its world paused, five fish:

- the 165s at 3182,2526 and 3170,2550 (49,39), at 3298,2465 (51,38) and at 3321,2526 (51,39);
- the 164 at 3325,2469 (51,38).

Each is at level 1 with 100/100 health, peaceful, its AI's state and action 0, and its attributes are its base.
Its `A` is 12.5 times 1.07 and its `D` 17 times 1.28: its two skill slots at level 1, as `0x586C00` makes the stats with no level's setter after it.
Its most health is the stats' own 100 (**hypothesis**: `0x5658F0` never runs for it).
The rule above fits their cells on the sector files, and also the 165 at 3398,2515 in 53,39 and the 164 and 165 at 3214,2827 and 3234,2843 in 50,44 seen earlier (#575).
Over the world, 27,618 cells of 700 sectors fit it (counted on the sector files 2026-10-23).
A quarter of the cells is visited, and one in 11 of those takes a creature, so the original makes about 630 crabs and fish when every sector comes in once with an empty list.
A sector does not keep its crabs and fish as it leaves: they lack the fills' mark `+0x2B8` bit `0x80`, which only `FillSector`'s creature maker sets (`0x4811B7`, the one `or` of the bit in the code by a scan of its stores, 2026-10-26, #1107), so the next `Enter` with an empty list makes them again.
They never leave their cells (**confirmed** 2026-10-25, #967, docs/re/ai.md, "The peaceful creatures' behaviours"): the items' loader gives the types 163 to 166 the category `0x20`, whose creatures take no behaviour and whose walks stop as they start.
The fish 1334 (type 164) at 3182,2526 stood on its cell over two minutes with the Seraphim on the next cell, its AI between the states 0 and 2.
A save keeps the crabs and fish of the sectors about the hero, and a load gives them back on their cells and makes none anew (docs/re/saves.md, "The waters' fish"); those of a sector that left the 3 × 3 were destroyed with its exit and are in no save.

### A type without a record

Read 2026-10-23 (#603); **confirmed** by code and in the original unless marked otherwise.
The client finds a type's `Creature.pak` record through its items table: the word `+0x1A` of the type's 128-byte entry is the record's place in the table of `Creature.pak`'s records, as the file holds them (`+0x563008` of the items table, 86 bytes each), which the loader `0x4371C0` writes for the id of every record; `0x43AD80` gives the record, or none where the word is 0.
`items.pak` holds 0 there for every type (its 17,409 entries), so the type 163, which no record names, keeps 0 and the crab has none:

- its class is 0 (`0x43ADC0`), the side its constructor `0x52DE40` gives it, a friend of every side but 13 (docs/re/fight.md, "Sides"), so it is peaceful;
- the stats' maker `0x586C00` gives it the level 1, the base attributes 25, 15, 20, 20, 10 and 5 and no skill slot (its defaults for a type without a record, as a record gives a fish its base and its two skills);
- its speed is `0x4F73C0`'s, the default of `0x4F75F0` for a type whose record gives none: 100 walking and 200 running for the type 163, as for any type out of that function's list;
- the functions that take the record's place without `0x43AD80`'s test, as the shadow's `0x426D30` does, read the table's first record, of the id 0, whose flags are 0: the crab casts its shadow;
- its model `krabbe.grn` has no motion slot (its `ModelDesc`, docs/02 §4.5), so it plays no motion (**hypothesis** by the data: it stands as its model is made); the `KRAB_*`, `KRA1_*` and `KRA2_*` motions are the killer crabs' (`Killerkrabbe*.grn`, the types 209, 347 and 348, 20 of which stood about the hero in 50,9).
  Like a fish it takes its flags at its first update (docs/re/ai.md, by code): 8, the townsfolk's, being made by the waters' runner as by an `Enter` function, of class 0 and not hostile.

Seen in the original on 2026-10-23 under the driver of #448, the Seraphim at level 1 on bronze:

- in 50,9 (area 55, a dungeon by its keyx, docs/02 §5.1), 21 crabs and no fish, all crabs as in a coast's dungeon; in 44,67 (area 13, no dungeon) 5 crabs and 5 fish;
- each crab of the type 163, peaceful, at level 1 with 100/100 health, its attributes its base 25, 15, 20, 20, 10 and 5, `A` 22.5 and `D` 21, each times 1 (no skill), its attack speed 140, then 120 and 130, its least and most physical damage 8.375 and 11, its resistances 1.59, 1.18, 0.59 and 0.8 before their multipliers;
- with the world running, none of the five crabs within 40 cells of the hero in 44,67 left its cell over 40 s of play, the cells about them water that no creature may walk on.

Of the 163 sectors of the four areas whose waters fit the rule, 31 are dungeons, whose waters take crabs alone (counted on the sector files 2026-10-23).

## The start of the Seraphim

The nine sectors about the start (49 to 51, 38 to 40) are of the levels 1 to 4; their neighbours to the west and the north (48,37 to 48,41, 49 to 51,37) of 25 to 38.

- Their `Enter` functions' `FillSector`s make rabbits alone (`RABBIT.GRN`, two records of `35:(6, 6, 4096)` a sector: about ten a sector for a hero of level 1, a quarter of them of the variants 592 and 593), and place the start sector's novices, a chicken and a rabbit, three pigs in 51,38, and farmers, citizens and animals in 50,40.
- Their `Init` functions place four goblin warriors (`gob_warrior.grn`) in 51,39 and two thieves with their weapons in 50,40, hostile; the ring about them 21 goblins and 11 thieves more.
- Further west and north, the monsters' `FillSector`s make bandits, black magicians, flight lizards and wolves, about 14 hostile creatures a sector.

## Open

- Which code reads the interpreter's byte `+0x10`, which a region's `Enter` sets for its time.
- Whether a load runs no walk at all, or a walk that the saved bits `0x800` leave idle.
