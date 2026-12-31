# The evidence of docs/re/movement.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The Dwarf's cave mouth

**Seen** 2026-12-12 for #5060 under the driver of #448, in one run of the program: the Dwarf's new game on bronze, the god mode, the zoom 2, the hostile creatures within 10 cells killed by the driver's `kill`, the hero put by the driver's `cell`.
The cave mouth is the trigger `tpreinHQ_HE_3_3_1`'s, its box the one cell 3436,2733 of the ground; `bin/treppe.bin` sends 3436,2731, 3436,2732 and 3436,2733 of the ground to 3436,2731.

The cells by `cell-info`:

| Cells | Ground byte | Flags | `0x636C10`, `0x4EBCA0` for the hero |
|---|---|---|---|
| 3436,2731, 3436,2732 | `0xB1`, a mass | 0 | neither |
| 3436,2733, 3436,2734 | `0xB0` | 0 | both |
| 3435 to 3437,2730, 3435,2731, 3437,2731, 3435,2732, 3435,2733 | `0xB1`, a mass | 0 | neither |
| 3437,2732, 3437,2733, 3435,2734, 3437,2734 | `0xC1`, a mass | 0 | neither |
| 3436,2735, 3437,2735, 3436,2736 | `0x40` | 0 | both |
| 3447,2736 | `0xD2`, a wall | 0 | neither |
| 3446,2736 | `0x31`, a mass | 0 | neither |
| 3447,2737 | `0x40` | 0 | both |

No cell of these has the flag bit 2, so no trigger of the scripts' tree bears on them.

Traced: the cell that the order's search finds before the table (`0x6170DB`: x, y, floor), the event that `0x617030` sends on (`0x617250`: the type `+4`, the point `+0x18`, `+0x1C`, the floor `+0x24`), `0x4F7710` (the walker, the place of four words and the last argument, and its answer), `0x4F8AF0` (its answer), the branch with no way (`0x4FB44A`), each cell of its line (`0x4FB64B`) and its search's way found to the last cell that passed (`0x4FB6A7`).

- The cursor over the pixel of 3436,2733 showed the hand; over those of 3436,2732 and 3436,2731 and over the cave's dark mouth, the arrow.
- Each click on the hand found 3436,2733 of the ground and sent the order to the point 184421,146587, the centre of 3436,2731.
- From 3448,2737, four clicks: each time `0x4F8AF0` answered 0, the line with no way tested 3447,2736 alone, the search to the hero's own cell answered 0, and `0x4F7710` answered 0; the hero stood at 3448,2737.
- From 3433,2745, one click: the same, the line's one cell 3433,2744; the hero stood.
- From 3438,2742: `0x4F7710` answered 1 at the order with no search; at 3437,2739 its search again answered 0, the line with no way ended at 3436,2733 against the target 3436,2731, the search to it answered 1 and `0x4F7710` −1; its next searches, toward 184421,146695 (the centre of 3436,2733), answered 1; on 3436,2733 `OMO-1tpreinHQ_HE_3_3_1` ran and the teleport put the hero at 5863,3886, 1.7 s after the click.
- From 3436,2738: `0x4F7710` answered 1 at the order with no search; at 3436,2735 the same as from 3438,2742, and the teleport 0.8 s after the click.
- From 3448,2737, a click on 3436,2734, which the table lacks: the order's point 184424,146750, in 3436,2734, `0x4F8AF0` answered 1 and `0x4F7710` −1, its next searches toward the cell's centre; the hero ran by 3444,2737, 3440,2738, 3438,2736 and 3436,2735 to 3436,2734 in about 2 s and stood there.

The claims it bears: docs/re/movement.md, "The cursor's point".

## Creatures of an idle sector

**Seen** 2026-12-14 for #5270 under the driver of #448, in one run of the program: the Seraphim's new game, the god mode, the hero at 3236,2511 in the sector 50,39.
Watched: the thieves 703 (the type 313, level 2) at about 3246,2494 in 50,38 and 705 (313, level 1) at about 3250,2512 in 50,39, the start's creatures, which wander about their cells.
Traced: their updates `0x5375C0` (the creature and the time handed), their taking off the timer `0x640620` and their putting on it `0x640640`.
The hero was sent to 3232,2656 in 50,41 by the driver's `sector`, so that both sectors left the 3 × 3, and brought back to 3236,2511 by its `cell`.

- While the hero stood by them, each thief's update came every 6 or 7 frames, with 0.100 or 0.117 s, and 703 moved a cell or two in some seconds.
- At the first leave, `0x640620` ran for 703 and then for 705 in the same frame; neither had an update for the 37.7 s away.
- At the return, `0x640640` ran for 703; the first update of both took 0.065 s, the next ones 0.117 and 0.100 s.
  703 stood at 3246,2495 and 705 at 3250,2512, the cells of their last updates before the leave.
- The driver's `effect 1 0.5 --seconds 30` on 703 raised its `A`'s factor to 1.5, read by the driver's `stats`; the hero left some 0.5 s later, again taking both off the timer in one frame.
  Through the 38.8 s away no update ran, and the factor stayed 1.5; at the return 703 stood on 3247,2493 and 705 on 3248,2515, as they had left, and their first update took 0.081 s.
  The factor fell back to 1 29.6 s after the return, 68.9 s after the effect was given.

