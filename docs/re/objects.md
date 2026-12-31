# The world's objects, the hero, the clock and the view

Read from the GOG `Sacred.exe` 2.28 and its community labels (`sacred-sdk`, **community-reported**).
Status: **confirmed** on the code unless marked otherwise.
Distances are in world units, 53.66563 a cell.
Implemented in `opensacred-game` (`fight`, `hero`, `npcs/added`) and `opensacred-rules` (`fight/strikes`) (generated from the code's citations of this note).

## The objects' table

The object manager is kept at `0xAD5C40` (`sdk_OM`, a pointer): its `+4` and `+8` begin and end the vector of the objects' pointers, indexed by the object's id, a slot empty where none is.
An object's id is also at its `+0x0C`; the getter of an object by id (`0x5FE000`, or the same code inlined some 470 times) logs and mends a mismatch.
The ids 1 to 16 are the players' (docs/re/movement.md, "The hero's id is 1").

The game's context (`sdk_CTX`, a pointer at `0x182EBE8`, made by `sdk_ACTIVE_CLASS_GETTER`, `0x7D84A0`) keeps the local player's id at `+0x14`, and `0x603E30`, given the manager, returns the local player's object as a creature.
**Seen**: the local player's id is 1 (docs/re/evidence/objects.md, "Objects and creatures at the Seraphim's start").

An object:

| Offset | What it is |
|---|---|
| `+0x00` | the vtable |
| `+0x0C` | its id |
| `+0x10` | its type (`items.pak`'s index; a hero's class, **seen** as 1 for the Seraphim: docs/re/evidence/objects.md, "Objects and creatures at the Seraphim's start") |
| `+0x14` | flags: `0x10` removed; `0x40000000` set by a placement or building, layer or stair transition (`sdk_ENGINE_TP` `0x54DE34`, `Teleport` `0x492267`, `CreateNPC` `0x48319E`, `0x5FCCB0` nibbles 3 and 5 to 10; docs/re/movement.md, "The first step after a placement"); `0x200` dirty model placement read at draw (`0x44B2EC`–`0x44B2FB`; docs/re/effects.md) |
| `+0x18` | its position: a `u16` sector of the world's own numbering, then `i32 x` and `i32 y` in world units, then a `u8` floor (`sdk_BUILD_POS`, `0x6224B0`, makes one) |
| `+0x2C` | its layer: 0 on the ground, else a building's floor (docs/re/movement.md) |
| `+0x38` | its stamp, a byte: the manager's count of the objects it made, taken as the object was made (below) |
| `+0x39` | a player's id, which the code compares with the local player's (`sdk_CTX +0x14`) before it ends or runs some objects (**hypothesis**: the player whose client runs it) |

**The stamp**: the manager's maker (`0x5FAFE0`, which `sdk_OBJ_CREATE_NPOS` and `sdk_CREATE` call) raises a byte of its own (`0xAD5C50`) by 1 at each object it makes, wrapping after 255, and writes it into the new object's `+0x38` as it puts the object in its slot (`0x5FB2E4`).
The constructor (`0x4497F0`) clears it, the object's packets (`0x449AA0`, `0x449D20`) carry it, and no other code writes it.
`0x5FE8D0` answers the stamp of an id, 0 for an empty slot.
It answers the stamp of whatever object the slot holds, a destroyed one (`+0x14` bit `0x10`) too.
A destroyed object stays in its slot, its stamp with it, until the maker gives the slot to a new object: `0x5FBDB0` puts the freed id at the back of the free list, and the maker's `0x600AA0` takes the front.
`0x600AA0` deletes the object that the slot holds and sets the maker's byte to that object's stamp plus 1 before the maker writes it (`0x600D26`–`0x600D31`), so that a slot's new object never carries its predecessor's stamp.
In a game of one player `0x600AA0` adds 256 new slots to the back of the list wherever fewer than 128 are left in it (`0x600ADC`, `0x600B43`), so that a freed slot is taken again only after at least 127 others.
An id is a slot that a destroyed object frees for the next, so whoever keeps an id keeps its stamp beside it and takes the id for the same object only while the two agree.
FX objects keep the stamps of their caster (`+0x54`, stamp `+0x58`), their target (`+0x60`, `+0x64`) and the object they follow (`+0x68`, `+0x6C`), each ending at once where its stamp no longer agrees (docs/re/effects.md, "The FX event", "The dryad ghost").
A save keeps each object's own stamp, which its load puts back without the maker (`0x602D10`), but not the stamps an FX object keeps of others, which its load leaves 0.
Each FX object that checks one ends at the load (**seen**: docs/re/evidence/saves.md, "Stamp checks on loaded effects and a lit torch"; docs/re/saves.md, "The effects of a fight").

The cell of a position is its world point over 53.66563, truncated, and its sector is the cell's coordinates over 64 (`sdk_SECTOR_RESOLVE`, `0x635C40`, reads the world's sector number from a 128 × 128 table at the world's `+0x284`, indexed by the cell's coordinates shifted by 6).
**Seen**: the Seraphim's start position `(173688, 134781)` maps to cell `(3236, 2511)` on the chapel's floor 1 (docs/re/evidence/objects.md, "Objects and creatures at the Seraphim's start").

