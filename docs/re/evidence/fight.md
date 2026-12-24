# The evidence of docs/re/fight.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The animals' foe: a rabbit and the item 7203

**Seen** 2026-11-22 under the driver of #448 (a Seraphim's new game at 3250,2500): a rabbit 516 of the side 6 made beside her was peaceful to her (the driver's `creatures`, which asks `0x549000`); with the item 7203 put into her hand (`wear 7203`, the slot 13) the same rabbit and the fills' rabbits about her were hostile to her, and a creature of the side 3 beside them peaceful as before.

The claims it bears: docs/re/fight.md, "Sides".

## A ridden horse's side: arrows and spells at a rider across a sector's border

**Seen** again 2026-11-23 for #3083 with the god mode off (docs/re/horses.md, "What strikes a ridden horse"): the arrows of a fill's archers struck the rider himself in the sector where he mounted (37 strikes) and through his horse after he rode across a sector's border (37 strikes, hits of 131 to 145), the spells' hits of three orc shamans struck him twice in his mount's sector, once himself and once through the horse, and the horse's health never fell until a lethal blow felled it in his place.

The claims it bears: docs/re/fight.md, "Sides".

## The decision's tick: the melee's updates traced

**Seen** 2026-12-05 in the traces of #4300 (re-read for #4306; each update of the creatures logged at its entry and its return): goblin warriors 76 striking the hero about 4133,2657 ended 22 strikes, each taking the sub-state 6 in the update that ended it, deciding at the next (4.2) and striking at the one after, every time; a goblin of a group about 3140,2744 whose walk in the sub-state 6 ended decided at the next update (4.1) and walked at the one after (4.2, the moving action); the guard 23, deciding as it strolled, stood in that update (4.1, the action 0.1) and walked at the next (docs/re/ai.md, "The ticks before a fight acts"); an archer of the garrison of 52,39 sent to melee from its sub-state 1 decided its melee at its next update and struck at the one after (docs/re/fight.md, "The tick between the decision and the move").

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## The dodge: ghosts at the Seraphim

**Seen** 2026-12-10 for #4423 in the running original under the driver of #448.
The setup: the Seraphim's new game on bronze, `god on`, `level 5`, `cell 3190,2512` on open grass; ghosts 46 spawned hostile and immortal, one of the level 1 at +3,+0, then one of the level 3 at +0,+3 and one of the level 4 at +0,−3, which struck her for some 5 minutes as she stood.
The probes: `0x4E0C93` with the creature's id, its sub-state `+0xFE`, its word `+0x25D` and the decision's distance; `0x4E0CB0`; `0x4E0D24` with the two levels; `0x4E0DC2` with the two places; `0x4E0E12` and `0x4E0E50` with each axis's offset and `k`; `0x4E1510`; the strike's end `0x4E81EB`.
From the fourth minute also the stop `0x54E6D0` with its return, and the move's branch without a way `0x4F562E`.

- each of the 283 strikes' ends was followed by a decision of the sub-state 6 at the next update, 0.1 s on, 100 to 129 from her; the flip ran at every one, the word reading 0 at each ghost's first and 1 and 0 in turn after, over 45, 82 and 156 decisions;
- the ghosts of the levels 1 and 3 took the levels' test at each decision that read 0 and dodged at each, 23 and 41 dodges; the ghost of the level 4 took the test at its 78 and never dodged;
- the 128 `k`s were 1 to 5 (32, 20, 25, 24 and 27 of each), and each point lay at `here + k·(here − target)` along each axis: from (171310, 134880), her place (171220, 134834), `k` 1 and 4 gave (171400, 135064);
- 47 of the 49 walks that ended in the sub-state 3 ended on their points, walks of 106 to 532 units in 0.57 to 1.93 s; two of the level-3 ghost ended 84 and 52 short after 3.6 and 3.1 s; at each of the 49 the decision that came 0.1 s later was of the sub-state 0 and read the word 1;
- of the 19 dodges after the stop's probe was set, 13 ended so and 6 by the walk's step, the stop returning to `0x5964B0` and the ghost in the AI's state 0; the level-3 ghost decided again from its sub-state 0 0.17 to 0.40 s after each of its five, the level-1 ghost not in the 47 s that followed its one; the move's branch without a way was not reached;
- an earlier walk of the level-1 ghost, its point on a stone's cell that may not be walked (3201,2519), never ended in the sub-state 3: the ghost stood after in the AI's state 0 with no target, walking, and fought her again later.

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## Stepping off its target: goblins under the Vampiress's dash

