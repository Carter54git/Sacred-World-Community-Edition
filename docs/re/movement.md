# Walking: the cells and the way

Recovered from the GOG `Sacred.exe` 2.28 with Ghidra 12.1.4 on 2026-10-18.
The cell record is in [docs/02 §5.2](../02-data-formats.md#52-a-sector-in-sectorswldx-the-32-b-floor-cell).
Status: **confirmed** on the code unless marked otherwise.
Implemented in `opensacred-convert` (`script_repairs`, `tables`, `world`), `opensacred-data` (`world`), `opensacred-formats` (`tables`, `world`), `opensacred-game` (`ai`, `buildings`, `crowd`, `effects`, `fight`, `followers`, `hero`, `motions`, `npcs`, `npcs/doors`, `npcs/entities`, `npcs/kept`, `npcs/levels`, `npcs/states`, `npcs/tests/walking`, `npcs/walking`, `paths`, `pick`, `saves`, `scripts`, `sectors`, `terrain`) and `opensacred-rules` (`fight`, `minds`, `timers`, `ways`) (generated from the code's citations of this note).

## Which cells may be walked on

`0x636C10` tests a cell, given by its global position and a layer: it fetches the cell (`0x634C50`) and returns whether it may be walked on.

- Not when the low nibble of the cell's ground byte (`+0x1F`) is 1 or 2, or its flags (`+0x1E`) have bit 3.
- A cell with flag bit 2, a door, is looked up by its position and layer (packed as `((x << 14 | y) << 4) | layer`) in a tree of the world's triggers; when it has one, the cell may be walked on when bit 0 of the word at `+0x0A` of the trigger's 16-byte record is set (the table at `+0x268` of the world, whose records also give the buildings' states, docs/re/drawing.md); otherwise the rule above decides.
  The tree is the scripts' (`0xAB44C8`, `+0x7548` of the script manager at `0xAACF80`), and the scripts' `TriggerPatch` records fill it at run time, setting the flag on the cells they name (#211, "The objects in the way"): the doors of the sector files are not its only cells.

**The layers.**
For layer 0 `0x634C50` returns the sector's own cell.
For another layer it reads the `Static.PAK` record that the layer names (`0x635E50`, a cache of the records by index), and through the record's sector (`+0x0C`) and its byte at `+0x2D` a grid of cells of its own: an origin and a size in cells, and the cells, 32 bytes each, row by row; a position outside the grid has no cell.
So a building's inside is a grid of cells of its own, which the hero walks on another layer.
The grids are the layers of the sector's third chunk (docs/02 §5.2, **confirmed** on the files: 1,870 of them, the buildings' insides, their walls 1 or 2 in the low nibble and their doors flag bit 2).

Read 2026-10-19 (#104): a creature's layer is the record of a building's floor, and its position carries the floor's number (a byte at `+0x24` of the object).
`0x6354D0` finds the building of a position: the ground cell there, moved by its offsets (`+0x1C`, `+0x1D`) to the building's anchor, and in the anchor cell's chain the first static of flag `0x10`, the building's object.
`0x635440` gives a building's floor `n`: the building itself for 0, else its `n`-th child (its first child, `+0x17`, then the children's chain, `+0x1F`); `0x6353A0` gives a layer's floor, its place among its parent's (`+0x1B`) children from 1.
So floor 1, the ground floor inside, is the building's first child, floor 2 the next, and each child's `+0x2D` is the index from 1 of the inside layer of its sector that holds its grid.
The data agree (**confirmed** on the files, `tools/analysis/world/world_dump.py`): 1,245 buildings, of 1 (660), 2 (549), 3 (34) and 4 (2) floors; every floor lies in its building's sector and names one of its inside layers, and 1,868 of the 1,870 layers are a building's floor; every one of the 973 entrances leads onto a floor 1 whose grid holds the entrance walkable.

The data agree (**confirmed** on the sector files): in the start sector, the monastery's footprint has 1 in the low nibble, so it is a mass to a hero outside it, and the pond, the fences and the walls have 2; its inside, a layer of 34 × 30 cells, has its rooms and corridors free and its walls 1 or 2.
In sector 50,40 each house is a mass of 1 with one cell of flag bit 2 on its side, its door, and its inside layer has a door at the same cell; the cemetery is a railing of 2 with a gate of two such cells and no layer.
The monastery's layer has no door: its corridors open onto cells that are walkable on the ground too, its courtyard and the road round it; it is entered at its entrances (below).

**Positions and layers** (read 2026-10-23, #568).
A position is 16 bytes: the sector's number (`u16` at `+0`, 0 for none or not looked up yet), x and y (`i32` at `+4` and `+8`) and the floor (`u8` at `+0x0C`, 0 the ground, 1 a building's ground floor).
A cell position gives the global cell; a world position, as an object's at `+0x18` (docs/re/objects.md), the world units.
`sdk_BUILD_POS` (`0x6224B0`) fills one from its four values, and `0x6224E0` makes the cell position of a world position, its x and y divided by a cell's side (the float 53.66563 at `0x892044`) and truncated.
The world (`+0` of the object manager, `sdk_OM`; kept at `0xAD3560`) numbers its sectors in a table of 128 × 128 `u16` at `+0x284`, by the sector's coordinates (the cell's divided by 64), row by row; `0x6342C0` looks a position's number up there, and `0x635D10` and `sdk_SECTOR_RESOLVE` (`0x635C40`) keep a number whose sector holds the position and look it up otherwise, returning whether there is one.
`0x634C50` and the functions below do the same, so a position built with the number 0, as the teleport builds one, serves them all.
A sector (`0x634840`: the world's vector at `+0x240`, by the number) has its first cell at `+0x44` and `+0x48`, its cells at `+0x6C`, and bit `0x10000` of its flags at `+0x30` while its cells are in memory; `0x634340`, which `0x634C50` takes a sector's cells from, reads them from the sector file where they are not, into a cache of up to 96 sectors.

**The active sectors** (**confirmed** by code): the bit `0x800` of a sector's `+0x30` marks it one of the 3 × 3 sectors about the local hero's.
As the world's view changes its sector (`0x6263B0`, its `+8` the new sector and `+0xC` the old), each of the new nine that was not among the old is made active (`0x6261A0`: the bit set, the sector's enter of the scripts, `0x4939F0`, the weather's event 10 and `0x5FE930(sector, 1)`, its objects put back on the timer).
Each of the old nine that is not among the new is made idle by its leave (`0x6262A0`): where its bit is set, or in a network game, its exit handler runs first (`0x4954C0`, which destroys the objects of its marks, docs/re/spawning.md, "The sectors' functions") and the weather's event 11 is posted; then the bit is cleared and `0x5FE930(sector, 0)` takes what is left of its objects off the timer.
Its readers: the FX objects' tick (`0x5A6210`, docs/re/effects.md, "Each frame"), `sdk_CREATE` (`0x5FBA40`: a creature made in an idle sector, its type's category `items.pak +0x2E` 2 or 3, puts the sector's objects off the timer, `0x5FBB8A`), the saves (`0x469321`, `0x4693AF`), the objects' update (`0x44B9D0`, below).
`0x639D30`, `0x4AB160` and `0x450140` read it too (not read further); `0x638EF0` gives the bit of a sector by its number.
So an object that the exit leaves in an idle sector does not run, its update being the timer's call of its virtual `+0x04` (`0x640B10`): an effect there neither moves nor acts until the sector's return (docs/re/effects.md, "The set-up: one system per type").
An object is a sector's by its own place: an effect that follows a creature by its system's flag `0x200` or `0x400000` is moved into its bearer's sector at each of its updates, and so goes off the timer with its bearer's sector (docs/re/effects.md, "The set-up: one system per type").
An object that moves into an idle sector stays on the timer (`0x5FCB70`): there an effect is ended at its next tick or, in a game of one player, taken off it (docs/re/effects.md, "Each frame"), and an arrow, which tests no sector, flies on to its life's end (docs/re/fight.md, "The archers").
A creature's update is its timer's call too: the creatures' virtual table (`0x891184`) holds the update `0x5375C0` at `+0x04` and the timer's callback `0x54D6E0` at `+0x08`.
The timers' scheduler (`0x640B10`) hands each call the time since the listener's last call, and the putting of a listener on the timer (`0x640640`) takes the moment of the putting for its last call, so that its first call after it takes the time since then alone.
So a creature that its sector's exit spares (an `Init`'s or the start script's, docs/re/spawning.md, "The sectors' functions") stands while the sector is idle: it neither decides nor walks, its script's queue waits (`0x59A840`, docs/re/netscript.md), and its effects' seconds stand (`0x562730`, docs/re/arts.md, "The effects").
At the sector's return its first update takes a part of a tick: the time away is lost, not caught up, and the creature takes up its doings where it stood.
**Seen** (docs/re/evidence/movement.md, "Creatures of an idle sector"): two thieves of the Seraphim's start had no update and stood on their cells through two stays away of 38 and 39 s while their sectors were idle, and their first updates after the return took 0.065 and 0.081 s; an effect of 30 s on one ended 29.6 s after the return, 69 s after it was given.
Taken off the timer, the callback takes the items of the creature's 19 slots off it too (`0x550470(0)`); put back, it puts them back, each item's virtual `+0x30` with the creature's place (`0x550470(1)`).
Two kinds of creature put themselves back at once as they are taken off (`0x54D6E0` with 0), and so run on in an idle sector:
- one of `+0x1F4` bit `0x100` whose master (`+0x251`) is 0 to 16: a hero's follower or a summoned one, the scripts' hired followers of the flag 4 not among them (docs/re/ai.md, "Followers");
- one in the AI's state 6, a cast, of the spell 1 (`+0x120`), the teleport `PHASEN` (docs/re/arts.md, "The Mage's other spells"): the black magician 269's by its fills' rules (docs/re/ai.md, "The creatures' spells"), or one that a script's `Attack` of `ECS_TELEPORT` orders (docs/re/netscript.md, "The other kinds, the waits and the cinema").

A creature that ticks in an idle sector takes itself off the timer in its own update where the local hero is farther than 6,900 world units, some 128.6 cells, or there is none (`0x53793C`–`0x537AB7`).
- It is one of an id above 16, no horse ridden by a player (`+0x1EC` 1 to 16), whose sector by its position's word (`+0x18`, `0x634840`) lacks the bit `0x800`, and whose master (`+0x251`) is not a player: a player's follower runs on wherever it stands.
- The distance is the integer root (`0x4B2710`) of `dx² + dy²` against `0x1AF4`, either axis past 32,000 counting as farther.
- Before it goes off the timer, a creature in the world (`+0x14` bit 2 clear) is taken out of its cell's chain (`0x5FC8B0`), which sets that bit, and the bit is cleared again; it logs its sector and runs the rest of that update.

The sector's return finds it by the object manager's list of its sector's objects (`0x5FE930` with 1), which each move of an object keeps by its place (`0x5FCB70`; docs/re/spawning.md, "The sectors' functions"); an object of `+0x14` bit `0x10000000`, an `Enter`'s, that moves into an idle sector joins no sector's list (`0x5FCB70`, `0x496060` at `0x5FCC6E`).
Its first update in the active sector links it into its cell's chain again (**confirmed** by code): the objects' update (`0x44B9D0`, `0x44BA20`–`0x44BBA9`) walks the chain of the object's cell on its floor.
An object in the world (`+0x14` bits `0x12` clear) that the chain lacks, or whose cell's chain is empty, takes the bit 2 and is put at its own place (`0x5FCCB0`), the log naming it linked to the world.
Until that update the cell's chain lacks it, so that no test of a step meets it there.

**No step in an idle sector.**
A creature that ticks in an idle sector walks no step there all the same (**confirmed** by code, and **seen** where marked).

- The objects' update (`cObject3D`'s, `0x44B9D0`) runs in the creature's at each update (`0x537DDA`), before its queue's step (`0x5396CC`) and its action's (`0x53993D`).
  It takes away the model of an object in the world (`+0x14` bit 2 clear) of an id above 16 whose sector by `+0x18` lacks the bit `0x800` (`0x638EF0`): its virtual `+0x28` with 0 (`0x44BA12`), the creature's `0x5559E0`, which clears `+0x14` bit `0x4000000`.
- The moving action (`0x4F4770`) stops a creature without its model (`0x4F47BB`: that bit clear) at once, before anything else of its moving but a hold's test (`+0x200` bit `0x40000`, which leaves the creature as it is): `0x54E6D0(1, 0)` at `0x4F731F`, the action 0 and the AI's state 0.
- The drawing makes a creature's model as it draws it (`cCreature_render`, `0x599919`), and whatever makes it between two updates, the next takes it away before the action runs.
- So a creature that walks out of the 3 × 3 stops on the first cell of the idle sector that its next update finds it on, and every order there stops it again; it ticks on, deciding and stepping its queue, until it is that far from the hero, and from then stands until its sector's return.
  Its queue's walk is dropped within 12 orders of the stop (docs/re/netscript.md, "The anim mode and the creatures' queues").
- The test spares no creature of an id above 16: the two kinds above, which run on in an idle sector, walk no step there either (**confirmed** by code, not seen for them).
- A creature in an active sector whose model the drawing has not made yet is stopped so too.
- **Seen** (docs/re/evidence/movement.md, "A scripted walk into an idle sector"): two creatures that a script's queue walked west across the 3 × 3's edge, some 70 cells from the hero, stopped on the idle sector's first column, each at its first update there.
  At that update and at each after it the model was taken away and the moving action stopped them; they stayed on the timer, and their queue dropped the walk 1.2 s later.
  Brought into the 3 × 3 afterwards, they stood where they had stopped, their walks gone.
  One of them, never drawn before, was stopped so by the walk's first order at its start in an active sector, and walked from the next order on (what made its model then was not read).

A layer is 0 for the ground, or the index of a building's floor's `Static.PAK` record; `0x635E50` reads a record of 64 bytes by its index (through the file's table of 12-byte entries at `0x100`, into a cache of up to 8,192 records), its sector's number at `+0x0C`, the index of its inside layer at `+0x2D` and the floor's height at `+0x33`.
`0x6354D0` (the world, a cell position, `n`) gives the record of a position's building for `n` 0 and of its floor `n` above, or 0 where the position's ground cell is no building's or its building has fewer than `n` floors; `0x635400` (the world, a building's record) counts its floors.
`0x635440` gives 0 so for a floor beyond its building's.
A building's own record taken as a layer reads the ground's cell, so that the layer of `0x6354D0(cell, 0)` and the layer 0 read the same cell.
The record names no inside layer (its `+0x2D` 0 in 1,244 of the 1,246 records of flag `0x10`, the fill `0xCD` in the other two; **confirmed** on `Static.PAK`), and `0x634C50` reads the ground's cell for the sector's first header, the ground's, of size 0 (docs/02 §5.2).
The scripts' teleport (`sdk_ENGINE_TP`, `0x54D9D0`) builds the position of its cell and floor with the number 0, takes the floor's record as the layer (0 for the ground), and places the creature only where the creature's own test of a cell, `0x4EBCA0` (the creature, the position, the layer and 1, as the test of a step `0x4F7E10` calls it), lets it stand.
The floor's record is `0x6354D0`'s for the given floor at the cell, so the ground's cell is tested where the cell is no building's or its building has fewer floors (`0x54DC37`–`0x54DC7A`); the put that follows takes its floor at the place ("Changing layers", "The given floor").
`0x636310` (the world, a world position) gives the height a position stands at on its floor: `0x636520`'s on the ground, else `0x636520`'s on the floor's layer plus the floor's `+0x33` times 28; `0x636520` (the world, a world position, a layer) returns it on the x87 stack.
The scripts' tree of trigger cells (`0xAB44C8`, below) is a binary search tree from that root: a node's key at `+4`, its trigger's index at `+8`, and the nodes of the lower and higher keys at `+0x0C` and `+0x10` (`0x4C48E0` searches it); the index names a 16-byte record of the world's table from `+0x268` to `+0x26C` (`0x634150`).

The original's driver asks these functions of a cell with `cell-info` (#568, docs/03 §3.8): for the ground, each floor of the building there and the hero's own layer, the cell's bytes, `0x636C10`, `0x4EBCA0` for the hero, the height at the cell's middle and the objects of the cell's chain.
Seen with it 2026-10-23 in the Seraphim's start: the chain of a cell is its level's own, the hero on a floor in the chain of the floor's cell and not of the ground's, and a chest on floor 3 of the building at (3342, 2507) in its floor 3's.
The height at a cell's middle is the mean of its four second heights times 2.5 (a cell of 1, 2, 1, 0 stands at 2.5), plus the floor's `+0x33` times 28 (224 and 448 on that building's floors 2 and 3, of `+0x33` 8 and 16).
The house's door of 50,40 (3256, 2578) is trigger 4220's cell on the ground and on floor 1, closed at the start, so neither walkable nor a cell the hero may stand on.

## Changing layers

Read 2026-10-18 (#99).
`0x5FCCB0`, the object manager's move of an object to a new position (called by the creatures' movement and some forty other places), takes the cell at the new position on the object's layer and moves the object between the layers by the low nibble of that cell's ground byte (`+0x1F`):

- 9, an entrance: on a cell of a building (flag bit 0), a creature that is not on the building's inside yet goes onto it, the layer of the building's object's first child (its `+0x17`).
- 10, an exit: a creature on a layer goes onto the ground.
- 5, 6, 7 and 8: a creature on a building's layer goes one floor up, one down, two up or two down (not below the ground): onto the ground at the same cell for floor 0, else onto that floor of the building whose ground cell the position lies on (`0x635440`), and, when it was on a layer, moved by the stair cell's offsets (`+0x1C`, `+0x1D` of the layer's cell), where the stairs arrive on the other floor's grid; nothing where the building has no such floor.
  The move sets the creature's flag `0x100` (`+0x14`), which a cell outside the nibbles 5 to 8 clears and which keeps the stairs from moving it again: a creature changes floor only on a stair it stepped onto from off the stairs.
- 3: a creature is put at a cell and on a layer that an object of the cell names (`0x6356E0`: the first static of flag `0x80` in the chain of the cell on the creature's layer; the object's `+0x23` and `+0x25`, a global cell as two `i16`, and `+0x2D`, the floor of the building there, 0 for the ground), when that object's trigger is open (bit 0) or it has none: a teleport.
  The statics come from `Static.PAK` alone, opened for reading (`0x633B4D`) and read by index through `0x635E50`, and no record of its 1,038,014 has the flag `0x80` (**confirmed** by the data).
  No code sets that bit of a static's `+0x08` (**confirmed** by a byte scan of `Sacred.exe` for its `or`s), so no cell's chain ever holds a teleport and the nibble 3 changes no layer, on the ground's 17 cells of it or elsewhere; the teleports in play are the scripts' (`sdk_ENGINE_TP`, above).
- A creature that comes onto a building's mass (1 or 2) on the ground, of a type outside `0x300`…`0x39C` (the types 768 to 924, 157 effects' objects, `TYPE_FX_*`, and no creature), is put onto the building's layer 1 where the cell is walkable there.

**The given floor** (**confirmed** by code): before the moves of the nibbles 3 and 5 to 10, `0x5FCCB0` takes the new position's floor byte as its caller gives it, and the object's layer by the ground cell at the new place.

- An object on the ground given a floor `n` above 0 goes onto the floor `n` of the building there, and stays on the ground where there is none or it has fewer floors (`0x5FCEAE`–`0x5FCEDD`: `0x6354D0` for the building, `0x635440` for its floor).
- An object on a layer goes onto the ground where the place's ground cell is no building's (`0x5FCF5E`–`0x5FCF7B`, `0x634EC0`).
- Where that cell is another building's than its layer's, it goes onto that building's floor of its floor byte, the ground where that building has fewer floors (`0x5FCF81`–`0x5FCFE6`); for the floor 0 that is the building's own record, which reads the ground's cells ("Which cells may be walked on").
- Within its own layer's building it keeps its layer, whatever the floor given (`0x5FCFC7`).
- Last, its floor byte becomes its layer's floor (`0x6353A0`, `0x5FDE26`–`0x5FDE32`), 0 on the ground.

So an object moved off its building keeps its floor's number only where the building at its new place has that floor, and else comes onto the ground there.

For the local player's hero and the creatures it owns (an object whose id is the local player's, `0x7D84A0`, or a creature whose owner, `+0x1EC`, is), the same steps set the building's state, the word at `+0x0A` of its trigger's record (docs/re/drawing.md, "Buildings: masks and layers"), through `cTrigger::resetState` (`0x416280`, every bit) and `cTrigger::setState` (`0x415F00`):

- an entrance sets 2, unless a closed door lies near: `0x63A160` looks at the 5 × 5 cells around for a door whose trigger's bit 0 is clear;
- an exit sets 1;
- a step between floors sets `1 << n` for the new layer `n`;
- a move onto another building's layer sets the old building's state to 1 and the new one's to `1 << n`.

The data agree (**confirmed** on the sector files): over the world, 973 cells of the ground have the nibble 9, all of them a building's, and 2,545 the nibble 10; the inside layers have 968 and 2,535 at the same places, and 214, 237, 3 and 22 of the nibbles 5 to 8; 827 of the 1,870 layers have an entrance.
Of the stairs (counted 2026-10-19), 20 lead down onto the ground and the rest onto a floor that their building has, 7 of them at the same cell (offsets 0) and the others a few cells off; 438 arrive on a cell of the nibble 0, 9 on a cell the creature may not walk on, 4 on a stair back (5 onto 6, 6 onto 5, 7 onto 8, 8 onto 7), where the flag `0x100` keeps the creature, and 3 on a cell of the nibble 9.
The 9 that land on a cell the creature may not walk on (found again 2026-10-25 by a scan of the converted world): in the three alike buildings of 17,11, 17,14 and 17,15, floor 2's stair up lands on a wall cell of floor 3 and its stair down on a wall cell of floor 1, at (1136, 748), (1134, 750), (1116, 913), (1114, 915), (1108, 989) and (1106, 991); and the stairs down at (2579, 1863) of 40,29, (2530, 2042) of 39,31 and (2505, 2076) of 39,32.
**Seen** 2026-10-25 (#227, check 24) on the two of 17,11: the hero put on the landing's wall cell stood on the walkable cell next to it 0.15 s later, (1135, 747) to (1136, 747) and (1135, 749) to (1136, 750), and in another run (1135, 749) to (1134, 750), the stair's own cell on floor 1, so nobody is stuck there; what moves it is not read (#978).
In the start sector the chapel's door is an entrance, (3237, 2519) and (3238, 2519), and the cells just outside it, (3237, 2520) to (3239, 2520), are exits; its stairs and porch in front of them (rows 2521 to 2523) are ordinary cells of the building, bit 0 without bit 1.
The monastery has two more entrances, (3227, 2516) and (3221, 2523), each with its exits.
In sector 50,40 the house's door (3256, 2578), flags 5, is its entrance and the three cells in front of it, (3255, 2579) to (3257, 2579), its exits.

## The way

The client has two path searches: `cPathAstar`, whose search (the second function of its vtable, `0x421AD0`) returns 0 at once, and `cPathFloodfill`, whose search (`0x421B90`) does the work.
It searches from the start's cell for the target's by the fewest steps: a queue of cells and a 64 × 64 byte grid around the start, in which each reached cell keeps the step it was reached by (1–9, by a table of offsets) and an unwalkable one `0xFF`; a neighbour is taken when it lies in the window, is not reached yet and passes `0x636C10`.
Reaching the target's cell and layer, it walks the steps back to the start and returns the cells of the way; with the queue empty, it returns that there is none.
Not read: the table of steps (filled at run time, nine entries, so perhaps the eight neighbours and a change of layer); how a walker walks its way's cells and what it does with no way are read of the search in use, below ("The way's points and the walk along them", "The search").

Read 2026-10-19 (#154): `cPathFloodfill`'s search has no caller in the code but through its vtable, and a creature ordered somewhere finds its way otherwise.
`0x4F7710`, the order to go to a point (the AI's states and the player's commands call it), finds the way with `0x4FABE0` and keeps the way's points in the creature (`+0x2ED`).
`0x4FABE0` works in a window of 55 × 55 cells about the creature (`0x1B` cells each side); a target further than 25 cells along an axis it first brings nearer along the line, to a leg that `0x4EBCA0` (the rule of `0x636C10`, with the water's exceptions for some creatures) lets it stand on.
  Read 2026-11-04 (#1346, **confirmed** by code): with `d` the integer square root of the cells' squared distance, rounded to the nearest, plus 1, it tests the cells `start + ⌊span · k / d⌋` along each axis for `k` from 27 down to 2, and the first that passes is the leg; where none passes, the cell of `k` 2 is the leg all the same.
  So the leg lies about 26 cells along the line, some 19 along each axis for a diagonal.
  It tests each cell of the line on the target's floor of the building there, else on the ground (`0x6354D0` with the target's floor byte), and the leg keeps the target's floor byte; the straight line and the search then go from the creature on its own layer.
  Probed 2026-10-28 (#1344): the Seraphim's walk of `annehmen2003` from her start on the chapel's floor 1 at 3236,2511 toward 3986,1813 headed for 3255,2493 on the ground, outside the chapel, the leg of `k` 27 (`d` 1,026, the step (+19, −18)).
  Its way led to the chapel's west exit, 3227,2517, where she stood until the queue dropped the walk.
  From open grass the hero ran on past its first leg, about 45 cells in 9 s, as the queue's walk orders it again.
  During a queue's walk the hero's way is searched anew at every tick of the world (`0x4FABE0` traced every 0.1 s, its last argument 1 after the first), as the step steers a walker that moves (docs/re/netscript.md, "The anim mode and the creatures' queues"; why, "Searching again" below).
It tries the straight line first, cell by cell, and else searches the window: `0x4F8AF0`, or `0x4F9410` for a walker of a radius, one of 23 types ("The wide walkers" below; read 2026-11-22 for #3069: by its radius, not by whether it flies); every cell either way passes the test of a step, `0x4F7E10` (below).
Read again 2026-10-25 (#981): the straight line runs from the creature's cell to the target's cell by whole cells, a step along the longer axis each time and one along the shorter where the line's error carries over, so that it does not depend on where in its cell the creature stands; at a diagonal step it tests the two cells beside the corner too.
Each cell it tests with `0x4FAA60`, which takes the cells within a square of a radius about it, `+0x399` of the creature: 0 for most, 1 or 2 for 23 types by their id, set at each call before the line ("The wide walkers" below).
The line counts as clear at the target's cell, or, longer than 5 cells, once two thirds of it are clear.
It tests its cells on the walker's own floor byte and layer (`0x4FAA60` with `+0x24` at `0x4FB0DA`, `0x4EBCA0` with `+0x2C` at `0x4FB0F4`) and asks nothing of the target's floor, so that a line clear on the walker's floor is its way to a target of another floor; a target in the walker's own cell, of whatever floor, is answered with the two points at once (`0x4FABE0`'s 2).
Seen 2026-10-25 with #448's driver: on open grass about (3183, 2503) the hero sent 7 cells east and 2 south ran along the line, through (3181, 2500), (3182, 2501) to (3185, 2501), (3186, 2502), not along a way's diagonals; by the barrel of (5938, 404) it walked its way's cells.

### The search (`0x4F8AF0`)

Read 2026-11-04 (#1346, **confirmed** by code; its ways on the world's files by a scratch model of `0x4FABE0`, `0x4F8560`, `0x4F8AF0` and `0x4F9F20` over the cells alone):

- **Floor numbers, not layers.**
  The grid is the window's 55 × 55 cells times 8 floor numbers (`0xABA8F8`, each a value and a link of 16 bits).
  A cell at the floor number `f` is tested by the test of a step (`0x4F7E10`) on `0x6354D0(cell, f)`: the ground for 0, else the floor `f` of the building there, and the ground where there is none or it has fewer floors.
  So the floor number 1 is a building's floor 1 within its walls and the ground about it, a walk passing between them wherever their walkable cells meet.
- **Changes of floor** (`0x4F87C0`) are taken only where the walker's floor byte differs from the target's (`0x4F8E48`); otherwise the entrances, the exits and the stairs are cells like the others.
  A change is a teleport static with its trigger open (`0x6356E0`; none in the data, "Changing layers"), a stair (the ground's nibble 5 up a floor, 6 down, 7 up two, 8 down two, with the cell's offsets), an entrance (9) from the floor 0 to 1 alone and an exit (10) from 1 to 0 alone.
  It is closed (marked 2) where it leads to the floor it leaves, to the walker's starting floor, away from the target's floor, or to a cell reached before.
- **The order.**
  Four neighbours, the sides alone (the first four offsets of `0x890F70`, bound `0x4F9300`), each of a cost by the node's longer axis toward the target (`0x890FD0`): 1 toward it, 3 across, 6 away.
  The costs are delays in generations of two lists taken in turn, of at most 1,024 entries each: an entry beyond them fails the search, one waiting is dropped.
  The first step onto the goal ends it, or onto a cell within one of the goal on its floor where `0xAD3BA5` is set ("The way's goal" below).
- **The way back** (`0x4F9F20`) follows from the end the side neighbour of the greatest rise of the value, through the links, and makes an L-turn a diagonal where its corner was reached; it answers 1 for a way of more than one step.
- **With no way** (`0x4FB44A`), a straight line from the walker's cell toward the target as it was passed in (for a queue's walk the far target, not the leg), up to 15 cells while `0x4FAA60` lets them pass on the walker's floor, and a search to the last cell that passed (the walker's own where the first fails) become the way; else there is none.
  Read again 2026-11-10 (#2481, **confirmed** by code): the line steps as the straight way's (`0x4FCC80`, below), ends at the target, and counts its steps, the 15th ending it untested, so that it tests 14 cells at the most; each on the walker's floor byte `+0x24` (`0x4FB63E`).
  Read again 2026-11-22 (#3069, **confirmed** by code): each of its cells is tested alone, at the radius 0 (`0x4FB64B`), and the search to the last that passed is `0x4F8AF0` (`0x4FB698`), for a walker of a radius too ("The wide walkers" below).
  A way found to the last cell that passed writes that cell's centre back into the place the search was given, and, for a walker in the action 1 whose AI's state is not 4, into the action's target `+0x158`, `+0x15C` (`0x4FB710` to `0x4FB741`): the walk then ends there, short of where it was sent.
  So the start's novice, sent from outside the chapel to its benches on the ground (`NPC_Goto` to (3237, 2514) of the floor 0, docs/re/netscript.md), finds no way to the chapel's mass, walks her line over the porch to the door's entrance, the last cell of the ground there that passes, and stands inside the door, as the original shows her.

### The wide walkers (`+0x399`, `0x4F9410`)

Read 2026-11-22 (#3069, **confirmed** by code unless marked; the uses of `+0x399` found by a scan of the executable for its displacement: three stores and four reads, all in `0x4FABE0`):

- **The radius.**
  `0x4FABE0` sets the walker's byte `+0x399` at every call, after the leg and before its straight line (`0x4FAF13`–`0x4FAF3C`), by a switch on the walker's type `+0x10` (the byte table `0x4FB780` over the types 35 to 103, the jumps `0x4FB774`): 1 for 14 types, 2 for 9, 0 for every other.
  Nothing else writes it, and nothing outside `0x4FABE0` reads it.
- **The types.**
  Of the radius 1: the flight lizards 35, 57 to 59 and 96 to 98, the ogres 39, 40 and 77 (`TYPE_NPC_GLUBBA`), the trolls 49 and 51, the flight demon 54, and 56 (`TYPE_NPC_TATZELANNOY`).
  Of the radius 2: the dragons 52, 74, 88 and 100 to 103, the big demon 53 and the giant spider 55.
  They are not the types that `Creature.pak` flags big (`+6` bit `0x02`, "The creatures in the way" below): of those 58, 42 take no radius, the minotaurs 41 to 43, the second big demon 94 and every one above 103 among them, and the seven flight lizards take one without the flag (counted on `tables/creatures.ron`).
- **The square** (`0x4FAA60`: a cell, its place in the search's grid, a floor number and a radius).
  Each cell within the radius of the cell along both axes that the grid has not marked yet, and that is no change of floor at that floor number (`0x4F87C0`), takes the test of a step (`0x4F7E10`) and its mark, 1 passable or 2 closed; the answer is 0 where a cell tested so failed.
  A cell marked before fails nothing, closed or not, and a change of floor stays unmarked.
- **The straight line** of `0x4FABE0` asks the square of the walker's radius about each cell of the line, and about the two cells beside a diagonal step (`0x4FB038`, `0x4FB079`, `0x4FB0DA`): a walker of the radius 1 goes straight only along a lane three cells wide, one of the radius 2 five.
- **The marks before the search.**
  A line that failed while its count of steps was below four (the first step and a diagonal one count two) is walked on from where it failed until the count is four, four cells at the most, the three by three cells about each marked by the single cell's test whatever the walker's radius (`0x4FB20A`–`0x4FB280`); then the five by five cells about the walker's own cell are marked so (`0x4FB2CC`).
  For a walker of the radius 0 they are the marks its search would make; for a wide one they stand in the grid as its search finds them.
- **The search** is chosen by the radius (`0x4FB2D1`): `0x4F9410` with the radius for a walker of 1 or 2 (`0x4FB2EC`, its one call), and `0x4F8AF0`, which reads no radius, for the others (`0x4FB3A1`).
  `0x4F9410` is `0x4F8AF0` above, with its grid, its floor numbers, its four neighbours, costs and lists, its goal (`0x4F8560`) and its way back (`0x4F9F20`), but that a cell not marked yet is passable only where the test of a step lets the walker into it and into each cell within the radius that lies off both its row and its column (`0x4F977C`–`0x4F983A`, a cell of either offset 0 passed over at `0x4F97D5`): the four corner neighbours for the radius 1, sixteen cells of the five by five for 2.
  The cells of its row and its column are not tested (**hypothesis**: the test was meant to pass over the cell itself), so a lone closed cell straight beside a cell does not close it to a wide walker, while a wall running beside it does, by its corners; a gap in a wall a cell thick must be three cells wide for the radius 1, and five for 2, to be passed over cells not marked before.
  It differs in two things more: it does not close a change of floor that leads away from the target's floor; and for a walker with a target (the AI's state 4 or 8 with `+0x104`, or the action 3 or 5 or the AI's state 6 or 11 with `+0x158`) a ground cell whose chain holds a flame of the fire spiral (the type 790, `0x4F8A60`) costs 200, and under the flag `0xAD2510` a zone of the kind 3 (`0xAD2530`, docs/re/arts.md) scales a step's cost as one of the kind 0 does in both searches (the zones' costs not read further).
- **With no way** the line and its search are the narrow ones for every walker ("The search" above), and the walk's own step tests the one cell it comes into (`0x5961F5`).
  So a wide walker with no wide way to its target walks its straight line as far as single cells let it, 14 at the most, and stands there; and within two cells of a narrow place, or with it on the first cells of its line, its search passes it by the marks.

**Seen** 2026-11-22 with the driver of #448 (#3069), every call of the two searches and of `0x4F7710` traced for the creature made.
West of the start's monastery a fence of the nibble 2 runs along the row 2511 from 3201 to 3212, and one open cell, 3213,2511, lies between its end and the monastery's mass at 3214,2511; the hero stood south of it at 3208,2515 or 3208,2514, each creature was made hostile north of it at 3208,2507.

- An orc warrior 38 searched ten times with `0x4F8AF0` and never with `0x4F9410`, took up its fight across the fence within 0.2 s, stood in the gap after 1.5 s and struck the hero after 2.4 s; a minotaur 41, big by its record's flag and of no radius, did the same.
- A troll 49 searched each time with `0x4F9410` at the radius 1, which answered 0 toward the hero; the line's search `0x4F8AF0` answered 1 while it walked its line to the fence, the order answering −1, and 0 from 3208,2510 on, the order 0.
  It stayed by the fence, between 3205 and 3210 on the rows 2509 and 2510, through runs of 16, 14 and 40 s, and in a fourth run, not traced, stood inside at 3210,2513 some 9 s after it was made (**hypothesis**: one of its steps along the fence brought it within two cells of the gap).
- A troll made at 3213,2508, the gap on its line to the hero at 3213,2514: `0x4F9410` answered 1 at each of its five searches, and it walked through the gap in 1.8 s and struck.
- A giant spider 55 made at 3208,2506 searched with `0x4F9410` at the radius 2, answered 0, walked its line to the fence at 3208,2510 and stayed.

### The way's reach and its sectors

**Confirmed** by code unless marked.

- **Any sector's cells.**
  The way reads every cell through the world's two lookups, `0x634AF0` for the ground and `0x634C50` for a layer, which take the sector from the cache (`0x634340`), reading its cells from the sector file where they are not in memory ("Positions and layers" above; docs/02 §5.1).
  So do the leg's test (`0x4FABE0`, by `0x6354D0` and `0x4EBCA0`), the squares of the line and of the marks (`0x4FAA60`), the searches (`0x4F8AF0`, `0x4F9410`) with their goal (`0x4F8560`) and their changes of floor (`0x4F87C0`), and `0x636C10`.
  So do the test of a step (`0x4F7E10`: its ground cell by `0x634AF0`, the cell's own test `0x4EBCA0`, the chains of a building's floors by `0x634C50`) and the walk's tests of its steps (`0x4F7CE0`, `0x4F7DD0`).
- None of them asks a sector's bit `0x800` or `0x10000`: a way is searched into and through the cells of an idle sector as of an active one, and of a sector never read before alike.
  **Seen** (docs/re/evidence/movement.md, "A scripted walk into an idle sector"): two walkers' ways led them onto the first cells of an idle sector beyond the 3 × 3, where they stopped ("The active sectors" above).
- A cell is missing only where no sector stands, the world's table of 128 × 128 numbers holding 0 there or the position lying outside it (`0x634AF0` and `0x634C50` answering 0), and on a layer whose grid lacks the cell; such a cell passes no test of a step.
- `0x4FABE0` answers 0, no way, where the walker's cell or the target's lies outside 0 to 6,400 along either axis (`0x1900`), the cells of the world's 100 × 100 sectors (docs/02 §5.1).
- **What a search reaches.**
  A target farther than 25 cells along an axis is brought to a leg within 26 cells of the walker along each axis ("The way" above).
  The window is 55 × 55 cells, 27 on each side of the walker's cell (`0x1B`), and the searches take no neighbour outside it (`0x4F8AF0`, the bound 55); the goal's eight neighbours lie within it, and so do the marks of the five by five cells about the walker and of the three by three about the line's cells.
  A wide walker's squares about the line's cells reach their radius past them, two cells at the most ("The wide walkers" above); the line with no way tests 14 cells at the most toward the target as it was passed ("The search" above).
- So a search reads the cells within 27 cells of the walker along each axis, 28 for a wide walker's squares: those of two sectors along each axis at the most, the walker's and the next toward its target, and the floors of the buildings in them.
- **A sector freed and brought back.**
  The cache frees no sector of the 3 × 3 (docs/02 §5.1), and one that it reads anew from its file has its objects linked into its cells' chains anew and its cells' flags of the scripts set anew (`0x637790` → `0x637AF0`).
  Each object in the world whose `+0x18` names the sector is taken out of its chain (`0x5FC8B0`) and put at its own place (`0x5FCCB0`); `0x493440` sets the bit 2 of the cells that the runs of `TriggerPatch` named in the sector ("The objects in the way" below) and the bit `0x80` of those of the scripts' list at `+0x370` (not read).
  So a sector freed under a walker loses nothing that the tests of its cells read.
- A sector whose `Init` has not run holds none of what that `Init` makes, its objects and the trigger cells that its `TriggerPatch`es close (docs/re/spawning.md, "The sectors' functions"), so that a search reads its cells as the sector file has them (**hypothesis**: no other record patches them first).

### The way's points and the walk along them

Read 2026-11-04 (#1346, **confirmed** by code):

- `0x4F7710` clears the creature's way (`+0x2ED` to `+0x399`, but `+0x379` to `+0x385`) and sets its speed by its gait (`0x4F75F0`): only a search changes the speed.
- A straight way (the answer 2) has two points, the walker's place and the target; a searched one (1, 3 and 4) the walker's place, then the way's cells from the start's neighbour on, each its cell's centre, a diagonal step's moved by (±14, ±14) (the table `0x9556E0`), and a cell that is the target's its exact point.
  It keeps at most 13 points (`0x4F7A47`): the walker and 12 cells.
- `0x4FABE0`, a way found, writes the centre of the cell it searched for (the target's or the leg) back into the place it was given and, while the walker's action is 1 and its AI's state not 4, into the action's target `+0x158`, `+0x15C` (`0x4FB3B0` to `0x4FB423`; `0x4FB32A` after `0x4F9410`); `0x4F7710` answers 1 where the place came back as it was, −1 where it moved, 0 for no way.
- The walk (`0x5941A0`, `0x59532F` to `0x595795`) spends each frame's distance (the speed `+0x375` in 16.16, times the frame's time held to 0.3 s, the remainder kept at `+0x379`) along the segments from the point `+0x36D`: a segment walked whole moves the index on, the last point puts the walker on it, and a segment walked in part takes the walker's place as its point.

### The walk's step into a closed cell (`0x5941A0`)

Read 2026-11-24 for #3648 (`0x5960BB` to `0x5964B0` and `0x593CE0`; **confirmed** by code, and **seen** where marked).
Its new place found, the walk tests the cells of the frame's step before the walker takes it; neither a distance nor a time ends a walk here, only a cell that the walker may not enter.

- **A step along one axis** (its cell and the new one apart by one cell along an axis at most, the other the same): `0x593CE0` alone tests the new place's cell by the walker's test of a step on its own layer (`0x4F7CE0`, through `0x4F7E10`, "The objects in the way" below), which only a cell other than the walker's own must pass.
- **A longer or a diagonal step** (apart by more than one cell, or by one along both axes): the cells of the line from the walker's cell to the new one, a cell at a time as the straight line steps, each by the test of a step on the ground or on the floor of the walker's floor byte (`0x4F7DD0`, at `0x5961F5`); a cell of a teleport or a change of floor (the nibbles 3 and 5 to 10) ends the step at its centre (`0x596340`).
  Where a cell fails, the new place becomes the corner of the last cell that passed, its numbers times a cell's side, truncated (`0x596322` to `0x596378`), and `0x593CE0` tests that place as above.
  Truncated so, the corner's place lies in the cell before that one along both axes, at (x − 1, y − 1), but where a product is whole.
- **A refusal** (`0x593CE0` answering 0, `0x596394`): the walker keeps its place, and an NPC of an id above 16 that is not the local player's follower, unless its clip in play is its standing slot already (`+0x64` against `0x5467A0(0)`), plays its standing slot and is stopped (`0x54E6D0(1, 1)` at `0x5964AB`, which returns to `0x5964B0`): the action 0, the AI's state 0, its walk at an end.
  The hero, a follower of the local player and an NPC in its standing slot keep their place and their walk.
  **Seen** 2026-10-25 (#227, check 1): quest 1's novice stopped at the hero put in her way and stood there.
- **The first step after a placement** (`0x593D8A`–`0x593F86`): a walker whose flag `+0x14` `0x40000000` is set, its step past the test of a closed cell (`0x4F7CE0`), has the flag cleared (`0x593DA9`), and that step is refused (`0x593CE0` answering 0) and the walker stopped (`0x54E6D0(1, 0)`), the hero too:
  - where the step's cell (`0x634C50`) has the low nibble of `+0x1F` 1, 3 or 5 to 8 (`0x593DC9`): a building's mass or a wall (1), a teleport (3), the stairs (5 to 8; docs/02 §5.2), whatever the walker;
  - where the walker is the local hero, or a horse (`0x4266F0`) whose rider (`+0x1EC`) he is, and the step's cell has a base trigger (`0x6230C0`, in the walker's sector before the step, `+0x18`, on its layer `+0x24`) whose name is a key of the map of the triggers' functions (`0xAB44AC`, case aside: its root at `0x593EDC`, else `0x4C5DB0`; docs/re/netscript.md, "Base triggers").
  The trigger's test asks for the key alone: it runs nothing, asks no function whether it would run (its quest set up, `0x46BA90`), and looks for neither fallback, `OMO-1<name>` or `OMO`, that the trigger's run takes for a name without a key.
  The flag marks a placement that was no step; these alone set it (**confirmed** by a byte scan of `Sacred.exe` for the `or`s of the bit and their stores to `+0x14`):
  - the engine's teleport `sdk_ENGINE_TP` (`0x54D9D0`), after its put (`0x54DE34`);
  - the scripts' `Teleport` (`0x492267`), and `CreateNPC` as it makes its creature (`0x48319E`);
  - the object manager's put (`0x5FCCB0`) onto a cell that takes the walker into another building or layer: the low nibble 3 (`0x5FD99F`), the stairs 5 to 8 (`0x5FDDE6`), 9 into a building other than the one it stands in (`0x5FD2DA`, `0x5FD4C1`), 10 out of the one it stands in (`0x5FD617`).
  The teleport spell's arrival (1, the event 8 that its departure 774 sends its caster; docs/re/effects.md, "The teleport") writes no flag of its own, and sets it only through those puts.
  Its handler (`0x52F26D`), where the event's place is not the creature's own, takes the creature out of the world (`0x5FC8B0`) and puts it at that place and floor by `0x5FCCB0`, a second time where the first fails, and by `sdk_ENGINE_TP` at its cell only where both fail (`0x52F338`).
  So an arrival on a cell of none of the put's nibbles leaves the flag as it was, for the hero and a creature alike: the handler asks nothing of the local hero, and a creature's teleport, by its own spell or a script's `Attack` of `ECS_TELEPORT`, comes of the same executor (`0x522742`) and its 774.
  A creature of `+0x14` bit 2 whose slot 18 (`+0x1EC`) holds a horse (`0x4266F0`) or the type 1879 hands the event to it instead (`0x52F206`–`0x52F265`), which that handler puts so.
  The other places that are no step write no flag of their own either, and set it only through those puts or through `sdk_ENGINE_TP` (**confirmed** by code):
  - the Daemon's form ending off the ground (the effect 50's taker, docs/re/arts.md, "The effects"): she is taken out of the world (`0x5FC8B0` at `0x58830A`) and put on the centre of the cell chosen (`0x5FCCB0` at `0x588365`);
  - the Vampiress's dash (1028, 1029; docs/re/arts.md, "The Vampiress's"): she is put on her line's point at every 30th step (`0x5FCCB0` at `0x50F7ED`) and at its end (`0x50F967`), so that a put along the line onto a cell of those nibbles leaves the flag to her first step after the landing;
  - a load: each object's record brings back its `+0x14` as it was saved, the flag among it (`0x449AA0`; docs/re/saves.md, "A creature's record"), and the load puts each object that stood in the world on its place again by `0x5FCCB0` (`0x60306F` in `0x602D10`);
  - the hero's rise at its home after its death: `sdk_ENGINE_TP` (`0x5413ED`; docs/re/fight.md, "The bodies' end"), which sets it;
  - no command of the console puts the hero anywhere (docs/re/objects.md, "The console's cheats").
  The changeling's change back (the effect 20's case of the effects' taker, `0x587F71`–`0x5880C6`) places nothing, and so sets no flag: the animal is the creature's own object at its own place (docs/re/arts.md, "The changed creature").
  It makes the object 845 at the creature's place, makes its model anew (its virtual `+0x28`, `0x5559E0` with 0, which puts nothing), gives back its type (`+0x10`) and its flags word (`+0x1F4`) from the effect's values, and stops it (`0x54E6D0(1, 0)`).
  A step refused by the test of a closed cell above leaves the flag to the next step.
  The other caller of the test (`0x595F92`, a motion steered by `+0x389` and `+0x38D`, not read further) tries a refused step again in the same frame, a value at its `[ESP+0x14]` raised by 1.2 times each try until it reaches 6.28 (`0x595F9B`–`0x595FBE`), the flag already cleared at the second try.
- So an NPC that steps into a closed cell along one axis stops there, and one at a diagonal step toward the lower x and y too, its corner's cell being the closed cell itself; at a diagonal step another way, or at a step of more than one cell, the corner's cell is the one before the last that passed along both axes, often its own or another it may enter, and it is put at that corner at each frame, held there with its walk going on, until its way is searched again ("Searching again" below) or another order comes.
  A frame's step at the run's 292 a second is some 5 units at 60 frames a second, so that a diagonal step is one that crosses a cell's corner, and a step of more than one cell comes of a long frame, as under the probes below, some 4 frames a second.
  The cells that refuse it are those of the test of a step: a closed cell of the ground or of a trigger, a chest's for an NPC, a creature that stops it.
- What takes a walk into a closed cell was not read for the runs below; a straight way that counts as clear once two thirds of a line longer than 5 cells are clear ("The straight way" below) would do it (**hypothesis**).

**Seen** 2026-11-24 (the driver of #448; the guards of the garrison of 52,39 running from a goblin, docs/re/ai.md, "Foes among the creatures"; probes at `0x596322` with the failed cell and the last that passed, at `0x593D83` with the new cell and the walker's, and at `0x5964A5`):

- a guard 257 at 3356,2495 heading for 3355,2494, a cell of the forest's mass, failed at the line's first cell, was put at its own cell's corner, whose cell is 3355,2494, and was stopped; so again at 3344,2487 toward 3343,2486, and a guard 295 at 3366,2505 toward 3365,2504, a road's mass;
- a creature 259 stepping along one axis from 3414,2521 onto 3414,2520, and later from 3414,2520 onto 3415,2520, a wall's cell, was refused by `0x593CE0` alone and stopped, each time;
- the guard 295 at 3361,2500, its line toward 3363,2501 (a mass) failing past 3362,2501, was put at that cell's corner, in its own cell, seven times in 1.4 s, held and not stopped, until a blow sent it off elsewhere;
- in some 8 minutes of the fight, 82 stops so of the creatures there, 44 of them within 2.4 s of a run off's order, after 0 to 11 of its 12 to 14 cells; on open ground the runs went their whole length.

### Searching again (`0x4F4770`)

Read 2026-11-04 (#1346, **confirmed** by code), the moving action's sub-states (`+0x152`): 0 an order, 1 moving, 2 the end (then the action 2), 3 a run along the points with no search.

- **The order** sets the gait (the hero's by Shift, a follower's its master's, a 0 made a walk, a run for a hero), ends where the walker stands on its target, clears `+0x175` (`0x4F536A`), notes the frame (`+0x385`, the counter `0xCD7A50`) and searches (`0x4F7710` at `0x4F5399`, its last argument 0), or takes the straight mode where `+0x164` is 1.
  A way found keeps its target (`+0x391`, `+0x395`, the action's target as the search left it) and sets `+0x175` to `0x7B` for a way of three points or more, else 0 (`0x4F543C`); with none, the sub-state 2, and in the AI's states 2 and 4 one try more at the target moved by `rand() % 101 − 50` along each axis (the flag `+0x124`), then the action 0 at once (`0x4F562E`).
- **Moving**, it ends where the walker stands on the action's target, within its distance to stop (`+0x174`, in the AI's states 1, 4, 10 and 12), or, a follower, within 170 of its master (a player's follower beyond 1,500 is put near its master, `0x4EBF20`).
  Read again 2026-12-04 for #4138 (**confirmed** by code, `0x4F597A`–`0x4F5E62`, and **seen**, docs/re/fight.md, "Where a creature that comes on stops"): the distance to stop is `+0x176`, and the mode byte `+0x174` chooses whether it is tested.
  - A mode or a distance of 0 skips every test of this list (`0x4F599C`–`0x4F59B6`).
  - In the AI's states 1 and 12 the walker's distance to its point is tested against `+0x176`, whatever its mode not 0.
  - In the state 4 only two modes are: 1, within `+0x176` of its point (the places of the melee's sub-state 5, the step's counters' walk), and `0x97`, within `+0x176` of the creature `+0x17E` (`0x5370B0`).
    The come-on's mode 15 and the step back's mode 0 are not tested here: the walk's own stop (below) ends the mode 15, the melee's own test at each tick the mode 0 (docs/re/fight.md, "Melee: the AI's state 4").
  - The state 10 takes `+0x174` too (its test not read further); besides these come the follower's 170 and, in any AI's state, the test of the creature that the walker's link `+0x570` names (`0x4F5CFF`–`0x4F5E62`).
    Where that creature rides (`+0x14` bit 2), the walk ends nearer than `+0x176` to its point, and stops that creature (`0x54E6D0(1, 0)`) unless its AI's state is 1, 4, 8 or 12.
    Else the walk ends nearer than `+0x176` to that creature, on its point's floor, unless the walker's AI's sub-state (`+0xFE`) is 2 or 3.
- **The walk's own stop** (`0x5941A0`, `0x5987E8`–`0x5989C1`; **confirmed** by code): at each update of the walk that passes the block of its steps' sounds (`0x598264`–`0x5987E8`), with the action 1 in its sub-state 1, the stop mode `+0x174` above 0 and the stop distance `+0x176` above 0, the walk takes a distance.
  - It is `0x5370B0`'s to the creature `+0x17E` for the mode 15, else in the AI's state 10 to the creature `+0x100`, else `0x4B2350`'s to its point `+0x158`, `+0x15C`.
  - Walking forward it ends nearer than `+0x176`, walking backwards (`+0x200` bit `0x800`) farther than it: the action's sub-state 2 and its way's index at its last point (`0x5988FD`, `0x598915`).
  - It ends so in the AI's states 1, 4, 10 and 12; in another state but 8, only a creature of `+0x1F4` bit `0x4` or `0x100` within 170 of its master `+0x251` (`0x5370B0`) and on its point's floor (`+0x160` its `+0x24`), `+0x164` 0.
  - So the melee's come-on (the mode 15, `R`, its target) ends nearer than `R` to the target, and its walk backwards to a mirrored place beyond `R` (docs/re/fight.md, "Stepping off its target").
  Else, outside the straight mode, it searches again (`0x4F7710` at `0x4F6426`, its last argument 1 where `+0x175` is `0x7B`; the tests `0x4F5EF3` to `0x4F5FF7`) when:
  1. the action's target is not the one kept (`+0x158` against `+0x391`, `+0x15C` against `+0x395`);
  2. the walker is at its way's end short of the target (`+0x36D` above 1 and `+0x371 − +0x36D` below 2);
  3. as many frames have passed since `+0x385` as the smoothed frame rate (`0x6413E0`'s object, `0x641520`) times 0.5 for a player (an id up to 16) or a player's follower, times 2.5 for the others: every half second, every two and a half;
  4. the walker is past its way's first point after its own place, on the segment from the point 1 (`+0x36D` 1), and that point lies within 100 of the place it searched from, the point 0 (`0x4F5F6A` to `0x4F5FF1`), so that it searches again at the first tick past the first cell of its way.
     Read again 2026-11-06 (#2175, **confirmed** by code): the walk spends its distance along the segment from the point `+0x36D` to the next (`0x5954C6`), so the index 1 is the segment after the first point, and the test measures the segment walked already.

  The straight mode draws its line again at every tick (`0x4F67E2`); a way found again is kept as at the order (`0x4F67D0`).
  Read 2026-11-06 (#2175, **confirmed** by code): the straight mode's line is `0x4FB7E0` (`0x4F6922`), which takes the cursor's point as the target where the walker is the local player's, and makes no search.
  It steps from the walker toward the target a world unit at a time, testing each new cell it comes into (`0x4F7CE0`); where one fails, it takes one of the two cells beside the step instead, the side ones whose direction from the walker's cell leads on toward the target (their cosines with the line above 0, else above 0.3, else above −0.6), passing over the cells kept at `+0x17C` and `+0x184` (**hypothesis**: the last it stood on), and ends its line there, or stops short where neither is open.
  It ends at the target or at as many units as the walker's speed (`+0x375`), and the action makes its way the two points, the walker's place and the line's end (`0x4F69A5` to `0x4F69DA`): so a walker in the straight mode steps round a closed cell onto one beside its line, a tick at a time, without a search.
  A search that fails sets `+0x175` to 0 (`0x4F6439`) and ends the walk of a creature, while a hero takes the straight mode, which ends unless `0x655920` holds (**hypothesis**: the left button held).
- **The last argument** of `0x4FABE0`, not 0, fails its straight line at the first step, so that the window is searched at once, as the flag `0xAD2510` does (set for the players' foes near the areas of `0xAD2530`, not read); the searches themselves always take 1.
  So a way once searched is searched again, never taken straight.
- **Without a queue** nothing sets the far target again, so a walk toward a target beyond the window ends at its first leg (**confirmed** by code, not seen); a queue's walk sets it at each tick (docs/re/netscript.md, "The anim mode and the creatures' queues"), so that the first test above fires at every tick and the leg moves on with the walker, never reached: the searches at every tick of #1344.
- `0x4F7710` gives no way, at an order, to a creature of an id above 16 that is neither the local player's follower nor owned and whose own cell fails `0x4EBCA0`; stops one of `+0x1F4 & 0x408` (the townsfolk's modes 8 and `0x400`) sent beyond 1,300, no player's follower, with no way (`0x54E6D0(1, 0)`); and gives the two points to one already in the target's cell on its floor.

**Seen** 2026-11-06 with the driver of #448 (#2014), each call of `0x4F7710` traced with its walker and its caller, the order's (returning to `0x4F539E`) or the search again's (`0x4F642B`):

- A click on open ground whose line is clear makes no search at all: the hero sent 18 cells east from 3252,2508 ran straight, neither call reached (the straight mode, which draws its line again at every tick).
- Sent from 5934,404 to 5946,404 across the barrel of 5938,404, the hero searched at the order and again at 0.32, 0.65, 0.87, 1.22, 1.32, 1.63 and 1.95 s, about once a cell of its run (0.1 to 0.35 s apart, at the ticks of the world), not every half second: the test of its first point (the fourth above) fires as soon as the walker has passed the place it searched from.
- The monsters about it (the types 274 to 278 of 92,6) searched again 0.42 to 0.65 s apart while they walked, about once a cell at their pace, and seconds apart between their walks, not every two and a half seconds.
- The hero's way round the barrel: 5935,404, 5936,405 along the row 405 to 5942,405, then 5943,404 to 5944,403.
- Not seen: the first leg's stop of a walk with no queue beyond 25 cells, which no click of the original's 1,024 × 768 at the zoom 2 reaches (21 cells along an axis at the most).

### The walk backwards

Read 2026-11-28 for #3943 (**confirmed** by code, and **seen** where marked): a walker whose `+0x200` holds the bit `0x800` walks backwards.

- The moving action's order turns it to face away from its way (`0x4F546C`: the vector from the way's point `+0x2F5`, `+0x2F9` to the walker, the reverse of any other walk's, through `0x44DD90`), and so does the walk along the way at each frame (`0x5941A0`, the direction to its next point negated at `0x5958DE`–`0x5958F4` before its facing is taken from it).
- At each frame of that walk its clip's start and end (Granny's parameters 0 and 1) are moved later by the last two frames' times (the doubles `0xCD7A68` and `0xCD7A70` that the frame's timer `0x641520` keeps), and taken back by the clip's span while the start lies after Granny's clock (`0x59579D`–`0x5958DC`): Granny's clock runs one frame's time, so the clip runs backwards at its own rate while the walker steps on along its way.
- The gait is the order's, as for any walk ("Searching again" above).
- The order of a combat art sets the bit for its step back from a target too near (docs/re/arts.md, "The order's distance"), and an archer's back-off in one case of two (docs/re/fight.md, "At range: the AI's state 8"); the walks to a target clear it.
- **Seen** 2026-11-28 (the driver of #448, the Gladiator's steps back of docs/re/arts.md, "The order's distance", probed at `0x5957AC` and `0x5958AF`): at each frame he faced the negated direction of his way, walking toward `(0.11, 0.99)` and facing `(−0.11, −0.99)`, at his run's slot 41, and his clip's start lay 0.033 s later at each frame of 16.7 ms.

### The chapel's west exit

Why the Seraphim's `annehmen2003` stood at the chapel's west exit (#1344; read 2026-11-04 for #1346: each step **confirmed** by code, the ways by the scratch model on the world's files, the outcome seen):

- The record names the floor 0, which its reader makes the hero's floor byte as it runs, 1 in the chapel (docs/re/netscript.md, "The anim mode and the creatures' queues"); so the walker's and the target's floors are the same, and the search takes no change of floor: the entrances and exits are cells like the others.
- On the monastery's floor 1 (the building 758529, its walls from 3213,2502 to 3246,2531) the south door's exits 3237 to 3239,2520 lead nowhere: the floor 1's cells below them (3236 to 3239,2521) and beside them (3236,2520 and 3240,2520) are closed, the porch's cells from 3240,2521 on reached from the ground alone.
  The only way out at the floor number 1 is west: from the hall by 3229,2512 and 3227,2513 to 2515, over the entrance 3227,2516 and the exit 3227,2517 into the corridor (3222 to 3233 at 2517 and 2518) and the west wing (3222 to 3225 at 2519 to 2526), and out to the courtyard's ground between 3225,2525 and 3226,2525; the model found it, 94 cells.
- On the exit 3227,2517 the hero is put on the ground (`0x5FCCB0`, the nibble 10), its floor byte 0; at the next tick the floors differ, the search may end only at the floor number 1, which it reaches only through an entrance onto the monastery's floor 1, from which every way out crosses an exit, closed as it leads back to the starting floor 0: the window is searched out (the model), and the line of the fallback toward 3986,1813 meets the wall 3228,2516.
- The hero, with no way, takes the straight mode and stops on the exit; the queue orders it again at each tick, each search failing at once, and drops the walk some 11 orders later (5 orders, its count started anew as the hero had moved, then 6 more where it stands; docs/re/netscript.md, "The anim mode and the creatures' queues"), then teleports it.
- So it is the original's rules that strand it (the floor 0 taken as the walker's floor, with the search's floor numbers), not its data; a click on the ground outside, of the floor 0, takes the changes and leaves by the south door (**seen** 2026-11-06: a click at 3250,2508 from the hero's start in the chapel).
- **Seen** 2026-11-04 with the driver of #448 (a trace of `0x4F7710` and a probe at `0x4F5EFF`, `script annehmen2003` at the Seraphim's start): at every tick the action's target `+0x158`, `+0x15C` was the far target 213938,97322 and the kept one `+0x391`, `+0x395` the leg, 174708,133815 at first (3255,2493) and moving on with her, each search answering −1, its last argument 1 after the first; on the exit her floor byte `+0x24` turned from 1 to 0 and the search answered 0; then 21 searches of the last argument 0 failed, two an order (the order's and its try at ±50), and the teleport put her at 3432,5455.

### The way's goal (`0x4F8560`)

Read 2026-11-01 (#1731, **confirmed** by code): both searches (`0x4F8AF0` at `0x4F8BCC`, `0x4F9410` at `0x4F9532`) first ask `0x4F8560` for the cell they end at, which marks it in the search's grid (`0xABA8F8`, 1; a neighbour that fails, 2).
- A target cell that the walker's test of a step (`0x4F7E10`, on the target's floor through `0x6354D0`) lets it into is the goal.
- Else it tries the target's eight neighbours in the order of the offsets at `0x890F70`: (0, −1), (1, 0), (0, 1), (−1, 0), then (−1, −1), (1, −1), (1, 1), (−1, 1).
- A neighbour that is the walker's own cell ends it at once with no search, setting the bit `0x40000` of the global `0x182EE3C`: the walker stands beside its target already.
- Each neighbour that the test of a step lets the walker into it marks passable in the grid (1), each other closed (2); of those it lets in, it finds the one nearest the walker's cell (by the integer square root of the squared distance rounded to the nearest whole, each axis's difference above 32,000 making it 32,000, the first of those as near kept, from a bound of 1,000) and marks it passable again, which changes nothing: the target's coordinates, which the search reads, stay the target's.
  With none, the target's own cell is the one marked passable.
- It then sets the byte `0xAD3BA5`, which the search reads: a place it reaches on the target's layer within a cell of the target along each axis ends the search there, taken as the target (`0x4F8AF0`, read 2026-11-03 for #1877, **confirmed** by code).
  So the search ends at the first cell beside the target that its way reaches, not at the neighbour nearest the walker.
- A walker in the action 1 with the sub-state 4 (`+0xFC`, `+0xFE`) searches none either, its target closed (not read further).

So a creature sent to a chest, whose cell is closed, or to a creature that stops its step, goes round what stands between them to the first cell beside it that its way reaches.
Seen 2026-11-03 in the running original (#1877): the Seraphim on the pond's shore at 3221,2536, clicking the book stand at 3221,2544 under the gazebo on its island, goes round the pond, over the bridge, and stands at 3222,2545 beside it; the stand's neighbour 3221,2543, nearest her by the distance, lies on the island's side that the stand cuts off, and a click on that cell's ground runs her a cell into the pond and stops.

Seen 2026-10-22 in the original with its driver (#476): at the merchant's house of 50,40, its door open, the hero clicked onto the floor 1 beside the door from (3258, 2584), below the wall, walks to the exit (3257, 2579) and stops there, while from (3255, 2584) or (3254, 2582), left of the door, it comes onto the entrance (3256, 2578) straight up the grid and goes in.
From that exit the shortest way in is the diagonal onto the entrance past the corner of the wall's cell (3257, 2578) (**hypothesis**: `0x4FABE0` takes such a diagonal, which the walk does not step).

### A closed door on the way

Read and **seen** 2026-11-26 for #3832 with the driver of #448: the Seraphim in the dungeon hall of 58,1 at 3718,93, the door 1383 at 3724,88 (its trigger 4225 on the cells 3723,88 and 3724,88) the one way into the kitchen of the rows 78 to 87; traces of `0x4F7710`, of the line with no way (`0x4FB44A`) and of the door's trigger.

- A closed door's cells pass no test of a step (`0x4EBCA0`, "Which cells may be walked on"), so no way of the hero leads through one: a click on the kitchen's floor at 3720,82 found no way, the line with no way ("The search (`0x4F8AF0`)") passed 3718,92 and 3718,91 and met the wall at 3719,90, and the hero walked those two cells and stood at 3718,91 after 0.7 s, against the wall, the door shut and sent nothing.
- With the door open, the same click's way led through the door's cell 3723,88: by 3718,92 and 3718,91, along the row 91 to 3722,91, then 3723,90 to 3723,85, 3722,84 and 3721,83 to 3720,82, in 2.9 s, searched again at nearly every cell.
- Nothing on the hero's walk opens a door (**confirmed** by code, and **seen**: no door search of the hero in its walks and its clicks on the door).
  The walk (`0x5941A0`) and the moving action (`0x4F4770`) make no object's event; the move's one door search (`0x4F5652`) is made in the AI's state 4 for a walker that the local hero, alive, is hostile to (`0x549000`), which the hero is not to itself (**hypothesis**: not traced); and the search of the melee's sub-state 2 (`0x4E4931`), which the hero's attack reaches, gives the door to the attack's target alone, which the melee drops (docs/re/fight.md, "Doors in the way").
  The hero opens a door only by a click on it, walking to its point first (docs/re/fight.md, "Doors in the way").

### The straight way (`0x4FCC80`)

Read 2026-10-30 (#1413, #1526, **confirmed** by code): the test of a straight way from a creature to a target, which a creature's attack and pursuit (docs/re/fight.md), a hero's opening of a container and its pick-up's reach, the items thrown out of a hero's reach (docs/re/containers.md), the followers' steps aside (docs/re/ai.md), the wolf's summoning and the jumps (docs/re/arts.md) ask.
- It walks the cells of the line from the creature's cell to the target's by whole cells: of the spans `dx` and `dy` along the axes and an error from half the longer, a step along `x` while the error is below `dx`, the error taking `dy`, and a step along `y` with it once the error reaches `dx`, giving `dx` up; else a step along `y` alone, the error giving `dx` up.
- It tests each cell with the creature's test of a cell (`0x4F7DD0`), the first place's own first; a cell that fails is passed where it is the target's, so a target on a closed cell, a container's, is reached.
  The cells are tested at the floor number of the first of its two places, the one the line starts from (read again 2026-11-22 for #3069, **confirmed** by code: the place's fourth word, `0x4FCD67`), which is the asker's own place `+0x18` in all but a few calls, not the target's.
- Where another fails, the next cell of the line must pass, and a way must lead round the closed cell from the cell before it to that one through the closed cell's eight neighbours (the ring of offsets at `0x955874`, clockwise from the one above): one way round, and where a neighbour on that way fails, the other way, failing where that way meets a closed neighbour too; the line then goes on from the cell beyond.
- The way round counts one step of the two, so after one the line walks a cell past the target and tests it too, as above.
- While it runs, the creature's `+0x259` holds the id that the call gives it, the word after its two places, and its word `+0x1F4` takes the bit `0x200000` where the call's last byte is not 0 (`0x4FCCE7`, `0x4FCD0D`); both are given back at each of its ends.

**What the id and the flag set aside** (read 2026-11-22 for #3069, **confirmed** by code in the test of a step `0x4F7E10` and the cell's test `0x4EBCA0`, "The creatures in the way" below):

- The id is a goal's.
  The creature of that id stops no step, and every other creature on the line stops it that would stop the asker's step: for a creature each live one that is not big, no critter and no follower of its own, for a hero those of the flags' bits 0 or 1 alone; so it is with the target's id, an item's, a container's or 0.
  With the asker's own id no creature stops a step (`0x4F823D`–`0x4F824D`): the line is then tested against the cells alone, and for a creature of an id above 16 the objects of the category 4 in them.
- The flag is the flyer's bit (docs/re/ai.md, "The flyers").
  No creature stops the line; a cell of the nibble 2, the water, the fences and the low walls that an arrow flies over, passes where one of its four drawn corner heights (`+0x10`…`+0x13`) is below 2, as 2,585,857 of the ground's 2,642,006 cells of that nibble are (counted on the sector files), and the masses of the nibble 1 do not; and a closed trigger's cell, a container's, a closed door's or gate's, passes for an asker on the ground (its floor byte 0) outside a dungeon's sector (`0x63D180`).
  So with the flag the test is a line of sight or of flight, and without it a walk's line.

**Who asks it** (the same date: its 68 calls, each read at its site for its creature, its two places, the id and the flag):

| Who asks | The id | The flag |
|---|---|---|
| The idle handler's choice of its fight (`0x542B20`, at `0x544138`; docs/re/fight.md, "Who fights: the test of the levels") | the creature weighed's, or its mount's (`+0x1EC`) where that creature rides (`+0x14` bit 2), so the horse's for a ridden horse or a riding target (`0x5440E7`–`0x5440F5`) | 1 |
| The look that wakes (`sdk_WAKE`, at `0x59F6B2`; docs/re/ai.md, "Dormant and awake") | the local player's | 1 |
| The fight at range in its band (`0x4DBFC0`, at `0x4DC89C`) | its own | 1 |
| The melee state standing beyond its band (`0x4E0300`, at `0x4E4887`) | the target's | 0 |
| A strike's chain, to its target and else to those of the target's group `+0x249` (`0x4DB8A0`, at `0x4DB946` and `0x4DBA7C`) | its own | 0 |
| The parry (`0x4E4CF0`, at `0x4E4EC2`) | the target's, or its mount's where it rides, as above (`0x4E4E70`–`0x4E4E7E`) | 0 |
| The fight's specials (`0x4D4E50`, 20 calls) | its own at 16 of them; the target's for the big demon's standing cast (`0x4D5E0B`), the dryad's way back from its point (`0x4D87E8`) and the larva's hiding point (`0x4D9995`); the local player's for the black magician's blink (`0x4D72C3`) | 0, and 1 for the brain-footer's stare alone (`0x4D9D7C`, its own id) |
| The shot's handler, from a place of the shot to a creature (`0x4DCB80`, at `0x4DD2FD` and `0x4DF545`; not read further) | that creature's | 1 |
| A follower's step aside (`0x4EF150`, at `0x4EF613`), the idle action's stroll about its home (`0x54EA30`, at `0x54F261`) and the art's runner's next step (`0x4FE870`, at `0x4FED94`) | its own | 0 |
| The hero's arrival at a stash's event (`0x53A170`, at `0x53BB60`) | its own | 0 |
| The hero's opening of a container (`0x53BEDC`) and its taking up of an item (`0x53C97D`) | the container's, the item's | 0 |
| An item thrown out of the hero's reach (`0x44DFE0`, at `0x44F6C6`), and in a network game from each other player's place where that fails (`0x44F7CC`) | the item's, and the hero's own at the second | 0 |
| A place made at the hero (`0x45FF80`, two calls) | 0 | 0 |
| The order of a weapon art (`0x4FD0F0`): the Dwarf's 1078 to 1080 with a gun (`0x4FD40D`, `0x4FD773`) and the jumps 1003, 1017 and 1032 (`0x4FE587`) | its own | 1 |
| The order of a weapon art: a point it must stand on (`0x4FDCA7`, `0x4FE41A`) | its own | 0 |
| The launch's test (`0x51D840`): 1086 in a dungeon (`0x51DC57`), an art on an enemy (`0x51DD7B`), an art at a point (`0x51DF44`) | its own for 1086, else the order's target's, 0 for a point alone | 1 |
| The executors' first run of an art on an enemy with a distance (the record's `+0x4C` 1, `+0x48` above 0): the way to the action's point (`0x502348`, `0x5059EF`, `0x509B6B` to `0x509C73`, `0x50BF36`, `0x50DFE3`, `0x51317C`, `0x51852B`, `0x51B38A`) | the target's where the order names one, else its own | 0, and 1 for the Dwarf's 1078 to 1080 with a weapon of the class 13 or 14 |
| The executors' jumps, charges and gathering of targets (`0x502530`, `0x505BCC`, `0x50C0D9`, `0x5137DA`, `0x517027`, `0x518859`, `0x51B65D`) | its own | 1 |
| The Vampiress's executor's other three (`0x512AD1`, `0x5138D0`, `0x513A6E`; not read further) | its own | 0 |

So a creature notices its foe, takes up its fight and shoots along a line of sight, over a fence, the water and a closed gate and across the creatures between, and a jump flies so; a chain of strikes, a follower's step and most of the specials ask the ground alone; and the melee's strike from beyond its band, the parry and four of the specials, with another's id, are stopped by a creature on the line, as the hero's reach for a container or an item is by a hostile one.

**Seen** 2026-11-22 with the driver of #448 (#3069), each call of `0x4FCC80` traced with its creature, its two places, the id, the flag, its answer and its caller:

- Fourteen orc warriors 38 about the hero on open grass at 3205,2499, some 20 s: the chain's test (from `0x4DB94B`) passed its own id and the flag 0 in 445 calls and answered 1 in all; the parry's (`0x4E4EC7`) the hero's id and the flag 0 in 42, all 1, of the strikers beside the hero.
  The melee's test (`0x4E488C`) passed the hero's id and the flag 0 in 4 calls and answered 0 in all, on open ground, for two orcs of the second ring: from 3206,2502, from 3208,2498 and from 3205,2502, where the next cell of each line, 3206,2501, 3207,2498 and 3205,2501, held a striking orc of the first ring as the run was paused seconds later.
  The idle handler's (`0x54413D`) passed the hero's id and the flag 1 in 144 calls and answered 1 for every orc but one that the driver had made on a closed cell of the nibble 2 none of whose corners is low (3203,2492), whose own cell failed each time.
- The hero in the fenced garden above at 3208,2515, a thief 304 and then an ice druid 141 made north of the fence at 3208,2504: the idle handler's test answered 1 across the fence's cell 3208,2511 for both; the thief ran round through the gap and struck, and the druid shot from 3210,2510 across the fence (its action 5).
- An ice druid at 3205,2491, the hero at 3205,2499 and a peaceful orc standing between them at 3205,2496: the idle handler's test answered 1 across it.
- The hero's own launch's test (from `0x51DD80`) ran twice a frame for seconds on end with the id of an orc beside the hero and the flag 1 (**hypothesis**: the one under the cursor, for the cursor's glow).
- Not seen: a line with the asker's own id across a creature, and the hero's reach for a container across a hostile one.

## The objects in the way

Read 2026-10-19 (#154).
A cell's `+0x08`, 0 in every file (docs/02 §5.2), is at run time the head of its chain of the world's dynamic objects: the id of the first object, which the object manager resolves (`0x5FE000`), each object's `+0x30` the id of the next.
The object manager links an object into the chain of its cell as it places it (`0x5FDE80`) and out as it removes it (`0x5FC8B0`); the world pass walks the chain to draw a cell's objects (`0x62C306`).

`0x4F7E10` tests whether a creature may step into a cell, on the ground or on a building's floor (by the cells of the floor's grid):

- the cell's own test, `0x4EBCA0`;
- then each object of the cell's chain: an object that is not a creature (the category of its type, `items.pak +0x2E`, other than 2, 3 and `0x20`) stops the step when its category is 4, a `cChest3D` (the chests, the barrels, the vases, the coffins, the cabinets, the book stands and the shrines), and the creature's id (`+0x0C`) is above 16;
- another creature (a `cCreature`) stops it under the conditions below;
- with bit 2 of the global `0x182EE3C` set, a creature of id 16 or below may step anywhere (**hypothesis**: a debug switch; nothing found sets it).

Read again 2026-11-22 for #3069 (**confirmed** by code): the test takes a cell position and a layer, and goes by the ground's cell there.
On a cell that is no building's (its flags' bit 0 clear) it asks the cell's own test on the ground and walks the ground cell's chain.
On a building's cell it asks the cell's own test on the layer given and walks the chains of that cell on every floor of the building in turn (the building's children from `+0x17` on, while a floor's grid holds the cell), not the ground's: a creature on any floor of a building at that cell stops the step by the conditions below.
Before either it refuses the cells of a teleport and of the stairs to a ridden horse, an NPC's horse and a creature of the flags' bits `0xF0` (docs/re/horses.md, "The cells and the buildings").

`0x5941A0`, the creatures' update, tests the cells of a straight line to where the creature heads with the same test (`0x4F7DD0`, at `0x5961F5`), and the way's search tests every cell with it, so a creature goes round a chest, and stops at one that stands in its way.

**The hero's id is 1** (read 2026-10-20, #157): a new single-player game (`0x70D6E0`) and a loaded one (`0x71CC90`) store 1 as the local player's id (`+0x14` of the context that `0x7D84A0` gives), and the object manager hands out no id below 17 to other objects (`0x600AA0` keeps the slots 0 to 16 apart); the ids 1 to 16 are the players'.
So `0x4F7E10` does not stop the hero at a chest; yet the maintainer saw in the game (2026-10-19) that the hero does not pass through a chest or a barrel, and goes round one to a point beyond it.

**The chests' cells** (read 2026-10-20, #211): the cell keeps the hero off, not the object.
Every start script creates one trigger closed, `CreateTrigger "chestTrigger" 28:0 27` (type 48, `0x496520`: tag `0x27` clears bit 0 of the state, `0x26` would set it), and names the cells of each chest before its `CreateObj` in a `TriggerPatch 01:"chestTrigger" 2A:(x, y, floor)` (type 50, `0x496F20`), several for a wide object.
`0x463F50`, for each position of the patch (up to 100), puts the key `((x << 14 | y) << 4) | (floor ≥ 2 ? floor : 0)` in the scripts' tree of trigger cells (`0xAB44C8`, `0x4BF460`) with the trigger's index, keeps the position in the script manager's list (`+0x37C`), and sets bit 2 of the cell's flags (`+0x1E`): of the ground's cell for the floors 0 and 1, of the floor's cell above; `0x493440` sets the flags again as a sector comes in (`0x637AF0`).
The cell's own test `0x4EBCA0`, which `0x4F7E10` makes first for every creature, refuses a cell of that flag whose trigger lacks bit 0 of its state (but to a creature of `+0x1F4` bit `0x200000` on the ground, outside a dungeon).
No script opens `chestTrigger` (it is named only by 310 `CreateTrigger`, 49,241 `TriggerPatch` and 279 `CreateObj` records over the trees; a chest opens by its own trigger), so the chests' cells stay closed to every creature, the hero included.
The `CreateObj`s that name it are of the dwarves' chests 5195, 9 in the Seraphim's tree, whose `0x29` is `chestTrigger` itself: opening one would open it, freeing every container's cell until another closes it (**hypothesis**, docs/re/containers.md, "The triggers and the locks").
In the Seraphim's tree, 1,843 of the 1,930 objects of category 4 stand on a cell of `chestTrigger`, 67 book stands on cells of `PanelTrigger` and 4 on their own trigger's; 16 have no patch (5 barrels, 11 chests, coffins or cabinets), which only the rule of `0x4F7E10` keeps the NPCs off, not the hero, as read; yet the hero's way kept off the one such barrel through whose cell a way passes, (5938, 404), both ways along its diagonal (**seen** 2026-10-25, #227, check 2; #981), though the step's test lets it onto the cell (traced 2026-10-25: `0x4F7E10` answered 1 for the hero at (5938, 404) each of the five times the way's search asked); it is its course that keeps it off: the straight line from cell to cell to its target passes the corners of the closed cells beside the barrel, and the way that the search finds instead goes round it, which the hero then walks ("The way" above); 413 cells of `chestTrigger` hold no object of their own, the side cells of wide objects; and the signposts (category 15) stand on cells of `WWTrigger` and `WWTriggerMP`, closed as well.
The same patches close the scripts' other blocking cells (triggers of names such as `nogo…`, `…stopper…`, `Blocker…`), which open as the scripts set their states.
A click on a closed cell sends the hero to the walkable neighbour of the eight nearest to it (`0x4F8560`, "The way's goal" above), so it stops beside a chest.
(**confirmed** by code and on the trees' listings)

**The creatures in the way** (read 2026-10-20, #157).
A creature in the cell stops the step when all of these hold:

- it is not the stepping creature, nor the one whose id the stepper's `+0x259` holds, its goal, and the stepper's `+0x259` is not the stepper's own id;
  Read 2026-11-22 for #3069 (**confirmed** by code, the stores of `+0x259` found by a scan of the executable for its displacement): those that ask for a way write their target's id there first, the melee state (`0x4E0300`), the fight's specials (`0x4D4E50`), the going state (`0x53A170`), the order of a weapon art (`0x4FD0F0`) and the launch's test of an art on an enemy (`0x51DD8B`) among them, and the moving action writes a follower's master's (`+0x251`; `0x4F4999`, `0x4F4F6F`, `0x4F51E6`, `0x4F60D0`); the way's order `0x4F7710` clears it as its search ends, with a way or with none (`0x4F7996`, `0x4F7B96`), and the straight way's test sets it for its own run ("The straight way" above).
  So the goal holds through the search that follows its write, whose way may so end in the target's own cell (**hypothesis**: the walk's steps between two decisions are taken with none);
- the cell is not the stepper's own;
- the stepper does not pass through creatures (its `+0x1F4` bit `0x200000`, a flyer aloft's, which the creature's constructor `0x52DE40` sets for the hornets and the movement sets and clears on the way, docs/re/ai.md, "The flyers") and does not trample (its `+0x2B7` bit `0x10`, a horse's override, which the two dismounts, `0x551E40` and `0x552050`, clear on the horse and the rider, docs/re/horses.md);
- the creature is alive (`0x549080`: its action `+0xFC` is not 9, its `+0x150` not 6, its health `+0x4D8` not 0; `+0x4D4` the maximum) and is not big (its `Creature.pak` record's flags byte, `+6`, lacks bit `0x02`, `0x426CB0`: the ogres, the minotaurs, the trolls, the dragons, the big demons, the giant spiders, about 60 types);
- the creature is not one of the stepper's followers (the list at `+0x39C`, records of 9 bytes from the creature's id, which `sdk_HIRE`, `0x54CF70`, fills through `0x54B200` for the hired, the summoned and the saved party, and `sdk_PARTY_REMOVE`, `0x551300`, empties), unless that follower is hostile to it (`0x548F60`), of class 7 (the soldiers, `0x43ADC0`: the record's `+4`) or of the guards' mode (`+0x1F4` bit `0x4000`);
- the creature never stops others unless its `+0x1F4` lacks bit `0x1000000`, which the constructor sets for the critters (small spiders, crows, bats, rabbits, chickens: some types by id, and every type whose record's flags have `0x20`);
  `CreateNPC` writes the whole word from its tags (below), so that only a fill's critters keep the bit (read in the original 2026-10-22, #468: a fill's rabbit has `0x1000040`, its variants `0x1000000`, `CreateNPC`'s chickens and its rabbit of 50,40 `0x20` alone), and `CreateNPC`'s critters stop the others' steps;
- and the stepper's id is above 16, or the creature's `+0x1F4` has bit 0 or 1, or the stepper's `+0x245` is above 0 (its dialogue, which `sdk_STAMP_IDX`, `0x5498F0`, writes: a creature's from the scripts, a hero's only while a `Popup` gives it one; a talk the hero begins by a click stamps none, docs/re/netscript.md, "Dialogues").

So for the hero, of id 1, a creature in the way stops it only when its `+0x1F4` has bit 0 or 1.
`CreateNPC` (`0x482510`) writes that word from the record's tags (at `0x4839F6`): one mode in its low 16 bits, the last of the tags `0x12` (1), `0x13` (2), `0x14` (0), `0x2B` (8), `0x2E` (`0x10`), `0x30` (`0x20`), `0x2F` and `0x31` (`0x40`), `0x32` (`0x80`), `0x42` (`0x400`), `0x43` (`0x800`), `0x44` (`0x1000`), `0x46` (`0x4000`), `0x4C` (`0x8000`), and bits above it from others; the tags `0x08` and `0x0E` set a creature hostile or not.
In the Seraphim's start script, the monsters have bit 0 (2,411 records with `08 12`), the guards the mode `0x4000` (`0E 46`), the citizens 0, 8, `0x400` or `0x800`, and of the start's people only the captain `hauptmann3` has bit 1 (`0E 46 13`); the add-on's trees give bit 1 to dormant hostile groups (`08 14 13`).
The creatures that the game makes otherwise (`0x480D40`, the spawners `0x4A02A0`, `0x4E4CF0`, `0x5B2600`, `0x53ECA0`) get bit 0 when hostile to the heroes, and `sdk_HIRE` clears bits 0 and 1 of a creature a hero hires.
So the hero passes through the soldiers and the citizens of the start, as the maintainer saw (2026-10-19), and the monsters, the captain and the hostile spawns stop it (**confirmed** by code; not checked in the game).
Every other creature, of an id above 16, is stopped by every live creature that passes the conditions above, the hero among them: the NPCs stop at the hero and at one another, and go round them (**confirmed** by code; not checked in the game).

**The unseen walker** (read again 2026-11-22 for #3084, **confirmed** by code).
The test of a step asks the query `0x54A6D0` of the stepper itself, once the cell's own test `0x4EBCA0` has passed and before the walk of the cell's objects, in both its branches (`0x4F7F0E` on a building's cell, `0x4F81B3` on another), and where the query holds it skips that walk whole.
No creature in the cell then stops the step, whatever its flags, its size, its master or the stepper's goal, nor, for a stepper of an id above 16, an object of the category 4, which stops no hero anyway.
The cell's own test stands, so that such a walker passes through the creatures and through nothing else: the walls, the water, the closed doors and, for a hero, the chests' closed cells stop it as ever.
The query holds for two kinds of creature (`0x54A6D0`):

- one whose overlay's state `+0x60` is 1, 2 or 3, whose AI's state `+0xFC` is none of 4, 6 and 8 (the melee, a cast, the fight at range) and whose action `+0x150` is none of 3, 4 and 5 (a strike, a cast, a shot): the water form, which holds the state 1 and, for its last 2 s, 3 (docs/re/arts.md, "The Mage's other spells"; docs/re/effects.md, "The light strikes"); what sets the state 2 is not read;
- the Dark Elf (the type 4) of at least seven pieces of set 26 (the byte 26 of the sets' counts at `+0x4F8`, 0 where their array's length `+0x4F4` is below 27), whose action is 0, 1 or 2 (standing or moving) and whose AI's state is none of 4, 6, 8 and 11, the last a weapon art ordered (docs/re/sets.md §4, M9).

The creatures' fights ask the same query of their target, and pass over one for which it holds (`0x4DB8F8`, `0x4DC414`, `0x4DCA05`, `0x4E0A18`): the walker that the creatures do not see is the one that their bodies do not stop.
A click on a foe gives the hero its fight's state at once (the AI's state 4, or 8 with a ranged weapon: docs/re/fight.md, "The hero's attack"), so the query fails from the attack's order to the end of its strike, and on the way to its target every creature that stops a hero's steps does so again, all but that target, its goal; a walk, and the going to an item, a container or a talk (the AI's states 0, 1 and 10), leave it holding.
The query is the stepper's alone: an unseen hero in a cell stops the other creatures' steps as it does seen.

The test of a step is the one test of every way, so the query reaches them all: the search (`0x4F8AF0`, `0x4F9410`) and its goal (`0x4F8560`), the search's straight line (`0x4FAA60`), the straight mode's line (`0x4FB7E0`, through `0x4F7CE0`), the straight way (`0x4FCC80`, through `0x4F7DD0`) and the cells of the walk's own step at each frame (`0x5941A0` at `0x5961F5`, "The objects in the way" above).
Each asks it as it runs, by the stepper's states of that moment: a way searched while the query holds leads through the creatures' cells, and a step taken while it holds enters them; where it stops holding on the way, the next cell that a creature holds stops the step as ever.

**Seen** 2026-11-22 in the running original (the driver of #448, #3084): the Mage of level 15 on the open grass of 3190,2512, a hostile goblin warrior of level 1 made 4 cells east of her and held there by the effect 15, the walks ordered by clicks on the ground 8 cells beyond it; the query's calls for the hero traced with their answers (`0x54A6D0`), and the reaches of the step's test's refusal for a creature (`0x4F83D3`) with their stepper.

- Without the water form the query answered 0 at every call, 291 in the walk, the refusal was reached for the hero as her line met the goblin's cell, and she went round it: from 3193,2512 by 3193,2513 along the row 2513 to 3196,2513 and back to 3196,2512.
- In the water form (the spell 4 at level 20, her model the translucent figure) it answered 1 at every call, 95, 78 and 67 in three walks, the refusal was not reached once, and she walked the row 2512 straight through the goblin's cell 3194,2512 each time, the goblin standing in it before and after.
  The form begins some seconds after the cast: a walk ordered 3 s after the click had the query answer 0 for its first calls, with two refusals, and 1 from then on, and passed through the cell all the same.
- A click on a goblin, her attack, had the query answer 0 at once and through the approach and the strike, 29 calls of 29 and 318 of 318, the form still on her.
  With a second goblin 8 cells off and the first on her line to it, her approach was refused eight times and bent round the first, along the row 2513 beside its cell, and the goblin attacked took her for its target.
- The query is asked for the hero at every frame of a walk, by the walk's own step, and several times in the frame of an order.

## The height

Read 2026-10-19 (#141).
`0x636520` gives the height that a position on a layer stands at: the layer's cell there (`0x634C50`), or the ground's cell where the layer's grid has none, and of it the second corner heights (`+0x18`…`+0x1B`, left, top, right, bottom), each times 2.5, in units of the models' height; the first corner heights (`+0x10`), the drawn ground's, are not read.
It interpolates them linearly in one of the four triangles that the diamond's centre, at the mean of the four corners, makes with the diamond's sides: the one toward the right or the left corner as the point lies right or left of the centre on the screen, and toward the bottom or the top corner as it lies below or above it.
`0x449950`, for an object on a building's floor (its layer at `+0x2C`), and `0x636310`, for a position that carries its floor's number, add the floor object's `Static.PAK +0x33` times 28 units (0 for floor 1).
`CreateNPC` (`0x48377E`) takes a new creature's height from `0x449950`, and so does the creatures' update (`0x5941A0`, at `0x595290`) for the place it moves a creature to.
So a creature stands on the second heights: on a bridge on its deck, above the water or the ground; on an upper floor at the floor's height above its grid's, which confirms the hypothesis of docs/re/drawing.md, "Depth".
The data agree (**confirmed** on the sector files, docs/02 §5.2): the second heights follow the drawn ground over most of the walkable cells and rise above it on the bridges and walkways.

## The speed

Read 2026-10-18 (#72).
`0x4F75F0`, as a creature takes a gait, sets its speed (`+0x375`, an integer) to its `Creature.pak` record's walk speed (`+0x26`, for the gait 1 at `+0x1F8`) or run speed (`+0x28`), to a default of `0x4F73C0` where that is 0, or to 200 for a flyer aloft (`+0x1F4` bit `0x200000`, docs/re/ai.md, "The flyers"), times the balance variable `GameSpeed` (1.25 in `Balance.bin`, docs/02 §6.3) times `f`, truncated; `f` is the word `+0x40` of the creature's stats at `+0x3A8`, its pace (`0x585070`; a companion's owner's in some cases, and the Daemon's (type 9) otherwise under the effect `0x449`), times the creature's float at `+0x2C9`, 1.0, times 0.01.
The pace is the same for both gaits (read 2026-10-23, #599): the stats' recomputation `0x5796A0` starts it at 130 for every creature but a horse and the type 5 (the Wood Elf), 120 for that type (at `0x579A61`, beside the attack speed `+0x3C`, 140 and 100, and the word `+0x3E`, 120 and 100); a horse's is the first word of its class's row of the horse data (`Balance.bin`'s tail table 4, docs/re/horses.md), and a creature hostile to the hero takes 160 on the difficulty 3 and 190 on 4.
The items' effect 812 (`0x32C`) adds its value to it, truncated (`0x57A8C6`), as 811 does to the attack speed; the skill 11 adds a fifth curve beside its four resistances' (`0x5681E1`), of the balance's `RoffSP`, `R_s_SP` and `R_w_SP` (1, 50 and 10: 1 at the skill's level 1, 2 from level 4), truncated; an item above the creature's level lowers it later in the recomputation (docs/re/fight.md, "An NPC's attack, defence and damage").
So a townsperson walks at 130 and the Seraphim, her blade's 812 of 2 on her 130, at 132, as the original's driver reads it (docs/re/items.md).
**Confirmed** in the original (2026-10-23, #599, the hero's position sampled every 20 ms): the Seraphim runs 294 units a second, by the formula `180 · 1.25 · 1.32`, 297; a townsperson of type 655 walks about 102, by `60 · 1.25 · 1.30`, 97.5; so the speed is in world units a second.
The same call sets the rate of the creature's clip (`0x413610`, Granny's animation parameter 2) to `GameSpeed · f`, the pace's too, times the motion's own factor where that lies in [0.8, 5) and is not 1: `MotionDesc +0x9C`, which is `MOTIONS.PAK +0x62`, `floats_62[0]` of `tables/motions.ron` (docs/02 §4.1).
29 records hold one and 13 of them lie in that range, all attacks: 12 with a bow or a crossbow, on foot or riding, and one special (counted on `MOTIONS.PAK` and `Models.tmp` 2026-10-20, #322); no walk or run has one.
The clip it sets is the clip in play (`+0x48`, its slot `+0x64`), whatever that clip is, and not one that a blend is bringing in, so that a search of a way after which no clip starts leaves a stand or a stance at the pace's rate (read 2026-11-23 for #3473, **confirmed** by code and **seen**: docs/re/motions.md, "The rate of the clip in play").
`0x413610` reads the factor of the slot that it is given, for each of its callers (`0x413610`'s lookup: the model's slot table at `+0x70` of its record of `0x4AA` bytes, then the motion's record of `0x100` bytes; read 2026-11-23, **confirmed** by code).
So the creatures move and their clips play `GameSpeed · f`, about 1.6 times, faster than the tables and the clips have it, together.

**The motions' own factors** (read again 2026-11-23 for #3563, **confirmed** by code and **seen** where marked).
`0x413610` takes the model (the creature type's `items.pak +0x70`, `0x426270`), the slot, the control and a rate; it reads the motion that the model's slot table names for that slot, and its `+0x9C`, and the speed it gives Granny is `GameSpeed` (`0xAD4B8C`) times the rate, times that factor where the factor is neither 0 nor 1 (the floats at `0x890668` and `0x89066C`), not below 0.8 (`0x890820`) and below 5.0 (`0x890754`).
So 0.8 itself applies, and the three riding crossbows' 0.8 hold the same bits as the constant.
For a slot that the model lacks its table holds 0 and the lookup reads the record 0, `INVALID_MOTION`, whose 0.6 applies nothing (**seen**: the Mage holding a bow and a staff, the class 8, asked the slot 119 that his model lacks, and `0x413610` read 0.6 and gave the speed `1.25 · 1.15`).
The 13 motions in the range, their slots and the types whose models fill those slots (`Models.tmp` and `Creature.pak`, counted 2026-11-23 by a scratch script over the slot tables), with the clips' lengths at the rate 1.0 before `GameSpeed`:

- a bow on foot (the slot 114): the Seraphim's `SERA_ATTACK_BOGEN_A` 1.2 (3.66 s; the types 1, 132 and 135), the Gladiator's `GLAD_ATTACK_BOGEN_A` 1.2 (4.66 s; 2), the Mage's `MAGE_ATTACK_BOGEN_A` 1.4 (4.70 s; 3);
- a crossbow on foot (the slot 139, which a musket's kind 14 takes too, docs/re/motions.md, "The class of what a creature holds"): the Gladiator's `GLAD_ATTACK_ARMBRUST_A` 1.25 (4.66 s), the Dark Elf's `DELV_ATTACK_ARMBRUST_A` 1.1 (5.58 s; 4 and 133), the Vampiress's `VMPD_ATTACK_ARMBRUST_A` 1.2 (5.50 s; 6), the Dwarf's `DWAR_ATTACK_ARMBRUST_A` 1.25 (0.98 s; 8), the ice elf's `ICEE_ATTACK_ARMBRUST_A` and its champion's `ICEC_ATTACK_ARMBRUST_A` 1.1 (5.58 s; 140 and 146);
- a crossbow in the saddle (the slot 234): the Seraphim's `SERA_HORSE_ATTACK_ARMBRUST` and the Gladiator's `GLAD_HORSE_ATTACK_ARMBRUST` (4.14 s each) and the Daemon's `DAEM_HORSE_ATTACK_ARMBRUST` (4.98 s), 0.8 each, so slower;
- the Vampiress's `VMPD_SPECIAL_MGEG_2H` in the slot 221, an art's (docs/re/motions.md, "The arts' slots"), 0.948623 (3.17 s).

The other 16 factors lie below 0.8 and apply nothing: the record 0's 0.6; the riding crossbows of the Dark Elf, the ice elves and the Mage and the Mage's riding bow and riding one-handed strike, 0.7; the Seraphim's riding bow and the Mage's crossbow on foot, 0.6; the Dwarf's two one-handed strikes, 0.4 and 0.35; five clips of the model `SREI`, 0.7.
The Wood Elf's motions (`ELFF_*`) and the soldiers' (`SOLD_*`) hold none, which fits her shot of #785 at exactly `1.25 · 1.07` and the soldier 279's at `1.25 · 1.4` (docs/re/fight.md, "The archers").
Each caller of `0x413610` passes the slot of the clip whose speed it sets (`+0x64` for the clip in play, `+0x241` for one blending in, the queue's start among them), so the factor scales the shot's start (`0x593320`), the hero's shot going on (`0x4DF306`), the queued start, the time factor's setter (`0x537160`) and a search of a way that finds such a clip in play alike (docs/re/motions.md, "The rate of the clip in play"); an arrow leaves at its fraction of the clip's length, which the factor shortens, and nothing else of the shot scales its timing.
**Seen** 2026-11-23 (the driver of #448; the Mage of a new game in the god mode on the grass at 3283,2533, a long bow 1733 in his right hand and a kite shield 1200 in his left, so of the class 7, shooting at an immortal goblin warrior beside him; probes at `0x4136A7` for the factor read, the rate, the slot and the speed, at `0x593320`, `0x4DF306`, the shot's read `0x4DD855` and its loose `0x4DEFD7`):

- a shot's start asked the slot 114 at the rate 1.15 (his attack speed 115, the chain 1.0), `0x413610` read 1.4 and gave the speed 2.0125, `1.25 · 1.15 · 1.4`, and the clip's end lay 2.3354 s after its start, its 4.70 s at that speed, where `1.25 · 1.15` alone gives 3.2696 s;
- with the button held, twice, the shot went on 77 times at the rates 1.15 to 1.725 (the chain from 1.0 to 1.5), each time with the factor 1.4, and the clip's length after each the 4.70 s over the new speed; in the second hold, at the chain 1.5 but for its first two shots (the speed 3.01875, 1.5569 s; the two, the hold's first shot and its first going on, at the chain 1.4 that the first hold had left, docs/re/fight.md, "The shots' chain"), 74 arrows left in 96 s, 1.18 to 1.52 s apart, 1.30 s the median, 0.76 a second, where without the factor (2.15625, 2.1797 s) the same shot's going on gives about 1.85 s, 0.54 a second (docs/re/fight.md, "The archers");
- with a heavy crossbow 1731 in his right hand the shot asked the slot 139, whose `MAGE_ATTACK_ARMBRUST_A` holds 0.6: `0x413610` read 0.6 and gave the speed 1.875, `1.25 · 1.5` with no factor, the clip 2.976 s long, its 5.58 s at that speed, and the arrows left 2.53 to 2.63 s apart.

**Seen**: with the long bow 1733 in his right hand's slot 13 and the kite shield 1200 in his left's slot 12, the Mage's shot asked the slot 114 at the rate 1.15, his attack speed 115, the class 7's (docs/re/evidence/movement.md, "The Mage's long bow and kite shield by their slots").

## The hero's orders and its stop

Read 2026-10-23 (#640).
The render loop's tick (docs/re/ai.md, "The world's tick") calls `0x60F130`, which takes the mouse's order on the world: while the left button is held (the engine's `+0x54` bit `0x10`, its press past), once more than 0.4 s have gone by since the press, it posts the hero an order to walk to the cursor's point (the event 4, through `0x617030`, above) at every tick; otherwise it keeps the press's time.
The order is the event 4 of the mode 2 and the walk's mode 1, posted only while the hero's action is 1 (`0x547060` on the engine's `+0x13C`) and the engine's `+0x54` bit `0x4000` is clear (not read), so that the button held over a strike posts none (**confirmed** by code).
`0x60F130` posts it last, after its calls that reach the tick's updates, so that the AI's state 2 it writes stands until the hero's next update (docs/re/ai.md, "The hero's AI's state at the looks").
The press's own order goes from the engine's receipt of the mouse's event (`cEngine_receiveEvent`, `0x618090`, through `0x6172C0` and `0x617030`, the one caller of `0x617030` beside `0x60F130`) to the hero's handler at once, so that the AI's state 2 it writes stands until the hero's next update (**confirmed** by code).
The orders' walks start in the hero's update, on the tick: **confirmed** for an order of the driver's `go` below; **seen**, a look in a click's tick found the AI's state 2 with the action 0 (docs/re/evidence/ai.md, "The hero's AI's state at its looks through the play").
**Confirmed** by a probe of the hero's run of 9 cells (2026-10-23, its position sampled about every millisecond, the ticks marked by the drops of `0xAD6EFC`): the action `+0x150` went from 0 to 1 exactly at the first tick after the order, and the first step came in that frame; the position then changed at every frame, about 5 units each at 300 a second, at every offset within the ticks.
The hero reached its target 51 ms into a tick, its last change of position, but its action stayed 1 until the second tick after (183 ms later), went to 2 there and to 0 at the next tick.
A capture of the screen around an arrival (a frame every 33 ms) showed the run clip playing in place on the frames between the last step and the action leaving 1, then the blend into the stand: so the hero runs in place for one or two ticks after it arrives.

## The cursor's point

Read 2026-10-20 (#149, #204).
`0x616AD0` finds the cell under a point of the screen for a creature, the local player's hero: `cEngine::updateWorldCursor` (`0x612A00`) calls it for the cursor, and `0x617030` for the point of an order.

- It takes the screen point into the world at height 0 (`0x6239C0`, through the view's matrices) and the cell there, and walks from that cell down the screen, one cell along both axes a step (`+1, +1`), for `|h / 24| + 8` steps, `h` the creature's own height (`0x449950`: its cell's height on its level, plus its floor's).
  At each step it tests three cells, the step's own and the next along each axis (a table at `0x95F208`: `(0, 0)`, `(1, 0)`, `(0, 1)`), so that the walk covers the cells whose ground, raised, shows under the point.
- In each cell it tests the ground and every floor of the building there (`0x635400` gives their count), each at its height: the cell's height on that level (`0x636520`) plus, from floor 2 up, the floor's (`+0x33 · 28` units, docs/re/drawing.md, "Depth").
- It skips the cells of a mass or a wall (the ground byte's low nibble 1 or 2) and those that may not be walked on (`0x636C10`), and keeps the one whose point lies within √1200 units of where the screen point's line of sight crosses the level of that point's height, the line's direction `(0, −400, −200)`; of several, the one of the smallest parameter along the line, the nearest the eye (**hypothesis** for the sense).
  `0x6239C0` takes a world point to the screen's pixels at the zoom 1 (`(x · 48 − y · 48) / 53.66563`, `(x · 24 + y · 24) / 53.66563`, from the constants at `0x892044`…`0x892050` that `0x622580` and `0x6225B0` load), and `0x623940` takes those into the models' frame on its plane of the height 0, so the test is made in the models' frame.
  `0x623940` passes the pixels through the projection `ortho(±267, ±200)` at `0x182ED70`, which the zoom's setter writes unzoomed after it has given the device the zoomed one (`0x6282E7`), and through the inverse of the view's turn at `0x182EDC0` on that plane: the frame's units are the same at every zoom.
  The distance is taken over the plane's two axes alone: its third term, the cell's height less the crossing's, is 0 by the crossing's making.
  With the view looking along the line of sight, √1200 of the frame's units are 52.5 world units across the screen and 47.0 up it, a unit 1.516 and 1.358 world units (**estimate**: the view's turn reckoned from the line of sight, its matrix not read).
- A floor `n` ≥ 1 counts when the building's object has flag `0x400` (an open building, docs/re/drawing.md, "Buildings: masks and layers"), when `n` is 1 and the creature is on the ground (its layer at `+0x2C` is 0, as `0x449950` reads it), when the building's state shows the layer `n`, or when `n` is the creature's own floor (its position's byte `+0x24`), of whatever building.
  So from outside, a click on a house reaches its ground floor inside.

The cursor's update shows the action cursor (`mouse_action.tga`) over a cell of the nibbles 3 (a teleport) and 5 to 8 (the stairs), and over a cell that a map keyed by the packed cell and layer holds (`0xAB4498`, `layer << 26 | y << 13 | x`).
An order of the player (`0x617030`, events of the types 4 and `0x105` with a point) takes the cell found as its target, its point and its layer, unless that map holds the cell, whose stored cell and layer then replace it, and passes the order on to the creature (its vtable's `+0x18`); where nothing is found it passes the order unchanged.
The map is `bin/treppe.bin`, read at each load of the scripts (`0x46F9B0`, the scripts' reader, called by `cEngine_ctor` `0x60C2DC` and the saves' serialiser `0x4676B7`): its pairs inserted into the script manager's map at `+0x7518` (`0x4C4680`), the same file for every class and both campaigns; where `scripts\treppe.txt` exists (not shipped) it reads its lines `tr:dx,dy,dfloor,x,y,floor` instead, the key the cell `(x + dx, y + dy)` on the floor `floor + dfloor` and the value `(x, y, floor)`, kept where `dfloor` is 0, and writes them in the keys' order to `bin\treppe.bin` (read 2026-11-10 for #2508 by a subagent, **confirmed** by code; docs/02 §6.3).
The key's third field is the floor's number, 0 the ground and `n` a building's floor `n`, not the inside's layer (**seen**: the building at 3334,2530, its floor 1 the inside layer 7).
The order's point is the stored cell's centre, `(c + 0.5) · 53.66563` along each axis.
So the hand shows over the cells before a stair, and a click there sends the hero onto the stair, which takes it up; over the cells about a teleport's trigger, and a click there sends the hero onto the trigger's cell: the Dark Elf's cave mouth (3431,2697 and 3432,2697, both to 3431,2697, the trigger `tprein2HQ_HE_3_3_1`); a teleport whose cells the table lacks shows the arrow (`tpreinhq_6.3a2` at 4563 to 4565, 823, **seen**).
The creature's order reaches the way's search (`0x4F7710`) in its moving action's order (`0x4F4770`, "Searching again" above).
So a click sends the hero to the walkable cell whose ground or floor, at its own height, shows under the cursor: up a hill, onto a bridge's deck, onto a castle's wall walk from outside, and onto the upper floors of a closed building only while the hero is in it.

**A stored cell that may not be walked on.**
A key that the hero may not walk on is never picked, since the cursor's search skips such cells; a stored cell is the way's goal as any target is ("The way's goal (`0x4F8560`)").
Of the table's 661 stored cells, 23 may not be walked on and one names a floor that its building lacks (**confirmed** on the files, docs/02 §6.3).
Of those with a key that the hero may walk on, all but one have a neighbour that it may enter, where the search ends.
The one is the cave mouth of the base trigger `tpreinHQ_HE_3_3_1`, whose box is the one cell 3436,2733 in every tree (docs/re/netscript.md, "Base triggers").
Its keys 3436,2731 to 3436,2733 send a click to 3436,2731, a mass two cells past the trigger's cell, all eight of its neighbours masses; 3436,2733 is the passage's last walkable cell.
**Seen** there (docs/re/evidence/movement.md, "The Dwarf's cave mouth"):

- The hand shows over 3436,2733 alone, and the arrow over 3436,2732 and 3436,2731.
- From in front of the cave (3436,2738, 3438,2742) the order goes straight with no search; the search again from the passage fails, and its line with no way ends at 3436,2733, the last cell that passes, which the way found to it makes the walk's target ("The search (`0x4F8AF0`)"): the hero steps onto the trigger, and its teleport takes it in.
- From beside the cave (3448,2737, 3433,2745) the search fails, the line with no way fails at its first cell, and the order finds no way: the hero does not move, at every click.
- A click on 3436,2734, which the table lacks, takes the hero there from beside the cave by a way along the row 2738.

So the original's hero enters that cave by a click on its mouth only from where the straight line toward 3436,2731 runs up the passage.

## Open

- Whether the teleport spell's destination, the last point that passes `0x636A60` and on which its caster may stand (`0x636DB0`, both by the cell's test `0x636C10`), can be a cell of the low nibbles 3 or 5 to 10, onto which its arrival's put sets the flag of the first step ("The walk's step into a closed cell").
- Whether the sector files and the buildings' grids hold cells of the flag bit 2 and the nibble 1 or 2 that no trigger names, which the nibble then closes ("Which cells may be walked on").
