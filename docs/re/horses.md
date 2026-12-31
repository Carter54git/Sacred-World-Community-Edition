# Horses

The heroes' horses: the stables and their traders, buying, riding, fighting from the saddle and the horse left alone.
Every claim is **confirmed** by code unless marked **seen** or **hypothesis**.
Field offsets are of a `cCreature` unless said otherwise; "the horse" is a creature of `Creature.pak` class 4 (`0x4266F0`), "the rider" the creature on it.
Implemented in `opensacred-data` (`tables`), `opensacred-formats` (`bin_tables`), `opensacred-game` (`ai/tests/combat`, `attack`, `combos`, `exports`, `floops`, `followers`, `game`, `hero`, `making/aiming`, `making/order`, `npcs/animating`, `npcs/entities`, `npcs/makers`, `npcs/queue`, `npcs/records`, `npcs/riders`, `npcs/running`, `npcs/saves`, `npcs/states`, `npcs/striking`, `npcs/tests/queue_wait_attack`, `npcs/walking`, `riding`, `saves`, `stables`, `terrain`, `trample`) and `opensacred-rules` (`arts`, `fight/combat`, `horses`, `minds/idle`, `ways`) (generated from the code's citations of this note).

## The types and the links

- The class-4 types are 201 (the saddled blood-terror), 261 (the black rider's horse) and 550 to 558, the last nine those the stables make.
- The boat 1879 (`0x757`) is taken for a mount by the same code wherever a horse is: the click, the art's event, the death's throw-off and the control; the cell test `0x4EBCA0` lets it onto the water's cells of the nibble 2 (the natures `0x90` and `0xA0`).
- `+0x570` is the horse link, both ways: on a hero or a horse trader the id of its horse, on a horse the id of its owner (the getter `0x55C630`, the creature's query `0x46`).
  Its setter `0x55C640(id, notify)`, on the new owner:
  - a horse that `this` linked before, another than `id`, is let go first: its own link cleared, its `+0x14` bit `0x10000000` set, and, where `this` holds an item in its own slot 0 (`+0x1A4`, read at `0x55C6C0`), the old horse throws down the item of its slot 0 (`0x4E9900(0)` at `0x55C6D6`);
    so a helmeted hero throws the bridle on the ground beside the old horse, and so do the Seraphim, the Battle Mage, the Vampiress by day and the Dwarf always, their slot 0 never bare (docs/re/equipment.md, "Worn items and the classes' defaults"), while a bareheaded Gladiator, Wood Elf, Dark Elf or Daemon leaves it on the old horse;
    **seen** (docs/re/evidence/horses.md, "A second horse taken bareheaded and helmeted"); that the test of the owner's slot rather than the horse's is a defect is a **hypothesis**;
  - with `id` 0 it clears `this +0x570` alone, so the horse keeps naming its former owner unless the release above runs;
  - with a class-4 `id` it links both ways, and with another changes nothing;
  - a new owner of an id below 17, a player, takes from the horse its `+0x14` bits `0x10000000` and `0x80000000`;
  - on a network, for the local player with `notify`, the event `0x15C`.
- The equipment's slot 18 is `+0x1EC` (the slots are words from `+0x1A4`): on a rider his mount, on a horse its rider.
  `sdk_EQUIP(18, id)` (`0x555E00`) writes it and sets `+0x14` bit `0x80`; `0x556A30(18)` clears both; on a network `0x11E` and `0x11D`.
- `+0x14` bit 2 marks an object out of the world, in no cell's chain: the object manager's take-out `0x5FC8B0` sets it, its put-in `0x5FCCB0` refuses an object without it and clears it.
  A rider is taken out of the world as he mounts, so a creature of `+0x14` bit 2 with a creature at `+0x1EC` is a rider and his mount (`0x54FC20`, `0x552660`, `0x5467A0`).
- While riding the rider has `+0x200` bit 4 and the horse bit 8; both take bit `0x10` during the clips of the mount and of the dismount.
- `+0x2B7` bit `0x10` is the horse's override, its trample (below), which every dismount clears on both.
- The horse's class, 1 to 9, is its byte `+0x400` (`CreateNPC`'s tag `0x90`), 1 where 0, answered by the creature's query `0xD` (`0x55D260`); its name is the text `9069 + class` (`0x4267A0`).
  The horse's query 5 answers whether it is alive (`0x549080`).
- The horse's `+0x263` takes the rider's id as the local hero or a player's follower mounts it (its use not read).

## The stables and the horse traders

- The tag parser (`0x454420`, `0x4547B0`) names the horses' tags: `0x63` `SetOwner:`, `0x64` `HorseMerchant`, `0x90` `SetHorseClass:`.
  - `0x64`, on `CreateNPC` or `SetNPCState`, makes a horse trader: `+0x200` bit `0x4000000` and the talk stamp 180,000 (docs/re/netscript.md).
  - `0x90` writes the class byte `+0x400` and raises the level to the same number (docs/re/spawning.md).
- In the Seraphim's start script a stable is a `CreateNPC` of its trader (the types 279, 288 and 652 to 656) with `0x64`, a `CreateNPC` of each horse (551 to 558) with `0x90` 1 to 3 at a `DefPos` place, an `EquipNPC` of its bridle (the items 3197 to 3204 and 3245 to 3259) and a `SetNPCState` of the horse with its level (`0x1F`, 1 to 7, sometimes none) and `0x63` naming the trader.
- `SetNPCState`'s `0x63` (in `sdk_DIALOG_APPLY`, `0x4624FC`–`0x4629D7`): an empty name does nothing; a horse with an owner is let go by it first; the name `hero` (case aside) gives the horse to the creature's controlling player, its talk stamp 0 and `+0x14` bit `0x80000` cleared.
  Any other name, a creature (`0x464BD0`), makes it the horse's trader:
  - the horse's gold grows by 1,000 times its level and is then set to a price of the class's first coefficient alone, `a·(1 + x + x²)`, `x` the level less 1 (the three loads at `0x4626A2`, `0x4626A9` and `0x4626B0` read one address; **hypothesis**: a defect, the restock and the window taking `a`, `b` and `c`);
    no code in the original reads a horse's `+0x3EE` gold or drops it on death (`0x4E9900`, `0x4E8DA0`);
  - the trader's `0x55C640(horse, 0)` links both, `+0x14` bit `0x80000` is set and the talk stamp is 170,000 where the trader's `+0x1F4` has bit `0x4000` (the guards' mode), else 160,000;
  - the horse joins the trader's `+0x79E8` restock array while its count is below six (`0x46280B`–`0x462811`);
    later horses still receive the link, bit `0x80000`, stamp and gold, but are not restocked.
- A trader holds one link, so each next horse of a stable lets the one before go: once built, only its last horse names the trader, the others none, all keeping their stamps and markers (**hypothesis**: by the setter, not seen).
- `CreateNPC`'s own `0x63` (`0x484E52`–`0x484FE8`) does the same but the stock and the price.
- No record of the 20 trees names the hero in a `0x63`: its 1,279 `0x63`s, all in `SetNPCState`s, each name a creature by a `res:` key, and no `CreateNPC` carries one, so the case of `hero` is never taken by the data (**confirmed** on all 51 script files).
- Across all 20 trees, trader `res:17319` (`start.luau`) receives 8 `0x63` horses (`res:17415`–`res:17420`, `res:17597`, `res:17598`), three traders (`res:17317`, `res:17318`, `res:17321`) receive 6, and every other trader at most 5 (**confirmed** on the data).
  Trader `res:17319`'s 7th and 8th horses (`res:17597` and `res:17598`) are therefore buyable once but dropped from its 6-slot restock table.
- The stock (`0xAACF80 + 0x79E8`, records of `0xBC` bytes): the trader's id; six horses' ids, their slot 1's item types (their gear), levels, classes and creature types and places (the horse's `+0x18` to `+0x24`); the count, below 6.
- The trader's update (in `0x5375C0`, `0x538199`–`0x53867D`, a creature of `+0x200` bit `0x4000000` that the local player controls, at its timer's tick) replaces each stock horse that is gone or no horse, or that the trader no longer owns and that stands 500 or more from its place: a new creature of the type at the place, its level from `0x537270`, its class, its gold the full price, linked to the trader, `+0x14` bit `0x80000`, the stamp 170,000 or 160,000, the event `0x11A`, a new item of its gear made and equipped (`sdk_OBJ_CREATE_NPOS`, `0x54B130`); on a network the events `0x15D` and `0x16F`.
  So a stable never empties; a horse sold back becomes its trader's but joins no record.
- The restocked horse's level (`0x537270`, **confirmed** by code): the local hero's level held at least at the lowest of the sector at the stall's place raised by `OffLevel` (`0xAD4C18`) and at most at its highest raised by `LevelKap` (`0xAD4E1C`), by the difficulty's column, else the hero's plus `rand() & 1`.
  Where the sector has no lowest or no highest it takes the hero's level, and 1,000 without a local hero; on a network the players' levels are weighed first.

## The price and the horse data

- The balance's image holds three floats a class from `+0x830` (`0xAD4CC0`), the class `c` at `+0x830 + 12·(c − 1)`: `a` 1,000·`c`, `b` 100 and `c₂` 2 in the file.
  The text parser's `BasisPferd<n>:` stores the row `n` one class higher (`0x5EE8E5`), for the unshipped text balance alone.
- The base price (`0x426920`): for a class 1 to 9, `⌊a + x·(b + c₂·x)⌋` with `x = max(L − 1, 1)`; for another class `(5·L + 50)·20`.
  So the class 1 costs 1,102 at the levels 1 and 2 and 2,062 at the level 10.
- The asking price (`0x6BEB90`): `P − ⌊s·(P·0.005)⌋` (32-bit float `0.005` at `0x890774`), `s` the hero's skill 21, trading (`0x582450(0x15)`), held at least at `⌊P/2⌋` by an unsigned compare.
  For `s` from 201 to 255 the 32-bit unsigned subtraction wraps modulo `2^32` and passes the floor check (`0x6BEC50`–`0x6BEC77`).
- Selling displays `⌊asking price·0.66⌋` using 32-bit float `0.66` (`0x6BDE64`, `0x89215C`) and pays `⌊asking price·0.66⌋` using 64-bit double `0.66` (`0x6BE400`, `0x891118`), which can fall short of the displayed number by 1.
- Healing at a trader (`0x6BEB90` at `0x6BEC7D`–`0x6BED0A`) costs `⌊⌊asking price/most⌋·(most − shown health)·0.25⌋` (32-bit float `0.25` at `0x8907C4`), at most `⌊asking price·0.25⌋`.
- The horse data, `Balance.bin`'s tail table 4 (`HorseData:`, the parser `0x5F1581`, the map `0xAD57D4` by the class, seven words from the node's `+0x14`):
  - `w0` the horse's pace, the stats' `+0x40` (`0x579A31`–`0x579AD1`, its attack speeds `+0x3C` 140 and `+0x3E` 120);
  - `w1` the trample's most against one creature and `w2` its damage, their bases (`0x552840`–`0x552B48`);
  - `w3` and `w4` the parameters of the curve of the health bonus by the horse's level;
  - `w5` the trample's regeneration, `w6` the riding skill needed.