A creature is an object whose class derives from `cCreature` (its RTTI type descriptor at `0x8EB660`; the game asks with `__RTDynamicCast`, `0x84A961`), the hero too.
**Seen**: the hero's vtable is `cCreature`'s (`0x891184`), not `cCreatureHero`'s (`0x891250`) (docs/re/evidence/objects.md, "Objects and creatures at the Seraphim's start").

Creature fields beside those of docs/re/ai.md and docs/re/fight.md:

| Offset | What it is |
|---|---|
| `+0xFC`, `+0xFE` | the AI's state and sub-state (docs/re/ai.md, "Two states") |
| `+0x104` | its target, an object's id while it has one, else a number of no object (**seen**: 1 for goblins fighting the hero, docs/re/evidence/objects.md, "Objects and creatures at the Seraphim's start") |
| `+0x150`, `+0x152` | the action's state and sub-state |
| `+0x1F8` | the gait, 1 walk, 2 run (**seen**: 0 for the hero until her first move, then 2, docs/re/evidence/objects.md, "Objects and creatures at the Seraphim's start") |
| `+0x3B4` | the experience (`u32`, the stats' `+0x0C`, docs/re/fight.md) |
| `+0x3FE` | the level (`u16`) |
| `+0x4D4`, `+0x4D8` | the most health and the health, integers (**seen**: 119 at the Seraphim's start, docs/re/evidence/objects.md, "Objects and creatures at the Seraphim's start") |

**Seen**: docs/re/evidence/objects.md, "Objects and creatures at the Seraphim's start".

## Placing the hero

The scripts' `Teleport` (46, `0x491D40`, docs/re/netscript.md) puts a player through `sdk_ENGINE_TP` (`0x54D9D0`), a method of the creature with a cell, a floor and a flag of an effect.
It tests the cell as a step would (`0x4EBCA0`, docs/re/movement.md), and when the creature may stand there it moves the object through the object manager (`0x5FCCB0`), brings the creature's followers (`+0x39C`) to its new place, clears its AI's and action's states, and returns 1; else it returns 0, and `Teleport` tries cells at random within 3, then within 6.
Before moving a player hero (id up to 16) to cell `(0x189C, 0x591)` (`(6300, 1425)`, `DefPos` `tpreinzHQ_Finale_2` of Ancaria's quest 81 finale portal `OMO-1tpreinHQ_Finale_2`), `sdk_ENGINE_TP` (`0x54D9E3`–`0x54DBA5`) looks up Shaddar (ref `0x448C`, `res:17548`) as a creature without checking floor, campaign or network state.
If missing, it spawns creature type 700 at `(6287, 1437)` floor 0; it then sets ref `0x448C` on that creature, teleports him to `(6287, 1437)` floor 0 and appends `GAMEFINALWIN81` to the death-function list (`0xAACF80 + 0x358`; docs/re/netscript.md, "The deaths' functions").
It then falls through to `0x54DBA5` and teleports the hero to `(6300, 1425)` as normal.
**Seen**: docs/re/evidence/objects.md, "Teleporting the hero with sdk_ENGINE_TP".
The floor is the position's: 0 puts the creature on the ground's grid even within a building's walls, under its roof, and a building's ground floor is floor 1 (**seen**: docs/re/evidence/objects.md, "Teleporting the hero with sdk_ENGINE_TP").

## The hero's level, experience and health

- A creature's method `0x549500` (`thiscall`: a level and a flag) calls its stats' level setter `0x564D60` (`+0x3A8`) with the level, 1 and the flag (docs/re/fight.md, "The hero's levels").
- Its method `0x549520` (a number of points) calls its stats' `addExperience` (`0x57E160`), which a kill's experience goes through.
  It adds the points to the experience (`+0x3B4`), held below `X(216)`, and finds the level of the new experience (`0x57F8D0`, **oracle**: docs/re/fight.md, "The hero's levels").
  For each level passed it loops attribute and skill points, level-up messages and pre-level-up history snapshots (`0x57F150`–`0x57F3AF`), then calls `0x564D60` once with the final level at `0x57F4D3` (docs/re/fight.md, "The hero's levels"; docs/re/questbook.md, "The statistics' book").
  **Seen**: docs/re/evidence/objects.md, "Adding experience to a new Seraphim".
- The health is `+0x4D8` and its most `+0x4D4` (above); writing the most into the health heals a creature at once, as the stats' own refills do.

## Making creatures, kills and drops

- `FillSector`'s creature maker `0x480D40` (`thiscall` of the script interpreter, 12 arguments, docs/re/spawning.md) takes a cell's `x` and `y`, two zeroes, the type, a level that only an object of type 1162 uses, the ids of three items to equip, a zero, flags or'ed into `+0x1F4` (−1 none) and the hostility.
  Hostility 1 sets `+0x1F4` bit 0 (`0x1`) and puts non-hostile or class-6 creatures on side 2 without setting fight stance (`0x480F24`–`0x4810A7`; docs/re/fight.md, "Sides"; docs/re/movement.md; docs/re/motions.md).
  Hostility 0 clears bit 0, puts hostile non-animal classes on side 3, and sets animal bits `0x10` or `0x40` only when no non-zero flags word is passed (`0x481048`; docs/re/spawning.md); hostility −1 chooses by the type (`0x549000`).
  It places the creature on the cell's middle on the ground (floor 0), turns a fifth of the type 344 into 359, and reads of the interpreter only the byte `+0x12` (an `Enter` running), which marks the creature as one its sector's exit takes away.
  It sets no level for a `cCreature` (only its non-`cCreature` branch for type 1162 calls `0x549500(L, 0)` at `0x4812F8` on the dummy it spawned): `FillSector` then calls the level setter directly, a boss or champion at the marker level 1 with its mark (docs/re/fight.md, "Bosses and champions").
- The stats' level setter `0x564D60` (`thiscall`: the level `L`, flags `a` and `b`) first saves raw `L` and raises 0 to 1 for a creature neither a boss nor a champion (`0x565326`–`0x565351`).
  With `a` 0, an NPC's `L` (not a boss's or champion's marker 1 or 1000) is raised by the difficulty's addition to the lowest (`0xAD4C18` by its column), scaled by the difficulty (`0x552230` with no time played) and, for a creature neither boss nor champion, raised by `0xAB4680` (`0x565389`–`0x565419`; docs/re/spawning.md, "`CreateNPC`'s level").
  With `b` 0, an NPC's level (an id above 16) is held at its sector's highest (`+0xD5` of the information of its position, `0x63D0C0`) plus the difficulty's addition to the highest (`0xAD4E1C`), or that addition alone without the information, and 300 for the type 701 (`0x565419`–`0x5654EB`).
  Common big creatures are still held at that cap, while bosses and champions add `LevelUpBoss` or `LevelUpChamp` (`0xAD4D48`, `0xAD4D4C`, 2 on bronze) and big bosses or champions (`0x426CB0`) have no hold.
  Last, with `b` 1 or for a horse (`0x4266F0`), steps 1 to 3 are discarded and the raw `L` saved at entry is written, at most 250 (`0x5654EB`–`0x56551F`).
  The column of the additions is 3, 2, 1 and 0 for the difficulties 4 down to 1 and 5 for bronze (**seen** on bronze: lowest additions 0, 35, 70, 128, 0 and 0, highest 50, 120, 190, 250, 250 and 0, `0xAB4680` 0, boss and champion 2 and 2; docs/re/evidence/objects.md, "Level setter globals read on bronze").
  `FillSector` passes `a` 1 and `b` 0, so a fill's creature is held at its sector's highest, while `0x549500(L, flag)` passes `a` 1 and forwards `flag` as `b` (its game callers passing `flag` 0); `CreateNPC` passes 1 and 0 for its rule's level and 0 and 0 for a level tag.
  **Seen**: docs/re/evidence/objects.md, "Goblin warrior level capped in 51,39 and kept with b 1".
- A strike lands as the event 5 that `0x4EA3F0` sends its target: an event of the vtable `0x89095C`, its type 5 at `+4`, the attacker's id at `+8`, the target's at `+0x0C` and `+0x10`, then the strike's record (the weapon's type and id, the attacker's id, four words of fixed damages, a kind, a word and the factor, a float).
  It is handled at once by the target's `+0x18` of its vtable (`0x52E590` for a creature), and a target farther than 1,500 from its attacker ignores it.
  The death that gives drops and experience is made there, with the attacker as the killer, while a health set to 0 alone makes the creature die with no drop and no experience.
  **Seen**: an unarmed strike of the hero at a creature with health 1 killed goblins in 51,39 as the hero's kills, triggering drops and experience (docs/re/evidence/objects.md, "Unarmed strike killing goblins in 51,39").
- **How the strike's event is made and kept**.
  `0x4EA3F0` builds the event on its own stack and hands it to the target's handler directly, `thiscall` with the event as the one argument, on the attacker's own thread; nothing queues it, keeps it or frees it, and once the handler returns the event's place on the stack is given up (the base `cEvent`'s destructor, `0x416B30`, only puts back the base vtable).
  It is a `cEvent_creature` (the vtable `0x89095C`) of `0x44` bytes, whose second and third virtual functions answer 7 and `0x23` (its class among the kernel's events) and whose fourth (`0x41DF70`) copies it, allocating `0x44` bytes and copying them whole; the fields from `+0x34` to `+0x43` are zero.
  The kernel copies an event only when it is sent with a delay: `sdk_SACRED_KERNEL_RECV` (`0x8092F0`) puts a delayed one's copy into its queue under its critical section, and hands one without a delay at once to a listener by its class (5 and `0xB` to the first, 6 and 7 to the second).
  After the handler, `0x4EA3F0` sends a second identical event 5 to the same target creature where the attacker holds effect `0x31` (49, `0x582B00`, granted by no shipped art or spell; `0x4EA638`–`0x4EA6AF`, docs/re/arts.md, "Who gives each effect") and posts the strike's sound (`0x6770E0` with 5 and 2, then `0x67A7A0`).
  It then rolls melee disarming (`0x4EA702`–`0x4EA7D7`) from the attacker's skill 23 (Disarming) and the target's skill 2 (Weapon Lore) via `0x582450`, with `chance = min(9999, trunc((attacker_skill_23 * 1.1f) / (target_skill_2 + 1.0f) * 100.0f))`.
  When the attacker's id is not 0 and `(rand() % 10000) < chance`, it picks hand slot 12 or 13 at random (falling back to the other occupied hand) and calls `0x4E9900(slot)` on the target at `0x4EA7D0`, skipping the `-1` branch's stat multipliers (docs/re/fight.md, "The disarming").
  When `0x4E9900` returns a non-zero thrown item id, `0x4EA7DD`–`0x4EA855` builds event `0x214` (sender and receiver both the target's id, `+0x18` the item id, `+0x1C` 1) and sends it with a 2,000 ms delay through `sdk_SACRED_KERNEL_RECV` (docs/re/ai.md, "The writers of bit 0").
  The game's own strikes come from the attack action's hit (`0x4EA1F0`, called by the attack action `0x4E4CF0`), within the creatures' updates of the world's tick on the render thread ("The render thread's frame" below).
- The drop `0x559BF0` (`thiscall` of the creature; the type asked, the bonus, the value and the killer's id) makes its objects through `sdk_CREATE` (`0x5FBA40`); with a type forced it makes that item even for a hero (docs/re/items.md, "One call of the drop"), at the creature's place and level.
  Its return value is not what it made: 0 for gold and for most items, an id at times (**seen**: docs/re/evidence/objects.md, "Return value of 0x559BF0 over 30 drops").

## The console's cheats

The client's console (`UI_WND_CONSOLE`) passes a line to two handlers.
`0x614230` takes the weather's `setrain`, `setfog`, `setsnow` and `setquake` (docs/re/weather.md), `setdungeon`, `loadplayer`, the logs' `droplog`, `logref` and `logslot` (docs/re/items.md), the caches' `flush`, `flushcache` and `flushtex`, and `cheat` with a code of the developers, which sets bit `0x2000000` of `0x182EE38`.
`0x615550` takes the others, each in lower or upper case, and answers that the cheats are disabled without that bit:

- `lord` toggles bit 1 of `0x182EE3C` and says so.
  The strike's resolution (`0x56B130`) reads the bit for a player's hero (an id up to 16), skipping the knock-down block (`0x56E366`–`0x56E3FB`: requires `attacker − roll − 4 > struck`, strictly five or more levels above, plus `damage >= health`; docs/re/fight.md, "A knock-down") and the held-hero 0-damage block inside it (`0x56E38D`; docs/re/ai.md, "A held creature").
  On single-player hero death, `0x53366D`–`0x533692` also reads `lord` to refill the hero's health to full instead of dying (docs/re/fight.md, "The undead that rise again").
  **Seen**: `lord` does not prevent hit damage (docs/re/evidence/objects.md, "Goblins hitting a level-12 Seraphim with lord set").
- `full` runs the hero's regeneration (`0x562730`) 30 times for 50 s each.
- `killme` and `suicide` set the hero's health to 0, its AI's state 9 and its action 6.
- `upgrade` teaches the hero each combat art of the runes 5375 to 5782 that its type may learn (`0x611510`).
- `nq` and `hq` pass the last argument set to `sdk_MARKER_RESOLVE` (`0x4A5980`, called at `0x6157B2` and `0x6157D4`), teleporting the hero to the marker via `sdk_ENGINE_TP` (`0x54D9D0`), which sets `+0x14` `0x40000000` (docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)").
- `win` with `all`, `bronze`, `silver`, `gold`, `platin` or `niob` fetches the `cStatsManager` singleton (`0xAA5598`) via `0x425290` (which ignores its argument) and calls `0x424CF0` to increment the difficulty's win count at `+0x5704 + d` up to 254 (docs/re/fight.md, "What opens the levels"; docs/re/saves.md).

## The clock

The clock of docs/re/daynight.md is reached through a pointer at `0xAA4540` (**seen**: vtable `0x8908E8`, length `+0x0C`, rates `+0x10` and `+0x14`, date `+0x18`, `+0x1C` and `+0x1E`, time `+0x20`, `+0x22` and `+0x24`; docs/re/evidence/objects.md, "Clock fields and writes on the render thread").
Written on the render thread, the time and the rates take effect at once (**seen**: docs/re/evidence/objects.md, "Clock fields and writes on the render thread").

## The view and the zoom

The engine (`cEngine` at `0xAD6EF8`, docs/re/window.md) keeps its world views at `+0x08` and the current one's index at `+0x48` (`u16`).
A view's zoom is its float at `+0xB60` (docs/re/drawing.md): `cWorldView_setZoom` (`0x628130`) and `cWorldView_addZoom` (`0x628310`) set it or add to it, held within 0.5 and 2, and set the device's orthographic projection of `±267` by `±200` times the zoom on the render thread.
`cEngine_handleZoomInput` (`0x60DD20`) advances any zoom between 0.5, 1 and 2 away from the last of those three stops it stood at, at 2.5 a second (half at 1 and below), until it reaches the next stop (docs/re/window.md, "The input").
**Seen**: setting zoom 2 on the render thread held at 2 (docs/re/evidence/objects.md, "Setting zoom to 2 on the render thread").
A new game's view starts at the zoom 1, a save keeps each view's zoom and its load gives it back, and no key of `Settings.cfg` holds one (docs/re/saves.md, "What a load puts back"; **seen**: docs/re/evidence/saves.md, "What a load puts back").
The view's virtual `+0x18` (`cWorldView::screenToWorld`, `0x629F30`, its seventh virtual function) takes a pixel of the window to a position on the ground's plane (`cEngine::updateWorldCursor`, `0x611E70`, calls it before finding the cell under the cursor with `0x616AD0`; docs/re/movement.md, "The cursor's point").
Being affine, three of its answers give the pixel of a cell, without the ground's heights.
**Seen**: docs/re/evidence/objects.md, "Screen-to-world click test".

## The render thread's frame

`cEngine_handleZoomInput` is called once a frame by the render thread (`cEngine::renderThread::run`, docs/re/window.md), whether the game's time stands or not; the engine is its `ECX`.

The frame's order (`0x60E350`):

1. while the game's time runs and the local hero is there (`0x603E30`), `0x425290` returns the `cStatsManager` singleton (`0xAA5598`) as `this` for `0x424A60` (`0x60E692`), which takes the frame's time (docs/re/questbook.md, "The statistics' book");
2. the frame's time added to the float `0xAD6EFC`, and once that is above 0.1 s, the world's tick: the engine's timers (`0x60DF00`), then `0x60F130`, and the float back to 0 (docs/re/ai.md, "The world's tick").
   `0x60F130` runs the kernel's update (`0x809170`, the kernel at `0x182ED44`) with the tick's time, the world-tick timer pass `0x640B10(0)` at `0x60F173` (docs/re/effects.md, "Each frame"), and the sound manager's periodic update `0x69B770` at `0x60F180` (docs/re/window.md, "The game's end");
3. `cEngine_handleZoomInput`;
4. Granny's update of the frame (`0x401920`, docs/re/window.md, "The game's end"), then the per-frame `0x640B10`, `0x634110`, the weather's (`0x417E70`, `0x41A4F0`) and `0x610380`;
5. the drawing, the interface and the flip.

`cEngine_handleZoomInput` runs on the render thread outside the kernel's critical section (`+0x30`), on the same thread as Granny's updates, right after the tick in frames that have one and between ticks in the others (five or six frames of each six or seven at 60 a second).
The kernel's update (`0x809170`) holds the kernel's critical section (`+0x30`) while it calls the updates of its list `+0x54` and hands out its queued events (`+0x48`) and the delayed ones whose time has come (`+0x60`).
Creatures decide, strike and die in `cCreature::update` (`0x5375C0`), dispatched as their timer virtual `+0x04` (`0x891184`) by `0x60F130`'s world-tick timer pass `0x640B10(0)` at `0x60F173`, not by `0x809170` ("Making creatures, kills and drops" above; docs/re/movement.md, "The active sectors"; docs/re/ai.md, "The world's tick").
