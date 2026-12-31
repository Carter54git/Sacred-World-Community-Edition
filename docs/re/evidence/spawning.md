# The evidence of docs/re/spawning.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## A fill's undead and wounded at a sector's exit

**Seen** 2026-12-09 for #4834 under the driver of #448 (a Seraphim's new game on bronze, `god on`):
- the probes: at the sector exit's tests of a fill's creature, each with the creature (`EBP`), the health `0x495848` (`EAX`), the class 5 `0x49586D` (`AL`) and the keep `0x495884`;
  at `FillSector`'s tests of the area, `0x47CD11` (`AX` and the sector's `+0x59C`) and `0x47CD51` (`AX` and `CX`, the area last filled);
- the hero put by the driver's `sector` into 54,48, then 55,48, whose 3 × 3 (54 to 56 by 47 to 49) are all of the area 18; 55,48's fill held five skeleton warriors 32 of the levels 16 and 17, an orc champion 37 and eight crows 513, each marked a fill's;
- at the first coming into 54,48 the fills' tests of the area read 18 against the start's 1, then 15 against 18 (53,49, the one sector of the area 15 about 54,48) and 18 against 15;
- set by the driver's `heal --to` in 55,48: a skeleton to 200 of 485, the orc to 600 of 1,343, three crows to 50 of 107, 2 of 108 and 1 of 108; the other skeletons and crows whole;
- the hero then put into 59,48, its 3 × 3 (58 to 60 by 47 to 49) of the area 18, whose fills read 18 against 18;
- at 55,48's exit the five skeletons, the one at 200 among them, passed the test of the health and were refused at the class's (`AL` 1); the crow at 1 was refused at the health's; the crows at 2 and 50, the four whole crows and the orc, then 2 cells over into 55,49, passed both and were kept;
- back in 55,48 17 s later: seven sectors of the 3 × 3 read a kept time, the real clock of their exit, and the area 18 at `0x47CD11`, three records each, and made no fill; four other records, of the sectors that had kept no time, went on to fill (18 against 18 at `0x47CD51`);
- 55,48 came back with its seven kept crows, six on their cells and one walking a few cells off, and the orc on its cell, new objects marked a fill's, each at its level and rank and at its most health (the crows at 50 and 2 back at 107 and 108, the orc at 1,343); no crow at 1, and no skeleton within 60 cells of the hero.

The claims it bears: docs/re/spawning.md, "The sectors' functions".

## `CreateNPC`'s items at the items' level 0

