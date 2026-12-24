# The evidence of docs/re/ai.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The spider's leap

**Seen** 2026-12-08 for #4669 under the driver of #448 (`load all-arts-wood-elf`, `god on`, `time 12:00`, `cell 4133,2657`, a ground standing at 0, her hired follower 693 held by the driver's `hold`; the decision `0x4D76C8`, the sub-state 14's entry `0x4E3F78` and its strike `0x4E3FB4` probed with the spider's `+0x84` and `+0xF0`, the throw `0x44DED0` and the preset `strike` traced):
- a spider 71 of level 5 spawned hostile 3 cells east took the leap at four decisions 0.24 to 0.33 s apart, each throw of the velocity `(10·dx, 10·dy, 150)` along the line to her (−751 and −838 for its first, from 3 cells off, −317 and −344 for its last) and of the spins (−13, −6, 14), (1, 13, 10), (−3, −6, 2) and (−14, 1, 13);
- the sub-state 14's first update after each throw found its model 29.4 to 30.8 over the ground (at 0), its second 39.3 to 40.9, and it struck at the first that found it above 30: a blow at her, which the god mode spared, and one at itself in the same update, each time;
- of its five blows at itself three missed and two hit for 19 and 12, the second killing it; between them, at a third of its health, it fled (the AI's state 4.3), came back, struck her once from its band (4.2) and leapt again;
- the Wood Elf's 1006 (`arts make 1006`) at an immortal goblin warrior 76 of level 5 spawned 5 cells east made two spiders of level 1 and the health 25 at it; they leapt and struck it ten times, every blow missing, and themselves ten times, six hits of 4 to 12, which killed both within 6 s of their first blows.

The claims it bears: docs/re/ai.md, "The other marks".

## A boss minimummy's blinks

**Seen** 2026-12-08 for #4670 under the driver of #448 (`load all-arts-gladiator`, `god on`, `time 12:00`; the blink's branch `0x4D8FAD` probed with its mode, the teleport `0x54D9D0` traced with its answer, the melee's writes of the sub-states 2 and 1 `0x4E139C` and `0x4E13C4` probed with the creature's AI's state `+0xFC`, the preset `strike` traced, and the creature's states read every 0.2 to 0.3 s):
- at 4133,2657, open grass, a minimummy 342 of level 10 spawned a boss and hostile 2 cells east blinked at its first decision and again some 18 s later; the teleport moved it each time, the melee's write found it in the AI's state 0, it stood idle (0.0, 0.1) and took the Gladiator up again within a second, ran about her (4.6, the moving action) and threw a volley of four daggers from 7 cells (11.1, the action 8), striking no blow hand to hand in 22 s;
- spawned so on the floor of the building at 4122,2648 beside her, it blinked twice in 25 s, the second blink taking it out of the building onto the ground, where it stood idle (0.0) for the 19 s left of the run, she on the building's floor; it struck no blow;
- about that building, the Gladiator put beside it 14 times by the driver's `cell`, it blinked 11 times: the teleport refused 3 points, by the building's walls, and each time the melee's write found it in the AI's state 4, and it struck her hand to hand from 2 cells (the action 3) 3, 2 and 1 times before its next decision blinked it;
- the 8 teleports that moved it each left it in the AI's state 0, where it stood or walked 0.3 to 4 s before it took her up again (4.0, 4.6), and blinked anew where she then stood within its reach.

The claims it bears: docs/re/ai.md, "The dispatch and the common ground" and "The other marks".

## The dark elves' arts while they fight a follower

**Seen** 2026-12-08 for #4699 under the driver (docs/03 §3.8): a Seraphim of level 1 imported on bronze, `god on`, a wolf 588 spawned peaceful and immortal beside her and hired (`hire`), then a dark elf 319 of level 2 spawned hostile and immortal 5 cells off.
The strikes were traced (`trace strike`), and the dark elf's order probed after its art's store (`0x4D8101`: the art `+0x120`, the order's target `+0x100`, its own target `+0x104`, the order's point `+0x108` and `+0x10C`, its own place `+0x1C` and `+0x20`).
Its AI's state and target were polled about every 0.5 s (`creatures`), and frames taken while it was in the state 11.

- The wolf struck the dark elf within some 2 s, and the dark elf took the wolf for its target; the hero then walked off.
- At 3250,2511, the hero 8 cells off on open ground: a kick's order made it leave the wolf, it stood beside the hero 1.65 s later and the kick struck him; it then struck the hero hand to hand 6 more times, about once a second, before it struck the wolf again.
- With the hero 8 to 9 cells off inside the chapel by the start (its interior's floor), four orders (a kick, a venom, two `Attacke`s) moved it two cells at most, in the state 11 and its action 10, and none struck the hero.
- With the hero 2 to 3 cells off, the dark elf between him and the wolf: each of 15 kicks struck the hero 0.5 to 0.65 s after its order; 10 `Attacke`s of 13 struck him once 4.4 to 4.7 s after the order, the others not at all; after each it struck the hero hand to hand 0 to 4 more times (once 7, after a bomb) and then the wolf again, `creatures` naming the wolf its target throughout.
- Every bomb 1049 and venom 1052 flew to the wolf: the probe's point stood on the wolf's cell: with the dark elf at 3243,2503 and the wolf at 3245,2504, it lay 106 and 78 on from the dark elf, some 2 and 1.5 cells, the hero 2 cells the other way.
  The frames showed the ball arcing to the wolf and the green pool under it; the pool's strikes, once a second for some 22 s, fell on the wolf alone, the hero 5 cells off untouched.
- A second dark elf at 3297,2529, the hero walked 11 cells off and the wolf staying in the fight: five bombs in a row landed at the wolf.
  Then an `Attacke`'s order with the hero 7 cells off made it walk to him, beside him within 2.7 s, and it struck nothing; a kick ordered 6 s after struck him.
- In all, 91 orders: 32 `Attacke`s, 28 kicks, 18 bombs and 13 venoms, every one with the hero for the order's target, 83 with the wolf for its own; they came 8 to 10 s apart while it fought.
- A 701 of level 2 spawned hostile and immortal took the hero for its target (`0x4D79A6` probed as `0x4D8101`): 10 orders in 40 s, 3 to 7.5 s apart, each aimed at the hero, its point on his cell; each `Attacke` 1002 struck him five times within some 1.3 s of its first blow, each `Hardhit` 1001 once.

The claims it bears: docs/re/ai.md, "The other marks".

## The stands after a decision of the sub-state 0

**Seen** 2026-12-08 for #4664 under the driver of #448 (`--mute`; `load all-arts-gladiator`, `god on`, `time 12:00`, `day-speed 0`, `cell 4133,2657`; probes at the melee's entry `0x4E06C6` and its return `0x4E4C72`, each reading the creature's id, its AI's state and sub-state `+0xFC`/`+0xFE`, the bytes `+0x128` to `+0x12B`, its action `+0x150`/`+0x152`, its walk's point `+0x158`/`+0x15C`, its place `+0x1C`/`+0x20`, its target's place `+0x108`/`+0x10C` and its gait `+0x1F8`; at the specials' return `0x4D5F39`, their answer with the same fields; and at the paths' instructions: the mark 1's run `0x4D5854`, turn `0x4D5914`, band's entry `0x4D553E` and cast `0x4D56A4`, the keep-back's walk `0x4D50A2`, the goblins' run round `0x4DB5B0` and the plain minimummy's `0x4D8EBD`):
- the creatures: an orc shaman 67 (the mark 1) of level 3 spawned hostile 4 cells east of the Gladiator; then two goblin warriors 76 of level 1 spawned hostile and immortal a cell west and a cell north of her, which fought her; a goblin warrior 76 spawned a boss (levelled to 29 at its first fight) at +4,+1; two more shamans 67 of level 3 at +4,−3 and −3,+4; then the hero put at 3140,2730 beside a fill's group of goblin warriors 76 and a type 128 of level 4, which fought her;
- the entries into a fight beyond the first were the driver's `hold … on` and, a second later, `hold … off`, whose let-go takes the fight up again by the idle state, every 4 to 8 s; a creature's casts' ends were its own;
- the shaman alone with her: its first decision (4.0, 215 off) cast; after its first two casts' ends it decided in 4.0 and went hand to hand at once (its first roll); between its strikes it decided in 4.6, its turn standing 10 updates, the count 10 to 0 a tick each, and deciding at the 11th; a run decided in 4.6 walked 25 updates, 290 units, to its point 309 off, and stood;
- with a goblin nearer her, the same shaman decided in 4.0 at every update after each cast's end and let-go: its loops of 1 to 10 updates, turning, ended in hand to hand where its first roll took it; with the second goblin and the boss about her it stayed in 4.0 through 385 consecutive melee updates over 55.7 s with no hold on it, turning 376 times, casting 7 times and running twice, and never took 4.6 nor stood a count;
- 17 runs of the mark 1 decided in 4.0, by the three shamans from 118 to 269 off her after let-goes and casts' ends, their points 140 to 532 off themselves: each walked 10 to 13 units in its update; at the next the melee's entry found the moving action 1.1 in 4.0, the specials found it standing (the action 0.0) and decided again, a turn each time; in 77 s of let-goes the three shamans were in 4.0 for 459 to 481 melee updates each and never in 4.6, their casts and runs together 5.0 to 8.8 s apart;
- the boss goblin: its first decisions (4.0, 222 off, the farthest of the hero's four hostiles) turned twice, an update each, and left the special mode at the third, hand to hand; after its strike it decided in 4.6, stood its count 2, and walked to 280 from her (the count 25) 12 to 26 updates, 158 to 390 units, its count taken down a tick each; after a let-go 262 off it decided in 4.0 at each of 29 updates over 3.0 s, ordering the walk 10 times, each to a point at its own angle 55 to 528 off itself, each walk lasting its one update, 12.0 to 15.8 units, stopped at the next, which decided again; it came from 262 to 188 off her and went hand to hand; at its eight later let-goes, 121 off her, it left the special mode at its first decision each time (which test left it was not traced);
- the goblins of the fill, two of them let go ten times each while the others struck: 131 runs round a striking member (the tail `0x4DB628`) decided in 4.0, each stopped at the next update after 0 to 39 units, 41 of them with no step, often ordered anew to another point in that update, at up to 20 updates in a row (2.0 s); 48 decided in 4.6 walked 1 to 41 updates, the count 15 taken down a tick each;
- no update in 4.0 found the special mode with its count without deciding: none stood;
- the plain minimummy's run round was not tried, the driver's `spawn` making creatures of no group.

The claims it bears: docs/re/ai.md, "The stand count's stores"; docs/re/fight.md, "Melee: the AI's state 4".

## A pause's resume: the Dwarf's update and regeneration traced

**Seen** 2026-12-04 in the running original (the driver of #448; the Dwarf of the save `all-arts-dwarf` at 4133,2657 under the god mode, his war cry 1089 regenerating; the ticks `0x60F130`, the creatures' update `0x5375C0`, the regeneration `0x562730` and the pause's setter `0x641720` traced through a pause by the driver's setter of 1.03 s and one by the key P of 1.10 s): through both the ticks went on every 6 or 7 frames, and neither his update nor his regeneration was called; at the first tick after each resume his update took 1.150 s and 1.217 s, the sums of the ticks since his last update, and his regeneration 0.300 s; every other update and regeneration took its tick's own time.
  The war cry's regeneration, read by the driver's `arts`, ran 1.3 s in the second before the first pause and 1.5 s and 1.4 s in the second after each resume, at `GameSpeed` 1.25.

The claims it bears: docs/re/ai.md, "The world's tick".

## The hero's update and the regeneration's accumulators against the ticks

Observed: the hero's update came every 100 or 117 ms, with its argument 0.1 or 0.117, so every 6 or 7 frames at 60 a second, 108 ms on average.
The hero, two goblins and two horses changed their regeneration's accumulators at the same moments, and the hero's at each of 18 resets of `0xAD6EFC` in 2 s and at no other time.

The claims it bears: docs/re/ai.md, "The world's tick".

## A goblin's states and place against the ticks

A probe of a hostile goblin coming at the hero and striking (2026-10-23, #617): every change of its action `+0x150` and of its AI state `+0xFC` fell on a tick, at its offset 0, its strikes' starts and ends among them (a strike of 12 ticks, 1.30 s), while its position changed at every frame as it walked; the hero's position too moves at every frame, its action's changes and the mouse's orders on the ticks (docs/re/movement.md, "The hero's orders and its stop"; #640).

The claims it bears: docs/re/ai.md, "The world's tick".

## The hero's attack's states against the ticks

A probe of the hero's attack (2026-10-23, #617, the hero's AI and action states and its target read at every frame against the ticks, a goblin within its band clicked about every 1.2 s): each of 29 changes fell on a tick.
At a click's tick the hero took the AI's state 4 in its sub-state 0, at the next its sub-state 2, and at the one after the attack action 3 in its sub-state 1, the AI back to 0; the action's sub-state 2, the hit, came 4 ticks into the strike (0.43 s), and the action ended 5 or 6 ticks after that.

The claims it bears: docs/re/ai.md, "The world's tick".

## The hero's look against the ticks

The hero's look (`0x547070`) ran at 53 ticks and at no other frame, 220 to 350 ms apart.

The claims it bears: docs/re/ai.md, "The world's tick".

## The look's stop of an owned horse and of guards beside the Seraphim

**Seen** 2026-11-24 (#3591, #3648; the driver of #448): the look stopped an owned horse in the flight (docs/re/ai.md, "Foes among the creatures", "What the order comes to"), and, seven times in some 2 minutes, guards of the garrison of 52,39 that fought a goblin beside the standing Seraphim, within 90 of her (`0x52F035`).

The claims it bears: docs/re/ai.md, "Dormant and awake".

## Quest 1's novice and the townsfolk walking into the standing hero

**Seen** 2026-10-25 (#227, checks 1 and 10): quest 1's novice, walking under `NPC_Goto` (the action 1 with the AI's state 0, which the look passes over), stopped at the hero standing in her way and stayed there, never stepping aside (#977); townsfolk walking by their behaviours met the standing hero head-on and went to a point about 4 cells off, or round it (the look's stop and their behaviour's next decision, by the reading above: **hypothesis**).

The claims it bears: docs/re/ai.md, "Dormant and awake".

## A shot's end and the hero's next look

**Seen** 2026-11-21 (#3303, the driver of #448 probing `0x542B20`, `sdk_WAKE`, `0x547070`, `0x4E0300` and `0x4DBFC0`): a creature whose shot has ended stands dormant (the AI's state 0, its sub-state 0) until the hero's next look wakes it; its idle handler then takes its target up, and it shoots again some ticks after its wake (docs/re/fight.md, "At range: the AI's state 8").

The claims it bears: docs/re/ai.md, "Dormant and awake".

## Three ice druids' looks ending in the attack

Not seen again: in two runs of some five minutes on 2026-11-22, three ice druids of level 10 made hostile beside the Vampiress of the levels 1 to 3 under the god mode, their own arts and then the driver's effects 16 and 17, the driver's probes of those ends (`0x543E16`, `0x5442E6`, `0x544265`) and of the attack (`0x54427A`) found every end of a druid's look in the attack, 328 of them.

The claims it bears: docs/re/ai.md, "Dormant and awake".

## Three ice druids beyond the chapel's wall

**Seen** 2026-11-22 for #3472 (the driver of #448, the Seraphim of level 4 under the god mode standing inside the starting chapel's floor at (3241, 2510), three ice druids of level 10 made hostile at (3249, 2511) outside its east wall, 7 to 8 cells off, the same probes and the door search `0x4D4800` traced): for 40 s every look of each druid ended at the second end, no straight line (`0x5442E6`), its door search answering 0 each time (416 of each), and the druids stood or stepped about outside the wall, none attacking; the goblins near the hero, of level 1 against her 4, ended at the levels' end (`0x543E16`) meanwhile.

The claims it bears: docs/re/ai.md, "Dormant and awake".

## Two rabbits fleeing the Seraphim

**seen** 2026-11-24 for #3592 (the architect, the driver of #448): two rabbits 516 fled from the Seraphim, the behaviours' `0x4EF150` reached 78 times and three probes of the pass none, where the old reading would have every flight go through `0x4E25EF`;

The claims it bears: docs/re/ai.md, "The peaceful creatures' behaviours".

## The torches of the garrison of 52,39 by night

**Seen** 2026-11-04 at 52,39 at 23:00: the guard of the type 295 by the lamp post at 3352,2539 (1523) alone of the garrison held a torch, its slot 12 a `0x1600` that it put away at 12:00, the odd 1511 and 1527 holding shields; in the start's village the townsfolk 677 outdoors held theirs.

The claims it bears: docs/re/ai.md, "The peaceful creatures' behaviours".

## Hornets spawned beside the Gladiator

**Seen** 2026-11-11 in the original: hornets spawned by the driver beside the Gladiator, one alone on a free cell, had the flags word `0x200001` at once, idle and fighting; one fighting her as she walked off had its root 90 to 107 over the ground, falling with half the distance as it neared her (`0x44D520` traced); dead, their word was `0x1`.

The claims it bears: docs/re/ai.md, "The flyers".

## The Vampiress's bats swooping at goblins and Fetzers

**Seen** 2026-10-25 in the running original, a bat 595 of hers in the AI's state 4 in its sub-state 7 (docs/re/arts.md, "The Vampiress's"), and 2026-11-23 with the probes of docs/re/ai.md, "Foes among the creatures": her bats 595 sent at goblins and Fetzers, of the flags word `0x1200100` and the mark 128, were in the sub-state 7 or 8 at each blow that reached them, and took the sub-state 7 anew 0.3 to 0.5 s apart while they fought (`0x4D761F`), each in the frame or the tick after her alert had sent them the event `0x100` against one of the goblins that came at her (`0x52FB25`).

The claims it bears: docs/re/ai.md, "The flyers".

## A gargoyle's swoops at the standing Seraphim

**Seen** 2026-11-25 for #3700 under the driver of #448 (the Seraphim of level 4 under the god mode, standing; a gargoyle 02 (61) made hostile 3 cells off by the driver's `spawn` and struck once; probes at `0x4D74F9`, `0x4D7588`, `0x4D761F`, `0x4E24D7`, `0x4E24EF`, `0x4E2B8B`, `0x4E2E11` and `0x4E2E85`, the strikes traced):
on the arena's floor of quest 2002 at 3942,1710, one of level 34 struck her by its melee's chain, and at the fourth decision of its specials, 1.1 to 1.4 s apart, took the bit and the sub-state 7 (its flags word `0x200001`); it struck her by passes at the distances 85 and 12 within 0.3 s, turned in the sub-state 8, came on from 106 and struck at 69, and from then stood on her own point (the distance 0) in the sub-state 7, ordering its flight to her place at every tick (the action 1 and 2 by turns), and struck nothing for the minute sampled, as #3688 saw (docs/re/motions.md, "Who strikes with the slot 79's clip as a stand-in");
one of level 10 on the grass at 3283,2533 struck her at seven passes in 5.3 s, at the distances 100 to 2, with three turns between, and then stood 2 from her point, its flight beyond her ending at each order (the action 0 at the next tick; **hypothesis** as to why, not read), and took the sub-state 7 and struck her at every second tick, 58 strikes in the 17 s logged;
one more of level 34 in the arena stood so 9 from her point, striking every 0.22 s.

The claims it bears: docs/re/ai.md, "The flyers".

## The chapel's novice facing the hero

**Seen** 2026-11-11 under the driver: the novice of the chapel of 50,39 faced the hero at the altar above her, and then the hero on the steps below her.

The claims it bears: docs/re/ai.md, "Range, dialogue and the far ones".

## Townsfolk in danger from a far goblin at the zoom 2

**Confirmed** 2026-10-25 (#227, check 14): the test runs only for a townsperson within the hero's range (`0x4F0AD6`, above); at zoom 2, two townsfolk 7 and 14 cells from a goblin warrior 30 cells from the hero ran 700 from it along the line, no door lying within 1,500, and one in danger from the fight at the hero walked to the merchant's door within 1,500.

The claims it bears: docs/re/ai.md, "Danger and the Daemon".

## The hero's points at the dungeon door 1383 of 58,1

**Seen** 2026-11-26 (#3831) at the dungeon's door 1383 of 58,1, of the type 5700: the hero in the hall took the point (−30, +100) from the door's position, 104 from it, and in the kitchen beyond the door (−74, −120), 141 from it, each on the hero's own side of the leaf (docs/re/fight.md, "Doors in the way").

The claims it bears: docs/re/ai.md, "Houses and doors".

## Children shooed by the standing Seraphim

**seen** 2026-11-23 for #3150 (#3517; the driver of #448, the Seraphim of level 1 standing at 3434,2567, a settlement's cell of the town of 53,40, among its three children 703, 704 and 705; Shift held twice by the driver's `key`, for some 12 and 18 s; probes at the shoo `0x4F2C02` with the child, at its turn `0x4F2CDD` with the vector, at the look's setting `0x547E6B` and clearing `0x548062` of the bit with the hero's `+0x200`, and at the clip player `0x593331` with its caller): 14 shoos, 0.25 to 8 s apart, a child shooed again once its run had ended and it decided again;
- **the turn**: at each shoo the hero is turned at once to the child (`0x44DD90` with the vector from the hero to it, which sets the model's direction, docs/re/drawing.md), with no clip of a turn, and in the first frame after (0.17 s) she stood facing it; two children shooed in one frame, 1013 and then 1012, turned her to each in that order, so where several run off in one tick she faces the last that the creatures' update shoos (**confirmed** by code: each shoo sets the direction anew);
- **the bit**: each shoo set it, and the hero's next look, no hostile within 350, cleared it 0.083 to 0.333 s later (5 to 20 frames at 60 a second): it lasts until the next look (docs/re/motions.md, "The fight stance");
- **the stance**: her standing action took the stance's slot (15, `SERA_FIDLE_1H`, at the blend 0.15) only where it ran between the shoo and that look, after 7 of the 14 shoos, those whose look came two or three ticks later (12 to 20 frames); after the 7 whose look came at the next tick (5 to 7 frames) no clip of hers changed;
- **the defence**: Shift being held, the same run ordered her defence (docs/re/fight.md, "The hero's defence"), her defending clip (54, `SERA_DEFEND_1H`) starting one tick after the stance at the blend 0.25 and the rate of her attack speed, 1.54, and her standing slot 2 some 0.85 s after it, after 6 of the 7 stances (no later play of hers was logged after the seventh);
so the stance plays for a tick under its blend and does not show, and what shows is the hero turned at once to the child and raising her weapon before her for some 0.85 s, her health ring at her feet;
- **the ring**: the hero's health ring shows for about a second after each shoo, also after those that played no clip, its draw setting the ring's timer to 1 s while the bit holds (docs/re/fight.md, "The health rings");

The claims it bears: docs/re/ai.md, "Children and jugglers".

## The jugglers of 30,55 playing

**Seen** 2026-10-25 (#227, check 15): at 30,55 the jugglers 82 and 104 (of `CreateNPC`'s tag `0x42`) rolled the 9 twice in 10 minutes, each time the slot 182; the 104 then held the harp 5110 in its right hand and stayed in the play for 4.8 s.

The claims it bears: docs/re/ai.md, "Children and jugglers".

## A 188 and a 189 by the Vampiress's start

**Seen** 2026-11-19 in the running original (a Vampiress by her start, a 188 and a 189 of level 5 made hostile 6 cells off, the strikes traced): the 188 struck the hero, the 189 struck the 188 at its first strike, killing it, then the hero.

The claims it bears: docs/re/ai.md, "Foes among the creatures".

## Three goblins under the Dark Elf's confusion

**Seen** 2026-11-28 for #3976 under the driver of #448 (the Dark Elf of a new game at 3442,2698 under the god mode, `arts learn 1051 5` and `arts make 1051` on one of three immortal goblin warriors 76 of the level 2 made hostile four cells west; probes of the effects' adder `0x582D50`, of `0x4EF150` for the three and of the strikes; their states polled every 0.22 s):
- the confusion's first pass gave the effect 13 to one goblin and 14 to the two others, of the whole value 1 for 3 s; within 0.27 s the behaviour of `0x40000` ran for both turned ones, their flags went from `0x40001` to `0x40000`, and they took the AI's state 4 against the nearest other goblin, the one against the other turned one, the other against the confused one; the first struck the second 1.2 s after the effect, and a turned one struck again 1.6 s after a later pass made the confused one turned in its turn;
- the confused one stood with the hero for its target, its AI's state going 0.1, 4.0 and back, struck nothing while its effect held and once took a turned goblin for its target; the trap's passes gave the effects anew to the goblins that it found without them, once a second;
- a turned goblin whose effect ended stood hostile with the flags 0, fought on against its target and struck it twice more, and had its bit 0 again some 5 s later.

The claims it bears: docs/re/ai.md, "Foes among the creatures".

## Two Fetzers struck by the Vampiress's bats

Not seen: on 2026-11-23 two Fetzers 202 of level 3, made hostile 16 and 21 cells from the Vampiress and struck by her bats, were of the mark `0x217` in the AI's state 4 at each of their 12 blows (`0x535C5A` never reached): both had taken their target, and with it their phase, before the first blow came.

The claims it bears: docs/re/ai.md, "Foes among the creatures".

## Bats of the Vampiress's 1036 felled among goblins

**Seen** 2026-11-23 in the running original (the driver of #448, the Vampiress of level 1 in her night form at 3274,2530 under the god mode, her bats 595 of 1036 among goblins 76 of the levels 1 to 8; probes at `0x535CF8`, `0x535D20`, `0x535D30`, `0x535DA6` and at the event `0x100`'s write of the target, `0x52FB25`): at each of 90 blows on goblins, Fetzers and bats, `p` was `⌊100·d/(h + d)⌋` with `h` the health left after the blow (`d` 11 and `h` 26 gave 29, 16 and 37 gave 30, 33 and 20 gave 62); each of the 15 blows on a bat that reached the probe found it aloft in its sub-state 7 or 8, 6 of them of no damage, and three felled it (rolls of 18 below 30, 18 below 20 and 11 below 62).
Felled, the bat stood in the AI's state 0 and the standing sub-state `0x65` with its `+0x200` at `0x40000`, and lay on the ground head down with its wings raised in the next frame.
In the same frame its master's alert (`0x4E0010`, from a goblin coming at the hero, docs/re/ai.md, "Followers") sent it the event `0x100` against that goblin, which tests no hold, and at the next tick it swooped again (`0x4D761F`), the hold still set, aloft within half a second; so the fall holds a bat of hers only while no foe comes at her.

The claims it bears: docs/re/ai.md, "Foes among the creatures".

## Goblins struck by the Vampiress and her hired goblin

**Seen** 2026-11-22 in the running original (the driver of #448, the Vampiress at 3250,2511 under the god mode, a goblin warrior 76 made peaceful and hired by the driver's `hire`, then goblins 76 made hostile beside her; probes of the flag at `0x53598D`, of `0x535A72`, of the state's write at `0x535C45` and of the target's at `0x535CD7`): the flag held 1 at every strike; a dormant hostile goblin struck by the hero took the AI's state 4 against her, and struck by her follower 0.6 s later, between two strikes of its own, took the state 4 against the follower and fought it from then on, the hero standing by; another, fighting the follower, took it again for its target at a strike that came while it walked, the strikes that came while its own strike played turning nothing; and the follower, struck while it struck, kept its target.

The claims it bears: docs/re/ai.md, "Foes among the creatures".

## The Seraphim's horse sent off at her blows

**Seen** 2026-11-23 for #3591 (#3601; the driver of #448, the Seraphim of level 8 at 3284,2524, off her horse 551 by Shift and a click on it, the horse a cell from her, an immortal goblin warrior 76 striking her, the god mode off for the blows; probes at `0x5359CF`, at `0x535A0D` with her `+0x570` and at `0x539F60` with its creature, its argument and its caller):
- at each blow her tail ran, her `+0x570` named her horse, and `0x539F60(0)` was called on the horse from `0x535DE8`;
- the horse was also sent off so at every tick before and between the blows, by its standing action (`0x545921`, in `0x544890`, while the hero's nearest hostile stood within 300 of her: the followers' danger, docs/re/ai.md, "Followers"), 22 calls in 2 s, with the god mode on too;
- yet it never moved: for more than 10 s it stood on its cell, read between the ticks in the AI's state 4.3 and the action 1 of the sub-state 0.

The claims it bears: docs/re/ai.md, "Foes among the creatures".

## The Gladiator's horses and goblins sent off

**Seen** again 2026-11-24 for #3591 (the driver of #448, the Gladiator of level 1 at 3250,2519 off his horse 551 by Shift and a click on it, an immortal goblin warrior 76 made hostile 6 cells off; probes at `0x4E4C6D`, `0x545921`, `0x539F60` and `0x535DE8`, at `0x54E6D0` with its caller and at `0x52F035`, and the horse's calls of `0x4F4770`):
- through 20 s and more its standing action ordered the horse off at every tick, at each blow `0x535DE8` too, and at the next tick the melee state stopped it at `0x4E4C6D`, read there in the AI's state 4.3 and the action 1.0; its moving action was never called, and it stood on its cell;
- while the Gladiator stood idle a cell from it, his look also stopped it about every third tick, after its own update, so that the next tick's order came with no melee stop before it: the hero's look (`0x547070`, `0x5478E0`–`0x547B13`) sends a creature that is not hostile to her, has no script's order queued and lies within 90 of her, she in the AI's state 0, where its action and its AI's state are both other than 0, the event 4 of a point within ±200 of it that a step and a search reach (up to ten tries), and the event's mode `+0x14` 0 makes its handler stop the creature (`0x52F02B`–`0x52F035`, `0x54E6D0(1, 0)`);
- one order alone, with no hostile about, given to a second horse 552 that he had ridden and left 3 cells off (`0x539F60(0)` called by a scratch copy of the agent, as the tail calls it): the melee state stopped it at its next tick, its moving action never ran, and it stood;
- the same order to a horse 553 that no hero owned and to a goblin warrior 76 made peaceful (the side 3), neither with a target: each was stopped so at its next tick and stood;
- the same order to a hostile goblin warrior 76 striking the Gladiator, its target: it ran at its next tick, its moving action at every tick, 5 cells off in 0.9 s, where its walk stopped it (`0x54E6D0` from `0x5964B0`: a step into a cell that its test of a step refuses, docs/re/movement.md, "The walk's step into a closed cell"), and it came back and struck.
- Not staged: a horse that no hero owns struck in play; a strike sent at the horse 553 by the scratch agent, as `0x4EA3F0` sends one, from a hostile goblin left its health and its states as they were (not read why), and the hero's click never attacks a peaceful creature (docs/re/cursor.md).

The claims it bears: docs/re/ai.md, "Foes among the creatures".

## A garrison's guards and the start's boss running off at their blows

**Seen** 2026-11-24 for #3591 and #3648 (the driver of #448, the Seraphim of `start-seraphim` under the god mode; probes at `0x535DE8` with the struck creature and its attacker's id, at `0x539F60`, `0x4E4C6D`, `0x5964A5` and `0x52F035`, the strikes traced, the creatures' lines of the driver's `creatures` read every 0.1 to 0.15 s): the run off of a creature neither hostile to the hero nor her follower that fights a living target.
- **The guards of a garrison.** The Seraphim stood at 3365,2530 by the garrison of 52,39, whose guards (the types 257, 279, 286, 288 and 295, of the guards' mode `0x4000`, peaceful on the side 7) took an immortal goblin warrior 76 of level 1, made hostile at 3382,2531 among them, for their foe by their behaviour; the goblin struck back at the guards that struck it.
  At every one of its 183 blows on a guard in some 8 minutes, a hit or a miss (121 of no damage), the struck guard's tail ordered it off (`0x535DE8`, then `0x539F60(0)`), whatever it did, its own strike in play included, which the moving action took over at the next tick.
- **The run.** At its next tick the guard took the moving action in the AI's state 4.3, its target still the goblin, and ran from the goblin along the line, 12 to 14 cells (about 700) in some 2.5 s, at the run: its record's run speed 180, so `180 · 1.25 · 1.30`, 292 a second ("The speed" of docs/re/movement.md), against a walk of 70; the melee state stopped none of them (`0x4E4C6D` never reached).
- **The return.** At the run's end (the action 2) the melee state took its fight up at once, the AI's states 4.0, 4.1 and 4.2 within 0.3 s, and the guard ran back to the goblin, at the run too, and struck again some 2 s later: each blow took a guard out of the fight for 4 to 6 s.
  A guard struck again before it was back ran off again from where it was, and the goblin, turning on whichever guard struck it last, drew the fight about the town, some 40 cells from end to end.
  The guard 34, whose first run ended as the goblin went after another guard, stood where it ended for the rest of the run, some 8 minutes, dormant or in its behaviour's state 2, its target named still (**hypothesis**: the melee state leaving a foe that had gone beyond its reach, and its guards' behaviour attacking within 500 alone).
- **Its end at a closed cell.** Where its course met a closed cell, a forest's edge or a building's mass, the walk's stop ended the run early (`0x5964A5`, docs/re/movement.md, "The walk's step into a closed cell"): 44 of the 82 stops of the creatures there came within 2.4 s of a flight's order, about a quarter of the 183 runs, after 0 to 11 cells; the guard stood in the AI's state 0, its next look woke it, and its guards' behaviour sent it at the goblin again within 0.3 s.
- **The start's boss 689.** After `load start-seraphim`, at 1419,3551 by the hero at 1425,3547, three bears 536 and 537 fought it: each of their blows ordered its flight from its target, the bear 472, 343 orders in 95 s; it ran east to the forest's edge at 1432,3551, whose cells are closed, stood there in the AI's state 4.3 and the moving action's order, struck and ordered off again, and struck none of the bears in that time.

The claims it bears: docs/re/ai.md, "Foes among the creatures".

## The start's boss and bears in their fight

Seen in the original after `load start-seraphim`, the hero at 1425,3547 (#630): the start's boss 689, a guard (`CreateNPC`'s mode `0x4000`) peaceful on the side 7, at level 13 and 733 health, in the AI's state 4 against a bear 538, which struck it in its behaviour's state 2; the other bears there, of the mode `0x4000` and hostile on the side 14, struck the hero in the AI's states 2 and 4.

The claims it bears: docs/re/ai.md, "Foes among the creatures".

## The type 56 standing off the held hero

**Seen** 2026-12-04 for the type 56 (docs/re/ai.md, "The other marks", the mark 9): after each strike of its dash, whose knock-back holds the hero 3 s, it stood in the AI's state 0.0 and the action 0.1 from the next tick for 3.2 to 3.4 s, took the AI's state 4 again some 0.4 s after the hold had ended, and struck 3.9 to 4.1 s after the dash's strike.

The claims it bears: docs/re/ai.md, "A held creature".

## The held Vampiress's blows of no damage

**Seen** (two goblin warriors 76 of level 4 made hostile beside her with the type 56, the god mode off): the dash's blow took her from 129 to 63; in the hold the goblins' blows and the bleed's ticks struck her six times, each reaching `0x56E399` with its damage of 3 to 9, and her health stayed at 63 and 64; 1.0 and 1.3 s after the hold a tick took 4 and the 56's blow knocked her down from 60 to 6, her health less a ninth, and 3 cells back, and that fall's hold spared her again.

The claims it bears: docs/re/ai.md, "A held creature".

## A whirlwind's three knocks and a clicked walk

**Seen** for a whirlwind (a mummy 44 of level 6 made hostile 5 cells west of her): three knocks of 80 over 0.97 s, each with its 816; a walk clicked 0.46 s after the first was taken and dropped by the third's stop, and she stood two cells further on where the slides left her until her standing action played its slot 1, 3.01 s after the third knock, and walked no more.

The claims it bears: docs/re/ai.md, "A held creature".

## A whirlwind's bolts knocking the Vampiress back

**Seen** 2026-12-04 in the running original (the driver of #448; the save `all-arts-vampiress` at 4133,2657 at 12:00, a mummy 44 of level 6 made hostile 5 cells west by the driver's `spawn`, which came at her and cast its whirlwind at point blank; traces of the knock's taker `0x531AF7`, the 816's make `0x531BBB`, the damage's zero `0x56E399`, the hold's end `0x539538`, the effects' adder `0x582D50`, the moving action's order `0x4F5158` and the strikes; her state read every 0.04 s):
- the god mode off, her health 32 of 129 after the mummy's blows: the whirlwind's eight bolts met her in one frame, and for each, in that order, the knock of 80, the 816, the zero of its blow's damage 8, and its strike's end with no damage; her health stayed 32, no bolt added the poison, and the hold ended 3.03 s later; a blow of the mummy's melee 2.9 s into the hold came to nothing too, and its next, after the end, took her from 33 to 3;
The driver's god mode sets the `lord` cheat and spares every blow by its own probe, so that the hold's zero is not reached under it.
- the god mode on: the same eight in one frame, each knock before its strike and two of the eight strikes adding the poison 30 (the value 1.14 for 6.03 s); she slid about 80 units in all, from 4133,2657 to 4133,2655, and took no step after; a walk clicked 1.05 s after the knocks was taken (her moving action begun) and she stood until the hold ended, 3.07 s after the knocks, her walk's order made in the frame of the end (`0x4F5158`), and then ran to the clicked cell.

The claims it bears: docs/re/ai.md, "A held creature".

## The Vampiress held by a type 56's dash: eighteen runs

**Seen** in the running original (the driver of #448; the save `all-arts-vampiress`, a Vampiress of level 1 with every art at 1, at 4133,2657 at 12:00 under the god mode but for the potion's and the damage's runs; a type 56 of level 10 made hostile 8 cells west by the driver's `spawn`, dashing at her, or the mummy above; traces of `0x531AF7`, `0x594D22`, `0x593320`, `0x593770`, `0x5930B0`, `0x54E6D0`, `0x4F479E`, `0x5448CA`, `0x531BBB`, `0x56E399` and the strikes; her state and the creature's line read about every 0.1 s, frames about every 0.04 s; 18 runs, the orders 0.4 s after the knock: a walk by the driver's `go`, an attack by a click on the 56, the kick by `arts make 1076`, the potion by the key Space, her health set to 60 of 129 by the driver's `heal --to 60` just before it, and in six runs walks clicked to and fro until the knock came).

The claims it bears: docs/re/ai.md, "A held creature".

## A goblin's updates after its hold, its stun and its kick

**Seen** 2026-12-05 (the driver of #448, `--mute`; the save `all-arts-gladiator` at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile and held by the driver's `hold`; a second Frida session logging at the entry and the return of each of the goblin's updates `0x5375C0` its AI's and action's states and sub-states, its place, `+0x200`, its count and its gait, its reach of `0x539538`, and its place and states every 4 ms; times from the performance counter):
- let go by `hold … off` from 303, 151 and 455: the update 13 to 83 ms after the let-go fired the timer and left it in the AI's state 4.0, its action 0.1; the next, 0.10 to 0.12 s on, in 4.1 with its gait rolled (the run 2, or the walk 1 once); the one after in 4.2 with the moving action 1.1; its first step came in the frame after that, 0.23 to 0.31 s after the let-go, and from 151 it struck at the third update after the end (the AI's state 0.0, the action 3.1);
- the Gladiator's jump 1003 on it, immortal (`spawn --immortal`), the hero landing beside it: at its stun's end the same three updates, the third in 4.2 with the moving action 1.1 and `+0x200` bit `0x800`, a step back; its first step 0.237 s after the end;
- his kick 1060 on it, immortal: it slid some 1,000 units, and with the hero put 3 cells off where it lay by the driver's `cell`, 430 from it at the end, the same three updates and its first step 0.221 s after the end; a goblin that lay some 1,110 off the hero took no target at the end (beyond the 800 it attacks from, docs/re/ai.md, "Dormant and awake"), and the walk it had taken during its hold (the moving action 1.0) stepped in the update of the end.

The claims it bears: docs/re/ai.md, "A held creature".

## The backbreaker's goblin lying in the frames

The frames of #4075 show the goblin so, thrown at the level 1 by the art's level 1, lying from its fall 2.0 s after the order to past 4.0 s, and back at the hero 6.0 s after it.

The claims it bears: docs/re/ai.md, "A held creature".

## The backbreaker's goblin: its clips, its fall and its rising

**Seen** 2026-12-04 in the running original (the driver of #448; the save `all-arts-gladiator`, a Gladiator of level 1 with every art at 1, at 4133,2657 at 12:00 under the god mode, a goblin warrior 76 of level 1 spawned hostile at −2,+2 and striking at him, `arts make 1010` on it; the goblin's clip players `0x593320` and `0x5930B0`, the stop `0x54E6D0`, the timer's firing `0x539538`, the maker `0x5FBA40` and the creatures' update `0x5375C0` probed; frames every 0.2 s from 1.0 to 6.0 s; times from the order):
- the take-up came 0.134 s after the order: the goblin's slot 2 started with the loops `FLT_MAX`, the stop `(1, 0)` cut its strike, and its slot 175 started at the loops 1 and the rate 1, its `+0x200` holding the bit `0x40000` from then;
- the let-go came 0.984 s after the order: its slot 173 at 1 and 1, a bleed 772 at the strike, and the hero stopped; it flew from 0.99 to about 1.79 s, landing 88 units off its first place, and its timer (`+0x208`) stood at 0.77 to 0.87 through the flight and ran on with the world's time after it;
- it lay in the dying clip's last pose until its timer fired at 4.93, 5.855 s after the order (5.72 s after the take-up, 4.87 s after the let-go); in that tick its slot 2 started again with the loops `FLT_MAX` and no blend, and the frames show it lying at 5.8 s and standing at 6.0 s, so that it is up within one tick; its attack's slot 79 started 0.22 s later at the blend 0.25 and the rate 1.4;
- from 0 to 7 s after the order no object was made but the bleed 772 at the let-go, a blood puddle 903 at 1.44 s and a parade 773 at a blow of no damage at 6.72 s: the art makes no stun's sight;
- the ring that the frames show by its feet as it lies is its health ring (docs/re/fight.md, "The health rings"), the frame's two red circles and the fill's yellow arc of about a quarter, its health 14 of 52, laid flat at its root bone, which the dying pose leaves at its feet; it shows for the 7 s that the hero's strike at the let-go set, and is no stun's.

The claims it bears: docs/re/ai.md, "A held creature".

## Goblins held by the Gladiator's backbreaker, jump and bare-handed Attacke

**Seen** 2026-11-24 for #3622 (the driver of #448, the Gladiator of level 1 at 3250,2511 under the god mode, immortal goblin warriors 76 of level 1 made hostile by the driver's `spawn`; probes at `0x535A72`, `0x535B5C`, `0x535B6E`, `0x535D94`, `0x535C45`, `0x535CD7`, `0x539538`, `0x5017C9`, `0x500978` and `0x50277C`, the stop `0x54E6D0` and the strikes traced, the goblins' lines of the driver's `creatures` read about every 20 ms):
- the backbreaker 1010, at the art's levels 1 and 2 (the roll keeping its target held, `100·L/M` of 100 and 200), on a goblin that had come at him and struck: the take-up stopped it (`0x54E6D0(1, 0)`, from its strike's action 3.1 to the AI's state 0.0 and the action 0.1); 0.88 s later the let-go's strike reached the tail with the goblin's `+0x14` at `0x4108008`, in flight, and its hold set, and left at `0x535B4F`; two plain strikes of the hero 2.3 and 3.2 s after the let-go, the goblin landed (`+0x14` `0x24008008`), left at `0x535B5C`; it stood in the state 0.0 and the action 0.1 throughout, its hold ended 5.5 s after the take-up (4.6 s after the let-go) in both runs, and in that tick it took the AI's state 4, walked back and struck the hero 1.3 and 1.7 s later;
- the jump 1003 at the art's level 2 on the farther of two goblins coming at him: the first strike reached the tail before the stun, its target in the AI's state 4 and the action 1, and took the hero for its target there (`0x535CD7`); then the stun stopped it, and the other goblin; a plain strike of the hero at the stunned target 2.2 s later left at `0x535B5C`; both stood in the state 0.0 and the action 0.1 until their holds ended 3.9 s after the stun, in one tick, and struck the hero 1.0 and 1.2 s after;
- the bare-handed `Attacke` 1059 (his sword put aside by the driver's `wear 4054 --slot 13`) on a goblin coming at him: the hold came at the art's start (`0x50277C`) without a stop, and the goblin, held, struck him twice in the next 2.4 s (its action 3); the hero then walked past it by a click to a cell 3 beyond it, and the goblin took the AI's state 4 in its sub-state 2 and the moving action in its sub-state 0 at once but stood on its cell for 1.1 s, until its hold ended (`0x539538`), then took the moving action's sub-state 1, walked a cell and struck.

The claims it bears: docs/re/ai.md, "A held creature".

## A goblin held by the original's driver

The original's driver's `hold` does both (#4116): **seen** 2026-12-04, a goblin warrior that struck the Mage held for 10 s stood in the AI's state 0.0 and the action 0.1 for those seconds and struck again as they ended; held again for 60 s and let go 2 s later, it struck within 0.5 s.

The claims it bears: docs/re/ai.md, "A held creature".

## Goblins held by their fields from a second Frida session

**Seen** (the driver of #448, the Gladiator of level 1 at 3250,2511 under the god mode, goblin warriors 76 of level 1 made hostile by the driver's `spawn` 6 or 16 cells east of him, a second Frida session writing a goblin's `+0x200` and `+0x208` as it stood idle or walked, the hero then put 2 cells from it by the driver's `cell`, its line read by the driver's `creatures` every 0.2 to 0.5 s):
- held for 40 s (its period 5 s, its count set to −35) as it stood idle, a goblin stood in the AI's state 0.0 and the action 0.1 for 10 s with the hero 2 cells off; struck by him from 52 to 9 and to 0, it played no hit clip, did not turn, and died (the AI's state 9, the action 6);
- held for 60 s (the count −55), an immortal goblin stood so until the hero's kick 1060 (the driver's `arts make`) knocked it back: it slid 10 cells in some 1.1 s and stood until some 3 s after the knock, when it took the AI's state 4, walked back and struck him, the knock-back's 3 s having taken the place of what was left of the 60 (docs/re/ai.md, "The holds that stop");
- the goblin held in its walk above, let go 2.8 s into a hold of 60 s, had taken the AI's state 4 at the next reading 0.04 s later, stepped a cell and struck the hero 0.5 s after;
- given the effect 27 for 60 s by the driver's `effect` as it was made 6 cells from the hero, a goblin stood in the AI's state 0.0 and the action 0.0 for 6.4 s, until its own timer fired, then came at him and struck.

The claims it bears: docs/re/ai.md, "A held creature".

## A goblin under the effect 58

**Seen** 2026-12-03: a goblin given it for 60 s as it was made 6 cells from the hero stood on its cell in the AI's state 4.2 and the action 1.1 for 12 s, frozen in its stride; the hero came to it and struck it from 52 to 9, and it played its hit clip (the slot 175 at the rate 3, `0x593770` traced), struck him back from its cell, and stood in its walk again as he stepped off.

The claims it bears: docs/re/ai.md, "A held creature".

## The ticks before a fight acts: the runs' setup

Read and **seen** 2026-12-05 for #4300 (the driver of #448, `--mute`, under the god mode; a second Frida session logging each way into a fight as it came, with the creature whose update `0x5375C0` ran it and the tick, counted at the hero's update, and the AI's and action's states at the entry and at the return of each later update of the creature so entered; times from the performance counter):
- the guards: the Gladiator of the save `all-arts-gladiator` at 3365,2530 by the garrison of 52,39 and a goblin warrior 76 of level 1 spawned hostile and immortal at 3380,2531; the archers' decisions counted again for #4306;
- the decision's stop: the code read 2026-12-05 for #4306;
- the turned creature: the save `all-arts-dark-elf`, the hero at 4133,2657, three goblin warriors 76 of level 1 spawned hostile and immortal at −4,+4 and her confusion 1051 made on one;
- the alarm: the groups 5510 and 6191 of a fill about 3140,2744 and 3076,2703, the Dark Elf put some 10 cells off each by the driver's `cell`;
- the struck creature: the idle goblin's flags' bit 0 cleared by a probe, so that the look gave it the idle action and did not wake it;
- the archer's take-up: the thieves 304 that the driver's `spawn` made held no bow.

The claims it bears: docs/re/ai.md, "The ticks before a fight acts".

## Quest 58's undead of the guards' mode about the Seraphim

**Seen** 2026-11-22 in the running original (the driver of #448: the Seraphim's new game, `god on`, `script Init58`, then the hero set down in the area from sectors away, twice, at 3360,2848 and at 3385,2862; distances in the world's units, a cell 53.67 of them):

- The word: `creatures` gave every hostile creature of the fills of the sectors 52,44, 53,44 and 52,45 the flags word `0x4001`, 18 at the second coming: the undead of the types 32, 34 and 80, four of each, on the side 5, and with them five of the type 313 on the side 14 and one of the type 567 on the side 2, which the reading had not named.
  The one hostile creature of the fill of 53,45, a 567, had the word `0x1`.
- The stand on guard: the hero standing at 3379,2844 for 80 s, `creatures` asked every 2 s.
  The nine of the word that lay within 1,500 of her, 914 to 1,253 off as she came, all walked their steps (the action 1), and six of them were met standing in the AI's state 2, in 61 of the nine's 351 answers and one of them in 24 of its 39, for 4 s to 26 s at a time.
  The nine farther off than 1,500, at 1,646 to 2,545, stayed in the state 0 on their cells throughout and never walked.
  A trace of `0x4EF150` (`thiscall`, the creature in `ecx`, its argument the flag) showed its runs of the flag `0x4000` for every one of them, 1,647 in the 80 s, one every 0.1 s for a creature standing in the state 2, and none for the two hostile creatures of the word `0x1` that the trace of the idle action (`0x54EA30`) named beside them.
  So the stand is no rare thing: where the reading reckons one step in eight to leave a creature so, a creature within 1,500 stood on guard a sixth of the time (**estimate**, of one place and 80 s).
- The attack from within 500: the hero set down 751, 648, 578 and 529 from a magic skeleton 80 that stood in the state 2, six seconds at each, was not attacked, the skeleton keeping the state 2; set down 459 from it, she was its target and it had the AI's state 4 at the first answer.
  Another, of the type 34, did not attack from 751 in five seconds nor from 644 while it stood in the state 2; it left the state for a walk, the state 0, and attacked from 646 a third of a second later, as a hostile creature of no behaviour does within 800.
- The torch: at `time 23:00`, a probe at `0x4EFAE0`, where the behaviour is about to make the item `0x1600`, was reached once each, within 25 s, for two of the undead near the hero, a 34 and an 80, both of odd ids, and for none of an even id; a frame shows the 34 with a burning torch in its hand and the ground lit about it.
- Not seen: a creature of a side that the undead are hostile to, made within 500 of one that stands on guard; the waking in mid-strike; the loss of bit 0 before a dead hero; the doing's icon under Alt.

The claims it bears: docs/re/ai.md, "The guards' mode on a hostile creature".

## The Vampiress's wolf of 1027 following her

**Seen** 2026-10-25 in the running original (the driver of #448, the Vampiress of a new game by day, `arts learn 1027` and the right button on the ground 3 cells off): her wolf (588, of level 2, peaceful to her) stood 4 cells from her; it went at a goblin that came near and struck it (its action 3); as she ran 5 cells off it took the AI's state 2 and the moving action, ran after her and stopped 3 cells from her, within the band of 150 to 240.

The claims it bears: docs/re/ai.md, "Followers".

## The Vampiress's wolf's flags, side and master

**Seen** 2026-10-26 (#1013, the driver's `creatures`): the Vampiress's wolf of the flags word `0x101`, the side 3 and her id for its master.

The claims it bears: docs/re/ai.md, "Followers".

## The Vampiress's novice healing her

**Seen** 2026-11-19 (#2895) in the running original: the Vampiress's novice (the type 679) of her start, hired by the driver's `hire` and put beside her outside, cast at once as the hero was set to 40 of 129 (the AI's state 6, the action 4), and each cast lifted the hero by 60 or 61; set to 40 again after each heal, the hero was healed again every 1.6 to 1.8 s (96 to 109 frames), the length of the cast; standing two or three cells away indoors, in her band, she never cast.

The claims it bears: docs/re/ai.md, "Followers".

## Sharifa unharmed by the hero's strikes

**Seen** 2026-11-21 in the original: Sharifa spawned hostile at the level 2 at 50,39 kept her health of 166 under ten of the hero's strikes at a hit chance of 0.54, five of a hired wolf's and the 30 of the driver's `kill`, whose damage numbers floated over her.

The claims it bears: docs/re/ai.md, "The scripts' hired followers".

## The Dark Elf's first quest's master hired

**The Dark Elf's master** (seen 2026-12-05 for #4242 under the driver of #448, the arena at 4133,2657, the Dark Elf's all-arts save, a goblin warrior 76 of level 1 spawned hostile at −2,+2):
- Her first quest's master (`res:17459`, of the type 134) is made by that quest's start, `QIS_OnEnter1`, with its dialogue.
  The quest 10's start hires him (`SetNPCState` of `res:17459` with the tag `0x4B`, above), once her first quest's dialogue has been taken.
- The save held him unhired, his flags word `0x2000` and no master, his dialogue standing.
- Hired, a master of `0x100` fights her foes, as docs/re/ai.md, "Followers" tells of the fighting follower and as the Wood Elf's follower 319 does (**seen**: the master hired, going at the goblin).
- A peaceful creature that follows no one leaves a hostile creature that is not the heroes' alone (docs/re/ai.md, "Foes among the creatures"; **confirmed** for this master by the frames).
- The hire keeps the bits `0xEFF62000` of the word before it and adds `0x100`, so that this master keeps `0x2000` hired (**probed** for #4268: his word `0x2100` once hired, above).

The claims it bears: docs/re/ai.md, "The scripts' hired followers".

## A potion pressed on a wounded novice's entry

**Seen** 2026-11-19 in the running original (#2904; a Vampiress's novice 695 hired at her start and set to 10 of 48, the hero to 50 of 129, a small healing potion 5171 taken from the grid onto the cursor and pressed on the novice's entry, `0x54AA80` traced): the call took the novice and the potion, the novice's health went to 48 of 48, the hero's did not move but by her regeneration, and the cursor was empty.

The claims it bears: docs/re/ai.md, "A hireling's hands".

## A sword pressed on a hireling's entry

**Seen** 2026-11-02 in the original (the driver of #448, `spawn 322`, `hire`, a traced `sdk_EQUIP` and event): the sword 1711 held over the hireling 322's entry went into its slot 13 with the event (8, 16, its id, 100), its empty hands; a press with the cursor empty took the sword back onto it.

The claims it bears: docs/re/ai.md, "A hireling's hands".

## A hireling's own crossbow

**Seen** 2026-12-21 for #5557 in the running original (the driver of #448): a new game of the Seraphim on bronze under the god mode, beside the garrison of 52,39; a probe at `0x54B363` (the hire's walk of the items, the item and the slot), and `0x556A30`, `0x555E00` and `0x5563D0` traced with their arguments and answers, and the AI's dying state.
- The driver's `hire 30` (an archer of the type 288) walked one item, the heavy crossbow 31 of the type 1731 (the kind 12) in the slot 12; the archer kept it in its left hand, and its damage went from 43.1–48.1 to 42.6–47.6 as the hire set its level from 4 to 3.
- A press on its entry with the cursor empty took off the slots 13 (empty) and 12, each answering 0, and the cursor held nothing; in the same frame the archer's update ran the put-back on itself, whose `sdk_EQUIP` put the crossbow 31 back into the slot 12.
- The sword 1711, made by the driver's `item` and taken onto the cursor, pressed on its entry went into the slot 13 (`sdk_EQUIP` answering 0), then the slot 12 came off answering 0, the cursor empty after; the archer held the sword and no longer the crossbow, and its damage became 28–41.
- Brought to 1 health and struck dead by two goblins, the archer took its dying state; 14 frames later the hero's put-back took the sword off the slot 13 (answering it) and put nothing back on; the sword lay on the ground at the hero's cell, two cells from the body.
- The second archer, 32, was hired (its crossbow 33 walked), the game saved and loaded; the save's log listed the crossbow 31 at the place 0,0,0 and the archer 32's record 9 bytes longer than its fellows' of 1,225; the load ran no hire's walk, and a press on the archer 32's entry took its crossbow off answering 0 and put it back in the same frame, as before the save.

The claims it bears: docs/re/ai.md, "A hireling's own items", "A hireling's hands".

## A black magician 264's summon

Seen 2026-11-03 in the running original (#1869): a black magician 264 of level 30 and the side 14, made by the driver beside the Seraphim, summoned a 567 of level 30, hostile, of the side 14 and the flags `0x1`, with no master, which fought her; it summoned no other in 40 s while that one lived.

The claims it bears: docs/re/ai.md, "The creatures' spells".

## A giant spider's and a crab queen's spits at the Seraphim

**Seen** 2026-11-25 under the driver of #448 (the Seraphim of level 1 under the god mode at 3283,2533; a giant spider of level 5 and a crab queen of level 5 made hostile 3 cells east by the driver's `spawn`, each struck once to wake it; probes at `0x4D5BB6`, `0x4D5BC8`, `0x4D5C23`, `0x4D5CC7`, `0x4D5CDA`, `0x4E3464`, `0x4E57DC`, `0x4E58EF`, `0x4E5917` and `0x4E1435`, the strikes traced; the hero put by the driver's `cell` 6 to 8 cells west of the creature again and again):
the giant spider decided 59 times, 1.5 to 2.5 s apart with its chained strikes between: 22 by the roll of 2, 1 by the band (the hero 8 cells off) and 36 hand to hand, the hero standing within its reach of 260 (its size 420, docs/re/fight.md, "Melee: the AI's state 4");
its first sub-state 9 made three young of the type 75 at the level 3 (its 5 over 2, plus 1), whose nearest shot the hero and whose two others, the second and third of her hostiles, took the places' sub-state 5 and struck at her hand to hand, landing nothing (docs/re/fight.md, "Melee: the AI's state 4": the type 75's first hit sends no event); its own decisions of the roll of 2 were turned into the sub-state 5 while the young stood nearer the hero (17, of which 2 probed at `0x4E1435`), and after the young's death each took the sub-state 9 and spat 0.88 to 0.92 s after the decision;
the crab queen decided 23 times, 1.0 to 1.5 s apart: beside the hero, 2 cells off and within its reach of 135, 7 times hand to hand; with the hero 7 cells off, 8 times by the roll of 2, 6 by the band and twice hand to hand, each of the 14 spits 0.55 to 0.67 s after its decision, and 8 of them on the cages' odd roll.

The claims it bears: docs/re/ai.md, "The creatures' spells".

## A medium spider's shots at the Seraphim

**Seen** 2026-11-25 (the driver of #448; the Seraphim of level 1 at 3333,2559, a spider of level 1 made hostile two cells off by the driver's `spawn`, its group 0; probes at `0x4D5BC8`, `0x4E3464`, `0x593392`, `0x4EA2A5`, `0x4EA341` and `0x4E726C`, the strikes traced): over 69 s each of its 43 decisions took the sub-state 9 and shot at her, each bolt striking her within 2 ms of its shot; 10 hit for 3 to 5 (41 in all) and 33 dealt nothing, her health staying between 101 and 119 as she regenerated.
It asked the slot 79 at each shot and the getter gave nothing, its standing clip (`MESP_IDLE_BH`, the slot 1) playing on; its shots came in runs 0.30 to 0.35 s apart, with pauses of 0.8 to 11 s; no step of a strike's hit ran.
A spider of level 28 of the fill of the sector 62,26, its group 0, did the same at her under the god mode (42 decisions, each a shot), while the three spiders of the type 99 (`TYPE_NPC_SPIDER_M`, whose model `m_spider_01` has its attack 79) of the same fill struck her hand to hand through the step, each first hit sending its event (`0x4EA3BC`).
Made among the townsfolk at 3250,2620, a spider shot a townsman 11 cells off and a crow on its own cell before it took the hero.

The claims it bears: docs/re/ai.md, "The creatures' spells".

## A medium spider's shots in pairs

**Seen** (the driver of #448, the Seraphim of level 4 under the god mode at 3283,2533, a spider of level 1 made hostile two cells off and struck once; probes at `0x4D5BC8`, `0x4E3464`, `0x4E55FD` with `+0x22D`, `+0x241` and `+0x214`, at `0x4E5712` with the share left, at `0x4E5723` and at the melee's switch `0x4E06C6` with its sub-state and action): over 64 shots in about 86 s no blend and no queued clip held the action, and the shots came in pairs.
The first of a pair found the share 0 at its own tick and ended there, and the next shot came three ticks after it, 0.30 to 0.35 s; that one found 0.08 to 0.15, its standing clip playing again by then (**hypothesis** as to which call started it), and the shares at its ticks stepped round the loop (0.68, 0.22, 0.76, 0.37, 0.91, 0.45, 0.05, 0.66, 0.20, 0.74, 0.28, 0.82, 0.42, 0.03) until one fell below 0.05, so that the shot after it came 0.85 to 10.5 s later, 2.4 s on average.

The claims it bears: docs/re/ai.md, "The creatures' spells".

## The hero under the driver's effect 15

**Seen** 2026-11-02: under the driver's effect 15 the hero stood still, a walk asked while held, and one asked as the effect began, leaving it where it stood.

The claims it bears: docs/re/ai.md, "The creatures' spells".

## A mummy's whirlwinds sliding a Vampiress

**Seen** 2026-11-19 in the running original (a Vampiress of level 1, a hostile mummy 44 of level 6 made 4 cells off, its spell's level 2; the event's taker `0x531AF7` probed and the hero's cell read every 0.1 s): each strike of its whirlwinds that met her gave her the event with the value 80 (`60 + 10·L`), and she slid away from them, about 8 cells over two whirlwinds, her AI and action states 0 meanwhile.
Its bolts struck her again about 1 s later as they flew on, so that a whirlwind slid her 3 to 4 cells.

The claims it bears: docs/re/ai.md, "The creatures' spells".

## A mummy's whirlwind sliding a Wood Elf

**Seen** 2026-11-21: as a mummy 44 of level 6 struck a Wood Elf of level 1 on the road at 50,39, a probe of the slide (`0x594DA7`) read the mummy as the sender at `+0x259` and her place moving away from its place.

The claims it bears: docs/re/ai.md, "The creatures' spells".

## A magic skeleton's and a mummy's casts by the Seraphim's start

**Seen** in the running original by the Seraphim's start: a magic skeleton (48) of level 10 cast its fireball every 8 to 25 s, some 16 s on average, from beside her; a mummy (44) of level 10 there, the hero put 20 cells from it every 5 s, came on and cast nothing; a fireball struck her for 79 and a whirlwind's bolt for 12 (**hypothesis** that the event of the objects' hits takes the factor of a creature's strike on the hero, as its blows do).

The claims it bears: docs/re/ai.md, "The creatures' spells".

## A lich's and an animated conjurer's traps at a Daemon

**Seen** 2026-11-14 in the running original (a Daemon's new game, `spawn 34 --level 5 --hostile` beside her): the orders came 8 to 13 s apart, the point her place each time, thrown from 1.5 to 2 cells; the lich played the slot 84 (its model has no 109), the ball made 0.52 to 0.55 s into the clip, the green ground poison under her with her damages shown; an animated conjurer ordered 1049 and played the slot 84 too.

The claims it bears: docs/re/ai.md, "The dispatch and the common ground".

## The type 56's dashes at the Vampiress

**Seen** 2026-12-04 in the running original (the driver of #448; the save `all-arts-vampiress` at 4133,2657 at 12:00, a type 56 of level 10 spawned hostile at −8,+0, some 410 units off; four runs of 30 s, the first under the god mode and three with the god mode off and her health renewed by the driver's `heal`, the hero put by `cell` some 8 cells off at 9, 17 and 25 s; the decision `0x4D5B77`, the dash's tick `0x4E18CF`, its steps `0x4E1A0F` and figures `0x4E1A29`, the reach's test `0x4E1587`, the knock-back's call `0x4E1641`, the 842's making `0x4E1686`, the strikes and the hit chance traced; frames some 30 ms apart):
- it took the dash 0.4 to 1.4 s after it had begun to walk at her (the AI's state 4.2, the action 1.1), and again 1 to 4.5 s after each of her moves, 12 times in all, from 403 to 593 units off (`0x5370B0`; 400 to 440 along the line's longer axis), the walk before the first 4 to 13 ticks long (**estimate**: the one roll in eleven at each tick of its coming on);
- each tick of the dash (the AI's state 4.13, the action 0.1), some 0.1 s apart, made six figures at the counts 0, 19, 38, 57, 76 and 95 of a line of 110, the points after 1, 20, 39, 58, 77 and 96 steps, and left it on the last, 96 units on along the line's longer axis (89 across and 96 along on a line of (−376, +407)): some 960 units a second;
- from 400 to 440 units along the longer axis it dashed four ticks, 24 figures, and struck at the fifth, the reach's test then giving 19 to 73 against 100, so that it stood within its target's figure;
- its strike is a plain blow of its own (`0x4EA3F0`, the kind 0, docs/re/fight.md): its chance to hit 0.496, as its blows hand to hand (`0x43EEE0`, 32.5 against 33); of eight with the god mode off five hit for 62 to 87, as its blows hand to hand for 54 to 87, and three missed; the knock-back and the 842 came at each, hit or miss;
- each knock-back put her a cell further from it, under the god mode too, and held her 3 s, and the type 56 stood off from her for some 3.3 s (docs/re/ai.md, "A held creature", "A held hero's foe stands off") and fought hand to hand after (its actions 3.1 and 3.2), its next blow 3.9 to 4.1 s after the dash's strike; a dash came again only after she had moved off;
- the frames show its way as a streak of its own standing figure in sparks, red at the rims and white where they crowd, which fall and spread into a pink sheet on the ground and are gone by 2.6 to 3 s.

The claims it bears: docs/re/ai.md, "The other marks".

## Tuktuk's volleys at the Gladiator

**Seen** 2026-11-11 in the original (Tuktuk spawned at the Gladiator, the item maker and the strike traced): volleys of 3, 4 and 5 strikes from 4 to 6 cells, each just after a dagger 1712 was made, 0.67 to 0.77 s apart, some 3.6 s between volleys; Tuktuk in the AI's state 11 and the action 8 played its stance with an item (the slot 2), `MINIMUMIE.GRN` having no slot 147 of the throw; no dagger lay on the ground after.

The claims it bears: docs/re/ai.md, "The other marks".

## Five dryads spawned beside the Gladiator

**Seen** 2026-11-11 in the original: of five dryads 218 of level 10 spawned beside the Gladiator, three leapt 5 to 9 cells off in the AI's state 11 within the first second and shot from the state 8.

The claims it bears: docs/re/ai.md, "The other marks".

## Ice druids' orders by a Vampiress's start

**Seen** 2026-11-19 in the running original (hostile druids of level 10 made by a Vampiress's start, the effects' adder and the object maker traced): the cages, the blades, then the effect 16 or 17 of the whole value 3 for 31 s keyed by 1018 or 1019, and the druid shooting the objects 875, or two objects 801 a shot, from 4 to 5 cells; while either effect held it made no other order (it fought at range, where the specials run not).

The claims it bears: docs/re/ai.md, "The other marks".

## A god's child's chain lightning

**Seen** 2026-11-19 in the running original (a Vampiress with a hired novice and an immortal one beside her, a god's child of level 10 made 5 cells off, the strikes and the object maker traced): a chain of the level 3 struck the hero, then a novice 0.2 s later, the hero, the other novice and the hero again, five strikes 0.2 s apart, each with its bolt of 799s and its 872; with no follower near, it struck the hero alone.

The claims it bears: docs/re/ai.md, "The other marks".

## Minimummies and hell golems making their arts bare-handed

**Seen** 2026-11-23 for #3480: two minimummies 342 and two hell golems 204 of level 10 holding nothing, fought by the Gladiator, made it eight times by the slots 144 to 146 and twice by 79 and 211 (docs/re/arts.md, "The arts' clips").

The claims it bears: docs/re/ai.md, "The other marks".

## An experience line in the frames of a level-up

**Seen** in the frames of #4093 (the Seraphim's level-up at 4133,2657 under the driver of #448, the zoom 1): the line's top some 102 pixels over her feet in a frame scaled about 0.85, 120 at the zoom 1, and rising; the issue reads it rising about 35 pixels a second, fading from about 1.4 s and gone by 2.8 s, 1.4 and 1.5 times the code's pace; the capture mode was not the cause, its flag found clear in the runs below, the fade being the truncation's and the rise's pace the frames' own times' (#4118).

The claims it bears: docs/re/ai.md, "The lines over the creatures".

## An experience line timed under the console's level

**Seen** 2026-12-04 in the running original (the driver of #448; `load all-arts-seraphim` at 4133,2657 at 12:00, the zoom 1, no goblin, the console's `level 2`; `addExperience` `0x57E160` traced, the capture's flag `0x66EAF0` (its byte at `0x17E7F50`) and the frame's time read at `0x60E63A` at each frame; frames by the wall clock; two runs): the capture's flag was 0 at every frame, and the frame's time 0.0155 to 0.034 s, 0.017 to 0.018 on the mean, some 55 to 58 frames a second.
The line's top rose 5 pixels each 0.2 s, from 242 at 1.12 s to 222 at 1.92 s, 25 pixels a second, from about 120 pixels over her feet and 20 to their right; its strength in the frames fell evenly to nothing at 2.93 s.

The claims it bears: docs/re/ai.md, "The lines over the creatures".

## A reward's gold and experience lines at three zooms

**Seen** 2026-12-21 for #5559 in the running original (the driver of #448): a new game of the Seraphim on bronze under the god mode, at 3300,2585 on the meadow, the driver's `gold 5000` and then `script belohnung203`, a reward that takes 500 gold and gives experience in one run, at the zooms 1, 0.5 and 2; the frames' text rows counted by colour.
Each run showed a red gold line (a loss) over a yellow experience line, both centred on one column and rising together.
Their baselines stood 20 pixels apart at the zoom 1, 40 at the zoom 0.5 and 16 at the zoom 2.
A first run at the zoom 0.5, with two goblins striking the hero, showed them 50 apart, their damage numbers among the lines.

The claims it bears: docs/re/ai.md, "The lines over the creatures".

## A pause's resume: the Mage's spell 26 read paused

**Seen** 2026-12-04: the Mage's spell 26 of 15 s read paused, six pauses of 0.5 s against the frames between them: by the key P some 0.3 s a resume, by the setter some 0.17; and the same 0.2 to 0.3 s seen 2026-12-03 with the timer's byte written alone.

The claims it bears: docs/re/ai.md, "The world's tick".

## A dragon's breath at 2, 5, 9 and 14 cells

**Seen** 2026-11-21 in the running original for #2903: a dragon of level 10, provoked by the Seraphim and the hero put 2, 5, 9 and 14 cells west of it, its state sampled 16 times 0.5 s apart at each: it came on and struck at 2 and 5, was in its special state, the AI's state 4 of the sub-state 10 with the action 3 of 5, in 10 samples of 16 at 9, and stood idle at 14.

The claims it bears: docs/re/ai.md, "The creatures' spells".

## A hire's level held by its sector's highest

**Seen** 2026-11-18 for #2896: a Seraphim of level 15 hired a creature of level 2 at her start on bronze, which then stood at its sector's highest level, 4.

The claims it bears: docs/re/ai.md, "The scripts' hired followers".

## The mark 1's first test with a goblin nearer the hero

**Seen** 2026-12-17 for #5497 under the driver of #448 (`load all-arts-gladiator`, `god on`, `time 12:00`, `day-speed 0`, `cell 4133,2657`; probes at `0x4D5462` and `0x4D546B` and at the roll `0x4D5478`, each reading the caster's id `+0xC`, and the preset `look`, its count returned):
- the creatures: an orc shaman 67 of level 3 spawned hostile 4 cells east of the Gladiator, and a goblin warrior 76 of level 1 spawned hostile and immortal a cell west of her, which struck her;
- the look returned 0 before the spawns and 2 at each of its calls after, every 0.3 s, its argument (its range) 2,375 to 2,851 by the frames' times, its median 2,625 and 2,546 to 2,627 at nine calls of ten;
- the shaman's 590 decisions over some 95 s, through four let-goes of hers (`hold … on`, then `off` a second later) and a hold of the goblin, each passed the list's test of more than one (`0x4D546B`) and none reached the roll: the goblin, nearer the hero, headed the list;
- the hero then put at 4138,2658, beside the shaman and 7 cells from the goblin: from the look's next calls each of her decisions reached the roll, 14 of the 18 that followed.

The claims it bears: docs/re/ai.md, "The stand count's stores"; docs/re/motions.md, "The fight stance".

## The hero's AI's state at its looks through the play

**Seen** 2026-12-17 for #5502 under the driver of #448, two saves: `load all-arts-mage` at 3289,2503 and about, among the fills' animals and two townsfolk, and `load all-arts-seraphim` in the start's chapel, `god on` in both.
- The probes: the look's entry `0x547070` with the hero's AI's state and sub-state, its action and sub-state and its place; the peaceful branch's test `0x547905` with the creature, its distance and the hero's AI's state; its wake `0x547B3F` and its stop `0x547951`; the potion's use `0x54AA80`.
- Over 1,792 looks, 12 to 25 peaceful creatures tested at each: the 1,626 that found the hero's AI's state 0 woke every one tested (one tested none), and the 166 that found another state woke none; no stop came, a creature within 90 tested twice, standing at a look of the state 0 and at one of the state 10.
- Standing: the state 0 with the action 0 at every look.
- A walk by one click 6 cells east: the looks found 0 with the action 1 to its end; at another click's walk a look in the click's tick found 2 with the action 0, the next 0 with the action 1.
- The left button held 240 frames on a pixel 288 to the right of the hero's on the screen: the first look after the press found 0 with the action 1; the next 12, over 3.3 s, found 2 with the action 1, the hero moving; the first after the release found 0.
- A goblin warrior 76 of level 10 spawned hostile 3 cells off, clicked three times and then held 200 frames: the state 1 with the action 0 at the looks of two clicks' ticks; 4 in its sub-states 2 and 6 at 8 looks; 0 with the strike's action 3 at 6 looks, five of them in the hold.
- The Mage's spells 5 and 2 made at it by the driver's `arts make`: the state 6 in its sub-state 0 at the order's look, 6.1 with the cast's action 4 and at one look after it, then 0.
- The Seraphim's art 1071 made twice at an immortal goblin 4 cells off: the state 11 in its sub-state 1 with the action 1 and then the art's action 9 at 32 looks, then 0.
- A click on a townsperson 297 with a dialogue, 6 cells off: the state 10 in its sub-state 1 with the action 1 through the walk (5 looks), 10.2 with the action 7 in its sub-state 1 through the dialogue, 93 looks over 27.5 s, 10.3 with the action 7 in its sub-state 6 at the window's close by its link, then 0.
- The key Space, which reached the potion's use once: 0 with the action 0 at every look before and after it.
- A sword 1712 made by the driver's `item` 4 cells off and clicked: the state 1 in its sub-state 3 with the action 1 and then the standing action's sub-state `0x66` at 7 looks, then 0, the sword taken; two clicks at another item's pixel fell on the ground and were walks.
- Ten looks found the hero at its point, its place the next look's, in the action 1's sub-state 2: two 233 ms apart after the held walk, then 0; one at the end of each of eight other walks, clicked ones, the walk to the talk and the walk to the sword; one look after a clicked walk found the action 2.

The claims it bears: docs/re/ai.md, "Dormant and awake", "The hero's AI's state at the looks".

## Named and unnamed fill creatures at the idle action about 48,38

**Seen** 2026-12-17 for #5503 under the driver of #448 (a Seraphim's new game on bronze, `god on`, the hero put by `cell` about the fills of 47,38 to 48,40, their creatures of the levels 24 to 27; probes at `0x54EACB` reading the creature, its `+0x1F4`, `+0x249` and `+0x3C`, at `0x54EAE2` reading the creature and `sdk_REFKEY`'s answer in `EAX`, and at `0x54EB19` and `0x54EB23`; `creatures` read every 3 s):
- the keys: each creature of a sector's fill that a rule of its `Enter` names read its rule's key at `+0x3C`, 17554 for the 257s, 279s, 286s, 288s and 295s and 17557 for the 266s, 267s and 269s, and `sdk_REFKEY` answered it; each of no such rule (the 57s, 59s, 260s, 306s, 307s, 308s, 313s, 314s and 567s) read 0, `sdk_REFKEY` its type;
- the gate 6: the hero at 3149,2470 for some 50 s, the 279 993, the 257 1407 and the 295 1444, of 17554 and some 1,400 to 2,600 off, took the idle action at 156 to 170 looks each and were refused at the gate 6 at every one; the 307s 984, 985, 988, 992 and 994, the 313 1440, the 57 983 and the 308 699 passed it at every look that reached it and went on to the rolls (`0x54EB23`), 6 to 84 times each;
- their steps: in 16 readings 3 s apart, 993, 1407 and 1444 stood on their cells in the action 0.0, while the 307s, the 313, the 57 and the 308 walked, on 13 to 16 different cells of the 16, and fidgeted now and then (the action 0.102); the creatures beyond the look's range stood, named or not;
- a group's step: in the group 6951 (two 266s of 17557, two 306s, a 260), the 266 1127 was refused at each of its idle actions and walked from 3111,2569 to 3085,2578 in some 7 s, while the 306s passed the gates and rolled; in the group 5306 the two 267s 1287 and 1426 of 17557 stood on 3049,2532 and 3051,2530 for some minutes while its 308s 1195 and 1199 passed the gates and rolled 23 and 26 times;
- the alarm: in the group 5306, the 308s held by the driver's `hold`, the hero put 14 cells from 1195 and some 20, 35 and 36 cells from 1199, 1287 and 1426, and 1195 let go: it shot at the hero (the action 5 at the target 1);
  in the next 4 s the held 1199 raised the group's alarm (`0x54EB19`) at 10 of its 14 idle actions, while 1287 and 1426 took the idle action at those looks and at every look before, 36 and 35 times in 11 s, and were refused at the gate 6 at each; the two then took the hero as their target (the AI's state 4);
- kept and put back: after an exit of 48,38 (the hero to 48,40) and a coming back within its area (to 47,38), the 279s 1185 and 1189 of a fill of 48,38, of 17554 at 3110,2449 and 3120,2465, stood as the new objects 1399 and 1409 at the same cells, level 25 and health 819 with the key 0, `sdk_REFKEY` 279, and passed the gate 6 to the rolls at each of their 59 and 41 idle actions; another 279 so put back, 1419, walked;
- the gate 5: `script rede222` made its `CreateNPC`'s 132, of the key 17436 and the flags `0x8002000` (the tags `0x74` and `0x45`), hostile 30 cells from the hero; it reached the gate 5 at each of 28 looks and never the gate 6.

The claims it bears: docs/re/ai.md, "The idle action"; docs/re/spawning.md, "The sectors' functions".

## Hostile goblins of the flags 0 after the effect 14, and a fill's soldier

**Seen** 2026-12-20 for #5674 under the driver of #448 (the Seraphim of a new game on bronze under the god mode at 3274,2530 to 3274,2536; immortal goblin warriors 76 of the level 2 made hostile by `spawn` one to three cells off; `effect 14 1 --whole 1 --seconds 3` on a goblin; probes at the strike's tail `0x535AC0` and `0x535DA0`, at the rule of the word 0 `0x5445D9` and at the effect's end `0x58765E`, each reading the creature's id and its flags word; the creatures' states polled about every 0.17 s):
- a goblin turned so went from the flags `0x40001` to `0x40000` and the AI's state 2.0 within 0.24 s;
- the effect's end (`0x58765E`) left it hostile with the flags 0, and for the 57 s polled after it the goblin stood and stepped one to three cells from the standing and walking hero, its AI's state 0.0 at every poll but one (0.1, back to 0.0 at the next), its action 0, 1 or 2 and now and then the fidget 0.102, wandering up to some 12 cells, and never took her for its target;
- in that time nothing reached `0x535AC0`, `0x535DA0` or `0x5445D9` for it;
- the hero's click-strike at it, 94 s after the effect's end, reached `0x535AC0` with the goblin, the attacker 1 and its flags 0; within 1.7 s it held the flags 1 and the AI's state 4.2 with the hero its target, and struck her;
- two more goblins turned so for 3 s fought the hostile ones and each other while turned; after their effects ended both stood hostile with the flags 0 for the 27 s polled, one to ten cells from the hero, in the AI's state 0.0 but for the one that fought on against its target in 4.0, stepping and fidgeting, while two other goblins of the flags 1 beside them struck the hero; nothing reached `0x535AC0` for the two;
- a soldier 279 of the level 26 that a sector's fill had made, of the flags 1, at 3103,2466 with the hero at 3100,2461, took the effect 14 for 3 s, went to `0x40000` and the AI's state 2.0, and at its effect's end (`0x58765E`) went to the flags 0; 117 ms and 7 frames later `0x5445D9` wrote it the flags 1, and within 0.5 s it took the AI's state 8.0 and shot at the hero;
- after a teleport, `0x5445D9` wrote the flags `0x20` to 16 creatures of the sectors about the hero in one tick.

The claims it bears: docs/re/ai.md, "Dormant and awake"; docs/re/ai.md, "The peaceful creatures' behaviours"; docs/re/ai.md, "Foes among the creatures".

## Two pigs in one cell, the hero held

**Seen** 2026-12-21 for #5552 under the driver of #448 (the Seraphim of a new game on bronze under the god mode, put by `cell` at 3245,2565 in 50,40; pigs 520 made peaceful by `spawn` 7 to 17 cells off her, two on one cell by two `spawn`s at the same cell, one alone; the hero held by `hold 1 on` for 40 s and later 60 s, so that her look woke nothing; probes at the crowded wake's store `0x5464B1` reading the creature's id, its type, its AI's sub-state, its action's sub-state and its flags word, at the parting's writes `0x545CD2` reading its id and its AI's state and sub-state, and at the farm animals' stroll `0x4F09AA` reading its id, its AI's state and sub-state and its action; `creatures` read every second):
- before the holds the look woke the pigs every few ticks, and they stood and walked in the AI's state 2 between its wakes;
- under the first hold the two of 3255,2560, dormant (the AI's state 0.0, the standing action's sub-state 1), reached `0x5464B1` in one tick; 32 frames later one of them reached `0x545CD2` from the AI's state 0.0, and the other reached `0x5464B1` again from 0.0 in the same tick;
- the next reading found the one that parted in the AI's state 0.1 and the action 1.0, the other in 0.1; at the reading after, the first stood a cell off in 2.0 and the second on its cell in 0.0, and neither reached `0x5464B1` again in the 18 s read, each alone on its cell;
- under the second hold the two made on 3262,2566 reached `0x5464B1` from 0.0 at the frames 11012 and 11018, one tick apart as their making was, and `0x4F09AA` in the AI's state 2.0 and the action 0 at the frames 11025 and 11031, each two ticks after its own wake;
- the next reading found them on 3261,2566 and 3262,2566 in 0.0 and the action 1.1; they stood on 3260,2565 and 3263,2565 in 0.0 for the 10 s read after, reaching none of the probes;
- a pig alone, and the pigs once alone, stood dormant through the holds and never reached `0x5464B1`; those that the look had left in the AI's state 2 walked off by their chance 4 to 16 s into the first hold and reached `0x4F09AA` 3 to 15 s into the second, each standing in 0.0 after.

The claims it bears: docs/re/ai.md, "The peaceful creatures' behaviours", "The crowded wake".

## The start's thieves: their group's alarm at deaths and blows

**Seen** 2026-12-21 for #5553 under the driver of #448.
The Seraphim's new game on bronze under the god mode, its world paused by the driver's `pause` while the hero was put by `cell` at 3253,2515 beside the thief 705 (the type 313) at 3256,2515.
Its group 10 held the 313s 695 and 703, the 308s 697, 699 and 701 and the boss 267 707, each dormant in the AI's state 0 and 26 to 78 cells from 705.
Probed:
- the alarm's entry (`0x46AE70`: its return, the group, the distance and the raiser);
- the death's call (`0x5337C9`: the struck creature, its AI's state, its action, `+0x104`, `+0x158`, its health and its group);
- the tail's group test (`0x535DA6`) and its call past the roll (`0x535DC1`);
- the alarm's three branches (`0x46B259`, `0x46B308`, `0x46B334`) with the member and the target, and the event `0x100`'s write of the target (`0x52FB25`);
- the preset `strike`.

What was seen:

- **A death standing.** The driver's `kill` struck 705 dead at once, the world paused.
  At the death's call it stood in the AI's state 9 and the action 0, its health 0 and its group 10.
  The alarm returned to `0x5337D3` and took the third branch at each of the six other members, whose event `0x100` gave them the hero (the id 1) for their target.
  Read still paused, each of the six stood in the AI's state 4.0 against the hero.
  The hero was then put at 3245,2492 beside 703, the others 25 to 57 cells off, and the world let run.
  At the first alarm after it, 0.4 s on, 695, 697, 699 and 707, 30 to 57 cells from the hero, stood idle on their cells again, the idle action's alarm reaching them; 701, 25 cells off, came at the hero, and 703 struck him.
  697, 699 and 707 stayed on their cells through the run; 695 came at the hero after a later alarm.
- **Blows that it lived through.** The world running, the hero struck 703 18 times by clicks, the driver healing it after each: 14 hits of 23 to 26 and 4 misses.
  Each of the 18 reached the tail's group test: 16 in the AI's state 0 with its own strike at the hero playing (the action 3), 2 in the AI's state 4 and the action 0.
  5 passed the roll, a miss among them, each raising the alarm from `0x535DD8`; no alarm came from the death's call.
  At each of the 5 the raiser was in the AI's state 0 and the action 3, its `+0x104` and `+0x158` the hero, and the alarm took the first branch, the event `0x100` giving each idle member the hero.
- **Three deaths in a frame.** Then the driver's `kill 3` struck 695, 701 and 703, each in its strike at the hero (the action 3), within one frame.
  695's death, its `+0x158` the hero, sent the five idle members by the first branch at the hero.
  701, so in the AI's state 4, was missed once, its tail passing the roll and its alarm reaching no one, and died at the next strike; the deaths' alarms of 701 and 703 reached no one.
- Through the 44 s of the 18 blows the idle actions of 707 and 695 raised 166 alarms (returning to `0x54EB1E`), each waking the idle members (`0x46B334`).

The claims it bears: docs/re/ai.md, "Groups", "The strikes' alarms", "Foes among the creatures".

## Goblins parting beside a held, a standing and a walking hero

**Seen** 2026-12-21 for #5829 under the driver of #448.
The Seraphim of a new game on bronze under the god mode, raised to the level 30 by the driver's `level`, in the meadow of 52,41 about 3340,2665; the fills' goblins about killed by `kill`, those left failing the test of the levels against her.
Goblin warriors 76 of the level 30 made hostile by `spawn`, the flags 1.
Probed:
- the parting's write `0x545CD2` (the creature, its AI's and action's states, its flags);
- the awake gate's test of the flags `0x542CCA`, and past the far test `0x54302F` (the distance to the hero);
- the held target `0x543E93` (the weighed one's `+0x200`), the test of 800 `0x543F43` (the distance), the dormant end `0x544418` and the attack `0x54427A` (the target);
- the timer's wake `0x53949A` and the presets `wake`, `look` and `idle`, the last two in the standing and walking runs;
- `creatures` read every 0.3 to 0.5 s.

What was seen:

- **The hero held** by the driver's `hold` for 60 s, so that she made no look: two goblins made 6 cells east, on 3346,2665 and 3345,2664.
  Each parted in a tick of its own from the AI's state 0.0, and at the next tick, 6 and 7 frames on, reached `0x542CCA` in the sub-state 1 with the action 1.0, `0x54302F` at 273 and 322, `0x543E93` with the hero's `+0x200` `0xC8040`, and `0x544418`, its action 1 still.
  The one of 3346,2665 walked on to 3348,2663 in 2 s in the AI's state 0.0 and the action 1.1, then stood; neither took a target.
  Their timers' wakes, every 3.5 to 6 s, ended alike; after the hold's end the next wake of each took the hero, 442 and 273 off.
- **The hero standing**, not held: two goblins made one after the other on 3357,2665, 17 cells east.
  One of them parted twice, from 3357,2665 and from 3358,2664, the other beside it, and at each next tick reached `0x54302F` at 912 and 979, `0x543E93` with `0x80040`, `0x543F43` at 912 and 979, and `0x544418`, walking on.
  The look gave both the idle action at each of its calls.
- **The hero walking**, her action 1 at every look, by clicks from 3366,2650 to 3366,2663 and in the second run on to 3366,2676; two goblins made on 3356,2664 0.3 s into each walk.
  Three partings came at 677, 776 and 711 off, each at its next tick reaching `0x54302F`, `0x543E93` with `0x80040`, `0x543F43` below 800 and `0x54427A`, the hero its target.
  None of the three had a `wake` or a `0x53949A` since its making, and the looks of those ticks gave each the idle action.
  The next readings found each in the AI's state 4.2, walking at the hero, and each struck her within about 2 s.
  In the first run the other goblin, which did not part, was woken by the look as the hero stood at 3366,2663, 541 off, and came at her too.
- In an earlier walk past 3350,2679 a goblin parted 635 off with the meadow's obstacles between them, reached `0x543F43` and took no target in that tick, reaching neither `0x544418` nor the attack; the end past them was not probed.
- **A goblin of neither**: the hero held, a goblin made 6 cells east was turned by `effect 14 1 --whole 1 --seconds 10`, its timer's wake took its bit 0 (the flags `0x40000`, the AI's state 2.0), and it stood hostile with the flags 0 after the effect's end.
  A second goblin was made on its cell, 3346,2665.
  The first parted twice from 0.0, the flags 0, and at each next tick reached `0x542CCA` with the flags 0, the sub-state 1 and the action 1.0, and no probe past it; the readings found it in 0.0 walking, then standing at 3344,2666.
  The second, of the flags 1, parted once and went as in the held hero's run above.
- In the runs, goblins parted from a cell next to another goblin's, none sharing their own, five times: each of the pair on 3345,2664 and 3346,2665; one on 3358,2664 beside 3357,2665; and one on 3346,2665 and one on 3346,2666, each beside the other.

The claims it bears: docs/re/ai.md, "Dormant and awake"; docs/re/ai.md, "The peaceful creatures' behaviours".

## The pick-ups' lines

**Seen** 2026-12-21 for #5837 in the running original (the driver of #448): a new game of the Seraphim on bronze under the god mode; the engine's fill of a line probed at `0x6190B5` for the event's colour `+0x8`, text `+0x14`, value `+0x18`, `n` `+0x1C` and point, `0x558080`'s calls traced, and reaches logged at its sites `0x55841A`, `0x55862B`, `0x558A09`, `0x558B27`, `0x558D18`, `0x559005`, `0x5591D4` and at `0x5592B0`; items made at her feet by the driver's `item` and clicked, or taken by the key A; the frames' text rows counted by colour at the zoom 1.

- **In the start's chapel**, its floor 1, each pick-up sent its line from its branch's site within the call, in the frame of its take, `n` 1 each:
  - a gold pile of 19: `0x55841A`, `0xFFFFFF80`, the text `0x3EC`, the value 19; the amount and the gold's word over her head;
  - a ring 4864, her ring slots empty: `0x558A09`, `0xFFFFFF80`, a key of a composed name, the value 0;
  - the weapon 1711 into the backpack: `0x559005`, `0xFFFFFF80`, its composed name's key; its made name alone in pale yellow;
  - the armour 3080, which her class's variant refuses her, into the backpack: `0x559005`, `0xFFFF0000`, the text 3080, its type's own key; its type's name in red;
  - the armour 3080 again with the inventory's items' page shown and the cursor empty: `0x558B27`, `0xFFFF0000`, onto the cursor;
  - the key A beside two gold piles of 19 and 21 and the weapon 1711: three calls of `0x558080` and their three lines in one frame, in the order of the take (the 19, the weapon, the 21), each from her point; 0.85 s on the weapon's line stood lowest, the 19's top 20 pixels over its and the 21's 14 over the 19's.
- **In the house of 52,39** (its floors' layers at 3328,2519), the hero put on its floor 1 at 3334,2533 by the driver's `cell` and walked onto its stairs at 3334,2530, which took her to its floor 2 at 3334,2528:
  - on the floor 1, a gold pile of 18 sent `n` 1, and the driver's `experience +5` its experience line, `n` 0, 67 ms before it: the gold line's top 18 to 19 pixels over the experience line's, both over the hero's legs;
  - on the floor 2, a gold pile of 20 sent `n` 2, the experience line 67 ms after it: the gold line's top 201 pixels over the experience line's, the gold's at her chest and the experience's over the floor far below her;
  - the element stones 6008 and 6009: `0x5591D4`, `0xFFFF80FF`, the texts 6008 and 6009, their types' own keys, `n` 2; the stone's name in pink at her waist.
- Neither `0x55862B`, `0x558D18` nor `0x5592B0` was reached.

The claims it bears: docs/re/ai.md, "The lines over the creatures", "The lines' senders".

## Named and unnamed members at their groups' steps about 47,39

**Seen** 2026-12-22 for #5648 under the driver of #448.
The Seraphim's new game on bronze under the god mode, her hero put by `cell` to 3052,2542 (sector 47,39) and later 3088,2571 (48,40), paused while setting probes, with `creatures` read every 3.5 s.
Three off-screen fills' groups (each hostile, side 14, flags `0x1`):
- group 7680 in 47,39 (27 cells west of 3052,2542): three named 267s of key 17557 (1549 at 3029,2555, 1551 at 3026,2553, 1552 at 3026,2552), an unnamed 308 (1548 at 3028,2554) and an unnamed 305 (1550 at 3026,2554);
- group 9403 in 47,40 (35 cells south of 3052,2542): two named 269s of key 17557 (1521 at 3045,2578, 1526 at 3043,2577), two unnamed 314s (1519 at 3043,2578, 1525 at 3045,2580) and an unnamed 308 (1524 at 3042,2576);
- group 7256 in 48,40 (24 cells east of 3088,2571): a named 267 of key 17557 (1483 at 3113,2571), two unnamed 307s (1485 at 3111,2571, 1488 at 3113,2572) and an unnamed 308 (1489 at 3112,2570).

Probed:
- the idle action's gate 5 (`0x54EACB`), rolls (`0x54EB23`), group step (`0x54F2AE`), member loop (`0x54F37E`) and event 4 send (`0x54F70A`, reading each member's key `+0x3C`, flags `+0x14` and home `+0x2BD`, `+0x2C1`);
- the event 4 handler (`0x52EE60`), its take (`0x52F13D`) and its turn within 30 (`0x52F0B0`);
- the AI's state 2 model test (`0x4EE05C`), its copy into the moving action (`0x4EE289`), its unloaded drop (`0x4EE2B6`) and its 2,000 drop (`0x4EE2AA`);
- the moving action (`0x4F4793`), its path failure (`0x4F53A9`), its path take (`0x4F541D`) and its unloaded stop (`0x4F731F`);
- in the second run, the standing action's unblended fidget (`0x544B84`) and the model loader `0x5559E0` with its caller and load flag.

What was seen:

- **Off-screen before drawing (hero at 3052,2542, 20 s).**
  Every member started with `+0x14` `0x90400000` (bit `0x4000000` clear) and action `0.0`.
  Group 7680 rolled 8 steps (3 by 1548, 5 by 1550), sending all 5 members 8 event 4s; group 9403 rolled 16 steps (2 by 1519, 10 by 1524, 4 by 1525), sending all 5 members 16 event 4s.
  Every member took every send at `0x52F13D` (8 each in 7680, 16 each in 9403).
  The three named 267s (1549, 1551, 1552) and two named 269s (1521, 1526) were refused at every idle action (59 to 73 looks), kept `+0x14` `0x90400000`, dropped every send at `0x4EE2B6` (8/8 and 16/16) and stood on their cells.
  The unnamed members dropped their first sends at `0x4EE2B6` alike while unloaded (4 of 8 for 1548, 3 of 8 for 1550, 4 of 16 for 1519, 14 of 16 for 1524, 11 of 16 for 1525), then gained bit `0x4000000` (`0x944082xx`) and walked every later send (`0x4EE289`: 4, 5, 12, 2 and 5 times).
- **Drawn while paused, then back off-screen (hero to 3028,2553 for 0.8 s paused, back to 3052,2542 for 20 s).**
  At frame 17749, while paused at 3028,2553, `cCreature_render` (`0x59992C`, the call at `0x599929`) called `0x5559E0(1)` on 1549, 1551, 1552, 1521, 1526 and a lone named 269 (1527), loading their models.
  Back at 3052,2542, group 7680 rolled 5 steps (2 by 1548, 3 by 1550) and group 9403 rolled 7 steps (2 by 1519, 3 by 1524, 2 by 1525), none of the loaded members dropping a send at `0x4EE2B6`.
  1551 and 1552 walked all 5 steps (`0x4EE289`: 5 each, to 3032,2562 and 3030,2559) and 1549 walked 4 (to 3040,2578); 1549's third send (frame 18744, to 162852,137817 from 3034,2568) lay within 30 units while standing and set `+0x14` bit `0x400000` (`0x94008048` to `0x94408048`).
  1521 and 1526 walked all 7 steps (`0x4EE289`: 7 each, to 3033,2574 and 3031,2571), some 35 cells (1,900 units) south of the hero, keeping bit `0x4000000` throughout.
  The five named members kept their single first homes across all sends (162580,137142; 162419,137035; 162419,136981; 163438,138376; 163331,138323), while their unnamed fellows updated their homes on all 5 or 7 sends.
  The lone named 269 (1527, group 0) switched from action `0.0` to `0.1` once loaded and stayed on 3050,2575 across 87 idle looks.
- **Untouched off-screen group 7256 and fidget loads (hero at 3052,2542, then 3088,2571 for 18 s).**
  While the hero still stood at 3052,2542, 1485's first fidget (frame 18409, slot 114) hit `0x544B84` and called `0x5559E0(1)` from `0x44A6DA` (the call at `0x44A6D7` in `0x44A6C0`); at the group's step that followed, 1485 walked while 1483, 1488 and 1489 dropped it at `0x4EE2B6`.
  At 3088,2571, group 7256 rolled 10 steps (4 by 1485, 4 by 1488, 2 by 1489), sending all 4 members 10 event 4s, each taken at `0x52F13D`.
  1485 walked all 10 (`0x4EE289`: 10, `0x4EE2B6`: 0).
  1489 and 1488 dropped their first 5 sends each at `0x4EE2B6`, then hit `0x544B84` at their first fidgets (frame 19713, slot 84 for 1489; frame 19732, slot 114 for 1488), each calling `0x5559E0(1)` from `0x44A6DA`, and walked their next 5 sends (`0x4EE289`: 5 each, `0x4F541D`: 5 each).
  The named 267 (1483) was refused at all 66 looks (`0x54EACB`), kept `+0x14` `0x90400000`, never hit `0x544B84` or `0x5559E0`, dropped all 10 sends at `0x4EE2B6`, stood on 3113,2571 and kept its home 167087,138001 while 1485, 1488 and 1489 updated theirs at all 10 sends.
  In the same 18 s, loaded group 7680 rolled 2 more steps from 47,39 (about 55 cells west), and 1549, 1551 and 1552 walked both (`0x4EE289`: 2 each, keeping their first homes), while a creature in idle sector 49,38 (1443 at 3136,2490) had `0x5559E0(0)` called from `0x44BA1B` (`0x44B9D0`).

The claims it bears: docs/re/ai.md, "The idle action"; docs/re/ai.md, "An order to walk: the event 4".

## Quest 58's undead of the guards' mode woken in mid-strike

**Seen** 2026-12-22 for #5654 in the running original (the driver of #448): the Seraphim's save `start-seraphim` on bronze, `god on`, `script Init58`, the hero set at 3385,2862; two hostile fill undead of the guards' mode (`0x4001`, side 5) fought her in melee, `1064` (type 34, mark `0x1000`, at 3383,2863) and `1025` (type 32, mark 0, walking up to 3386,2863).
Probed:
- `0x53949A` (the timer's wake: the creature, `+0xFC`, `+0xFE`, `+0x150`, `+0x152`, `+0x1F4`, `+0x25F`);
- `0x54440F` (the idle handler's write of the AI's state 2: the same);
- `0x4EF97D`, `0x4EFB31`, `0x4EFC4F` and `0x4EFCEC` (the guards' behaviour's entry, its attack within 500, its stroll and its walk home);
- `0x52FB12` (the event `0x100`'s write of the AI's state: old `+0xFC`/`+0xFE`, new state, `+0x150`/`+0x152`, target);
- `0x4E14EF` (the melee state's exit for an NPC in an action other than 0 or 1);
- `0x4E81EB`, `0x4E7B74`, `0x4E8505`, `0x4E76AC` and `0x4E7CDF` (the strike's non-chaining ends and chains, reading `+0xFC` and `+0xFE` before their writes).

What was seen:
- **Marked zombie `1064`** (type 34, mark `0x1000`): its timer woke it 25 times in mid-strike (`0x53949A`: 7 in the action 3.1, 18 in 3.2), and in the same tick each reached `0x54440F` and took the AI's state 2.0.
  At the next tick of all 25, the guards' behaviour ran while the action 3 still played (`0x4EF97D`: 3 in 3.1, 22 in 3.2), found the hero within 500 (`0x4EFB31`), and sent itself the event `0x100` (`0x52FB12`), writing the AI's state 4.0.
  At each later tick of the strike, the melee state 4.0 ran (`0x4E14EF`: 36 ticks in 3.1, 139 in 3.2) and stayed in 4.0.
  Four strikes chained at `0x4E7CDF` while in 4.0, keeping 4.0 through the chained strike; 24 of the 25 episodes ended at `0x4E81EB` (the 25th still swinging at quit), each finding 4.0 and overwriting it with 4.6 (alongside 42 unwoken ends finding 0.0 and 18 unwoken chains).
- **Unmarked skeleton `1025`** (type 32, mark 0): its timer woke it 15 times in mid-strike (`0x53949A`: 12 in 3.1, 3 in 3.2), each reaching `0x54440F` in the same tick to take the AI's state 2.0.
  In one of the 15 (frame 11049), its strike chained early at `0x4E76AC` in the wake's own tick while in 2.0, keeping 2.0 into the next tick.
  At the next tick of all 15, the guards' behaviour ran in mid-strike (`0x4EF97D`: 11 in 3.1, 4 in 3.2), found the hero within 500 (`0x4EFB31`) and sent itself the event `0x100` (`0x52FB12`), writing 4.0.
  56 early chains at `0x4E76AC` ran in 4.0 (551 ticks of `0x4E14EF`), keeping 4.0 across chains, and all 15 episodes ended at the unmarked early end `0x4E7B74` (100 early chains and 25 early ends in all, including 43 chains and 10 ends from 0.0; none reached `0x4E7CDF` or `0x4E81EB`).

The claims it bears: docs/re/ai.md, "Dormant and awake", "The guards' mode on a hostile creature"; docs/re/fight.md, "Melee: the AI's state 4".