**Seen** 2026-12-04 in the running original (the driver of #448; the Vampiress's new game, `arts learn 1028`, `cell 4133,2657`, `god on`, `time 12:00`, a goblin warrior 76 of level 1 spawned hostile at −2,+2, then from the same save one at +2,−2, `arts ready` and `arts make 1028` on it; its states polled every 0.1 s, and probes at `0x4E1EB5`, `0x4E1F09`, `0x4E4677`, `0x4E4474` and `0x4E46C0` reading the goblin's place and the target's in world units):
- 1028 put her on the goblin's own place, (221746, 142696) both; the goblin, striking her, ended its strike, and its states went 4.6, 4.1 and 4.2 a tick apart, 0.3 to 0.5 s after the order in the first run and 0.6 to 0.8 s in the second;
- at the tick of 4.2 the roll gave 123 degrees in the first run, the point (221691, 142779), 100 from its place at that angle, and 338 degrees in the second from (221907, 142536), the point (221999, 142498); the issue's run of the same commands had its goblin step along the world's −y;
- the goblin then went 33 to 43 units a tick along that line, steered to the mirrored point at each of the next two ticks (`0x4E4677`), 33 and 67 from her, and struck at the third (`0x4E46C0`), 109 and 101 from her in the two runs; so its bound `R − 15` lay between 80 and 100, 85 for its `R` of 100, as the step's 100 gives it, and as the first goblin steered by the mirror at 79 from her before the dash shows;
- before the dash, the first goblin coming on stepped back from 75 to the point 100 from its place away from her, (221773, 142669) to (221703, 142739) (`0x4E1F09`), as the line gives it;
- the Vampiress, from the same save, clicking a third goblin held by the driver's `hold` 60 from her went 4.0, 4.1 and 4.2 a tick apart, her class's test answering 1 at `0x4E1E31`, without a move.

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## The heroes' class's push: the Vampiress and a creature of the type 1

**Seen** 2026-12-04 for #4156 in the running original (the driver of #448; the save `all-arts-vampiress`, the Vampiress of level 1 at 4144,2655 at 12:00 under the god mode; probes of the push `0x4E4589`, the band's strike `0x4E46C0`, the event 4's case `0x52EE60` and its turn `0x52F0AC`, the state 2's walk `0x4EE26A`, the moving action's order `0x4F5158` and its walk backwards `0x4F4F8D`, reading places in world units):
- her push: a goblin warrior 76 of level 1 made hostile 3 cells off, both sped up by the driver's effect 28 of 4 so that they ran at each other, and her click on it; at 44 from it (her `R − 15` 85, `R + 45` 145) she sent it the event 4 of the mode 1 and the walk's mode 17 to the point 85 from her along the line through it, (222248, 142340) from her (222307, 142399), each part of the offset −59, −31·85/44 cut toward 0; the goblin, in its melee (the AI's state 4) and moving, took the state 2's walk in that tick with the walk's mode 17 and walked backwards, the bit `0x800` set at each of its three ticks; her blow came 0.33 s after the push and missed, and the goblin struck at her again 1.4 s later from a cell back;
- pushed: a creature of the type 1, of the heroes' class, made hostile 1 to 5 cells off and sped up so, came at her and pushed her in four runs, at 44 to 63 from her (its `R − 15` 70, `R + 15` 100); its point lay 6 to 26 from her along each axis, and she, standing (the action 0) or striking (the action 3), only turned (`0x52F0AC`); in some 20 runs where she walked past it or into it, no push found her moving, the creature catching her only as she stood;
- her own clicks on the ground came as the event 4 of the sender 0, the mode 2 and the walk's mode 0, the state 2's walk in the same tick and the moving action's order with her gait 2 (`+0x1F8`), a run.

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## The step's counters: goblins at the Mage

**Seen** 2026-12-07 for #4401 in the running original (the driver of #448; the save `all-arts-mage`, `god on`, `cell 4133,2657`, `time 12:00`; three goblin warriors 76 of level 1 spawned hostile at +5,+0, −4,+4 and +0,−6, which fought the Mage, and the Mage walked 4 cells off and back five times by `go`; probes at `0x4E4404`, `0x4E4423`, `0x4E451B`, `0x4E4677`, `0x4E46C0`, `0x4E478E` and `0x4E070F`, then `0x4E4953`, `0x4F5B85`, `0x4E81EB`, `0x4E831E` and `0x4E13C4` too, reading the creature's id, its four bytes from `+0x128`, the tick's distance to its target and the band's bounds, and places in world units; the Mage's band 115 to 145 against a goblin):
- each tick of a come-on beyond 145 raised `+0x12A` by 1 (`0x4E478E`), as a goblin from 230, 190 and 156 off to 3, striking in the band at 116; the Mage's own rose so as she came on at a goblin;
- the counters lived through the strikes: a goblin's `+0x12A` of 4 after its band strike went on from 4 at its next come-on 13 s later, and a `+0x12B` of 1 that a mirror had left stayed through some 80 s of strikes, its next come-on taking the branch at its second tick;
- the mirror (`0x4E4677`) came at 61 to 111 off, a tick's step of 34 to 40 units carrying a goblin through the band or the Mage walking into it; a goblin whose `+0x12A` the sub-state 0 had just cleared was mirrored twice running, its `+0x12B` 1 then 2, and struck in the band at 133;
- the branch's point lay 130 from the Mage on the line through the goblin: (221933, 142545) for a goblin at (221921, 142537) and the Mage at (222041, 142616), 144 apart, as `target + ⌊260·dx/2⌋/d` gives it; the bit `0x800`, read at the next tick, had been set at 92 to 144 off and cleared at 151 to 269;
- nine episodes began from a lesser counter of 1, after a mirror or with a counter left from one; in each the branch steered three ticks in all, some split by a walk that ended and a strike where the goblin stood (`0x4E4953`), and the next moving tick struck at once (`0x4E4423`), the counters then 0;
- those strikes came at 94, 102, 110, 112, 131, 153, 157, 161 and 166 off; the four nearer than 115 were followed at the next update by the melee's sub-state 0 (`0x4E070F`) and no strike's end, the goblin striking again two to four ticks later; the five others took no sub-state 0, and the three whose ends were probed ended as strikes 74 to 76 frames later (`0x4E81EB`);
- walks to the point ended on it (a goblin standing at the point, 130 off, then striking there) and 2 from it (`0x4F5B85`, the stop distance 20), at the branch's first tick on a walk that a decision had ordered; four goblins that the branch first steered a tick after the mirror, 2, 4, 10 and 14 from their new point, went on a step of 34 to 42 units past it before the next tick's branch turned them forward again.

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## Where a creature that comes on stops: goblins at the Mage

**Seen** 2026-12-04 in the running original (the driver of #448; the save `all-arts-mage`, the Mage at 4133,2657 at 12:00, a goblin warrior 76 of level 1 spawned hostile at −2,+2 six times; probes of the come-on `0x4E20C5`, of the moving test `0x4E4552` and of the strike `0x4E46C0`): every goblin came on from (−107, +107) of her, 151 off, and one tick later, 6 or 7 frames, stood in the band and struck at once: the five that ran had stepped 19 units along each axis, to (−88, +88), 124 off (124.5), and the one that walked 11, to (−96, +96), 136 off (135.8); its `R + 15` was 145, `R` 130.

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## The strike's end and its chain: a goblin's strikes at the Seraphim

**Seen** 2026-10-22 for #466 in the original frame by frame under the driver of #448: the AI's state 4 between two strikes stepped about every 0.1 s, the sub-state 6 for 6 or 7 frames and the sub-state 2 for 6 or 7, then the strike.
Observed with a goblin warrior of level 1 at the Seraphim standing 119.5 off (`R + 30` 145): the halves 38 to 40 frames each, the hit 633 to 733 ms into the strike; a chained strike 77 to 82 frames after the last one's start, one through the AI 89 to 93; 15 of 47 strikes chained (about the one in four), 1.49 s apart on average over 77 strikes.

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## A hero's strike: a click in mid-strike and a Ctrl click on the ground

**Seen** 2026-11-23 for #3568 under the driver of #448, the Mage of "A hero's chain: the Mage's runs" below with a sword in his hand: a click 0.4 s into a Mage's strike with a sword, before its hit, waited at eight ticks (`0x53AC2A`) and reached no decision; a Ctrl click on the ground raised the chain to 1.1 in a strike's first half, and the landing in the same tick set it to 1.0; so a hero's strikes stay at 1.0.

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## The second hit: an Amazon's, goblins' and a skeleton warrior's swings

**Seen** 2026-11-24 (the driver of #448, the Seraphim of level 1 at 3250,2620 under the god mode; an immortal Amazon 316 of level 1 made hostile two cells off with empty hands, whose model's one bare-handed attack `AMAZ_ATTACK_BH_A` carries the fractions 0.238929 and 0.449757; the step probed at `0x4EA2A5` with the block's `+0x38`, the clip's length, what was left of it and the two fractions it read, the NPC's leaving probed at `0x4E726C`, the strikes traced): in each of 8 swings the step read both fractions and ran at each tick until the first past 0.2389 (0.21 of the clip played at the tick before, 0.31 to 0.33 at the hit), the strike and the leaving came in that tick, and no step ran again before the next swing's clip; goblin warriors 76 beside her, of one fraction, did the same.
- **Seen** 2026-11-23 for #3314, so explained: a grave's skeleton warrior with a dagger, swinging the stand-in timed by the record 0 (a second fraction of 0.508987), hit once a swing, its step not run again after the first hit before its next swing (docs/re/motions.md, "Where the model lacks the slot").

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## The hero's defence: Shift held among four foes

**Seen** 2026-11-22 under the driver of #448 (a Seraphim of level 1, the item 7203 in her hand, in the god mode among four hostile creatures that struck her; Shift held for 600 frames by the driver's `key`, probes at `0x546452` and `0x56B998`, the hit chance's calls traced): the clip's start was reached every 95 to 99 frames, 1.6 s, for as long as the key was held, her arm raised before her in the frames.
The strikes at her met `D` 24.4 before the key and 195.2, eight times it, while the clip was in play, a goblin's chance to hit her of `A` 14.3 falling from 0.370 to 0.068; a hit that landed then met her four resistances at 31.05, 3.54, 3.05 and 3.51, twice the 15.53, 1.77, 1.52 and 1.75 of the hits before.
The strikes resolved 0.10 to 0.23 s after a clip's start met the plain 24.4, and those at the start's own frame and from 0.35 s after it the 195.2: a gap of about a quarter of a second in each 1.6 s (**hypothesis** for its cause: the standing clip comes into play between two defending clips, and the slot in play is the defending one again only once the blend to the new clip ends, docs/re/motions.md, "Where the model lacks the slot").

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## The hero's defence: Shift among a town's children

**Seen** 2026-11-23 for #3150 in the running original: the Seraphim among a town's children played her defending clip (the slot 54, from the ordered clip's start `0x544C39`, at the blend 0.25 and the rate 1.54) one tick after the stance that the same run gave her, after 6 of the 7 shoos that left her a run before the look, and her standing slot 2 some 0.83 to 0.88 s after it, the clip of 1.94 s played at 1.25 · 1.54 and ended 0.2 s before its end.

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## From a shot's end to the next: the druid's and the soldier's ticks

**Seen** 2026-11-21 for #3303 under the driver of #448, its probes of `0x542B20`, `sdk_WAKE`, `0x547070`, `0x4E0300`, `0x4DBFC0` and `0x4DCB80` on an ice druid, a soldier 279 and four thieves 304: the next shot came 0.20 to 0.45 s after the last one's end, the median 0.23 s, over 140 shots of the soldier, and 0.30 to 0.67 s, the median 0.43 s, over 182 of the druid.
The druid's ticks were **seen** one by one 2026-11-23 for #3572 (the look one to three ticks after the end in 356 shots, its idle handler's search in the look's tick, the state 8 at the next and the shot at the one after in 355, docs/re/fight.md, "The archers"), the archer's one tick from the look to the shot by code alone, which the soldier's two to four ticks fit.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## The shots' chain: thieves of a fill, a soldier and druids

**Seen** 2026-11-21 for #3303 under the driver of #448: four thieves 304 of a fill, about 15 cells from the hero, took the state 8 once in each shot and shot 0.1 faster each time, their rate from 1.4 to 2.38; a soldier 279 of a fill 6 cells off shot 140 times at the rate 1.4, and three ice druids made by the driver 300 times at theirs, the chain 1 (**hypothesis**: the thieves' group's alarm sent them, docs/re/fight.md, "The shots' chain").

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## The tick between the decision and the move: the garrison's archers

**Seen** 2026-12-05 in the trace of #4300 (re-read for #4306; the garrison of 52,39, the Gladiator at 3365,2530 under the god mode and a goblin warrior 76 spawned hostile and immortal at 3380,2531, each update of the archers of the type 288 logged at its entry and its return): 13 decisions of four archers took the sub-state 1.
- Of the 9 taken standing, 8 walked at the archer's next update (5 walking backwards, the bit `0x800` set, as a back off walks in one case of two, and 3 at a run), and one, the archer 32, went to melee there, decided its melee at the update after (4.2) and struck at the one after that (the action 3).
- The 4 taken as their archers strolled were walking at the next update, the stroll's action going on; the archer 34 walked on along its stroll's line for five updates in the sub-state 1, and walked off at the first update whose action was no longer the move, as a back off waits for it.
- The archer 32, backing off at a run from its decision's next update, shot two updates after its back off began, still moving, its distance past 300 by then as the shot of a moving creature in the sub-state 1 wants (by code; its target's place was not logged).

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A rider at range: the runs at 48,22

**Seen** 2026-12-05 for #4310 under the driver of #448, the runs that the entries below share: the fill of 48,22, seven black riders of the level 27, two of them with the bow, about the Seraphim under the god mode at 3103,1461 and then put at 3110,1471; each update of the riders and their horses logged with the state 8's branches, `0x4D4B70`'s answer, the idle take-up (`0x5442A9`) and the horse's wake (`0x5444AC`).

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A rider at range: its decisions

**Seen** in the runs of "A rider at range: the runs at 48,22" above: the riders 313 and 593 from the hero shot in their decisions' updates, 29 shots each in 25 s, and never reached the sub-state 1; the rider 705 away took the sub-state 1 at each of its 31 decisions, `0x4D4B70` answering 0, the hero not striking it.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A rider at range: its sub-state 1

**Seen** in the runs of "A rider at range: the runs at 48,22" above, at 705: at the update after each decision the rider's test was reached with that distance and the shot followed in that update; not seen: a shot cutting a come-on, the give-up, and a rider nearer than 250.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A rider at range: its horse's gait in the come-on

**Seen** in the runs of "A rider at range: the runs at 48,22" above, in each tick: the rider's update came before its horse's; the horse entered its update with its rider's gait 0, which the handoff copies, and left it with the gait 2 that its bend writes (`0x4F4C4D`); the bend's points were not logged (docs/re/fight.md, "Its place while it fights" for the come-on seen).

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A rider at range: its horse standing between its shots

**Seen** in the runs of "A rider at range: the runs at 48,22" above: the horses of the riders shooting from 313, 593 and 705 stood at one place through all their updates (230 in 25 s, 279 in 30 s), their action 0 and their gait 2.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A rider at range: its horse's wake

**Seen** in the runs of "A rider at range: the runs at 48,22" above: the rider's update came first, the shot ended in it (its action 0), its horse woke it in the same tick, its idle handler took the hero up at the next and it decided at the one after, shooting there from 313 and 593 (eight ticks from a shot's order to the next) and at the tick after from 705 (nine).

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A rider at range: its shot of six ticks

**Seen** 2026-12-05 for #4315 (the driver of #448; the fill of 48,22, its riders of the level 26, about the Seraphim of the level 27 under the god mode at 3103,1461, the rider 1195 with the bow shooting at the hero's hired archer 1546, 269 from it; each update of the riders logged with the calls of `0x593320`, the sub-state 1's entry `0x4DD5BD` and its read of the clip `0x4DD8DF`, the sub-state 2's store `0x4DF099`, the end `0x4DFD47`, the blend's end in `0x5941A0` and the arrows' start `0x5BD2D0`): 19 shots alike, each asking the slot 195 at the blend 0.25 and the rate 2.8, its stats' attack speed 140 doubled, the blend over 68 to 85 ms after the order on the render's frame, the clip 0.5619 s long on Granny's clock (its start the order's moment), the share of the clip read at the four ticks after the order 0.18 to 0.24, 0.36 to 0.48, 0.53 to 0.68 and 0.71 to 0.83, the arrow at the fourth, the sub-state 2 at the fifth, the end at the sixth, the take-up at the seventh, and the next shot at the eighth, every one of the 18 gaps eight ticks; its chain stayed 1.0.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A rider at range: its come-on from where it last stood idle

**Seen** in the runs of "A rider at range: the runs at 48,22" above: the hero put 1,080 from where the rider 1053 had last stood idle, the rider ordered the come-on at each of its 279 updates in 30 s, the rider's test reached with 1,080 each time, and never shot; its place never moved.
Its horse rode back and forth on that side of the hero, 483 to 835 from it at some 39 units a tick, for 12 s, and then stood 539 from it in its moving action's sub-state 2 to the run's end, each come-on ordered anew keeping that sub-state (`0x4DC7DC`–`0x4DC7E5`).

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A player's follower at range: the hired archers of 52,39

**Seen** 2026-12-05 for #4309 under the driver of #448, the runs that the entries below share: the garrison of 52,39's archers 30 and 32 of the type 288, hired by the driver's `hire` as `SetNPCState`'s `0x4B` hires, against goblin warriors 76 made hostile and immortal, the Seraphim under the god mode on the meadow about 3300,2585; each update of the follower logged with the state 8's branches, `0x4D4B70`'s answer, the events `0x100` (`0x52FB25`), the strikes' tails (`0x535C4B`) and its arrows' flights (`0x5BB010`), and the strikes traced; six runs, 80 shots.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A player's follower at range: no switch to melee

**Seen** in the runs of "A player's follower at range: the hired archers of 52,39" above: `0x4D4B70` answered 0 at each of the follower's 67 decisions, 14 of them while its target struck it from beside it (112 to 133 away), where an archer of no master goes to melee in one case of two; it shot in its decision's update from 557, 499, 436, 435, 368, 333 and 305.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A player's follower at range: its shots' distances

**Seen** in the runs of "A player's follower at range: the hired archers of 52,39" above: its 80 shots came from 55 to 1,474 from its target, from where it stood or walked, and not one back off, come-on or going round was ordered.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A player's follower at range: its shots cutting its walk

**Seen** in the runs of "A player's follower at range: the hired archers of 52,39" above: walking round a copse after its master, it decided as it walked and shot so eight times, each shot stopping its walk.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A player's follower at range: how far its shots went

**Seen** in the runs of "A player's follower at range: the hired archers of 52,39" above:
- Its shots from 1,136 and 1,457 sent it back to the state 8's sub-state 0 as they started, and the decision of the next update left it in the state 0.
- The arrows of its shots from 1,457 and 1,390, nearly up the screen, flew their 1.5 s, 1,221 along their lines, and ended 150 short of the goblin, striking nothing; from 1,303 its arrow reached the goblin and struck it.
- Standing below a copse whose cells may not be walked on, and then walking round it after its master, it shot eight times from 1,136 down to 194 with no straight line: each arrow ended at the copse after 29 to 391, and none struck; its ninth, from 116 with a straight line, struck.
- In another run, walking up from a road past a rock and bushes, its 14 shots from 1,474 down to 557 struck nothing, the first three beyond the arrow's reach (the arrows not logged; **hypothesis** for the others: cells on the way that may not be walked on), and every shot from 499 on struck.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A player's follower at range: what ends its fight

**Seen** in the runs of "A player's follower at range: the hired archers of 52,39" above:
- Each of its 80 shots left it in the AI's state 0.
- In its band it stood, and the event that sent it again, its foe's strike at it (the tail) or its foe's alert as the foe came at its master (the event `0x100`), came in the end's own tick or up to five ticks after it, once 26.
- Outside its band, its master not fighting, its idle handler gave it the state 2 at the tick after the end and its behaviour walked it after its master, until its foe's alert at the master sent it again, in the end's own tick or up to twelve ticks after it, its decision taken as it walked.
- Released 1,563 from its master, it was put some 530 from it at once, 1,024 over the zoom 2 (docs/re/ai.md, "Put near the master").
- Not caught: its behaviour taking its fighting master's target, the one run with the hero fighting finding the follower in its band under its own foe's blows.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A hero's chain: the Mage's runs

**Seen** 2026-11-23 for #3568 under the driver of #448, the runs that the entries below share: the Mage of a new game in the god mode at 3283,2533, a long bow 1733 and a kite shield 1200 in his hands, shooting at an immortal goblin warrior 76 a few cells off; probes at the field's reads `0x4DCCFD`, `0x4DF18D` and `0x4E5067`, its raises `0x4DF2AA`, `0x4DC51A` and `0x4E14AD`, its stores `0x4DC5B5`, `0x4E1443`, `0x4E14EF`, `0x4E7230` and `0x4E8513`, and the state 1's tests `0x53AB5A`, `0x53AB68` and `0x53AC2A`.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A hero's chain: a hold's goings on

**Seen** in the runs of "A hero's chain: the Mage's runs" above: a hold from 1.0 rose by 0.1 at each going on to 1.5000001 and stayed there.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A hero's chain: a click in mid-shot

**Seen** in the runs of "A hero's chain: the Mage's runs" above: a click 0.4 s into a shot found the action 5 at nine ticks running (`0x53AB5A`), reached no raise, and the shot ended unheld; the state 8 came at the next tick and the new shot 0.33 s after the end, at the chain 1.5000001 as before; a Ctrl click on the goblin did the same.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A hero's chain: Ctrl clicks on the ground and their arrows

**Seen** in the runs of "A hero's chain: the Mage's runs" above: at 1.5000001 such a click 0.6 s into a shot reached the raise, and the shot went on at 1.6000001, its target no object, the button up, and then ended; the next click's shot started at 1.6000001, a Ctrl click on the ground raised it to 1.70000017, and one more, whose press and release fell in two ticks and so reached the decision twice, raised nothing and made the shot go on once more.
**Where its arrows fly, seen** 2026-11-23 for #3577 (#3601; the driver of #448, the Seraphim of level 1 at 3283,2533 under the god mode with a long bow 1733, immortal goblin warriors 76 striking her from two cells off, the Ctrl clicks on the ground 6 cells west of her, at 3277,2533, and 6 north, at 3283,2527, timed from the shot's start in the log; a probe in the arrow's start at `0x5BD41B` reading its place, its direction, its target's word `+0x204` and its shooter):
- the decision's new target is the order's word, the clicked point's world `x` (175,890 and 176,211 for the two clicks, within the cells 3277 and 3283 at 53.66563 a cell), and the arrow's direction is the unit line from the shooter's hand to the click's point: every arrow of such a shot left at (−0.7093, −0.7049) toward the first point and (0.7071, −0.7071) toward the second, whatever the creature shot at before, and struck nothing;
- a Ctrl click 0.15 s into a shot at a goblin, before its arrow, sent that shot's own arrow (0.33 s into it) and the going on's (0.77 s later) to the point;
- a Ctrl click 0.45 s into a shot at a goblin, after its arrow had flown to the goblin, made the shot go on without a new clip, and the going on's arrow, 0.75 s after the first, flew to the point;
- a Ctrl click after the shot's end started a new shot at the point;
- in all, the shots and their goings on played at the chain 1.7 (the rate 2.159, 1.27 × 1.7) once it had been raised so.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A hero's chain: a strike's reset

**Seen** in the runs of "A hero's chain: the Mage's runs" above: with a sword 1753 put in the bow's place at the chain 1.70000017, the first click on the goblin set it to 1.0 at the decision and the strike started at 1.0; with the bow back, the next shot started at 1.0.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A hero's chain: what keeps it

**Seen** in the runs of "A hero's chain: the Mage's runs" above: single clicks' shots started at 1.5000001, 1.6000001 and 1.70000017 as the chain stood; at 1.70000017 after a walk of six cells away and back, after the target was killed and another shot at, and after two casts of the spell 5, whose clip (the slot 155) played at the cast's own rate 1.2 with no chain; at 1.5000001 after a save and its load.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## A hero's chain: a hold's first shots

**Seen** in the runs of "A hero's chain: the Mage's runs" above: a hold released after the going on that raised the chain to 1.4000001 left it so; the next hold's first shot started at 1.4000001 and its first going on took its speed at 1.4000001 and raised the chain to 1.5000001, the later ones at 1.5000001.
So were the two first shots of #3563's second hold, "at the chain 1.5 but for its first two shots" (docs/re/movement.md, "The motions' own factors"): its first hold had left the chain at 1.4, which it still was after the hero had stood some 70 s with the goblin striking at him, and the chain was still 1.5 at the shots of a crossbow put into his hand after.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## The containers made again: the records of a new game counted

**Seen** 2026-11-09 for #2292 in the running original: a trace of `0x4946C8` in the Seraphim's new game counted 1,881 records.

The claims it bears: docs/re/fight.md, "Doors in the way".

## Doors in the way: a goblin at the merchant's door of 50,40

**Seen** 2026-10-25 (#227, check 28) at the merchant's door of 50,40, the hero inside on the building's floor and a goblin warrior outside:
- with the door closed and unmarked, as it starts, the goblin searched every 0.3 s and found none, staying idle;
- with the door opened and closed again by the hero, the goblin walked to its outer point (the AI's state 1, the door its target) and the door opened;
- it then stayed outside, since no straight line leads from the ground to a hero on the building's floor, and an open door is no candidate.
The hero's door, open, stayed open for two minutes at dusk while the townsfolk inside walked through its cell, where an unmarked door that a passer-by had opened was closed again within 0.5 s.

The claims it bears: docs/re/fight.md, "Doors in the way".

## The hero's click: the walks to the door 1383 of 58,1

**Seen** 2026-11-26 for #3831 under the driver of #448: the Seraphim in the dungeon hall of 58,1, the door 1383 of the type 5700 at 3724,88, its trigger 4225 on the cells 3723,88 and 3724,88, the one way into the kitchen of the rows 78 to 87; probes at `0x53A3C7`, where the point is taken, and at `0x53BF09`, as the event goes, with traces of `0x4F7710` and of the trigger's set and reset.
From 3718,93 in the hall, 419 from the door, the click on the closed door took the point (−30, +100) from the door's position, 104 from it on the hall's side, in the cell 3723,90.
The hero walked its way there, by 3719,93, 3719,92, 3720,92, 3721,91 and 3722,91, in 1.4 s, stopped 25 short of the point (24 and 7 along the axes), 120 from the door, and the door opened as it stood, 1.43 s after the click, its trigger's state 0 to 1.
- From the kitchen at 3720,82 the click on the open door took the point on the kitchen's side, (−74, −120) from the door's position, in the cell 3723,86; the hero walked to 3722,86 in a second, 157 from the door, and the event closed the door, its trigger's state 1 to 0: a click on an open door closes it.
- From 3722,86, within 25 of that point along each axis, the click on the closed door opened it at the next tick, 0.12 s after the point was taken, the hero not moving.

The claims it bears: docs/re/fight.md, "Doors in the way".

## From the AI's states 4 and 8: the Seraphim's melee and the door 1383

**Seen** 2026-11-26 for #3832 in the setup of "The hero's click: the walks to the door 1383 of 58,1" above: with the door 1383 marked by the hero's earlier opening and shut again, the Seraphim in the kitchen at 3722,86 clicked a hostile scorpion (69, of the class 2, which seeks no door itself) at 3716,93 in the hall; her melee's sub-state 2, standing, called the door search from `0x4E4931`, which found the door, the melee's next read of its target named the door 1383, and she stood after in the AI's state 0 with no target, the door shut.

The claims it bears: docs/re/fight.md, "Doors in the way".

## The hero's click on a door

**Seen** 2026-12-06 for #4418 under the driver (docs/03 §3.8): the save `all-arts-seraphim`, the Seraphim of level 1, under the god mode at 12:00, put at 3257,2582 before the merchant's house of the sector 50,40, its door at 3256,2578 closed (its trigger's state 0); a left click some 30 pixels above the door cell's pixel; probes at the door's handler `0x44BCD0` (its reach), at `0x44BD3F` (the event's type in `EAX`) and at the mark's call `0x44BD52` (the sender's id in `EAX`).
The hero walked to 3255,2579; the handler took the event `0x21` (33) from the sender 1 and reached the call of `0x415EB0(0x2000)` at `0x44BD52`; the door then stood open (its state 1, walkable).
An earlier reach of the handler, 0.87 s before, was of another event's type (no reach of `0x44BD3F`).

The claims it bears: docs/re/fight.md, "Doors in the way".

## Across a building's levels: casts, arts and shots at the merchant's house of 50,40

**Seen** 2026-11-26 under the driver of #448:
- at the chapel of 50,39, the Seraphim outside on its steps, three black mages (267) on its floor 1 stood idle 60 s and cast nothing, their line failing at the porch (docs/re/drawing.md, "Buildings: masks and layers");
- at the merchant's house of 50,40, its door at 3256,2578 opened by her, its exit at 3256,2579 walkable on the house's floor 1 and the cells south of it no building's: black mages made inside at 3256,2576 and 3255,2575 stood on the floor 1, she outside on the ground from 3256,2581 to 3256,2587, and the idle handler's line from each (a probe at `0x54413D`: their `+0x24` 1, hers 0) answered 1, so that they took their fight at once (the AI's states 4 and 6);
- a mage's cast from the floor 1 (the spell 26) was refused: the launch test (`0x51E1BC`) answered 0 for the caster's layer `0xB9667` (the house's floor 1, record 759399), the cast's start answered 0 (`0x51D23E`), its action stood at 4.5 and no sight (791) was made inside in nine runs of two or three mages; each mage went out by the door onto the ground and cast there, its meteors (823) falling about her;
- two ice druids (141) of level 10 made inside took a weapon art from the floor 1 at her (the AI's state 11, the action 9), and one a cast that was refused as the mages' (4.5); what the art did was not read.
- **Seen** 2026-11-26 for #3857 under the driver of #448, at the same house, its door open, the Seraphim of level 1 under the god mode:
- her weapon art 1071 (the launch type 1) ordered from the floor 1 (her layer `0xB9667`) on a goblin warrior at the exit on the ground was refused (`0x4FD484`, 0); ordered from the ground at 3256,2583 on a goblin on the floor 1 at 3256,2577, the test took the goblin's layer `0xB9667` against her 0 (`0x51DD2A`) and refused it; each time she stood where she was, no clip played, the art's regeneration stayed at 0, and nothing came in the game's log or on the screen;
- her spell 15 (the launch type 3) ordered from the floor 1 on that goblin and on a villager outside was refused at the point's test (`0x51DEF3`: the layer 0 of the point's floor 0 against hers), its regeneration at 0; ordered from the ground, the driver's order, which names no floor of its point (its sender's search skipped), put the point on the ground under the house and the test refused it at its cell after its line had passed, so the refusal of a point on a floor from the ground is by code alone;
- an ice druid made inside cast its spell 17 (the launch type 2) from the floor 1, the test answering 1 (its target not read), and made its 1018 (the launch type 5) there at her on the ground, so that it took the staff of the effect 16 across the levels (docs/re/arts.md, "The special weapon arts");
- its shots from the floor 1 at her on the ground within 300 (about 289 and 268, two runs) struck nothing: no strike of its in 6 and in 12 readings of its shot's action, its bolts (875) made; once out on the ground it struck her;
- a druid at 3258,2576 on the floor 1, her at 3256,2586 (about 547 from it), stood 20 s in the AI's state 0 with her as its target and shot nothing, its line failing at the wall; one at 3252,2577 the same at about 304 and 528;
- a shot through the open door from 300 to 800 was not seen: in two runs the druids left the door's axis, or walked out onto the ground before they had their staff.

The claims it bears: docs/re/fight.md, "Across a building's levels".

## Across a building's levels: a druid's refused spell 17

**Seen** 2026-11-26 under the driver of #448, at the merchant's house of 50,40 of the entry above: a druid's casts of the spell 17, of the launch type 2, were refused eight times in 17 s, 0.4 to 2.9 s apart, and once accepted among them; their targets were not read.

The claims it bears: docs/re/fight.md, "Across a building's levels".

## An arrow from a floor through a door

**Seen** 2026-12-06 for #4418 under the driver (docs/03 §3.8): the save `all-arts-wood-elf`, the Wood Elf of level 1 with her bow 7902 in her right hand, under the god mode at 12:00, put on the floor 1 of the merchant's house of the sector 50,40 at 3256,2576 (`cell 3256,2576 1`), its door at 3256,2578 open; a goblin warrior 76 of level 1 made hostile and immortal by the driver's `spawn` at 3256,2582 on the ground and held by its `hold`; a left click on the goblin; a probe at the arrow's gather call `0x5BBB67` reading the arrow at `EBP` and its floor byte `+0x24`, and the preset `strike`.
The arrow 3070, at its gathers every frame, had the floor byte 1 over the cells 3256,2577, 3256,2578 (the door) and 3256,2579 (the door's outer cell), and 0 from 3256,2580 on; it struck the goblin (the strike from the hero, the goblin at 3256,2582) at its gather of 3256,2581, 0.25 s after its first.
Put on the ground at 3256,2583 with a goblin held on the floor 1 at 3254,2575 inside, the Wood Elf clicked on it shot nothing and walked to 3256,2579, the door's outer cell.

The claims it bears: docs/re/fight.md, "Across a building's levels".

## Across a building's levels: a goblin at the Seraphim on the chapel's porch

**Seen** 2026-12-10 for #4402 under the driver (docs/03 §3.8): the save `start-seraphim-4780`, the Seraphim of level 2 under the god mode; `cell 3224,2517`, a goblin warrior 76 of level 2 made hostile and immortal by `spawn` at 3224,2521 and clicked on, so that it fought her; then `cell 3226,2519` and later `cell 3225,2518`, each putting her at 3225,2518 on the chapel's floor 1 (her floor byte 1, the layer `0xB9302`), the goblin on the ground (its floor byte 0, the layer 0) at 3223,2518, two cells west.
Probes read the goblin's distance, its place and hers, both floor bytes and layers at the sub-state 1's come-on (`0x4E20A5`) and the sub-state 2's steer (`0x4E4753`, with its four bytes from `+0x128`, its action, the action's sub-state and `+0x200`), and the reaches of the two mirrors (`0x4E20DE`, `0x4E476A`), of the standing creature's branch (`0x4E4796`), of the attack start's mark test, pass and refusal (`0x4E521C`, `0x4E5229`, `0x4E6303`); the preset `strike`; for a while the way's search (`0x4F7710`) and the moving action (`0x4F4770`); about 100 s in two runs.
Its `R` against her is 115, its `R − 15` 100.

- The sub-state 1 mirrored it 37 times and the sub-state 2 39 times, each at 95 to 99 off; at 100 or more each steered it to her place.
- The mirror's point was its place mirrored about hers on her floor: from (172999, 135156), hers (173098, 135156), the way searched to (172900, 135156) on the floor 1, the search answering −1.
- At the tick after a mirror of the sub-state 1 it stood 116 to 121 off, its bit `0x800` set, its action 1 in its sub-state 2, and the action 2 at the tick after: its walk backwards had ended within the tick.
- Each come-on from 116 to 121 had ended at the next tick at 109 to 114 off, the action's sub-state 2 again; each from below 115 had moved 2 to 6 units; once, in the first run, a come-on went on from 117 to 97 in one tick and was still walking (the sub-state 1).
- Standing below 100 it struck 37 times, each start passing by the mark `0x6F`; none reached the strike's resolution (`0x56B130`). Standing at 100 to 121 its strike was refused 147 times, and it came on again 0.2 s later.
- So it went round a cycle of some 3 s: a strike, the sub-state 1's mirror and a walk backwards to 116 to 121, then come-ons a few units each, refused between, to below 100 and the next strike.
- Its `+0x12A` was 1 at the tick after a mirror of the sub-state 1, and its `+0x12B` 0 throughout; its searches toward her place answered 1, and it never came to her floor.

The claims it bears: docs/re/fight.md, "Stepping off its target", "Where a creature that comes on stops", "Across a building's levels".

## The hero's held shot: the pointer moved onto another foe

**Seen** 2026-11-23 for #3578 (#3601; the Seraphim with a long bow 1733 as above, the button held 8 s on one of two immortal goblins striking her from two cells off, the pointer moved onto the other 2.4 s in, the arrows' starts probed at `0x5BD41B`): the three arrows before the move flew to the first goblin, the third leaving 0.8 s after the move from a going on that came just before it; from the next going on every arrow, four of them, flew to the second goblin and struck it, the shot going on without a new clip, so the turn comes at the first going on after the pointer reaches the other foe.

The claims it bears: docs/re/fight.md, "The archers".

## The hero's held shot: the Mage's goings on

**Seen** 2026-11-23 for #3563 (the Mage with a long bow, the button held on a goblin warrior; docs/re/movement.md, "The motions' own factors"): each going on set the speed `1.25 · 1.15 · c · 1.4` of the chain `c` before its raise, the chain rising from 1.0 by 0.1 at each and staying at 1.5 (1.5000001 in single precision, which is not below 1.5); the clip's end lay seven eighths of its length before the change after the going on, and its start that end less its length at the new speed.

The claims it bears: docs/re/fight.md, "The archers".

## A gun's shot: the Dwarf's musket and pistol

**Seen** 2026-11-28 for #3960 under the driver of #448 (the Dwarf of the shipped `hero06.pax` at the Underworld's start, the god mode on; an immortal goblin warrior 76 of the level 20 made hostile 6 cells east; a click on it; probes of the clip's player `0x593320`, the flash's start `0x7C3AC0`, the line's test `0x4DD2B4` and its yes `0x4DD306`, the strike's resolution, the arrow's start `0x5BD2D0`, the impact's start `0x7B9180` and the shot's end `0x4DF099`):
- with the musket 1849 the clip of the slot 139 was asked at the blend 0.25, the loops 1 and the rate 1.144 (143 over 100, times 0.8), and in the same frame came the flash, the line's yes and the strike, 125 of damage at the goblin 6 cells off; the shot's end came 0.865 s later;
- with the pistol 1855 the slot 242 at 0.25 and 1.43, and in its frame the flash, the line and the strike, 238 at the goblin 3 cells off; the end 0.749 s later;
- neither reached the arrow's start nor the impact's; the frames show the flash at the muzzle, the pistol's the larger (its scale 2), the damage's number over the goblin at once, and nothing between them;
- each strike drew a pink beam from the goblin to the Dwarf: the leech 841 of the shipped Dwarf's items (`0x570B97` probed; docs/re/effects.md, "The laser beams"), the resolution's, not the shot's;
- the blend of 0.25, where the start gives a gun's clip 0 unless its shooter has `+0x200` bit `0x8000`, says the hero had that bit (**hypothesis**: what sets it not read).

The claims it bears: docs/re/fight.md, "The archers".

## The shot's steps: a soldier's, druids' and the Mage's shots

**Seen** 2026-11-21 (#3303; the ticks 0.10 to 0.12 s):

- a soldier 279 with a bow, 6 cells from the hero: the slot 114 (`SOLD_ATTACK_BOGEN_A`, 2.78 s) at the rate 1.4, so 1.589 s long, its `a` 0.609467; the blend ran at the tick after the start and was over at the second; no arrow at the fraction 0.6085 and one at the next tick's 0.6715; its 140 arrows left 0.97 to 1.08 s after the shot's start, the shot ended 0.18 to 0.23 s after the arrow (two ticks), about 0.35 s before its clip's end, and the next started 0.20 to 0.45 s later, an arrow each 1.38 to 1.75 s (the median 1.50 s);
- an ice druid with the effect 16, 5 to 6 cells off: the stand-in clip of the slot 89 at the rate 2.1, 1.242 s long, its `a` the record 0's 0.401854; its 194 bolts left 0.47 to 0.72 s after the shot's start (the median 0.55 s, the fifth tick), the shot ended two ticks later (0.17 to 0.32 s) and the next started 0.30 to 0.67 s after that, a bolt each 0.97 to 1.42 s (the median 1.20 s);
- an ice druid with the effect 17: no clip of its own, its stance `ICEF_FIDLE_BH` in play (0.82 s, 0.656 s a loop, or 0.5046 s where the druid's search of a way as it took its target up again came after the stance's blend, docs/re/motions.md, "Where the model lacks the slot"); its 106 first bolts left at the tick after the start, the second one to five ticks later (0.08 to 0.53 s, the median 0.12 s) as the stance's loop passed 0.6, the shot ended at the next tick and the next started 0.30 to 0.60 s later, a pair each 0.62 to 1.22 s (the median 0.87 s).

**Seen** 2026-11-23 (#3563; the probes of docs/re/movement.md, "The motions' own factors"): the Mage clicking once on a goblin warrior beside him with a long bow, the slot 114 (`MAGE_ATTACK_BOGEN_A`, 4.70 s, its own factor 1.4, its `a` 0.688136), asked at the rate 1.15: the speed 2.0125, the clip 2.3354 s long, the blend over at the second tick; no arrow at the fraction 0.6852 and one at the next tick's 0.7137, 1.667 s after the start, where the clip at `1.25 · 1.15` alone would have played 3.2696 s and loosed after some 2.25 s.

**Seen** 2026-11-23 for #3572 (the driver of #448; the Seraphim of level 1 under the god mode on the grass at 3283,2533 and then at 3267,2533, ice druids of level 10 made hostile 5 to 7 cells west of her, in her sector and in the next, each with the driver's effect 17; probes of the hero's and each druid's update `0x5375C0`, of the look `0x547070`, `sdk_WAKE`, the idle handler's search `0x544217`, the state 4's change to 8 `0x4E03CD`, the clip player `0x593320`, the shot's read `0x4DD855`, its second bolt `0x4DE20A` and its end `0x4DFD47`; 2,649 ticks of 0.100 to 0.283 s, 0.108 s on average, and 359 shots of the slot 164 by three druids):

- in every tick the hero's update, its look within it, came before each druid's, six druids in two sectors (three dead or standing among them);
- the shot ended at the tick after its second bolt, 359 times of 359;
- the look that woke the druid came 1 (152 times), 2 (83) or 3 (121) ticks after the end, the first look of a later tick, the looks 3 or 2 ticks apart (rarely 1, after a long tick); its idle handler's search came in that same tick (356 of 356), the state 8 at the next (355) and the shot's start at the one after (355);
- the first bolt left at the tick after the shot's start, its first read, where the stance's `a` of 0 looses it (355 of 356); the second at the next tick where the stance played at 1.0 (157 of 157), the shot so ending three ticks after its start, and 2 to 4 ticks after the first where it played at 1.3 (3 in 128 of 197), the shot ending 4 to 6 ticks after its start;
- the stance played at 1.0 after a search one tick after the end (100 to 134 ms; 150 of 152), and at its pace's 1.3 after a search two ticks after it (200 to 234 ms; 77 of 83, the six others at 200 ms) or three (300 to 417 ms; 117 of 121, the four others' clip a walk), the blend of 0.2 s being over at the second tick or not quite (docs/re/motions.md, "Where the model lacks the slot");
- from a shot's start to the next: 6 ticks (73 times), 8 (80) or rarely 7 (4) after a shot on a stance at 1.0, 0.60 to 0.98 s, 0.833 s the median; 8 (78), 9 (75), 11 (32) or rarely 7 or 10 after one on a stance at 1.3, 0.77 to 1.43 s, 0.95 s the median; 0.867 s the median of all.

The claims it bears: docs/re/fight.md, "The archers".

## The arrow: the Wood Elf's shot and the Seraphim's strike timed

**Seen** 2026-10-24 (#785, the driver of #448 probing `0x4DD855` and `0x4EA1F0`): for the Wood Elf's shot the end lay 1.0019 s after the start, her clip's 1.34 s at the speed 1.3375 (`GameSpeed` 1.25 times her attack speed 1.07, Granny's parameter 2 as `0x413610` set it), with the loops 1; the Seraphim's one-handed strike had the length 0.98701 s, her clip's 1.9 s at 1.25 · 1.54.
The Wood Elf's model was her type's, `ELVE_SORCERESS.GRN`: the probe saw the part of her clip left at 0.551 and then 0.434 at the action's steps, and the arrow leave at the second, 0.57 s into the clip, and strike a creature beside her in the same frame.

The claims it bears: docs/re/fight.md, "The archers".

## The arrow's frame: the Wood Elf's plain arrow and multi-shot

**Seen** 2026-12-05 for #4229 in the running original (the driver of #448; `load all-arts-wood-elf` at 4133,2657 at 12:00 under the god mode with her bow, a goblin warrior 76 held at −4,+4 or −5,+5 and a left click on it, once plainly and once under the effect 21 of the whole value 5; `0x5BAA96` probed, in `0x5BAA60` after `0x623AD0`, at each step of each arrow):
- the plain arrow went 588 to 613 frame units a second step by step by the frames' times, its direction (−0.9947, −0.0755, −0.0692) in the frame, and its world place 889 to 927 world units a second, 911 on the whole, along the world heading 138.9°, the screen's horizontal being 135°;
- the multi-shot's five arrows left the same point with the same height's part, −0.0893, at the frame angles −175.68° and then −172.81° and −178.54°, −169.95° and 178.59°, 0.05 and 0.1 radians (2.865° and 5.73°) to either side of the first in the frame, each 602 to 606 frame units a second; their world headings were 138.8° and then 141.5° and 136.3°, 144.0° and 133.9°, turns of 2.5° to 2.6° and of 5.0° to 5.2° on the ground, where the game's are 2.86° and 5.73°.

The claims it bears: docs/re/fight.md, "The archers".

## The arrowproof's effect on the Dark Elf

**Seen** 2026-11-22 under the driver of #448, of the effect alone: the Dark Elf's arrowproof learnt to 3 with 1 more of his items gave the effect 25 of the value 1.2 for 48 s, keyed by 1045, its whole value the id of its object (the adder's arguments, probed).
Not seen: an arrow sent back and its hit, the driver's `spawn` making no archer (three soldiers 279 and ten thieves 304 all came on to strike); it wants a fill's archer.

The claims it bears: docs/re/fight.md, "The archers".

## The multi-shot's factor on a spell's strike

**Seen** 2026-12-06 for #4418 under the driver (docs/03 §3.8): the save `all-arts-wood-elf`, the Wood Elf of level 1 with her bow 7902 in her right hand and her follower 319 beside her, at 3283,2533 under the god mode at 12:00; a goblin warrior 76 of level 1 made hostile and immortal 3 cells east by the driver's `spawn`; the effect `0x15` of whole value 3 given her by the driver's `effect 21 1 --whole 3`, as the multi-shot of the level 3 would; her spells 38, 42 and 36 made at the goblin by `arts make`; probes at `0x56B939` (the fixed words' sum in `EBP`), at `0x56D173` (the power's start, reached past the tests of `+0x2B7` bit 4, a ranged weapon in a hand and the effect) and at `0x56D187` (the event's factor at `EDI + 0x1C` and the sum at `ESP + 0x30`), and the preset `strike`; then the driver's `wear 3809 --slot 12`, a sword in her right hand beside another in her left, and the spell 38 again.
With the bow, each of her strikes at the goblin was of fixed damages (the sum 59, and 6 about once a second after), reached `0x56D173` and carried the factor 0.5717869 at `0x56D187` (0.83 to the power 3), the sums 57.84 and 6.00 before it; her follower's strikes (the sum 0, plain) kept the factor 1.
With the swords, her strikes (the sums 10 and 5) reached no `0x56D173`, their factors 1.05 and 0 as they came.

The claims it bears: docs/re/fight.md, "The archers".

## The hero's attack: Ctrl clicks on the ground with a Gladiator

**Seen** 2026-11-22 for #3346 under the driver of #448 with a Gladiator, the id read as the handler takes the state 4 (`0x52EEBD`): after a walk each such click struck the air; after an attack on a goblin still alive it struck that goblin again, the click on the ground beside it; after an attack on a goblin since dead, and with a living one left out of sight, he stood and struck nothing.
The button held 7 s on the ground under Ctrl struck once at the press and once at the release (the release's own event 4, sent with Ctrl down, `0x617CBB`), and not between.

The claims it bears: docs/re/fight.md, "The hero's attack".

## The hero's attack: one click and a held button

**Seen** 2026-10-23 for #705 under the driver of #448, the hero's AI and action states read every 10 ms: after one click the hero struck once and stood; held for 150 frames, 5 strikes, for 1,000 frames, 20, and it stood after the release; while the button was held, the AI went from state 4 (its sub-states 0 and 2, about 0.1 s) to 0 and the attack action 3 stayed in its sub-state 1, its sub-state 2 playing the clip out on release; clicked again and again, each click in a strike's sub-state 2 started sub-state 1 anew, a strike each.

The claims it bears: docs/re/fight.md, "The hero's attack".

## The hero's attack: the pace of a hold

**Seen** 2026-10-23 for #704 under the driver of #448: the Seraphim of level 1, her button held on an immortal goblin warrior of level 1, struck 20 times 0.78 to 0.92 s apart, about 0.87 s on average, with no trend from the first to the last; clicked about three times a second, 1.0 to 1.4 s apart; and her `+0x210`, read every 10 ms, stayed 1.0 throughout.

The claims it bears: docs/re/fight.md, "The hero's attack".

## The hero's attack: a click's ticks

**Seen** 2026-10-23 for #617 under the driver of #448: with the target in the band, the AI's state 4 came at the click's tick, its sub-state 2 at the next, the strike at the one after, and its hit 4 ticks into it; eight clicks of the driver, 1.8 s apart, each struck its hit 0.80 to 0.90 s after the frame read just before the click, a call of about 0.1 s earlier.

The claims it bears: docs/re/fight.md, "The hero's attack".

## The hero's attack: the Wood Elf's click on a goblin

**Seen** 2026-10-24 for #784 under the driver of #448, the Wood Elf's new game at 3250,2511, her bow in hand, a left click on a goblin warrior, her AI's and action's states read about every 0.4 s: from 107 and from 537 she shot once at once where she stood, her AI's state 8.0 at the click's next reading, then 0.0 with the action 5.1 (the shot) for about a second, then the action 0.1; she neither came on nor backed off, and one click shot one arrow, which, as the creatures' do, hit a creature in its way first.

The claims it bears: docs/re/fight.md, "The hero's attack".

## The hero's attack: the Wood Elf's shot's clip

**Seen** 2026-10-24 for #786 under the driver of #448: the Wood Elf's shot played the slot 114 at the blend 0.25 (a trace of `0x593320`), the first of her class 7's attack slots, and its arrow struck about 0.56 s after the clip began, about 95 off (so it left about 0.4 s in); what she does farther than her band was not seen (the clicks there fell off the screen).

The claims it bears: docs/re/fight.md, "The hero's attack".

## The Ctrl click on the ground, timed

**Seen** 2026-12-06 for #4418 under the driver (docs/03 §3.8): the save `all-arts-gladiator`, the Gladiator of level 1, at 3283,2533 under the god mode at 12:00; a goblin warrior 76 of level 1 made hostile and immortal by the driver's `spawn` and held by its `hold`; the hero walked first by `go`; Ctrl held by the driver's `key Control --hold 40` (70 for two clicks) while a left click fell on the ground about 4 cells from him, away from the goblin; probes at the event 4's state 4 (`0x52EEBD`), the hostile picked (`0x4E4B58`, its id in `EAX`), the turns to the point (`0x4E4C15`, `0x4E4C59`), the strike clip's start (`0x4E526C`), the world's ticks (`0x60F130`) and the preset `strike`.
The goblin 152 off: at the first tick after the click, in its frame, the handler took the state 4, the goblin 1259 was picked and the strike's clip started; the strike landed on the goblin 0.52 s later; again with the goblin some 76 off, the same.
The goblin some 390 off: at the first tick after the click came the handler, the turn to the point at `0x4E4C59` and the clip's start.
Two Ctrl clicks 0.53 s apart: the first struck the air at the first tick after it; at the tick after the second the handler took the state 4, and no pick, no turn and no clip's start followed in the next 3 s.

The claims it bears: docs/re/fight.md, "The hero's attack".

## A strike's resolution: the two records probed

**Seen** 2026-11-23 for #3480, the two records probed after their calls (`0x56B96A`, the attacker's at `[esp + 0xD4]`; `0x56B6D1`, the struck one's at `[esp + 0x144]`): an 801 against the goblins in the attacker's, an 810 against `0x80` in the struck one's, and the purple potion's part in both (docs/re/items.md, "The slots against a class of opponents (`0x568D70`)", "Seen").

The claims it bears: docs/re/fight.md, "A strike's resolution".

## The levels' factor: the Seraphim of level 20 striking goblins

**Seen** 2026-11-10 under the driver (`D` read at `0x56B8C6` and `0x56B8E5`): the Seraphim of level 20 striking goblins 76 of the levels 5 and 18, their `D` 31 and 83 taken to 1.24 and 44.839, the factors 0.04 and 0.54023, `(27/29 − 0.85)/0.15`.

The claims it bears: docs/re/fight.md, "A strike's resolution".

## The hit chance: the Seraphim striking a thief

**Seen** 2026-11-10 under the driver of #448: the Seraphim of level 1, striking an immortal thief 313 of level 1 beside her, landed 18 of 21 strikes, about the chance of 0.71 that the oracle's formula gives on the same values, the driver's `stats` giving the values of the thief and of the hero.

The claims it bears: docs/re/fight.md, "A strike's resolution".

## The factor of the attacker's level: the bandits of level 0

**Seen** 2026-11-21 for #2870 in the running original: the bandits of 83,54, of the level 0 that their sector without levels holds them at, struck the Seraphim of level 1 for 75, the cap of `E` 1 on bronze, then for her last 44.

The claims it bears: docs/re/fight.md, "A strike's resolution".

## The factor of the attacker's level: a goblin's strikes at the Seraphim

**Seen** 2026-10-23 for #615 under the driver of #448: a goblin warrior (76) of level 1 striking the Seraphim of level 1 rolled the physical damages 19.467, 17.37 and 17.658 (after `ProzDmg`), which came through her resistance of 2.2414 as 17.457, 15.385 and 15.669, and she lost 11, 10 and 10, the sums times 0.65 (11.35, 10.00 and 10.18) rounded; over 41 strikes its hits were 6 to 11, 8.4 on average.

The claims it bears: docs/re/fight.md, "A strike's resolution", and docs/re/fight.md, "An NPC's attack, defence and damage".

## The damage's numbers: two bolts' numbers at one place

**Seen** 2026-12-05 for #4240 in the running original (the driver of #448; `load all-arts-daemon` at 4133,2657 at 12:00, 1100 made on herself, a goblin warrior 76 of level 1 held two cells off and the Daemon's 1103 made on it, whose two bolts struck it for 30 each at one tick; `0x41E731` and `0x41E753` probed, the box wanted and the box laid): both numbers wanted the box at (346, 264) of the text 29 by 10, laid as 31 by 12; the first stood there and the second at (346, 250), and so at each frame as they rose a pixel every 40 ms or so; with them a third text, 104 pixels wide, over the hero: the experience that the kill gave, which the game shows too.
- **Seen** in the same capture: the two numbers stood one over the other from 2.0 s after the order to 2.8 s, showed at about half strength at 4.0 s, 2 s after the hits, and were gone by 6.0 s, as the fade of 60 a second gives, where #470's earlier sighting had them gone 1.5 to 2.2 s after the hit.

The claims it bears: docs/re/fight.md, "A strike's resolution".

## The record's damages written back: a fire weapon's strike and a fireball

**Seen** under the driver (a probe at `0x532C27` of the handler, the record at `edi`, the answer at `[esp + 0x30]`): a strike of the Dark Elf's with a weapon of fire left the words 58, 75, 0 and 0 beside the answer 134, and the Mage's fireball of the level 1 the words 0, 55, 7 and 0 beside 63.

The claims it bears: docs/re/fight.md, "A strike's resolution".

## A fixed strike passes the difficulty's factors by

**Seen** 2026-12-06 for #4418 under the driver (docs/03 §3.8): the save `all-arts-seraphim`, the Seraphim of level 1, on bronze at 3283,2533 under the god mode at 12:00; four thieves 304 of the levels 1 and 2 made hostile and immortal 13 cells east by the driver's `spawn`, which came and struck her; her spells 13, 18, 15 and 17 made at the thief 1096 by `arts make`; probes at `0x56B939` (the fixed words' sum in `EBP`), at `0x56BBB8` (the block of `ProzAW` and `ProzDmg` for an NPC striking a player) and at `0x56BC1E` (the block of `ProzAW` and `ProzRes` for a player striking an NPC), and the preset `strike`.
Each of the thieves' strikes at her, some 30, came to `0x56B939` with the sum 0 and then reached `0x56BBB8`; the one strike of her spells that reached the resolution came to `0x56B939` with the sum 60 and reached neither `0x56BBB8` nor `0x56BC1E`.

The claims it bears: docs/re/fight.md, "A strike's resolution".

## A fixed strike on silver and a caster's on bronze

**Seen** 2026-12-06 for #4435 under the driver (docs/03 §3.8), three setups in one run.
The probes in each:

- `0x56B6D1`: the struck one's record, its four resistances at `[esp + 0x154]`…`[esp + 0x160]` and `D` at `[esp + 0x198]`;
- `0x56B939`: the words' sum in `EBP`, the attacker in `ESI`;
- `0x56BBB8`, and `0x56BC1E` with the same slots before `ProzRes`;
- `0x56C156`: the event's four words at `EBX + 0x0C`…`+0x12`, its attacker's id at `EBX + 0x08`;
- the presets `chance` (`0x43EEE0`'s `x`, `y`, `c` and `p`) and `strike`.

What they showed:

- Silver: a new Seraphim game, Silver chosen in the list of the choice of the hero (its right button, then the word Silver under the cursor) before Start Game, the driver's `state` telling silver.
  At 3283,2533 under the god mode, the Seraphim of level 1, the place's goblins killed by `kill`, a goblin warrior 76 of level 10 made hostile and immortal two cells east by `spawn`; its `stats`: the resistances 10.327272, 10.011765, 0 and 1.8 times 1.269414, 1.269414, 1.2357372 and 1.2901381, `D` 38.4 times 1.2930769.
  - Her lightning (13) of level 1 at it (`arts learn 13`, `arts ready`, `arts make 13`): the struck one's record held 13.1096, 12.7091, 0 and 2.3222 and `D` 49; the sum 60 came to `0x56C156` with the words 11, 0, 49 and 0, and not to `0x56BC1E`; `0x43EEE0` took (11, 13.1096), (0, 12.7091), (49, 0) and (0, 2.3222); the goblin lost 54.
  - Her six plain strikes at it by clicks: each came to `0x56B939` with the sum 0 and reached `0x56BC1E` with the same four resistances and `D` 49; `0x43EEE0` took her `A` 28.5 against 49.
    For the two that landed it took the physical damages 30.67 and 32.01 against 32.774, and the other kinds' 0 against 31.7727, 0 and 5.8056, each resistance times 2.5; the goblin lost 15 and 16.
  - Its own strikes at her: eight, each reaching `0x56BBB8`, `0x43EEE0` taking its `A` 40 against her `D` 26.4.
- Silver, nobody's strike: at the fire smoke 813 of 3554,2481 (`Sector55038Enter`'s), a goblin warrior 76 of level 10 made peaceful and immortal at 3555,2481, the hero 6 cells off.
  Nine strikes, a second apart, came from no creature (`ESI` 0, the event's attacker 0) to `0x56B939` with the sum 20 and to `0x56C156` with the words 10, 10, 0 and 0 and the goblin's record's resistances 13.1096, 12.7091, 0 and 2.3222; none reached `0x56BBB8` or `0x56BC1E`; `0x43EEE0` took (10, 13.1096) and (10, 12.7091), and the goblin lost 9 at each.
- Bronze, a caster's: the save `all-arts-seraphim` loaded, the driver's `state` telling bronze, the Seraphim of level 1 at 3283,2533 under the god mode, the place's goblins killed, an ice elf 140 of level 10 made hostile and immortal 7 cells east.
  Its two lightnings at her (the game's log naming the spell's level 3) came to `0x56C156` with the words 19, 0, 74 and 0 and her record's resistances 2.2414, 1.7687, 1.5236 and 1.7543, and not to `0x56BBB8`; `0x43EEE0` took 19 and 74, the words whole.
  The poison's own strikes that its blows left, 24 of the words 0, 0, 0 and 1 or 2, came to `0x56C156` too, `0x43EEE0` taking the 1 or 2 whole against a resistance of 0.
  Its 21 plain strikes came to `0x56B939` with the sum 0 and reached `0x56BBB8`.
- The difficulty at a load: the 14 writers of `0x182EE44` that Ghidra's references list traced, the save `r4435-silver` (made at the silver game's start) loaded from the bronze game reached `0x61BA4A` alone, and the game ran on silver; the bronze save above, loaded from the silver game, had run on bronze.

The claims it bears: docs/re/fight.md, "A strike's resolution", "The difficulty" and "What opens the levels"; docs/re/effects.md, "The fires and smokes: `cParticleSystem_smoke`".

## The effect 31: strikes while its bit is set

**Seen** 2026-12-08 for #4593 under the driver (docs/03 §3.8), one run.
A new Seraphim game on bronze, the hero of level 1 at 3283,2533 under the god mode, a goblin warrior 76 of level 1 (52 health) made hostile and immortal two cells east by `spawn`, struck by clicks.
The probes:

- `0x582D50`: the adder's effect, whole value, value, seconds and art;
- `0x58438A` and `0x584391`: the bearer and the dword at its creature's `+0x2B8` (its low byte the flags byte) before and after the adder's OR;
- `0x562DD6`: the effect that the stats' update hands its taker;
- `0x587C2E` and `0x582BBC`: the word at `+0x2B7` before each clear;
- `0x56C3F4`: the attacker, the dword at its `+0x2B8`, the struck one and the four words;
- `0x56C4CB`: `v` in `EAX`; `0x56C611`: the four words after the scaling;
- the preset `strike`, and the immortal guard's record of each hit's loss.

What they showed:

- The barrel's `script Fass_gesoffen2203`, twelve times: the adder took 31, 0, 0, 10 s and the art 500 for the hero, whose byte went from 0 to `0x20`; the stats' update handed the effect 31 to its taker 0.13 to 0.23 s later, and `0x587C2E` cleared the bit each time.
  `0x582BBC` was never reached.
- The driver's `effect 31 0 --whole 100 --seconds 10 --art 100 --id 1457`, six times, each some 0.03 s before a barrel: the adder took 31, 100, 0, 10 s and 100 for the goblin, its byte to `0x20`, and its effect ended and its bit cleared 0.13 to 0.18 s later.
- Her strikes that landed with her byte at `0x20`, the words before about 31 (30.70 to 32.28), 0, 0, 0:
  - two at the goblin without an effect 31: `v` 0, the words after 0, 0, 0, 0, and the goblin lost 1;
  - three at the goblin three frames after its own adding: `v` 0, the words after 0, and a loss of 1 each;
  - one at the goblin eight frames after its adding: `v` 1, the words after 0.6198, 0, 0, 0 (30.9876 times 2 per cent), and a loss of 1.
- Her strikes that landed with her byte at 0, before and after: `v` not reached, the words after as before, and the goblin lost 25 to 28.

The claims it bears: docs/re/fight.md, "A strike's resolution"; docs/re/arts.md, "The effects".

## The effect 54: a key that names nothing

**Seen** 2026-12-08 for #4593 in the run of "The effect 31: strikes while its bit is set" above, the same game and goblin.
The driver's `effect 54 0 --whole 99999 --seconds 60 --id 1457` gave the goblin the effect 54; the hero then struck it by five clicks.
The probes: `0x56C311` (reached) and `0x56C48C` (the id that `0x464BD0` found, in `EDX`, and the record's `+0x04` and `+0x08`), with the preset `strike`.

What they showed: four of her strikes came to `0x56C48C` with the id 0 found and the record's `+0x04` 18 and `+0x08` 1, the hero; none reached `0x56C3F4`, the goblin's health stayed 52 of 52 and the immortal guard logged no loss, where her strikes before had taken 25 to 28.

The claims it bears: docs/re/fight.md, "A strike's resolution".

## The poison's sight: the green halo at each strike

**Seen** 2026-11-22 in the running original (the driver's `effect 30 8 --seconds 8` on the Seraphim and on a goblin warrior, a probe at `0x560855` of the bearer at `[ebp + 4]`): the probe was reached once a strike, eight times in the 8 s and about a second apart, and at each a vivid green halo rose about the bearer for half a second, by day and by night alike (docs/re/effects.md, "The generic system's flashes", "Seen"); with each strike the bearer bled as at a hit, and the strike's number showed.

The claims it bears: docs/re/fight.md, "The poison".

## The poison's own strike: eight strikes on the Seraphim

**Seen** 2026-11-23 for #3480 (the driver of #448, the Seraphim of level 1, her poison resistance 1.44 times 1.218, the driver's `effect 30 8 --seconds 8` on her, `strike` traced): eight strikes about a second apart took 8, 8, 7, 8, 8, 8, 8 and 8 of her health, where her resistance would have let 6.6 through; the one 7 is the gathered whole's (its rest of 100 carried to the next).

The claims it bears: docs/re/fight.md, "The poison".

## The mount's and the rider's share: a riding Seraphim's kills

**Seen** 2026-11-22 under the driver of #448 (a Seraphim of level 1 on a horse 551 of level 2 made beside her and mounted by a click; a probe at `addExperience`'s start of the stats' type, the amount, the level and the points, `0x57D860` traced; goblins 76 made and killed as her kills by the driver's `kill`):

- at each kill `addExperience` ran twice in the same frame, for her and then for the horse, of the same amount: 45 for a goblin of level 2, then 68 and, she at level 2, 75 for goblins of level 4;
- the horse stood at 300 points, the start of its level 2, before the first, and rose kill by kill; past 1,200, at 1,217, it was of level 3, its health 66 of 66 where it had been 55 of 55, and its whole figure flared red in the frame taken then, the level-up's sparks of a creature that follows no player (docs/re/fight.md, "The hero's levels");
- a soldier 279 hired by the driver's `hire` (its master 1) killed a goblin of level 1 that struck her: `0x57D860` ran with the levels 1 and 2 and a killer that was not the hero (by its pointer) and gave 18, and `addExperience` ran for her and for her horse, of 18 each, and not for the follower.
  The follower hired takes its master's level, so the run does not tell the hero's level from the killer's in that call; that is the code's reading.

The claims it bears: docs/re/fight.md, "The mount's and the rider's share"; docs/re/fight.md, "Who is sent the experience".

## The trample's kill: a horse's strikes and kills under the Seraphim

**Seen** 2026-11-23 for #3586 (#3601; the driver of #448, the Seraphim on a horse 551 of level 1 made beside her and mounted by a click, the god mode on, goblin warriors 76 of level 1 made beside her and brought to 1 to 5 health by the driver's `heal`; the horse's trample started by the right button with her kick 1072 selected, which the art's flags forbid on horseback, and the horse ridden to and fro through the goblins by `go`; the strikes' resolution, `0x57D860`, `addExperience` (`0x57E160`, a probe of its stats and its amount) and the effects' adder traced):
- the trample's start added the effect 24 to the horse's stats of the value 25, the factor 5 and 10 s; the driver's `arts make` of the same art from the saddle started none, the rider striking with a plain attack instead (**hypothesis**: the driver's order goes to the rider, where the right button's reaches the horse, docs/re/horses.md, "Fighting from horseback");
- each trample's strike named the horse as its attacker, 1 or 2 of damage, a goblin of 5 health taking three in three frames running;
- each kill so made ran `0x57D860` with the victim's level 1 and the killer's level 1 and the horse as the killer (its pointer, not the hero's of her own kills), which gave 27, then `addExperience` for the horse and then for her, 27 each, in that order, where her own kills ran it for her first and the horse after;
- with her raised to the level 8 by the driver's `level`, the horse still of level 1, three trample's kills ran `0x57D860` with the levels 1 and 1 again, 27 each, and her experience rose by 81, from 24,700 to 24,781: the kill's experience is the horse's level's, and the rider takes the same number.

The claims it bears: docs/re/fight.md, "The mount's and the rider's share".

## The sudden death: the pentagram of the trap 1050 on goblins

**Seen** 2026-12-02 for #4044 in the running original, the Dark Elf's new game on bronze at level 1 with the driver's god mode, the trap 1050 learnt at its level 1 (its value 1 the level 2), and goblin warriors (type 76) made hostile at level 2 by the driver's `spawn`, in two runs:
- the trap made on a goblin that stood striking the hero (the driver's `arts make`), which burst it once armed;
- the trap laid on the ground two cells from the hero by the right button, and a goblin made five cells off that walked onto it once armed.
In both the pentagram lay unarmed, then the burst's column of fire rose where the goblin stood, and in the next frame taken (about half a second on) the goblin was gone: no dying clip, no body, nothing dropped on the ground, and no number over it (the first run's only red numbers were the goblin's own strikes at the hero, rising from the hero's head; the second showed none).
The experience's yellow line rose over the hero with 45, and the hero's experience grew by 45 each time; the driver's list of creatures no longer held the goblin.
The traces logged, in one frame, the case at `0x52F3C3`, the experience `0x57D860` of the levels 2 and 1 (45) and the call of `sdk_DESTROY` at `0x52FA42`; nothing reached the strike's resolution (`0x56B130`) on the goblin, the dead creature's state (`0x53E7C0`), the drop (`0x559BF0`) or the statistics' record (`0x424250`).
A goblin of the same type and level killed by the hero's strike (the driver's `kill`) gave the same 45 of the same levels, and reached the drop's call (which rolled nothing that time), the statistics' record and the dead state: it fell in its dying clip, and its body lay in its blood.
The run was muted, so no line was heard.

The claims it bears: docs/re/fight.md, "The sudden death (the event 9)".

## The raised dead's end: the Vampiress's raised goblins

**Seen** 2026-12-02 for #4047 in the running original (the driver of #448, the Vampiress's new game at 3250,2511 under the god mode, her 1022 at its level 3 and 1034 at its level 1 by the driver's `arts learn`, goblin warriors 76 of the level 1 made hostile and killed by the driver's `spawn` and `kill`, raised by the driver's `arts make 1034`; probes at `0x530972`, `0x530C6C`, `0x52F3C3`, `0x52FA42`, `0x5411B7` and `0x54134E`, frames every 0.57 s):
- each goblin raised stood as her follower of the level 3 with 73 health, peaceful, of the flags `0x2000100` and its master the hero;
- her 1023 by night, which ends her night form: in one frame the night's end in the change's handler (`0x530972`), the event 9 sent (`0x530C6C`), its case (`0x52F3C3`) and the destruction (`0x52FA42`); in the frames the raised goblin stood, then its figure was black smoke where it stood, darker in the next frame and thinning in the one after, gone about 1.2 s on; the driver's list of creatures no longer held it;
- the effect 22 of her 1022 run out by itself (her type 7 until a poll, 6 at the next): the same four probes in one frame and the raised goblin gone;
- her death (the god mode off, her health set to 1, two goblin warriors of the level 30 made beside her): her raised goblin stood over her body while it lay, and 5.13 s after the killing strike, in one frame, her body's vanishing time (`0x5411B7`), the event sent (`0x54134E`), its case and the destruction, the game's log telling of a death without a killer and the hero carried home in the same frame, so that the vanishing showed nowhere on the screen; the change's handler (`0x530972`) was not reached at the death nor at the return;
- no experience was given at any of these ends (the experience's `0x57D860` traced in the last two runs), no body lay and nothing dropped.

The claims it bears: docs/re/fight.md, "The senders of the event 9".

## The critical hit's flash: one a creature's id

**Seen** 2026-11-22 in the running original (the driver: the Seraphim of level 60 with `wear 2017`, whose slot of 859 has no condition and the value 21, striking a goblin warrior of level 1 that the driver keeps alive; a trace of `0x5FA150` as a `cdecl` of the id, the type, a word and the mode, and a probe at `0x56EF58`): the gate was asked with the mode 1 at each critical hit, about one strike in five; at the goblin's first it answered 1, the flash was made and the gate was asked again with the mode 2; at each of its ten later ones in 100 s it answered 0 and no flash was made.
A second goblin flashed at its first critical hit and at none of its eight later ones.
The flash's own end, 3.5 s after it was made, asked the gate with the flash's id, 788, −1 and the mode 0, and nothing asked it with the goblin's id again: one flash a creature's id, as read; a creature made into a freed id was not tried.

The claims it bears: docs/re/fight.md, "The rare effects".

## The critical hit: the item 1779 against a goblin

**Seen** 2026-11-22 for #3371 in the running original: the item 1779's slot of 859 carries the condition of the class 9 (the byte at the item's `+0x3A` of its slot, read through a probe at `0x571000`), so that against a goblin, of the side 8, the value kept at `0x56E8F0` was 0 and 89 strikes brought no critical hit.

The claims it bears: docs/re/fight.md, "The rare effects".

## The stun: its sparks on a goblin

**Seen** 2026-11-22 in the running original (the driver: the Seraphim of level 60 with `wear 3130`, its 862 at 18 with no condition, striking a goblin warrior of level 75 healed between the strikes; probes at `0x56D70E` of the defender and at `0x56D75B` of `sdk_CREATE`'s answer): the block was reached at three of some eighty strikes, each time with an object made, and at each the goblin stood still while bursts of white sparks broke out beside its head and shoulders for half a second, scattered pale blue-white, fell and were gone about 1.2 s after the strike (docs/re/effects.md, "The generic system's flashes", "Seen").
On a goblin that the driver's `--immortal` keeps alive, whose health each strike of that hero brings to 0 before the agent puts it back, the block was reached as often and no spark showed in the second after (**hypothesis**: the light ends with a bearer of no health), so that the stun's sight wants a target that outlives the strike.

The claims it bears: docs/re/fight.md, "The rare effects".

## The kind 8's branch: probes reached by no strike

**Seen** 2026-11-22 for #3443 in the running original: probes at `0x56FB20` (the kind 8's branch) and `0x56F9F7` (the master's heal) were reached by no strike over the Seraphim's, the Mage's and the Gladiator's runs: goblins and hornets, the dryads and their ghosts, gargoyles, harpies, ghouls and other demons at the level 30, Shaddar, the 691 boss, the traps' strikes from nobody and the hero's own strikes and arts; which creature strikes with the kind 8, if any, stays open (#3460).
Nor were they reached 2026-11-23 for #3480 over some 2,000 strikes of four new games (the same probes held through each): the Seraphim's six arts, her poison and her strikes at goblins, a wolf, a skeleton warrior, thieves, a goblin mage, ice druids and hell golems; three magic skeletons 48 killed beside her, whose deaths draw their drain's beam (docs/re/effects.md, "The laser beams"); a soldier 279 hired by the driver's `hire` (the flags' bit `0x100` without the mark's) striking goblins 17 times; the Gladiator's eleven arts at hell golems and minimummies; the Dwarf's nine arts with a cannon mounted; and the Daemon's hellfire, her breath's burns and seven other arts (**hypothesis** still that no strike of a game of one player carries the kind 8).

The claims it bears: docs/re/fight.md, "The rare effects".

## The strike paid with the health: its flashes and its raise

**Seen** 2026-11-22 in the running original (the driver: the Seraphim of level 60 with `wear 3140`, its 842 at 15, then with `wear 1714`, its 842 at 10, striking a goblin warrior; a probe at `0x5707CA` of the attacker, the value at `[esp + 20]` and the word at `[esp + 24]`): at each strike that landed the hero's own figure burst into sparks, red at their rim and yellow-white where they crowd, as bright at the value 10, an alpha of 25, as at 15, an alpha of 38, and as the critical hit's of a whole alpha.
At the value 10 a strike whose number over the goblin read 393, the probe's word too, took 34 from the hero's health: a damage of 359 with its raise of 34, so that the number shown holds the raise (one strike read so).
The poison's strikes reach this block: with the hero standing idle, each strike of the poison that her weapon had put on the goblin (1714 carries a poison damage) reached the probe in the strike's own frame with the hero as the attacker, four of four, so that a poisoner of 842 flashes and pays at each strike of its poison.

The claims it bears: docs/re/fight.md, "The rare effects".

## The strikes' kinds: the heroes' strikes, arts and arrows probed

**Seen** 2026-11-24 under the driver of #448 (probes at `0x532AEE` of the record's `+0x14`, `+0x18` and `+0x08` and the struck one's type and id, at `0x53F3B5` of the fountain's roll and its threshold, at `0x56B1B9` of every resolution's record and at `0x5BD3E7` of each arrow's start; goblin warriors 76 of the level 1, most brought to a few health by the driver's `heal`):
- the Seraphim's plain strikes, her fireball 5 (the record's weapon 778) and lightning 13, the driver's `kill` and the goblins' own strikes at her: the kind 0, and at each death the threshold 10;
- her 1071: the kind 1 at each strike, and 30 at both kills;
- the Gladiator's 1059: 1, and 30; his 1013, his weapon 7900 thrown with his id 1 as the attacker: 3, and 30;
- the Wood Elf's plain arrow 3070 at a goblin seven cells off: its shot's record 0, its hit 0, and 10; her 1062 (a 3068), 1061 (two 3069) and 1008 (a 3077): the shot's record 2, the hit 1, and 30;
- the Dwarf's 1083 with his axe 1738: 1 at its target; the ticks of an effect that his strikes left on it after, once a second from him: 0, their second word 17; the blows of a creature he throws were not staged (an immortal goblin thrown did not fly).

The claims it bears: docs/re/fight.md, "The rare effects".

## The hit clip: the Seraphim and goblins struck

**Seen** 2026-11-24 for #3637 (the driver of #448, the Seraphim of level 1 under the god mode at 3283,2533 and from 3250,2560 to 3250,2620, striking with her sword and later shooting a long bow 1733; immortal goblin warriors 76, an immortal goblin mage 127 and an Amazon 316 of level 1 made hostile one or two cells off; probes at `0x534FAB` and `0x535889` with the struck creature's `+0x200`, `+0xFC`, `+0x150`, `+0x152` and `+0x14`, at `0x535925`, `0x593770` traced with its slot, rate and weight, the strikes traced; Granny's controls probed in `granny.dll` at `0x100016E0`):

- The hero standing idle (the states 0 and 0.1) played 175 at 3.0 and 0.1 at each of 254 blows; striking (the action 3, 6 blows), shooting (5, 59) and in the AI's states 1 and 8 with the action 0.1 (20) she played none.
- Goblins played 175 at 3.0 and 0.25 at each blow in their strike (3.1, 3.2), standing or walking in their fight (4, 0.0 to 1.1, struck from beside her), and a goblin mage in its strike and fight alike; their own strikes went on, one landing in the frame of the blow and others 0.1 s after it.
- Each of 61 misses of the hero, which left the immortal goblins' health untouched, played it as each of 175 hits did.
- The goblin mage struck in its cast (the AI's state 6, the action 4.1, `+0x200` 0x10) reached `0x534FAB` and neither the reaction nor the clip; struck later in the same cast (4.4, the bit cleared), it played it.
- A goblin killed by a blow reached none of them.
- The hit clip's control held the speed 3.75, the loops 1, the weights 0.1 or 0.25 at its start and end and 1.0 between, the ease-in 10.0 and the ease-out 0, as `0x593770` sets them; it was the last of the 23 controls in the first time step after its start, and was laid at each frame's step until the one that passed its end (30 steps, 0.4834 s to 0.5001 s after its start for the Seraphim's clip of 0.496 s; 29 for a goblin's of 0.483 s), never after.
- Not staged: a walking creature shot from afar, the goblins coming on and reaching the hero before her first arrow.

The claims it bears: docs/re/fight.md, "The struck creature's hit clip".

## The hit clip: a walk's stop and the Daemon's blast

**Seen** 2026-11-25 for #3701 (the driver of #448):

- The stop (the Seraphim of level 4 under the god mode at 3283,2533 with the long bow 1733 put into her slot 12 by the driver's `wear`, goblin warriors 76 of the levels 5 and 12 made hostile 16 and 18 cells east by the driver's `spawn`; probes at `0x5358E0` with the struck one's `+0x150` and `+0xFC`, at `0x5358F4` with the distance, at `0x535925`, at `0x535950` and at the melee's switch `0x4E06C6` with its sub-state and action, `0x593770` and the strikes traced): her first arrow at each goblin standing (the AI's state 0, the action 0) played its slot 175 at 3.0 and 0.25.
  Each of three arrows that struck a goblin coming at her, in its melee's sub-state 2 with the action 1, from 860, 966 and 762, took the stop and played no hit clip; at the next tick the goblin's melee was in its sub-state 0 with the action 0, at the one after in its sub-state 1, and at the third in its sub-state 2 with the action 1 again, walking on: it stood two ticks, about 0.2 s.
- The blast (a Daemon of level 1 under the god mode, her 1094 made by the right button on a goblin and then her 1091, three immortal goblin warriors 76 of level 1 about her; probes at `0x5B1EE9`, `0x5B1F6C` and `0x535950`, `0x593770` and the strikes traced): the charge's own strike played the clip once on its target; the blast then struck each of the three goblins in turn over 0.17 s, and each played 175 at 3.0 and 0.25 twice in the frame of its strike, by the reaction (`0x535950`) and by the blast (`0x5B1F6C`).

The claims it bears: docs/re/fight.md, "The struck creature's hit clip".

## The damage's multipliers: the Dwarf's items and spent points

**Seen** 2026-11-09 for #2370 in the running original: the installation's Dwarf carried into the Underworld, of the spent points 0, 0, 14, 14, 0, 0 (`+0x1C`, read by a trace) and the items' 2, 6, 8, 0, 0, 2, held the multipliers `+0x96` plus `+0xA6` of 3.5350768, 3.3837771, 2.6682353 and 3.0071747, his gun's physical part `g2` and the others as the formulas give them, to the float.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## The spells' multipliers: the Mage's stats

**Seen** 2026-10-25 on the Mage of a new game (the driver of #448, `stats` and probes at `0x57B3FE` and `0x57B434`): `+0x96` 1, 1, 1, 1; `+0xA6` 0.217, 0.244, 0.407, 0.170; `+0xB6` 0.527, 0.927, 0.527, 0.527, the magic part 0.407 and the magic lore's 0.12 for every kind, and his staff's bonus 806 of 40 with the bit 13 for the fire.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## The bonuses 805: a shield and a two-hander on the Seraphim

**Seen** on the Seraphim of the level 14 (the driver's `wear` and `stats`, a frame after the recomputation): the shield 3186's 805 of 40 with the bit 15 raised her `+0xD6` physical from 1.2796 to 1.6796, and the two-hander 2024's 805 of 15 with the bit 14 her `+0xA6` physical by 0.15 beside its weapon lore's 0.19 for every kind.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## The attack speed: the Gladiator's two swords and the skill 6

**Seen** 2026-11-22 (#3346; the driver's `stats`, and the sound events' value the same where both were read, at 140, 100 and 220): the Gladiator of level 1 has 140 with his sword 7900, and with a second 7900 in his other hand 140, 146 with the skill 6 at 1, 174 at 10 and 220 at 60; with a second sword 1724 made by the driver's `wear` he has 100 (**hypothesis**: it asks more than his level, docs/re/fight.md, "An NPC's attack, defence and damage").

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## When a held item counts: the black riders of 48,22

**Seen** 2026-12-05 for #4318 (the driver of #448; the fill of 48,22 made anew about the Seraphim of the level 27 under the god mode, its six riders of the level 28; the recomputation `0x5796A0` with its caller, 811's addition `0x57A8A8`, the item maker `0x5D5080` and the clips' player `0x593320` traced; the driver's `stats`):

- Each rider was recomputed once as it was made, by its level setter, before its weapon was made, and not again in the fill; undrawn, each had the attack speed 140, `A` 129.5 and the damage of `Creature.pak`'s bonuses, physical 30.6 to 59.2 and magic 60.2 to 118.4, whatever it held.
- At a rider's first drawn frame the attachment's recomputation and the render's came in turn (`0x55594C`, `0x59A306`), adding the bow's 811 to 140 in each: the riders with the bow had 156, 157 and 159 (811 of 16, 17 and 19), `A` 194.5 and the bow's physical damage 66 to 77; those with the axe 140 and their axe's damage.
- In one run, the rider 1185 with the bow, never drawn, shot seven times in 5 s at the rate 2.8, 140 doubled, and the rider 1197 with the bow, drawn at the run's start, at 3.18, 159 doubled.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## An item above its holder: the Seraphim holding 3809

**Seen** 2026-10-24 (#448's driver, the probes at `0x57C6BB` and `0x57C706`): the Seraphim of level 1 holding 3809 (`R` 8, `v` 1, the family 21 and so the skill 3 at 0) had `140 · (10/17)²`, 48, held at 100: her 100.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## The level-up's sparks on the Seraphim

**Seen** 2026-11-16 with the driver at the console's `level`: the Seraphim's whole figure flaring yellow for about a second.

The claims it bears: docs/re/fight.md, "The hero's levels".

## The killer's bonuses: a blue potion's half more

**Seen** with #1353: a goblin warrior of the level 2 gave the Seraphim of the level 2 45 experience, and under a blue potion 67, the half more.

The claims it bears: docs/re/fight.md, "The hero's levels".

## The heroes of level 1: their values in new games

**Seen** by 2026-10-22, for #227, #486, #490 and #492, in the running original (the driver of #448, a new game of each class on bronze, the hero's values read with its template's items): the Seraphim had `A` 28.50, `D` 26.40, the resistances 2.24, 1.77, 1.52 and 1.75 and the attack speed 154, her physical damage about 30 against a goblin, and a goblin warrior of level 1 landed 29 % of its strikes on her; the Gladiator had `A` 28.50, `D` 22.60, the physical damage 40.19 to 49.60 and the resistances 2.41, 1.41, 0 and 1.46; the Wood Elf's physical multiplier with her bow was 1.514.
**Seen** 2026-11-01 for #1712: the Seraphim of the level 14 holding the shield 3186 had the physical resistance 25.6, the shield's 11 and her own 4.2 times 1.68, and the shield's tooltip told the protection 18.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## The Wood Elf's attack speed below 100

**Seen** 2026-12-06 for #4418 under the driver (docs/03 §3.8): the save `all-arts-wood-elf`, the Wood Elf (the type 5) of level 1, under the god mode; the driver's `stats` with her own weapon 7902, then after its `wear 1733` (a long bow made at her level, into her right hand's slot 12), then after its `wear 3809` (the item asking the level 8 that an earlier run put in the Seraphim's hand, into her other hand).
Her attack speed was 107 with her 7902, 100 with the long bow, and 82 with 3809 beside it, her casts' rate 100 and her pace 120 throughout; the skill level that the shortfall took for her two hands was not read.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## The regeneration in the fight stance

**Seen** under the driver of #448: the bit set as a goblin coming at the Seraphim crossed about 300; standing by it, struck, she regained 8 in 25 s, `RegInFight`'s rate (9.8), not `RegEnemyNear`'s (13).

The claims it bears: docs/re/fight.md, "Health".

## The hero's death: the Seraphim killed by goblins of level 40

**Seen** 2026-10-25 for #227 in the running original (the driver of #448: a new game of the Seraphim on bronze at level 2, killed by goblin warriors of level 40 beside her, her state read every half second): she rose about 5 s after she fell (4.8 s in three deaths), at the start's place, the chapel's ground floor at (3236, 2511) of 50,39, whether she fell there or 45 cells off in 51,39, with her health full, her level and her experience; the creatures that killed her stayed where they were.
With her home set to (3255, 2600) on the ground by a second session, she rose there after a death in 51,39.
On bronze her 18 gold stayed 18 through a death, and 500 became 475 and then 452.

The claims it bears: docs/re/fight.md, "The hero's death".

## The exorcism: magic skeletons killed beside the item 7650

**Seen** 2026-11-22 in the running original (the driver: the Seraphim with `wear 7650`, ten magic skeletons 48 made by `spawn` and killed at once by `kill`, a probe at `0x533451` of the dead at `ebp`): the probe was reached for two of the ten in the frame of their deaths; those two and a third, which the probe did not name (**hypothesis**: the rise's own failed roll), had a most health of 0 a second later, dropped and never rose, and the other seven stood again within 11 s.
The three burned alike in the last death's pale blue-white flames from half a second after the kill, the flames gone a second later and a scorch left under each; nothing more showed at the two laid to rest than at the third.

The claims it bears: docs/re/fight.md, "The undead that rise again".

## The fire's share: the Dark Elf's fire weapon and the Mage's fireball

**Seen** 2026-11-22 under the driver (a probe at `0x532C27`: the chance after this halving in `esi`, `d` at `[esp + 0x30]`, the record at `edi`): the Dark Elf striking magic skeletons 48 with a weapon of fire (the type 1720) left the chance 45 at the damages 134, 167, 151, 156, 152 and 143, the fire's parts 75, 73, 79, 94, 77 and 79, and 90 at 149, 137, 127 and 165, the parts 72, 62, 62 and 90, six halved of ten; the Mage's fireball of the levels 1 and 2 (the record's `+0x14` 0, 55 or 56 of fire and 7 or 8 of magic, `d` 63 or 65) left 45 five times of seven; his bare strike of no fire (7 of magic, `d` 8) 90 each of three times.

The claims it bears: docs/re/fight.md, "The undead that rise again".

## The mark against the undead: the Dark Elf's weapon of the class 5's slot

**Seen** 2026-11-22 under the driver (a probe at the dying state's start `0x53E7C0`, the word `+0x2B7`, the most health and the flags word read): of 30 magic skeletons that the Dark Elf killed by `kill` holding his first weapon none bore the mark and 28 rose; of 30 that he killed holding the type 1720, whose first bonus slot is of the class 5, every one bore it and 13 rose; the exorcism's test (`0x590570`, the chance in `esi`) was then reached with 45 and 22.

The claims it bears: docs/re/fight.md, "The undead that rise again".

## The undead's rise timed

**Seen** 2026-10-27 for #1199 in the running original (the driver of #448, a Seraphim's new game on bronze, creatures of level 5 made and killed by its commands): the undead rose 4.06 to 4.11 s after the kill with a quarter, a half or a third of their most health (34, 69 and 46 of 139) and fought at once.

The claims it bears: docs/re/fight.md, "The undead that rise again".

## The undead's last deaths burning

**Seen** 2026-10-27 for #1199 in the running original (the driver of #448, a Seraphim's new game on bronze, creatures of level 5 made and killed by its commands): the last deaths burnt 0.23 to 0.33 s after the kill, their bodies gone.

The claims it bears: docs/re/fight.md, "The undead that rise again".

## The undead that rise again: creatures of level 5 made and killed

**Seen** 2026-10-27 for #1199 in the running original (the driver of #448, a Seraphim's new game on bronze, creatures of level 5 made and killed by its commands): an undead boss's or champion's death was its last, and no undead's first death gave drops, experience or a kill's count, its last giving them once.

The claims it bears: docs/re/fight.md, "The undead that rise again".

## The skeleton warriors' parts: heads and bones made

**Seen** in the maintainer's frame of the original for #2730: a warrior's head of physical 1–3 and magic 2–5, its level 4, the level it asks 1, its price 164 for a hero of the level 2.
**Seen** in the original under its driver (the object maker `0x5FB530` traced): seven warriors of type 32 at 3242,2858 killed by `kill`, the parts 0, 1 and 2 made 5100, 933 and 928; the heads lay as items labelled with their type's name under Alt, several cells apart; the bones did not stay in the world (the driver found none of their objects).

The claims it bears: docs/re/fight.md, "The other deaths of class 5".

## An arm's bone: warriors' changes and their parts traced

**Seen** 2026-11-22 under the driver (the Seraphim at 3242,2858, `VIOLENCE` 1; two warriors 32 made by `spawn` and killed by `kill` to their last deaths, with the factory, `0x550580`, its cast's answer at `0x5506C3`, `0x4E9900` and `0x44DED0` traced): the changes 32, 112, 114, 115 and 32, 116, 117, 115; each of the two heads (the part 0) made a 5100 by the factory's case 7, its cast answered an object and `0x44DED0` flew it; the four arms (the parts 1, 2, 2 and 1) made 933, 931, 929 and 934 by the factory's case 1, each cast answered 0 and no flight followed; `0x4E9900` answered 0 for the slots 13 and 12 each time, the driver's warriors holding nothing there.
In the frames at the nearest zoom (the Dwarf's game, a warrior that changed 32, 112, 114) the head flew off and lay as an item, and at the right arm's loss nothing left the warrior: its model alone changed, the arm gone.
With the Dwarf six of the eight rolls of the warriors' change failed, with the Seraphim none of six (**hypothesis**: a halving of the rise's chance by the Dwarf's strike, not read; #3076).

The claims it bears: docs/re/fight.md, "The other deaths of class 5".

## A boss's or a champion's warrior: changes and rises

**Seen** 2026-11-22 under the driver (the Dark Elf's game, the warriors made by `spawn` with a rank, levelled at his look and killed by `kill`, `creatures` read after each kill): two champions of the level 4, the most health 261 and the flags `0x201` fell as 113 and 112 and rose with 93 and 136 of 261, fell again as 114 and 117 and rose with 131 and 88, then as 115, and died their last deaths at the fourth kill, champions of the level 4 and those flags throughout; of six bosses of the flags `0x80201` and the most health 326 four changed at their first deaths, one to 113 and three to 112, and rose with 163 or 108 of 326, bosses still, and two died at once; of nine common ones eight changed.

The claims it bears: docs/re/fight.md, "The other deaths of class 5".

## The bodies' end: the vanishing and the souls beside a soulcatcher

**Seen** 2026-11-10 at `DETAILLEVEL` 2: three goblins 76 killed by the driver vanished at 20.10 s and were destroyed at 25.02 s; two thieves 313 of a script's names and death's function at 20.07 s and 25.0 s; two wolves 588 at 20.07 s and 25.03 s.
Each body went at once, neither fading nor sinking, and a bright white-green copy of it rose and was gone some 2.5 s later.
- **Seen** 2026-11-22 for #3076 at `DETAILLEVEL` 2 (the Dark Elf of the level 1, his 1044 of the level 1, his health set to 20; probes at the stamp's putting back `0x53E8BC`, at the handler's homing `0x5A4847` and at the 780's start `0x76CD50`, his health read ten times a second): with no soulcatcher two thieves 313 killed by `kill` left their souls 20.05 s after their deaths, homing on nothing.
Three goblin warriors 76 killed two cells from him under his soulcatcher had their stamps put back, vanished 2.12 s after their deaths, and their souls homed and raised his health from 22 to 63, to 104 and to his most, 124, within 4.1 s of the kill: 40 each, beside a point of his own regeneration.
Three more killed with no soulcatcher, which he cast 8.5 s after their deaths, had no stamp put back and vanished 20.09 s after them; their souls homed as well and healed him 40 each.
Six magic skeletons 48 killed beside his soulcatcher had their stamps put back too: the one that was to rise stood again 1.5 s after the kill, where two without the soulcatcher stood again after 4.3 s, and the five at their last deaths were destroyed 7.3 s after it.

The claims it bears: docs/re/fight.md, "The bodies' end".

## The blood puddle: wolves outdoors and in the chapel

**Seen** 2026-11-10 under the driver: the wolves 588 killed by `kill` had `+0x14` `0x6008000` at their first ticks of lying and `0x4008000` some 0.55 s later, when their 907 started; outdoors their puddles lay under their bodies, red, beside the scattered drops of the 903 at the hits; in the chapel of 50,39 none showed on its floor.

The claims it bears: docs/re/fight.md, "The bodies' end".

## The hero's own puddle: the Seraphim's and the Dwarf's deaths

**Seen** 2026-11-22 (the Seraphim on bronze, `DETAILLEVEL` 2, `VIOLENCE` 1, at 3246,2860 with her home put at 3250,2862, two goblins 76 of the level 40 beside her and her health put to 1 before each death; probes at `0x53EC03`, `0x53F360`, `0x53FB29`, `0x53FC5C`, `0x53FCBB`, `0x540025`, `0x53F38F` and `0x541400`): eleven deaths, her dying state's first run 0.12 s after the lethal strike (read at three), her first tick of lying 0.20 to 0.22 s after that run and her rise 5.0 to 5.1 s after it, at her home; her master 0, her `+0xB0` 0, and the fountain's roll never reached.
At seven of the deaths her `+0x14` lost `0x2000000` 0.95 to 1.03 s after the dying state's first run, and that tick made a 907 and set the mark; at the other four the bit stood until she rose and no 907 was made.
The clip's slot was read at eight of them: 228 at the five that laid a puddle, 173, 173 and 174 at the three that laid none.
In the frames she falls flat within a second at a death of the slot 228 and a red puddle grows under her body from then on, left where she died as she rises at her home; at a death of the long clip she sinks to her knees and lies down over some 4 s with no blood under her, and rises.
**Seen** the same day with the Dwarf (at 3250,2862, its home there, three goblins 76 of the level 40, the same probes and the maker `0x4E87E0`): fourteen deaths, its master 0, its part 1.
At the first, by a blow that knocked it down, no clip was asked (the slot 173 in play), no fountain rolled, and its 907 was made at its first tick of lying, 0.22 s after the dying state's first run, where its body was then, its fall going on some three cells off.
At the thirteen others the slot 173 was asked, the bit went 3.17 to 3.27 s after that run and that tick made a 907, each before the rise at 5.0 s.
Its fountain's roll was reached at those thirteen and the maker called at six of them with the part 1 (the second knock-down's mark stood from its second death on); the first call set `+0xB0`'s `0x40`, which stood at every later death, and each puddle from then on was laid with `+0xB0` at `0x43`, under the bone 43.
In the frames a red jet leaves its left upper arm as it falls, at the first of those six and again at the later ones, and its puddle starts beside that arm as the fall ends.

The claims it bears: docs/re/fight.md, "The bodies' end".

## The hero's ring after the Daemon's 1103

**Seen** 2026-12-05 for #4239 in the running original (the driver of #448 and `tools/game/arts.py capture`: `load all-arts-daemon` at 4133,2657 at 12:00 under the god mode, 1100 made on herself, a goblin warrior 76 of level 1 held two cells off and 1103 made on it, its AI and action polled every 0.07 s, frames from 1.6 to 10 s after the order, two makings): the goblin fell to her bolts about 2.0 s after the order, her AI's state 11 held until 2.80 s and was 0 by 2.89 s, and her ring showed at 2.8, 4.0 and 6.0 s and was gone by 7.0 s.

The claims it bears: docs/re/fight.md, "The health rings".

## The health ring of the Seraphim at 20 of 119

**Seen** 2026-11-10 under the driver: the Seraphim of level 1 at 20 of 119 health beside a goblin, her orange ring about 140 pixels across at the 768-high screen, its band from six o'clock round toward four.

The claims it bears: docs/re/fight.md, "The health rings".

## The champions' and the bosses' symbols under two goblins

**Seen** 2026-11-11 under the driver: a goblin 76 spawned as a champion and another as a boss at 3250,2500, a small red circle of arrowheads and one of spikes under their feet.

The claims it bears: docs/re/fight.md, "The health rings".

## A rider's ring: the Seraphim on a horse

**Seen** 2026-11-22 beside the original's frame (the Seraphim on a horse 551, a goblin striking her, in both): her orange ring flat on the grass under the horse's belly, its centre between the horse's legs, some 140 pixels across on the original's 768 lines and some 200 on the game's 1,080, alike in its place, its size and its band.

The claims it bears: docs/re/fight.md, "The health rings".

## The weapon skills: the Gladiator's sword, two swords, a staff and a bow

**Seen** 2026-12-06 for #4356 under the driver: the Gladiator's new game of level 1 on bronze, the clock stopped, the items put into his hands by `wear` (the slot 12 the left hand, 13 the right), the skills learnt and raised by `skills learn`, each reading by `stats` after a skill's call had recomputed his stats.

- He started with the sword 7900 in his right hand and the skills 2 and 25 at 1: `A`'s multiplier 1 and the attack speed 140, the casts' rate 120.
- The skill 4 at 1: 1.09 and 146; at 10: 1.5201695 and 174.
- A second 7900 in his left hand, then the skill 6 at 1: 1.12 and 146, the skill 4 at 10 adding nothing (the stats that `wear` printed at once were those before the recomputation).
- The shield 1207 in his left hand and the staff 1862 (the family 10, the kind 10) in his right, the skill 6 still at 1: the multiplier 1.5201695, the skill 4's alone, and the speed 100, the staff asking more than his level.
- The skill 13 at 1, 5 and 20: the multiplier 1.6101695, 1.8190584 and 2.3866913, the speed 100, 100 and 220, the item-above-level rule lifted at 20 and the cap of 220 holding the rest.
- The bow 7902 in his right hand, the shield in his left: 1 and 147 with the skill 7 unlearnt, then 1.09 and 153 with it at 1; the casts' rate 120 throughout.

The claims it bears: docs/re/fight.md, "The weapon skills".

## An archer's wakes between its shots: the hero standing, walking and far

**Seen** 2026-12-07 for #4425 under the driver of #448.
The Seraphim of level 2 on bronze under the god mode stood near the start script's camp about 3250,2660, where the thief 1385 (the type 308, level 2, of no group, its timer's period 2.5 s) shot at her with its bow.
She stood where the driver's `go` put her, or walked to and fro by its clicks every 0.65 to 1.33 s along a line taken again from the thief's cell at each click, so that her distance stayed in a band.
Traced on the thief:
- the look's gate (`0x5474AB`: the rounded distance, the hero's action and `+0x200`, the thief's AI's state, sub-state, action and action's sub-state), the look's wake (`0x547839`) and its idle action (`0x547863`);
- its timer's firing (`0x537FE5`) and its wake (`0x53949A`);
- the take-up's distance test (`0x543F43`), its held-target test (`0x543E93`), the take-up (`0x54428E`) and the door search (`0x4D4800`);
- the shot's order (`0x4DC9B6`) and end (`0x4DFD47`), and the idle action's calls (`0x54EA30`).

What was seen:
- The gate: of 3,593 looks at the thief once its wake was traced, every one that passed by the code's rule woke it or found it fighting (its shot, the action 5, or the AI's state 8), and every one that failed gave it the idle action.
  Standing, the gate passed at 796 and 798 and failed at 801 and 804; walking, it passed at 400 and failed at 404.
- The hero standing 577 off: 111 shots, each ordered 0.20 to 0.48 s after the last one's end (the median 0.42 s), the thief woken by a look each time.
  The orders came 0.92 to 1.28 s apart (the median 1.17 s).
  Its timer fired 112 times, each in the tick of a look's wake and in the sub-state 1, and never woke it.
  So too at 476, 602, 642, 742 and 798 off.
- The hero walking 400 to 800 off, three runs: every look gave the thief the idle action, and its own timer woke it.
  In 67 gaps in which every look found her walking and 409 to 749 off, the next shot's order came 0.32 to 7.49 s after the last one's end (the median 1.85 s, the mean 2.39 s), the first wake 0.12 to 4.67 s after the end.
  Of the last run's 41 timer wakes, 32 took the target up (19 of them in an idle step, the action 1), 4 found the thief in a fidget (its action's sub-state 100 or more) and left it dormant, 3 found no straight line and no door, and 2 ended before the held-target test.
  Between the wakes the idle action stepped the thief about: a third of the looks found it walking.
- The hero walking 330 to 400 off: 40 shots, 38 woken by a look, each ordered 0.20 to 2.42 s after the last one's end (the median 0.43 s).
- The hero standing 831 to 987 off, the thief's idle steps changing the distance: every look gave it the idle action, and its timer woke it 7 times, 1.07 to 3.62 s apart, each wake ending at the take-up's distance test.
  It shot nothing for 16.4 s; once a step brought it to 796, the next look woke it, it took the target up and shot, and it shot on every 1.1 to 1.3 s.
- The timer's next firing came 0.97 to 4.05 s after each of 75 wakes, and 2.38 to 2.50 s after each of 31 firings that woke nothing, the thief awake already or walking an order.
- Once the timer fired while the thief's shot played (the AI's state 0, its sub-state 0, the action 5) and woke it; no take-up followed, and the first look after the shot's end woke it again.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8"; docs/re/ai.md, "Dormant and awake".

## The hero's looks through a hold: a thief beside the held Seraphim

**Seen** 2026-12-07 for #4425 under the driver of #448, with the thief, the probes and the hero of "An archer's wakes between its shots: the hero standing, walking and far".
The Seraphim stood 602 off and was held for 10 s by the driver's `hold` (docs/re/ai.md, "A held creature", "A hold set from outside").
- She made no look while she was held.
- The thief's timer woke it three times, 3.47 and 2.60 s apart, and each wake ended at the held-target test (`0x543E93`) with no take-up.
- The first look at the hold's end still found the bit `0x40000` in her `+0x200` and gave the thief the idle action.
- The next look, 0.22 s later, found the bit clear and woke the thief, and so did the two after it, the thief dormant again at each with no take-up (its action's sub-state not probed).
- The fourth, 1.2 s after the hold's end, woke it to a take-up and a shot, and from then on a look woke it after each shot.

The claims it bears: docs/re/ai.md, "Dormant and awake".

## The hero's killers: a flying lizard earns, a goblin does not

**Seen** 2026-12-08 for #4451 under the driver of #448.
The Seraphim's new game on bronze, level 1, the god mode off, at 3250,2600; a flying lizard 35 of level 4 (the class 10) and later a goblin warrior 76 of level 4 made hostile beside her by the driver's `spawn`, her health lowered by `heal --to` so that each killed her.
Traced: the class 10's branch of the hero's death (`0x533554`: the killer, its type, its level, the victim), the kill's reckoning (`0x57D860`, the preset `experience`, with its answer), the event `0x10D`'s handler (`0x5319B4`: the receiver, its type, the amount) and the path's end (`0x533B89`: the victim, the killer).
- The lizard's kill: the branch reached with the lizard, its type 35 and level 4 and the victim 1; `0x57D860` called with the victim's level 1 and the level 1 passed, and answering 1,466; the handler gave the lizard 1,466; then the path's end.
- The goblin's kill: the path's end alone, with the goblin as the killer; no reckoning and no event `0x10D`.
- She rose each time at 3236,2511.

The claims it bears: docs/re/fight.md, "The hero's levels".

## Bodies off the screen: a skeleton waits, a goblin vanishes

**Seen** 2026-12-08 for #4453 under the driver of #448.
The Seraphim's new game on bronze under the god mode at 3250,2600, the zoom 1; a magic skeleton 48 and a goblin warrior 76, both of level 5, made hostile 25 cells east of her by the driver's `spawn`, neither on the screen (its screenshot); the driver's `kill 27` killed both in one frame.
Traced: the draw's clearing of the clip's hold (`0x44B554`: the id and `+0x14`), the lying gate of the risers and the fire ghoul (`0x5416AF`), the puddle's block (`0x540025`), the vanishing (`0x541491`) and the preset `death`.
- The goblin vanished 20.03 s after its death, the draw's clearing and the puddle's block never reached for it.
- The skeleton lay in the AI's state 9.1 and the action 6.2 for 34.9 s, neither the draw's clearing nor its gate reached.
- The driver's `cell` then put the hero at 3262,2597, beside it; the next frame drew it and cleared the bit (`+0x14` `0x6408000` before), and the next tick, six frames on, passed the puddle's block and the gate, and it rose with 54 of its 219 health, in the AI's state 0.1.

The claims it bears: docs/re/fight.md, "The bodies' end".

## The looks after a hold's end: a thief's fidget

**Seen** 2026-12-08 for #4563 under the driver of #448, with the save, the thief and the probes of "An archer's wakes between its shots: the hero standing, walking and far", the thief's action and its sub-state read at each look's gate and wake.
The Seraphim of level 2 stood 577 from the thief 1385 under the god mode and was held 4 times for 10 s and 15 times for 2 s by the driver's `hold`.
- In each of the 19 holds she made no look while held, the thief's timer woke it 3 to 5 times in a 10 s hold, and each wake ended at the held-target test.
- The first look at each hold's end found the bit `0x40000` and gave the thief the idle action, the thief standing (the action 0, its sub-state 1).
- In 18 holds the thief still stood at the next look, 0.22 to 0.35 s after the end, which woke it to a take-up, and it shot 0.1 s later.
- In one 2 s hold the idle action made it fidget, its action's sub-state 102: the next three looks, 0.33, 0.57 and 0.87 s after the end, woke it in that sub-state and none reached the held-target test; the fourth, 1.2 s after the end, found the sub-state 1, took it up, and it shot 0.12 s later.

The claims it bears: docs/re/ai.md, "Dormant and awake".

## The hero's looks through a knock-down and a knock-back

**Seen** 2026-12-08 for #4563 under the driver of #448, with the save, the thief 1385 and the probes of "The looks after a hold's end: a thief's fidget", the god mode off; also traced: the knock-down's fall (`0x56E415`), the knock's taker (`0x531AF7`), the timer's clearing of the hold (`0x539538`), the stops (`0x54E6D0`) and the preset `strike`.
- The knock-down: a goblin warrior 76 of level 10 made hostile 3 cells off struck the Seraphim, of level 2 and lowered to 23 health, for 21, leaving her 2; she fell, and in that frame the stop was called on her, the goblin and the thief, whose shot was playing.
  She made no look for 5.2 s, from 0.12 s before the blow to 5.08 s after it; the thief's timer woke it 1.67 and 3.67 s after the blow and the goblin's at 4.22 s, each wake ending at the held-target test.
  The first look, 5.08 s after the blow, found the bit and gave both the idle action, and the bit was cleared in that update; the next, 0.32 s on, woke both to their take-ups, the thief now 693 off as she had slid, and it shot 0.22 s later.
- A second knock-down by the same goblin 1.7 s after that hold's end took her from 4 to 1, the stop again on all three; no look came for 5.1 s, and then the thief, 821 off after her second slide, took the idle action at each look and its timer's wake ended at the take-up's test of the distance.
- The knock-back: a type 56 of level 10 made hostile 8 cells off dashed at her, its strike missing and its knock reaching her; she made no look for 3.12 s, the first then finding the bit and giving the thief, 946 off, the idle action, the bit cleared in that update.
- Its later blows took her from 137 to 52, 46 and 0: the last, as large as her health, killed her, the fall's probe not reached, as the mark of her two knock-downs before bars a third.

The claims it bears: docs/re/ai.md, "Dormant and awake"; docs/re/fight.md, "A knock-down".

## A fill's archers between their shots: the hero walking 480 to 800 off

**Seen** 2026-12-08 for #4563 under the driver of #448.
The Seraphim of level 3 under the god mode, put by the driver's `cell` at 3085,2458 in the fill of 48,38 (its creatures of level 25), the zoom 2, among the fill's archers: the soldiers 279 1463, 1379 and 1453 and the 307s 1473, 1489 and 1549, each of the timer's period 5 s and with its bow.
She walked to and fro by the driver's clicks every 1.07 s, along a line taken again from 1463's cell at each click, 7 cells off along (−1, +1) and 5 either way along (+1, +1), for 300 s, her distance from each archer as its looks found it.
Traced: the probes of "An archer's wakes between its shots: the hero standing, walking and far" on every creature, the idle action's calls of four of them.
A gap is the time from a shot's end to the archer's next shot's order in which every look found her walking (the action 1) and 401 to 800 off; 1453 had none.
- 97 gaps over five archers: 0.32 to 16.1 s, the median 3.53 s, the mean 3.22 s; the 279s 49, the median 3.63 s, the 307s 48, the median 3.28 s.
- 70 were taken up in the frame of a wake of the archer's own timer: 0.32 to 16.1 s, the median 3.84 s, the mean 4.17 s; 5 of its wakes in those gaps found no take-up.
- 27 were taken up in the frame of a look that gave the archer, or another, the idle action, with no wake of its own: 0.32 to 2.25 s, the median 0.55 s; 16 of them were the 307 1473's, whose 26 gaps had the median 0.65 s.
- The shots' orders to their ends took 1.18 to 1.32 s for the 279s and 0.72 to 0.88 s for the 307s.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## The skills 6 and 24: the Vampiress's hands and her night form

**Seen** 2026-12-08 for #4473 under the driver of #448.
The save `all-arts-vampiress`, the Vampiress of level 1 on bronze, put by the driver's `cell` at 4133,2657 at about 22:50; her skills 6 and 24 learnt at 10 by the driver's `skills learn`, her night form taken by `arts make 1022 1`, her stats recomputed by the driver's `wear` and read by `stats`.
Traced: the recomputation (`0x5796A0`) and the skills' function (`0x566070`), the cases of the skills 6 (`0x566B12`, its add `0x566C9C`) and 24 (`0x5664BE`), the skill 24's test (`0x5665FB`: `0x546F80`'s class, the curves' `A` and speed, `A`'s multiplier) and its add's end (`0x566633`), each with `A`'s multiplier `+0xE6` and the attack speed `+0x3C`.
- In her day form with her sword 7906 and her shield 7905: `A`'s multiplier 1 and the attack speed 154, the skills learnt or not.
- In her night form with the same two items (her `+0x14` `0x4400A000`, the stats' type 7): the skill 24's test read the class 1, and neither skill added: 1 and 139.
- In her day form, its time run out, with a 7905 in each hand: the class 0 at the test; the skill 6 raised the multiplier from 1 to 1.6935593 and the speed from 140 to 174, and the skill 24 then to 2.3871186 and 208, the curves giving 69.355934 and 34.677967 for each.
- The driver's `skills learn` alone made no recomputation; the `wear` made three in two frames, and the stats that it printed were those of the first, before the item reached the second hand.

The claims it bears: docs/re/fight.md, "The weapon skills"; docs/re/motions.md, "The class of what a creature holds".

## A poison resistance brought low: the Vampiress with 1714 and 3316

**Seen** 2026-12-08 for #4477 under the driver of #448, with the Vampiress of "The skills 6 and 24: the Vampiress's hands and her night form", her day form's attributes 26, 22, 21, 22, 0 and 21.
The driver's `wear` put 1714 (an 817 of −22) into her hand and 3316 (an 820 of −100) into its slot, and `stats` read her attributes and her four resistances, the physical, the fire, the magic and the poison.
- With her sword 7906 and her shield 7905, her `a4` 0: the resistances 6, 1.2352941, 1 and 1.72 in her day form, and 1.8181819, 1.2352941, 0 and 1.92 in her night form (its attributes 33, 22, 21, 18, 0 and 26).
- In her day form with 1714 in her hand: `a1` 0, the poison 0.84, `a5`'s 21 over 25.
- With 3316 too: `a1` and `a5` 0, the poison 11.15, of her items' own; no poison was struck at her.

The claims it bears: docs/re/fight.md, "The poison".

## Sides: quest 74's demon made by its script

**Seen** 2026-11-10 for #2461 under the driver of #448: the hero in the throne room at 6051,2510, the script's function `HornTot74` run by the driver's `script`.
The demon (53) that it made stood peaceful at first, at level 1 on the side 3, its flags word `0x80001`, its health 2,748.
Made at the time 18508.563, it was hostile at 18515.892, 7.17 s on: at level 30 on the side 2, its flags word `0x80201`, its health 33,138, striking the hero.

The claims it bears: docs/re/fight.md, "Sides".

## Sides: quest 74's demon's emerging bit through its fight

**Seen** 2026-12-09 for #4780 under the driver of #448, four runs.
- The setup: the Seraphim's new game, saved in the throne room at 6059,2509 after the fill's undead about it were killed; at each run the save loaded, `god on`, the undead killed again, `level 30` and `script HornTot74`, which made the big demon 53 at 6063,2514.
- In the first run the hero stood at 6059,2509 and struck nothing; in the others she stood at 6061,2511, and from the clip's end on she was clicked onto the demon's body about once a second, in the fourth under `effect 1 20` (her `A` times 21).
- The probes, the demon's `+0x200` read at each: `CreateNPC`'s store `0x4833C3`; the clip's end of the type 53 `0x544ECF`; the entries of the melee `0x4E0300` and of the AI's state 6 `0x51CFD0`, with the sub-states and the action; the stop's clear `0x54E77B` with its caller; `0x4FC8E4` in the clear `0x4FC8E0`, with the mask and the caller; the event `0x100`'s test `0x52FA63`; the struck one's test `0x534FAB`; the preset `strike`.
- The store wrote `0x10`, and the clip's end found it set 7.31, 7.35, 7.28 and 7.36 s after the store; the demon then stood at level 32 with 36,117 health.
- The melee's entry came 0.32, 0.35, 0.33 and 0.43 s after the clip's end with the bit set, and every sample of the melee and of the state 6 after it showed the bit until the first clear.
- The first clear was `0x4FC8E0` with the mask `0x10` from `0x5293E9` (its call at `0x5293E4`), in the AI's state 6 with the action 4, 1.25, 5.47, 2.78 and 2.82 s after the clip's end in the four runs; the sample after it showed the bit clear.
- That cast was ordered at the melee's first decision (its sub-state 0) in the first run, and at a later one (its sub-state 6) in the others; the stop's clear and the event `0x100` did not reach the demon before it.
- Before that clear the demon's strikes at the hero resolved seven times in the second run, and once in the third and the fourth.
- In the fourth run the hero's strike hit the demon for 2 (36,117 to 36,115) while its `+0x200` was `0x10`, its AI's state 0 and its action 3, and `0x534FAB` was reached with the bit set; in the third a miss reached it so.
- Each later cast showed the bit set in its action 4 and the same clear from `0x5293E9` at its act; at the state 6's end `0x52FA63` was reached with the bit clear, and the melee followed at the next tick.

The claims it bears: docs/re/fight.md, "Sides".

## Melee: the start's outlaws coming on

**Seen** 2026-11-10 for #2489 under the driver of #448, beside the game: the first group of the start's outlaws, three thieves 313, three thieves 308 and the black magician 267, coming at the hero.
9 of their 10 come-ons ended at a run.

The claims it bears: docs/re/fight.md, "Melee: the AI's state 4".

## At range: a thief of 50,41 losing the hero beyond 800

**Seen** 2026-10-25 for #972 (#227, its check 26) under the driver of #448, twice: the thief 308 of 50,41, about 3251,2659, shooting at the hero.
With the hero about 630 off, it shot from where it stood, its target the hero.
With the hero walked out to about 875 north-east, and in the second run to about 940 west, it dropped its target as its shot ended and went back to its idle steps about its place, never coming at the hero.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8".

## Across a building's levels: the launch test each frame

**Seen** 2026-11-26 for #3857 under the driver of #448, at the merchant's house of "Across a building's levels: casts, arts and shots at the merchant's house of 50,40" above: a probe at the launch test (`0x51D840`) found it run twice a frame.

The claims it bears: docs/re/fight.md, "Across a building's levels".

## Bosses and champions: the start's boss 689 after a bear

**Seen** by 2026-10-23 for #630 under the driver of #448: the save `start-seraphim` loaded, the hero at 1425,3547.
The boss 689, peaceful to the hero, at 1414,3541, was in the AI's state 4 with the creature 471 for its target, a hostile bear of the type 537 and level 11, which had the boss for its own target in the same state.
The boss stood at level 13 and 733 health.

The claims it bears: docs/re/fight.md, "Bosses and champions".

## The archers: the Wood Elf's arrow beside her

**Seen** by 2026-11-29 for #3983 by the maintainer, playing the original: the Wood Elf's arrow leaves beside her, once she has swung her bow aside with her left hand, not from the bow held drawn before her.

The claims it bears: docs/re/fight.md, "The archers".

## The hero's attack: a hold's strikes traced

**Seen** 2026-10-23 for #707 under the driver of #448: the Seraphim of level 1, her button held through five strikes, the hit's test (`0x4EA1F0`) and the motion's queue (`0x5491F0`) of the hero traced.
At the step that landed a strike's hits, with the button held and the target alive within the band, the action queued the next strike's clip and stayed in its sub-state 1.
Her two one-handed clips, 1.9 s each at 1.54 · 1.25, began 867 ms apart, and their hits came 833 to 883 ms apart.
The first test of a strike's hit came 0.20 to 0.25 of its clip in.

The claims it bears: docs/re/fight.md, "The hero's attack".

## A hero's chain: from the click to the shot

**Seen** in the runs of "A hero's chain: the Mage's runs" above: in 13 presses of the Mage's button on the goblin, the shot started 0.22 to 0.25 s after the click's state 1.

The claims it bears: docs/re/fight.md, "The hero's attack".

## The damage's numbers: their colours and their rise

**Seen** 2026-10-22 for #470 (#227, its check 22) under the driver of #448: the Seraphim on bronze striking the goblin 1231 of 51,39 and struck by it, at the zoom 1 and 1024 × 768, a screenshot about every 33 ms.
The damage she dealt showed over the goblin in pure yellow (its brightest pixels about 250, 250, 0), the damage she took over her in pure red (about 250, 0, 0), in the game's serif digits a few pixels right of the head.
Each number came within a frame or two of the health's fall, stayed at full strength about 0.7 s, and was gone 1.5 to 2.2 s after the hit.
It rose about 30 pixels in its first 1.3 s, and never sideways.

The claims it bears: docs/re/fight.md, "A strike's resolution".

## The resistances' factors: the Dwarf's four

**Seen** in the run of "The damage's multipliers: the Dwarf's items and spent points" above, his values read by the driver's `stats` as exact floats.
His raw resistances were 145.14, 67.08, 144.48 and 48.24, the physical, the fire, the magic and the poison, and their factors 2.5464864, 2.0639439, 2.217646 and 2.5924351.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## An NPC's values: the x87's precision and the exact floats

**Seen** 2026-10-23 for #589 under the driver of #448, its `stats` reading the floats exactly.
Its `fpu` read the x87 control word `0x027F`, 53 bits, in the render thread's frame where its commands run, in the stats' recomputation (`0x5796A0`) and in a strike (`0x56B130`).
The type 200 at level 31 had `A` 142, its multiplier the float 1.4299999475, and the type 51 at level 78 had `D` 851, its multiplier 4.2599998.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## An NPC's values: the skeleton warrior 32's fist fight

**Seen** 2026-10-23 for #588 under the driver of #448, with `tools/game/compare.py stats` of #587 over the types that the scripts make: the skeleton warrior 32, unarmed, had `A` 47 and the attack speed 153 at level 10, and 180 and 182 at level 40.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## The hero's levels: the masters about the start

**Seen** 2026-11-16 for #2762 under the driver of #448: a probe at the idle handler (`0x542B20`) read the master `+0x251` of the 83 creatures about the start of a Seraphim's game, 0 for each.

The claims it bears: docs/re/fight.md, "The hero's levels".

## Health: the Dwarf's most at level 1

**Seen** in the runs of "The heroes of level 1: their values in new games" above, for #492: the Dwarf of level 1 had the most health 138.

The claims it bears: docs/re/fight.md, "Health".

## Health: the boss 577's most

**Seen** 2026-10-23 for #579 under the driver of #448, with `tools/game/compare.py` of #574: the boss 577 of 55,39 at level 3 had the most health 196.

The claims it bears: docs/re/fight.md, "Health".

## Health: the regeneration's ticks probed

**Seen** 2026-10-23 for #616 under the driver of #448: the Seraphim of level 30 alone at the stable of 64,41, no hostile within 40 cells, 20 s a run (the conformance suite `regeneration` of #609).
She regained 4.55 health a second.
A probe of her update found it every 100 or 117 ms, its argument 0.1 or 0.117, 6 or 7 frames at 60 frames a second, 108 ms on average.
Her accumulator changed at each of the 18 resets of `0xAD6EFC` in 2 s and at no other time.

The claims it bears: docs/re/fight.md, "Health".

## The burst without VIOLENCE: a zombie 36 killed

**Seen** 2026-11-03 for #1264 under the driver of #448, the installation's `Settings.cfg` holding `VIOLENCE : 0`: a zombie 36 killed by the driver's `kill`, the objects' makers traced, made no 800 and no 779, only the cloud 809 and the burst's sound.

The claims it bears: docs/re/fight.md, "The other deaths of class 5".

## The bodies' end: Granny's log at deaths

**Seen** 2026-11-22 for #3378 under the driver of #448, in about 90 runs of a new game: creatures made by the driver's `spawn` (eight ogres 39 and four trolls 49, or eight goblin warriors 76), killed by its `kill`, by the hero's clicks or by the Seraphim's spin attack 1069, then the driver's `quit`.
- Each death logged Granny's failed removal of a control (`cGranny::freeControlForSequence()`) once in the game's log: 12 lines for 12 kills, 8 for 8 and 3 for 3, the deaths by the hero's own strikes as by the driver's.
- At the game's end the cache's flush (`cGrannyModelManager::flushCache()`) counted 8 instances of the ogres' model and 4 of the trolls' where none had died, and 16 and 8 where all had.

The claims it bears: docs/re/fight.md, "The bodies' end".

## The bodies' end: the medium spiders' young

**Seen** 2026-11-10 for #2504 under the driver of #448, probes at `0x540034`, `0x540081`, `0x540296` and `0x54045E`.
`+0x2B5` was 0 for the world's creatures, the spawned spiders and the hero alike, and the local player's id (`0x7D84A0()+0x14`) 1.
Three medium spiders 75 killed, their count of young 2, were hidden at their first tick of lying, and no small spider was made.

The claims it bears: docs/re/fight.md, "The bodies' end".

## The health rings: the Seraphim shooing a town's children

**Seen** in the run of "The hero's defence: Shift among a town's children" above, in its frames: the Seraphim's ring showed after each shoo, faint some 0.8 s after the look that cleared her fight stance's bit, and gone a second after that look.

The claims it bears: docs/re/fight.md, "The health rings".

## The health rings: the hero's own poison in the cave of 38,98

**Seen** 2026-11-19 for #3045 under the driver of #448, in the cave of 38,98: the ghosts' strike from nobody poisoned the hero, and its poison's strikes, once a second from right after the first ghost's strike, came from the hero itself (the strikes' trace: the attacker 1, the defender 1).
The hero's own ring showed with nothing hostile near, and probes of the render's two stores of the ring's timer (`0x599A96`, `0x599A8E`) logged nothing over 15 s while it showed.

The claims it bears: docs/re/fight.md, "The health rings".

## The effect 10 below 0: two goblins

**Seen** 2026-12-08 for #4597 under the driver of #448.
The shipped Dwarf, imported into the Ancaria campaign on bronze, under the god mode at 3470,2779; two goblin warriors 76 of the level 10 spawned hostile and immortal three cells off, each of the resistances 10.327272, 10.011765, 0 and 1.8 (the physical, the fire, the magic and the poison) and their multipliers 1.269414, 1.269414, 1.2357372 and 1.2901381.
The driver's `effect` gave the first an effect 10 of −50 and the second one of −1, each for 120 s, and its `stats` read them after.
- The first's poison resistance read 0, the second's 0.79999995.
- Their other three resistances and the four multipliers stayed as they were.

The claims it bears: docs/re/fight.md, "The poison".

## The Vampiress's magic resistance: her shield's own

**Seen** 2026-12-08 for #4597 under the driver of #448.
The save `all-arts-vampiress`, the Vampiress of the level 1 on bronze at about 22:34, her shield 7905 in the slot 12 and her sword 7906 in the slot 13; her stats recomputed by the driver's `effect` of a thousandth to `A`'s multiplier and read by `stats`.
Traced: the items' resistances' adds of the recomputation (`0x57A3E3`, the magic's add: the item's record's least and most physical damage `+0x1C` and `+0x24`, its `D` `+0x2E`, its four resistances `+0x32` to `+0x38`, and the stats' magic resistance before the add), the item loop's step (`0x57A2C7`) and the recomputation (`0x5796A0`).
- Two items reached the adds in each recomputation: the first of the damages 0 and 0, the `D` 8 and the resistances 4, 0, 1 and 0, the shield; the second of the damages 21 and 23, the `D` 3 and no resistance, the sword; the magic resistance 0 before the first's add.
- Her day form (the stats' type 6, the attributes 26, 22, 21, 22, 0 and 21): the resistances 6, 1.2352941, 1 and 1.72.
- Her night form, taken by `arts make 1022 1` at night (the stats' type 7, the attributes 33, 22, 21, 18, 0 and 26): 5.818182, 1.2352941, 1 and 1.92, the same two items with the same resistances in each recomputation, and the same after a later recomputation.

The claims it bears: docs/re/fight.md, "The poison".

## A fill of no groups: a soldier's take-ups at its timer

**Seen** 2026-12-08 for #4597 under the driver of #448.
The Seraphim's new game on bronze, at the level 3 by the driver's `level` under the god mode, put by its `cell` at 3085,2458 in the fill of 48,38 (its creatures of the levels 24 to 27), the zoom 2; the fill's soldier 279 1036 standing at 3105,2441 with its bow, its other archers the 279s 1033, 1035 and 1039 and the 307s 1040 and 1041.
The hero walked to and fro by the driver's `go` every 1.07 s between the cells 1036's plus (−7, +7) plus or minus (5, 5), 474 to 646 off it at its looks, for 440 s.
Traced:
- `sdk_WAKE` (`0x59F580`) with its creature and its return, the alarm (`0x46AE70`) with its return and its three arguments, and its event `0x100` to a member (`0x46B311`);
- the take-up (`0x54428E`), the event `0x100`'s case (`0x52FA63`), the shot's order (`0x4DC9B6`) and end (`0x4DFD47`), and the idle action that the look gives (`0x547863`);
- for the last 186 s, the look's gate (`0x5474AB`: the creature, the distance and the hero's action) and the timer's wake (`0x53949A`) with its creature.

A gap is the time from a shot's end to the archer's next shot's order in which every look found the hero walking and 401 to 800 off.
- The look's gate read the group (`+0x249`) 0 on each of the 16 hostile creatures that it gated.
- No alarm was raised.
- 17 gaps of 1036: each taken up at its own timer's wake, 2.66 to 5.27 s, the median 3.63 s; 4 of them in the frame of a look that gave it the idle action, the timer's wake logged after that idle action and before the take-up.
- The timer's wakes of every creature over the last 186 s: 80 of 1,297 in a frame where the look gated that creature, where its gates' share of the 6,260 frames would give 16.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8"; docs/re/ai.md, "Groups".

## A fill's pack between its shots: the group's alarm traced

**Seen** 2026-12-08 for #4597 under the driver of #448.
The setup of "A fill of no groups: a soldier's take-ups at its timer" in a new run of the program, whose fill of 48,38 rolled otherwise: the look's gate read the group 9276 on the 307s 1038, 1043, 1044 and 1047 about 3116,2449, the group 8484 on three creatures of the types 260, 266 and 306 about 3074,2500, and 0 on the others, the soldiers 279 1037, 1039, 1042, 1045, 1046, 1048 and 1049 among them.
The hero, put at 3107,2454, walked to and fro every 1.07 s between the cells 1043's plus (−7, +7) plus or minus (5, 5) for 300 s; every probe of that entry traced from the start.
Gaps as there: 456, 430 of the pack (1043 143, 1047 103, 1038 98, 1044 86) and 26 of the soldiers 1046, 1042 and 1048.
- 292 of the pack's were taken up in a frame where the alarm woke the archer (`sdk_WAKE` returning to `0x46B33B`): 0.088 to 5.319 s, the median 0.33 s, the mean 0.55 s; 194 through the take-up and 98 through the event's case; of the alarms in those frames, 784 called from the idle action (returning to `0x54EB1E`) and 64 from a take-up (to `0x5442E1`).
- 112 of the pack's were taken up in a frame of an alarm with no wake of the archer: 104 through the event's case and 8 through the take-up, 0.102 to 4.484 s, the median 0.99 s, the mean 1.72 s; the alarms there 112 from a take-up and 55 from the idle action.
- 16 of the pack's were taken up at the archer's own timer's wake, 0.219 to 5.133 s, the median 4.41 s.
- 10 of the pack's, 0.30 to 3.07 s, the median 0.53 s, had no wake of the archer from its shot's end to its take-up.
- The soldiers': 21 at their own timer's wake, 1.30 to 5.28 s, the median 3.73 s; 5 with no wake from the end, 0.65 to 1.41 s.
- The timer's wakes of every creature: 244 of 2,917 in a frame where the look gated that creature, where its gates' share of the 16,919 frames would give 43.

The claims it bears: docs/re/fight.md, "At range: the AI's state 8"; docs/re/ai.md, "Groups".

## The wins: a new game's and an import's

**Seen** 2026-12-08 for #4728 under the driver (docs/03 §3.8): the counts of the player's statistics record (`0xAA5598`, its bytes `+0x5704 + d`) read by `wins` and added through the original's own `0x424CF0` by `win`, the games left through the menu's Quit (`main-menu`), the hero exported and imported through the choice (`export`, `new-game --import`).

- A new Seraphim's game on bronze, the first since the original started: no wins.
  `win bronze`, then `win all` twice: bronze 3, silver 2, gold 2, platinum 2, niobium 2; the export into the slot 0 wrote `save/Hero00.pax` with those counts.
- The main menu, then a new Gladiator's game on bronze: no wins.
  `win all` four times: each count 4.
- The main menu, then the import of the slot 0 on bronze: bronze 3, silver 2, gold 2, platinum 2, niobium 2, the file's, not the game before's.
- The exported `save/Hero00.pax` was removed after the run.

The claims it bears: docs/re/fight.md, "What opens the levels".

## Sides: when quest 74's demon starts and ends its clip

**Seen** 2026-12-09 for #4866 under the driver of #448, three runs.
- The setup: the Seraphim's save in the throne room at 6059,2509 of "Sides: quest 74's demon's emerging bit through its fight", loaded at each run, `god on`, the undead about her killed, then `script HornTot74`.
- The probes, each reading the demon's slot in play `+0x64` and its `+0x200`: `CreateNPC`'s store `0x4833C3`; the standing action's sub-state `0x65` at `0x544B7B`; its sub-state `0x66` at `0x544DC3`, with Granny's clock and the clip's start and end as the action had read them (`ESP+0x3C`, `+0x4C`, `+0x1C`); the type 53's turn `0x544ECF`; the creature's play of a slot `0x5930B0`.
- In each run the demon had no slot in play at its making, and its sub-state `0x65` came at the next world's tick, 42, 61 and 128 ms after the store, playing the slot 154 through `0x5930B0` with one loop at the rate 1.0.
- The clip's start and end, read at every tick after, lay 7.1733 s apart on Granny's clock in each run, the start the clock's value at the tick of the sub-state `0x65`.
- Granny's clock ran as the performance counter did, 7.1837 s against 7.1836 s across the first run's ticks, and stood under the menu: the second run's save through it, 14.2 s long, moved the clock on by 0.117 s.
- The ticks came every 0.083 to 0.133 s, and the demon turned at the first tick that found the clock at or past the clip's end, 127, 93 and 44 ms after it.
- From its making to its turn, by the performance counter: 7.342 s in the first run and 7.344 s in the third; the second run's save stood the time in between.

The claims it bears: docs/re/fight.md, "Sides".

## Sides: quest 74's demon saved in its clip and loaded

**Seen** 2026-12-09 for #4867 under the driver of #448.
- The setup: the second run of "Sides: when quest 74's demon starts and ends its clip", saved through the menu 2.83 s into the demon's clip on Granny's clock, then loaded twice through the menu, the probes of that entry set; at the second load the probe of the sub-state `0x66` read the glow's state, level and phase (`+0x60`, `+0x68`, `+0x6C`) too.
- At each load the creature's play of a slot `0x5930B0` asked the slot 154 for the demon with one loop at the rate 1.25, before the load's end.
- From the load's end on, the sub-state `0x66` read the clip's start and end 5.7387 s apart on Granny's clock, the start the clock's value at the first tick, the demon's `+0x200` `0x10`, its side 3 and its flags word `0x80001`, at the level 1 with 2,748 health.
- It turned hostile at the first tick at or past that end, 5 and 22 ms after it, its side 2 and its flags word `0x80201` after.
- At the second load's end its glow stood in the state 13 at the level 1.0 in its falling phase; it fell by about 0.2 a second and ended 5.0 s after the load's end, 0.7 s before the clip's.
- A frame 1.2 s after the first load's end showed the demon's model whole and white over the summoning's pentagram.

The claims it bears: docs/re/fight.md, "Sides".

## Sides: the add-on's demon 185 through its emergence

**Seen** 2026-12-09 for #4868 under the driver of #448, two runs.
- The setup: the Underworld campaign's start with the shipped Dwarf (`hero06.pax`) on bronze, saved at once and loaded for the second run, `god on`; Vilya's dialogue opened by a click on her and its OK pressed, so that the ritual, `tor_beschworen1`, `tor_beschworen2` and `demon_erscheint` ran as their timers run them.
- The probes: those of "Sides: when quest 74's demon starts and ends its clip", the end of another type's clip `0x544F1F`, the clear `0x4FC8E0` at `0x4FC8E4` with its mask and its caller, and in the second run the stop's clear `0x54E77B` and the AI's state 6 `0x51CFD0` with `+0x200`, the sub-states and the action; the driver's `creatures` about every 0.8 s.
- The type 185 was made at 6259,3870 with `+0x200` `0x10` and no slot in play, at the level 1, a boss of 760 health, peaceful on the side 3 with the flags word `0x80000`.
- Its sub-state `0x65` came 130 and 113 ms after its making and played the slot 154 with one loop at the rate 1.0, its start and end 4.464 s apart on Granny's clock.
- `demon_handelt` ran 2.50 s after the making; at the next tick its `+0x200` read 0 while it still stood in the sub-state `0x66`, the stop's clear and `0x4FC8E0` not reached for it.
- At the tick after that the AI's state 6 began with the bit clear, 2.60 s after the clip's start in the second run; at the next the cast's action 4 showed the bit set, and `0x4FC8E0` from `0x5293E9` took it off in that tick, 2.63 and 2.72 s after the clip's start; the sub-state `0x66` of the slot 154 was not reached again, nor its end.
- The cast's state lasted about 1.8 s; then it walked toward Vilya (the AI's state 2 of the sub-state 100, the action 1), played its slots 79 and 80 through the sub-state `0x65` at the rate 1.4, its `+0x200` `0x10` again while the 79 played, and `hq_dlg_anzeigen` deleted it 12.5 s after its making.
- It stood peaceful on the side 3 with the flags word `0x80000` at every reading.

The claims it bears: docs/re/fight.md, "Sides".

## The bit `0x10`: the hero struck through 1003, 1010, 1017, 1018 and 1019

**Seen** 2026-12-09 for #4869 under the driver of #448, on bronze, one hold of the original.
- The setup: the saves `all-arts-seraphim` and `all-arts-gladiator` (each art at level 1), the hero raised to level 10 by `level 10` (the Seraphim 317 health, the Gladiator 381) but in the first run, the Seraphim's at level 1 (119), and moved to 3250,2511 or 3250,2500 on the ground.
- The attackers: the fill's thieves 313 of level 2 about 3249,2511, goblin warriors 76 of level 1 made hostile beside the hero by `spawn`, and a goblin mage 127 of level 1 made hostile 5 cells off and woken.
- Each run: `god off`, `heal`, `arts ready`, `arts make ART TARGET` on a goblin beside the hero, then `god on` once the art was over.
- The probes: the preset `strike`; `0x534FAB` with the struck one's id, `+0x200`, `+0xFC`, `+0x150`, `+0x152` and `+0x14`; the executor's entry with the same fields, the Seraphim's `0x5038F0` and the Gladiator's `0x4FF0B0`; `0x53213F` with the sound's id and the struck one; `0x5325BD` with the number's colour and value; `0x532635` with the struck one.
- 1018, five runs: the bit stood from the art's first run to its end's run (the sub-state 2), 6.9 to 7.1 s later in the three runs traced to it; 21 strikes that landed in it took her health, 6 to 14 each, among them the mage's spell of 8 (its number and burst, no sound); at level 1 the seventh, of 13 at her last 2, killed her 3.3 s into the clip, before the art's act.
- 1019, one run: the bit stood 2.0 s, to its end's run; 4 strikes of 9 to 11 took her health, the last in that end's run before its clear.
- 1017, three runs: the bit stood from the first run to the landing, 0.62 to 0.70 s, and the art's end came 0.43 to 0.55 s later; a thief's strike of 12 took her health in her flight (`+0x14` `0x44108000`) and another's of 12 before it; the other strikes in the bit missed.
- 1010, six runs: the bit stood 0.8 s, from the take-up to the let-go; goblins' strikes of 7 and 10 in one run and of 7 in another took his health; the others in it missed.
- 1003, six runs: the bit stood from the first run to the landing, 0.23 to 0.32 s, and the art's end came 0.4 to 0.55 s later; three goblins' strikes of 6, 7 and 7 took his health, the last in his flight (`+0x14` `0x4108008`), one in the tick of the first run.
- Each of the 32 strikes that left the hero alive reached `0x534FAB` with `+0x200` bit `0x10` set; each made its number, of the colour `0xFFFF0000` and the damage's value; each but the spell's reached the sound's call, with the ids 535 to 540 for the thieves and 550 to 552 for the goblins; each of a fiftieth of the most health or more made its burst, and the Gladiator's 6 none.
- Frames every 0.6 s through 1018 showed the red numbers rising over the Seraphim's head while she charged the art, her blood on her.

The claims it bears: docs/re/fight.md, "A strike at a holder of the bit `0x10`"; docs/re/arts.md, "The Seraphim's", "The Gladiator's".

## The shots' chain: a dryad's far arts from beyond 1,000

**Seen** 2026-12-10 for #4922 under the driver of #448, on bronze, one hold of the original.
- The setup: the Wood Elf's new game under the god mode; two dryads 218 of the level 5 made hostile and immortal 3 cells off her by `spawn 218 --count 2 --level 5 --hostile --immortal`, 1082 and 1083, each with a bow in hand at its traced shots; the strikes on them took no health.
- The play, for about 12 minutes: the hero put by `cell` some 795 off the dryad 1082 and at times 1,040 to 1,630 off, and in cycles of about 10 s `arts ready` and `arts make 1008 1082`, her homing blade striking the dryad.
- The probes, by `trace ADDR --stack`: the state 8's decision `0x4DC4B5` (the distance, the mark, the AI's state and sub-state, the action and its sub-state, the chain, `+0x120`); its raise `0x4DC51A`; the specials' cases `0x4D86A0` (`0x20E`) and `0x4D89C5` (`0x210`); the far order `0x4D8960` (the art); the executor's action 5 `0x50C7B9`.
- The shot's probes: its start `0x4DCCFD` (the chain, the dword `+0x18C` with the projectile byte `+0x18E`, `+0x184`), its rate `0x4DCD0D`, its distance's test `0x4DCE2E`, the state 8 there `0x4DCE48`, and from the run's middle on the arrow's release (the sub-state 2, `0x4DF099`) and the end `0x4DFD47`; the preset `strike`.
- 1082 decided 461 times in the state 8, its specials running the `0x20E` case 467 times and the `0x210` case 11 times, and ordered 69 far arts: 29 of 1062, 20 of 1004, 20 of 1008.
- Its `0x20E` decisions standing or moving, by the distance, with the far orders among them: 250 to 650, 4 of 27; 651 to 800, 52 of 357; 801 to 1,000, 3 of 21; beyond 1,000, 8 of 36, all standing.
- 33 of those 36 came 17 to 117 ms after a strike of the blade on 1082; the other three were each the first decision after a shot's end, the hero having been moved off by `cell` since that shot's start.
- The orders at 302, 310, 317 and 578 were each followed in the same update by a plain shot, `+0x184` 0 and no projectile, `+0x120` left at the art.
- Farther, standing, the executor wrote the action 5 an update after the order (some 0.1 s) and the shot started an update later; 62 arts started so, from 671 to 1,333, each with `+0x184` 1 and the projectile `0x3E` (26), `0x04` (19) or `0x08` (17).
- 1082's 355 plain shots started from 299 to 798.
- `0x4DCE48` was reached 10 times, each at an art's start from 1,042 to 1,333, the AI's state and sub-state 0 there.
- Two of the ten were ordered at 795 and 792 and started at 1,182 and 1,147, the driver having moved the hero between.
- The three arts that started from 952 to 991 did not reach it, nor any plain shot.
- At the update after each, 17 to 133 ms later, the decision found the action 5 in its sub-state 1 and reached `0x4DC51A` with the chain 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6000001, then 1.7000001 three times; each next shot started at 0.1 more, up to 1.7000001.
- The raised shots traced to their end released the arrow 250 to 333 ms after the start and ended 350 to 450 ms after it, as unraised ones did.
- One raise's decision, at 1,145, rolled 1008: no executor followed, and the next decision, 0.88 s later, found the state 8 standing, `+0x120` 1008.
- One order at 778, the dryad walking (the action 1), was not made: 0.47 s later the dryad decided again in the state 8, a cell nearer, and shot a plain arrow.
- The chain at 1082's shots' starts never fell: 124 at 1.0, 9 at 1.1, 10 at 1.2, 129 at 1.3, 1 at 1.4, 104 at 1.5, 1 at 1.6000001, 39 at 1.7000001.
- Its rates there: 1.82 at 1.3, 2.1 at 1.5, 2.38 at 1.7000001.
- The release, from the start, rounded to 50 ms: within 250 ms in 3 of 88 shots at 1.82, 7 of 104 at 2.1 and 17 of 39 at 2.38; the median 333, 317 and 300 ms; the end's median 434, 433 and 417 ms.
- 1083 decided 210 times in the state 8, its specials running the `0x210` case 211 times and the `0x20E` case 39 times, and ordered no far art in the state 8, 12 of its decisions beyond 1,000; its one far order, of the mark `0x20E` at 371, came outside the state 8's decision.
- Its 201 plain shots started from 305 to 800 at the chain 1 and the rate 1.6, the release 300 to 400 ms after the start in all 70 traced.

The claims it bears: docs/re/fight.md, "The shots' chain", "The archers"; docs/re/ai.md, "The other marks".

## The effect 31's pass and its glow probed

**Seen** 2026-12-15 for #5016 in the running original under the driver of #448, at 60 frames a second: a new Seraphim game on bronze, the hero onto 3283,2533 under the god mode, the two goblin warriors there killed by the driver's `kill`.
- Probed: the effect 31's block after its steps (`0x562EED`: the whole value in `EAX`, the art in `ESI`, the bearer), the glow's branch (`0x562EFD`) and its object made (`0x562F2B`), the block past the glow (`0x562FBD`), and the effects that the stats' update hands its taker (`0x562DD6`).
- The driver's `effect 31 0 --art A --seconds 10` on the hero, four times, the frames taken at once after it:

  | `A` | The whole value after the pass | The art after it | The glow | Taken |
  |---|---|---|---|---|
  | 1 | 0 | 0 | made | 7 frames later |
  | 500 | 1 | 499 | none | 7 frames later |
  | 0 | 0 | 0 | made | 6 frames later |
  | 2 | 1 | 1 | none | 7 frames later |

- Each effect reached the block once, at the first tick after its adding, and its taker at the next.
- At the arts 1 and 0 a green halo stood about the Seraphim's figure, rising over her head, in the frames 0.38 and 0.42 s after the glow's making, and at the art 1 it was gone in the frame at 0.77 s; at the arts 500 and 2 no green showed, the blue butterflies of the art 500 circling her head.

The claims it bears: docs/re/fight.md, "A strike's resolution"; docs/re/effects.md, "The generic system's flashes".

## The long bow's hand under the driver's wear

**Seen** 2026-12-16 for #5421 under the driver (docs/03 §3.8): the save `all-arts-mage`; the driver's `wear 1733`, the slots read.
The long bow went into the slot 12, the left hand (docs/re/equipment.md), so that in "The Wood Elf's attack speed below 100" the long bow put on by the same command was in her left hand's slot 12, and the item 3809 in her right.

The claims it bears: docs/re/fight.md, "An NPC's attack, defence and damage".

## The guns' fall-off: the Dwarf's musket and pistol near and far

**Seen** 2026-12-20 for #5802 under the driver (docs/03 §3.8), in two games on bronze under the god mode.
- The first: a Dwarf's new game of the Ancaria campaign, the hero of the level 1 at 3470,2779; the driver's `wear 1853` put a musket 1853 of its type's record into his slot 13, and his `stats` gave each kind's least and most 0.
- Goblin warriors 76 of the level 1, made hostile and immortal by the driver's `spawn` and held still by its `hold`; the hero's plain shots by clicks on a goblin, his `Attacke` 1080 by the driver's `arts make`, the hero moved off for the far shots by the driver's `cell`.
- Traced: the presets `strike` and `chance`; probes at `0x56D219` (the sum `[esp + 0x30]` and the attacker `EBP`), at `0x56D2B7` (the distance in `EAX`) and at `0x56D47C` (the sum).
- From 143, the musket: `A` 25.5 against `D` 13.39; the physical 15 against the resistance 6.618, the other kinds 0; the sum 10.4078 at both probes; four hits of 10.
- From 675 (the hero at 3470,2764, the goblin at 3471,2777), the musket: `A` 21.8875; the physical 15.062, 15 times the survival's raise after the first minute played; the sum 10.464 before the block and 5.9794 after it; three hits of 6.
- From 675, his `Attacke` 1080 with the musket: each shot's sum 8.4154 before and 4.8088 after; eight hits of 5.
- From 675, the pistol 1855 put on by the driver's `wear 1855`: the sums 32.91, 39.09, 39.56, 28.45 and 31.66 before, 9.40, 11.17, 11.30, 8.13 and 9.05 after; hits of 9, 11, 11, 8 and 9.
- The second: the installation's Dwarf (`hero06.pax`, the level 29) by the driver's `new-game --import 6`; the bar's third weapon slot selected the set holding his musket 72 of the type 1853 in the slot 13 and nothing in the slot 12, and his `stats` gave the physical 69 to 91 and the fire 20 to 27.
- A goblin warrior of the level 29, immortal and held; from 122: the physical 255.2 to 284.1 and the fire 67.2 to 86.7 against the resistances 28.73 and 27.87, the sums 290.5 to 315.8 at both probes, hits of 290 to 316.
- From 805 (the hero at 3470,2764, the goblin at 3470,2779): the sums 275.9, 326.3, 335.9 and 309.4 before, 126.4, 149.5, 153.8 and 141.7 after; hits of 126, 149, 154 and 142.

The claims it bears: docs/re/fight.md, "A strike's resolution", "A gun's shot"; docs/re/items.md, "Example: a base musket".