**Seen** 2026-12-10 for #4892 under the driver of #448 (two Seraphim's new games on bronze, the hero raised to level 20 by the driver's `level`, `god on`):
- the traces: `0x47F8E0` with its type, the hero's level and the items' level, and its return; `0x5C7FA0` with its arguments and its return; the item maker `0x5D5080` with its level, key, type and fourth argument;
  the probes of `sdk_CREATENPC`'s block of the third item, `0x484B0E` (its id), `0x484B49` (its object), `0x484B53` (the creature's id), `0x484B9B` (before the maker) and `0x484BFF` (the equipping), and in the second game's golems the rules' search, `0x47F982` (the vector's ends) and `0x47FA72` (a rule found);
- the driver's `script Kopfgeldauswahl`, 56 times at the start (50,39) in the first game and 40 times in the second, which made each of the 21 bounty targets once in the first and 20 of them in the second; `script grab_uw_149`, the hell golem 204 made at the hero, once at the start and 15 times in 10,25, whose `Enter` names 204 in a rule of the pool 203 at 23 %;
- every call of `0x47F8E0` from `CreateNPC` passed the hero's level 20 and the items' level 0;
- the general maker's choices, 12 in the first game and 19 in the second: the category 5 of the kinds 1, 2, 5, 7 and 12 at the level 0, the third argument 0, and after each kind 1 the category 13 of any kind, the third argument 100; each returned no type, and the chooser's log line named lists of 1,199 weapons and 168 shields;
- the thief 307 drew the bow (7) in the first game and the kind 5 in the second, found none, and its worn piece, 3830 and then 3828, was made at the level 0 with the key 0 and made no more;
  in the second game the third item's block read the piece's object and the creature's id 1372 and reached the equipping without reaching the maker;
- at the start the golem took no item and asked no choice; in 10,25 the rules' vector held six rules, and one golem of 15 took a first item, the guards' weapon 3656, made at the level 0 with the key 0 and then at the level 1, its marker level as a boss, with the key 2.

The claims it bears: docs/re/spawning.md, "`MakeGroup`".

## Regions entered and left

**Seen** 2026-12-13 for #5145 under the driver of #448 (a Seraphim's new game on bronze, `god on`, then a Gladiator's new game in the same run), from the game's own log of `cInterpretSQW` and of the functions run (`WorkFunktion`, each with its index):
- the new game's first walk, about 33,39: `initRegion(110)`, which ran the index 8750 and then 5231, both `Region110Init`; the `Init`s of 32,38, 33,38, 34,38, 34,39, 34,40 and 33,40; `initRegion(10)` (8498, then 5183) before the `Init` of 32,40; those of 32,39 and of the centre 33,39; then the nine `Enter`s in the same order, and no `enterRegion`;
- the second walk, about the hero's 50,39: `initRegion(1)` (6230), the `Init`s of 49,38 round to 49,39 and of 50,39 last, then `enterRegion(1)` (6231) just before the `Enter` of 49,38, then each new sector's `Enter` followed by the exit of the old sector at the same place (49,38 and 32,38, 50,38 and 33,38, and so on), each exit running the index 65535, and no `exitRegion`;
- the world map then showed icons about the monastery and in the walled town up and to the left of it on the map;
- the driver's `cell 3554,2001`, into 55,31: `initRegion(20)` (10775, then 5711, which ran the quest triggers of 2001 to 2003) before the `Init` of 54,30; `initRegion(20)` again, running nothing, before that of 55,30; `initRegion(21)` (11027, then 5762) before that of 56,31; the `Init` of 55,31 last;
  then `enterRegion(21)`, which ran 11028 (`Region21Enter#2`) and then 5763 (its first, which set the quests 5001 to 5003 up), before the `Enter` of 54,30, and `exitRegion(1)`, the index 65535 twice, before the exit of 49,38; the `Enter`s and the exits alternated after;
- the driver's `creatures` there: at 3554,2001 a peaceful creature of the type 690 with a dialogue, at 3554,1999 one of the type 108, at 3488,2014 the type 43 with a dialogue, at 3494,2042 the type 671, at 3486,2031 the type 327 and at 3488,2041 the type 315, all of the side 3, the level 29 and no mark of an `Enter`, the hero at the level 1;
  five hostile creatures of the types 125 and 126 at the level 29, of no mark, within 25 cells east of the gate, and a boss of the type 103 at 3568,1981;
- the world map then showed six more icons: three at the camp, two to its right and one below it;
- a step to 55,30 (`cell 3554,1955`): the `Init`s of 54,29 to 56,29, `enterRegion(20)` (10776, then 5712), the `Enter`s of 54,29 to 56,29, `exitRegion(21)` (5764, `Region21Exit`), the exits of 56,32, 55,32 and 54,32;
- the step back to 55,31 (`cell 3554,2003`): `exitRegion(20)` (5713, `Region20Exit`) before the exit of 54,29, the three exits, then `enterRegion(21)` (11028, then 5763, whose test of `plusversion`'s bit 2 failed) before the `Enter`s of 56,32 to 54,32; a step to 55,30 again ran as the first;
- `save r5145-region20` in 55,30 and its `load` in the same run: the load logged no `initRegion`, `enterRegion`, `initSector` or `enterSector`;
- after the load, a step to 55,31: the exits of 54,29 to 56,29 with no `exitRegion`, then `enterRegion(21)` and the `Enter`s of 56,32 to 54,32; then a step to 56,31 (`cell 3620,2003`): the `Init`s of 57,30 to 57,32 and `exitRegion(20)` (5713) before the exit of 54,30;
- a teleport to 3236,2600 (50,40): `enterRegion(1)` before the `Enter` of 49,39, `exitRegion(21)` before the exit of 55,30; back to 3554,1990: `enterRegion(21)` before the `Enter` of 54,30, `exitRegion(1)` before the exit of 49,39; the six creatures of the camp stood with the same ids on the same cells as at first;
- the Gladiator's new game: the same first walk about 33,39 with the regions 110 and 10, then `initRegion(1)`, the `Init`s about 59,5 and `enterRegion(1)`.

The claims it bears: docs/re/spawning.md, "The sectors' functions" and "The regions' `Enter` and `Exit`".

## Effects at their sectors' exits

**Seen** 2026-12-14 for #5003 under the driver of #448 (a Seraphim's new game on bronze, `god on`, her spells 15 and 17 learnt at the level 1 by the driver's `arts learn`), from probes and the game's own log:
- the probes: `0x495E7B`, the exit's call of `sdk_DESTROY`, with the object's type `+0x10`, its id `+0xC` and its `+0x14`; then the FX event handler `0x5A3840` (`--abi thiscall --args object`) and `sdk_DESTROY` `0x5FBDB0` (`--abi thiscall --args ptr,id`) with the frames' times;
- the holy light (804) cast at 3294,2560 in 51,40, the hero then moved to 53,40 by the driver's `sector`: as 51,40 left the 3 × 3, the exit destroyed the light (id 1513), its `+0x14` `0x10000002`;
- on the same walk the exits of 50,39 and 50,40 destroyed the fires 886 of the start's `Enter`s, each of `+0x14` `0x90000006`, and that of 50,41 a gate 802 of `0x90000002`;
- the blades of light (814, id 1121) cast on her at 3427,2607 in 53,40, the hero then moved to 53,43: no exit destroyed them, and the game's log told the object of the type 814 taken off the timer as 53,40 left;
  a frame there, three sectors south, showed nothing about her; back at 3440,2600 the log told it put back as 53,40 came in, and the next frames showed the blades about her;
- a control cast of the blades with the hero staying: 45.0 s from the FX event to their destroying;
- a test cast left as the blades started: the FX event at the log's 471.915 s, taken off the timer at 474.353, put back at 494.597 (20.2 s away), destroyed at 516.917, 45.0 s after the event; frames showed them about her 48.6 s after the cast and none 55.7 s after;
- a butterfly 873 (id 1208) of 54,41 ended by its own tick about 7 s after that sector left the 3 × 3, the hero gone to 53,43, the log telling it in a sector not entered.

The claims it bears: docs/re/spawning.md, "The sectors' functions"; docs/re/effects.md, "The set-up: one system per type".

## The blades of light walked across two sectors' borders

**Seen** 2026-12-15 for #5296 in the running original under the driver of #448, at 60 frames a second: `load all-arts-seraphim`, `god on`, the Seraphim onto 3450,2527 in the sector 53,39, her blades of light (814) cast on her by `arts make 17 1`, then her walk east by the driver's `go` of 12 cells at a time.
- Probed: the object manager's move between sectors (`0x5FCBB0`, reached only where the old sector and the new differ: the object's id, the old sector's number, the new one's and the object's type), with the game's own log.
- The blades' object (1195) was made in the sector 2582, 53,39, at the game's 469.523 s.
- As she crossed into 54,39 (2583) at 470.943 s, the blades crossed into it in the same frame; the sectors 52,38 to 52,40 left the 3 × 3 and 55,38 to 55,40 came in.
- As she crossed into 55,39 (2584) at 484.209 s, the blades crossed into it in the same frame; the sectors 53,38 to 53,40, that of the blades' making among them, left at 484.24 s, and the log named no FX object taken off the timer.
- A frame some 22 s after the cast showed the blades about her in 55,39, two sectors east of where she cast them.
- In the same game, before that cast, arrows (3070) shot about her went from 54,39 into 53,39 in their flights by the same move.

The claims it bears: docs/re/effects.md, "The set-up: one system per type"; docs/re/movement.md, "The active sectors"; docs/re/fight.md, "The archers".

## Sector 37,32 entered three times from 52,39

Seen in the original with the driver (#1103): at 37,32, the same 15 creatures within 40 cells at each of three comings from 52,39, all of them `CreateNPC`s' of the `Enter`s, made anew each time, while the exits of the 3 × 3 about it kept three rabbits (516) of the fills alone; what the driver had listed as two of each was the destroyed objects of the coming before, which stay in the object manager's table until new objects take their slots (`cObjectManager::destroy`, `0x5FBDB0`, sets `+0x14` bit `0x10`; #1105).

The claims it bears: docs/re/spawning.md, "The sectors' functions".

## The respawn's gate probed

Read 2026-11-25 for #3786 (**confirmed** by code, and **seen** where marked in the running original: the driver of #448, a Seraphim's new game, probes at `0x47CC1E`, `0x47CC8C`, `0x47CCC3` and `0x47CD02` through the new game's first fills, a teleport four sectors away and back, and a save and its load in the same run).

The claims it bears: docs/re/spawning.md, "The respawn's gate".

## The respawn's gate clock against machine uptime

**Seen**: the gate read 86,551 s at the new game's first fills and 86,712 s some three minutes later, the machine having been up 86,763 s just after.

The claims it bears: docs/re/spawning.md, "The respawn's gate".

## The respawn's gate cleared by a load

**Seen**: after a save and its load in the same run, each sector's first fill read `+0x9A` 0.

The claims it bears: docs/re/spawning.md, "The respawn's gate".

## The respawn's gate bounds across fills and return

**Seen**: each sector's first record read `+0x9A` 0 and the bound 300; its second and third records of the same `Enter` read the first's time and the bound 1,000; at the coming back 31 s after the first fills, each record read the bound 1,000 against 86,582 s, passed, wrote the new time and went on to the test of the time kept, which found the time of the sector's exit.

The claims it bears: docs/re/spawning.md, "The respawn's gate".

## Sector 83,54 creatures at level 0

**Seen** 2026-11-21 in the running original (#2870): the six of 83,54 at level 0, their attributes `b + (L − 1)·b/10` truncated toward 0, a tenth of each less (21 is 19, 8 stays 8), their most health of them (55 for the type 307), and their strikes at a player held at the player's cap, the levels' factor infinite at level 0 (docs/re/fight.md, "A strike's resolution").

The claims it bears: docs/re/spawning.md, "`CreateNPC`'s level".

## Sector 52,39 tagged and untagged creature levels

**Confirmed** in the original (2026-10-23, a fresh start of the Seraphim on bronze): the start script's garrison of 52,39 (1 to 4) with the tag 5, the four 288 and the 295 of 3383 to 3388, 2524 to 2529, the captain 297 of 3349,2534 and the 295 of 3347,2535, is at level 4; by the code the 692 of 60,75 (6 to 10) with the tag 6 is at 6.
**Confirmed** too, the hold of the rule's level: the `Enter`'s untagged 297 of 3378,2517 in that sector is at level 2 with the hero at level 1, and made again at 4 with the hero at level 4 and at 4, held, with the hero at level 6.

The claims it bears: docs/re/spawning.md, "`CreateNPC`'s level".

## Start script and Enter creature levels at Seraphim start

**Confirmed** in the original's fresh start of the Seraphim, the hero at level 1 (#530): the blacksmith 688 and the 692 of the start script in 50,44 (4 to 7), a sector without a `FillSector`, are at level 4, and the trader 656 of the start script in 64,41 (29 to 45) at 29; in the start's sector 50,39 (1 to 4), where a teleport away and back left two of each of an `Enter`'s novices 677 and chicken 560 on the same cells, one of each pair is at level 1 and the other at 2.

The claims it bears: docs/re/spawning.md, "`CreateNPC`'s level".

## Stable horses of 64,41 at Seraphim start

**Confirmed** in the original (2026-10-23, a fresh start of the Seraphim on bronze): the horses of the stable of 64,41, 551, 550, 558, 552, 555 and 554, are at 13, 16, 19, 25, 10 and 22, their `SetNPCState`s' levels, by the trader 656 at the rule's 29.

The claims it bears: docs/re/spawning.md, "`SetNPCState`'s level".

## FillSector level setter calls probed

**Confirmed** in the original (2026-10-23, the setter's calls from `FillSector` probed, #582): one level a run, 14 bandits 279 at 24, the thieves 307 of two runs at 24 and 25, each run of rabbits at one of 24 to 27 in sectors of 25 to 38, the ranks' creatures at the marker level 1.

The claims it bears: docs/re/spawning.md, "`FillSector`".

## Five fish at the Seraphim's start

Seen in the original on 2026-10-23, at the Seraphim's start with its world paused, five fish:

- the 165s at 3182,2526 and 3170,2550 (49,39), at 3298,2465 (51,38) and at 3321,2526 (51,39);
- the 164 at 3325,2469 (51,38).

The claims it bears: docs/re/spawning.md, "The waters' crabs and fish".

## Fish cells in 53,39 and 50,44

The rule above fits their cells on the sector files, and also the 165 at 3398,2515 in 53,39 and the 164 and 165 at 3214,2827 and 3234,2843 in 50,44 seen earlier (#575).

The claims it bears: docs/re/spawning.md, "The waters' crabs and fish".

## Fish 1334 standing on its cell over two minutes

The fish 1334 (type 164) at 3182,2526 stood on its cell over two minutes with the Seraphim on the next cell, its AI between the states 0 and 2.

The claims it bears: docs/re/spawning.md, "The waters' crabs and fish".

## Crabs in 50,9 and 44,67 at Seraphim start

Seen in the original on 2026-10-23 under the driver of #448, the Seraphim at level 1 on bronze:

- in 50,9 (area 55, a dungeon by its keyx, docs/02 §5.1), 21 crabs and no fish, all crabs as in a coast's dungeon; in 44,67 (area 13, no dungeon) 5 crabs and 5 fish;
- each crab of the type 163, peaceful, at level 1 with 100/100 health, its attributes its base 25, 15, 20, 20, 10 and 5, `A` 22.5 and `D` 21, each times 1 (no skill), its attack speed 140, then 120 and 130, its least and most physical damage 8.375 and 11, its resistances 1.59, 1.18, 0.59 and 0.8 before their multipliers;
- with the world running, none of the five crabs within 40 cells of the hero in 44,67 left its cell over 40 s of play, the cells about them water that no creature may walk on.

The claims it bears: docs/re/spawning.md, "A type without a record".