| Class | w0 | w1 | w2 | w3 | w4 | w5 | w6 |
|---|---|---|---|---|---|---|---|
| 1 | 140 | 5 | 25 | 5 | 15 | 55 | 0 |
| 2 | 155 | 8 | 40 | 8 | 24 | 55 | 0 |
| 3 | 170 | 10 | 60 | 10 | 30 | 55 | 0 |
| 4 | 220 | 8 | 40 | 7 | 21 | 55 | 0 |
| 5 | 200 | 12 | 75 | 11 | 33 | 55 | 0 |
| 6 | 180 | 16 | 90 | 14 | 42 | 70 | 0 |
| 7 | 145 | 18 | 90 | 12 | 30 | 70 | 0 |
| 8 | 160 | 25 | 150 | 20 | 50 | 70 | 10 |
| 9 | 175 | 30 | 180 | 25 | 62 | 80 | 25 |

- The riding test `0x4267D0(skill 22, class, type)`: never the Dwarf (type 8); else `w6` at most the hero's skill 22 (`0x582450(0x16)`, its base and the items' bonus, at most 255); a class of no row needs 0.

## The horse window

- A talk is the talked-to creature's action 7 (`0x52AB70`); a stamp of 100,000 or more calls `0x529930` instead of a dialogue (`0x52BA16`), which refuses a creature ridden or riding and else opens `UI_WND_HORSE` (`cUI_Horse`, `creatureHorseDlg()`): on the horse for a class-4 creature, on the trader for another.
  The stamps 160,000 and 170,000 are the stable horses', not the hires' (docs/re/netscript.md); `0x499E90` gives a talk of 160,000 or more the icon 4.
- The window (`0x6BD2B0`) stands at (256, 204), 512 × 360, with three buttons of 22 rows at its foot (`0x6BED90`): heal at x 10, 120 wide, the text 9066; deal at the middle less 70, 140 wide, 9050; leave at the width less 120, 100 wide, 9053; and the owner's portrait.
  Its background child `UI_STATIC_BG` (`0x6BED90`) is 4 pixels taller (512 × 364) so it covers the buttons at relative y 340 to 362.
- Its states (`0x6BE6E0`):

| State | Opened on | When | Buttons | Shows |
|---|---|---|---|---|
| 16 | either | the hero is the Dwarf | leave (1028) | `UI_DWARF_CANTRIDE` |
| 3 | the trader | the hero has no horse | leave (1028) | T9063 |
| 4 | the trader | the hero's horse lies beyond 1,000 | leave (1028) | T9061 |
| 1 | the trader | the hero's horse within 1,000 | heal, deal (T9051, sell), leave | the horse's sheet, the selling price, T9068 and the healing price |
| 5 | a horse | the hero may not ride it | leave (1028) | the horse's sheet |
| 2 | a horse | of no owner, a trader's or a hero's | deal (T9050, buy, hidden where the gold falls short), leave | the sheet, the price red where it cannot be paid |
| 6 | a horse | another NPC's, the hero's class may steal | deal (T9056, steal), leave | the class's text |
| 7 | a horse | another NPC's, the class may not | leave | the class's refusal |

