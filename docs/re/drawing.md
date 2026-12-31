# Drawing the world: the order of the objects

Behaviour of GOG `Sacred.exe` 2.28.
The draw lists and the cells' chains are in [docs/02 §6.1](../02-data-formats.md#61-itemspak-itm-v5-the-object-template-database) and [§5.5](../02-data-formats.md#55-staticpak-floorpak-triggerspak); the depth formula is in [§5.3](../02-data-formats.md#53-heights-and-the-render-contract).
Status: **confirmed** on the code unless marked otherwise.
Implemented in `opensacred-convert` (`models`, `world`), `opensacred-data` (`world`), `opensacred-formats` (`items`, `world`), `opensacred-game` (`arrows`, `backbreaker`, `backpack`, `blended`, `buildings`, `choice`, `daynight`, `drops`, `fade_points`, `fliers`, `footprints`, `fx`, `game`, `glitter`, `health_rings`, `hero`, `hover`, `hurled`, `iso`, `liquids`, `making/tests/effects`, `marks`, `model_effects`, `models`, `models.wesl`, `nearest.wesl`, `npcs`, `npcs/dying`, `npcs/entities`, `npcs/equipping`, `npcs/records`, `npcs/tests/levelling`, `npcs/tests/spawns_and_orders`, `order.wesl`, `shadow_dots`, `shadows`, `shadows.wesl`, `skins`, `sprites.wesl`, `srgb`, `standard.wesl`, `statics`, `steps`, `terrain`, `veil`, `war_cries`) and `opensacred-rules` (`fight/split`, `particles/footprints`) (generated from the code's citations of this note).

## The rows

A frame's world pass (the function around `0x632100`…`0x6328B0`) walks the screen's rows of diamonds from the top, two rows a step (the cell index advances by `0x41`, one cell along each axis, between the step's two rows), and hands each row to `0x62AE90`.
A row is a diagonal of the grid, `cx + cy` constant.
`0x62AE90` walks it from left to right: from a cell to the next the index moves by `−0x3F`, one column on and one row back, so `cx` grows by 1 and `cy` falls by 1, and the walk crosses into the neighbouring sector of the 3 × 3 that are loaded when it leaves one.

In each cell `0x62AE90` draws the ground's quad, then walks the cell's chain of statics (the head at `+0x04` of the cell, the next at `+0x1F` of each record) and appends each drawn object to a draw list.
The lists are vectors of 24-byte entries (a kind, the object's index, its screen position as floats and as integers), and every entry is appended at the end, so a list holds its objects in the order of the walk: by row, then left to right, then in the order of the cell's chain.
The kinds seen: 1 a sprite, 2 a miniature (object flag `0x20`), 8 an entry of the list read as list 1 (docs/02 §6.1), `0x11` a sprite of a type with bit `0x10000` when `DETAILLEVEL` is 1 or more, its mask is 2 or more and it lacks flag `0x800`.

After the last row the same function draws, in order: the ground's transitions (`0x62D3C0`), the objects of the liquid cells (`0x62E410`, below, when there are any), the liquids' surfaces (`0x62DD00`, docs/re/liquids.md), and the five lists (`0x62FF60`), each list in turn and its entries in their order.
So every object of an earlier list lies under every object of a later list, whatever their rows.
`0x62FF60` draws a miniature where it stands among the list's sprites, as it does a sprite, without the depth test.
Before its first list it draws the creatures' footprints ("The footprints" below), so they lie over the ground and the liquids' surfaces and under every object of the lists.

## The liquid cells

In a cell whose nature is a liquid (`+0x1F & 0xF0` of `0x90`, `WATERA`, or `0xA0`, `WATERB`, docs/02 §5.2), `0x62AE90` appends the miniatures that would go to list 0 (of a type with bit `0x4`) to a vector of their own instead (`0xAD7848`, of the lists' 24-byte entries).
It also sends there the world's objects of the cell whose type passes `0x434070`, that lack flag `0x100000` at `+0x14`, whose virtual function at `+0x24` answers 0 to `0x2A`, and whose type is not a chest's (category 4, `0x428440`).
`0x434070` (called at `0x62CB0E`) passes a type of the category `0x20` (`items.pak +0x2E`), the waters' crab and fish 163 to 166 (docs/re/ai.md), and a type whose `Weapon.pak` index (`+0x18`, docs/02 §6.1) is above 0 and below the count at `+0x563000` of the items table, an item.
An FX object never goes there, as the walk takes it in a pass of its own ("The models" below).
The flag `0x100000` is the flight's (`0x44DED0`; docs/re/arts.md), so an object in the air, a thrown drop or a creature thrown, is never sent there.
The query `0x2A` (the object's virtual `+0x24`, asked nowhere else) answers 0 for every object but an arrow: `cArrow3D`'s query (`0x5BAFF0`, its virtual table `0x891AB4`) answers 1 while its `+0x1E4` bit 1 holds, and only to `0x2A`.
`cObject3D`'s (`0x450930`), `cCreature`'s (`0x55D260`), `cItemBase`'s (`0x5C70C0`) and those of its classes that pass the rest on to it (the weapons' `0x5CED50`, the chests' `0x5CA430`, the potions' `0x5CBAD0`) have no case of it.
Bit 1 of an arrow's `+0x1E4` marks an arrow in flight: `0x5BAB40` and `0x5BD149`–`0x5BD180` clear it alongside flight time `+0x234` when an arrow hits or stops (**confirmed**; docs/re/effects.md, "The arrows' elements"; docs/re/fight.md, "The archers").
`0x62E410` draws that vector as `0x62FF60` draws a list, entry by entry with the same code for each kind, before the liquids' surfaces: those objects lie under the water.
So the surface, as opaque as the bed is deep (docs/re/liquids.md), and the clear waters' second layer, added to the frame, lie over a fish, its shadow, which its draw makes right before it ("The models' shadows" below), and an item lying in the water.
**Seen**: in 50,39's pond, over a bed of −10, the waters' shoals and three more showed as pale, water-tinted shapes under the surface, the 164's leaping fish too, in a single frame faint slivers that the water's animation nearly hides (docs/re/evidence/drawing.md, "The fish under the pond of 50,39").
The material is the byte `+0xF7` (`WATERA`) or `+0xF8` (`WATERB`) of the sector's record of docs/re/daynight.md, at that record's place keyx `+0x2E0` and `+0x2E1`, the sector's two liquid slots (docs/02 §5.1).
Over the world 12,127 miniatures lie in liquid cells (12,024 of `WATERA`, 103 of `WATERB`).
The tallest of them reach from 68 pixels above their cell's centre to 139 below, over beds up to 61 pixels off their cells' heights, and the underlays of list 0 beside the water up to 124 pixels below their cells' centres.

**The drained cells**: a liquid cell of the material 13 is a dry cell to the walk while the building at the global cell (3563, 1336) has the state 2.
- By code (`0x62B4A1` to `0x62B550`, **confirmed**): for a liquid cell the walk reads its material, and where that is 13 it looks up the building of the cell (3563, 1336) (`0x6224B0`, `0x6354D0`, `0x635E50`) and its trigger's record (`0x634150` of the building's `+0x27`).
  Where the record's state word (`+0x0A`) is 2, and only 2, it clears the walk's mark of a liquid cell and skips the cell's entry of the liquid cells' table.
  The table (the view's `+0x3FF2C`, entries of 152 bytes counted at `+0x80E3C`: the cell, its place on the screen and its four corners) is filled nowhere else and is all that the surfaces' pass reads (`0x62DD00`, docs/re/liquids.md), so such a cell has no surface, no second layer, and no part in the place of the water's loops.
  The mark is read twice, by the miniatures of a type with bit `0x4` (`0x62BB09`) and by the world's objects (`0x62CAF8`): without it the miniatures go to list 0 and the objects to list 3, as on dry ground.
  The cell's ground quad is drawn as ever, so its bed shows as ground, and a sprite of the cell goes to its list whatever the mark.
  Nothing else of the cell changes: its nature, its heights and where a creature stands on it are the cell's own.
- The lookup goes through the sector cache (`0x634340`), which reads a sector that is not in memory (docs/02 §5.1), so the test holds wherever the view is.
  **Seen**: the sector of the cell (3563, 1336), not in memory with the hero in sector 54,38, was in memory once the hero stood in sector 29,72 and the walk had drawn its pools (docs/re/evidence/drawing.md, "The drained basin of 55,20").
- The material 13 lies in three sectors: 55,20 has it for `WATERB`, 436 cells, 435 of them the cells of the building itself, a basin, with no miniature in them and the building's sprites (`GATE_RAND_*`, `GATE_TUER_*`, in this sector 11 of the mask 1 and 13 of the mask 2, all of flag `0x8`).
  The dungeon's 29,72 and 30,72 have it for `WATERA`, 125 and 177 cells in four and five pools, with 19 and 23 miniatures in them.
  The water about the basin is `WATERA` of the material 0 and never changes.
- The state has one writer in the campaign's trees, main quest 65's `SwitchPump65`, a `SetTriggerState` of the cell with the word 2 (docs/re/netscript.md, "Order traps"), and nothing writes 1 again; the building's cells on the ground have the low nibbles 0, 1 and 2 alone, no entrance, so a hero's steps never change its state (docs/re/movement.md, "Changing layers").
  The same function unbars and opens the named trigger `VersunkeneFestung`, whose patch is the three cells (3564 to 3566, 1335) at the head of the stair into the basin, closed and barred by the start script: the stair's cells, liquid cells whose second heights go down to −70, can be walked only once the basin is drained.
  **Seen**: the patch's cell (3566, 1335) a door of the trigger 4213, of the state `0x8000`, closed and not to be walked on before the function ran, and `0x0001`, open, after (docs/re/evidence/drawing.md, "The drained basin of 55,20").
- **Seen**: on the frame after `SwitchPump65` runs, the basin empties so its bed and mask-2 parts stand dry while outside water stays full, and sector 29,72's pool turns dry (docs/re/evidence/drawing.md, "The drained basin of 55,20").
  The hero on the stair draws at the same screen place (over the water in state 1, behind the parapet in state 2), and an item's glitter hides under the opaque surface in state 1 and shows on the step in state 2.
- A creature's step follows the same test (`0x639080` at `0x63968C` to `0x6397C3`, **confirmed** by code; docs/re/sound.md, "Footprints"): on a liquid cell of the material 13 while the building has the state 2 it empties the step's list of ripples and takes no footprint, so the step leaves no mark, and its sound is asked with the nature `BRIDGE` (`0x70`), the stone group, in place of the water's.
  It finds the building by itself, the first static of flag `0x10` in the chain of the anchor that the cell (3563, 1336) points to, and reads the triggers' table without `0x634150`.
  **Seen**: the hero's step on the cell (3565, 1330) asked the nature `0xA0` in the state 1 and `0x70` in the state 2 (docs/re/evidence/drawing.md, "The drained basin of 55,20").
- No record of the Vampiress's tree (nor the starts of six more trees) names a cell of the dungeon's sectors 29,72 and 30,72 apart from those sectors' own `Init` and `Enter`, so how a hero comes into them in play is not found.

## The footprints

A creature's step leaves a print on sand and on snow and a ripple on the two waters, a flat picture kept in one of 64 slots of the world and drawn at the head of the lists' walk.
The addresses and the numbers below are the code's; what they make on the screen is a **hypothesis** until frames of the running original bear it out ("What frames must settle" at the section's end), and what the data shows is marked **confirmed**.

**The step.**
`0x639080(creature's id, its place, its heading, the foot's point)` is called by the creature's animation step (`0x5941A0`, at `0x5984BB` to `0x598740`) at each of the walk's step moments.
Those are the two feet's (the bones `Bip01 R Foot` and `Bip01 L Foot`, 36 and 37 of the names' table `0x8E7200`) and, for a model that has them, the two hands' (2 and 1), as docs/re/sound.md, "The other creatures' footsteps", reads them.
- The place is the creature's own (`+0x18`: the sector, `x` and `y` in world units, the floor), not the bone's: the bone's point is used only by the fire of the set 23 and of the Big Demon (docs/re/sound.md, "Footsteps by the ground").
- The heading is the creature's direction (`+0x70`) as an angle on the screen (`0x450680`): the direction through the cells' projection, then `atan2(−y, x)` in degrees, 0° to the right and 90° up.
- A creature in the air (`+0x1F4` bit `0x200000`) and the Daemon in 1094's form (`0x691260`: the sound manager's record of the type 9 while its `+0xAF49` is set) never reach the step.
  Their moments play the wings' sound alone, the feet's without asking for the bones, the hands' where the model has them (**seen** for the Daemon moving in her form, four wing beats a loop and no step: docs/re/sound.md, "The other creatures' footsteps").
- Each call lays at most one picture, so a walker lays one at each foot's moment and a four-legged model one at each of its four.

**Who lays one.**
- The Big Demon (the type 53) and a player's hero of `+0x1FC` bit 1 make their fire 878 and no footprint (`0x63913D`, `0x63918C`).
- After the footstep's sound the step asks the type (`0x426480`, at `0x6397E9`): a type of the `Creature.pak` class 4, the horses, lays one; any other lays none where its `items.pak` flags (`+0x00`) hold bit `0x4000`, or where its `Creature.pak` class is 11, and one otherwise.
- **Confirmed** on the tables: bit `0x4000` is bit `0x40` of the record's class byte, set in 73 creature types, all named `TYPE_NATURE_` (512 to 600, the animals), nine of them the horses of the class 4; the class 11, the ghosts' (docs/re/fight.md, "The archers"), has 12 types.
  So of the 473 creature types of `Creature.pak` 397 pass, the Big Demon among them, which makes its fire instead, and the 64 animals that are no horses and the 12 of the class 11 lay none.
- Nothing asks whose creature it is, how far it is or whether it is on the screen: every creature whose animation step runs lays them, the hero as any other.

**What it lays**, by the nature of the cell under the creature (`+0x1F & 0xF0`; the switch at `0x6392AE`, byte table `0x639AB0`, jump table `0x639A9C`):

| Nature | The picture |
|---|---|
| `DESERT` (`0x10`) | `FOOTSTEPDESERT.TGA`, one print |
| `ARCTIC` (`0x20`) | `FOOTSTEPSNOW.TGA`, one print |
| `SUMPF` (`0x50`) | `FOOTSTEPSWAMP.TGA`, one print |
| `WATERA` (`0x90`), `WATERB` (`0xA0`) | `footstepWaterA_01.tga` to `05`, a ripple of five frames |
| any other | none |

- A picture is the number of its name in `Texture.pak` (`0x6569C0`, `0x657360`: the name's hashes, whatever its case, `0x6614C0`), 0 for a name the pak does not hold; a step with the number 0 and no ripple lays nothing (`0x639822`).
- **Confirmed** on the installation's files: `PAK/texture.pak` holds `footstepdesert` and `footstepsnow`, 32 × 32 texels, and `footstepwatera_01` to `05` and `footstepwaterb_01` to `05`, 64 × 64; no pak holds a swamp's print, and `Sacred.exe` names the `B` ripples nowhere.
  So both waters take the `A` ripples, the `B` series is never drawn, and a step on a swamp lays nothing.
- The two prints are one shape in two colours (**confirmed** on the textures): an upright oval sole of 16 × 27 texels in the texture's middle (the columns 8 to 23, the rows 1 to 27), with neither toes nor a heel, so that it reads alike for either foot and either way round; its alpha is 255 over the sole and falls at its rim alone, so a print covers the ground under it.
  The ripples' frames are faint: their alphas reach 136 to 238 and average 6 to 19 over a frame.
- The bytes `+0xF7` and `+0xF8` of the sector's record choose no picture: the step reads the cell's liquid material only to leave the ripple out on a drained cell (the material 13, docs/re/sound.md, "Footprints"; "The liquid cells" above).
- On a bridge over the water the step still lays the ripple, at the deck's height, unless cleared by the drained basin of sector 55,20: `0x639687` switches the sound's nature to `BRIDGE` without clearing the five `footstepWaterA` ripple textures (`0x6397A3`, docs/re/sound.md, "Footsteps by the ground" and "Footprints").
  **Seen**: walking across a bridge over `WATERA` in sector 52,40 kept all five ripple textures populated at `0x6397C7` (docs/re/evidence/sound.md, "Water ripples kept on a bridge over WATERA").
- On a building's floor the nature is still the ground's: the step takes the cell of the sector's own grid (`+0x6C`) by the place's `x` and `y` (`0x6390AE`–`0x6390F2`), never a floor's grid, and reads the floor's byte only for the height the print lies at (`0x639853`–`0x639913`: the floor's `+0x33` times 28 over the floor's layer).
- Where a creature can step on them (**confirmed** on the sector files, the cells whose low nibble is neither 1 nor 2, docs/02 §5.2): 948,560 cells of `DESERT` in 583 sectors, 66,399 of `ARCTIC` in 106, 186,090 of `WATERA` in 866 and 8,891 of `WATERB` in 50, of which 9,812 and 368 pass the bridge's test, and 494 of `SUMPF` in 9.

**The slots.**
The world (`0xAD3560`) holds 64 slots of `0xCC` bytes from its `+0x842C`:

| Offset | Field |
|---|---|
| `+0x00` | the flags: bit 0 in use, bit 4 a ripple; the step writes 1 for a print and `0x11` for a ripple |
| `+0x04` | a print's picture |
| `+0x08` | a ripple's pictures, up to eight, the unused 0 |
| `+0x28` | a ripple's frame, a float from 0 |
| `+0x2C`, `+0x30` | its point on the screen at zoom 1, two integers |
| `+0x34` | the creature's cell: the sector, the global cell's `x` and `y`, the floor |
| `+0x44` | the frames' count at its making (`0xCD7A50`, which the render thread's timer raises by one a frame, `0x641520`) |
| `+0x48` | its four vertices, written at each draw |
| `+0xC8` | the heading, a float in degrees |

- The step takes the first slot not in use, else the slot of the smallest count, the oldest (`0x639917` to `0x63993B`), and fills it (`0x41EA30` a print, `0x41EAF0` a ripple).
- It sets bit `0x10` of the cell's flags (`+0x1E`), which no cell of the files holds (docs/02 §5.2): the cell holds a footprint.
- The point, which the fill writes (`+0x2C`, `+0x30`; `0x41EA30`, `0x41EAF0`): `x' = 48·(x − y)/53.66563` and `y' = 24·(x + y)/53.66563 − h`, each truncated toward 0 (`0x84A1F4`), `(x, y)` the creature's place (**confirmed** by code).
  - The fill takes the place's `x` and `y` through the iso plane's projection `0x622620` (at `0x41EA97`, `0x41EB89`), which maps those two alone and copies the third, here the place's floor number, unread (`0x622620`–`0x622659`); the fill itself takes `h` from the second (`0x41EAB2`, `0x41EBA5`).
  - `h` is the fill's second argument, the height that the step finds the creature standing at (`0x639853`–`0x639913`): the ground's at the place (`0x636520` on the layer 0), or on a building's floor the height on the floor's layer plus the floor's `+0x33` times 28 (docs/re/movement.md, "The height"), the ground's where no building's floor is found at the place's cell.
  - So the point is where the creature's own origin is drawn: on the bed of a water, on the deck of a bridge.
- A save holds the 64 slots (`0x41EF70`, from `0x63B580`), and a load gives each the count of its moment, a full life again.

**The draw.**
- The rows' walk (`0x62AE90`, at `0x62B7FF`) appends each cell it passes whose flags hold bit `0x10` and whose nature is `DESERT`, `ARCTIC`, `WATERA` or `WATERB` to a vector of the view (`+0x86884`, entries of 16 bytes, emptied before the rows, `0x6325A9`).
  `SUMPF` is not among the four: a swamp's print would be kept in a slot and never drawn, were its picture in the pak.
- The lists' walk (`0x62FF60`, at `0x6300DD` to `0x630136`) calls `0x639B50` for each cell of the vector before its first list, after the world's render has turned the depth test on (`0x63289D`).
- `0x639B50` walks the slots from the first and hands the first one whose cell (`x` and `y` alone, `0x41EBF0`) is the cell's to the slot's draw (`0x41EC20`), in use or not, and no other: one slot a cell a frame.
  Where no slot holds the cell it clears the cell's bit `0x10`.
- The slot's draw makes a quad of four vertices already on the screen (`XYZRHW`, the depth 0, a diffuse colour and a texture's corner each; a strip of two triangles):
  - its corners `(p, q)` are `(±17, ±17)`, the texture's `u` 0 at `p` −17 and 1 at 17, its `v` 0 at `q` −17 and 1 at 17;
  - 24 is taken from each `q`, so that the square of 34 lies from 7 to 41 ahead of the point, its middle 24 ahead and the texture's top edge the far one;
  - it is turned by `a`, the heading less 90°, and flattened by half: `X = p·cos a + (q − 24)·sin a` to the right and `Y = ((q − 24)·cos a − p·sin a)/2` down the screen, so a creature heading up the screen has the square above its point, the texture's left on its left, and one heading right has it to the right;
  - set at the slot's point less the camera's (`0xAD7998`, `0xAD799C`: the view's `+0x14` and `+0x18` with the weather's jolt, taken from the screen's middle (512, 384)), and scaled about the screen's middle by the zoom (`+0xB60`).
- So the picture is a square of 34 pixels across the screen and 17 down it at zoom 1 when the creature heads along a screen's axis: a square lying flat on the ground, of the side `34·√(5/8)` = 26.88 world units (half a cell's side and a little).
  Its middle lies `24·√(5/8)` = 18.97 world units ahead of the creature's place along the square's own axis, at the one height of that place, the ground's slope not taken.
  A print's sole takes 17 by 28.7 of the square's 34 by 34, 13.4 world units across and 22.7 along, the same for every creature, and a ripple is drawn into the same square.
