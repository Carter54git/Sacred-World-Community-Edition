# The containers: chests, barrels, vases, coffins, graves, cabinets

Status: **confirmed** by code and the Seraphim's script tree (Sacred Gold 2.28) unless marked otherwise; the opening of a chest and a barrel **seen**: docs/re/evidence/containers.md, "Opening a chest and a barrel in start-seraphim".
Implemented in `opensacred-game` (`containers`, `npcs/added`, `npcs/objects`, `scripts`, `stashes`, `town_stash`) and `opensacred-rules` (`containers`, `drops`, `fight/rules`, `particles/glitter`, `quests`, `quests/eval`, `ways`) (generated from the code's citations of this note).

The containers are the `CreateObj` objects of the `items.pak` category 4 (`+0x2E`), the client's `cChest3D`: the chests, the barrels, the vases, the coffins, the graves, the cabinets, the book stands and the shrines.
A click sends the hero to one; at it the container's own trigger opens with its model's clip and sound, its `Take:` function runs and fills it, and it throws everything it holds to the hero's feet at once.
An opened container is emptied for good: nothing fills it again.

## The hero's order

A click on a container gives the hero the event 7 and the AI's state 1 (`0x53A170`) with the container as its target (`+0x104`), as on an item (docs/re/items.md, "The walk").
Its sub-state 0 chooses by the target's category (`0x426220`; the jump table `0x53E3CC` with the byte table `0x53E3DC`): 4, the containers, goes to `0x53A856`.

- A creature of `+0x200` bit 2 goes to `0x53B4BA` (not read).
- A container already emptied (`+0x14` bit `0x4000`, `0x53A863`), but a town stash (the type 5200, `0x428760`), ends the branch: the hero stands until its next order.
- Unless the creature stands within 100 of the container already (`0x4B2710`'s rounded root at most 100, `0x53A8DB`–`0x53A8E6`), it walks to the container's own point (`+0x150` 1, `+0x174` 1, the stop distance `+0x176` 20, the target `+0x158`, `+0x15C`, `+0x164` 0), not the items' point 25 aside with their stop of 50; a creature busy with another action is first put to its standing (`0x5467A0`).
- The walk's layer is taken as for the items (`0x635240`, `0x6354D0`, `0x635E50`, `0x634150`), and the AI takes its sub-state 2.
  The container's cell is closed (docs/re/movement.md, "The chests' cells"), so the way ends at the first cell beside it that the search reaches (docs/re/movement.md, "The way's goal"; **seen**: docs/re/evidence/containers.md, "The start's book stand on the pond's island").

The sub-state 2 (`0x53BD9D`, the doors' too) waits while the creature moves; a creature target or one on another layer (the layers 0 and 1 counting as one) goes idle (`0x54E6D0`).
Farther than 300 from the container (`0x53BE8C`), or for a container without a straight line of walkable cells to it (`0x4FCC80`, `0x53BEDC`), the order ends without opening.
`0x4FCC80` passes a closed cell where it is the line's last (docs/re/movement.md, "The straight way"), so the container's own closed cell lets the line through.
The line is asked with the container's id and no flag, so that a creature on it that would stop the hero's step, a hostile one, stops it too (**confirmed** by code).
Then, in a single player's game:

1. the quests' hook `0x471790(creature, container, 3, 0)` runs and does nothing (acts on kinds 0, 1, 2, 4, 5 and 6 alone; docs/re/fight.md, "Doors in the way");
2. an emptied container, but a town stash, stops there (`0x53BF1E`);
3. the event `0x21` (a `cEvent_object` of the class 6 and the kind `0x22`; `+8` the creature's id, `+0xC` the container's) goes to the container's receive at once (`0x808E50`, `0x618090`, its virtual `+0x18`);
4. the order ends (`+0xFC`, `+0xFE` 0, `0x53C009`) and the creature turns to the container (`0x44DD90`); the hero plays no clip of its own, unlike a pick-up's;
5. the container's `Take:` function runs (`0x4A71F0` with the prefix `Take:` at `0x94E1CC`, then `0x46BF40` with the name and the container, `0x53C107` to `0x53C132`), which fills it ("The contents");
6. where the container has a trigger (`+0x34`), its state is fetched again (`0x634150`, the word `+0x0A`): open (bit 0), the container is sent the event 3 of the sub-kind 1 with the opener (`0x53C204`), which empties it; closed, the sub-kind 2 (`0x53C2B6`).

A network game sends the event `0x21` without an opener and its packets (`0x7DC260`, `CHEST_OPEN` and `CHEST_CLOSE`, not read).
Only the local player's click gives a container the event 7; the scripts' `ActObj` (93) and `SetObjState` turn a trigger with its clip and sound but empty nothing; that no creature but the hero opens a container is a **hypothesis**.

## The container (`cChest3D`)

The object maker makes a `cChest3D` of the category 4 (`0x451300`); its constructor (`0x5C9720`) builds a `cItemBase` (`0x5BE130(type, 2, 1, 200000)`), clears its contents (the items' references, `+0x1E4` to `+0x1EC`) and copies its type's record (`0x4340B0`, 0x82 bytes) to `+0x118`.
Its virtuals (`0x891BB0`): the draw with its shadow `0x5C97B0` (`+0x14`), the receive `0x5C9840` (`+0x18`), its save `0x5CA460` (`+0x1C`: `cItemBase`'s, then the contents' count and references), its network form `0x5CA690` (`+0x20`), and the query `0x5CA430` (`+0x24`: 10 answers `+0x14` bit `0x4000`, the others `cItemBase`'s `0x5C70C0`).

The receive passes an event first to `cItemBase`'s (`0x5BE580`) and `cObject3D`'s (`0x44BCD0`), which turns the event `0x21` into the trigger's toggle:

- with a trigger: not barred (`+0x0A` bit `0x8000` clear) and closed, it opens it (`0x415F00(1, 0)`), sets `+0x14` bit `0x2000000`, plays the model's slot 170 (`MOTION_ACTIVATE`) and the sound of the type opened (`0x695800(type, id, 1)`); open, it closes it (`0x416280(1, 0)`) with the slot 171 (`MOTION_DEACTIVATE`) and the sound group 3; barred and closed, nothing;
- without a trigger: the slot 170, or 171 where 170 is the current (`+0x64`) and the model has it, the event left `0x21`.

Then `cChest3D`'s own, for the events of the class 6 and the kind `0x22` of the id 3 or `0x21`, by the sub-kind `+0x10`:

- 1 (open), or `0x21` for a container without a trigger: the sound event `(9, 0x16)`; but for a town stash, the contents dropped where there are any (`0x5C9BA0` with the opener `+8`) and `+0x14` bit `0x4000` set, emptied; a town stash 5200 sets the bit and opens the windows `UI_WND_CHEST` with its id and `UI_WND_INVENTORY`;
- 2: the sound event `(9, 0x17)` alone;
- 3: unless emptied, the reference `+0x14` appended to the contents;
- 4: unless emptied, an item of the type `+0x14` made at the container (`0x5D57C0(type, +0x18, −1)`) and appended.

So a container is emptied or not (`+0x14` bit `0x4000`); its look open or shut is its trigger's state and its model's last clip.
The bit is cleared only by a town stash's window closing (`0x6ACE17`) and the network's `CHEST_CLOSE` (`0x7DF3E3`), and the cursor shows no hand and no highlight over a container of the category 4 that has it (`0x612843` to `0x612852`; docs/re/cursor.md).
Nothing fills an emptied container again: its `Take:` entry stays (`0x4A71F0` does not erase it), but the emptied bit stops the order before the function.
The start scripts make every container but quest 1111's chest once a new game (**confirmed** on the Seraphim's tree).
Saves keep `+0x14` through `cObject::save` (`0x449AA0`, called by `cChest3D::save` `0x5CA460`; docs/re/saves.md, "A creature's record"), and the trigger's state restores the emptied mark and open pose on sector `Enter` (`0x494919`) as well as in `0x450140` and `0x450960` (**confirmed**; docs/re/fight.md, "Doors in the way").

The barrels, the vases, the coffins, the shrines, the cabinets and the book stands open the same way, one class without a break.
Their models: the chests, the cabinets, the shrines, the book stand and most coffins have the clips of the slots 170 and 171; the barrel, the vase, `cabinet_04`, `coffin_02` and the dwarves', hell's, the dryads' and the mushroom room's chests 170 alone; `chest1a`, `coffin1a`, `coffin1b`, `coffin2` and `i_chest_02` none.

The sound of the type opened comes of `0x44BCD0` → `0x695800`, the doors' path (docs/re/sound.md, "The sources"): 605 for 5200 to 5213 and 5220 (a barrel, 5207, sounds as a chest), 609 for the shrines 5214 and 5215, 610 for the vase 5218, 611 for the book stand 5222, 324 or 325 for the graves.
The sound events `(9, 0x16)` and `(9, 0x17)` have no case in `0x67A7A0` and play nothing (docs/re/sound.md, "The play functions and their callers").

## The contents (`FillChest`)

`CreateObj` keeps its `0x41` as the name `Take:` and the function (`0x4862C3`) in the interpreter's map at `+0x358` (entries of 0x44 bytes, `0x48856A` to `0x4885EE`) and sets the object's `+0x14` bit 1.
`0x4A71F0` runs a `Take:` entry for the container with the container as the function's object, its first pass (`0x4A7250`–`0x4A739A`) accepting every `Take:` name on an object of category 4 (`0x428440`).
The six substrings `Fill`, `fill`, `FILL`, `Chest`, `chest` and `CHEST` only demote matching `Take:` names on non-containers to its second-pass fallback (`0x4A73C9`–`0x4A742E`).
So a container's `fillchest_<name>` runs as it opens (**confirmed** by code; **seen**: docs/re/evidence/containers.md, "Opening a chest and a barrel in start-seraphim"; docs/re/netscript.md's quest 10260).
Its `FillChest` records (78, `0x4A02A0`, the walker's case `0x475B0D`) act on the function's object where they name none (`[esp + 0x320]`, `0x4A0607`).

`FillChest` seeds `srand` (`0x849B33`, `0x4A0705`) with the sum of the hero's type `+0x10`, its id `+0x0C`, its experience `+0x3B4`, and the container's `x` `+0x1C`, `y` `+0x20` and id `+0x0C`, and from the time again at its end (`0x4A1439`): a container gives a hero the same until the hero's experience changes.
Its operands (the jump table `0x4A14C4`, the byte table `0x4A14E4`):

- `0x01`: a container by its name (`0x464BD0`; logged where none is found);
- `0x02`: a type `T`, parsed before container lookup (`0x4A0607`) and before `0x4A0705` seeds `srand` (so under the global `rand()`, even when `0x01` or `0x53` is also present).
  A rune (`0x4A03AF`–`0x4A05E0`), for a hero above level 2, is kept where `R(0, n) ≤ UpgradeDrop` (50) and replaced where `R(0, n) > UpgradeDrop`, `n = 0x5595A0(1000, 1)` (docs/re/netscript.md, "The rewards"): in 1 case of 26 one of the icons 5101 to 5106, or the potion 5171 where an icon lies in the world, else one of the instruments 5108 to 5112;
- `0x53`: the value `v + R(0, ⌊v/10⌋ + 1)`;
- `0x57`: a count of random items; `0x86`: a count of books; `0x9E`: the key 15;
- `0x54`, `0x55`, `0x56` and `0x6C` are read and ignored (`0x4A05E0`).

In this order (`0x4A0711` on), with `B` the eight numbers of `BalanceSpawnItem` (107, the walker's case `0x475EBE`; 15, 82, 20, 1, 40, 40, 1, 1 in all 20 trees, 25, 45, 30, 10, 50, 50, 50, 50 by default, `0x4614CB`):

1. without a value, a count of books or `T`, the value is the hero's level times 800;
2. with a value above 0, `R(0, 100) ≤ B[0]` gives nothing (16 cases in 101); the shrines and the graves (5214 to 5217, 5219, 5223 to 5226; the table `0x4A158C`) raise a creature instead, at the hero's level (`0x564D60`), with `+0x1F4` bit 0 (`0x4A0867`) and the stance `0x52E420(1, 0xB)`: the ghost 46 in 2 cases of 3, else the noble 597 in 2 of 3 or 598.
   Its place is given by `0x45FF80` about the hero (docs/re/netscript.md, "A creature's place"), asking for two of `FillChest`'s own values (`0x4A07D0`: the key's −1, or 15, and the −1 that `0x4A02E7` sets), the world's corner, to which no straight way leads (**confirmed** by code).
   So the creature takes the first of the twelve points 60 from the hero whose cell no other object holds first and to which a straight way leads, else the hero's own point, and the hero's own on a floor;
3. else, for the local hero, a run of items (`0x4A08BE`) while `R(0, 100) ≥ B[1]` (19 cases in 101), each:
   - of a category by `R(0, 100)`: the weapons below `B[4]`, else one of 6, 13, 17, 18, 19, 21 to 25 below `B[5]`, else a rune below `B[6]`, else one of 7, 8, 9, 15, 16, 20, 29, 30, 31 below `B[7]`, else rolled again;
   - its type chosen at the hero's level, 1 or 2 above where `R(0, 100) < B[3]`;
   - its type `0x5C7FA0(category, level, 100, 15, 0, 2 or 0, 1, 14)`, then `0x43CA20` of the hero's type, which gives a type below 32 no variant (docs/re/items.md, "A pass: what it makes"), so that it stays; in 2 cases of 1,001 an icon 5101 to 5106 where none lies in the world.
    The loose argument (`2` or `0`, `0x4A0AA3`–`0x4A0AB3`) comes from a flag initialized to 0 once before the loop (`0x4A061B`), set to `rand() % 3 != 0` in the weapons (`0x4A0A0E`) and armour (`0x4A0A29`) branches alone, and carried over unchanged across iterations into runes (`0x4A0A53`) and jewels (`0x4A0A5A`);
   - made by the item maker of the contents, `0x5D57C0(type, the container's sector, −1)`, of the key 15 where the fill has `0x9E` (below, "The item maker of the contents");
   - its price (`0x5BEB30(−1) + 8`) taken off the value, and appended (the sub-kind 3); a value of 0 or less ends the run without gold;
4. at the run's end a pile of gold (`0x4A0CE5`): 5132 for a value below 10,000, 5133 below 100,000, 5134 below 1,000,000, else 5135.
   Its amount is first `v·B[2]/100`, then, where the hero's sector is found (`0x634840`), `g = a + (b − a)·L/100` of `GoldProLevel` (20 and 2,000) with `L` the hero's level held to the sector's highest (`+0xD5`) plus `LevelKap`, and the amount `R(⌊g/2⌋, g + ⌊g/2⌋)`: the value decides whether items come first, not the gold;
5. `0x86` makes that many books, each `4100 + R(0, 202)` (a missing type passed over), in 1 case of 3 `4613 + R(0, 26)`, in 1 of 91 `5150 + R(0, 10)`;
6. `T` without a name or a value makes `T` (the sub-kind 4, `0x4A124E`–`0x4A1283`).
   The container makes the books (`0x4A11C7`) and `T` synchronously via a direct virtual call to `cChest3D::receive` (`0x5C998C`, while `0x4A0705`'s seed is still active before `0x4A1439` reseeds from time), by the item maker of the contents with the key −1.
   A named gold pile therefore keeps its record's price (`Weapon.pak +0x88`, 600) as its amount (quest 203's chest gives six piles of 600 and a random item);
7. `0x57` makes that many items (sub-kind 3, `0x4A13CC`), each of a random category (`0x43B090(0)`, the table `0x890B60`), its type chosen at the level `⌊rand()/32768·(L − 1) + 1⌋` by `0x5C7FA0(category, level, hero's luck 0x564A60 or 100, 15, hero's type or 0, 0, 1, 14)` (`0x4A135D`–`0x4A13A5`, `L = 25` without a local hero) and made by the item maker of the contents with the key −1.

**The item maker of the contents (`0x5D57C0`).**
It makes the object of the type and, for a game with a local hero, makes it again (**confirmed** by code; the levels **seen**: docs/re/evidence/containers.md, "Container item levels on bronze at hero level 30").

- The level: a roll `R(H, ⌊1.05·H⌋)` of the hero's level `H`, the factor the float a little below 1.05 (`0x890CA4`), so that `⌊1.05·20⌋` is 20, held at most at a bound.
  In a container's sector (its `+0x18`, `0x63CFC0`) of a highest above 0, the bound starts at 1, is held at most at the highest raised by `LevelKap` and at least at the lowest raised by `OffLevel`, each then by `OffLevelProz` as a script's item's are (docs/re/netscript.md, "The items' levels").
  Thus the bound is the raised lowest, and 1 for a lowest of 0 (**hypothesis**: a hold meant for the level, written on the bound's start).
  In a sector of no levels the bound is a roll of its own as the level's, drawn first; for a sector not found it stays 1.
  **Seen**: docs/re/evidence/containers.md, "Container item levels on bronze at hero level 30".
- A type whose record has the quality bits `0xF0000` all set (`+0x84`), with the key 15, is only raised to the level as a drop's unique is (`0x5C29A0`, docs/re/items.md, "A pass: what it makes"); gold (`0x43AF50`) is left as its record holds it; any other is made by the item maker `0x5D5080` at the level by the key, its fourth argument `rand() % 3 + 1`.
- The key −1 is rolled from a bonus `B = ⌊LongivityFactor·v(t) + ⌊√(100·(ℓ − 100))⌋⌋`, with `v = 0x565D70(0, t, 120, 50)` (docs/re/items.md, "Who drops") and `ℓ` the hero's luck (`0x564A60`).
  Here `t` is the survival counter's whole minutes (`0x424650` at `0x5D5AF8`, over 60: the time that the hero has stood in its fight stance since its last death, **confirmed** by code and **seen**: docs/re/questbook.md, "The statistics' book").
  It tests `u = rand() % 10000 + 1` against the running sums `⌊w_k·g + 0.5⌋` of the drops' weights, with no `m`, of `g = 10·((1 − ItemThrowFactor)·B + ItemThrowFactor)`; `k` is the first key whose sum passes `u`, and the maker's key is `16 − k` for `k` of 2 to 15, at most 11, else 0.
  So with no time in the fight stance and the luck of no effect `g` is 1.5, and 85 % of the draws pass no key: the key 0; after ten hours in it (`B` 41, `g` 350) the keys 3 to 5, the maker's 11, come in 44 % of the draws and the keys 0 and 1, the maker's 0, in the rest.
  A luck below 100 takes the root of a negative number, and its sums pass no key.

**Seen**: docs/re/evidence/containers.md, "The Dwarf's start chest cannon".

In the Seraphim's tree: 1,676 records of `0x53` alone (200 in 1,352 of them, 30 to 6,500), 33 of `0x02` (21 of them the pile 5135), 7 of `0x57`, 2 of `0x54` and 2 of `0x86`; `FillSarkophag` raises a monster itself in a case of 4, and the dwarves' chests' `super_kiste` gives four `Gewinn`s and no contents.

### The throw (`0x5C9BA0`)

Each item goes into the world at the container's point (`0x5FCCB0`), is lifted (`0x44D520`), marked (`+0xB0` bit `0x8000000`) and thrown by `0x44DED0`:

- with an opener, to the opener's point `±R(20, 50)` along each axis (`0x44DED0(x, y, 0, −1000, 80, 0.9)`): the −1000 makes `0x44DFE0` fly it from where it stands to that point in 0.9 s, along an arc peaking at 80 (`80·(1 − 4(s − ½)²)`), to the hero's feet;
- without one, at `(±R(20, 50), ±R(20, 50), 100)` and turning `R(−6, 6)`.

At the throw (`0x5C9BA0`), a gold pile (`0x43AF50`, `0x5C9EC4`–`0x5C9F25`) calls `0x4AEBD0(amount, type, pos)`, which for types other than `0x7E60` only calls `rand()` once and discards it (`0x4AEBFA`–`0x4AEC19`; no quest state changes).
A rune (category 28, `0x426220 == 0x1C`, `0x5C9F2A`–`0x5C9F51`) increments the active player's runes-given counter at `+0x5710` via `0x424690` (capped at `0xFFFE`, read by `0x5595A0`).
Landed (`0x44F4D0`), the gold piles, runes and other upright types (`5120..=5135` and `5375..=5631`) stand upright (`GrannySetSequenceOrientationM`).

The local player's marked item (`+0xB0` bit `0x8000000`), once it lands, is tested from the local hero (`0x603E30`, at `0x44F62C`, **confirmed** by code):

- where the hero may not stand on its cell (the hero's test of a cell `0x4EBCA0`, on the item's cell position `0x6224E0` and its layer `+0x2C`), or no straight line of walkable cells leads to it from the hero (`0x4FCC80`), the item leaves the world's map (`0x5FC8B0`) and comes back into it at the hero's own place (`0x5FCCB0` with the hero's `+0x18`).
  Its transform is made again (`0x44D520`) so it lies at the hero's feet;
- in a network game (`0x182EBEC`) it stays where it lies if any of the players 1 to 16 stands within 2,000 of it (the integer root), on its level, with a straight walkable line to it.

Besides the container's throw (`0x5C9E9C`), the bit is set by the jump of an item without room (`0x5592B0`, docs/re/items.md) and by the put-back of a follower's items, which throws its given ones from its place (`0x5563D0` at `0x556565`; docs/re/ai.md, "A hireling's own items"), of all the stores of `0x8000000`.

## The triggers and the locks

The `0x29` of a container's `CreateObj` is its own trigger (`+0x34`), made closed without cells; its cell is patched to `chestTrigger`, so opening the own trigger frees no cell.
In the Seraphim's tree: 1,883 containers with their own trigger and a function, the 43 town stashes 5200 (`chest_<town>`) with their own trigger and no function, 9 dwarves' chests 5195 whose `0x29` is `chestTrigger` itself with `super_kiste`, and quest 1111's chest 5201 without a trigger.
Opening a dwarves' chest sets `chestTrigger` (`0x0` → `0x1`, the first trigger ID kept by `0x464760`), freeing every container's cell in the world (**seen**: docs/re/evidence/containers.md, "Dwarves' chests 5195 and shared chestTrigger").
While `chestTrigger` stays non-zero, any unloaded dwarves' chest whose sector enters spawns already open and emptied (`+0x14` bit `0x4000`, with no `Take:` entry; `0x495185`–`0x494919`).
An already-loaded second dwarves' chest (such as `(835, 4437)` loaded beside `(844, 4359)` across adjacent sectors 13,68 and 13,69) closes `chestTrigger` (`0x1` → `0x0`), runs `super_kiste` once and stays unemptied.
A second click on it then opens `chestTrigger` again, runs `super_kiste` a second time and empties it (**seen**: docs/re/evidence/containers.md, "Dwarves' chests 5195 and shared chestTrigger").
A container without a trigger is emptied by the event `0x21` before its function runs, which then fills nothing; quest 1111's alone, whose function fills nothing.

`SetObjState` on a container (`0x48AE90`): `0x06` and `0x07` bar and unbar its trigger (`+0x0A` bit `0x8000`); `0x0F` and `0x10` open and close it with its sound (`0x48B278`) and the slot 170 or 171, and empty nothing.
Across all 20 script trees, `SetObjState` names only two containers (`chestR1_03`, barred from its own fill after its trigger opened, leaving it `0x8001` so it empties normally, and quest 1111's triggerless `res:17538`), and `SetTriggerState` names none.
A barred closed container (`0x8000`) leaves its trigger shut with no clip or sound on each click (`0x44BE12`), runs its `Take:` function into `+0x1E4` (the same items while the hero's experience stays unchanged), and sends sub-kind 2 (`(9, 0x17)`) without setting bit `0x4000`, so unbarring and opening it throws all accumulated copies plus one final fill.
A script-opened unbarred container (`0x0001`) toggles shut, fills and stays unemptied on click 1, then opens, fills again, throws both copies and empties on click 2; a barred open container (`0x8001`) refuses the close, fills, throws and empties normally.
The test `0x81` (`IsLocked`) reads the bit `0x8000`; no record of the Seraphim's tree tests it.
Triggers of the flags `0x44` (`+4`) want a key item (`+0x0C`) or sound 331 or 332 (`0x415F00`); the containers' triggers have the flags 0.

### The triggers' keys

Status: **confirmed** by code unless marked otherwise.

- A trigger (16 bytes in the world's table, docs/02 §5.5) keeps its flags at `+4`, the object it serves at `+6`, its state at `+0x0A` and a key at `+0x0C`, the type of a key item.
  `Triggers.PAK` holds the key 0 in every record; the triggers that `CreateTrigger` makes (`0x6387B0`, `0x415E70`) take the flags of their kind with `0x80`, and the key 0.
- Nothing else writes the key: no keyword of the scripts names one, and neither `CreateTrigger` (`0x496520`: `0x26`, `0x27`, `0x2C`, `0x2D` the state, `0x28` the kind), `SetObjState` (`0x48AE90`), `SetTriggerState` (`0x4968A0`) nor `CreateObj` (`0x485C10`) reads one into a trigger.
  No store to `+0x0C` follows any of the 70 calls that fetch a trigger (`0x634150`).
  The only other write is `setState`'s, which clears the key once its holder passes.
  So no trigger of the game is locked by a key, and the rattle of `0x415F00` never sounds.
- The keys themselves, the items of the category 14 (`0x428170`), go into a list of 256 types per player (the inventory's `+0xD5C`, of 32 players of `0x1180` bytes; `0x5DB030` adds one), and their objects are destroyed: as `CreateObj` gives one to the hero (`0x4886F2`) and as a key is picked up (`0x558D76`).
  `cInventory::hasKey` (`0x5DF1D0`), which searches that list, has `setState` alone for its caller.
- The flags `0x44` latch a trigger: with no key, `setState` (`0x415F00`) of bit 0 on state 0 and `resetState` (`0x416280`) set state bit `0x4000` (`Trigger[%d] locked` in the log) and queue a 1,000 ms delayed `cEvent_trigger` mode 2 (`0x8092F0`) to clear it (**confirmed**; docs/re/fight.md, "Doors in the way").
  While bit `0x4000` is set, `setState` and `resetState` leave the trigger as it is (`trigger is locked`), unless a reset names `0x4000` itself.
  `SetObjState` gives the flag 4, and takes the flag 8 away, to the trigger of every object of the types 5676 to 5679 that it names (`Door_Pali01.GRN` and `Door_Pali02.GRN`, the palisades' gates; `0x48B079`), and nothing else sets the flags 4 or `0x40` (the callers of `0x415EB0`: that one and the doors' `0x2000`, `0x44BCD0`).
  The Seraphim's tree so names 21 palisade gates and touches 14 of them (`_07` and `_0F`, the quests 5003 and 6001 and `bt_torauf`).
  **Seen**: docs/re/evidence/containers.md, "Palisade gate Tyr_Orcs_1_A trigger latch".

## The town stash (5200)

A town stash always opens, its emptied bit kept only while its window shows: the AI passes over the bit for it, and its open sets the bit and shows `UI_WND_CHEST` with the inventory.
While `UI_WND_CHEST` (`cUI_Manager` `+0xC0`) is shown, `0x75AED0` swallows all world mouse presses and releases in `cEngine::cEngine_receiveEvent` (`0x618090`, before `0x75AA90` and `0x6172C0`), so no world click reaches the open stash or the ground (**seen**: docs/re/evidence/containers.md, "World clicks while UI_WND_CHEST is shown").
The same `0x75AED0` guard covers `UI_WND_MERCHANT` (`+0x90`), the smith's (`+0x8C`), `UI_WND_MASTER` (`+0xB8`) and `UI_WND_TRADE` (`+0xD8`).
On the AI path alone, if an order 7 reaches an already-open town stash, `0x53A863` and `0x53BF1E` let type 5200 through bit `0x4000`, and `0x44BCD0` toggles its open trigger shut (slot 171, close sound, `0x416280`) while leaving `UI_WND_CHEST` open and bit `0x4000` set.
Its window closing clears the bit and sends the event `0x21` without an opener, which closes its trigger with the slot 171 and the closing sound.

The window (**confirmed** by code; **seen**: docs/re/evidence/containers.md, "The town stash window at (3435, 2580)"):
- `cUI_Manager_createGameWindows` makes it (`cUI_Chest`, `0x6ACB40`) at (0, 0) of the screen, 640 × 320, with an inventory entry of its own (`0x5DEC90`, its grid 20 × 10 at the entry's `+0x115C` and `+0x115E`).
  One store serves every town stash, so that an item put into one stash is found in all of them (**seen**: docs/re/evidence/containers.md, "The town stash window at (3435, 2580)").
- Its store is the game's, not shared between heroes (**seen**: docs/re/evidence/containers.md, "Town stash isolation across saves and new games").
  A save keeps it and a load gives it back in place of what the store held before the load, and a new game starts with it empty, in the same process too.
- Its frame (`0x6AD540`): a right edge of ten pieces from 20 down, the image 34 and the last 57, each at its third anchor from the window's right; a bottom edge of ten pieces of the images 15 to 19 at random from the left, each at its second anchor above 340; a top edge of twenty of the image 21, each at its second anchor above 16.
- Its grid is drawn as the backpack's (`cInventoryEntry_render`, docs/re/inventory.md), its cells from (0, 20) (**seen**: docs/re/evidence/containers.md, "The town stash window at (3435, 2580)"), and the hovered item's tooltip at the cell's corner and (48, 16) (`0x75B390`, the style `0xB`).
- Its input (`0x6ACFC0`): the UI event 5 of the kind `0x23` shows it with the value 1, the stash's id kept at `+0x154`, and hides it with 2.
  On a press within its rectangle and 32 below it on a cell of the grid: with Shift and an item there, the item goes to the hero's inventory (`0x5DEBC0`, `0x5DECC0` with `0x11`); with the cursor empty, the item onto the cursor; with an item on the cursor, put where it fits, else in place of the one item under it.
- Its hide (`0x6ACD80`): the sound event (14, 2) and, for the stash at `+0x154` (`cChest3D`), its bit `0x4000` cleared and the event `0x21`; the inventory's hide hides it (docs/re/inventory.md, §1).
  The same function shows it, its sound event (14, 2, 24) posted either way with the value shown: `UI_CLICK01` as it shows and as it hides (**seen**: docs/re/sound.md, "The interface").

## The hidden stashes (`MachVersteck`)

Status: **confirmed** by code unless marked otherwise (**seen**: docs/re/evidence/containers.md, "Hidden stashes in the Seraphim's new game").

- The start function lays the stashes' places into named pools: `AddPoolPos` (108) adds a cell to the pool of its name, `Versteck_<region>` (`Versteck_uw<region>` in the underworld), and `SetVar` sets each region's count `MaxVerstecke_r<region>` (30 for the region 1).
- `MachVersteck` (140, `0x4B0C00`) reads up to five names from `0x01`, `0x1D` or `0x1E` into sequential slots (`0..5`, the fifth slot never read) and an optional count (`0x0B`, default −1).
  Slot 0 is the mouse-over text's key, slot 1 the pool, slot 2 the function, and slot 3 the count's variable (`this+0x7550`, entries of 0x24 bytes), read only when `count == -1` and exactly four names were given (which drops `name_count` to 3).
  It runs only when `count > 0` and `name_count == 3` (`0x4B0E1A`–`0x4B0E29`), so five names or a non-`-1` `0x0B` with four names do nothing (`0x0B` does not override slot 3); all 668 records across the 20 trees carry four `0x01` names alone.
- It then picks that many places one by one: of the scripts' pools' list (`+0x334`, entries of 100 bytes, the kind 2 a pool's place, its name at `+4` and its cell at `+0x44`, `+0x48`) the places of the pool, at most 100, one at random (`rand() % n`), which leaves the pool.
- Each place becomes a mouse event (`0x4AB160`, an entry of 0x58 bytes at `+0x370` and in the list at `0xAB45B8`: its cell and floor, the function's name at `+0x18`, flags at `+0x14`, the mouse-over's text), and its cell, the ground's (`0x634AF0`) or its floor's (`0x6354D0`, `0x634C50`), takes the bit `0x80` of its flags `+0x1E` ("The mark of an event's cell" below).
  The client logs `versteck x, y, floor` for each (819 in the Seraphim's tree; **seen**: docs/re/evidence/containers.md, "Hidden stashes in the Seraphim's new game").
- In the Seraphim's tree 37 records of `MachVersteck` run in its start function, each a region's pool with the function `VERSTECK` (`VERSTECKuw` in the underworld) and the text `VERSTECKMOUSEOVER`; the functions `SetzeVersteck` and `SetzeVersteckUW` lay the same by `GetPoolPos` and `MouseEvent` and no record runs them (**hypothesis**: an older way).
- Its blink (`cWorldView_renderTileRow`, `0x62CF12`): a ground's cell of the bit `0x80` (the row walk's copy of its flags, `0x62B0A6`) that holds a mouse event of the floor 0 (`0x4A6560`) of a function and not of the flag 1 adds an entry of the kind `0x20` with its global cell to the world view's list 3 at `+0x96AF4`.
  The sub-kind is 1 where the event has the flag 2, laid after the cell's statics so that it draws over its own object.
  It is laid after the walk of the cell's objects too, those of its building's floor and those of its own chain (`0x5FE000`, the next at `+0x30`), which ends just before it: the blink draws over a creature standing in its cell and under what a later cell draws.
  `MachVersteck` gives its events the flags 2 (`0x4B0E6E`), so a stash's entry is of the sub-kind 1.
  The lists' pass (`0x62FF60`, **confirmed** by code) draws such an entry at its cell's centre, `(cell + 0.5) · 53.66563` at the height 0, taken to the glitter's space of the camera (`0x6239C0`, `0x623940`), by the sub-kind 1 through `0x40A230` and by the sub-kind 0 through `0x409D00`.
  `0x40A230` draws only for the first 1,024 milliseconds of each 8,192 of the clock that the glitter takes (`0x6413E0`), every stash in step.
  With `s` the share of the 1,024 passed, it draws a square of half side `10 sin(πs)` in the glitter's units, turned `2s` radians, of `PARTICLE_SPARK07` (the textures' holder `0x401030`, its `+0xC0`) tinted `0xBB9360`, and over it a square of half its side tinted `0xBBBBBB`.
  Both are added to the frame (`0x643430`: the depth test on, its write off, the source and the destination `ONE`, the linear filter).
  `0x409D00`, which no stash takes, is the glitter's draw (docs/re/items.md, "The glitter") with the table of sixteen numbers after the glitter's (`0x8E80CC`), its sparks rising up to 25 (`|sin(3t + a[i + 6])|`) at the hue's value 125 and its grey squares' half side 2 plus `sin(t·a[i + 4] + a[i + 6])`, its phase 0, which the pass gives.
  **Seen**: docs/re/evidence/containers.md, "Cursed gold sparks and hidden stash blink timing".
- The cursor over it (`cEngine_updateWorldCursor`, `0x612909`): the bit `0x80` of the cell under the cursor on the hero's layer finds its event by the cell and the hero's floor (`0x4A6770`; "The mark of an event's cell" below), and its mouse-over text shows beside the hand (**seen**: docs/re/evidence/containers.md, "Hidden stashes in the Seraphim's new game").
- A click (`0x617A5B`) on the same cell sends the hero there (the order 7 with the cell and the number 11, not the event's index, `0x617AC7`–`0x617B39`), and as it arrives (`0x53BA29`) the event's function runs (**seen**: docs/re/evidence/containers.md, "Hidden stashes in the Seraphim's new game").
  The stash is then gone and the cursor over it shows nothing (**seen**: docs/re/evidence/containers.md, "Hidden stashes in the Seraphim's new game").
- `VERSTECK` runs `CreateObj` at the hero (`CPOS:HERO`) with `0x54` 3 and `0x79` (`0xFFFFFF`, 4) and no type, which makes a random item for the local hero (`0x4863D4`): `srand(time)`, with difficulty bonus `d` (0 on bronze, 1 on silver, 3 on gold, 5 on platinum, 8 on niobium).
  In 1 case of 4 it picks a potion (`0x43B1A0` of the difficulty, docs/re/items.md); else in 1 of 3 a weapon (5), else in 1 of 2 an armour (6), else a category of `0x43B090(0)`, each by `0x5C7FA0(category, L + rand() % (⌊L/5⌋ + 3) + d, 0, 15, the hero's type in 1 case of 2 else 0, 2, 1, 14)`, `L` the hero's level; without a type a weapon's roll runs once more.
  That roll's level only chooses the type: `CreateObj` then makes the item at the hero's level within its sector's levels, as any item it lays (**seen**: docs/re/netscript.md, "The items' levels").
- Not read: the underworld's pools' use.
  The `0x79` is the colour and the variant of the generic system 856 that the `CreateObj` starts at its item, which the item maker's call above does not take (docs/re/netscript.md, "`Partikel`").

## The mouse events (`MouseEvent`)

Status: **confirmed** by code unless marked otherwise.

- A stash is one kind of the scripts' mouse events; the record `MouseEvent` (94, `0x4A6950`) lays the others: a cell and floor (`0x04`), a text (`0x1D` or `0x1E`; `0x01` is not read), a function (`0x41`), a box (`0x0C` and `0x0D`, two numbers each), the flags 1 (`0x10`) or 2 (`0x0F`), and one use with `0x66`.
  Without a function and a text, or with a negative cell or floor, it lays nothing.
- The event's entry (0x58 bytes): `+0` the cell and `+4` the floor, `+6` its uses (1 with `0x66`, else 16,000), `+8` to `+0xE` the box, `+0x10` the text, `+0x14` the flags (1, 2, or −1 for neither), `+0x18` the function's name; `MachVersteck`'s have one use and the flags 2.
- `0x4AB160` adds an event to the lists unless one of the same cell and floor is there (the first stays), those with a box before the others, and marks its cell with the bit `0x80` ("The mark of an event's cell" below).
- **The walk** (**confirmed** by code; **seen**: docs/re/evidence/containers.md, "The statue at 3236,2529: walks and closing"): a left click on an event, one of a box by its rectangle (an id with the bit 31) or one without by its cell's mark (`0x6172C0`), sends the hero the event 7.
  Its handler keeps the event (`+0x104` a boxed one's id, `+0x10C` to `+0x114` its cell and the mark 11 of one without; `0x52FDA2`–`0x52FDD8`), and the AI's state 1 (`0x53A170`) takes it.
  Its sub-state 0 finds the event, a boxed one by its index, another by its cell on the hero's floor (`0x4A6560`), and keeps its cell in `+0x10C` and `+0x110`.
  Unless the hero's cell (its place over a cell's side, truncated) lies less than 2 from the event's cell (the integer square root of the squared difference, rounded), it sends the hero walking (the action 1) to the event's point (`0x53B7A6`–`0x53B945`).
  That point is the cell's centre, `(c + 0.5)·53.66563` of each axis truncated, moved by `3·y1/2` truncated toward 0 along both axes (`0x53B90C`–`0x53B93F`, `0x53BAF8`–`0x53BB15`) where the box's `y0` or `y1` is not 0, with a stop distance of 80, or 25 for an event with any non-zero box corner (`x0`, `y0`, `x1` or `y1`).
  It then takes the sub-state 6, the arrival below, which waits while the hero moves (its action 1) and tests no distance.
  So the hero walks not to the cell under the cursor but to the event's own point; for an event whose box hangs below its cell's point on the screen, over a statue drawn there, the point lies in front of the statue, toward the viewer.
- As the hero arrives (`0x53A170`, at `0x53BA29`), with a straight way from it to the event's point (`0x4FCC80`, else `0x52E460`; the point moved by 3/2 of the box's fourth number along both axes where the box has one), or for a function named `NimmtElementLuft` (compared case aside), the event's function runs with the hero as its object (`0x46BF40`).
  Then an event of fewer than 16,000 uses loses one, and one of none left leaves the lists (`0x4AB640`), its cell's mark cleared only as the last event of all leaves (below).
  `0x52E460` (**confirmed** by code, `0x53BA9E`–`0x53BBC5`), asked where `0x4FCC80` fails, passes a hero within 129 of the point (the distance's whole root, rounded) of whose cells about its own at most one may be walked on (`0x636C10`), the cramped place.
  Its scan adds each offset of the 3 × 3 to the one before, so that it tests four cells up and left of the hero's, each twice, and the hero's own last (a quirk).
- The blink (above) is drawn only for an event without the flags 1: so no `MouseEvent` of `0x10` blinks; one of neither flag shows the sparks of `0x409D00`.
- The cell's lookup (`0x4A6560`) of the cursor (`0x612909`) and of the click (`0x617A5B`) leaves out any event with a non-zero box corner (`x0`, `y0`, `x1` or `y1`).
- An event with a box is reached by it alone (**confirmed** by code; **seen**: docs/re/evidence/containers.md, "Well pick box at the Seraphim's start"): as the world view's row walk meets a ground's cell of the bit `0x80` (`0x62CF12`), it looks up the cell's event of the floor 0 with the boxed ones (`0x4A6560(x, y, 0, 1)`, `0x62CF4C`).
  For one whose box's first or third number is not 0 (`0x62CF8D`), it lays an entry into the list that the mouse picks from and the labels lay out (`+0x96B30`, docs/re/interface.md, "The labels on Alt"): its index with the bit `0x80000000`, at the walk's point of the cell on the screen plus `(x0, y0)`, `(x1 − x0)` wide and `(y1 − y0)` high, each over the view's zoom (`+0xB60`).
  The cursor over it shows the hand alone, with no text and without testing `+0x18` (a picked id with the bit 31, docs/re/cursor.md, "The chooser's tests, in order (`0x611E70`)"; **seen**, docs/re/evidence/cursor.md, "Boxed mouse event shows hand without text"), and a click on it sends the hero there.
  **Seen**: docs/re/evidence/containers.md, "Well pick box at the Seraphim's start".
- In all 20 trees there are 35,208 records (34,273 of `0x10`, 31 of `0x0F`, 904 of neither), with 1,267 in the Ancaria Seraphim's start function (1,311 in the whole tree) and 2,116 in the Underworld and multiplayer start functions.
  They cover the gravestones (`setvar_*`, `setvar_uw*`), the stones (`F_Stein_*`), the well (`BRUNNEN`, `BRUNNENuw`), the cursed gold (`F_Gold`, `F_GoldUW`, of neither flag), the powerups (`Powerup*`), a signpost and a few others.
- The well at the Seraphim's start (3252, 2524, of a box and one use): `BRUNNEN` rolls 1 to 100 and makes at the hero the item 5056 below 50, 5057 below 90, else 5058, the healing potions, which the object maker makes the vials 5171, 5145 and 5140 (docs/re/netscript.md).
  So the well gives one potion a game and does not blink (**seen**: docs/re/evidence/containers.md, "The well at the Seraphim's start").

### The stones, the statues and the gravestones

- The statue is a static of the sector, no object of `items.pak` nor of a script: the chains of its cells hold nothing, and its pedestal's cells (3238,2531 to 3240,2533) are closed by the ground's nibbles 1 and 2.
  What the cursor and the click find over it is the start function's `MouseEvent` of the cell 3236,2529, of the flag 1 (`0x10`), the box (−48, −17) to (50, 185), the mouse-over text `MOUSEOVER_STEIN_0010` and the function `F_Stein_0010`: the hand shows over its box (docs/re/cursor.md, "The chooser's tests, in order").
- `F_Stein_0010` sets the variable `SNr` to 10 and opens the dialogue `Dialog_Statue` by a `Popup`: the hero's own talk, in the dialogues' window (`UI_WND_TOOLTIP`, `cUI_Tooltip`; docs/re/netscript.md, "Other records").
  The start function's entry of `Dialog_Statue` holds the values 772 and 1025, the second its picture (`+0x48`, `0x401`, the interface's image `0x412`), the statue drawn at the window's left.
  Its function shows the text `STEIN_0010` (`STEIN_` and `SNr` in four digits) and the one button `res:1024`, OK, of the function `stein_ok`.
  The window has no name of its own: its heading is the text's own first line, the object's name, which an empty line and the inscription follow in `global.res`.
- `stein_ok` acts only for the stone 86 while the bit 1 of `TYPE_WEAPON_09`, set at the start, holds: it makes the item 2009 at the hero (carrying `0x79` without `0x54`, so with no sparks, `0x4878CA`) and clears the bit; for every other stone and statue the button only closes the window.
- **Closing** (**seen**: docs/re/evidence/containers.md, "The statue at 3236,2529: walks and closing"): OK closes the window and runs `stein_ok`; Enter closes it and runs button 0, OK (`0x726FF0` → `0x6E7460`, **confirmed**; docs/re/netscript.md, "Dialogues").
  Esc opens the menu over the game with the window staying; a left click on the ground beside it neither moves the hero nor closes it; the game's clock goes on while it shows.
- **Seen**: docs/re/evidence/containers.md, "The statue at 3236,2529: walks and closing".

The Seraphim's tree's start function lays 1,267 `MouseEvent`s, and its functions open windows so, a `Popup` each:

- 126 stones and statues, `F_Stein_0001` to `F_Stein_0126`, on 125 cells, each with a box: 93 open `Dialog_Statue` and 33 `Dialog_Stein` (its values 771 and 1024, the picture `0x400`, the interface's image `0x411`); the third entry, `Dialog_Sonnenuhr` (773 and 1026, the picture `0x402`, the image `0x417`), no event of the tree opens;
- 22 statues of the power-ups (7 of `Powerup1`, 3 of `Powerup2`, 4 of `Powerup3`, 1 of `Powerup4` and 7 of `Powerup5`, each with a box; `Powerup0` none), whose `Popup` of `Powerup_Statue` shows `STATUE_POWERUP_0` and the number, its OK `statue_ok` giving the power-up (docs/re/netscript.md, "The anim mode and the creatures' queues", `Partikel`);
- 924 gravestones' events on 899 cells (the 420 functions `setvar_*`, 29 of the events with a box), the two of `special_R2` (`grabstein_special_R2a`), and 96 of the Underworld (`setvar_uw*`, whose `grabsteintake_uw` the add-on's trees hold).
  Of the 420 `setvar_*` functions, 264 set `GNr` and `GTO` and call `grabsteintake` (which opens `grabsteintext` or, once `grabstein_dialog_+Var(GNr)` is 1, `grabsteintext_+Var(GTO)`), 155 set `GNr = 1`, `GNr2` and `GTO = 2` and call `grabsteintake_2` (`grabsteintext2` or `grabsteintext_+Var(GTO)`), and `setvar_374` opens `grabsteintext_374` directly;
- 2 signposts' events (`Wegweiser_SD_F`, the `Popup` of `Wegweiser_SD`).

The wells (66, `BRUNNEN`) and the cursed gold (29, `F_Gold`) open none.

### The mark of an event's cell

The mark is a cell's (the ground's or a floor's; docs/re/cursor.md), not a static object's (**confirmed** by code; hand edges **seen**: docs/re/evidence/containers.md, "Cursor hand edges on sloped ground and upper floors").

- `0x4AB160` marks the event's own cell on its own floor with the bit `0x80` of the cell's flags `+0x1E` (docs/02 §5.2): for the floor 0 the ground's cell (`0x634AF0`: the sector's own cell, 32 bytes from its `+0x6C`), and for a floor `n` the cell of that floor's grid (`0x6354D0` the floor `n` of the building at the cell, `0x634C50` that floor's cell).
  Nothing is marked where the cell has no building of such a floor or lies outside the floor's grid.
  It marks only while the cell's sector is one of the 3 × 3 active about the hero (`0x635D10`, `0x638EF0`: the sector's `+0x30` bit `0x800`, docs/re/movement.md, "Positions and layers"), and it keeps the event in its second list (`+0x370`) too, unless one of the same cell and floor is there.
- A sector's cells are read anew from its file as it comes into the cache (docs/re/movement.md, "Positions and layers"), and the marks are laid again: `0x493440`, called as the cells are read (`0x637AF0`), as the sector is made active (`0x4939F0` at `0x495488`) and by `0x639D30` and `0x7E56E0`, marks the cell of each event of the second list in that sector and hands each to `0x4AB160` again.
  `MouseEvent`'s handler marks its event's cell once more after the add, whatever its sector's state (`0x4A6D81`–`0x4A6DF8`); `MachVersteck`'s marks each stash's ground cell once more where its sector has the bit `0x400` of `+0x30` (`0x4B13A5`–`0x4B13E9`); and the scripts' load marks the cells of the events it reads (`sdk_SAVELOAD_SERIAL`, `0x468B3B`).
- Three readers test the mark, each on a cell at a position on the hero's layer (`0x634C50` with the layer that `0x449930` gives: the creature's `+0x2C`, or the ground where its `+0x14` has the bit `0x400`), and then look the event up by the cell and a floor's number in the tree of the list at `0xAB45B8` (`0x4A6770`, `0x4A6560`; the key `(floor << 26) | (y << 13) | x`, 13 bits each):
  - the cursor (`0x612909`; docs/re/cursor.md, "The chooser's tests, in order", step 7): the cell of the cursor's point on the ground's plane at the height 0 (the view's virtual `+0x18`, `0x629F30`, made a cell by `0x6224E0`; docs/re/objects.md, "The view and the zoom"), whatever the ground's height there, the floor the hero's (its byte `+0x24`), the events with a box left out;
  - the click (`0x617A5B`): the same cell and floor, the events with a box left out;
  - the arrival (`0x53BA29`): the order's cell (`+0x10C`, `+0x110`) with the hero's floor, the events with a box among them.
  So an event without a box is reached from the cell under the cursor's point at the height 0 alone, and on the hero's own level alone: one on a building's floor only by a hero standing on that floor of that building, one on the ground only by a hero on the ground.
  On raised ground the cell so picked lies below the drawn ground on the screen by its height (as the walkable cell's search of the same point makes up for by its walk down the screen, docs/re/movement.md, "The cursor's point").
  **Seen**: docs/re/evidence/containers.md, "Cursor hand edges on sloped ground and upper floors".
  So a stash on raised ground is found a few pixels below its drawn ground, the slopes about the start lifting it by some 5 pixels, and an event on a building's upper floor far below its drawn place, from that floor alone.
- The blink and the boxed events' rectangles ("The hidden stashes" above, "The mouse events" above) test the ground's cell alone, its flags as the row walk copied them (`0x62B0A6`), and look up the event of the floor 0 (`0x4A6560(x, y, 0, 1)`, `0x62CF4C`): an event on a floor neither blinks nor lays a box's rectangle.
- `0x4AB640`, which takes an event out of both lists after its last use, clears no mark; the arrival then clears the bit of the event's cell, the ground's or its floor's, only where the lookup of the same cell and floor (the boxed left out) answers the index 0 (`0x53BC8B`–`0x53BD59`).
  The lookup answers the list's count where it finds none, and no two events share a cell and floor, so the mark goes only as the last event of all leaves (a quirk: the test meant for "none found" tests the first index).
  So the cell keeps its mark and the lookups then find nothing: the cursor over it shows nothing and the blink stops (**seen**: docs/re/evidence/containers.md, "Hidden stashes in the Seraphim's new game"), until the sector's cells are read anew, when only the events still listed are marked again.
- `TRIGGER_INSERT_MOUSEOVER` is the network packet of a mouse event, not a name of the mark: its handler (`0x8078B0`, from the packets' switch `0x7DC260` at `0x7DFA72`) adds the packet's event through `0x4AB160` and logs that it ignored a packet that carries none.
  `0x4AB160` sends the network event `0x1D0` with the entry's 0x58 bytes where its second argument is set in a network game, which none of its callers in the client sets; `MouseEvent`'s handler sends that event itself (`0x4A6CA4`, its condition not read).

## Not read

Whether the flight stops at a blocked cell; `cChest3D`'s `+0x44` (`0x5C9800`) and `0x608080`.
To see in the running original: the same chest's contents after a reload and after the hero gains experience; the share of containers that give nothing and the gold's range over many; the graves' and the shrines' ghosts; a chest against a wall; quest 1111's chest.