- The steal (`0x426990`): the Gladiator, the Dark Elf and the Vampiress may (the texts 9080, 9083, 9084); the Seraphim, the Mage and the Wood Elf refuse (9081, 9085, 9082), the Daemon with no text; the states 6 and 7 play the hero's sound (9, `0x20`).
- The sheet (`0x6BD3F0`) lists the owner's name, the class's name, the level, the pace (`0x585070`), the trample's time, damage and regeneration, the health bonus, the resistances, the riding needed against the hero's skill 22 and the price; it hides the deal where the hero may not ride a horse he does not own, and the heal where its price or the hero's gold is 0.
  The `UI_STATIC_BG` panel is untextured black at alpha 159 over (256, 204)–(768, 568) (512 × 364, 4 pixels taller than the 512 × 360 window), with two 1-pixel separators of `0xFFAC8A67` at y 236 and 544 (**confirmed** by code).
  Every text is the interface's font 3; the title, the owner's name text (`sdk_REFKEY`), is centred with its top at 208 and drawn on the sheet alone; the portrait, 96 × 128 at (272, 268), is the trader's opened on, else the horse's owner's.
  The rows' labels stand at the x 381 and their values centred on 684, the rows 24 apart from the y 238: the class (`T(9069)` and `T(9069 + class)`), the level (1070), the pace (1098), the trample's three (`UI_TT_OVERRIDE…`) and the health bonus.
  Below them stand the resistances, the local hero's own, in two rows of two by their images 209 to 212, and the riding (9421) as `needed/skill`, which turns red where the riding test fails (the class's name stays white).
  The healing's row (9068, red) stands at 486 on the trader's sheet and the price's (9067) at 510, yellow, red where it passes the gold, the sale's `⌊asking price·0.66⌋` (32-bit float `0.66` at `0x89215C`, `0x6BDE64`) on the trader's sheet.
  The buttons are plain texts centred in their rects, yellow under the pointer: the healing (266, 544, 120 × 22), the deal (442, 544, 140 × 22) and the leave (648, 544, 100 × 22); the states without a sheet show one justified text in (381, 238), 350 × 296.
  It closes by its leave and by any deal alone (no distance test; Esc and Enter do nothing in its own handlers); its events (9, `0x20`) to (9, `0x24`) play nothing, the gold its coin (7100).
  Its defects: once a state without a sheet showed, the leave reads 1028 for the rest of the run; a horse without an owner keeps the title and the portrait of the window's last opening (**seen**: docs/re/evidence/horses.md, "Ownerless stable horse keeping the last opening's title and portrait"); a trader's horse of no creature keeps the last state.
  The cursor over a horse no hero owns draws the same facts as one text 32 pixels above it, the horse's description `0x55C9F0`.
  While the horse tramples (it holds the effect 24) its description takes the other format (`0x956A24`): after the trample's seconds those left, rounded (the effect's `+0x18` plus 0.5, `_ftol`), and after its damage what is left of it, whole (the effect's `+0x4`), in brackets.
- The buttons (`0x6BE400`):
  - heal: the sound (9, `0x24`), the horse's health and shown health to its most, the price paid;
  - sell: the sound (9, `0x22`), the hero lets the horse go; a living horse becomes the trader's, its stamp 160,000 and `+0x14` bit `0x80000`, the hero paid; a dead one is lost unpaid;
  - steal: the sound (9, `0x21`), the hero takes the horse, its stamp 0, and the effect 19 for 25 s on the hero.
    The effect's adding (`0x582D50` at `0x584616`, **confirmed** by code) keeps the relation of the sides 7 and 1 (`0x422820(7, 1)`, `0x423460`) and sets it to 0 (`0x423430`), and its end (`0x586D80`) puts the kept one back: for its 25 s the soldiers' side 7, the guards, the soldiers and the knights (39 types, 274 to 303 among them), and the heroes' are hostile.
    Of the 20 trees one horse alone is another NPC's: quest 602's knight's (`res:17452`, its region 6's `SetNPCState`'s `0x63` naming the knight `res:17136`, the type 301 of the side 7); every other `0x63` names a horse trader of `0x64`.
    **Seen**: docs/re/evidence/horses.md, "Stealing quest 602's knight's horse".
  - buy: the sound (9, `0x23`), the hero takes the horse, its stamp 0, the price paid.
  No creature is made: the bought horse is the stable's own, where it stands, with its level, class, gold and gear.

## Mounting

- A left click on a horse (`0x6172C0`) sends the hero the creature event 7, the AI's state 1 (`0x53A170`) with the horse as its target; the cursor is `MOUSE_RIDE` or its kin (docs/re/cursor.md).
- The tests (its sub-state 0):
  - a target ridden already (`+0x200` bit 8) gives way to the clicker's own slot 18 where it has one;
  - a rider clicking his own standing horse (`+0x150` 0) with `+0x152` below 100 (no one-shot clip `0x65`–`0x67` in play) sets `+0x200` bit `0x10` on both and enters the dismount (sub-state 5, `0x53ACC5`–`0x53AD6F`);
  - clicking another unridden standing horse with `+0x152` below 100 stops the rider alone (`0x54E6D0(1, 0)` at `0x53AD14`), while a moving horse or `+0x152` at least 100 returns the rider to AI state 0 without steering the mount (`0x617542`–`0x617655`, `0x53B9AC`);
  - else the horse must stand, walk or run, lie within 1,879, be no other player's, be alive, and its word `+0x94` must not name an entry of the table `0xAAD29C` whose byte `+0x10` lacks the bits `0x3C` (the unused dynamic-quest table, where `+0x94` stays −1 in the release; docs/re/netscript.md, "The dynamic quests");
  - the riding test above, and none of the horse's `+0x1F4` bits `0xF0`; a failure plays the sound (9, `0x26`) and stops;
  - the point to mount from, by the horse (`0x59A3E0`), on no cell of the nibbles 3 or 5 to 10 (teleports, stairs, entrances and exits).
- **The point beside the horse** (`0x59A3E0`): the rider's heading is the horse's unit facing `(fx, fy)` turned by 90° to `(-fy, fx)`.
  For types 1, 5, 6, 7, 309, 691, 693 and 697 (`0x59A434`–`0x59A465`), mounting uses the horse's `start_bone` position and dismounting uses the horse's own centre `(horse.x, horse.y)` (`0x59A501`–`0x59A518`).
  All other riders take `horse + along·(fx, fy) + across·(-fy, fx)` (floats at `0x89196C`–`0x891994`):
  - type 3 (Battle Mage): mount `(5, −30)`, dismount `(−5, 0)`;
  - `gladiator.grn`: mount `(4, −30)`, dismount `(−8, −1)`;
  - `valor.grn`, `warrior.grn`, `warrior_brown.grn`: mount `(5, −37)`, dismount `(−8, −5)`;
  - `darkelve.grn`: mount `(5, −39)`, dismount `(−4, 0)`;
  - `elve_sorceress.grn`: mount `(42, −34)`, dismount `(27, 0)`;
  - any other model: mount `(5, −36)`, dismount `(−5, 0)`.
- The approach (the sub-state 4): the clicker walks to the point; a player whose point has not moved in more than 3 tries nudges the horse aside, the event 4 to a point within ±50 of it.
  While the clicker is beyond the reach below or walks, a horse of `+0x200` bit `0x10` or bit 8, being mounted, left or ridden, stops it (`0x53D303`–`0x53D316`).
  Within 25 (a player) or 120 (an NPC): both take `+0x200` bit `0x10`, the clicker bit 4 too, is taken out of the world, put on the point, turned to its heading, and plays the slot 165 at the rate 1.0.
  With `Settings.cfg`'s `PICKUPANIM` off (`0x81A690`; on by default) there is no clip and the mount ends at once, as does the dismount.
  An NPC whose horse lies beyond 261, no living hero hostile to it, mounts at once.
- At the clip's end, the horse alive and free: the owners linked both ways, the rider out of the world, `sdk_EQUIP(18)` each to the other, and the rider's bone `Bip01` attached to the horse's `horse_bone` (`0x555300(18)`, Granny's `AttachSequence`); the rider takes the horse's sector, place and floor and plays the slot 169 where his model has it, else 166, at once.
  For the local hero the engine's event of kind 1 with the horse's id passes the control to the horse (**hypothesis** for its handler); then the sound (9, `0x84`, 1, the horse), the stats made again (`0x5796A0`), the horse's bit 8 set.
  The end clears both bits `0x10` (`0x53DC4F`, `0x53DC76`; an NPC's state 12 at `0x4ED3E8`, `0x4ED40F`), so that neither the rider nor the horse holds it while riding.
- **Seen**: docs/re/evidence/horses.md, "Mounting a spawned horse in the starting chapel".

## Getting off and being thrown off

- Shift with a left click on one's own horse standing sends the rider the event `0x101` (taken as 7, `0x6172C0` at `0x6175C2`), which a rider of `+0x200` bit `0x10` drops (`0x52FB7B`), as in a cast before its act (docs/re/ai.md, "The bit `0x10` of `+0x200`"); else it is the dismount (the sub-state 5): the control back for the local player, the attachment undone, the rider put down by the horse (`0x59A3E0`) or at his own place where that cell may not be walked on, on the horse's floor; slot 18 emptied on both, the override ended, the bits cleared, the stats made again; with `PICKUPANIM` the rider plays 167, or 168 below 1 health, then the sound (9, `0x84`, 0, the horse).
- Thrown off:
  - the horse's death, as it plays the slot 173, throws its rider down beside it, standing where alive (`0x53ECA0`, `0x551E40`);
  - the rider's death detaches him, slot 18 emptied on both, and he plays 168, else 173;
  - a player's hero knocked down (the strike's resolution `0x56B130` at `0x56E366`–`0x56E3B9`: a blow of at least its health from an attacker more than 4 or 5 levels above, `rand() & 1`) is thrown off synchronously at `0x56E462` before the critical hit (`0x56E8CC`) and the lethal blow's test (`0x56F8DB`).
    Even when a critical hit multiplies the knock-down's damage (set to leave a ninth of the hero's health) above the hero's health, the horse is already unmounted, stands unhurt and stays his own (**seen**: docs/re/evidence/horses.md, "What strikes a ridden horse: arrows, spells, knock-down and lethal blows");
  - a lethal blow on a rider (`0x56F8DB`), where no knock-down took the blow first (an attacker at most 4 or 5 levels above, a player knocked down twice already, or an NPC rider; docs/re/fight.md, "A knock-down"), leaves him 1 health and kills his horse instead (**seen**: docs/re/evidence/horses.md, "What strikes a ridden horse: arrows, spells, knock-down and lethal blows");
  - a script's `Morph` of a ridden horse.
- The creatures' update (`0x5375C0`) puts a rider whose horse no longer exists back into the world, and one whose horse is dead on his feet, the owners unlinked (the horse lost), the local player's interface told.
  The second is `0x52D610` (at `0x537C1C`), for a rider out of the world whose `+0x1EC` names a creature in the AI's state 9, in the action 6 or of the health 0, and not of `+0x14` bit `0x2000000`; it clears both bits `0x10` (`0x52D773`).
  A creature in the world whose `+0x1EC` names a horse or the type 1879 is seated on it again by `0x52D7A0` (at `0x537DA9`): the horse takes bit 8 and loses `0x10`, the rider takes bit 4 and ends without `0x10` (`0x52D8B9`–`0x52D8EE`; the rest of it not read).

## The control and the gait