- The turn is the direction's angle on the screen used as an angle on the ground: for a creature facing `(dx, dy)` on the grid the square's axis lies along `(3dx − dy, 3dy − dx)` and its right side along `(dx − 3dy, 3dx − dy)`.
  That is the creature's own direction along the screen's four axes, and between them it leans toward the screen's level, by 18.4° for one that walks along a grid's axis and by 19.5° at the most.
- The bits 2 and 4 of the flags would move the square 6 to the creature's left or right (`0x41EDE6`, `0x41EDF5`), and nothing sets them: both feet's prints lie on the creature's own line.
- The colour of all four corners is the light at the slot's point (`0x41B510`, docs/re/daynight.md, "The light"): white by day, the night's and the dungeons' light else; its alpha is 255 through its life.
- The states (`0x643430`): the blending on (`4`); a print blended by its alpha (`SRCALPHA`, `INVSRCALPHA`); a ripple's alpha added to the frame (`SRCALPHA`, `ONE`, the flag `0x10`); the filter as the liquids' pass left it, linear (`0x800`).
  The depth test is on, which every vertex passes at its depth 0 (**hypothesis**: the depth's write is off, as the frame's start set it, `0x632560`, since a print written at the depth 0 would hide the models drawn after it).
- A ripple draws the picture of its frame's whole part, and after each draw its frame grows by seven times the frame's time (`0x41EF29`: the timer's `+0x0C`, the smoothed real time of a frame): five pictures in 0.71 s, then the slot is free (the frame at 8, or at a picture of 0).

**The life.**
- At a slot's draw, once more than 500 frames have been counted since its making, its bit 0 is cleared (`0x41EC49`), after which it is drawn that one frame more: a print stands 500 frames of the render thread, 8.3 s at 60 frames a second and twice that at 30, with no fade, and is gone at once.
- Nothing else ends a print: one whose cell is off the screen, or behind another slot of its cell, keeps its slot until the step takes it as the oldest.

**One a cell.**
As the draw takes the first slot that names a cell and stops, of two slots that name one cell only the one that comes first among the 64 is drawn, and only it ages; the other waits, whether the first is still in use or not, until the step takes the first for another cell.
- A print that waited is by then mostly past its 500 frames: it shows for a single frame and ends.
- A ripple that waited plays its five frames then, late and behind the walker, as its frame did not move on while it waited: where the first ripple ended and the next step elsewhere took its slot, some 0.7 s after its own step.
- The slots fill from the first, so it is mostly the later step into a cell that waits.

A running Seraphim crosses five and a half cells a second (294 world units, docs/re/movement.md, "The speed"), so most of her steps fall in a cell of their own, and a slow walker's one or two a cell (**estimate**: the clips' lengths between two steps are not measured).

**The swamp.**
A step on `SUMPF` shows nothing, twice over: the pak holds no `FOOTSTEPSWAMP.TGA`, so no slot is taken, and the rows' walk appends no cell of that nature.

**What frames must settle** (the hero walking over sand, snow, a swamp and through the start's pond):
- the print's size, place and turn as computed: 34 by 17 pixels at zoom 1, ahead of the walker's point, and askew on a walk along a grid's axis;
- its life, 500 frames whatever the frame rate, and its end without a fade;
- one print a cell, and the late ripples behind a walker in the water;
- the ripple over the water's surface and under the walker, brighter for being added, and whether one shows about a bridge's deck, whose sprites the lists draw over it;
- nothing on a swamp, and the same prints behind an NPC or a monster as behind the hero, none behind an animal or a ghost;
- the night's light on a print.

Places for them (**confirmed** on the sector files, every cell one a creature can step on): the start sector 50,39 has 76 such cells of `WATERA`, 17 of them under the bridge's test, as the row of the global cells (3214 to 3227, 2536), and two of `SUMPF`, (3251, 2551) and (3251, 2552).
The nearest snow is in sector 49,44, about the cell (3150, 2830), and the nearest sand in sector 50,51, about (3250, 3300).

## Buildings: masks and layers

A cell whose flags (`+0x1E`) have bit 0 set belongs to a building: for such a cell `0x62AE90` asks `0x6354D0` for the building's object, which follows the cell's two signed offsets at `+0x1C` and `+0x1D` (the "offsets of the parent object" of docs/02 §5.2) to the cell that holds it.
The building's trigger (the object's `+0x27`) selects a 16-byte record of a table of the world (`+0x268` of the object at `+0x04` of the view), whose word at `+0x0A` is a mask of one bit, the building's current state.
The table holds the records of `Triggers.PAK` as the file has them, which `0x638570` loads (docs/02 §5.5): the word is 1 in every record of the file, and `cTrigger::setState` (`0x415F00`) and `cTrigger::resetState` (`0x416280`) set and clear its bits.

- A static in such a cell is appended only when its mask (`+0x2B`, read as a word: 0 or one bit of 1 to 16) equals that state, if its type has bit `0x4` or `0x800000` (lists 0, 2 and 4) whatever its flags, or if it has flag `0x8` (list 3); the other statics of list 3, and the statics of cells outside buildings, are appended whatever their mask (`0x62BAD0`).
  A mask of 0 equals no state: the 3,804 miniatures in the world's buildings' cells, all of mask 0 and without the flag, are never drawn (the slabs under the ends of the start's monastery chapel's stairs among them), and the 115 sprites of list 0 there without the flag, all of mask 1, only in the state 1.
- The world's dynamic objects of the cell's own chain, layer 0, are drawn on every cell, a building's too, whatever its state.
  Before them, when the layer that `0x416570` gives, the index of the lowest bit of the state (bit 0, layer 0; bit 1, layer 1; …), is not 0, the walk takes the objects of the building's floor of that number at the cell (`0x6354D0` for the floor, `0x634C50` for its cell); when the building's object has flag `0x400`, an open building (below), those of every floor of the building, whatever the state.

**Open buildings**: 253 of the 1,245 reachable buildings (253 of the 1,246 flag-`0x10` records of `Static.PAK +0x08`, docs/02 §5.5) have flag `0x400`, 252 of two floors and one of one (**confirmed** on the sector files).
By the parts in the cells that point to them (236 of the 253; no cell points to the other 17), 229 are the walls and towers of the castles, by the editor names of their parts the curtain walls `Waldburg1_*` and the crenellated towers `Wb_turm1_*` (over sectors 9 to 65 across and 20 to 55 down, 22 of the 253 in sector 45,52 alone).
Their floor 1 is the inside at the wall's foot, whose part of mask 2 is a single bush (`Busch 1`, in 227 of them); their floor 2 is the wall walk or the tower's top, whose parts of mask 4 repeat the shell's of mask 1, so that the wall looks alike from outside and from its walk.
None of them has a roof among its parts, while the 46 towers of the set `Wb_turm2_*`, which lack the flag, have theirs (`Wb_turm2_Dach_oben`).
One more is a gate of one floor (sector 55,20, `GATE_RAND_*`, `GATE_TUER_*`), and 6 have no part of flag `0x8` in their cells.
So the flag marks a building open to the sky: what stands on its upper floor, a guard on the wall walk or an archer on a tower, shows to a hero outside, whatever the hero's state of the building.
Of the sixty-odd functions that look up a building or its object (`0x6354D0`, `0x635440`, `0x635E50`), two test the flag: the row walk above, and the cursor's point (`0x616AD0`, docs/re/movement.md, "The cursor's point"), which takes every floor of such a building besides the ground.
The changes of the states (`0x5FCCB0`), the objects' drawing (`0x62FF60`), the liquid cells' draw (`0x62E410`) and the creatures' movement do not.
On the cells of these buildings the start scripts place 3 chests of layer 0 and nothing of layer 1 or above (the same in all 10 start trees), so the flag shows only once creatures walk on the walls.

The state is the building's exterior (with its roof) while the hero is outside, and the client changes it as the local player's hero walks in and out (**confirmed** by code; docs/re/movement.md, "Changing layers").
It goes to 2 as the hero steps onto an entrance of the building and goes onto its inside, back to 1 as it steps onto an exit and comes out onto the ground, and to `1 << n` as it climbs to the building's layer `n`.
This is how the original hides a roof and shows the rooms and their furniture: at the chapel of the start, as the hero passes its doorway, not on its stairs.
A script's `SetTriggerState` of a cell writes the state too, the last change standing, and a save keeps it: the land's banners turn so, between a green banner of the state 1 and a dark one of the state 2 (**seen**: docs/re/netscript.md, "Order traps").
The cells' bit 1, a settlement's ground (docs/02 §5.2), does not change the state: the client's event as the hero's cell gains or loses it (`0x594011`) is the sound manager's (9, `0xCC`), by which the hero remarks on coming into a settlement (docs/re/sound.md, "The hero's comments").

While the hero is outside, the original draws layer 0 of every building, so the furniture of layers 1 and above does not show.

