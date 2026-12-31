# The evidence of docs/re/motions.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## Quest 2502's merchant morphed: no weapon made

**Seen** 2026-12-13 for #5119 under the driver (docs/03 §3.8), in a Gladiator's new game of the Ancaria campaign on bronze, the hero of the level 1.

- The hero teleported to 2190,3966; quest 2502's merchant (`res:17298`) stood at 2194,3968 as the id 1249, of the type 692 and the level 21, peaceful, beside three creatures of the type 576 of the level 21.
- Traced: the item maker (`0x5D5080`, the driver's preset `item`).
- The quest's change function, which holds the `Morph` into 270 and the `EquipNPC` of 1877, run by the driver's `script`, to its end.
- The merchant became the type 270 of the level 21, hostile, a boss, its health 1,393 of 1,393, the hero its target.
- The item maker was not called from the change to the trace's end, two and a half minutes later; the game's log told the 270's first blows dealt without a weapon.

The claims it bears: docs/re/motions.md, "Where the model lacks the slot".

## The Dwarf's musket and pistol beside a shield

**Seen** 2026-12-20 for #5801 under the driver (docs/03 §3.8), in a Dwarf's new game of the Ancaria campaign on bronze, the hero of the level 1 at 3470,2779 under the god mode.

- The driver's `wear 1853` and `wear 1204` put the musket 1853 into his slot 13 and the round shield 1204 into his slot 12; later `wear 1855` put the pistol 1855 into the slot 13 in the musket's place, the shield kept.
- Five immortal hostile goblins of the type 76 and the level 1 were made by the driver's `spawn` a few cells from him and held still by its `hold`; the camera's zoom was 0.5.
- Traced: `0x593320` for the hero (`--ids 1`), its second argument the slot asked.
- His arts 1078 and 1079 were learnt by the driver's `arts learn` and made on a goblin by its `arts make`; his plain shots and his runs came by clicks on a goblin and on the ground.
- Frames were taken every 0.07 to 0.15 s through each motion.
- With the musket the trace gave the slots 52 (the run), 26 (the stance), 248 (`Rundum`) and 148 (`Hardhit`); with the pistol 236 (the stance), 241 (the shot) and 247 (`Hardhit`).
- With the musket at rest he held it in his right hand, its barrel down, the shield on his left forearm and his left hand free.
- In the stance and through the shot the musket lay at his shoulder and his left arm reached forward to hold the barrel, the shield on that forearm over the barrel's middle: the barrel passed behind the shield, the muzzle out past its one edge and the stock past the other to his shoulder.
- The shot flashed at the muzzle beyond the shield and struck the goblin for 10, while the driver's `stats` gave his weapon's damage as 0.
- In the `Hardhit` (148) he fired the musket upward held in both hands, the shield behind the barrel at his left hand.
- In the `Rundum` (248) he swung the musket in his right hand alone, his left arm and its shield held out to his side.
- With the pistol, in the stance, the shot and the `Hardhit`, both his hands met at its grip and the pistol pointed past the shield's edge, the shield beside the gun and not over it.

The claims it bears: docs/re/motions.md, "The Dwarf's guns in his hands"; docs/re/inventory.md §5.

## The Dwarf's two-handed sword 1726 beside kind-3 weapons

**Seen** 2026-12-28 for #7135 under the driver (docs/03 §3.8), in a Dwarf's new game of the Ancaria campaign on bronze, the hero under the god mode.

- The driver's `wear 1726 --slot 13` put the kind-2 two-handed sword 1726 (`sword_2handed.GRN`) into his right hand at 3470,2779, followed by short moves (`go`) to 3472,2781.
- An immortal hostile goblin warrior of type 76 and level 1 (`id 1307`) was made by `spawn` two cells off at 3474,2782 and held still by `hold`.
- After plain strikes and combat arts 1079, 1080, 1078, 1084 and 1083 (`arts learn` and `arts make`) with 1726, `level 15` unlocked empty weapon sets 2 to 4.
- Tested alone on separate weapon sets: 1726 (slot 13, set 2), kind-3 hammer 1848 (`Hammer_heavy.grn`, slot 12, set 3) and kind-3 executioner's axe 1738 (`execaxe.grn`, slot 12, set 4), plus `cell 3470,2755` away from the goblin for kind-3 idles and runs.
- Traced: `0x593320`, `0x555300`, `0x44C670` and strikes (`0x56B130`); frames were captured for idle, fight stance and mid-swing strikes.
- With 1726 in slot 13, `0x555300` attached it via `0x44C670` from `"Bone_weapon_01"` to `"Bone_weapon_01"` (mask `0x3F`).
- `0x593320` played slot 3 standing idle (blend 0.15, rate 1.0), slot 40 running (blend 0.125, rate 1.3), slot 27 walking (blend 0.2, rate 1.3) and slot 16 in fight stance beside the goblin (blend 0.15, rate 1.0).
- In both the idle (slot 3) and fight-stance (slot 16) frames, the Dwarf posed his hands wide apart as for a two-handed axe while the sword pointed sideways and upward out of his right fist with his left hand empty.
- Plain melee clicks on the goblin with 1726 asked slot 89 (blend 0.25, rate 0.65), swinging one-handed with his left arm out to the side (stand-in slot 84) and delivering two hits per swing (0.632 s and 0.832 s after the swing start at level 1, and 0.651 s and 0.766 s after the swing start at level 15).
- With 1726, combat arts 1079 (`Hardhit`), 1080 (`Attacke`), 1078 (`Rundum`), 1084 (`Sweep`) and 1083 (`Hurl`) played slots 202, 211 (4 hits), 220, 144 and 201 (each blend 0.5, rate 1.0).
- With 1848 or 1738 alone in slot 12, `0x555300` attached each via `0x44C670` from `"Bone_weapon_02"` to `"Bone_weapon_02"` (mask `0x3F`), and `0x593320` played slot 17 in fight stance, slot 4 standing idle and slot 43 running (rate 1.3).
- A plain melee attack with 1848 played slot 94 (blend 0.25, rate 1.4), swinging with both hands and delivering one hit (0.565 s after the swing start).
- In 1738's idle and stance frames the axe shaft ran across both hands; in 1848's idle and stance frames the hammer hung on `Bone_weapon_02` on the left hand's side and swung with both hands in slot 94.

The claims it bears: docs/re/motions.md, "The Dwarf's two-handed weapons of kind 2".

## A rabbit's run wrapped by Granny's clock

**Seen** 2026-12-20 for #5810 under the driver (docs/03 §3.8), in a Seraphim's new game of the Ancaria campaign on bronze, the hero of the level 1 under the god mode.

- The driver's `spawn` made a hostile, immortal goblin of the type 76 and the level 1 two cells from the hero at 3236,2511, held still by its `hold` for 150 s.
- Traced: `granny.dll`'s control step at `0x100017B8`, after its wrap, reading the control, its clip time, its clip's length, its start, its speed, its loops and Granny's clock.
- The first probe ran there, 5,891 steps of 21 controls, of the lengths 1.18 s (13 of them), 1.02 (3), 1.78 (2), 3.58, 3.18 and 0.98.
- The hero went by the driver's `cell 3224,2496` and `go 3222,2494` to a rabbit of the type 516 (the id 1246), and the second probe ran there, 6,830 steps of 26 controls, with the lengths 0.38, 1.58, 0.78, 0.74, 0.9 and 1.86 besides.
- At every step of both the clip time was `fmod((clock − start)·speed, length)` to the last digit; 88 and 105 wraps were seen.
- The lengths were those of clips of the creatures about: the idles of the novices and the thieves (1.18), of the goblin (3.18), of a chicken (3.58) and of the rabbit (1.58), walks (1.02, 0.98), runs (0.74, 0.78; the Seraphim's 0.9) and strikes and hits (1.78).
- The control of 0.38 s, the length of no clip of the types about but the rabbits' `RABT_RUN_BH`, ran at the speed 1.625 with 10,000 loops, 175 steps in the frames 7,208 to 7,382 (the clock 130.479 to 133.445 s).
- It wrapped 12 times, every 0.234 s of the clock, each time between two frames in a row: the clip time before a wrap lay at 0.367 to 0.376 s, the one after it at 0.014 to 0.075 s.
- The original was ended by the driver's `exec quit`.

The claims it bears: docs/re/motions.md, "A looping clip's wrap".

## Blend-in slot +0x241 written and cleared at blend end

**Seen** 2026-12-05 for #4243 in the running original (the driver of #448, `load all-arts-daemon` at 4133,2657, 1100 and then 1103 made on a goblin warrior 76 held two cells off; `0x5934B1`, `0x594534`, `0x5945D8` and `0x5194EF` probed): each clip started with a blend wrote its slot into `+0x241`, by `0x5934B1` or, for the queued stances 1 and 14, by the queued start, and the store at `0x594534` cleared it about 0.2 s later for the blend of 0.2 s, the slot then in `+0x64` (the Daemon's 160 0.20 s after its start, 144 0.19 s after, and the goblin's own clips alike); `0x5945D8` was not reached.

The claims it bears: docs/re/motions.md, "Where the model lacks the slot".

## Ice druids' stances paced or left at 1.0 after effect-17 shots

**Seen** 2026-11-23 (the driver of #448; three ice druids of level 10 made hostile on open grass 5 cells from the Seraphim at 3283,2533 under the god mode, each with the driver's effect 17, shooting for about two minutes; probes at `0x593320`, `0x4F75F0`, `0x4F7710`, `0x413610`, the blend's end `0x5944C1`, the queued start `0x594BB1` and the shot's read `0x4DD855`, each with its caller): of 651 stances read in a shot, 284 looped in 0.5046 s and 367 in 0.656 s.
Each was started by its shot's end at the rate 1.0, and its blend ended 151 to 220 ms later (184 ms in most); the idle handler's search (returning to `0x54421C`) set the rate 1.3 through `0x4F75F0` 200 to 367 ms after the start for every fast stance, and 83 to 150 ms after it for every slow one, whose search set the stance blending out; no druid's clip started from the queue.
So the rule held for all 651, and #3303's 106 stances (48 fast) fit it by the times of their next decisions alone, which came 0.40 to 0.60 s after the shot's end for the fast ones and 0.30 to 0.52 s for the slow (**hypothesis** for that run, whose searches were not traced); the four runs between read the clips' starts alone, where both show the rate 1.0.

The claims it bears: docs/re/motions.md, "Where the model lacks the slot".

## Grave skeleton warrior swinging stand-in slot 84 with a dagger

**Seen** 2026-11-23 for #3314 (#3601; the driver of #448, the Dwarf at his start under the god mode, `script grab_21` making the skeleton warrior 32 with its dagger 1712 on his cell; `0x593320` traced for it, probes after the getter at `0x593392` with the slot asked and the getter's record, and in the hit's step at `0x4EA2A5` with the action's `+0x39`, the clip's length and what is left of it and the two fractions read; the strikes' resolution traced):
- each strike asked the slot 104 (79 + 5 × the dagger's kind 5) at the rate 1.4, its attack speed 140 over 100, blended over 0.25 for the first and 0.2 for those chained after, and the getter's record named the slot 84 as the clip it gave (its fifth word), `SKLW_ATTACK_1H_A` of 1.54 s, which played in 0.88 s (`GameSpeed` 1.25 times 1.4);
- the hit's step read the fractions 0.401854 and 0.508987, the record 0's, and not the clip's own 0.411168, and the length 0.88;
- every clip made one strike, not two: the step ran at each tick of the clip until the tick of its first hit and not after it, the next strike's clip being asked 0.18 to 0.23 s later; in the chained clips the first hit came at 0.511 of the clip, past both fractions, in the first one at 0.473, before the second, and no tick after it brought the second hit (the cause read 2026-11-24, **confirmed** by code and **seen** on an Amazon's own clip of two fractions: an NPC's attack action leaves its step at its first hit, docs/re/fight.md, "The second hit is the heroes' class's alone").
- So the skeleton warrior swings the stand-in at its attack speed and hits once a swing, at the first tick past 0.401854 of the clip; the chained swings came 0.63 to 0.65 s apart, longer where its stance played between two.

The claims it bears: docs/re/motions.md, "Where the model lacks the slot".

## Gargoyle and capital-gate rebels swinging stand-in slot 79

**Seen** 2026-11-25 (the driver of #448, the Seraphim of level 1 under the god mode; a probe after the getter at `0x593392` with the slot asked, the rate and the getter's record, the hit's step at `0x4EA2A5`, the events at `0x4EA3BC` and the NPC's leaving at `0x4E726C`, the strikes traced; each quest's entry and its function run by the driver's `script`):
- at the arena (3950,1704) the gargoyle 02 of level 34 with 1726 asked the slot 89 at the rate 1.4, and the getter's record named the slot 79, `GARG_ATTACK_BH_A`, which played in 0.789 s; the step read the record 0's 0.401854 and 0.508987, not the clip's own 0.429633, and hit at the first tick past the first, at 0.550 of the clip (0.4016 at the tick before), sending its event and leaving the step at once; it then took to the air (the slot 179), struck once more 0.77 s later in its flight through no step, and hovered over the hero for a minute without striking again;
- at the gate (2448,2190) the rebels of the type 653 of level 10, fighting the soldiers 296, asked the slot 84 at the rates 1.55 and 1.58, and the getter's record named the slot 79, `CITM_ATTACK_BH_A`, which played in 1.538 and 1.509 s; the step read 0.401854 and 0.508987, not the clip's own 0.282648 and 0.489268, and in each of three swings hit once, at the first tick past 0.401854 (0.434, 0.442 and 0.433 of the clip), sending its event and leaving at once.

The claims it bears: docs/re/motions.md, "Where the model lacks the slot".

## Way searches pacing the clip in play across creatures and hero

**Seen** 2026-11-23 (the run of docs/re/motions.md, "Where the model lacks the slot" above, the probes set for every creature):

- the ice druid's stance after its shots of the slot 164 (above): its idle handler's search, 669 of them, set the rate 1.3 on the stance in play or on the one blending out;
- the hero: the cursor's update tests the art of the right button at the cursor twice a frame (`cEngine_updateWorldCursor` calling `0x51D840` at `0x612E28`), and the launch test of an art on an enemy without a line of sight to it asks a way (`0x4F7710` at `0x51DDC5`, docs/re/arts.md, "The special weapon arts"); with the cursor at rest for some 54 s where the driver had clicked a druid standing among bushes (**hypothesis**: that druid the test's target), 5,516 such searches set the Seraphim's stance in play (the slot 15) to her pace's 1.32, about 100 a second, and none came after she was put elsewhere;
- the other creatures of the place, townsfolk and goblins, searched ways as their mover's order (`0x4F539E`, 539 times) or its search again (`0x4F642B`, 103) took them on, their walk's or run's play following in the same frame, so that no stand of theirs kept the pace's rate.

The claims it bears: docs/re/motions.md, "The rate of the clip in play".

## First clips of 21 spawned and loaded creatures

**Seen** 2026-11-28 (the driver of #448; `0x5930B0` and `0x593320` probed at their starts with the creature's id, type, `+0x64`, the caller and the arguments, and the branch's `rand() % 51` at `0x593229`):
- four creatures of the type 280 that the driver's `spawn` made took their first clip, the slot 1, from the standing action's start in one frame; seven that the hero's teleport into the sector 51,39 brought in (goblins 76, the type 516 of a fill and 271 of a dialogue) did so in one frame as well, and so did the hero at a new game (the slot 2) and four townsfolk of his start, in one frame;
- a townsperson of the type 690 at his start took its first from the moving action's order (the slot 28, blended over 0.125), after the play of an anim's slot 15 that its model lacked;
- two of the type 313 and a goblin 76 took theirs from the anim mode (the slots 104 and 79, the loops 1), at their beginning;
- one of the 21 took the random start: a hostile creature of the type 50, brought in fighting a townsperson, whose first clip was the stop's (the slot 1, its call at `0x54E778`), begun 0.06 s into its loop.

The claims it bears: docs/re/motions.md, "Where a clip starts in its loop".

## Walk and run start phase and +0x564 clock fraction

**Seen** 2026-11-28 (the driver of #448, `--mute`; the Daemon of level 1 and then the Gladiator of level 1 at their starts, each run about by the driver's `go` from his stance and from standing, the Daemon in 1094's form too; probes at `0x5983D7` reading each walker's id, its clip `+0x64`, the clock, the control's start, end and loops and the fraction kept `+0x564`, and the hero's `0x593320` traced):
- at each of 21,945 updates of a walker that followed another of the same clip (the hero, three townsfolk and the goblin walking about, 21,671 in the Daemon's game and 274 in the Gladiator's), the fraction kept was the clock over the clip's loop, within 0.0001;
- the hero's run started by `0x593320` at the blend 0.125, 10,000 loops and his pace's rate (1.3; 1.43 in the form), its control's start within a frame of the call, so that 0.1 s on the clip stood at 0.17 of its loop of 0.58 s (the Daemon's 40, 7 starts), at 0.19 of 0.53 s (the Gladiator's 40 and 41, 15 starts, 0.13 at 0.07 s) and at 0.047 to 0.055 of 2.14 s (the form's 148, 6 starts), while the clock's phase over those loops lay anywhere (0.02 to 0.94 for the runs, 0.59 to 0.79 for 148), and the townsfolk's and the goblin's walks and runs (the slots 27, 28 and 41) 0.07 to 0.1 s after their starts lay at 0.07 to 0.19 of their loops;
- at the first update after the call, 2 ms on, the clip in play was still the form's stance 145, the blend having not yet put 148 in its place.
So the 0.11, 0.67 and 0.90 at which 148 came in for #3934 (docs/re/arts.md, "The effects", 50) were the clock's phase, and the clip itself began at its start.

The claims it bears: docs/re/motions.md, "Where a clip starts in its loop".

## Granny control blend weights in 0x593320

**Seen** 2026-11-24 (#3637, Granny's controls probed at `0x100016E0`): the controls that the blends brought in held the start weight 0, the end weight 1.0 and the rise 0.15 to 0.2 s, and those blending out the start weight 1.0 and the end weight 0.

The claims it bears: docs/re/motions.md, "A clip over the clip in play".

## Layered hit-clip control in 0x593770

**Seen** 2026-11-24 (#3637, the probe at `0x100016E0`): its control held those values (the speed 3.75 for the rate 3.0, the weights 0.1 and 0.25), was the last of the list as it started, and was laid at each frame's step until the one that passed its end, 0.496 s after its start for the Seraphim and 0.483 s for a goblin warrior, and never after.

The claims it bears: docs/re/motions.md, "A clip over the clip in play".

## Fixed NPC attack slots for barbarian, warrior, dragon and fire ghoul

**Seen** 2026-11-27 for #3907 in the running original (the driver of #448, the hero under the god mode, each creature made hostile and immortal by the driver's `spawn`, `0x593320` traced for it and `0x546F80` with its return): the barbarian 315 and the warrior 689, both bare-handed (the class 0), struck with the slot 84 at the rate 1.4 (29 and 5 swings), where the table gives the class 0 the slot 79; the dragon 52 struck with 80 at 1.4 (14 swings); the fire ghoul 73 with 79 at 1.4 (4 swings), its 80 at the rate 1.0 being its fireball's clip of the melee's state 9 (`0x50`, docs/re/effects.md, "The dragons' fire").

The claims it bears: docs/re/motions.md, "The other cases".

## Hero-specific stances and 4-in-5 attack slot selection

**Seen** 2026-11-27 for #3907 (the driver of #448, each hero's new game under the god mode, the weapons put in hand by the driver's `wear`; `0x593320` traced for the hero, `0x5467A0` and `0x546F80` with their returns):
- the Gladiator holding the two-handed 1726 (the class 2), his look finding no hostile, stood in the slot 16 and walked in 42, back in 16 as he stopped;
- the Vampiress by day stood in the slot 1 holding the sword 1729 (the class 1) or 1726 (the class 2), each beside the shield 1207, and, a shield in either hand (the class 0), took the slot 15 within a second of a goblin made three cells off;
- of 36 strikes of the Daemon bare-handed, 28 played 79 and 8 played 80, the two slots of the class 0 that her model fills; of 24 of the Gladiator holding 1726, 16 played 89 and 8 played 90: 44 of 60 the class's first, within the spread of four in five.

The claims it bears: docs/re/motions.md, "The heroes' own cases".

## Dwarf stand-in attack strikes with two-handed weapon and dagger

**Seen** 2026-11-27 for #3918 (the driver of #448, the Dwarf's new game under the god mode at his start, a goblin warrior 76 made hostile and immortal three cells off and struck by clicks; `0x593320` traced for the hero, a probe after the getter at `0x593392` with the slot asked and the getter's record, `0x546F80` with its return, the strikes traced):
- holding the two-handed 1726 (the class 2), each of 8 strikes asked the slot 89, which his model lacks, at the rate 0.65 and the blend 0.25, and the getter's record named the slot 84, `DWAR_ATTACK_1H_A` (1.18 s, played in 1.45 s); each made two hits, 0.649 to 0.683 s and 0.750 to 0.799 s after its start, the first ticks past 0.401854 and 0.508987 of the clip (0.584 s and 0.739 s), where the clip's own record has one at 0.655391 (0.952 s);
- holding the dagger 1712 (the class 5), each of 5 strikes asked the slot 104, which his model lacks, at the rate 1.0, and the getter's record named the slot 84 again (played in 0.944 s), its two hits 0.417 to 0.434 s and 0.516 to 0.550 s after its start, the first ticks past the record 0's 0.379 s and 0.480 s, where the clip's own would hit once at 0.619 s;
- between the strikes he stood in his class's stance, 16 and 19, which his model fills.

The claims it bears: docs/re/motions.md, "The heroes' own cases".

## Daemon in 1094's form: standing, walking, striking and ending

**Seen** 2026-11-27 for #3907 (the driver of #448, the Daemon of level 1 under the god mode, 1094 learnt to the level 2 and made on herself by the driver's `arts make`, `0x593320` and `0x582D50` traced):
her slot 150 at the blend 0.5, and 0.92 to 0.98 s later, as the effects of 31 s came, her form's standing slot by the same player at the blend 0.5, played once, over 150 before its end: 145 bare-handed, 146 holding the two-handed 1726 (the class 2);
walking, 148 (149 with the class 2) at the blend 0.125, looped, at her pace's 1.45; every strike at a goblin 147 (8 of 8), with 145 (146) between; at the form's end her own idle (the slot 1, or 3 holding the class 2) or her stance (14, or 16) at the blend 0.15.

The claims it bears: docs/re/motions.md, "The Daemon's form".

## Peaceful NPCs entering and leaving fight stance by hero's hostile list

**Seen** 2026-10-25 (#227, check 4), the slot traced at `0x5467A0` for one creature:
- a peaceful Amazon (316, whose model has the slots 14 to 26) with empty hands stood in slot 1 and took slot 14 within 0.6 s of a goblin spawned within 550 of the hero;
- with that goblin killed, the next hostile the hero's look found lay at 990, and she went back to slot 1 within 0.6 s;
- at the Wood Elf's start, the dark elf 693 (319, holding class 1) stood in slot 2 with the nearest wolf at 653, and took slot 15 as a goblin was spawned near;
- the soldiers' model has only the slot 21 of the stances, so the guards holding class 1 keep their standing slot (the guard 23: slot 1, its attacks 84).
The start of the process, when the first value is 0, and a kill that leaves no other hostile in the look's range were not caught: the hero's first look fills the list within 0.3 s, and the start's sectors have hostiles in range.

The claims it bears: docs/re/motions.md, "The fight stance".

## Vampiress by day in fight stance 15 beside a held goblin

**Seen** 2026-12-05 for #4222 (the Vampiress by day at 4133,2657 with a sword and a shield in her hands, a goblin warrior spawned hostile two cells off and held by the driver's `hold`): the held goblin was listed by her look as any hostile, her bit `0x8000` set at each look (`0x547E6B`), and `0x5467A0` gave her the slot 15 throughout, her stance standing with the sword lowered and the shield at her side, which the comparison of #4222 had taken for a peaceful stance.

The claims it bears: docs/re/motions.md, "The fight stance".

## Ice druid's walk, run and stance clip rates

**Seen** 2026-11-22 for #3315 under the driver: an ice druid 141 played its walk and run slots 27, 31, 40 and 44 at the rate 1.3 from `0x4F553C`, and its stances 14 and 18 at the rate 1.0 from the standing action and the shot's end, with its time factor 1.

The claims it bears: docs/re/motions.md, "Where the model lacks the slot".

## Priestess 311 casting with lacking slot 157

**Seen** 2026-11-22 under the driver: a priestess 311 of level 10 hostile to the Vampiress asked the slot 157 at the blend 0.2 and the rate 1.2, from `0x521C14`, three times, and each time `0x521D60` answered 100 about 0.1 s later, her run 40 or her stand 1 in play.

The claims it bears: docs/re/motions.md, "Where the model lacks the slot".