- The engine's controlled object (`+0x13C`) is the horse while riding: a click on the ground moves the horse (the event 4, `0x617030`), a click on an object sends the rider the event 7, and the right button's art sends the horse the event `0x105`.
- The moving action (`0x4F4770`) hands a rider's movement (`+0x150`, 21 words) and his gait (`+0x1F8`) to his horse, the local player's or one of no master, and he stands; a follower's horse walks to the master once farther than 270, to within 200, at the master's gait.
- The cell update (`0x5941A0`) copies a ridden horse's sector, place and floor into its rider at each move.
- The horse walks and runs by its own `Creature.pak` speeds (`+0x26`, `+0x28`) times its pace, `w0` of its class, times the game's speed (`0x4F75F0`); Shift makes a run a walk, as for the hero on foot.
- The rider plays 169, else 166, across standing, walking and running (actions 0, 1, 2, 3 and 5; `0x5467A0`); the horse plays its own standing, walking and running slots, holding nothing, and the rider sits on its `horse_bone`.
- A horse whose rider is a player is never taken away for its distance from the hero (`0x5375C0`).
- The motion slots of riding (the names' table at `0x8E8708`, 36 bytes an entry, riding slots from `0x8E9DF0`; 234 at 0-based index 249, `0x8EAA0C`): 165 the mount, 166 the ride, 167 the dismount, 168 the death on horseback, 169 the idle on horseback, 193 and 194 the one-handed attacks, 195 and 196 the bow's, 197 to 200 the spells', 234 the crossbow's.

## The cells and the buildings

- The cell test `0x4EBCA0` has no case for a horse.
- The step test `0x4F7E10`: a ridden horse, any horse of an NPC's id, or a creature of `+0x1F4` bits `0xF0` may not step onto a cell of the nibbles 3 (a teleport) and 5 to 8 (stairs).
- The put-in `0x5FCCB0` moves no horse between floors: an entrance (the nibble 9) takes in no horse, a teleport moves none, and the stairs' change of floor passes over it; so a rider stays on the ground and enters no building.
- A ridden horse has an id above 16, so every living creature in its way stops it, the townsfolk and the soldiers too, but while it tramples.
  The step test `0x4F7E10` and the unseen check `0x54A6D0` both inspect the stepping horse's own id (`+0x0C` above 16), flags and state rather than its rider (`+0x1EC`), with no exception for a player rider (**confirmed** by code).
- `sdk_ENGINE_TP` and `Teleport` (`0x54D9D0`, `0x491D40`) move the horse, which carries its rider, and refuse a dungeon's sector.

## Fighting from horseback

- The rider's attack slot (`0x5467A0`, the action 4): a crossbow (the classes 12 and 14) 234; a bow (7 and 13) 195, else 196; anything else 194, else 193.
  He fights from his own state 4 (`0x4E0300`), not turning himself and waiting while his horse walks; the horse never fights.
  The reach is the mean of the rider's own type size and the target's (`0x4DBC60`; docs/re/fight.md, "Who fights: the test of the levels").
  `0x4DBC60` never substitutes the mount's size 130, which applies only where the horse itself is passed (such as trample at `0x59745A`).
- **The rider's attack** (**confirmed** by code): the stats' recomputation (`0x5796A0`), after the effects (`0x57C549`–`0x57C634`), weighs the `A` multiplier (`+0xE6`) of a creature on a mount (`0x552660`) by the riding skill (22, its base and its bonus, at most 255, 0 without it).
  It multiplies `A`'s multiplier by `(c(s + 1) + 0.5)/100`, of the skills' curve `c` (`0x566070`'s form) of `ReitenSkOff` 67, `ReitenSKLev` 30 and `ReitenSKMW` 100 (`0xAD578C`–`0xAD5794`): 0.675 without the skill, 1.005 at 30, 1.335 at most.
  The skill's tooltip line `T1166` (`0x566070` case 22; docs/re/character.md, "The skills' effects") evaluates the same curve at `s` instead of `s + 1`, disagreeing with combat by one level.
  **Seen**: a Seraphim without the riding skill had `A` multiplied by 0.675 on horseback (docs/re/evidence/horses.md, "The rider's attack: Seraphim without riding skill").
- A ridden horse that the event `0x100` reaches (a fight's order: its group's alarm, a guard's foe, a follower sent, a script's `Attack`) sends it on to its rider, the forwarding testing that the creature at its `+0x1EC` is no horse (docs/re/ai.md); a hostile's horse under the cursor gives way to its rider (docs/re/cursor.md).
  Of those, only a group's alarm reaches a fill's black horse: the horses are no guards, no followers and no scripts' creatures.
  The forward tests nothing of the rider: a player's hero takes the event as any creature does, the AI's state 4 against the event's creature, as at a click on it, unless its bit `0x10` drops it or it fights already (docs/re/ai.md, "Foes among the creatures").
  The horse drops the event itself while it holds `+0x200` bit `0x10`, in the mount's and the dismount's clips and its rider's cast before its act; the mount's end clears the bit on both ("Mounting" above), so that neither holds it while riding.
- **The hero's horse and the alarm** (**confirmed** by code and on the data, the 20 trees, unless marked):
  - a horse keeps under its rider and its owner the group that its making gave it (docs/re/ai.md, "Groups");
  - a ridden horse is in the AI's state 0 but from each walk's order to its next tick (the state 2, docs/re/ai.md, "An order to walk: the event 4"), so that its group's alarm reaches it and goes on to the hero who rides it;
  - the stables' horses, the start script's `CreateNPC`s of no `0x11` and the restocked ones (`sdk_OBJ_CREATE_NPOS` in the trader's update), are of no group, so that no alarm reaches a horse bought or stolen from a stable;
  - of the trees' horses that a hero may mount, three have a group by `CreateNPC`'s `0x11`: region 7's 551 and 554 of the group 702, with quest 702's man of the type 668, peaceful; and region 16's 550, alone in the group 1603, which the alarm passes over as its own raiser;
  - a fill's black horse 261 has its fill's group but is hostile, a foe for the cursor ("Deaths" below; docs/re/cursor.md, "The horses' looks");
  - the group 702's members, the man peaceful and the two horses, take up no target (the idle handler's take-up is a hostile's, docs/re/ai.md, "Foes among the creatures"), and the hero's clicks and trample strike none of them, the clicks no peaceful creature (docs/re/cursor.md) and the trample the hero's near hostiles alone;
  - so that group's alarm reaches the hero only where another's blow strikes one of them, and sends him at a foe where that blow kills it, the foe then the hero himself (**hypothesis**: never in play; the quest's change morphs the three into foes, which throws a rider off).
- The black rider's horse (261) circles the local hero with a bow in its rider's hands ("The black riders" below; the mark 10 is the black rider's alone).
- Each class's executor plays a `Hardhit` on horseback by the rider's 194, blended in over 0.2 once at its attack speed, the rider turned to its target first (`0x4DBAD0`), where on foot it plays its own clip.
  The Gladiator's (`0x4FF0B0` at `0x502B01`), the Seraphim's (`0x5038F0` at `0x505EC6`), the Wood Elf's (`0x50AC00` at `0x50C35D`), the Dark Elf's, the Vampiress's and the Dwarf's all push the same slot, blend and rate, testing the rider at their start (`+0x14` bit 2 with a mount).
  **Seen**: the horse and rider turned together and played slot 194 at the rider's attack speed (docs/re/evidence/horses.md, "Hardhit on horseback: Seraphim turning and playing slot 194").
- **The mount's turns** (**confirmed** by code): the rider's orders turn the mount, not the rider, who sits on its bone, by one of three turns.
  Each is a `__thiscall` on the rider with the vector's x, y and z as whole numbers, which finds the mount (`+0x1EC`, `0x5FE000`) and hands the mount's `0x44DD90` a vector of floats, its facing and its model's direction (docs/re/drawing.md, "The models' turn"):
  - `0x4DBAD0` turns the vector by the angle `a` of −0.79 rad (the float `0xBF4A3D71`), +0.79 rad for a rider of the types 6 and 7, the Vampiress's two forms: `x′ = x·cos a − y·sin a`, `y′ = x·sin a + y·cos a`, its z kept;
  - `0x4DBB70` turns it so by +1.479 rad (the double at `0x890ED0`), and not at all where the mount is the boat 1879 (`+0x10` `0x757`, "The types and the links" above);
  - `0x4DBC10` hands it on as it is.
  The world's x runs down the screen to its right and its y down to its left (the cells' projection, docs/re/drawing.md, "The models' turn"), so that a positive angle turns a vector clockwise on the screen: by `0x4DBAD0` the mount heads 45° anticlockwise of its target, which stands ahead of it to its right, on its rider's right hand, and for the Vampiress 45° clockwise, the target ahead to its left; by `0x4DBB70` it heads 85° clockwise of its target, which stands off its left flank, a little ahead; by `0x4DBC10` it heads straight at it.
  Why the turns differ is not read (**hypothesis**: the riders' clips strike, throw and shoot off the horse's flank, the hand's side to the right, the Vampiress's to the left, and a bow's to the left at right angles, as the frames show; docs/re/evidence/horses.md, "The mount's turns across four classes").
  Who turns by which:
  - `0x4DBAD0`: the Gladiator's, the Seraphim's, the Dark Elf's and the Vampiress's executors at every art's first run, to the order's target, else its point, the target the rider himself for an art of the launch type 5 ordered on another creature and one of the type 2 (docs/re/arts.md, "The maker's turn"); every class's `Hardhit` before its clip, the generic 1001 (`0x50E1F1`) and the Dwarf's 1079 (`0x5189A8`) among them; the Daemon's forms to a target; and, inlined with the same angles in the attack's action (`0x4E4CF0`), the rider's plain attack of a weapon in the hand, as the attack starts (`0x4E50CC` to `0x4E516B`) and again at each tick while it plays (`0x4E65D5` to `0x4E667C`), to its target;
  - `0x4DBB70`: the Wood Elf's executor at an art's first run where the order has a target (`0x50BFE8`); and, inlined with the same angle and the boat's exception in the shot's action (`0x4DCB80`, `0x4DCF82` to `0x4DD034`, docs/re/fight.md, "The archers"), every rider's shot of a bow or a crossbow, an art's or a plain one, as it starts and again at each tick while it aims (`0x4DD7CC`), to its target, else its point;
  - `0x4DBC10`: the spells that turn their caster (docs/re/arts.md, "The spells' cast"), the fireball's act again (`0x52364D`), and the Daemon's breath 1102.
  Both `0x4E4CF0` (`0x4E50CC`, `0x4E65D5`) and `0x4DCB80` (`0x4DCF09`, `0x4DCF82`, `0x4DD645`) test `+0x14` bit 2 and `+0x1EC` alone (not `+0x200` bit 4), so fill black riders turn their mount too.
  The generic executor's, the Dwarf's and the Daemon's other arts turn no mount (their first runs turn on foot alone); the Dwarf's guns 1085 to 1087 turn him by `0x44DD90` whether he rides or not (`0x518CB6`, `0x518D47`, `0x518DD8`, the maker's own `0x44DD90`), what that does to a rider on his horse's bone not seen.
  **Seen**: all three turns, including per-tick turning on plain melee strikes and bow shots, matched the code's vectors across four classes (docs/re/evidence/horses.md, "The mount's turns across four classes").
- The arts: the event `0x105` reaches the horse, whose handler (`0x52FEEB` on) takes the rider's art and asks `0x4D1BE0` (a weapon art) or `0x4D25A0` (a spell) with whether the rider holds a ranged weapon; allowed (no flag bit 0, or bit 1 with a bow or crossbow), the event goes on to the rider; forbidden, the art's slot makes the horse's override.
  Such a slot shows the horse's images and its tooltip the horse's description; an art's tooltip tells `UI_HORSE_CANTCAST` or `UI_HORSE_ONLYWITHBOW` by the same flags (docs/re/arts.md).
- The override, the trample, starts where the horse's timer has run out (`1 − [+0x4E8]/[+0x4EC]` at least 1) and it holds no effect 24: the effect 24 (`0x582D50`) of the value `0x552B90`, the factor `0x552D70` and the seconds `0x552EF0`, and the timers `+0x4E8` and `+0x4EC` of the horse and the rider set to `0x552F60`; the adder sets `+0x2B7` bit `0x10` and makes an object 842 at the horse (the FX event `0x42`); the horse's death ends it.
  Because `0x52FEEB` (`0x5300BE`) checks only the ridden horse's `+0x4E8`/`+0x4EC` while the art-slot bar (`0x6E359D`; docs/re/interface.md, "The slots' drawing") reads the hero's `+0x4E8`/`+0x4EC`, mounting a fresh horse while the first horse's cooldown runs lets the new horse trample immediately while the bar still shows the hero's remaining time.
  With `s` the rider's skill 22, `c = 0` below 1, else `1 + 98·(1 − 1/((s − 1)/100 + 1))` (`0x565D70(1, s, 100, 50)`), `L_h` and `L_r` the horse's and the rider's levels (the constants at `0x891230`, `0x890670`, `0x890D9C`, `0x890CB0`, `0x890C88`):
  - the damage, `⌊w2·(min(L_h + s, ⌊1.25·L_r + 0.5⌋) + 9)·0.1 + 0.5⌋·(1 + 0.01·c)^1.5`;
  - the most a creature takes, `⌊w1·(L_h + 9)·0.1 + 0.5⌋·(1 + 0.01·c)`;
  - the seconds, `(1 + 0.01·c)·HorseOverrideTime` (10, `0xAD5704`);
  - the regeneration, `w5/(1 + 0.015·s)`, 20 without a horse or a rider.
- The trample (`0x5941A0` from `0x596E48`), at each rendered frame in which a horse of `+0x2B7` bit `0x10` holding the effect 24 (its rider a player) advances by at least 1 world unit (`+0x379 >= 0x10000`, `0x5953C0`–`0x59545B`), takes each of the local hero's near hostiles (`0xAD3CE0`) within two thirds of the reach while the effect's value lasts:
  - a big creature (`0x426CB0`) against a horse below the level 50 and of a class below 8 stops the horse, takes one strike and ends the pass;
  - any other not down already is knocked down (the creature event 3 with 50, `+0x24D` 50, the slot 173, its timer held 3 s, `+0x200` bit `0x40000`), with an object 842 made at its place, at its neck else its root (`0x44CB80`, `0x5975E2`), and another at the horse's place and neck (`0x597857`);
  - one down already (`+0x200` bit `0x20000`, `0x5974C0`) is not knocked down and takes no 842, while the horse's 842 (`0x597857`) and the strike below (`0x597B41`) still run on every such frame it stays within two thirds of the reach;
  - the horse strikes it for a fixed amount, the lesser of the effect's value and its factor (`0x4EA3F0`, `0x597B0C`), and the health taken is taken off the value, which spent ends the effect.
    The value is the effect's `+0x4`: the strike takes the health off it, and once it is spent sets it and the seconds `+0x18` to 0 (`0x597B5C`–`0x597B71`).
  Holding the bit without the effect, it strikes the local hero within two thirds of the reach, its target word naming itself (`0x597132`; **hypothesis**: a defect; who has the bit so not read).
- A shot from horseback divides its range factor by 3, 2, 1.6 or 1 by the struck one's skills 7 and 22 (docs/re/fight.md, "A strike's resolution").
- While riding, the rider's most health (`0x5658F0` at `0x565D05`) is times `1 + 0.01·0x565D70(w3, L_h, 100, w4)·min(1, (L_h + 9)/(L_r + 9))` (`0x5527F0`, `0x5526C0`), rounded; the mount's slot 0, its bridle, counts in the rider's items' bonuses (docs/re/sets.md).
  The share is 0 for a rider of no player's (an id above 16), whose most stays.
  The stats made again at the mount and at the dismount keep the current health, held at the most (**seen**: docs/re/evidence/horses.md, "Rider's current health kept across mount and dismount").
- The horse earns with its rider (**confirmed** by code; docs/re/fight.md, "The mount's and the rider's share"): each kill's experience that its rider takes goes to the horse too, whole, by the same `addExperience` (**seen**: a horse 551 rose from level 2 to 3 over its rider's kills; docs/re/evidence/fight.md, "The mount's and the rider's share: a riding Seraphim's kills").
  A kill of the horse's own trample goes to the horse and to its rider, worked out at the horse's level (**seen**: a level-1 horse and its level-8 rider took 27 each from a level-1 goblin, the horse first; docs/re/evidence/fight.md, "The trample's kill: a horse's strikes and kills under the Seraphim").
  The horse rises by it through the heroes' own levels, from the points of its level's start, and the level's setter holds a horse's level at 250 alone, not by its sector (`0x564D60` at `0x5654EB`); so its trample, its rider's health bonus and its price grow as it is ridden in fights.

## The black riders

### The pair's making

- Only `FillSector` (`0x47C610`) makes a rider: right after the ranks' rolls, a creature of the type 261 that the creature maker made takes a rider in the branch `0x47E863`–`0x47EFA5`; a `CreateNPC` of 261 (in the trees, as `res:19589` at 1543,1190) is a riderless horse.
- The creature maker destroys the items it was given for a 261, so the horse holds none.
- The rider, a 256, is made without a place (`sdk_OBJ_CREATE_NPOS`) and never put into the world; its model is loaded, and the horse's where it was not.
- The two are linked as a mount (`0x55C640` both ways at `+0x570`, slot 18 at `+0x1EC` both ways with `+0x14` bit `0x80`), the rider's `Bip01` attached to the horse's `horse_bone` (`0x555300(18)`), and the rider takes the horse's sector, place and floor.
- The branch sets neither the rider's `+0x200` bit 4 nor the horse's bit 8 nor the horse's `+0x263`, and plays no mount's clip or sound; every copy of a horse's place into its rider (the cell update `0x596D7D`, `0x59879F`, the trample, the teleport) tests the horse's bit 8, which only the mount's end, two network handlers and the model's load of a horse that already has a rider (`0x5559E0`) set.
  **Seen**: the horse of a woken pair came beside the hero while its rider's cell stayed where it stood, the rider striking from the saddle (docs/re/evidence/horses.md, "Black riders seen in the fill of 48,22").
- The rider's flags word `+0x1F4` is exactly `0x80001` (hostile and a boss), the horse's 0; both are put on the side 5, the undead's.
- The rider's level is the run's `L` through the level's setter `0x564D60(L, 1, 0)`, with a boss's hold and the boss's health factor (**seen**: at level 31, 7,206 health and horse 1,579; docs/re/evidence/horses.md, "Black riders seen in the fill of 48,22").
  The horse's level is `L`, one or two more on a dungeon's sector, or the champion's marker 1 where its rank's roll made it one; its class byte stays 0, so its class is 1 and its pace 140.
- The rider's weapon by `rand() % 2`: 0 the magic short bow 1811 (a bow), 1 the tribal axe 1778, made by the item maker `0x5D5080` at the rider's level on bronze's scale with the key 0 and held (`0x54B130`); the rider takes no `MakeGroup` item, spell, name or group.
  The level is the rider's `+0x3FE` brought to bronze's scale (`0x5522D0` at `0x47EAFE`), and the item maker reads the run's difficulty itself, so that on silver and above the weapon takes that difficulty's share of the elements and its magic bonus (**hypothesis** by code, not seen on silver or above).
  The rider's level setter (`0x47EA52`) has recomputed its stats before the weapon is made and held, and the hold recomputes them only where it can attach the weapon's model, which it cannot as the fill makes the rider (docs/re/fight.md, "When a held item counts").
  The weapon counts from the rider's first drawn frame, and until then the rider fights without it, at the attack speed 140, with `Creature.pak`'s damage and an `A` of no weapon (**seen**: six level-28 riders at 48,22 had 140 undrawn, bow riders 156, 157 and 159 once drawn, shooting at 2.8 undrawn and 3.18 drawn; docs/re/evidence/fight.md, "When a held item counts: the black riders of 48,22").
- A sector's `Enter` that makes its kept creatures again makes a kept 261's rider from the record after it, where that record is of the type 256 (`0x493E2B`–`0x494221`): at its kept place, with its kept flags, side, level and items, out of the world and linked as above.
- The fills of 261: 35,38, 48,22 and 66,38, all hostile; 256 alone, a rider on foot, is in 16 fills more.

### Who steers

- The rider runs the whole AI and its moves go to its horse: the moving action (`0x4F4770`) of a creature of `+0x14` bit 2 with a class-4 mount hands its movement block and its gait to the horse and stands; its own speeds (50, 50) are used only on foot.
- The horse runs its idle handler `0x542B20` on every world tick while in AI state 0 (`0x53983C`, regardless of `+0xFE`; flags `+0x1F4` 0, class 4).
  At every tick, including before its first fight, a 261 whose rider has mark 10, stands (`+0x150` 0) and is in AI state 0 copies its sector, place and floor to the rider and sets `rider.+0xFE` to 1 (`0x54443E`–`0x5444AC`), bypassing both the hero's look moving-400 gate and the dormant timer.
- Neither strolls nor fidgets (`0x54EA30` returns at once for a creature with a mount, its `+0x1EC` at `0x54EA53`, and for any 261 at `0x54EA61`, before its roll), the rider flees at no low health (the mark 10 is not among the specials' fleeing marks) and never gets off by itself.
- The mark 10's remount on foot (`0x4D5923`–`0x4D5A93`) keeps the horse of the near hostiles' list whose distance is above the best so far from 10,000, and then mounts only where it is below 1,024, so it never mounts (**hypothesis**: a defect, the nearest within 1,024 meant).
- The mark 10 is the black rider's alone (`0x43C540` gives it to 256 and no other).
- With a bow, the moving horse goes to the local hero's place plus the vector from the hero turned by +45° for an odd id or −45° for an even one, lengthened to five times the reach where shorter than four times, within 600 of the hero, else to the hero, at a run (`0x4F4A85`–`0x4F4C4D`).
  A standing one sets its gait to the run and sends itself the event 4 to the same point turned the other way and not lengthened, of the mode 0 (`0x5455A4`–`0x5457BB`), which stops a creature and so leaves the standing horse where it stands (**confirmed** by code; docs/re/fight.md, "A rider at range").
  **Seen**: horses of riders shooting from 313, 593 and 705 stood at one place through all their updates with gait 2 (docs/re/evidence/fight.md, "A rider at range: its horse standing between its shots").

### How they fight

- With a bow (the AI's state 8): the rider decides as any archer, shooting from the saddle (slot 195) from 250 to 650 in its decision's update and at any other distance within 800 at the update after, whatever the line and cutting a walk (**confirmed** by code; docs/re/fight.md, "A rider at range").
  For type 256 riding, the clip plays at twice its rate (`0x4DCDCC`, **confirmed** by code): rate 2.8 at attack speed 140 before its first drawn frame and 3.12 to 3.18 after its bow's 811 counts ("The pair's making" above).
  Its `BRID_HORSE_ATTACK_BOGEN_L` plays at 3.5 under `GameSpeed`, loosing its arrow at the fourth tick after the order and ending at the sixth (**seen**: docs/re/evidence/fight.md, "A rider at range: its shot of six ticks").
  It never backs off or goes round, goes to melee as any archer in one case of two where its target attacks it from near, comes on from 800 and gives up beyond 2,000 (**confirmed** by code; **seen**: docs/re/evidence/fight.md, "A rider at range: its decisions" and "A rider at range: its sub-state 1").
  The shot leaves it idle, and its horse wakes it at once, so that it takes its target up at the tick after the shot's end and decides at the one after that, not waiting for the hero's look (**seen**: shooting at the decision from 313 and 593 and at the update after from 705; docs/re/evidence/fight.md, "A rider at range: its horse's wake").
  Its distances are measured from where it last stood idle, which its come-on never moves: a rider whose target stood 1,080 from that place ordered the come-on at each update for 30 s and never shot, its horse riding about the target 483 to 835 from it and then standing (**seen**: docs/re/evidence/fight.md, "A rider at range: its come-on from where it last stood idle").
- With the axe (the AI's state 4): it waits while its horse moves, then turns its mount by −0.79 rad (`0x4E50CC`, `0x4E65D5`) and strikes by the slot 194, not turning itself; the reach is the mean of the two sizes, 130.
- The charge, one melee decision in eleven of a riding mark 10 (`0x4D5A98`, `rand() % 11` above 9, testing `+0x14` bit 2 alone while standing or walking at `0x4E1351`): sub-state 11 runs at its target for at most 20 updates (`+0x12B` below 20, `0x4E2E93`–`0x4E2EFC`) until within `reach − 15`, then resets `+0x12B` to 0 and strikes in passing with no clip (`0x4EA3F0`).
  The strike makes an object 842 at the target (the value 1002, the green hit sparks at its neck, which 842's start takes for any value but 1015, 1016 and 1077: `0x4E2FE6`–`0x4E308D`, **confirmed** by code; docs/re/effects.md, "The hit sparks") and orders a pass-through leg to a point 400 from the target along its heading turned ±30° by a coin (`0x4E2F4B`–`0x4E2F62`).
  In sub-state 12 (`0x4E325A`–`0x4E3356`), while standing within 300 of the target it orders up to 10 further ride-away legs (`+0x12B` below 10), each to a point 400 from the target (`+0x1C`, `+0x20`, `0x4E32C8`–`0x4E32E8`) along its heading turned ±30°.
  At 300 or more away, in one case of three it charges again, adding effect 24 of value 0 for 10 s to itself and its horse (the floops, the horse passing through creatures; its trample strikes nothing, being no player's).
- The horse never strikes; the event `0x100` that reaches a ridden horse goes on to its rider (docs/re/ai.md); the hero's cursor over the horse gives way to its rider (docs/re/cursor.md).

### Deaths

- A lethal blow on any rider leaves it 1 health and fells its horse (`0x56F8DB`–`0x56F98C`), posting no kill (**hypothesis**: so the horse gives no experience and no drop).
- The dying horse throws its rider off at the point by it (`0x53ECA0`), who fights on foot at 50, never mounting again.
- The rider's death on foot is an undead's last (class 5's case 7 of `0x532E3C`, docs/re/fight.md): no dying clip, the dust of 781's variant 4, a boss's reward (`30 + 90·E` experience, twice); on horseback, by no strike, its model would take 173, having no 168.
- The horse left alone keeps the side 5 and no flags: it stands where it was, a foe for the cursor.

### Open

- Whether anything in play sets the fill's pair's `+0x200` bits 8 and 4 (the seen horse came apart from its rider's place).
- Whether anything posts the kill of a horse felled in its rider's place.
- The rider's own heading while attached, which the charge's legs read.

## The horse's button, the call and the horse left alone

- The portraits' column (`cUI_Mercenary`) shows the horse's button while a hero owns a horse, ridden or not (`0x6D7A5C`–`0x6D7AE0`), its tooltip the control's text, and under the portrait the mount's bar, its health's share.
  Its left click (`0x6D6C70`): within 250 of the horse the event 7, the ride order; farther the event `0x116`, the call; its right click takes the item of the horse's slot 0 into the backpack.
- **The bridle** (**confirmed** by code): the horse is the hero's own by its link (`0x55C630`), ridden or not.
  - The button's right click (`0x6D6EDB`) takes the item of the horse's slot 0 (`0x556F50(0)`) into the backpack at its first fit (`0x5DABA0`, `0x5D9F00`), out of the slot (`0x556A30(0, 1)`); with no item there, or no room, nothing happens.
  - A bridle (29) of the backpack used with the right button, which no slot of the equipment takes (`0x6C0D96`), goes onto the hero's own horse's slot 0 where the hero may use it (`0x54ABE0`; not the Dwarf), out of the grid (`0x5DA630`), the item that slot held before into the cell it left; without an own horse nothing happens.
  - Neither `0x6C0D96` (`0x54ABE0`, `0x556A30`) nor `0x6D6EDB` (`0x556F50`, `0x556A30`) checks whether the horse is alive (`0x549080`), so putting, swapping and taking a bridle all work on a dead unridden owned horse while its body exists.
  - The ridden horse's slot 0 is the first of its rider's items in the stats (`0x552660`, docs/re/sets.md): its values, its sockets and its set count while the rider sits on it.
  - A stable's horse holds its gear in its slot 1 (`EquipNPC`, `0x54ACC0`), which the restock copies and which none of these reads, so a horse bought or mounted from a stable comes with its slot 0 empty.
  - **Seen**: equipping a bridle 3197 from the backpack raised the rider's resistances and right-clicking the horse button returned it to the backpack (docs/re/evidence/horses.md, "Equipping and removing a bridle from a ridden horse").
- The call (`0x530D68`): a living horse of an id above 16, the hero on the ground (`+0x24` 0) and outside the places of `0x63D260` (**hypothesis**: the dungeons); where the horse was updated within the last two ticks, lies within 1,200 and a way leads to the hero (`0x4F7710`), it walks to the hero's place plus `R(0, 50)` along each axis; else it is put near him (`0x4EBF20` at `0x530EB1`); then the sound (9, `0x25`) and the hero goes to mount it.
  The call finds the horse by its id in the object manager (`0x5FE000`), wherever it stands and whether its sector runs or not.
  The put (docs/re/ai.md, "Put near the master") takes the hero for the horse's master by the horse's link `+0x570`, and its 63 points 1,024 over the camera's zoom from him.
  It moves the horse by `sdk_ENGINE_TP`, which puts it back on the timer (`0x640640`) and into its sector's list, onto the first of those points where the horse may stand and from which a way leads to the hero's place.
  From that point the horse walks to the hero's place at the put, to stop within 350 (`+0x174` 1, `+0x176` 350; docs/re/movement.md, "Searching again").
  With no such point the horse is put on the hero's own place.
  The floors play no part in it: the call wants the hero's floor byte 0 (`0x530D75`), and a horse on the ground has 0 too, so that the points, the move and the hero's place are each taken on the ground (**confirmed** by code; docs/re/ai.md, "Put near the master").
  **Seen**: a horse left some 2,250 cells off came to stand 19 cells from the hero, who ran to it and mounted it; after a save made with the horse so far and its load from the main menu, the call brought it again (docs/re/evidence/horses.md, "A horse left 2,250 cells away, saved, loaded and called").
  **Seen**: the horse brought so after the load was walking 6 s after the call, and was found later at 3196,2514, on its way from 3207,2510 to the hero's place at the call, 3191,2519 (docs/re/evidence/horses.md, "A horse left 2,250 cells away, saved, loaded and called").
- Nothing makes an owned horse follow its owner; the first AI update passes over every class-4 creature (docs/re/ai.md), so a horse stands where it was left (**hypothesis**: by the absence of a reader).
  **Seen**: after a save made with the hero some 1,130 cells away and its load from the main menu, the horse stood 11 cells from where it had last been seen walking (docs/re/evidence/horses.md, "A horse left 2,250 cells away, saved, loaded and called").
- An owned horse left within 500 of its owner is ordered off at every tick while the owner fights or the local hero's nearest hostile stands within 300 of that hero, and at each blow on its owner on foot within 350 of it, yet never moves.
  The melee state undoes the order at its next tick, a defect of the original (**confirmed** by code; docs/re/ai.md, "Foes among the creatures"; **seen**: docs/re/evidence/ai.md, "The Seraphim's horse sent off at her blows" and "The Gladiator's horses and goblins sent off").
- A horse is unregistered from its sector beyond 6,900 from the local hero as any NPC (`0x537943`–`0x537AB7`), but one ridden by a player: the exemption tests the rider's slot `+0x1EC` (an id from 1 to 16) and a follower's master `+0x251`, not the owner's link, so that an owned horse left alone is not exempt.
  The test runs in the creature's own update, where its sector lies outside the 3 × 3 about the hero (its record's `+0x30` without `0x800`, `0x634840`): it takes the creature out of its cell (`0x5FC8B0`), off the timer (`0x640620`, at `0x537A64`) and logs its sector; the creature stays in the object manager and its sector's list.
  A sector that leaves the 3 × 3 takes its creatures off the timer itself (`0x6262A0`, `0x5FE930(sector, 0)`), so that a horse left behind as the hero walks or is teleported away is not updated and never reaches the test, and its sector's return puts it back (`0x5FE930(sector, 1)`); only a creature still updated outside the 3 × 3 is unregistered so.
  **Seen**: a probe of the unregistering (`0x537A62`) was never reached while a horse stood some 2,250 and later 1,130 cells from the hero, through two saves, two loads from the main menu and two calls (docs/re/evidence/horses.md, "A horse left 2,250 cells away, saved, loaded and called").
- The idle action (`0x544890`) of a creature whose `+0x1EC` names a player not in the saddle empties slot 18 on both and clears their bits (**hypothesis**: only a horse reaches it).

## Health, harm and death

- A healing potion drunk by a rider heals his horse by the same share (`0x5CAC1E`); the trader's heal makes it whole.
  **Seen**: a potion heals a ridden horse by its share rather than the rider's gain, drinks nothing when the rider is full, and skips an unridden owned horse (docs/re/evidence/horses.md, "Healing a ridden and an unridden horse by potion").
- A horse with a rider is a foe of whoever is hostile to its rider (`0x423580`); an unridden horse keeps the horses' side 4, which the hostile sides take for a friend, so monsters leave it alone; a purchase changes no side.
- **What strikes a ridden horse** (**confirmed** by code): nothing takes its health while a hero rides it, and every hit that reaches it strikes its rider.
  - **The side.**
    The side is the rider's only where the horse is the one asked about; where it asks, it answers by its own side 4, whose row is the heroes' (docs/re/fight.md, "Sides", "A ridden horse's side").
  - **The hit's gate.**
    A hit is the event 5 at the struck creature, and its handler drops it at once (the case 5 of `0x52E590`, `0x531DC8`–`0x531E9A`) for a struck one without health, dead or dying (the AI's state 9, the action 6), in the action 7 (not read) or in a talk (the AI's state 10), for an attacker farther than 1,500 (`0x5370B0`), and for an attacker, another creature than itself, that is not hostile to it (`0x548F60` of the attacker, at `0x531E62`), which it tells the log.
    So a hit of the heroes' foe that reaches an unridden horse comes to nothing, that foe a friend of the side 4, and one that reaches a ridden horse stands, by its rider's side: the rule of the sides is what lets a hit at the horse through.
  - **The hit handed on.**
    Then a struck creature of `+0x200` bit 8 that is a horse, or the boat 1879, with a creature in its slot 18 gives the event to that creature's handler and takes nothing of it (`0x531FC0`–`0x532025`, where the hit is resolved on this machine).
    The rider's handler runs it from its head, so the strike's resolution `0x56B130` is the rider's: its defence, its resistances, its health.
    A lethal blow there leaves the rider 1 health and fells the horse ("Getting off and being thrown off" above): the one way a ridden horse dies.
  - **Where the rider is found.**
    The rider is out of the world's cells from the mount on (`+0x14` bit 2), and what gathers creatures goes by the sectors' lists and not by the cells, testing no bit 2: an arrow's way (`0x5FFC70`), a place's reach (`0x5FF7C0`), the guards' nearest foe (`0x4EEE40`).
    The mount leaves him in the list of the sector he mounted in, the take-out `0x5FC8B0` unlinking the cell's chain alone, and the horse's update copies its place into him at each move (`0x596E0B`).
    At the first move that takes the horse into another sector that update takes him out of his sector's list (`0x5FEFF0` at `0x596DD4`) and asks the new sector's list for him (`0x5FEE50` at `0x596E02`), which refuses an object out of the world: from then until he gets off, he is in no sector's list.
    So in the sector of the mount both are found, at one place, and after the first crossing of a sector's border the horse alone.
  - **What follows.**
    A foe's strike at its target, the hero by his id, lands on the rider himself, whichever holds.
    A spell's object gathers every creature in its reach that is hostile to its caster (`0x5AB490`: `0x548F30` of the creature, so the horse by its own side) and sends each its hit: in the sector of the mount the rider's own and the horse's, handed on to him, so two strikes on the rider for one hit, and after a crossing the horse's alone, one.
    An arrow takes its target of those on its way, else the first found (docs/re/fight.md, "The archers"): the rider where he is listed, else his horse, and either way the rider takes the hit; the arrow's turning aside (`0x561090`) is asked of the one it found, so of the horse's stats after a crossing.
  - **A foe's own choice of a target** names the hero: the idle hostile's is the local hero, and its look among the creatures of its sector takes one of another side only where it fights, which a horse never does (docs/re/ai.md, "Foes among the creatures").
    But two lookers take a horse that does not fight, each in two cases of three within 800 in its own sector: one of the side 5 the hero's ridden horse, which `0x423580` makes hostile to it by its rider's side, and one of the type 75 any horse, to which it is hostile ridden or not.
    The guards' behaviour may take the horse too, the nearest creature hostile to the guard, the first listed of two at one distance (`0x4EEE40`, its test `0x548F60` of the guard, so the horse by its rider's side); its strikes at the horse then land on the rider (**hypothesis**: by the code above, not seen).
  - The fill's black horse has no `+0x200` bit 8 unless something sets it ("The black riders", "The pair's making"), so a hit on it is its own, by its own side 5.
  - **Seen**: melee strikes hit the rider directly, spell hits struck twice in the mount's sector and once through the horse after a crossing, and the horse's health stayed full (docs/re/evidence/horses.md, "What strikes a ridden horse: melee and spells under god mode").
  - **Seen**: arrows hit the rider directly in the mount's sector and through the horse after a crossing, knock-down threw the rider off leaving the horse unhurt, and a lethal blow left the rider at 1 health and felled the horse (docs/re/evidence/horses.md, "What strikes a ridden horse: arrows, spells, knock-down and lethal blows").
- A ridden horse takes the whole kill experience its rider earns: the single-player branch of the experience event (`0x5319B1`–`0x531A37`) calls `addExperience` (`0x57E160`) on the mount's stats with the same whole amount ("Fighting from horseback" above; docs/re/fight.md, "The mount's and the rider's share").
  **Seen**: a level-1 horse rose to level 4 and 5 as its rider killed level-15 foes, its most health rising with it (docs/re/evidence/horses.md, "A ridden horse levelling from its rider's kills").
- A ridden horse dead throws its rider off and both lose the link: the horse is lost.
  An unridden owned horse that dies keeps the link (**hypothesis**: no code clears it), and the call refuses a dead horse.
- The hero's death dismounts him (`0x552050`), the link kept.

## Saves, loads and teleports

- The hero's save appends his horse to his own objects after his 19 slots (`0x604C85`–`0x604D06`); his load (`ItemDataMgr::loadHero`, `0x6058A0`) restores it unmounted and linked to him again; where it stands then is not read.
  That is the hero's file's (docs/02 §9): a game's save keeps both creatures' records, the slot 18 that links them and the engine's controlled object, and its load puts a hero that rode back on his horse (docs/re/saves.md, "What a load puts back"; **seen**: after a quick load and a menu load in a new run, docs/re/evidence/saves.md, "What a load puts back").
- `sdk_ENGINE_TP` moves a mounted hero's horse instead of him (docs/re/netscript.md); `Teleport` puts a creature onto a dungeon's cell only where neither its `+0x1EC` nor its `+0x570` names a player (`0x4921BE`–`0x49225B`).
- The script condition `0x40` (`0x4987B0`) counts the hero's horse among his followers.

## Sounds

- Of the horse sound events (9, `0x20`) to (9, `0x26`), only the call (9, `0x25`) and the mount refusal (9, `0x26`) play (**confirmed** by code; docs/re/sound.md, "The play functions and their callers").
  The call's case (`0x67C1B0`) plays one of 7012, 7013 and 7014 by `rand() % 3` at the sample's own rate.
  The mount refusal (`0x67C246`) plays the hero's class's `SOUND_FX_NOTMYHORSE01_*` by name through `0x684C34` (`SERA`, `GLAD`, `MAGE`, `DELF`, `HELF`, `VAMP` in both forms, `DWARF`, `DEMON`), of which the installation holds no `SERA` and no `DWARF`, so those two say nothing.
  The window's events (9, `0x20`) to (9, `0x24`) have no case and play nothing.
- (9, `0x84`, the flag, the horse) sets the sound manager's `+0xAF44` (1 riding) and `+0xAF46` (the horse's id, a word) at the mount, the dismount and the deaths (`0x67EE1F`), and nothing reads them but `0x68C1A6`, in the fights' weighing `0x68BEA0` (**confirmed** by code, not heard).
  They serve the classes of the creatures' motions at the weighing's head, neither the creatures' voices nor the footsteps: a record whose motion slot's name begins `MOTION_H`, as every rider's slot does (`MOTION_HORSE_RIDE` 166, `MOTION_HORSE_IDLE` 169, the attacks from the saddle), takes the class of its horse's own slot instead, the stand, the walk or the run, by the horse's sound record; without the flag such a slot takes no class (docs/re/sound.md, "The hero's comments", "The rider").
  So the manager weighs a rider by what its horse does: it breathes after 15 s on a standing horse as on foot, it never breathes hard from riding, since that breath is chosen by the hero's own walking or running slot, and its foes' states and the comment on their flight take its horse's run for its own.
  The case asks no record's owner, so that a creature in a hit's clip (`MOTION_HIT_A`, `_B`) takes the horse's class too while the hero rides.
  A horse's own steps (`0x68EB90`) take the non-hero cascade because a horse's object id above 16 never matches `+0xAF40`: types 550 to 558 (`NATURE_HORSE_*`) and 72 (`NPC_UNICORN`) play profile 105 by the ground, while type 261 (`TYPE_NPC_BLACK_RIDER_HORSE`) matches no rule and is silent whether ridden by a hero or an NPC.

## Open

- The engine event of kind 1's handler, and whether the camera follows the controlled horse.
- What else `0x52D7A0` and `0x52D610` do beyond their tests and bits ("Getting off and being thrown off").
- The horse's `+0x263`, which takes the rider's id when mounted ("The types and the links").
- A horse unregistered by its own update beyond 6,900 (`0x537A62`), which no run has reached ("The horse's button, the call and the horse left alone").
- Where the walk of a horse put by the call ends: the moving action's test of its owner would end it within 350 of the hero unless the horse's AI's sub-state is 2 or 3 (docs/re/movement.md, "Searching again"), and the horse brought after the load was seen walking 6 s after the call with the hero 2 cells from it ("The horse's button, the call and the horse left alone").
- A guard's choice of a ridden horse for its nearest foe, not seen ("Health, harm and death", "What strikes a ridden horse").
- The horse models' own slots and the rider models' slots 165 to 169 and 193 to 234, on the files.