The claims it bears: docs/re/movement.md, "The active sectors"; docs/re/spawning.md, "The sectors' functions".

## A scripted walk into an idle sector

**Seen** 2026-12-15 for #5315 under the driver of #448, in one run of the program: the Seraphim's new game, the god mode, the hero put by the driver's `cell`.
The walkers: the start script's creatures 500 (the type 687, made at 2164,3521 in 33,55) and 501 (the type 260, made at 2166,3500 in 33,54).
The function `rg5g1_ende` of the Seraphim's tree, run by the driver's `script`, queues under the anim mode two walks of each, 500's to 2165,3506 and 2068,3510 and 501's to 2166,3509 and 2068,3512, the second crossing from 33,54 into 32,54 at the column 2112.
The hero stood first at 2150,3508 in 33,54, which ran the `Init` and the `Enter` of 32,54 and read its cells, the hostile creatures within 27 cells killed by the driver's `kill` there and at 2184,3514; then at 2184,3514 in 34,54, so that the 3 × 3 was 33,53 to 35,55 and 32,54 idle.
Probed: `0x44BA12` (the objects' update taking a model away: the object's id, its place, its `+0x14`), `0x4F731A` (the moving action's stop: the id, the place, `+0x14`, the AI's state and the action), `0x59A9C8` (the queue's walk past its fifth order: the id, the place, the place noted, the count) and `0x640620` (taken off the timer); the driver's `creatures` polled 2 to 4 times a second.

- At the script's run 501, at 2166,3500, was stopped by the walk's first order: `0x4F731A` with its `+0x14` `0x480000`, the model's bit `0x4000000` clear, the AI's state 2 and the action 1; it walked from the next tick on, and 500 from the first order.
- Both walked their first walks and then west along the rows 3508 to 3511 at their walk, about 2 cells a second.
- 501 came onto 2111,3508, the first column of 32,54, some 73 cells from the hero; at its next update the objects' update took its model away (its `+0x14` from `0x4088048` to `0x88048`) and the moving action stopped it.
- From then at each tick, about every 0.1 s: the model there again as the update began (`0x4088248`), taken away, the queue's order, the stop.
  The fifth order after the stop reached `0x59A9C8` with the count 6 and the place noted 116266,188339 (in 2166,3509, the second walk's start) against its own 113320,188285; the eleventh, 1.2 s after the stop, with the place noted its own, and the walk was dropped.
  From then the moving action ran no more, and the model stayed away (`0x88248`).
- 500 did the same on 2111,3509: stopped, counted anew at the fifth order away from 116212,188178 (in 2165,3506), dropped at the eleventh, 1.2 s after the stop.
- Neither was taken off the timer (no `0x640620` for either); their updates came every 0.1 s through the watch.
- The hero then put at 2150,3508, so that 32,54 came into the 3 × 3: both stood on 2111 for the 4 s watched, the AI's state 0 and the action 0, their walks to the column 2068 gone.

The claims it bears: docs/re/movement.md, "The active sectors" and "The way's reach and its sectors"; docs/re/netscript.md, "The anim mode and the creatures' queues".

## The Mage's long bow and kite shield by their slots

**Seen** 2026-12-16 for #5421 under the driver (docs/03 §3.8): the save `all-arts-mage`, his slot 13 holding 7904; the driver's `wear` with its slots read, and a trace of `0x593320` at a shot on an immortal goblin warrior held beside him.
`wear 1733` put the long bow into the slot 12, the left hand; `wear 1200` then put the kite shield into the slot 12 too, in the bow's place; `wear 1733 --slot 13` put the bow into the right hand, the shield staying in the left.
So held, his shot asked the slot 114 at the rate 1.15, his attack speed 115: the class 7's.

The claims it bears: docs/re/movement.md, "The speed"; docs/re/equipment.md, the hands' rule.

## Cells, heights and doors in the Seraphim's start

Seen with it 2026-10-23 in the Seraphim's start: the chain of a cell is its level's own, the hero on a floor in the chain of the floor's cell and not of the ground's, and a chest on floor 3 of the building at (3342, 2507) in its floor 3's.
The height at a cell's middle is the mean of its four second heights times 2.5 (a cell of 1, 2, 1, 0 stands at 2.5), plus the floor's `+0x33` times 28 (224 and 448 on that building's floors 2 and 3, of `+0x33` 8 and 16).
The house's door of 50,40 (3256, 2578) is trigger 4220's cell on the ground and on floor 1, closed at the start, so neither walkable nor a cell the hero may stand on.

The claims it bears: docs/re/movement.md, "Which cells may be walked on".

## Stairs landing on a wall cell in 17,11

**Seen** 2026-10-25 (#227, check 24) on the two of 17,11: the hero put on the landing's wall cell stood on the walkable cell next to it 0.15 s later, (1135, 747) to (1136, 747) and (1135, 749) to (1136, 750), and in another run (1135, 749) to (1134, 750), the stair's own cell on floor 1, so nobody is stuck there; what moves it is not read (#978).

The claims it bears: docs/re/movement.md, "Changing layers".

## The leg of annehmen2003 and open-grass queue run

Probed 2026-10-28 (#1344): the Seraphim's walk of `annehmen2003` from her start on the chapel's floor 1 at 3236,2511 toward 3986,1813 headed for 3255,2493 on the ground, outside the chapel, the leg of `k` 27 (`d` 1,026, the step (+19, −18)).
Its way led to the chapel's west exit, 3227,2517, where she stood until the queue dropped the walk.
From open grass the hero ran on past its first leg, about 45 cells in 9 s, as the queue's walk orders it again.

The claims it bears: docs/re/movement.md, "The way".

## Straight line on open grass and way round the barrel

Seen 2026-10-25 with #448's driver: on open grass about (3183, 2503) the hero sent 7 cells east and 2 south ran along the line, through (3181, 2500), (3182, 2501) to (3185, 2501), (3186, 2502), not along a way's diagonals; by the barrel of (5938, 404) it walked its way's cells.

The claims it bears: docs/re/movement.md, "The way".

## Wide walkers and narrow gap at the monastery fence

**Seen** 2026-11-22 with the driver of #448 (#3069), every call of the two searches and of `0x4F7710` traced for the creature made.
West of the start's monastery a fence of the nibble 2 runs along the row 2511 from 3201 to 3212, and one open cell, 3213,2511, lies between its end and the monastery's mass at 3214,2511; the hero stood south of it at 3208,2515 or 3208,2514, each creature was made hostile north of it at 3208,2507.

- An orc warrior 38 searched ten times with `0x4F8AF0` and never with `0x4F9410`, took up its fight across the fence within 0.2 s, stood in the gap after 1.5 s and struck the hero after 2.4 s; a minotaur 41, big by its record's flag and of no radius, did the same.
- A troll 49 searched each time with `0x4F9410` at the radius 1, which answered 0 toward the hero; the line's search `0x4F8AF0` answered 1 while it walked its line to the fence, the order answering −1, and 0 from 3208,2510 on, the order 0.
  It stayed by the fence, between 3205 and 3210 on the rows 2509 and 2510, through runs of 16, 14 and 40 s, and in a fourth run, not traced, stood inside at 3210,2513 some 9 s after it was made (**hypothesis**: one of its steps along the fence brought it within two cells of the gap).
- A troll made at 3213,2508, the gap on its line to the hero at 3213,2514: `0x4F9410` answered 1 at each of its five searches, and it walked through the gap in 1.8 s and struck.
- A giant spider 55 made at 3208,2506 searched with `0x4F9410` at the radius 2, answered 0, walked its line to the fence at 3208,2510 and stayed.

The claims it bears: docs/re/movement.md, "The wide walkers (`+0x399`, `0x4F9410`)".

## Quest 1's novice stopping at the hero

**Seen** 2026-10-25 (#227, check 1): quest 1's novice stopped at the hero put in her way and stood there.

The claims it bears: docs/re/movement.md, "The walk's step into a closed cell (`0x5941A0`)".

## Garrison guards stepping into closed cells in 52,39

**Seen** 2026-11-24 (the driver of #448; the guards of the garrison of 52,39 running from a goblin, docs/re/ai.md, "Foes among the creatures"; probes at `0x596322` with the failed cell and the last that passed, at `0x593D83` with the new cell and the walker's, and at `0x5964A5`):

- a guard 257 at 3356,2495 heading for 3355,2494, a cell of the forest's mass, failed at the line's first cell, was put at its own cell's corner, whose cell is 3355,2494, and was stopped; so again at 3344,2487 toward 3343,2486, and a guard 295 at 3366,2505 toward 3365,2504, a road's mass;
- a creature 259 stepping along one axis from 3414,2521 onto 3414,2520, and later from 3414,2520 onto 3415,2520, a wall's cell, was refused by `0x593CE0` alone and stopped, each time;
- the guard 295 at 3361,2500, its line toward 3363,2501 (a mass) failing past 3362,2501, was put at that cell's corner, in its own cell, seven times in 1.4 s, held and not stopped, until a blow sent it off elsewhere;
- in some 8 minutes of the fight, 82 stops so of the creatures there, 44 of them within 2.4 s of a run off's order, after 0 to 11 of its 12 to 14 cells; on open ground the runs went their whole length.

The claims it bears: docs/re/movement.md, "The walk's step into a closed cell (`0x5941A0`)".

## Re-search frequency and hero's way round the barrel

**Seen** 2026-11-06 with the driver of #448 (#2014), each call of `0x4F7710` traced with its walker and its caller, the order's (returning to `0x4F539E`) or the search again's (`0x4F642B`):

- A click on open ground whose line is clear makes no search at all: the hero sent 18 cells east from 3252,2508 ran straight, neither call reached (the straight mode, which draws its line again at every tick).
- Sent from 5934,404 to 5946,404 across the barrel of 5938,404, the hero searched at the order and again at 0.32, 0.65, 0.87, 1.22, 1.32, 1.63 and 1.95 s, about once a cell of its run (0.1 to 0.35 s apart, at the ticks of the world), not every half second: the test of its first point (the fourth above) fires as soon as the walker has passed the place it searched from.
- The monsters about it (the types 274 to 278 of 92,6) searched again 0.42 to 0.65 s apart while they walked, about once a cell at their pace, and seconds apart between their walks, not every two and a half seconds.
- The hero's way round the barrel: 5935,404, 5936,405 along the row 405 to 5942,405, then 5943,404 to 5944,403.
- Not seen: the first leg's stop of a walk with no queue beyond 25 cells, which no click of the original's 1,024 × 768 at the zoom 2 reaches (21 cells along an axis at the most).

The claims it bears: docs/re/movement.md, "Searching again (`0x4F4770`)".

## Gladiator walking backwards in a step-back

**Seen** 2026-11-28 (the driver of #448, the Gladiator's steps back of docs/re/arts.md, "The order's distance", probed at `0x5957AC` and `0x5958AF`): at each frame he faced the negated direction of his way, walking toward `(0.11, 0.99)` and facing `(−0.11, −0.99)`, at his run's slot 41, and his clip's start lay 0.033 s later at each frame of 16.7 ms.

The claims it bears: docs/re/movement.md, "The walk backwards".

## Trace of annehmen2003 at the chapel's west exit

**Seen** 2026-11-04 with the driver of #448 (a trace of `0x4F7710` and a probe at `0x4F5EFF`, `script annehmen2003` at the Seraphim's start): at every tick the action's target `+0x158`, `+0x15C` was the far target 213938,97322 and the kept one `+0x391`, `+0x395` the leg, 174708,133815 at first (3255,2493) and moving on with her, each search answering −1, its last argument 1 after the first; on the exit her floor byte `+0x24` turned from 1 to 0 and the search answered 0; then 21 searches of the last argument 0 failed, two an order (the order's and its try at ±50), and the teleport put her at 3432,5455.

The claims it bears: docs/re/movement.md, "The chapel's west exit".

## Seraphim pathing to the island book stand

Seen 2026-11-03 in the running original (#1877): the Seraphim on the pond's shore at 3221,2536, clicking the book stand at 3221,2544 under the gazebo on its island, goes round the pond, over the bridge, and stands at 3222,2545 beside it; the stand's neighbour 3221,2543, nearest her by the distance, lies on the island's side that the stand cuts off, and a click on that cell's ground runs her a cell into the pond and stops.

The claims it bears: docs/re/movement.md, "The way's goal (`0x4F8560`)".

## Hero stopping at the merchant's house door corner

Seen 2026-10-22 in the original with its driver (#476): at the merchant's house of 50,40, its door open, the hero clicked onto the floor 1 beside the door from (3258, 2584), below the wall, walks to the exit (3257, 2579) and stops there, while from (3255, 2584) or (3254, 2582), left of the door, it comes onto the entrance (3256, 2578) straight up the grid and goes in.
From that exit the shortest way in is the diagonal onto the entrance past the corner of the wall's cell (3257, 2578) (**hypothesis**: `0x4FABE0` takes such a diagonal, which the walk does not step).

The claims it bears: docs/re/movement.md, "The way's goal (`0x4F8560`)".

## Hero's walk toward a closed and open door in 58,1

Read and **seen** 2026-11-26 for #3832 with the driver of #448: the Seraphim in the dungeon hall of 58,1 at 3718,93, the door 1383 at 3724,88 (its trigger 4225 on the cells 3723,88 and 3724,88) the one way into the kitchen of the rows 78 to 87; traces of `0x4F7710`, of the line with no way (`0x4FB44A`) and of the door's trigger.

- A closed door's cells pass no test of a step (`0x4EBCA0`, docs/re/movement.md, "Which cells may be walked on"), so no way of the hero leads through one: a click on the kitchen's floor at 3720,82 found no way, the line with no way (docs/re/movement.md, "The search (`0x4F8AF0`)") passed 3718,92 and 3718,91 and met the wall at 3719,90, and the hero walked those two cells and stood at 3718,91 after 0.7 s, against the wall, the door shut and sent nothing.
- With the door open, the same click's way led through the door's cell 3723,88: by 3718,92 and 3718,91, along the row 91 to 3722,91, then 3723,90 to 3723,85, 3722,84 and 3721,83 to 3720,82, in 2.9 s, searched again at nearly every cell.

The claims it bears: docs/re/movement.md, "A closed door on the way".

## Straight-way traces in combat and across a fence

**Seen** 2026-11-22 with the driver of #448 (#3069), each call of `0x4FCC80` traced with its creature, its two places, the id, the flag, its answer and its caller:

- Fourteen orc warriors 38 about the hero on open grass at 3205,2499, some 20 s: the chain's test (from `0x4DB94B`) passed its own id and the flag 0 in 445 calls and answered 1 in all; the parry's (`0x4E4EC7`) the hero's id and the flag 0 in 42, all 1, of the strikers beside the hero.
  The melee's test (`0x4E488C`) passed the hero's id and the flag 0 in 4 calls and answered 0 in all, on open ground, for two orcs of the second ring: from 3206,2502, from 3208,2498 and from 3205,2502, where the next cell of each line, 3206,2501, 3207,2498 and 3205,2501, held a striking orc of the first ring as the run was paused seconds later.
  The idle handler's (`0x54413D`) passed the hero's id and the flag 1 in 144 calls and answered 1 for every orc but one that the driver had made on a closed cell of the nibble 2 none of whose corners is low (3203,2492), whose own cell failed each time.
- The hero in the fenced garden above at 3208,2515, a thief 304 and then an ice druid 141 made north of the fence at 3208,2504: the idle handler's test answered 1 across the fence's cell 3208,2511 for both; the thief ran round through the gap and struck, and the druid shot from 3210,2510 across the fence (its action 5).
- An ice druid at 3205,2491, the hero at 3205,2499 and a peaceful orc standing between them at 3205,2496: the idle handler's test answered 1 across it.
- The hero's own launch's test (from `0x51DD80`) ran twice a frame for seconds on end with the id of an orc beside the hero and the flag 1 (**hypothesis**: the one under the cursor, for the cursor's glow).
- Not seen: a line with the asker's own id across a creature, and the hero's reach for a container across a hostile one.

The claims it bears: docs/re/movement.md, "The straight way (`0x4FCC80`)".

## Mage in water form walking past and attacking goblins

**Seen** 2026-11-22 in the running original (the driver of #448, #3084): the Mage of level 15 on the open grass of 3190,2512, a hostile goblin warrior of level 1 made 4 cells east of her and held there by the effect 15, the walks ordered by clicks on the ground 8 cells beyond it; the query's calls for the hero traced with their answers (`0x54A6D0`), and the reaches of the step's test's refusal for a creature (`0x4F83D3`) with their stepper.

- Without the water form the query answered 0 at every call, 291 in the walk, the refusal was reached for the hero as her line met the goblin's cell, and she went round it: from 3193,2512 by 3193,2513 along the row 2513 to 3196,2513 and back to 3196,2512.
- In the water form (the spell 4 at level 20, her model the translucent figure) it answered 1 at every call, 95, 78 and 67 in three walks, the refusal was not reached once, and she walked the row 2512 straight through the goblin's cell 3194,2512 each time, the goblin standing in it before and after.
  The form begins some seconds after the cast: a walk ordered 3 s after the click had the query answer 0 for its first calls, with two refusals, and 1 from then on, and passed through the cell all the same.
- A click on a goblin, her attack, had the query answer 0 at once and through the approach and the strike, 29 calls of 29 and 318 of 318, the form still on her.
  With a second goblin 8 cells off and the first on her line to it, her approach was refused eight times and bent round the first, along the row 2513 beside its cell, and the goblin attacked took her for its target.
- The query is asked for the hero at every frame of a walk, by the walk's own step, and several times in the frame of an order.

The claims it bears: docs/re/movement.md, "The objects in the way".

## Measured walk and run speeds in world units

**Confirmed** in the original (2026-10-23, #599, the hero's position sampled every 20 ms): the Seraphim runs 294 units a second, by the formula `180 · 1.25 · 1.32`, 297; a townsperson of type 655 walks about 102, by `60 · 1.25 · 1.30`, 97.5; so the speed is in world units a second.

The claims it bears: docs/re/movement.md, "The speed".

## Mage bow and crossbow motion factors in 0x413610

**Seen** 2026-11-23 (the driver of #448; the Mage of a new game in the god mode on the grass at 3283,2533, a long bow 1733 in his right hand and a kite shield 1200 in his left, so of the class 7, shooting at an immortal goblin warrior beside him; probes at `0x4136A7` for the factor read, the rate, the slot and the speed, at `0x593320`, `0x4DF306`, the shot's read `0x4DD855` and its loose `0x4DEFD7`):

- a shot's start asked the slot 114 at the rate 1.15 (his attack speed 115, the chain 1.0), `0x413610` read 1.4 and gave the speed 2.0125, `1.25 · 1.15 · 1.4`, and the clip's end lay 2.3354 s after its start, its 4.70 s at that speed, where `1.25 · 1.15` alone gives 3.2696 s;
- with the button held, twice, the shot went on 77 times at the rates 1.15 to 1.725 (the chain from 1.0 to 1.5), each time with the factor 1.4, and the clip's length after each the 4.70 s over the new speed; in the second hold, at the chain 1.5 but for its first two shots (the speed 3.01875, 1.5569 s; the two, the hold's first shot and its first going on, at the chain 1.4 that the first hold had left, docs/re/fight.md, "The shots' chain"), 74 arrows left in 96 s, 1.18 to 1.52 s apart, 1.30 s the median, 0.76 a second, where without the factor (2.15625, 2.1797 s) the same shot's going on gives about 1.85 s, 0.54 a second (docs/re/fight.md, "The archers");
- with a heavy crossbow 1731 in his right hand the shot asked the slot 139, whose `MAGE_ATTACK_ARMBRUST_A` holds 0.6: `0x413610` read 0.6 and gave the speed 1.875, `1.25 · 1.5` with no factor, the clip 2.976 s long, its 5.58 s at that speed, and the arrows left 2.53 to 2.63 s apart.

The claims it bears: docs/re/movement.md, "The speed".

## Hero run start, per-frame stepping and arrival stop

**Confirmed** by a probe of the hero's run of 9 cells (2026-10-23, its position sampled about every millisecond, the ticks marked by the drops of `0xAD6EFC`): the action `+0x150` went from 0 to 1 exactly at the first tick after the order, and the first step came in that frame; the position then changed at every frame, about 5 units each at 300 a second, at every offset within the ticks.
The hero reached its target 51 ms into a tick, its last change of position, but its action stayed 1 until the second tick after (183 ms later), went to 2 there and to 0 at the next tick.
A capture of the screen around an arrival (a frame every 33 ms) showed the run clip playing in place on the frames between the last step and the action leaving 1, then the blend into the stand: so the hero runs in place for one or two ticks after it arrives.

The claims it bears: docs/re/movement.md, "The hero's orders and its stop".

## Building-cell stepping ignores the ground chain and blocks across floors

2026-12-23, #6110, the original under its driver (`tools/original/host.py --holder researcher-movement`, docs/03 §3.8).

**Setup:** New Ancaria bronze game with a Seraphim (`god on`), tracing `0x4F7E10` (`--abi thiscall --args ptr,uint --ret uint --ids 1`) and probing the building-cell branch at `0x4F7EFE` (`uint@esi+0xc,int@ebp+0x4,int@ebp+0x8,uint@ebp+0xc`) plus the entry probe `0x4F7E1C` for the control.

1. **Ground chain skipped on a bit-0 porch cell (sector 50,39):** cell `(3237, 2523)` belongs to building `758529` (1 floor, ground `0xD0` walkable, `flags 0x01`, floor 1 `758530` empty).
   Hostile goblin `1363` (`type 32`, `+0x1F4 = 0x1`) was spawned on the ground at `(3237, 2523)` and held (`hold 1363 on`).
   Hero was placed on the ground at `(3239, 2524)` and ordered `go 3235,2523`.
   Control: hostile goblin `983` (`type 32`, `+0x1F4 = 0x1`) was spawned and held on adjacent non-building cell `(3237, 2524)` (`flags 0x00`), and hero was ordered from `(3239, 2524)` via `go 3235,2524`.
2. **Cross-floor blocking in a two-floor building (sector 54,38):** cell `(3493, 2474)` belongs to building `829419` (ground `0xD1` `flags 0x03`, floor 1 `829420` `0xD0` walkable at height `25.0`, floor 2 `829421` `0xD0` walkable at height `167.4`).
   Hero was placed on floor 2 at `(3493, 2476)` (`inside 54,38:2`); hostile goblin `983` (`type 32`, `+0x1F4 = 0x1`) was spawned on floor 1 at `(3493, 2474)` and held (`hold 983 on`), leaving floor 2 at `(3493, 2474)` empty (`cell-info 3493,2474`).
   Hero was ordered `go 3493,2473`, then from `(3492, 2473)` ordered `go 3493,2474`.

**Seen:**

- On porch cell `(3237, 2523)` (`flags 0x01`), `0x4F7EFE` logged `(1, 3237, 2523, 0)` and `0x4F7E10` returned `1` on the initial straight-line test (frame 11083) and on every per-frame step across `(3237, 2523)` (frames 11105–11110); the hero walked straight through `1363`'s cell to `(3235, 2523)` without detouring, and a roaming hostile (`705`) also stepped onto `(3237, 2523)` beside `1363`.
- On control cell `(3237, 2524)` (`flags 0x00`), the straight-line test reached `(3237, 2524)` and failed (frame 14320), triggering window search (137 calls) that detoured north via `(3236, 2523)` around `983` to `(3235, 2524)`.
- On floor 2 of building `829419`, ordering `go 3493,2473` entered `0x4F7EFE` on `(1, 3493, 2474, 2)` and returned `0x4F7E10 = 0` (frame 2447), forcing a detour west via `(3492, 2475)` → `(3492, 2474)` → `(3492, 2473)`.
- Ordering `go 3493,2474` directly from `(3492, 2473)` again hit `0x4F7EFE` on `(1, 3493, 2474, 2)` with `0x4F7E10 = 0` (frame 3870), and the hero remained standing at `(3492, 2473)` unable to step onto the empty floor-2 cell above `983`.

The claims it bears: docs/re/movement.md, "The objects in the way".

## Chest lifted onto floor 1 in Silver Creek

2026-12-23, #6186, the original under its driver (`tools/original/host.py --holder issue-6178`, docs/03 §3.8).

**Setup:** New Ancaria bronze game with a Dwarf (`new-game --class dwarf`, `god on`), starting at `(3470, 2779)` in sector 54,43 so sector 49,44 loads on arrival.
Teleported outside the Silver Creek house anchored at `(3167, 2828)` via `cell 3162,2835`, inspected `cell-info 3166,2835`, `cell-info 3167,2828` and `cell-info 3168,2815`, and captured a frame outside.
Teleported inside the house onto floor 1 via `cell 3167,2833 1`, checked `point #1449` and `point 3166,2835`, captured a frame inside, clicked the chest at `(360, 390)`, and re-checked `cell-info 3166,2835`.
Teleported to `cell 3164,2816` to inspect nearby outside chest `chestR2_13` at `(3168, 2815)`.

**Seen:**

- At `(3162, 2835)` outside building `741623` (1 floor, anchor `+1,-7` at `(3167, 2828)`), the stone exterior wall was solid with no chest showing through it.
- `cell-info 3166,2835` (sector 49,44, cell 30,19) reported ground `IND-STONE` (`0xD1`, `flags 0x07`, mass, closed trigger `2268` `chestTrigger`, state `0x0000`, not walkable) with no object in the ground chain, and floor 1 (`record 741624`, inside `49,44:1`) `IND-STONE` (`0xD0`, `flags 0x00`, walkable, hero may stand there) holding `1449` (`type 5201`, `chestR2_15`).
- On floor 1 at `(3167, 2833)`, the roof cut away and `chestR2_15` (`1449`) stood visible in the southwest corner (`point #1449` at `371, 410`).
- Clicking `(360, 390)` walked the hero onto `(3166, 2835)` on floor 1 (`flags 0x00`), opened `1449`, and dropped `1455` (`type 5132`, gold `47`) into floor 1's cell chain.
- At `(3164, 2816)`, `chestR2_13` (`1391`, `type 5201`) showed openly on the ground outside the nearby house; `cell-info 3168,2815` (sector 49,43, cell 32,63) reported no building, ground `KIESROAD` (`0xC0`, `flags 0x06`, closed trigger `2268`, state `0x0000`), holding `1391` in the ground chain.

The claims it bears: docs/re/movement.md, "Changing layers".

## Bundin leaving unwalkable 2277,3860 via 0x4F4770 retry

2026-12-26, #6627 (reported in #6577), the original under its driver (`tools/original/host.py --holder research-6577`, docs/03 §3.8).

**Setup:** Two new Ancaria bronze games with a Seraphim (`new-game --class seraphim`, `god on`, `level 30`), teleported to `(2278, 3862)` so `Region25Init` spawned Bundin (`res:17300`, type `670`, boss, group `2503`, `DefPos` `pos_gegner1_2503 = (2277, 3860)`, radius 0).
Nearby hostile fills were cleared (`kill 25`), the hero was placed at `(2280, 3864)`, and `script change2503` was run to turn Bundin and group `2503` hostile.
Run 1 (Bundin id `1373`) traced `0x4F7710` (`--abi thiscall --args hex,int,int,uint,uint --ret int --ids 1373`) and `0x4EBCA0` (`--abi thiscall --args ptr,uint,uint --ret hex --ids 1373`), sampled `creatures 25` every 1.5 s for 7.5 s, and inspected `cell-info` on `(2277, 3860)` and its four cardinal neighbours.
Run 2 (Bundin id `1368`) probed `0x4F7750` (`int@esi+0xc,u16@esi+0xfc,u16@esi+0xfe,u16@esi+0x150,u16@esi+0x152,int@esi+0x1c,int@esi+0x20`), `0x4F77D8` (`int@esi+0xc,u16@esi+0x152`), `0x4F53CE` (`int@ebp+0xc,u16@ebp+0xfc,u16@ebp+0x152`), `0x4F541D` (`int@ebp+0xc,u16@ebp+0xfc,u16@ebp+0x152`), and `0x4F562E` (`int@ebp+0xc,u16@ebp+0xfc,u16@ebp+0x152`).

**Seen:**

- Before `change2503`, Bundin stood at exact cell `(2277, 3860)`, world `(122223, 207176)` (not nudged off the cell), level 1, health `164/164`, peaceful boss, `ai 0.0`/`0.1`, `action 0.1`, side 3, flags `0x80000`.
- `cell-info 2277,3860` (sector 35,60, cell 37,20) reported no building, ground `IND-STONE` (`0xD2`, `flags 0x00`, not walkable, corner heights `0 0 0 0`); neighbours `(2277, 3861)` and `(2278, 3860)` were `0xD0` walkable, while `(2276, 3860)` was `0xD2` and `(2277, 3859)` was `0xD1` (both not walkable).
- After `change2503` (run 1 frame 2984, run 2 frame 10837), `0x542B20`'s idle aggro check (`0x544217`) called `0x4F7710` with Bundin standing at `(122223, 207176)` in `ai 0.1`, `action 0.1` (`+0x152 = 1`), bypassed `0x4F7750`'s own-cell `0x4EBCA0` check, and returned `-1` (way found).
- Two ticks later (run 1 frame 2996, run 2 frame 10850), `0x4F4770` `case 0` began the melee approach (`ai 4.2`, `action 1.0`): the first `0x4F5399` call hit `0x4F7750` with `(1368, 4, 2, 1, 0, 122223, 207176)` (`+0x152 = 0`), `0x4EBCA0` returned `0x0`, `0x4F77D8` logged `(1368, 0)`, and `0x4F7710` returned `0`.
- In the same frame, `0x4F53A9` set `+0x152 = 2`, `0x4F53CE` logged `(1368, 4, 2)`, and the retry at `0x4F5399` entered `0x4F7750` with `(1368, 4, 2, 1, 2, 122223, 207176)` (identical target coordinates `(122384, 207390)` in run 1), bypassed own-cell `0x4EBCA0`, returned `1` via `0x4FABE0`, and hit `0x4F541D` with `(1368, 4, 2)` without reaching `0x4F562E`.
- On the next tick (frame 10856), Bundin stepped off `(2277, 3860)` to `(122242, 207194)`, reached `(122305, 207257)` = cell `(2279, 3862)` by frame 10875, levelled to level 32 (`health 2499/2499`, hostile boss, side 2, flags `0x80201`), and struck the hero (`action 3.1`/`3.2`, target 1); `0x4E48F1` was not needed because the retry succeeded immediately.

The claims it bears: docs/re/movement.md, "Searching again (`0x4F4770`)"; docs/re/netscript.md, "`DefPos` as a record's cell".

## Hill Giant crossing the sector 20,34 ford

2026-12-29, #7155 (reported in #7140), the original under its driver (`tools/original/host.py --holder issue-7140`, docs/03 §3.8).

**Setup:** New Ancaria bronze game with a Dwarf (`new-game --class dwarf`, `god on`, `level 10`), teleported to the river ford north of Slater's Grave in sector `(20, 34)`.
Inspected `cell-info` over `(1328..1340, 2187..2202)`, then spawned hostile level-8 Hill Giants (`spawn 49 --at X,Y --level 8 --hostile`, radius 1) across seven hero/giant pairs.
Traced `0x4F7710`, `0x4FABE0`, `0x4F9410`, `0x4F8AF0`, `0x4F8560`, and `strike`, and probed `+0x259` at `0x4F8582` and `0xAD3BA5 = 1` at `0x4F875E`.

**Seen:**

- `cell-info` showed unwalkable `WATERA` (`0x92`) mossy boulder cells at `(1333..1335, 2191..2192)` and `(1333..1334, 2193)`, with deep river east and southeast.
  A wide corridor passing the radius-1 diagonal corner check ran along `x = 1329..1331` to the open north bank `y <= 2189`, while column `1332, 2190..2194`, row `1333..1336, 2190`, and `(1336, 2191..2192)` were walkable but failed the corner check.
- With the hero on the open bank at `(1336, 2189)` and giant `1510` at `(1334, 2200)`, every `0x4F9410` call returned `1` with zero `0x4F8AF0` fallbacks.
  `0x4F8582` logged `+0x259 = 0` with `0x4F875E` reached on the `0x544217` aggro probe, `+0x259 = 1` without `0x4F875E` on the initial `0x4F5399` move order, and `+0x259 = 0` with `0x4F875E` on every `0x4F6426` re-search.
  The giant walked `(1334, 2200)` → `(1333, 2199..2195)` → `(1332, 2194..2190)` → `(1333, 2190)` → `(1334, 2190)` (entering narrow column `1332` via `0x4FB2CC`'s 5 × 5 marks) and struck the hero in 2.5 s.
- With the hero behind the boulder at `(1334, 2190)` (giant `1517` from `(1334, 2200)`) or `(1333, 2190)` (giant `1525` from `(1334, 2200)`), every `0x4F9410` call returned `1` with zero `0x4F8AF0` fallbacks.
  At `t = 0.35 s` (`+0x259 = 1`, `0xAD3BA5 = 0`, 10 cells away with no `0x4FAA60` overlap on the target), `0x4F8560` marked the narrow target cell `1` and `0x4F9410` still returned `1`.
  Both giants crossed west of the boulder and struck the hero from `(1332, 2191)` and `(1332, 2192)` within 2.6 s.
- Starting at `(1332, 2193)` toward `(1336, 2189)` (`1533`) or `(1334, 2190)` (`1540`), and at `(1334, 2194)` toward `(1334, 2190)` (`1547`), every `0x4F9410` call returned `1` and each giant routed past the boulder to strike in 1.2–3.2 s.
- With the hero at `(1336, 2192)` (all four cardinal neighbours narrow or unwalkable, only diagonal `(1337, 2191)` wide) and giant `988` at `(1334, 2200)`, the aggro probe (`+0x259 = 0`, `0x4F875E` reached) marked the walkable eight neighbours `1` and returned `0x4F9410 = 1`.
  The initial move order (`+0x259 = 1`, `0xAD3BA5 = 0`) marked only `(1336, 2192)` as `1`, leaving cardinal neighbours `(1336, 2191)` and `(1337, 2192)` unmarked narrow cells, so `0x4F9410` returned `0` and fell back to `0x4F8AF0 = 1` (stepping to `(1334, 2199)`).
  The first moving re-search from `(1334, 2199)` (`+0x259 = 0`, `0x4F875E` reached) marked the eight neighbours `1` again, returned `0x4F9410 = 1`, routed west around the boulder via `(1331, 2193..2191)` → `(1332, 2190)` → `(1335, 2190)`, and struck the hero twice.

The claims it bears: docs/re/movement.md, "The wide walkers (`+0x399`, `0x4F9410`)", "The way's goal (`0x4F8560`)" and "The objects in the way".