The statics agree (**confirmed**): in building cells, those flagged `0x8` of mask 1 are the buildings' shells (the 53 parts of the start's monastery chapel, by their editor names), those of masks 2, 4, 8 and 16 their rooms' furniture (candles, benches, plates, beds in the chapel): 9,224 and 48,942 statics over the world.
A building's state is 1 while the hero is outside: the file's value, and the exits' (above).
The parts of mask 2 include the rooms cut open: the pub of sector 50,40 has its shell as `TH_PUB_0_*` (mask 1) and its ground floor, floor boards, bar and inner walls as `TH_PUB_1_*` (mask 2, by their editor names), and every cell of a building points to one anchor cell through its offsets (the pub's 12 × 11 cells to the cell of `TH_PUB_1_BODEN`, its floor).

**An object's layer** (**confirmed** by code, and **seen** where marked).
An object made by `sdk_CREATE` (`0x5FBA40`) takes the floor of the building at its place where the place's floor byte (`+0x0C`) is not 0, else the ground.
Then and at each move the object manager's move (`0x5FCCB0`) keeps a layer other than the ground's only while the new place's ground cell is a building's (its flags' bit 0, `0x634EC0`), and else puts the object on the ground, whatever floor's grid lies over the cell.
In the start scripts' 2,096 placements at a cell, 653 objects and one NPC carry a layer of 1 to 4, and 649 of them stand on cells of a building (bit 0), against 45 of the 1,442 of layer 0.
Besides that, a creature changes level at the entrances, the exits, the stairs and the teleports (creatures alone, `0x426610`), and on the ground a building's mass puts any object but the effects' types (`0x300` to `0x39C`) on its floor 1 where that is walkable (docs/re/movement.md, "Changing layers").
So no creature stands on a floor at a cell outside its building's cells: the garden north-east of the chapel, whose cells (3233 to 3246, 2502 to 2509) are no building's but lie under the grid of the monastery's floor 1, holds its creatures on the ground, where they show whatever the monastery's state.
**Seen**: black mages (267) placed in the garden north-east of the chapel or inside the south door stood on the ground and showed while the Seraphim was outside, moving onto floor 1 only at an entrance, whereas mages on floor 1 stayed hidden behind the closed doorway (docs/re/evidence/drawing.md, "Black mages about the monastery's floor").
Those on floor 1 stood idle for 60 s with no cast (**hypothesis**: no straight line leads from the floor to her on the ground).
A creature's symbol (a champion's or a boss's) is drawn by its own draw after its model (`cCreature_render`, `0x599910`, at `0x599F1F`–`0x59A0BE`; docs/re/fight.md, "The health rings"), so a creature that the walk leaves out shows none; the effects that a creature makes lie on its layer (docs/re/effects.md, "Where in the frame").

An NPC that a script sends somewhere takes the layer of the level it walks on, onto the building's inside at its entrance and out at an exit as the hero does (`0x5FCCB0`, docs/re/movement.md), and keeps it where it stops.

## Depth

`0x62FF60` draws a list's sprites piece by piece.
For a sprite whose type (the `items.pak` record's `+0x00` as a u32) has bit `0x200`, it switches two render states of the engine's state table (`0x100` and `0x1`, the depth write and the depth test: `0x643470` sets `D3DRS_ZWRITEENABLE` and `D3DRS_ZENABLE` for them) on.
It gives each of the quad's four vertices the depth that `0x6288A0` computes from the vertex's screen y and a height: the static's byte at `+0x33` (Static.PAK) times 28.
`0x6288A0` returns the depth of the point at that screen y lying that high above the ground (docs/02 §5.3), so the quad lies in a horizontal plane at that height: what stands below it is hidden, what stands above shows.
For every other sprite the two states are off and the depth is 0: it is drawn over what is there, in the order of its list.

In the game data 47 types carry bit `0x200`, with 220 drawn objects in the whole world; by their editor names they are the floors of towers' and houses' upper storeys.
Their types lack bit `0x4`, so the floors go to list 3, among the sprites by their rows.
Every floor's object belongs to its building's part of its storey ("Buildings: masks and layers"), 203 parts in all, and lies in the first rows of the part: the first floor of a part 2 rows after the part's first (the median; 0 to 51).
So the client draws nearly all of a part's sprites after its floor, 7,664 of the 8,121 sprites and miniatures of those parts, the floors aside, and draws them over the floor whole.
4,205 of them reach further down the screen than half a cell below their cell's point on the floor, which the floor's plane, nearer there than their cells, would hide in a depth test: the four beds by the left wall of the house of sector 52,39 by 24 to 49 pixels, its carpet by 128, the top of its art at its cell's point on the floor.
So do 574 of the 1,356 shadows drawn with them (entries of kind `0x11`, below).
At the front edge of that house's floor, the sprite of the front wall that stays without the roof is drawn after the cabinet there and covers the strip at the cabinet's bottom.

`0x6288A0` returns `(2 · zoom · (200 − y · 400/768) − h / sin(atan ½) + b) / 3100 + 0.002` for the screen's `y` and the height `h`, where `b` is the renderer's `+0x970AC`, set by `0x624A00` to `√(1200² + 600²) + 600`.
That matches the depth of the models' own projection (`ortho(±267, ±200, −600, 2500)` under the view of `0x6284E0`, which looks down at atan(1/2) from 1,200 units back and 600 up) of the point at that height in the models' frame.
So the plane is at `h` units of the models' height: `+0x33` 4, 112 units, lies 192 pixels above the ground at zoom 1 (a unit of height `768/400 · 2/√5` pixels, 1.72).
The 220 floors' `+0x33` are 4 (126 of them), 5 (39), 8 (34), 6, 7, 12, 14, 16 and 21.
A building's floor objects (its static of flag `0x10`'s children, docs/re/movement.md) carry the same byte across the 1,245 buildings reachable through `0x6354D0` (**confirmed** on `Static.PAK`): 0 for every floor 1, 0 (66) or 3 to 14 (518, mostly 3 and 4) for floor 2, 0 (1) or 8 to 28 (35) for floor 3, and 0 (1) or 21 (1) for floor 4.
The grids of a building's floors lie at one place (the two floors of the house of sector 52,39 at (3328, 2519)), so the cells of floor 2 lie over those of floor 1.
A creature on a building's floor stands at its floor object's height, `+0x33 · 28` units, above the second heights of the floor's grid, so the floor's plane does not hide it (**confirmed** by code; docs/re/movement.md, "The height").

The other states of that table (`0x643470`, the engine's switch of Direct3D 7 states, through `IDirect3DDevice7::SetRenderState` and `SetTextureStageState` at `+0x50` and `+0x94` of the device's table): `8` and `0x10` make the source and destination blend factors `ONE` (else `SRCALPHA` and `INVSRCALPHA`).
`0x40` sets the depth function `GREATER` (else `LESSEQUAL`; only `cGranny::renderShadowFake`, `0x4073B0`, sets it, for a second pass of a model's fake shadow).
`0x800` enables the linear filter of both texture stages (else point), `0x2` culls counter-clockwise faces (else none), `0x4` enables alpha blending, `0x20` lighting, and `0x4000` the alpha test.

## Blending

The device's setup (`0x643190`) puts the alpha test's reference at `0x40` and its function at `GREATER`, turns the alpha blending on and the alpha test off.
Before a sprite's pieces `0x62FF60` turns the lighting and the culling off, the blend factors to `SRCALPHA` and `INVSRCALPHA`, the filter to point and the alpha test on (`0x630367`…`0x6303AA`); after them, the depth states and the alpha test off again (`0x63098F`…`0x6309B0`).
So the original drops a sprite's texels of alpha 64 or less, the atlases' 4-bit alphas 0 to 3 (`MIXnnnn.444`, docs/02 §3.3), and blends the rest by their alpha over what is drawn, in the order of its lists, a texel to a pixel at zoom 1.
A miniature (`0x630F2C`…) is blended by its alpha too, without the test, which the sprite's path leaves off; it is filtered linearly while the zoom is over 1.2, else by point (`0x630F5B`, and `0x62F321` for one of a liquid cell, `0x62E410`).
The zoom is the world view's float at `+0xB60`, which the two setters of the zoom (`0x628130` and `0x628310`) keep within 0.5 to 2 and which scales the projection, 2 the widest view (docs/02 §5.3, docs/re/ai.md); so the miniatures are filtered linearly in the wider views, where a texel of the art covers less than 5/6 of a pixel, and by point at 1.2 and closer.
The ground takes the same switch: `0x62AE90` sets the state `0x800` by the same test against 1.2 at the head of each row, before the row's quads (`0x62AF32`; docs/02 §5.4).
Direct3D 7 has no sRGB formats or states (Direct3D 9 brought `SRGBTEXTURE` and `SRGBWRITEENABLE`): so the original's linear filter mixes the texels' stored values, and its stages' `MODULATE` and its blending take them and the frame's values as they are.
**Seen** in the big demon's illusion, whose added light is that of its texture filtered by the stored values within 3 in 100 on the mean, and not that of its texture filtered by the texels' light (docs/re/effects.md, "The big demon's illusion").

## The miniatures

Miniatures (`Static.PAK +0x08` bit `0x20`, flags `& 0x290` clear) are queued by `0x62AE90` as entries of kind 2 into list 0 (type bit `0x4`, or the liquid cells' vector `0xAD7848` in a liquid cell), list 4 (type bit `0x800000`) or list 3, with no check of `DETAILLEVEL` (`0x182EE78`).
Only two functions draw miniatures, with identical code: `0x62FF60` (`0x630A37`–`0x631175`) for the five draw lists and `0x62E410` (`0x62EE07`–`0x62F545`) for the liquid cells' vector.
Both look up the static record (`0x635E50`), its `Items.pak` record (`0x425EA0`) and its type's 256 × 256 atlas (`items.pak +0x04`, through `0x65ED90`), and convert the unsigned bytes `+0x2E`, `+0x2F` and `+0x30` to floats.
The anchor on screen is `sx = (entry.x − 512) / zoom + 512` and `sy = (entry.y − 384) / zoom + 384`, where `zoom` is the view's float at `+0xB60`.

**Still miniatures** (`Static.PAK +0x08` bit `0x40` clear; `0x630CAA`–`0x630D83`, `0x62F075`–`0x62F14E`):
- Local corners are `(0, 0)`, `(s, 0)`, `(0, s)`, `(s, s)` for `s = +0x30` pixels at zoom 1, with no rotation.
- Texture coordinates are `u0 = x / 256`, `v0 = y / 256`, `u1 = (x + s) / 256`, `v1 = (y + s) / 256` for `x = +0x2E` and `y = +0x2F` (`0x89208C` = `1 / 256`), with no UV inset (`0x81CA30` is called only for sprites).

**Animated miniatures** (`Static.PAK +0x08` bit `0x40` set; `0x630ADB`–`0x630CA5`, `0x62EEAE`–`0x62F070`):
- The five bytes `+0x2E`…`+0x32` are `cols`, `rows`, `rot`, `timing` and `frames` (unsigned `u8`).
- Frame dimensions are computed in floating point: `cell_w = 256.0 / float(cols)` and `cell_h = 256.0 / float(rows)` (`0x8907B8` = `256.0`).
- Local corners before rotation are `(0, 0)`, `(cell_w, 0)`, `(0, cell_h)`, `(cell_w, cell_h)`.
- When `rot != 0` (`0x630B45`–`0x630B8C`, `0x62EF18`–`0x62EF5F`), each corner `(x, y)` rotates about `(0, 0)` by `a = float(rot) · (2π / 256)` (`0x892130` = `0.024543693`): `x' = x·cos a + y·sin a`, `y' = y·cos a − x·sin a`.
- **Frame clock** (`0x630B8E`–`0x630BF8`, `0x62EF61`–`0x62EFC3`): reads the render timer (`0x6413E0`), whose 64-bit `QueryPerformanceCounter` tick (`+0x10`) updates every rendered frame regardless of pause (`0x641520`), and computes `t_ms = (qpc_now · 1000) / qpc_freq` in signed 64-bit arithmetic (`0x84A2D0`, `0x84A220`).
- The upper 32 bits of `t_ms` are discarded, the low 32 bits shift left by 2 (`t4 = (t_ms mod 2^32) << 2`, wrapping modulo `2^32`, every `2^30` ms or about 12.43 days), and unsigned 32-bit division yields `q = t4 / (timing · cols)` and `phase = q % 1000` (`0..=999`).
- The integer frame index is `frame = (phase · frames) / 1000` (exact multiply-shift by `0x10624DD3`), giving a cycle of `250 · timing · cols` ms (2,000 ms for `4 × 4` with `timing = 2`, 1,000 ms for `2 × 2` with `timing = 2`, 500 ms for `2 × 2` with `timing = 1`).
- No per-object phase offset enters the calculation, so all animated miniatures with the same `(cols, timing, frames)` step in lockstep.
- **UVs** (`0x630BFA`–`0x630C5B`, `0x62EFC5`–`0x62F026`): integer grid indices `col = frame % cols` and `row = frame / cols` (`IDIV`) convert to floats to give `u0 = float(col) · cell_w / 256`, `v0 = float(row) · cell_h / 256`, `u1 = u0 + cell_w / 256`, `v1 = v0 + cell_h / 256`, with no UV inset.
- **Edge cases**: `cols == 0` or `timing == 0` is unguarded and traps on integer `DIV` by `timing · cols == 0` (`cols == 0` also gives `+Inf` for `cell_w` and traps on `IDIV`).
  `rows == 0` is unguarded and gives `+Inf` for `cell_h` (no integer division uses `rows`), producing `NaN` for `v0` when `row == 0` and `+Inf` for the bottom vertices' `y`.
  `frames == 0` and `frames == 1` both evaluate to `frame = 0` without trapping, drawing cell `(0, 0)` still.
  `frame` is never clamped to `cols · rows`, though `phase ≤ 999` and `frames ≤ 255` keep `frame < frames`; only `frames > cols · rows` can produce `row ≥ rows` (`v0 ≥ 1.0`, wrapped by Direct3D's default address mode).

**Draw, lighting and data:**
- Each corner `(x', y')` maps to `(sx + x' / zoom, sy + y' / zoom)` (`0x630D9B`–`0x630DC2`), and the quad is culled against `[0, 1024] × [0, 768]` with margin `m = cell_w / zoom` (`s / zoom` for still; `0x630DC4`–`0x630E2E`).
- A type with bit `0x20000` registers a light at `(trunc(static.x + cell_w / 2), trunc(static.y + cell_h / 2))` (`0x630C6D`–`0x630CA5`; `s / 2` for still), keeps white vertices, and draws its `PARTICLE_GLOW01` quad expanded by `m` on every side by night or in a dungeon (docs/re/daynight.md, "The glows").
- Other miniatures take vertex lighting from `0x41B510` at each corner by night or in a dungeon, and white otherwise (`0x630EB0`–`0x630F13`).
- Both passes draw a 4-vertex `D3DPT_TRIANGLESTRIP` (FVF `0x1C4`), alpha-blended (`SRCALPHA`, `INVSRCALPHA`), depth test, depth write and alpha test off, linear-filtered only when `zoom > 1.2` ("Blending" above), and never read `DETAILLEVEL` (`0x182EE78`), so animated miniatures keep running at `DETAILLEVEL` 0 too.
- **Confirmed** on `Static.PAK` and `Items.pak`: 2,835 of the 445,943 flag-`0x20` miniatures carry flag `0x40` (none carries `0x40` without `0x20` or with `0x290`), across 10 templates and 10 atlases (all 256 × 256).
  Every record has `rot = 0`, `frames = cols · rows` and non-zero parameters: 2,818 have `(4, 4, 0, 2, 16)` (2,635 light sources of bit `0x20000`, types 1053–1055), 14 have `(2, 2, 0, 2, 4)`, and 3 have `(2, 2, 0, 1, 4)`.
  Thirteen carry type bit `0x4` (list 0, types 1038, 1039 and 1050), nine of them in `WATERA` or `WATERB` cells (`0x62E410`), and none carries `0x800000`, `0x10` or `0x10000`.

## Animated sprites

Regular static sprites (`mixed.pak`, entry kind 1 or `0x11`) animate independently of miniatures through identical code in `0x62FF60` (`0x630290`–`0x630365`) and `0x62E410` (`0x62E672`–`0x62E740`).
`0x62AE90` does not inspect `Items.pak +0x2C`, `+0x30` or flag `0x40000`.
The `mixed.pak` sprite accessors (`0x41FF90`, `0x41FFB0`) have no other callers in the binary, and static sprites use no UV scrolling or separate FX spawning for animation.

- **Clock**: reads real-time milliseconds from `0x6413E0` on the global `cTimer` (`0xCD7A4C`), whose `QueryPerformanceCounter` snapshot (`0x641520`, called at `0x60E439`, `0x60E72C`, `0x7570E1`, `0x757165`) updates once per rendered frame without checking the pause byte `*timer`.
  Only the fixed-rate video-capture flag `0x17E7F50` (`0x66EAF0`) substitutes a fixed 24 fps step.
  `0x6413E0` returns `t_ms = (u32)(*(i64*)(timer + 0x10) * 1000 / *(i64*)(timer + 0x20))` using `QueryPerformanceFrequency` (fallback 1,000), so animated sprites keep running while the game is paused, with no per-object phase offset.
- **Gate**: tests `*(u16*)(item + 0x2C) > 1` (`frames`) and reads `*(u8*)(item + 0x30)` (`delay`, in 10 ms units).
  It does not test `Items.pak +0x00` bit `0x40000`, though on file bit `0x40000` matches `+0x2C > 1` 1:1 (90 types; none has `+0x2C == 1` or `+0x30 != 0` with `+0x2C <= 1`).
- **Frame selection**: computes `period_ms = (i32)(delay * frames * 10)`, `frame = (((i32)t_ms % period_ms) * frames) / period_ms` with signed 32-bit division, and `sprite = *(u32*)(item + 0x10) + frame`.
  For non-negative `t_ms` this steps once every `delay * 10` ms across `0..frames - 1`; `delay == 0` would divide by zero (never 0 on file).
- **Render states and bounds** (`0x630365`–`0x630730`): identical to still sprites — alpha test `GREATER` 64, point filter, `SRCALPHA`/`INVSRCALPHA`, depth off unless `0x200`, night vertex tinting, and shadow pass when `0x10000`.
  Each frame's `mixed.pak` pieces are placed at `static.(x, y) + piece.rect` without applying `dx, dy` (`0x630479`–`0x6304DF`).
  On file, 44 of the 90 types (including 24 of the 30 `WAFA_*` types) vary bounding box and piece rectangles from frame to frame.
- **World census** (**confirmed** on `Items.pak` and `Static.PAK`): 90 item types, 76 placed, 9,480 instances in all (every instance has `Static.PAK` flags `0x0` and mask 1):

| Family | Item IDs | Types (placed) | Instances | `frames` (`+0x2C`) | `delay` (`+0x30`) | `Items.pak` flags |
|---|---|---:|---:|---:|---:|---|
| `WAFA_*` waterfalls | `15531`–`15560` | 30 (30) | 6,559 | 50 | 10 (27), 15 (`15540`, `15550`, `15560`) | `0x00040009` (26, list 3), `0x0004000D` (`15556`–`15559`, list 0) |
| `BasaltRiss*` lava cracks | `15497`–`15509` | 13 (13) | 2,556 | 6 | 20 | `0x0004000D` (list 0) |
| `Lavastromrand*` lava banks | `15510`–`15524` (excl. `15513`, `15523`) | 13 (13) | 196 | 4 | 20 | `0x0004000D` (list 0) |
| `OrcBanner01`–`10` | `15487`–`15496` | 10 (10) | 94 | 20 | 10 | `0x00050009` (list 3, shadow) |
| Gibbets and scarecrows | `10306`, `10332`–`10337`, `10409`–`10410` | 9 (7) | 56 | 8 | 29–32 | `0x00040009` (list 3) |
| `Fountain01` | `10407` | 1 (1) | 17 | 3 | 32 | `0x00040009` (list 3) |
| `Corpse01`–`09` | `10398`–`10406` | 9 (2: `10405`, `10406`) | 2 | 5–11 | 32 | `0x00040009` (list 3) |
| `ELEMENTARHOLDER_04A`–`04E` | `15526`–`15530` | 5 (0) | 0 | 7 | 20 | `0x0004000D` (list 0) |

## The statics' shadows

The shadows are not painted into the sprites: the trees' and the bushes' sprites have no half-transparent texels.
The world view's constructor (`0x624430`) loads `SHADOW_TREE00.TGA` (`texture.pak` record 14942, 512 × 512, black, its alpha up to 187 and 170 for all but 16 texels) into `+0x97070` of the view, a grid of 16 × 16 cells of 32 × 32 texels, 144 of them holding a silhouette (trees, bushes, posts, fences, rocks, round and oblong blobs).
It fills a table at `+0x30` with the texture coordinates of each cell's top-left corner, `(column / 16, row / 16)` for cell `16 · row + column`.

`0x62AE90` appends an entry of kind 8 to list 1 for every static whose type has bit `0x10000` (`items.pak +0x00` as a u32), that lacks flag `0x800`, whose mask is 1, while `DETAILLEVEL` is 1 or more (`0x62BA03`).
It does so before it tests the building's state or looks for the static's sprite, so the static need not be drawn, and a static of a liquid cell sends its shadow to list 1 too.
A sprite of such a type with a mask of 2 or more, the buildings' furniture, goes to its list as an entry of kind `0x11` instead of 1 (docs/02 §6.1): drawn with its building's part.

`0x62FF60` draws an entry of kind 8 with `0x631EB0` at the entry's screen position, the static's position, the sprite's top-left corner (`0x6301FF`); for an entry of kind `0x11` it draws the shadow the same way right before the sprite (`0x63025B`); `0x62E410` does the same for the entries of the liquid cells.
`0x631EB0` draws one strip of four vertices (FVF `0x1C4`: a transformed position, a diffuse and a specular colour, one pair of texture coordinates) from the static's type's fields (docs/02 §6.1).
Those fields are the cell `c` (`+0x5B`), the foot `(2·dx, 2·dy)` from the halves at `+0x5D` and `+0x5F`, the shape (`+0x63`) and the size `s` (`+0x64`), all in pixels at zoom 1 from the static's position, scaled by the zoom about the screen's centre.
Its top-left and top-right corners lie at `2dy − s`, from `2dx − s` to `2dx + s` for the shape 0 and from `2dx` to `2dx + 2s` for any other, the shadow leaning up and to the right; its bottom-left and bottom-right corners at `2dy`, from `2dx − s` to `2dx + s`.
The four corners take the cell's corners of the atlas in the same order, so the whole cell stretches over the quad.
The depth test and the depth write are off, the blending `SRCALPHA` and `INVSRCALPHA`, the filter linear (`0x643430` with `0x100`, `1`, `8`, `0x10` off and `0x800` on), and the alpha test as the list pass leaves it between two sprites, off.
The quad taking the atlas cell's corners under the linear filter, a shadow's edges take in half a texel of the neighbouring cells.
Of the 144, 20 border a neighbour whose texels along their shared edge have an alpha, of at most 34, which a shadow of theirs so takes in along that edge (**confirmed** on the texture's data).
Every vertex is white with an alpha of `255 − N` (`0x41B9E0`), `N` the night's level (docs/re/daynight.md): the shadows fade out over the dusk, are gone by night and come back over the dawn, in a dungeon too, where `N` follows the clock as well.

On the data: 2,043 types have the bit, 1,635 of them leaning and 408 rectangles (docs/02 §6.1); 356,356 statics are of those types, 347,123 of them of mask 1 and 9,232 of a mask of 2 or more; 6,195 have flag `0x800`.
In the starting sector 50,39, 267 statics carry a shadow: bushes, fences, benches, beds, posts, braziers, trees, rocks, chairs, chandeliers.

## The trees about the heroes

As `0x62FF60` draws a sprite whose type has bit `0x10` (4,544 types: the 4,533 of type 25, the trees, and 11 floors of type 29), it fades the vertices of each piece that lie near the points of a list at `+0x96B3C` of the renderer (`+0x96FEC` of them, records of 12 bytes: the point's x and y on the screen as two i16, a counter that each faded vertex raises, and a float `k`).
For a vertex within `R / zoom` of a point across and down, `d` is its distance to the point (an integer square root of `dx² + dy²`), `t = min(d · zoom / R, 1)`, and the vertex's alpha becomes `G · (1 − k) + (255 − G) · t`, truncated (`0x630761` to `0x6307B4`).
That gives `G · (1 − k)` at the point and `255 − k · G` from `R / zoom` on to the edge of that box, whose corners lie `√2 · R / zoom` from the point, while a vertex outside the box keeps the alpha 255 its colour was given (`0x630576`, `0x630602`).
So while `k` is 0 a tree goes transparent about the point and stays whole away from it; once `k` has risen (below) it stays `k · G` short of whole up to the box's edge, and steps to whole there.
`R` and `G` are the floats at `0xAD4DF0` and `0xAD4DF4`, the balance keys `TransSize` and `TransValu`: `Balance.bin` holds them, 190.0 and 50.0 (docs/02 §6.3), so a tree is at an alpha of 50 out of 255 at the hero and whole 190 pixels from it at zoom 1.
The list is emptied before the rows (`0x6325C8`) and filled as `0x62E410` and `0x62FF60` pass the creatures on the screen, each at the middle of its rectangle there (`0x44CF20`, the chooser's, docs/re/cursor.md), with `k` 0 and its counter 0 (`0x631644`, `0x631654`).
It holds 99 points, not 100 (**hypothesis** until seen): the count stops at 99 (`0x631665`, `0x62FA08`), so each creature past the 99th is written into the hundredth record, which no loop reads.
A creature adds a point where it is (`0x631485` to `0x6315EA`, **confirmed** by code):

- the local player's hero (an object of id up to 16 that is the local player's, `0x7D84A0`);
- a horse (`0x4266F0`: its creature's record's class 4) whose `+0x1EC`, its rider, is the local player;
- a creature whose master (`+0x251`) is the local player, of the flags `0x104` of `+0x1F4`, found in the list of 9-byte records at `+0x39C` of `0x603E30`'s object (**confirmed**: all followers — hired, summoned, raised, saved — whereas the portraits' column is gated separately by byte `+8`, `keep`; docs/re/ai.md, "Followers");
- a creature hostile to the local player (`0x549000`: the player's AI state not 9 and its action not 6, its `+0x4D8` not 0, and the sides' hostility) that holds a ranged weapon in a hand (`0x54A2A0`);
- or a creature that fights: the AI's state 4 or 8 with a target at `+0x104`, or the action 3 or 5 or the AI's state 11 or 6 with one at `+0x158`, the test of a fight that the followers' dismissal makes (docs/re/ai.md).

So a tree fades about the creatures drawn before it in the frame, not about one drawn after it, and a vertex within the boxes of two points takes the alpha of the later one in the list, the points' order of drawing, and raises the counters of both.

`k` is not 0 for long (`0x62FF60`'s path of a sprite from `0x630400` to `0x630A2A`, **confirmed** by code; **seen**: docs/re/evidence/drawing.md, "The crown's fade over the Dwarf at 4134,2656" and "The spruces of 3476,2784 probed for k").
The sprite's place and its pieces' corners are scaled by the zoom about the screen's middle, 512 and 384 (the floats at `0x8906FC` and `0x8909F0`), and each piece is tested against the screen, 1,024 × 768 (`0x8906F4`, `0x892040`), before anything else: a piece wholly off it is neither drawn nor faded nor counted (`0x6304E6` to `0x63053C`, which skip to the loop's end at `0x63095E`).
Of a sprite of a type of bit `0x10`, each corner of a piece on the screen that lies in a point's box takes its alpha and raises that point's counter (`0x6307BB`); the type is tested inside the pieces' loop (`0x63061D`) and decides only whether a piece's corners fade.
After the last piece the loop (`0x630976`) runs into the batch's flush and the states' reset (`0x63097C` to `0x6309B0`), and from there, with no test of the type, into the update (`0x6309B5` to `0x630A2A`).
Every point whose counter is not 0 takes `k += counter / (4 × the sprite's pieces)`, the pieces counted whole, on the screen or not, and `k` over 0.8 is set to 0.8, the float at `0x890820` (**confirmed** on its bytes, `0x3F4CCCCD`).
So `k` rises after every sprite of the lists that `0x62FF60` draws, an entry of kind 1 or `0x11` whatever its type, a bush, a wall or a rock as well as a tree, not after the fading ones alone; the miniatures, the shadows of kind 8 and the objects take other paths, which leave it alone.
`k` (`+0x96B44` of the renderer) is written only where a point is added and in this update, and in `0x62E410`'s copies of both (`0x62F9F7`, `0x62ED85`), whose update follows each sprite that function draws in the same way.
A sprite of no pieces would divide by 0 there, as `0x630468` sends it to the flush at once, but none gets so far: a sprite of `mixed.pak` without pieces has no array of them either (`0x41FA30` resizes its empty vector to 0, which allocates nothing, `0x420680`, `0x420E90`), so `0x41FFB0` answers 0 and `0x630361` leaves the sprite before its states.
The counter is set to 0 with `k` as its point is added and only raised after, never cleared in the frame; it counts only corners on the screen while the divisor counts every piece, so `k` depends on what the original's 1,024 × 768 screen holds.
The sprite that first fades about a point fades with `k` 0, and `k` takes at once the share of all its corners, on the screen or not, that lay in the box; each later sprite of `n` pieces adds the corners faded about the point so far over `4n`, so that four corners in the box bring `k` to 0.8 by the first later sprite of one piece, or by at most eight later sprites of ten pieces.
So wherever other sprites lie between the first tree to fade about a point and the next, `k` reaches 0.8 within a few of them, and the next tree fades with a `k` short of 0.8 only where the first barely grazes the box or the next follows it straight in the order of drawing (**confirmed**; **seen**: docs/re/evidence/drawing.md, "The spruces of 3476,2784 probed for k").
At 0.8 a tree fades to `(1 − k) · G` at the point, 9 out of 255 (9.9999994 with the float 0.8, which `_ftol`, `0x84A1F4`, truncates), and to `255 − k · G` from `R / zoom` on to the box's edge, 214 at the 53 bits that docs/01 §7 gives the render thread and 215 in single precision, against 255 just outside the box.

Where the boxes of two points overlap, the hole about the earlier is so cut off along the later one's box, a straight line across the crowns.
**Seen**: the crown of the tree west of the statue at 3236,2532 of 50,39 faded about a wolf behind it, and with the wolf at 3230,2536 behind the Seraphim, the bush in front of it faded about it (docs/re/evidence/drawing.md, "A tree faded about a wolf at the statue of 50,39").
**Seen**: the Dwarf among several overlapping spruces, their crowns fading about him (docs/re/evidence/drawing.md, "The spruces of 3476,2784 under the first probes").
`0x62ED85` lies in `0x62E410`, which runs only while the liquid cells' vector holds entries (`0x632887`), so only in a frame with a liquid cell's objects on the screen.
`0x6309B5` has no way in but the end of a sprite's pieces' loop and `0x630468`, on the one path that fades the crowns (`TransSize` is read in `0x62FF60` and `0x62E410` alone), so that every sprite with pieces passes it (**confirmed**; **seen**: docs/re/evidence/drawing.md, "The crown's fade over the Dwarf at 4134,2656").
**Seen**: over the Dwarf at 4134,2656, the first fading crown faded 93 corners with `k` 0 (alphas 73 to 113, a veil over his figure with no hole) and raised `k` to 0.60, with `0x6309B5` reached after every sprite (docs/re/evidence/drawing.md, "The crown's fade over the Dwarf at 4134,2656").
So the crown is the first fading sprite about his point and fades with `k` 0, and its corners about him hold 73 to 113 of alpha, which each piece blends across its texels, all above the alpha test's 64: its leaves lie over his whole figure at some 0.29 to 0.44 of their own alpha and no texel about him is dropped, no hole (**confirmed** by the alphas and by the frames).
With `k` 0 a corner's alpha is 64 or less within 13 pixels of the point alone, and the pieces' corners lie up to 64 pixels apart, so the first sprite about a point opens a hole only where one of its corners lies that near, and is elsewhere a veil over the hero whose least alpha is 50 to some 98 by where its corners fall.
The sprites after it, with `k` at its cap of 0.8, drop their texels within some 50 pixels (**estimate**, by the rule above and the pieces' spacing).
**Seen**: at the spruces of 3476,2784, a grazing first spruce (2 corners, `k` 0) raised `k` through intermediate sprites to 0.32 for the next spruce before the hero (54 corners, a veil) and to 0.8 from the third on (docs/re/evidence/drawing.md, "The spruces of 3476,2784 probed for k").
So where a point's first sprite barely grazes its box, the next fades with a `k` well short of the cap and lies over the hero as a veil (**confirmed**).
**Seen**: the Dwarf under the branches of the spruce before him (docs/re/evidence/drawing.md, "The Dwarf under the spruce before him").
Type 25 holds the walls of the buildings' shells too (`KLOSTER_KAPELLE01_0U1_*`), which fade the same way.
For a hero behind the other sprites the client does nothing (**confirmed** by code): the sprites' path of `0x62FF60` (and of `0x62E410`, the same code) tests the hero's place nowhere else, and reads the points' places at `+0x96B3C` only for a type of bit `0x10` (their counters and `k` after every sprite, above).
A sprite of any other type, a building's part of type 9 such as the chapel's tower, is neither faded nor skipped nor moved in the order for the hero: drawn after the hero, it hides it.
No model is drawn as a silhouette or an outline: none of the 24 modes of a model's draw (`0x44A9D0`) sets the depth function `GREATER` or the stencil, which the shadows alone use (`0x4073B0`, `0x406FF0`), and nothing after the lists draws the hero again.
`0x41F7F0` draws there eight models that cross the map on straight paths at height 240, with their shadows on the plane of height 0 ("A flyer's shadow" below): the weather's crows (513) and bats (514), whose maker `0x41F400` lies beside it (**confirmed**; **seen**: docs/re/weather.md, "The butterflies and the birds"; docs/re/evidence/drawing.md, "The fliers over the camera in 51,51").
The types of bit `0x800000` (list 4) always cover the hero, and a building's levels show by its state alone (`0x62AE90`).

**The effects under a faded tree** (**confirmed** by code, and **seen** where marked): the FX objects of the hero's cell are drawn right after the hero, in its cell ("The effects among the creatures" below), so before every sprite of a later row.
A tree of a later row faded about the hero is then blended over them texel by texel by its faded alpha, the texels of an alpha of 64 or less dropped ("Blending").
So each pixel of the faded crown before an effect takes `a·L + (1 − a)·F`, `a` the texel's faded alpha, `L` its colour and `F` the frame under it with the effects added, which the frame's 8 bits hold to 255 at each blend.
However many flames crowd there, they are dimmed by `1 − a` and the leaves' own colour lies over them; only in the hole about the point, where the test drops the texels, do they show whole.
**Seen**: the Mage's fire spiral, a tree's crown before her, a ring of flames grey and dim under the crown's leaves, its bright pixels only through their gaps, and the Mage whole within it (docs/re/evidence/drawing.md, "The Mage's fire spiral under a crown").
The crown dims an effect before it by the share that its fade lets through at its pixel, whatever the effect's depth before the hero.
**Seen**: the Dwarf's level-up sparks held at 4134,2658 and laid on a grid 300 units before him keep, on the screen's right of him, the share that the crown's fade about his point with `k` 0 lets through, within 0.06 from 20 to 180 pixels off the point (docs/re/evidence/effects.md, "The level-up's sparks moved before the Dwarf").
So his late sparks shed some quarter less light there than with no crown over him (docs/re/effects.md, "The level-up's sparks").
**Seen**: the Seraphim's two sights of her 21 held at her hands keep 0.69 of their light lifted clear of the crown when moved 300 units toward the viewer, clear of her body, at 4133,2657, where the crown lies over her whole figure, and 1.00 at 4133,2660, under no crown (docs/re/evidence/effects.md, "The Seraphim's puffs and the crown"; docs/re/effects.md, "The puffs and the crown, measured").

## The models

The world's dynamic objects (the creatures, the start script's objects) are entries of the same draw lists.
After a cell's chain of statics, the "wobj" walk of `0x62AE90` takes the objects of its building's floor that the state shows (of every floor for an open building, flag `0x400`), if any, then those of the cell's own chain, layer 0 (above), and appends each as an entry of kind 0 with the object's index.
It walks each chain twice (**confirmed** by code: `0x62C337` … `0x62C633` every floor of an open building, `0x62C74E` … `0x62CA88` the floor the state shows, `0x62CAEB` … `0x62CF0E` the cell's own chain):

- The first pass takes the objects that are no FX objects (`0x4280B0`: the type's category, `items.pak +0x2E`, is not 12), each to list 3 (the vector at `+0x96AF4` of the view), or in a liquid cell to the liquid cells' vector (above).
- The second takes the FX objects alone: one of a type of the flag `0x800000` (`0x4280F0`, bit 23 of `items.pak +0x00`) to list 4; one of the flag `0x4` (`0x4280D0`) to list 0, on a building's floor only while the object's floor (its position's byte `+0x24`, docs/re/movement.md) is 0, else to list 3; any other to list 3.

So in a cell every FX object of list 3 is drawn after the cell's other objects, whatever the chain's order.
In `Items.pak`, of the 210 FX types (docs/re/effects.md, "The FX objects"), three have the flag `0x800000`, the smoke class's variants 1 to 3 over chimneys and braziers (771, 810, 811, flags `0x801002`), and five the flag `0x4`, the five of kind 6 on the ground (779, the marks; 795; 903, a blow's splashes; 907, a body's puddle; 918, a summoning's pentagram).
None has both, and of the other types only statics of category 1 have either (kinds 9, 12, 13, 25 and 29).
So the chimneys' smokes lie over every sprite and model of the other lists, and the ground's five under the statics' shadows, the underlays of list 2 and every sprite and model of lists 3 and 4, among the underlays of list 0 by their rows.
`0x62FF60` walks the five lists in order (the vectors from `+0x96AD0`, 12 bytes apart) and draws an entry of kind 0 by calling the object's own draw (its virtual function at `+0x14`), in its place among the list's sprites; an entry of the kind `0x20`, a hidden stash's, is its blink (docs/re/containers.md, "The hidden stashes").
So a model is drawn after every sprite of an earlier row and of an earlier cell of its row, and after its cell's statics; the sprites, without the depth test, cover a model drawn before them whole and lie whole under one drawn after them.

The states of a model's own draw (**confirmed** by code, and **seen** where marked): `cGranny::render` (`0x405C90`) turns on, through the engine's switch (`0x643430`, the states above), the depth test (`1`, `ZENABLE`), the lighting (`0x20`), the culling of counter-clockwise faces (`2`), and the alpha blending (`4`) with `SRCALPHA` and `INVSRCALPHA` (`8` and `0x10` off).
It also sets the depth function `LESSEQUAL` (`0x40` off), the linear filter (`0x800`) and the alpha test (`0x4000`), which it turns off again after the model.
The depth write (`0x100`, `ZWRITEENABLE`) is on, unless the top bit of its last argument asks for it off; the rest of that argument, when not 0, names a second texture, which the second stage blends over the first by its own alpha (`0x20000`).
The first texture stage modulates the texture's alpha by the diffuse's (`0x2000`, which the device's setup turns on, `0x643190`).
**Seen**: at the models' draw calls (`DrawIndexedPrimitiveStrided`, `0x4061BC`), the device holds alpha test `GREATER` 64, blending `SRCALPHA`/`INVSRCALPHA`, depth test and write `LESSEQUAL`, counter-clockwise culling, and linear stage-0 texture × diffuse without mipmaps (docs/re/evidence/drawing.md, "The models' draw calls' device states").
The second stage is off and vertex format `0x112` has no colour of its own, taking the material's diffuse alpha 1 from the lighting.
So the original drops a model's texels of alpha 64 or less, filtered linearly, and blends the rest by their alpha over what is drawn, while writing their depth.
Among themselves the models are ordered by that depth test alone, which the sprites, writing no depth, leave as it is: of two models, the one drawn after shows only where it is the nearer, whether a sprite is drawn between them or not.
`0x405C90` hands the device each of a model's rendering states' own matrix as the world transform (`SetTransform` at `0x405F02`), or that matrix times `cGranny`'s `+0xC` (`0x405EF1`, its branch at `0x405EE6`).
That matrix is the identity: Granny's states hold the vertices posed in the world, the model's place and turn in them.
**Seen**: every state of a frame, two creatures' and their worn and held items', had its matrix's flag 1 at `0x405ECA` and the identity at `0x405EFA`, the product's branch never taken (docs/re/evidence/effects.md, "The models' states' world transforms").
**Seen**: the blacksmith at (3253, 2867) shows his apron cut to a strip under the belt where its texture holds alpha 0 (docs/02 §4.6; docs/re/evidence/drawing.md, "The blacksmith's apron at 3253,2867").

A script's object is in the list of its own cell, wherever its model is drawn (**confirmed** by code, and **seen** where marked):

- `CreateObj`'s handler (`0x485C10`) puts the object at its `0x04` cell's centre, and with a floor there `sdk_CREATE` (`0x5FBA40`) sets its layer (`+0x2C`) to that floor's record (`0x6354D0`, `0x4498F0`); `0x5FCCB0` then chains it into the list of the cell at its position on its layer (the cell's `+0x08`, the next object at the object's `+0x30`), which the walk above takes.
- The same handler, for an object with a model and a world position `0x20`, takes the object's height `h` at its cell's centre on its layer in units of the models' height (`0x449950`: the layer's cell's second heights times 2.5, plus the floor's `+0x33` times 28).
  It turns the models' vector `(0, 2h, 0)` into the grid's plane (`0x623AD0`), `1.92 · h` world units along x and along y, and sets `+0xCC`, `+0xD0` to `0x20` plus those and `+0xD4` to `h`, with the object's flag `0x800000`.
  The ground's height at `0x20` is never read, so the point shows on the screen where `0x20` at height 0 does: a raised doorway's `0x20`, on the ground up the screen from it (docs/02 §7.3), so brings its leaf into the doorway.
- `cObject3D`'s draw (`0x44B230`), at its first with the model loaded and the flag set, clears the flag and takes the point for the model's position (the `cGranny`'s `+0x88`) when it lies within 200 of the object's position in the models' frame (`0x6239C0`, the larger of the two axes) for a door (category 10, `0x428130`) or a chest (category 4, `0x428440`), or within 1,000 for any other.
  Otherwise the model stays at the object's position (`0x44D520`).
  None of the 1,132 doors of the Seraphim's tree comes near 200 (**estimate**).

**Seen**: a floor-2 door's closed leaf draws whole in its doorway at its `+0xCC`/`+0xD0` point after its cell's back-wall sprites, though its model's root stands in an earlier cell (docs/re/evidence/drawing.md, "The floor-2 door of 272,2379").
Not read: a sector whose record lacks bit 16 of `+0x30` (`0x634840`) makes the object without a position, so that a raised door's point would fail the test and its leaf stand at its cell; and which events run `0x44D520` again (the opening does not seem to: the open leaf stays hinged at its jamb).

**The effects among the creatures** (**confirmed** by code unless marked):

- An FX object is a dynamic object of its cell's chain like a creature, and the list draws it by its own draw: its system's draw is a virtual function of its class (`0x5A9C50`, from the table at `0x8919B0`), so the whole system, every particle wherever it flies, is drawn at the object's place in the list's order.
- `0x5FCCB0`, which every move of an object runs, chains the object into its new cell's list at its head (the object's `+0x30` the cell's `+0x08` before it, the cell's `+0x08` the object): in a cell, the object moved last is drawn first.
- An effect that follows a creature (the fire skin at its bearer, the systems of the flag `0x200`) is moved after it, at its own update (**hypothesis** for the order of the two updates in the frame), so it heads the cell's chain; but the walk takes a cell's FX objects after its other objects ("The models" above), so it is drawn after the creature.
  The move is `0x5AA480` (`cObjectFX::updateWorldPositionFromOwner` by its log line), which the FX object's update (`0x5A6680`, run at the object's update `0x5A6210` and at its draw `0x5A9C50`) runs for a system of the flag `0x200` or `0x400000` (**confirmed** by code).
  It takes the object out of its cell's list (`0x5FC8B0`), and `0x5FDE80` gives it the place of its bearer, or of the object that carries the bearer (the flag `0x400` and `+0x2C`, `0x449920`), and chains it at the head of that cell's list.
  So the object lies in its bearer's cell whatever the order of the two updates, save in a frame where the bearer has stepped into another cell since the object's last update (**hypothesis**: a frame at most).
  Its billboards are depth tested and write no depth (`0x761B00`): the creature's model, drawn before them and its depth written, hides each flame behind its surface, and a flame before the surface lies over it.
- **Why her body lies over her flames** (**confirmed** by code; docs/re/effects.md, "The fire skin"): the fire skin follows its bearer at its root and bears its flames within ± (15, 15, 0) of that place in the models' frame, each a billboard standing on its foot (the flag `0x80`).
  `0x761B00` lays a billboard's four corners in the camera's plane through its particle (the matrix's rows facing the camera, then the particle's place added), so a flame's whole quad lies at its particle's depth: within about 13 units of the root's, the 15 of the models' `y` coming 0.894 of itself along the line of sight (the view's rows, docs/re/cursor.md).
  So each flame stands in a plane through a point under her body, about her root; her model, drawn before it in the cell with its depth written, covers it wherever her body's front lies nearer, her legs and her body down their middle.
  Only where no texel of hers lies before a flame, about her outline and between her legs, does it show, with those of the spread born before her shins (**hypothesis** for how many show over them).
  The walk's drawing them after her and her body over them agree.
  An effect whose object lies in a later row than the creature, nearer the camera, is drawn after it and adds its flames over it where they are nearer.
- **Seen**: the Mage's legs and body, lava-skinned, lie over the flames of her fire skin (24) at her feet, only the flames about her outline showing, and the purgatory's fire about her, its object at her cell, likewise (docs/re/evidence/drawing.md, "The Mage's fire skin at her start").
- The level-up's sparks (`addExperience`'s 856 at the creature's place, docs/re/fight.md, "The hero's levels") lie over the creature that rises, as the walk draws the FX object 856 in its cell after it.
  **Seen**: the Seraphim rising a level at her start washed yellow all over by them, where a system drawn before her would show only about her outline (docs/re/evidence/drawing.md, "The level-up's sparks over the Seraphim").
- **No system behind its bearer** (**confirmed** by code, and **seen** where marked): the walk draws the FX objects of the bearer's cell after it, each of their quads at its own depth, so that a part nearer than the bearer's surface lies over the bearer and a part further back is hidden (the level-up's sparks above, the fire skin's flames).
  **Seen**: as the lit band of the Seraphim's holy shield (22) passed before her, its wavy blue light lay over her legs and body, lighting them (docs/re/evidence/drawing.md, "The holy shield over the Seraphim").
  A system whose FX object lies in another cell than its bearer's, a later row's or an earlier one's, is drawn in the order of its own cell.
- **The effects that draw a model about their bearers** (**confirmed** by code, and **seen** where marked): the systems of the flag `0x200` that follow a creature at its bone 0 and draw a Granny model are FX objects of list 3 (their types' flags `0x2` alone) in their bearer's cell, so the walk draws them after the bearer, as it draws the billboards above.
  They are the Dark Elf's wards (883, 870; docs/re/effects.md, "The Dark Elf's wards"), the Dwarf's burrowing's dome (1152; docs/re/effects.md, "The Dwarf's burrowing") and his war cry's ghosts (1023; docs/re/effects.md, "The Dwarf's war cry").
  Their models' draws turn the depth test on (`LESSEQUAL`), the depth write off and the culling of counter-clockwise faces on: `0x40D310`, unlit and added, for the wards, the ghosts and the dome's second pass, and `0x40D060`, lit and laid over by its alpha, for the dome's first.
  So each model's faces nearer than its bearer's surface lie over the bearer and those behind it are hidden, as a billboard's quads are: the Dark Elf stands inside his ward, its near arcs over his body and its far ones behind it, and the Dwarf inside his dome.
  A creature drawn after the model, of a later row or of a later cell of the row, covers it whole where its texels lie, the model having written no depth; one drawn before it, of an earlier row or cell or of the bearer's own cell, hides the model's faces behind its own surface.
  **Seen**: one band of the Dark Elf's ward passes behind his legs and the next adds over them (docs/re/evidence/effects.md, "The Dark Elf's ward in the maintainer's frame"; docs/re/effects.md, "The Dark Elf's wards"); the dome and the ghosts are not seen so.
- **The effects at a creature, by their depth test** (**confirmed** by code; the states of each draw by `0x643430`'s state 1, the depth test, and `0x100`, its write): every one below is an FX object of list 3, drawn after the creatures of its cell, its depth never written; they fall in two kinds.
  - Tested, each quad at its own depth, so that a creature's texels before a quad cover it and the quad covers those behind it: the holy light's column, bands, symbol, glow and sparks (`0x781100`), the purgatory's column, glow and flames (`0x776390`), and the chain lightning's segments and first glow (`0x77DB20`).
    Also tested: the chain lightning's impact sparks and glow (`0x77E3A0`, the glow's depth argument 1 pushed at `0x77E44D`), the healing's sparks (`0x774120`, billboards of `0x761B00`), the ground poison's puffs (`0x778D10`, billboards) and the summoning's two flares (`0x769FC0`, the depth argument 1 of `0x762E10` at `0x76A3CA` and `0x76A403`).
  - Not tested, so over every texel that the order drew before them, the creature standing at their place whole, and under what a later cell or row draws: the lightning's bolts and glow (`0x77D000`), the light strikes' strike and glow (769, 783, 818 and 825; docs/re/effects.md, "The light strikes") and the summoning's triangles and bolts (`0x76A162`).
  **Seen** of the arts 15, 23 and 33 on a goblin warrior: the holy light's column over its arm and side, white over them; the purgatory's flames over half its body, which shows dark between them; the chain lightning's impact glow blue over its head and body (docs/re/evidence/drawing.md, "The arts 15, 23 and 33 on a goblin warrior").
  The column and the flames lie over the goblin only where they stand nearer than its surface, as their depth test leaves them (**seen** for the column on a goblin held still: docs/re/evidence/drawing.md, "The holy light's column on a goblin held still").
  **Seen**: the column, the object 804, made at a goblin warrior's place, washed its torso white within the column's width, while its arm swung out and its head, at the column's edge, were drawn in their own brown over the column: the column covers the body only where its own surface lies nearer (docs/re/evidence/drawing.md, "The holy light's column on a goblin held still").
- Not read: the order of two creatures' updates within a frame.
- **Seen**: the puddles of eight wolves killed about the statue at 3236,2532 of 50,39 lay under the bushes' sprites about its foot (docs/re/evidence/drawing.md, "The wolves' puddles at the statue of 50,39").
- **Seen**: the plume of the brazier at 1556,5536 of 24,86 whole over the ledges of the rows nearer it, and the Seraphim, standing a row in front of it, with her head and hair over its foot (docs/re/evidence/drawing.md, "The braziers of 24,86").

## The models' turn

An object keeps its direction at `+0x70`, a vector on the grid's plane, and `0x44DBF0` turns its model by it: it takes the object's position and the position moved by the direction to the screen (`0x6239C0`, the cells' projection `48 (x − y)`, `24 (x + y)` pixels a cell, then back through the models' view).
It normalises their difference to `(a, b)` in the models' frame (`x` right on the screen, `y` toward the viewer) and sets the model's orientation (`GrannySetSequenceOrientationM`) to the rows `(a, b, 0)`, `(−b, a, 0)`, `(0, 0, 1)`: the model's `x` points along the direction.
It does so at once when the object has its model (`+0x14` bit 26), and the model's load (`0x44C330`, the object's virtual function at `+0x28`, which its first draw calls) does it again from `+0x70`.
A vector of no length (**confirmed** by code, **seen**: docs/re/arts.md, "The maker's turn"): `0x44DBF0` writes it as the direction all the same, tests nothing, and the difference of the two points on the screen, below 1e-7 long, becomes `(0, 0)` (`0x44DCBE` to `0x44DCE5`), so that the rows are `(0, 0, 0)`, `(0, 0, 0)` and `(0, 0, 1)`.
The Gladiator turned so by his 1014 made on himself was drawn whole and faced the screen's right, whatever he had faced before (docs/re/arts.md, "The maker's turn"); how the model's orientation comes of those rows is not read.
The mirror of the models' middle axis as the client loads them (docs/02 §4.1) does not show on the screen: a guard facing the viewer holds his sword in his right hand, on the screen's left (**confirmed**).
The view undoes it, not the turn (**confirmed** by code): the rows above and `0x653790`'s turns are rotations, their determinants 1, and so is the camera's matrix.
Direct3D's view space is left-handed, so the models' frame shows left-handed on the screen, its `x × y` pointing down, and a model mirrored in `y` in it shows as its right-handed file does (docs/re/effects.md, "The turns about the upright and the quads' sides").
The models' frame's `x` and `y` lie an eighth of a turn about the upright from the world's axes, the cells' (docs/re/effects.md, "The frames of the offsets about a point").

- A creature on the move turns by the vector of its step on the grid (`0x5941A0` through `0x44DD90`, at `0x5992A6`), so it faces where it goes.
- A heading in degrees (`0x44DDC0`, which `CreateNPC` and `CreateObj` call) is an angle on the screen: `(cos, sin)` of it, 0° to the right and 90° down, goes back through the inverse of the cells' projection (`0x622660`, the 2 × 2 matrix of `0x6239C0` inverted) into the grid's plane, so the model shows at that angle on the screen.
  Static initialisers set the matrix from the constants at `0x892048`, 53.66563 (a cell's side in world units), 48.0 and 24.0: `0x622580` the grid's `x` to `(48, 24) / 53.66563` on the screen, `0x6225B0` its `y` to `(−48, 24) / 53.66563`, and `0x6225F0` the inverse of the determinant, `1 / 0.8 = 1.25` (`0xAD7788`).
  So `0x622660` takes the screen's `(cos, sin)` to `1.25 · (0.447 cos + 0.894 sin, 0.894 sin − 0.447 cos)` on the grid, the direction `(cos + 2 sin, 2 sin − cos)`; the degrees become radians by the constant at `0x8909F8`, π/180.
- As the object manager makes an object (`0x5FB530`), it sends it the event `0x40` with the float at `+0x57` of its `items.pak` record (docs/02 §6.1) at the event's `+0x10` (`0x5FB726`).
  `cObject3D`'s receive (`0x44BCD0`) loads that float and turns it into its direction the same way, through `0x622660`: the angle on the screen an object faces until something turns it, −30° for the chests, barrels and book stands of the start scripts.
- `CreateObj`'s handler (`0x485C10`) turns the object by its heading only when it is above 0, so a script's object without one keeps its item's angle; `CreateNPC`'s takes a random heading without one (docs/02 §7.3).

**Seen**: chests with no heading (`chest.grn`'s −30°), heading 330, and heading 20 stand at those screen angles (docs/re/evidence/drawing.md, "The chests' headings in 50,39 and 50,40").

## The models' scale

**Confirmed** by code unless marked otherwise, and **seen** where marked.

A model is drawn at its own scale, `ModelDesc +0x470` (docs/02 §4.1), which Granny applies to the model's data as `cGrannyModelManager::getModel` (`0x411F50`) loads it, and to the motions of its slots as `getMotion` (`0x4118B0`) opens them; the gold piles are a third of their files' size, the Medusa 0.43 of hers.
`cGrannyModelManager::getModel` (`0x411F50`) adds `+0.1` per axis for `RING.GRN` (entry 1143; docs/02 §4.1).
The client sets that scale anew for 24 models of insects, slime worms, crabs and a few more as it loads its items table (`0x429950`), all of them 1.0 on file: the hornet is drawn at 0.33, its hunter at 0.43 and its queen at 0.53 of one mesh.
**Seen** beside the Gladiator at the zoom 1, against her height: the hornet queen 1.40 of it, the hunter about 1.0 (docs/re/evidence/drawing.md, "The hornets beside the Gladiator").
The world's draw adds no scale of its own: `cObject3D`'s draw (`0x44B230`) goes through `0x44A9D0` and its case `0x44A8C0` to `cGranny::render` (`0x405C90`), which hands Granny's rendering states to the device.
The model matrix of `cGranny` at `+0x0C` is set (`0x4021D0`) only by the interface's and portraits' code and by effects' systems for the models they draw (the gold arrow's turn and place, `0x7967B0`; the iceberg's, `0x78DD00`; set back to none after the draw), never by an object's own draw.
Granny skins from the bind pose, so a bone's own scale in the bind pose (the gold coins' 0.242 × 0.086 × 0.242, the potions' 0.063) does not change the size of a mesh at rest.

## The models' light

**Confirmed** by code unless marked otherwise, and **seen** where marked.

- **The light.** The world view's constructor (`cWorldView_ctor`, at `0x624825`) makes through the light manager (`0x642B90`) one light of the kind 1, Direct3D's directional light, white, its diffuse and specular the colour and its ambient 0.3 of it, of the priority 4, its handle at the renderer's `+0x97074`.
  It travels along `(1, −1, −3)/√11` in the models' frame (`x` right on the screen, `y` toward the viewer, `z` up; the constants 1, −1 and −3 at `0x89066C`, `0x89094C` and `0x89206C`, 11 at `0x892070`).
  So it comes from the left, from the viewer's side and from above: of the vector toward it, 0.30 points left, 0.30 toward the viewer along the ground and 0.90 up; on the screen, 0.30 left, 0.67 up and 0.67 out of the screen toward the viewer.
- **Its colour at each model.** Before drawing each object of the lists (an entry of kind 0, `0x631B59` … `0x631C51` in `0x62FF60`, and its mirror `0x62FDE9`/`0x62FE03` in `0x62E410`, creatures and FX objects among them), the drawing takes the world's colour `g` at the object's place on the ground.
  `0x41B3C0` takes its `+0x1C`, `+0x20` to the screen through `0x41B510` (`0x41B9D0` after it does nothing): white by day, the night's ramp by night, and the dungeons' grey ramp in a dungeon at any hour (docs/re/daynight.md, "The light").
  It gives that light (`0x642FD0`) diffuse and specular `g` and ambient `s·g`, with share `s` 0.8 or 0.3 for a type of the creatures' category (`items.pak +0x2E` 3, which includes heroes 1 to 9), pulsing under the cursor (docs/re/cursor.md, "The point, the size, the tint and the buttons"), and hands it to the device (`SetLight`).
  After the lists it makes it white again with the share 0.3 (`0x631C98`).
- **The material** is the light manager's default, which its set-up (`0x642910`) hands to the device once (`SetMaterial`): the diffuse 1, the ambient 0.7, the specular 1 of the power 30 and no emission.
  The manager holds four more, red, blue, yellow and one of (0.6, 0.6, 0.3) as diffuse and ambient; the one use of them found sets the last around the base model's draw (`0x44AA8E`) for overlay state 11 (raised dead's blood lines, `FX_BLOODLINES.TGA`; **confirmed**, docs/re/effects.md, "The light strikes"), then restores the default.
- **The device's states.** No push of the number of the device's own ambient (`D3DRENDERSTATE_AMBIENT`), of `NORMALIZENORMALS` or of `LOCALVIEWER` comes before a call of `SetRenderState`, so they keep Direct3D's defaults, 0, off and on (**hypothesis** for a state handed over in a register, as neither the engine's switch nor the device's set-up does).
  The device's set-up (`0x643190`) turns `COLORVERTEX` on, which lights a model's vertices, of no colour of their own (the format `0x112`), in the material's colours, and `0x405C90` turns the lighting on.
  The first texture stage's colour is the texel times the vertex's colour, `MODULATE`, Direct3D 7's default, which no state of the engine's switch (`0x643470`) changes to another operation (the device answered so at the models' draws, "The models" above); never twice it.
- **The sum.** So a model's vertex takes, by the fixed function, `min(1, 0.7·s·g + g·max(N·L, 0) + the systems' point lights)` in each channel (docs/re/effects.md, "The systems' Direct3D lights"), and its pixel the texel times that, in the frame's 8-bit values.
  Where a draw turns `SPECULARENABLE` on (the switch's `0x80`: the gold arrow, the iceberg), the device adds `g·(N·H)³⁰` after the texture.
  By day an object's face (`s` 0.8) shows its texel whole wherever `N·L` reaches 0.44, and 0.56 of it where it is turned from the light; a creature's face 0.21 of it in its shade, and the whole from `N·L` 0.79.
  By night or in a dungeon the colour `g` scales the light before the sum is clamped, so that a face lit enough still shows its texel whole: at the dungeons' brightest, `g` about 0.78, from `N·L` 0.72.
- **Seen**: the gold arrow, in the dungeons' grey of the Gladiator's start (sector 59,5), a saturated gold over all its faces, its broad face turned toward the viewer (176, 139, 29), 0.80 of its texel (221, 178, 38); the icebergs near white on their faces toward the left and pale blue-grey in their folds (docs/re/evidence/drawing.md, "The gold arrow and the icebergs").
- **Seen** by noon, the Seraphim at the zoom 0.5: her legs dark below the knees and lit on the thighs' tops, her boots grey (docs/re/evidence/drawing.md, "The Seraphim's legs by noon").
- The GOG installation runs the device through dgVoodoo 2 (`DDraw.dll`, `D3DImm.dll` and `dgVoodoo.conf` beside `Sacred.exe`), whose fixed function the frames show to light as above (**hypothesis** for how it takes a normal that a world matrix scales, which no model of the world has at rest, "The models' scale" above).

**The models drawn apart** (**confirmed** by code unless marked otherwise, and **seen** where marked).

- **The interface's items** are drawn by the orthographic item draw `0x40E9C0`, which hands a type of the effects' flag to `0x40F270` at a detail above 0 ("The models' effects" below).
  Its callers are the backpack's grid (`cInventoryEntry_render`, `0x5DC430`), the taskbar's weapon slots (`cUI_Taskbar2` through `0x6E29E0`), the equipment's slots (`cUI_Equipment`, `0x6B7700`), the cursor's item (`cMouse_renderCursor` through `0x6548A0`), and the tooltip's (`cUI_Tooltip` through `0x5C0A70`).
  It is also called by the quest book's circle (`0x6B1FF0`), the smith's window (`cUI_Blacksmith`, `0x6A33A0`), the lottery master's (`cUI_MasterLotto`, `0x6D49A0`) and the figures of `cUI_NetGranny`'s two other windows (below).
- The draw turns the lighting on only where its flags argument (its ninth) holds a bit other than 4 (`0x40EFEC`), and `0x40F270` does the same for its main pass (`0x40F270`'s effect and glow passes are unlit always); both turn it on again after.
  The backpack and the taskbar pass the object's `+0xB0` masked by `0xF00000`, the bits that name its second texture (docs/re/inventory.md), the cursor 4, and the others 0: so an item of the interface is drawn unlit unless its object has a second texture.
- Unlit, the device gives each vertex, whose format (`0x112`) holds no colour, the opaque white, and the first stage takes the texel times it (`MODULATE`): the item shows its texture's colours as they are, with no shade and no light of the day or the night, blended by its alpha (`SRCALPHA`, `INVSRCALPHA`).
- **Seen**: at the draws of `0x40E9C0` of the backpack, the equipment and the taskbar the device answered the lighting and the alpha test off, the blending `SRCALPHA`, `INVSRCALPHA`, the depth test and write on and the first stage the texture times the diffuse, while the world's light stood white with the ambient 0.3 (docs/re/evidence/drawing.md, "The interface's items' device states").
- The draw's states (`0x40EFD9`–`0x40F03C`, the engine's switch): the depth test and write on, `LESSEQUAL`, the culling of counter-clockwise faces, the blending `SRCALPHA`, `INVSRCALPHA` and the linear filter, with the lighting by its flags (above) and the second stage where the object names a second texture (`0x40F050`).
  After the model it turns the lighting on again and the second stage off (`0x40F20D`, `0x40F223`).
  `0x40F270` sets the same before its passes, but for the depth write, which each pass sets, and turns the specular off (`0x40F985`–`0x40F9D8`).
- Every rendering state of the model takes the type's texture (`items.pak +0x08`, `0x4262B0`) where the type has one, else its own (`0x40F0B5`–`0x40F0FA`; `0x40F270`'s main pass alike, `0x40FC2B`–`0x40FC69`).
- Neither draw switches the alpha test (the engine's state `0x4000`): they take it as they find it.
  No code of the interface switches it: its switches lie in the renderer's model draws (`0x405D33` to `0x40D622`, `0x4102BC`) and the world's pass (`0x62DD97` to `0x6309A9`) alone.
  The device's set-up leaves it off (`0x643190`, "Blending" above), and `cGranny::render` and the sprites' pass turn it off after their draws (`0x406203`, `0x6309A9`).
- The third orthographic draw, `0x40FDA0`, which `cUI_NetGranny`'s draw alone calls (`0x6F1FDD`, `0x6F202E`, `0x6F2153`), turns the alpha test on for its model, unlit and added (`ONE`, `ONE`), and hands the device its set-up's states again after it (`0x4105C4`, `0x6433F0`, which calls `0x643190`), the alpha test off.
- So an item of every window is blended by its alpha with no test: a texel of alpha 0 leaves what lies under it as it is, one of the alpha `a` lays `a` of itself over `1 − a` of it, the 4-bit alphas 17 to 51 among them, which the models' test drops (docs/02 §3.1; docs/re/inventory.md, "Drawing it (`cInventoryEntry_render`, `0x5DC430`)").
  **Seen** for the backpack's, the equipment's, the taskbar's and the cursor's items (docs/re/evidence/drawing.md, "The interface's items' device states"; docs/re/evidence/drawing.md, "The held sunglasses over two grounds").
  **Hypothesis**, strong, for the tooltip's, the quest book's, the smith's and the lottery master's, whose code switches nothing of it.
- The draw writes the depth wherever the model's faces lie, their texels of alpha 0 too, its rendering states in their order: a later state behind an earlier one does not show through the earlier one's transparent texels (**hypothesis** as to which items show it).
- **Seen**: the Seraphim's sunglasses 3208 held on the cursor over a white cloth and over a grey floor: of their 224 pixels where the two grounds differed by more than 40 levels, 76 kept their colour and 148 took 3 to 54 % of the grounds' difference, the most the 53 % that their texture's least alpha (119) leaves (docs/re/evidence/drawing.md, "The held sunglasses over two grounds").
- An item of a second texture is lit by the lights that the device holds then, the world's light made white with the share 0.3 after the lists (`0x631C98`, above), in a view of the world models' axes (`x` right, `y` toward the viewer, `z` up; the item draw's view as the device answered it), as the world's models are.
  No code was found that sets the bits 20 to 23 of an object's `+0xB0`, so that whether any item of a game of one player has one is open (**hypothesis**: none).
- **The choice of the hero's figures.** `cUI_NetGranny`'s draw (`0x6F1B30`) of each of the eight figures that `0x710270` makes (their `+0x53D` 1) sets the figures' own projection and view (`+0x5D4`, `+0x554`), makes two directional lights through the light manager (`0x6F1250` with 1, `0x642B90`), and lights or darkens the second.
  It draws the figure and its items lit by `cGranny::render` (`0x405C90`) or `renderComplex` (`0x406510`) by the type's flag, and takes the two lights away after (`0x6F1250` with 0, `0x642D90`).
  Their directions are given in the figures' world: `x` to the screen's right, `y` toward the camera, `z` up (docs/re/equipment.md, "The choice of the hero's figures").
  - The first (`+0x624`) has the colour (0.6, 0.9, 1.0) for its diffuse and its specular and 0.1 of it for its ambient (`0x642FD0` with the share 0.1), and travels along `(−1, 1, −2)/√6`.
    It comes from the right, from behind the figures and from above, so that it lights their tops and their right sides and leaves their fronts to the ambient alone, `0.7 · 0.1 · (0.6, 0.9, 1.0)`, 0.04 to 0.07 of their texels.
  - The second (`+0x628`) has the colour (0.65, 0.8, 1.0) and no ambient, travels along `(0, −1, −1)/√2`, from the camera's side and from above at 45°, and is multiplied by white for a figure whose draw's flag (its argument after the device) is set and by black for any other (`0x642FD0`).
    It lights the front of the figure under the cursor and of the chosen one alone, "lit in their colours" (docs/re/menus.md, "The choice of the hero").
  - The device's own ambient stays 0, the specular off, `COLORVERTEX` on, `LOCALVIEWER` on and `NORMALIZENORMALS` off, the material the light manager's default (above), and no other light is enabled.
  - So a vertex of a figure takes, by the fixed function, `min(1, 0.7·0.1·(0.6, 0.9, 1.0) + (0.6, 0.9, 1.0)·max(N·A, 0) + b·(0.65, 0.8, 1.0)·max(N·B, 0))` in each channel, `A` = `(1, −1, 2)/√6` and `B` = `(0, 1, 1)/√2` the vectors toward the lights, `b` 1 for the figure under the cursor or chosen and 0 for the others; its pixel the texel times that, in the frame's 8-bit values, with no specular.
  - **Seen**: at the draws of `0x405C90` on the choice the lights 0 and 1 alone enabled, with those colours, ambients and directions, the light 1 black at every figure but the one under the cursor; the lighting on and the states and material above; the view's eye 100 from the origin on the `+y` side (docs/re/evidence/drawing.md, "The lights of the hero's figures on the choice").
    The frames: the figures dark but for pale blue tops and edges, the Gladiator and the Dwarf, nearest the camera and of light textures, the most visible; the Seraphim under the cursor lit in her texture's colours.
  - The two other makers of `cUI_NetGranny` (`0x6FCDA0`, `0x705920`, their `+0x53F` 1 and `+0x53D` 0, two figures each at the screen's bottom right; **hypothesis**: windows of the network game) draw theirs through the item draw with the flags 1, lit, by two other lights of `0x6F1250`.
    Those lights are (1, 1, 0.9) along `(−1, −1, −2)/√6` with the ambient's share 0.3, and (0.5, 0.5, 0.7) along `(2, 0, −1)/√5` with 0.2.

## The models' shadows

**Confirmed** by code unless marked otherwise, and **seen** where marked.

`cGranny::renderShadow` (`0x406FF0`) draws a model's shadow, right before the model, in the object's own draw: `cObject3D`'s (`0x44B230`, the virtual table at `0x890D10`) for an object of the categories 2, 3 and `0x20` (the creatures, `0x426610`) whose creature has no flag `0x10` (`NOSHADOW`, `0x426D30`), `cChest3D`'s (`0x5C97B0`) and `cArrow3D`'s (`0x5BAF00`).
The object factory (`0x451300`) makes an object of category 4 (`items.pak +0x2E`) a `cChest3D`: of the 1,990 objects of the Seraphim's start script, the chests, the barrels, the vases, the coffins, the cabinets, the book stands and the shrines.
The signposts are of category 15, `cSpecial3D`, whose draw is `cObject3D`'s, and cast none.
The size that the draws pass is the object's height (`+0xF0`, the third coordinate of its position): the height its place stands at on its level, the ground's or its floor's (`0x449950`; docs/re/movement.md, "The height"), which the model's placement writes at each of its calls, whatever height it sets the model at ("A flyer's shadow" below).
An object of no creature's category that another holds (the object its own record names, `0x449920`, `0x5FE000`: a creature's weapon, shield or wings) draws its shadow too, in the same draw before its model, at its holder's height (`0x44B230` at `0x44B82D`, **confirmed** by code), where `0x449930` answers 0 and the renderer's `+0x1FC` is set.
`0x449930` returns 0 whenever carried bit `0x400` is set, so every held item passes whether its holder stands on the ground or a building's floor (**confirmed**; docs/re/containers.md, "The mouse events (`MouseEvent`)"; docs/re/fight.md, "Across a building's levels"; docs/re/effects.md, "Where in the frame").
They draw it when `DETAILLEVEL` is 1 or more (2 in the GOG `Settings.cfg`; the setting's byte `0x182EE78`, written by the settings' reader at `0x814152`–`0x81415B`, a value above 2 taken as 2) and the renderer's `+0x1FC` is set (else `cGranny::renderShadowFake`, `0x4073B0`, draws a quad of `GRN_SHADETEXTURE03.TGA`, the texture at `+0xA4`).
`cObject3D`'s draw tests `DETAILLEVEL` at `0x44B5B3`, the chests' at `0x5C97B0` and the arrows' at `0x5BAF79`; at 0 `0x407960` draws dots of `SHADOWDOT.TGA` about the bones instead in `cObject3D`'s ("The shadow dots" below), and chests and arrows draw none.
The weather's fliers (`0x41F7F0` at `0x41F889`) and three effects' models — the demon fire's inner sphere (`0x7B2F7D`), the hell disk (`0x7ADC84`) and the bubble's bush (`0x79817A`, docs/re/effects.md, "The effects' models' shadows") — call `0x406FF0` without testing `DETAILLEVEL`, drawing their shadows at every detail.
The three spike classes (`0x7C03E3`, `0x7C0BF3`, `0x7C46FD`) test `DETAILLEVEL == 2` and draw their shadows at detail 2 alone.

The shadow's matrix is the identity with its third row `(0.5, −0.5, 0, 0)` and its fourth `(−s/2, s/2, s, 1)` for the size `s`, after the model's own matrix (`+0x0C`, when there is one) and before a mesh's own (`0x653B30` multiplies `A × B`, `A` applied first).
So a point `h` above the plane `z = s` goes to `(x + h/2, y − h/2, s)`: flattened onto the plane at the object's height, moved by half its height along `x` and against `y`.
**Hypothesis**: a deformed mesh's vertices come from Granny in the world's frame, without a matrix of their own, as the bounds test of the shadow (`0x4057D0`) takes the bones' state through the same matrix and the plane is at the object's height.
The frame is the models' (`0x6284E0` sets the view): the camera stands 1,200 units toward `+y` and 600 up from the point it looks at, looking down at atan(1/2), `z` up; `x` runs right on the screen and `y` down it, toward the viewer.
A creature's position becomes that frame's by the screen (`0x6239C0`): from its cell position to the screen's pixels, `48 (x − y)` and `24 (x + y)` over 53.67, then back through the view and `ortho(±267, ±200)`.
So a unit of the models shows 1.92 pixels across the screen at zoom 1, 1.92 · sin(atan ½) = 0.86 toward the viewer on the ground and 1.92 · cos(atan ½) = 1.72 up: what lies flat in the frame shows √5 : 1, where the ground's cells show 2 : 1.
**Seen**: the ring under the hero in a fight is 140 × 62 pixels (docs/re/evidence/drawing.md, "The fight's ring under the hero").
On the screen at zoom 1, the shadow of a point `h` model units high lies 0.96·h pixels right of its foot and 0.43·h up: leaning up and to the right, 24° above the horizontal, as the statics' shadows lean.

It draws every mesh with the model's deformed vertices (`GrannyLockSequenceForRendering` with `0x21`) through `DrawIndexedPrimitiveStrided` (FVF `0x142`), the vertices' colour opaque black (`0xFF000000`) and the texture at `+0x9C` of the `cGranny` object, `WEATHER_RAIN01.TGA` (`0x401030`), black at alpha 170 in all its 16 × 16 texels: a shadow leaves a third of the light, by day and by night.
The depth test is on and its write off, the culling on, the lighting and the alpha test off, the blending `SRCALPHA`, `INVSRCALPHA`.
The engine's state `0x10000` turns the stencil on with the reference 1 and the mask 1 (`0x643470`), over the device's `STENCILFUNC` `NOTEQUAL`, `STENCILPASS` `REPLACE` and `KEEP` otherwise (`0x643190`): a pixel is darkened by the first shadow drawn over it and by no other, until the stencil is cleared (**hypothesis**: once a frame).
**Seen**: the violet cylinder of quest 209's bubble prison about its captive Seraphim in the dungeon of 59,1 stood whole while the priest lived, unbroken over the floor where her shadow lies (docs/re/evidence/drawing.md, "The bubble prison over the captive's shadow"): a shadow, which writes no depth, hides no effect drawn after it.

**A flyer's shadow** (**confirmed** by code, and **seen** where marked).
- The model's placement `0x44D520(flag, z)` first writes the object's `+0xF0` with the height of its place on its level (`0x449950` of `+0x18`, at `0x44D56A`), and takes that height for `z` where the flag is set.
  It then turns the place's `x` (`+0x1C`) and `y` (`+0x20`) with `z` into the models' frame through the screen (`0x6239C0`, whose `0x623940` keeps `z` as the third coordinate), and stores that as the model's position (`+0x7C`…`+0x84`).
  It moves the root (`+0x88`…`+0x90`, the `__Root` bone's point where `0x44CA30` finds it) by as much, and hands the root to Granny (`GrannySetSequencePosition` on the object's `+0x40` and `+0x44`).
- So a flyer's raise (docs/re/ai.md, "The flyers") lies in its model's position and its root alone, which its deformed vertices carry, and no model matrix of the renderer takes part in it.
  Its `+0xF0` stays the height of the ground (or its floor) under it: the creatures' update aims its flight at `+0xF0` plus the flight's height (`0x5966FE`) and writes `+0xF0` again from `0x449950` (`0x596927`), and no other code stores into an object's `+0xF0` except a reset to 0 (`0x44A3F6`).
- So `0x44B230` passes `0x406FF0` the ground's height for a flyer aloft as for one that walks, and its shadow lies on the ground (or its floor) under it, each point flattened there and moved by half its height over the ground along `x` and against `y`.
  A crow at its 120 casts its root's point 60 along `x` and 60 against `y` from the point under it: at zoom 1, about 115 pixels right of that point and 52 up, while its root shows 206 pixels above it, so that its shadow lies some 115 pixels right of the bird and 154 below it, and comes to the bird's feet as it lands.
- The hornets 190, 335 and 336, the giant fly 193, the bats (whose own clips raise them, their flight's height 0) and the swooping flyers of the mark 2 (the flight lizards, the gargoyles and the harpies) are raised by the same update, which keeps their `+0xF0` so, and drawn by the same draw.
  None of their records in `Creature.pak` bears the flag `0x10`, so their shadows lie on the ground alike, half their height off along the lean; a model that a flyer holds casts at its holder's `+0xF0`, the ground's too.
- The fliers that the weather's timer sends over the camera (docs/re/weather.md, "The butterflies and the birds"), 240 units up, pass `0x406FF0` the height 0 (`0x41F87D`): their shadows lie on the world's plane of height 0, which the ground keeps within 15 almost everywhere, 120 along `x` and against `y` from the point under them.
  That draw (`0x41F7F0`) leaves out the model of the type 35 (`TYPE_NPC_FLIGHT_LIZARD`) and draws its shadow alone (`0x41F843`), but the pool sends only the types 513 and 514.
  It tests no `DETAILLEVEL` (**confirmed** by code): the draw lists' pass (`0x62FF60`) calls it for each of the eight slots after its lists (`0x631CC2`), and it calls `0x406FF0` at `0x41F889` whatever the detail, which tests only the renderer's `+0x1FC`; neither function reads the setting's byte `0x182EE78`.
  So at the detail 0 a flier over the camera casts the same shadow as at 1 and 2, and no dots, where a creature of the world lays its dots.
- The shadow dots of `DETAILLEVEL` 0 lie on the same plane, under the root and the feet without the lean ("The shadow dots" below).
- **Seen**: crows 513 aloft cast flattened wing shadows right and below them at detail 2, and soft dark patches straight under them on the ground at detail 0 (docs/re/evidence/drawing.md, "The crows' shadows on the grass of 51,40").
- **Seen**: fliers over the camera at detail 2 cast shadows offset by half the 230 × 310 pixels of zoom 1 at zoom 2, matching height 240 on plane 0 (docs/re/evidence/drawing.md, "The fliers over the camera in 51,51").
- **Seen**: at detail 0 a flier over the camera still calls `0x41F889` and casts its full shadow rather than dots, while creatures of the world stand on dots (docs/re/evidence/drawing.md, "The fliers over the camera at the detail 0").

### The shadow dots

**Confirmed** by code unless marked otherwise, and **seen** where marked.
At `DETAILLEVEL` 0 `cObject3D`'s draw (`0x44B230`, at `0x44B776`) draws, in the shadow's place, the dots of `0x407960` for the same creatures: the chests' draw (`0x5C97B0`) and the arrows' do not call it.
Its size is the type's size for the arrows' hits (`items.pak +0x14`, 50 for 0, `0x428CE0`).

- It binds `SHADOWDOT.TGA` (white, its alpha falling from the middle) and draws quads of four `D3DLVERTEX`es (FVF `0x1E2`) as triangle strips, their colour `0x50000000`: black at an alpha of 80.
- The first quad has a half side of 0.6 times the size and lies at the root bone's (`__Root`) state: its corners at the height 0 of a world matrix that is the identity (`0x653710`) moved to the root's `x` and `y` and to the height that the draw passes, the object's `+0xF0` (`0x407C3D`; **seen** for a crow aloft: docs/re/evidence/drawing.md, "The crows' shadows on the grass of 51,40").
- The offsets of `Bip01 R Foot` and `Bip01 L Foot` from the root (the string table `0x401000`'s entries `0x24` and `0x25`, 36 and 37, the table at `0x8E7680`) stay 0 where the model lacks the bone.
- Two quads of two thirds the half side lie halfway from the root to each foot, and two of two thirds of that at the feet, the matrix moved along `x` and `y` alone (`0x407ED8`–`0x407EFB`).
- So five dots lie under a creature, darkest where they overlap, about its root and its feet, on the plane of the ground's (or its floor's) height under it, the bones' heights not taken and no lean.
- A flyer aloft lays them so on the ground straight under its root and its feet, some 206 pixels below its root at zoom 1 at its 120 ("A flyer's shadow" above; **seen** under a crow just taken off, some 65 pixels below it: docs/re/evidence/drawing.md, "The crows' shadows on the grass of 51,40").

**Seen** at the detail 0: the Seraphim and a zombie 33 at her start, each over a soft dark patch about its feet (docs/re/evidence/drawing.md, "The low detail at the Seraphim's start").

## The models' effects

**Confirmed** by code unless marked otherwise, and **seen** where marked.

- The object's draw (`0x44B230`) sets the renderer's texture override (`cGranny +0x34`) to the type's `+0x08` texture where the type has one and none is set, draws through `0x44A9D0`, and clears it after.
  `0x44A8C0` chooses the renderer by the type: one whose flags (the first word of its record of `items.pak`) have the bit `0x100000` (`0x426450`; `subclass` bit 4) is drawn by `cGranny::renderComplex` (`0x406510`) while `DETAILLEVEL` (`0x182EE78`, 2 in the GOG settings) is not 0, every other by `cGranny::render` (`0x405C90`).
  At `DETAILLEVEL` 0 the flagged types too are drawn by `render`, their effect left out.
- `renderComplex` reads the type's effect texture, the word `+0x66` (`0x4262D0`), and its kind 1 to 9, the byte `+0x6E` (`0x426520`); so the effect is the type's, not its model's, and a texture's name plays no part.
  It turns on the depth test, the culling and the blending and turns the alpha test off, then walks Granny's rendering states and draws each in up to three passes that the kind chooses.
  Those passes are the effect pass (the `+0x66` texture moved by a texture matrix, unlit, depth write off, alpha-blended), the glow pass (`FX_MULTITEXGLOW01` moved by a second matrix, unlit, added `ONE`, `ONE`) and the main pass (the override texture, lit, depth written, alpha-blended without alpha test).
- The clock of the matrices is the frame's real time, `t` the performance counter in milliseconds modulo 65,536 (`0x406592`), the same for every object; a matrix moves the texture's coordinates by its third row, `u + _31`, `v + _32`.
- **The kind 9**, the Seraphim's wings 3111 alone (`SeraWings05`, the effect texture 8636 `serawings05fx01`): the main pass draws every rendering state but the first with the type's texture 8635; a second walk then draws the first state alone with 8636, unlit, white, the depth tested and not written, added to the frame (`ONE`, `ONE`, `0x406EB1`), so the type's texture never reaches it.
  Its matrix (`0x4068B9`): `r = t mod 2048`; for `r` under 512, `_31 = r / 128` and `_32 = (r / 512)^1.3`; for `r` from 512 to 1,023, `_31 = r / 128` and `_32 = ((r − 512) / 512)^1.3`; else none.
  So in each cycle of 2,048 ms the texture runs along `v` twice, each run 512 ms long and speeding up, and stands for 1,024 ms; along `u`, a width each 128 ms, which hardly shows on a texture nearly even along `u`.
- The first rendering state is the first pass of the model's file (**hypothesis**, strong): `SeraWings05.GRN`'s first pass is the material of the effect texture, two mirrored tubes skinned to the bone `blitz_framework` at the wings' join, `v` 0.016 at the tubes' far ends to 0.657 at the join.
  The texture 8636 is black above its row 160 and holds one soft band, lavender at its core (about `v` 0.85) and violet to dark blue at its edges: as `_32` grows, the band enters the tubes at the join and runs out along them to their ends, a stripe about a fifth of their length.
- **The band by night** (**confirmed** by code): the band's walk draws unlit (`0x406EDA`) with vertex format `0x152`, whose single white vertex colour `0xFFFFFFFF` (`0x406576`, handed at `0x406EBB` with stride 0) is added to the frame.
  No light's colour reaches it, and the original darkens the night through vertices' and light's colours (docs/re/daynight.md, "The light"), leaving the band as bright by night as by day.
  **Seen**: the Seraphim wearing the wings 3111 at the zoom 0.5, at 12:00 and at 23:30: the band and the glow at the wings' join had their brightest pixels white at both hours, while the floor beside her fell from about (105, 99, 89) to (72, 68, 68) (docs/re/evidence/drawing.md, "The wings' band by night").
- The other kinds (the jump table `0x406FC0`; 57 types carry the flag):

| Kind | Types | Passes and motion |
|---|---|---|
| 1 | 48: the Seraphim's 3809 and her gloves, boots, shoulders, belts, wings 01 and windweavers, the Vampiress's `vlady_spa_2` pieces, the zombies 34, 119–123, 711, 712, the spider 601, the element stones 6008–6017 | effect pass with `_31 = _32 = t / 16384`; glow pass with `_31 = _32 = t / 32767`; main pass over them |
| 2 | 4017 `SeraShield02` | effect with `_32 = t / 2048`, main |
| 3 | 4018 `SeraWings04` | effect with `_31 = t / 2048`, main |
| 4 | 1747 `BOW_ELB01` | effect with `_31 = t / 1024`, main |
| 5 | 53, 94 `BIG_DEMON`, 184 `AnducarGarde` | `render`, then the whole model twice with the effect texture added (`0x40D310`), once white and once grey `(sin(t·π/1024) + 1) · 127.5`: a pulse of 2,048 ms |
| 6 | 905 `FX_FLYINGSKULL` | effect with `_32 = t / 1024` alone |
| 7 | none | as 5 without the `render` |
| 8 | 135 `SERAPHIM_holo` | effect with two fresh `rand() / 32767` offsets at every draw and half its alpha, then the main pass added |
| 9 | 3111 `SeraWings05` | above |

The choice of the hero's figures (`0x6F1B30`) draws its figures' flagged items by `renderComplex` too, without the `DETAILLEVEL` test; an orthographic item draw (`0x40F270`) has the kinds 1 to 4 alone.
Nothing else glows for the wings: no FX object (`0x451300`), no light, and no glitter while worn.
The violet sphere at a weapon's head is no model effect: it is the FX object 776 of a weapon in hand of a bonus's style whose model has the bone `weapon_gl01` (docs/re/effects.md, "776, a weapon's glow"; e.g. the Sakkara High Priest's staff 1715, whose type lacks the flag `0x100000`).
The kind 6, the flying skull 905 (`FX_FLYINGSKULL`), names no model of its own: its object is the particle system `flyingskull` (docs/re/effects.md), which `renderComplex` has nothing to draw over, so no effect is drawn for it.
The orthographic item draw (`0x40E9C0`) calls `0x40F270` for a flagged type only while `DETAILLEVEL` is not 0 (`0x40EA06`), and draws it plain otherwise.
At `DETAILLEVEL` 0 the Seraphim's 3809, drawn plain in its type's texture `FX_OPAQUE`, of alpha 0 throughout, would show nothing, the alpha test dropping every texel (**hypothesis**; not seen).
**Seen**: a zombie (34) made at the Seraphim's start shows the blue effect through its texture's holes (docs/re/evidence/drawing.md, "The models' effects at the Seraphim's start").
**Seen**: the Seraphim's figure shows the blue effect on her wings 4006, gloves and belt; the wings 3111 on the ground run their band along dark tubes; the wings 4006 in the backpack show their effect, those 3111 in the equipment's slot lie still in their texture (docs/re/evidence/drawing.md, "The models' effects at the Seraphim's start").
**Seen**: the hologram 135 a translucent blue figure that flickers (docs/re/evidence/drawing.md, "The models' effects at the Seraphim's start").
**Seen**: a big demon 53 at noon, its lava-coloured pixels' mean about (205–235, 140–185, 72–118), 13 to 35 % of them near white; at 22:00 as bright, a mean of (199–219, 126–150, 54–65), 9 to 22 % near white (docs/re/evidence/drawing.md, "The big demon by day and by night").
**Seen** at the detail 0: a zombie 34 and the Seraphim's worn wings 4006 reached `0x44A966` and branched to `0x44A99D` (`cGranny::render`), drawing plain with transparent holes and no blue effect on her figure or in equipment slot 17, while `0x406510` and `0x40F270` were never called (docs/re/evidence/drawing.md, "Flagged models drawn plain at detail 0").

## The visions

**Confirmed** by code unless marked otherwise, and **seen** where marked.

- The creature's constructor marks the types 223 (Valor's ghost) and 707 (`TYPE_NPC_DAEMONIN_VISION`, the Daemon's quest giver at the gate, of her own model `Daemonia.grn`) with the object's `+0x14` bit `0x200000` (`0x52E2E2`–`0x52E2F0`).
  `CreateNPC`'s tag `0xA1` (`0x48290F`, `0x4836BE`; used by Underworld quests 11 and 56 alone) and `SetNPCState`'s tag `0xA1` (`0x461540`; docs/re/netscript.md, "`SetNPCState`") mark any creature so.
- The model's draw (`0x44A9D0`, the table `0x44B1B8`) takes such an object out of its overlay state: the types 223, 322, 224 and 707 into the state 22, which calls `0x40C320` with the style `6 | (modes >> 3 & 1)`, the others into 23, the style 8; the plain model's pass (`0x44A8C0`) is never drawn, so the figure is that pass alone, the background through its dark parts.
- The modes word (`0xAB73DC`, the scripts' interpreter's `+0xA45C`) takes its bit 8 from `InfoPlayer` 23, 24 and 25 (the intros, `0x4AEA16`, `0x4AE9F3`, `0x4AE9D0`), and every start script runs `InfoPlayer` 23 under the test `0xA0`, true in a game of one player: such a game draws the style 7.
- `0x40C320`: the depth tested and written (`LESSEQUAL`), no light, the faces culled counter-clockwise, added (`ONE`, `ONE`), the alpha test on, linear filtering.
  The stage 0 is the model's own texture times the diffuse (`MODULATE`); the stage 1 is the style's texture times twice that (`MODULATE2X`): 6 `fx_multiTexBase02` (blue), 7 `fx_multiTexBase06` (gold, `texture.pak` record 199), 8 `fx_multiTexBase03` (red), each 128 × 128 of opaque cells.
  Stage 1's coordinates are the vertices' normals' x and y (the strided draw of format `0x252` hands the normals' pointer and stride to texture set 1, `0x40C6B7`), so the cells slide over the figure with its surface's direction.
  The diffuse is one grey for every vertex, `⌊127.9·(1.75 − 0.25·sin(0.004·t))⌋` of 255, `t` the real time in milliseconds (`0x6413E0`; the floats `0x8907BC`–`0x8907C8`): 191 to 255 about every 1.57 s, every vision's alike; unlit, she is as bright by night.
- **Seen**: the vision's `+0x14` `0x4288000` and the modes' bit `0x8` at its draw; a golden-yellow, translucent figure of the Daemon with bright cells' lines, the background through its dark parts, the "?!" over her, her brightness changing between frames while the world was paused (docs/re/evidence/drawing.md, "The Daemon's vision at the cemetery gate").
- The stats' recomputation (`0x57B68D`) doubles physical, fire and poison resistance factors, halves the magic resistance factor, and raises the magic damage multiplier by 0.5 (docs/re/fight.md, "An NPC's attack, defence and damage").
- The body tick (`0x540971`, `0x5409AC`) vanishes a dead vision at once in blue-white sparks on its first lying tick (docs/re/fight.md, "The bodies' end").
- Not read: the alpha test's reference.

So Vilya (the type 224), whom the Underworld's last scene marks by the tag `0xA1`, is drawn gold by the draw's table.

## The view's point

**Confirmed** by code unless marked otherwise, and **seen** where marked.

The world view (`cWorldView`, its draw's class `cWorldView0` of the vtable `0x8920F8`; the engine's `+0x08` table at its `+0x48`) keeps a point of the iso plane, the screen's plane at zoom 1, in which the cell (x, y) has its middle at (48 (x − y), 24 (x + y)) (docs/02 §5.3).
Its fields: the current point at `+0x14` and `+0x18`, the point asked at `+0x1C` and `+0x20`, an offset at `+0x24` and `+0x28`, and the size of the plane it shows at `+0x96AB0` and `+0x96AB4`, 1,024 and 768 times the zoom (`+0xB60`), truncated (`cWorldView_updateViewMetrics`, `0x624A00`).
The world's draw centres the screen on the current point, the weather's jolt added (`0xAD7998`, "The footprints" above; docs/re/weather.md), and the overview's lens takes the current point without the jolt (`0x6113C0`, `0x6113D0`; docs/re/maps.md, "The overview map"): it is the camera of the world and of the overview alike.

- **The follow** (`0x610380`, at each frame of the render thread, from `0x60E765`): while the engine's `+0x54` has the bit 4 and not `0x800`, it takes the local hero's point (`0x44D820`).
  That point is the hero's place carried to the iso plane and raised by its height through the models' projection, about 1.717 pixels a unit of the models' height, the height being the ground's or the floor's under it (`0x449950`; docs/re/movement.md, "The height").
  It asks the view (through `cEngine_scrollViewAndWarpCursor`, `0x6105B0`) for the point halfway from the current point to the hero's, each axis's half truncated toward 0; where a half passes 256 on either axis, or the engine's `+0x54` has the bit 2 (which it then clears), it asks for the hero's point itself.
  A creature of the `+0x14` bit `0x4000000` in the AI's state 1 with the sub-state 4 or 5 and the action 0 (docs/re/ai.md) gives its bone `Bip01`'s place instead (when that holds is not read).
  Without the bit 4 the mouse at the screen's edges scrolls the view instead (`0x625180`), a free view that a game does not use (**hypothesis**).
- **Seen**: the view closes half the distance at each drawn frame and stands within a pixel of its goal once the hero stands (its x 34,811, 34,815, 34,820, 34,824 behind a hero walking about 5 pixels a frame); on a cell where the hero stood at the height 10.5, its point lay 18.6 pixels above its flat place (docs/re/evidence/drawing.md, "The view's follow and offset in a new game").
- **A leap's rise** (**confirmed** by code, and **seen** where marked): the hero's point takes the height of the ground or the floor under his place alone, never a flight's, so that a leap or a jump lifts his model and leaves the view on the ground.
  A flight (`0x44DED0`, its step `0x44DFE0`) raises his model by its parabola over the line on the ground between its ends, and `0x44D820` asks `0x449950` for the height at his place of the moment, the ground's (`0x636520`) or a floor's (`28·n`), with no word of the flight in it.
  **Seen**: through the Dark Elf's leap the screen's background moved across with him, 76 pixels by 0.9 s, and not up or down (docs/re/evidence/drawing.md, "The view through the Dark Elf's leap").
- **The offset** (`0x6250B0`, the engine's event `0xD`, which the equipment window sends, docs/re/inventory.md): the event's two numbers replace the offset and move the point asked by them at once.
  Every point asked then (`cWorldView::setViewPosition`, `0x624FC0`) is the point given plus the offset times the zoom, so that the halving settles on the hero's point plus twice the offset times the zoom, and a jump on the hero's point plus the offset times the zoom: in pixels of the screen, twice the offset at any zoom.
  The equipment window's show gives (100, 40) and its hide (0, −30), and a change of the engine's view (`0x610210`) carries the offset over to the new one.
  **Seen**: the offset (0, 0) in a new game, the view on the hero; with the inventory shown, the view 200 right of the hero and 80 below it, the hero drawn left of and above the screen's middle; after the hide, the view 60 above the hero until a load, which brought the offset (0, 0) again (docs/re/evidence/drawing.md, "The view's follow and offset in a new game").
  The load's change of the current view carries over no offset, whatever the save held, while the view's points and zoom come back from the save (docs/re/saves.md, "What a load puts back"; **confirmed** by code).
- `setViewPosition` leaves the point asked alone where the point given is the current one or the view's `+0x10` has the bit `0x2000`, and where the point given lies in no sector of the world it logs it and leaves it; otherwise it sets the point asked and clears `+0x10`'s bit `0x800`.
- **The update** (`0x62A5C0`, a method of `cWorldView0`, run while `+0x10` has not the bit `0x800`): the view's first placement, before it has a sector (`+0x08`), takes the point asked as it is.
  Later a point asked in no sector is put back to the current one; else the rim's stop below adjusts it, and the view takes it as its current point, each coordinate raised to the next even number where the zoom is above 1, and finds its sector again (docs/02 §5.1).
  Where neither axis may move, it sets `+0x10`'s bit `0x800`, and the view stands until another point is asked.

**The rim's stop.**
A sector's `+0x2E` (`sectors.keyx`'s `+0x1CC`, docs/02 §5.1) has the bit `0x10` where the grid has no sector at (x, y − 1), beyond its upper right side on the screen, `0x20` none at (x + 1, y), its lower right, `0x40` none at (x, y + 1), its lower left, and `0x80` none at (x − 1, y), its upper left (**confirmed** on all 6,050 records).
As the view moves, the update takes the sector of the point asked and those of its neighbours (`+0x04` to `+0x20`) into which a rectangle of the view's size about that point reaches, at most three (`0x629FD0`: the rectangle's corners against the sector's sides; **hypothesis**: every neighbour the rectangle overlaps, the choice at the corners not read to the end).
For each of them, (sx, sy) its middle on the plane and w and h the view's half width and half height, the point asked's axis that moves toward one of the sector's lines is held so:
- moving right, where the view's right edge would pass from left of x = sx − 48 to that line or beyond it, and the sector has `0x10` and `0x20`, or `0x10` alone and the view's top lies above sy, or `0x20` alone and its bottom below sy, the point asked's x becomes sx − 49 − w;
- moving left, the same with the left edge, the line x = sx + 48, the bits `0x80` and `0x40`, and sx + 49 + w;
- moving up, with the top edge and the line y = sy + 24, the bits `0x80` and `0x10`, one of them alone where the view's left edge lies left of sx (`0x80`) or its right edge right of sx (`0x10`), and sy + 25 + w;
- moving down, with the bottom edge and the line y = sy − 24, the bits `0x40` and `0x20` (the left edge left of sx for `0x40`, the right edge right of sx for `0x20`), and sy − 25 − w;
- where that new value is no nearer the line than the current point, the axis stays at the current point and stands.

The up and down stops take the half width where the half height would set the edge on the line, a defect (**confirmed** by code and **seen**, docs/re/evidence/drawing.md, "The rim's stop about 21,95").
A view that jumps across such a line stands 128 times the zoom farther back than its edge needs, while one that follows a walking hero halts where its edge would first cross, about 24 + h from the sector's middle.
So a view that has come up to a rim sector's middle across one of these lines shows nothing of the sector's outer half, and a hero in that half stands off the screen's middle, off the screen once it is more than 512 times the zoom aside or 384 times it above or below.
It is a stop, not a clamp: a view already beyond a line (placed there at the start, come from the far side, or widened by the zoom) is not brought back, and a view moving away from a line is free.

**Seen**: on the rim island of sectors 20 to 22, 94 to 96 at zoom 1, teleports across rim lines halted the view with the hero off-screen, walking back stopped the top edge 2 pixels short of the upper rim line, and zooming to 2 and back to 1 left the view past the line on the hero (docs/re/evidence/drawing.md, "The rim's stop about 21,95").
