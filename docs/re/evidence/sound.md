# The evidence of docs/re/sound.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## A click on a 361, alone and under a goblin

**Seen** 2026-12-13 for #5107 under the driver (docs/03 §3.8), in a Gladiator's new game of the Ancaria campaign on bronze, the hero by a pond at 3209,2510.

- Traced: `0x617500`, after the mouse handler's pick, with the object it picked (`eax`); `0x617536`, the post of (9, `0x5C`); and `0x67E645`, the event's case in the sound manager.
- The driver made a creature of the type 361 of the level 5, peaceful and with no dialogue (the id 1060) at 3212,2513; `point` gave it the screen point 539,539, and a press of the left button there picked 1060, and the post and the case were reached in the same frame.
- The hero teleported to 3182,2527 and the world paused by the driver, a 361 (1239) and a hostile goblin warrior 76 of the level 1 (1241) stood on the one cell 3184,2529, `point` giving both 512,477.
  Presses of the left button at 512,440 and at 512,400 each picked 1241, the goblin, and reached the post and the case.
- A press at 600,560, on the pond's water, picked nothing (0) and reached neither the post nor the case.

The claims it bears: docs/re/sound.md, "The hero's comments".

## The fight's sounds traced at the Seraphim's start

Read in Ghidra 2026-10-23 (#708, #709), **confirmed** by code unless marked, and seen with the driver of #448 (the Seraphim of level 1, the button held on an immortal goblin warrior of level 1 for three spells of 15 s, the god mode on: `trace sound-pick`, the `sound` group, a trace of `0x6852B0`).

The claims it bears: docs/re/sound.md, "The fight's sounds".

## The voice function checked for every creature type

**Checked** 2026-10-23 for every type (#710): `0x6852B0` called in the running original from a second Frida session for each type, the groups 1, 2, 3 and 7 and the specials 1 and 2, with `rand()` controlled and the play and the waits' test stubbed, gives each of the 118 cases the same values for all its types: the profiles, the rolls one in 1 to 7 (the thief's case one in seven for `ATTACK`, five for the hits; the death forced in every case that speaks), the waits of 1, 1.5, 2, 3, 4, 5, 10 or 20 s, and the special lines' fixed ids of 23 types.

The claims it bears: docs/re/sound.md, "The fight's sounds".

## Chained strikes' voices and 2D playback in the fight

**Seen:** a strike that the held button chains (docs/re/fight.md, "The hero's attack") starts in sub-state 1, not 0, and calls no `ATTACK`: the hero's voice took group 1 three times in the 45 s of strikes, the goblin's, whose own strikes chain too, 32 times.
Of those 32 the goblin's line (2031, group 1) was picked and started 15 times, of its 42 `NORMALHIT`s 11, of the hero's 21 `NORMALHIT`s 4 (1008 or 1009, group 2): the hits about as the roll of one in four gives, the goblin's `ATTACK` about twice as often, though `0x6852B0` picks a line only once its roll gives 0 (**hypothesis**: another caller picks the profile's group 1 too; not read).
- **Seen:** every sample of the fight started through `AIL_start_sample`, none through `AIL_start_3D_sample`: `playSFX` takes the 2D path when the sound manager's `+0x80` is 0 or the channel has no 3D sample (**hypothesis**: the driver's settings leave the 3D provider off).

The claims it bears: docs/re/sound.md, "The fight's sounds".

## Sharifa falling unconscious as a hired follower

**Seen** 2026-11-22 in the running original (the driver of #448, `--mute`; the voice function and `playSFX` traced with their arguments, the function's two records by a probe at `0x685372`, the dying state and the strikes by their presets): Sharifa, the type 697, made by the driver's `spawn` beside the Mage in a new game, hired by its `hire` (her master the hero, her flags `0x300`), her health set to 1, and four goblin warriors of level 15 made about her.
- She fought them, one struck her dead (her health 5 to 0), and in the strike's frame the voice function was asked for her the group 2, which started her profile's line 20171, and the group 7, which started none.
  A tick later, 0.116 s, the dying state ran and asked the group 0 with the special 2, her own type and id, and `playSFX(20170, 0, 0.4833, 0.5, 1, her id, 1.0, 0, 0)` started her one line, 20170, 0.12 s into her hit's line, which it did not give way to: a creature peaceful to the hero is of the second list and never counts as speaking.
- She rose and fell again, and the line 20170 started again; white butterflies circled by her head as she lay.
- In a run before, the same follower made after some ten minutes of fights with spells at one place, the function was asked 17 times for her, casts, strikes, hits, deaths and the special 2 twice, and started no sample at all, while the goblins' lines sounded (**hypothesis**: the second list's 256 records were full of the effects' objects', which stay while the listener is within 1,200 pixels, docs/re/sound.md, "The records' reach" below, so that she had no record and the function left at its head).

The claims it bears: docs/re/sound.md, "The fight's sounds".

## Weapon swings in the air and within reach

**Seen:** the goblin's swings picked 503's group 5 at each of its strikes, the Seraphim's 500's group 5 at each of hers.
**Seen** 2026-11-22 (#3346) under the driver, the original muted, in a Gladiator's new game under the god mode: the two posts and the action's sub-state 0 probed with their values (`0x4E52B7`, `0x4EA6FD`, `0x4E5316`, `0x4E4E20`), the handler's two calls of `playSFX` with their arguments (`0x682702`, `0x6828D6`), the picks `0x4261D0` and the hit's test `0x4EA1F0` traced.
With his one sword 7900 (the class 1), a click on the ground with Ctrl held began the action's sub-state 0 with the target 0 in the click's frame, and in that frame the start's post (5, 2, 1, 1, 0, 6, 1, 140), one `playSFX(650, 0, 0.4875, 0.5, 1, 1, 1.0, …)` of 500's group 5 and the post of the sub-command 0; the hit's test then ran at each step of the strike, about 0.1 s apart, and `0x4EA6FD` posted nothing.
With a second sword in his other hand (the driver's `wear` into the slot 12, the class 8), each of 11 strikes in the air posted (5, 2, 1, 8, 0, 6, 1, speed) at its start and played one sample of 516's group 5 (712, 713, 714 or 715), its factor the speed over 300 times `w` × 0.5: 0.16435, 0.16620, 0.16806 and 0.16991 at the attack speed 100, and 0.36157, 0.36972 and 0.37380 at 220; none posted at `0x4EA6FD`.
One of them, of the factor 0.36972, had its sample's rate set to 38,354 from its own 44,100 (`AIL_set_sample_playback_rate`): the factor plus 0.5.
At an immortal goblin warrior 76 within reach, each of six strikes of his two swords posted twice at `0x4EA6FD`, 0.77 to 1.0 s apart at the attack speed 100, (5, 2, 1, 8, 0, 0, 1, 100), each with one sample of 500's group 5 at a factor of 0.4875 to 0.5097; the goblins' strikes at him posted there alike, (5, 2, 8, 0, 0, 0, the goblin's id, its attack speed), with 503's group 5.
Of the 57 starts in the sub-state 0, the 12 without a target, all his, posted the swing, and the 45 with one, 4 of his and 41 of the goblins', did not.

The claims it bears: docs/re/sound.md, "The fight's sounds".

## Target hit and parade sounds by strike record

**Seen:** the goblin's hits at the hero picked 502's group 1, its strikes that did nothing (the god mode) 502's group 2.
**Seen** 2026-11-22 under the driver (the Vampiress at 3250,2511 under the god mode, probes at `0x5320D0` and `0x532737` reading the record, the weapon and the damage): a goblin warrior's bare-handed strikes at her the records (0, 0, its id, the physical part 13, 8, 6, 9, 10), no weapon, the hits' fist; her sword's at a goblin the record (7906, its object 19, 1, 27) and the weapon 7906; a goblin mage's ball (its spell 53, the object 867) the record (867, the object 1408, the mage 1182, 9), `0x4280B0` true, and no sound at her in that frame.

The claims it bears: docs/re/sound.md, "The fight's sounds".

## Weapon calls, rates, volumes and plain arrow hits

**Seen** 2026-11-22 (#3343) under the driver, the original muted, in a Seraphim's new game under the god mode at the zoom 1, an immortal goblin warrior 76 made two cells from her: `playSFX` traced with its nine arguments, the volume and the pan it sets probed at `0x693E40`, the rate it sets and the sample's own at `0x693E7F`, the picks of `0x4261D0` traced.
Every weapon's call had the arguments above but its id, its `r` and its object, and every sample's own rate was 44,100.
The swings, 8 of her sword 7901 (500's group 5) at her and 30 of the goblin's bare hands (503's group 5) at it, had `r` one of 0.4875, 0.49306, 0.49861, 0.50417 and 0.50972 and the rate set 43,548, 43,793, 44,038, 44,283 or 44,528.
The sounds at the target, her sword's 3 `HIT`s and 5 `PARADE`s at the goblin, each in the frame of her swing and before it, and the fist's 7 `HIT`s and 23 `PARADE`s at her, had `r` 0.5 and the rate set 44,100.
Every sample at her, a swing's or a target's sound's, was set to the volume 0.3731 and the pan 0.5, and every one at the goblin to 0.3375 and 0.6365: the place's volumes 0.746 and 0.675 times the effects' level 0.5, whatever the `r`.
With the Wood Elf's bow 7902 put into her slot 12 (the driver's `wear`), her 8 shots each played the bow's `SHOOT` at her (`r` 0.5, the rate 44,100, the volume 0.3731), then 50 to 70 ms later, in one frame, the bow's `HIT` at the arrow, an object's id of its own each time, set to the volume 0 and the pan 0.5, and the bow's `HIT` at the goblin, the strike's resolution's, at 0.3375.
For three of those arrows the update's tail was probed too (`0x6A0073`, the answer of `0x678260`): it asked for the arrow's place 5, 10 and 12 times while the sample played and was answered none each time, where her own and the goblin's channels were answered every time.

The claims it bears: docs/re/sound.md, "The fight's sounds".

## 2D volume and pan probed on approaching creatures

**Seen** under the driver of #448 in the Seraphim's new game: a second-session probe of `0x678260` as creatures came at the hero (40 calls).
Every call's volume and pan came out as above to three decimals, as the creature at 813 pixels (0.097, 0.711), the one at 322 (0.571, 0.346) and the one beyond 900 (0, 0.515).

The claims it bears: docs/re/sound.md, "A sound's place".

## Event 6 and 11 list membership at the Seraphim's start

**Seen** (a trace of `0x67A7A0` at the Seraphim's start, 32,000 calls): the thieves and bandits, hostile to the hero, came with the event 6's sub-command 1, the rabbits, pigs and novices and the type 679 of the start, peaceful, with its 0, the fires `FX_FIRE_L` (type 886, which this reading first took for birds) with the event 11, the hero (id 1) with 0 into the first list by its id.

The claims it bears: docs/re/sound.md, "The idle noises".

## First-list states traced at sector 51,39

**Seen** 2026-11-25 (the driver of #448, the Seraphim's new game under the god mode at 3300,2560 of the sector 51,39, three dormant goblin warriors 76 there, an orc shaman 67 and two goblin warriors 76 made hostile beside her, a second Frida session reading the first list's records at `0x69CB23` at every tick for some 180 s):
- the dormant goblins standing 500 to 1,190 pixels off: 0 and 1 by turns, as their idle fidget's attack clip (79) took the strike's share to 31 and let it fall to 25, as on 2026-11-23 (docs/re/sound.md, "The motions' classes" below);
- a goblin running at her (the run's share 56, the move 0): 3, then 1 as it struck;
- the shaman casting (its slot 157): 2 from the tick its cast's share reached 6, back to 0 as its stand's share passed 50 with no cast left among its 16;
- a goblin following her as she ran away along a line (her run share 100): 4 from the tick its walk's share reached 62 and its strike's fell to 25, kept while it followed, its distance growing to 1,199 pixels, where its record was dropped; taken in again at 1,142 pixels as a new record (its 16 classes the stand's at first, its walk's share 12), 0, then 3 from its walk's 62 while she stood;
- three killed by the driver's `kill`: 6 at once, at the health 0;
- not seen: the state 5, no creature walking away from her within 500 pixels.

The claims it bears: docs/re/sound.md, "The idle noises".

## Idle noise pick counts for pigs and thieves

**Checked** at the start (the trace of `0x4261D0`, `sound-pick`): three pigs made 11 picks of 2011's group 0 in 64 s against 12.6 by these rolls, three thieves 38 of 2023 against about 30.

The claims it bears: docs/re/sound.md, "The idle noises".

## Ambient loops by sector nature and region music

**Seen** 2026-11-04 in the original under the driver of #448 (`--mute`, the Seraphim's new game, traces of `0x694510` and `0x696A90`, the manager's fields read at `0x69BD18`):

- in 50,39 by day the nature `0x40` and the loop `ATMO_WOOD`;
- in the capital's 17,13 by day (`+0x692` 6702, `+0xA36` `0xB0`), `0x696A90` answered 0 at each frame once the timer passed 180 s, and the stream stayed in the music's phase;
- in the mushroom forest's 24,13 by day (6701 on `0x40`), `ATMO_PILZWALD` (6712), not the grass's `ATMO_WOOD`;
- in 52,39 in the dusk (6550 on `0x40`), `ATMO_WOOD_NIGHT`.

The claims it bears: docs/re/sound.md, "The atmosphere by the region".

## Hero death music on the once-stream

**Seen** (2026-10-23, the driver of #448, the Seraphim's new game, `trace stream` and `0x694FE0`): each of the hero's deaths at the start called `0x694FE0(6505, 1, 0)` and opened `MUSIC_DEATH.mp3` (17.8 s), the first while the `ATMO_WOOD` loop played on the stream; the hero rose at the start some 5 s later and the death's music went on.
After it ended, in the start's building (sector 50,39, whose music is 6560), nothing was opened on the stream for over 7 minutes, neither the loop nor a music; moved to sector 52,39 (music 6550), the game logged `cMSS::playMusic (SOUND_FX_ATMO_WOOD)` at once.

The claims it bears: docs/re/sound.md, "A music played once".

## Peace stream alternation between music and ambience

**Seen** 2026-10-27 with the driver of #448 (the Seraphim's new game at 08:00, the region's music `MUSIC_WOOD01`, 6560, a trace of `0x694510` and probes of the manager at `0x69B770`):
- With the driver's default volumes of 0, the first phase was the ambient loop (`ATMO_WOOD` at 20 s) and the switch due every 180 s took the ambient loop again, as a music's volume of 0.001 or less does: `ATMO_WOOD` at 20.5, 200.4 and 380.4 s.
- With `--mute` (the game's volumes 64, every Miles volume set to 0 by the agent), `ATMO_WOOD` at 19 s and no `playMusic` for seven minutes, the hero moved to 54,42 meanwhile; the manager read `+0x698` 2, `+0xAF28` 1, `+0x6AC` 0, `+0x692` 6560, `+0x64` 7 (a crossfade's bit held), the stream B closed and the timer climbing to 180 s and set back to 160: the crossfade, its levels read back as 0, never ended, and the switch waited 20 s again and again (#1213).
- With the mute reading a stream's volume back as the game asked (#1213), the crossfade's bit cleared within 7 s, and the stream turned `ATMO_WOOD` at 19.9 s, `MUSIC_WOOD01` at 200.0 s and `ATMO_WOOD` at 380.0 s, 180 s each, the hero standing in the chapel of 50,39 by day.

The claims it bears: docs/re/sound.md, "The peace stream's alternation".

## Miles mixer and volume trace setup

Read 2026-12-01 in `Sacred.exe` and in `mss32.dll` (Miles Sound System 6.6g by its version resource), and **seen** the same day in the original under its driver (`--mute`, the Seraphim's new game at the zoom 1, a second Frida session on mss32.dll's volume calls, its mixer's levels and its mixed output; the levels set through the manager's own setters).

The claims it bears: docs/re/sound.md, "From the manager's level to the sound card".

## Miles mixer levels and peak amplitudes

**Seen**, the mixer's integer levels of a channel (of 2,048) against the law's, each to the integer, with the music and the other kind at 0:

| Sound | The manager's level | `v`, pan | Levels seen | Per channel |
|---|---|---|---|---|
| The idle line `CANCELMYIDLE_13_SERA`, a line by name | the speech 0.5 (64) | 0.5, 0.5 | 524, 524 | −11.84 dB |
| The idle line `CANCELMYIDLE_02_SERA` | the speech 125/128 (125) | 0.9766, 0.5 | 1,599, 1,599 | −2.15 dB |
| The hero's swings and the hits on it, at the hero | the effects 0.5 | 0.3731, 0.5 | 322, 322 | −16.07 dB |
| The same | the effects 125/128 | 0.7286, 0.5 | 981, 981 | −6.39 dB |
| A goblin's swings and the hero's hits on it, 2 cells away | the effects 0.5, then 125/128 | 0.3483 and 0.6803, 0.5327 | 281, 292 and 858, 892 | |
| An idle noise, not placed | the effects 0.5 | 0.2274, 0.6792 | 123, 155 | |
| The ambient loop's stream | the effects 0.5, then 125/128 | 0.5 and 0.9766, 0.5 | 524 and 1,599 | −11.84 and −2.15 dB |

The sounds at the hero had `v` 0.746 times the effects' level, not quite the 0.75 at the listener (**hypothesis**: the listener stood some 7 pixels from the hero's record); at 0.75 exactly the effects' 0.5 and 125/128 give 324 and 990, −16.02 and −6.31 dB.
The output carried the lines alone: `CANCELMYIDLE_02_SERA`, whose sample peaks at full scale, peaked at 25,583, which is 32,767 × 1,599 / 2,048; `CANCELMYIDLE_13_SERA`, peaking 0.1 dB under full scale, peaked at 8,309 for its 524.
No sample of the mix was clipped in the eight minutes measured, the highest 27,404 in the fight at the effects 125/128.
A line by name had no pan but 0.5 and its sample's own rate, 44,100 Hz.

The claims it bears: docs/re/sound.md, "From the manager's level to the sound card".

## Battle cries at order, after walking, and over idle lines

**Seen** 2026-11-28 (the driver of #448, `--mute`, under the god mode, the arts made by the driver's `arts make`, an immortal goblin warrior 76 their target; probes at `0x68290B`, `0x682A86`, `0x682AB3`, the rolls `0x683601` and `0x682AD0`, the three posts, `playSFX` and `0x693FE0`):
- the Daemon's forms 1097 to 1100 made on herself in turn, 24 starts at the order with no line playing: her record found at each, of the type 9, `rand() % 3` 11 times 0, 8 times 1 and 5 times 2, and 11 cries;
- her 1092 on the goblin beside her, 9 starts at the order: 7 rolls and 1 cry, the 2 others given way to her idle line (below); on the goblin six cells off, 7 starts after her walk, each posted at `0x4FDE34` with the id 0: an unused record of the type 0 found, no cry;
- the Gladiator's 1015 and 1016 on himself, 4 starts: `AURA` 2101, then `rand()` 6683, 1495, 30174 and 8380, the two even ones cries;
- his 1012 on the goblin beside him, 5 starts at the order: `HANDOFGOD` 2102 and nothing more; 3 starts after a step to its distance: `AURA` 2101, the type 0 and no cry; his 1010 (the distance 80), 8 starts each after such a step: `NECKBREAKER1` or `2`, the sure mark set, the type 0 and no cry; his 1013 on the goblin five cells off, 4 starts at the order: `WEAPONTHROW_01` or `_02` and a cry each;
- his 1003 was not started by the driver's order, so not seen.
- **Seen** too: the hero's idle line `CANCELMYIDLE` (the event (9, `0x100`) after 120 s without input, docs/re/sound.md, "The hero's comments" below) is an MP3 line by name, and under the driver's mute its channel answered playing (`AIL_sample_status` 4 at the update's test, `0x69BBE4`) 40 to 126 s after its start, for lines of 1.8 to 5.4 s, until the next line by name stopped it, where the WAV battle cries ended in time (`+0xB7E0` back to −1 by the next start); every battle cry in that while gave way at the step 5 (5 starts, 3 of them past the line's own length), and so it was with the samples' and the digital master's volume 0.0001 in place of 0.
An MP3 line ends by its length where it is heard: **seen** 2026-11-28 for #3944, the driver's mute moved to the mixer, mss32.dll's volumes left as the game set them, the idle lines `CANCELMYIDLE_06`, `_10` and `_11` ended in 3.43, 3.53 and 1.48 s for their 3.45, 3.55 and 1.46 s (docs/03 §3.8); so the driver's runs under its former mute, with a hero's MP3 line behind them, counted fewer cries than the play does.
So the 2 cries of 29 starts seen for #3936 (docs/re/arts.md, "The Daemon's", 1094, its sounds) came of her idle line still playing and of her arts on the goblin made after a walk.

The claims it bears: docs/re/sound.md, "Spells and arts".

## Waterfall loop start, stop and pan at sector 51,28

**Seen** 2026-11-03 with the driver, the original's volumes on (`--mute`): beside the one `WAFA_RECHTS_MITTE` of 51,28 (3291,1821) the loop started as the hero arrived, a channel stopped as it went 46 cells away, and the loop's pan was 0.62, toward the waterfall's side; with the game's volumes 0, the host's default, the manager started no loop in 20 s.

The claims it bears: docs/re/sound.md, "Ambience".

## Stargate loop start and restart at the combat master

**Seen** 2026-11-03 for #1170 in the running original (muted, `0x6934E0` and `0x697410` traced, the Seraphim's new game): the start's `CreateObj` of 802 at `MPStart2_raus_pos` (3248,2849, beside the combat master) made the object 41 there, listed at the distance 168 with the hero at 3252,2853; the hero taken some 85 cells away and back, the loop 2087 started as it came back.

The claims it bears: docs/re/sound.md, "Ambience".

## Motion classes and 16-tick shares at the Dwarf's start

**Seen** 2026-11-23 for #3335 (#3601; the driver of #448, the Dwarf at his start under the god mode, a grave's skeleton warrior 32 fighting him and following his walks, a goblin warrior 76 made hostile 16 cells off and left dormant; a probe at `0x69CB23` reading the first list's first five records, each its id `+0x04`, its state `+0x18`, its slot `+0x1C` and its six shares `+0x5A` to `+0x64`, at each tick for some 60 s):
- the hero's record: its stance's slot 15, the stand 100; running, its slot 41, the run's share rose by 6 or 7 a tick to 100 and fell back as he stood; its state stayed 0;
- the skeleton fighting: its slot in play 104, the attack's slot that its model lacks (docs/re/motions.md, "Where the model lacks the slot"), classed a strike, the strike's share 87 to 100 and its stance's 0 to 12, the state 1;
- the skeleton following him: its walk 27 pushed the walk's share up a step a tick, the state 1 kept while the strike's share stayed 31 or more (the walk 62 and the strike 31) and 3 from the walk 68 and the strike 25 on, 3 while it walked at 100 toward him but for one tick of 4;
- the dormant goblin standing: its idle's fidget plays its attack's slot (79, docs/re/ai.md, "The idle action"), which pushed the strike's class between its stance's (2), so that its shares swung between the stand 100 and the stand 37 and the strike 62 as it fidgeted, and its state went to 1 at the stand 68 and the strike 31 and back to 0 at the stand 75 and the strike 25, without its moving or fighting;
- the slot word read 0 at about one tick in three, the record's slot not yet reported in that tick, which pushes nothing.

The claims it bears: docs/re/sound.md, "The hero's comments".

## NOARMOR threshold probed against a level 40 goblin

**Seen** in the original (#1673, a probe at `0x56DE0C`): a goblin of level 40 striking the Seraphim of level 15 posted `NOARMOR` at its strikes of 93 and 96, not at those of 88 and 81.

The claims it bears: docs/re/sound.md, "The hero's comments".

## Click event posted on a dialogue novice

**Seen** in the original (a trace of the event): a click on quest 1's novice, who has a dialogue, posted the event.

The claims it bears: docs/re/sound.md, "The hero's comments".

## Interface window and taskbar sounds at the Seraphim's start

**Seen** 2026-11-02 (#1767) in the original under its driver, muted, with `playSFX` (`0x693510`) and `0x67A7A0` (on singleton `0x6770E0()`) traced, the hero the Seraphim at the start:
- `I` or the bar's inventory button showing the inventory's windows: (1, 0), (2, 1), (3, 0), (1, 0), (1, 0), that is 7112, 7000, 7000, 7112, 7112 in one frame (the tab sheet's pages shown in turn, then the items page selected by `0x729940(0)`); the button's own 7000 before them; the windows hidden by `I`, Esc, the world map or the statistics window's close button: nothing but that button's own 7000.
- A tab: the items page's 7112, the spells' and the combos' 7000.
- The bar's buttons: the inventory's, the options', the map's, the book's and the collect's each their own 7000 as pressed; the keys none.
- The menu over a game: (16, 1) and 7000 as it shows; nothing as it hides, the pause still holding the manager's state.
- The town stash: (24, 1), 7000, then the inventory's (1, 0), (2, 1), (3, 0), (1, 0) as it opens; (24, 0), 7000 as the inventory hides with it.
- The quest book: (8, 1) 7104 and (10, 0) 7106 twice as it shows, by its key or its button; (8, 1) 7104 as it hides; the inventory hiding under it in silence, and over it (3, 0), (1, 0), (8, 1), (1, 0).
- The world map shows and hides with no event, the inventory hiding under it in silence.

The claims it bears: docs/re/sound.md, "The interface".

## Button clicks in game and in the menus

**Seen** with the driver in a Gladiator's game, `playSFX` traced: `UI_CLICK01` from the inventory's sort button, the statistics window's header bar at either end, the world map's pin and close buttons, the busy dialog's OK (the key P's pause) and Cancel (the quit's); nothing of their own from the quest book's close button (its 7104 alone) and page arrow (its 7106), the equipment's weapon handle, or the menu over a game's entries.
Out of a game, seen the same way: the options window's Cancel clicks; the main menu's entries, the choice of the hero's Back and its difficulty's drop-down button play nothing of their own.

The claims it bears: docs/re/sound.md, "The interface".

## Hurled weapon and mid-flight bow swap impact sounds

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in a Gladiator's new game of the Ancaria campaign on bronze at 3295,2529 and 3296,2550 (Bellevue, `god on`).

- Traced: `0x56B35C` (`eax`, resolved `cWeapon3D*`), `0x56B5F8` (`eax`), `0x5320D0` (`[esp+0x48]`, resolved weapon type), `0x532737` (`[esp+0x48]`) and `playSFX` (`0x693510`).
- **Hurled weapon (1013)**: with only starting sword type 7900 (id 18) in slot 13 and slot 12 empty, `arts learn 1013 1`, `arts ready` and `arts make 1013` threw id 18 (leaving slot 13 empty).
  At impact (frame 61541), `0x56B35C` returned non-null `0x2B313C00`, `0x5320D0` received weapon type 7900, and `0x693510` played 603 (`SOUND_FX_SWORD_HIT04`) at the struck goblin.
- **Mid-flight bow swap**: with bow type 7902 (id 1513) in slot 12, clicking an immortal level-1 skeleton at +7,+0 fired an arrow (`playSFX` 504 `SOUND_FX_BOW_SHOOT02` at frame 53148); 0.28 s later `wear 7900` equipped sword id 1516 into slot 13 while the arrow was still flying.
  At impact (frame 53168), `0x5320D0` received weapon type 7902 (object id 1513) and `0x693510` played 500 (`SOUND_FX_BOW_HIT01`) at the target, not a sword hit.

The claims it bears: docs/re/sound.md, "The fight's sounds".

## Water ripples kept on a bridge over WATERA

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in a Wood Elf's new game of the Ancaria campaign on bronze at 3358,2566 (sector 52,40, `liquids = (1, 3)`, walkable `WATERA` `0x90` bridge cell with heights 15,15,15,15 and standing 2,3,3,2).

- Traced: `0x639687` (`ebx`, `[esp+0x1c]`, `[esp+0x20]`, creature id `[esp+0x1ac]`) and `0x6397C7` (same slots after the bridge and drained-basin checks).
- Walking across 3358,2566 to 3360,2566 and back reached `0x639687` three times for the hero (id 1) with nature `0x90` and a 20-byte (5-entry) ripple texture vector (`0x2AF18E08..0x2AF18E1C`, `0x1C4DDDF8..0x1C4DDE0C`, `0x2515FA08..0x2515FA1C`).
- Immediately after at `0x6397C7`, `ebx` was `0x70` (`BRIDGE`) while `[esp+0x1c]..[esp+0x20]` still held the exact same 5-entry ripple vector (20 bytes), entering `0x639822` with ripples non-empty.

The claims it bears: docs/re/sound.md, "Footprints"; docs/re/drawing.md, "The footprints".

## Crossing a music border during a crossfade

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in a Wood Elf's new game of the Ancaria campaign on bronze (day, music phase `+0x698` = 3).

- Traced: `0x6824E6` (`i16` at `ebp+0x698`, `hex` at `ebp+0x64`), `0x694510` (`playMusic`), `0x696A90` and `0x694FE0`.
- Teleporting to Bellevue (3296,2528, frame 24509) reached `0x6824E6` with `(+0x698 = 3, +0x64 = 0x3)` and called `0x694510`.
- Teleporting 0.8 s later to Porto Vallum (2200,3200, frame 24553) reached `0x6824E6` with `(3, 0x3)` and called `0x694510`, starting a 7 s crossfade (`+0x64 = 0x7`, bit 2 set).
- Teleporting 0.8 s later to Silver Creek (3440,2703, frame 24598) reached `0x6824E6` with `(3, 0x7)` and called neither `0x694510` nor `0x696A90`, leaving the previous track playing.

The claims it bears: docs/re/sound.md, "The peace stream's alternation".

## UI, potion, and PlaySound volumes across zooms 0.5 and 2.0

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in a Wood Elf's new game of the Ancaria campaign on bronze at 3443,2703 (`SFXVOLUME : 64`, `+0x78` = 0.5).

- Traced: `0x693510` (`playSFX`, all 9 arguments) and `mss32.dll!_AIL_set_sample_volume_pan@12` (`sample, volume, pan`).
- At `zoom 0.50` (`+0x84` = 0.5, where `(+0x84 + 0.25) × +0x78` = 0.375):
  - `ui press UI_WND_TASKBAR UI_TB_INVENTORY` (open and close): `playSFX` passed `placed = 0, object = -1` for 7000 and 7112; `AIL_set_sample_volume_pan` received `(0.5, 0.5)` on every call.
  - Drinking a healing potion (`Space`): `playSFX` passed `placed = 0, object = -1` for 7001; `AIL_set_sample_volume_pan` received `(0.5, 0.5)`.
  - `script D1Dorf_Soundkommt2` (`PlaySound`): `playSFX` passed `placed = 0, object = -1` for 19354; `AIL_set_sample_volume_pan` received `(0.5, 0.5)`.
  - Walking 2 cells (`placed = 1, object = 1`, footsteps 1030/1032): `AIL_set_sample_volume_pan` received zoom-scaled 0.45917 / 0.46000.
- At `zoom 2.00`: `UI_TB_INVENTORY` (7000, 7112), healing potion (7001) and `D1Dorf_Soundkommt2` (19354) all passed `placed = 0, object = -1` and called `AIL_set_sample_volume_pan` with the same `(0.5, 0.5)`.

The claims it bears: docs/re/sound.md, "The effects' volume (`0x677A60`)".

## Hero death silent at SOUNDQUALITY 0

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in a Gladiator's new game of the Ancaria campaign on bronze at 3295,2529 (Bellevue, sector 51,39, outside the indoor arena), after setting low sound quality (`SOUNDQUALITY : 0`) in Options and pressing OK.

- Traced: `0x6852B0`, `0x6852E2` (`i16` at `esi+0x82`), `0x694FE0` and `0x693FE0`.
- With `god off`, `heal --to 1` and a level-60 hostile skeleton (`spawn 32 --at +1,+0 --hostile --level 60`), the Gladiator died at frame 53542 (health 0/147): `0x6852E2` logged `(0)` (`+0x82 == 0`) immediately before `0x6852B0(..., 2, 1, 7)` (Gladiator, hero id 1, group 7 `DEATH`).
- Neither `0x694FE0` (`MUSIC_DEATH`, 6505) nor `0x693FE0` (`ENEMYKILLME`) was called.

The claims it bears: docs/re/sound.md, "The quality (`SOUNDQUALITY`)".

## Wood Elf steps play male profile 102

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in a Wood Elf's new game of the Ancaria campaign on bronze at 3440,2703.

- Traced: `0x68EB90` (`playFootstep`) and `0x4261D0` (`pickSound`, with return value).
- Walking 3 cells (`go +3,+0`) called `0x68EB90` for the hero (id 1) four times (frames 10372, 10372, 10382, 10398); each call invoked `0x4261D0(102, 6)` returning 1030 or 1032 (`footsteps_hero_male`, sand/kies group 6), never profile 103 (`footsteps_hero_female`).

The claims it bears: docs/re/sound.md, "The other creatures' footsteps".

## Companion click lines play on every silent click

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in a Wood Elf's new game of the Ancaria campaign on bronze at 3440,2703.

- Traced: `0x67E645` (`+0xB7E0`, type `[esp+0xe0]`, object id `[esp+0xe8]`), `0x67E6F1` (`edi` = `rand() % 4`, type) and `0x693FE0` (line name).
- Spawned peaceful type 361 (id 1377) at +3,+0, hired it (`hire 1377`) and held it still (`hold 1377 on --seconds 120`).
- Six consecutive left clicks on 1377 (spaced 3.9 s apart so `+0xB7E0 == -1`) reached `0x67E645: (-1, 361, 1377)` and played a line 6 out of 6 times (`0x67E6F1` rolls 3, 2, 2, 3, 3, 2 → `SOUND_FX_GARGADUKNQ_HIRELING_ONCLICK04`, `03`, `03`, `04`, `04`, `03`), ruling out a 1-in-4 chance gate (`(1/4)^6 = 1/4096`).

The claims it bears: docs/re/sound.md, "The hero's comments".

## APPROACHQLOC posts on every sub-cell step for log entry 0

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in a Wood Elf's new game of the Ancaria campaign on bronze at 3434,2702 (near main quest 1's compass target at log index 0).

- Traced: `0x67D1D0` (`APPROACHQLOC` case in `0x67A7A0`).
- Walking a single cell (`go +1,+0`, 3434,2702 → 3435,2702) invoked `0x67D1D0` on 16 consecutive frames (frames 32055 through 32070) during sub-cell movement within the step, confirming both that `0x593CE0` tests `APPROACHQLOC` on sub-cell steps and that log index 0 never latches `0xAD4400`.

The claims it bears: docs/re/sound.md, "The hero's comments".

## SetOnKill completion notice is silent

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in a Wood Elf's new game of the Ancaria campaign on bronze at 3440,2703.

- Traced: `0x4AA630` (`SetOnKill` handler) and `playSFX` (`0x693510`).
- Ran `script btn_accept_10252_start` (registering `SetOnKill` for type 691, count 1), spawned hostile type 691 (`spawn 691 --at +2,+0 --hostile`, id 1019) and killed it (`kill 6`).
- At frame 24773, `0x4AA630(0xAACF80, 691, ...)` ran and triggered `ok_10252` with zero `playSFX(7000)` calls.

The claims it bears: docs/re/sound.md, "Scripts and notices"; docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`".

## Options sound quality clicks in 2D mode

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in `UI_WND_OPTIONS` opened from the main menu (`SOUNDQUALITY : 1`, 2D active `+0x80 == 0`, 3D radio hidden with no 3D provider).

- Traced: `playSFX` (`0x693510`) and `0x6780C0`.
- Clicking the low-quality radio at (912, 348) (frame 7514) played 7000 (`UI_CLICK01`) once; clicking the medium-quality radio at (912, 385) (frame 7532) played 7000 once; clicking Cancel at (648, 664) (frame 7549) played 7000 once and returned to the main menu.

The claims it bears: docs/re/menus.md, "The options window (`UI_WND_OPTIONS`, `cUI_Options`)"; docs/re/sound.md, "The interface".

## All five Esc menu entries play no click

**Seen** 2026-12-24 for #6206 under the driver (`--mute`, docs/03 §3.8), in a Wood Elf's new game of the Ancaria campaign on bronze at 3443,2703.

- Traced: `playSFX` (`0x693510`), `cUI_EscMenu::show` (`0x6BB6C0`) and `0x6847B9` (`i16` at `ebp+0x698`, window id `[esp+0xe0]`, shown `[esp+0xe4]`).
- Pressing Escape to open `UI_WND_ESCMENU` reached `0x6847B9: (2, 16, 1)` (`+0x698` = 2) and played 7000 (`UI_CLICK01`) once on every opening (frames 10503, 10607, 10726, 10857, 10987, 14815, 14899).
- Pressing `UI_ESC_CONTINUE` (frame 14860) and pressing Escape to close (frame 14924) each reached `0x6847B9: (1, 16, 0)` (`+0x698` = 1) and played zero 7000 clicks.
- Pressing `UI_ESC_OPTIONS`, `UI_ESC_SAVE`, `UI_ESC_EXPORT` and `UI_ESC_QUIT` each played zero 7000 clicks (`UI_ESC_EXPORT` played only 7017 `SOUND_FX_WATERDRIPPLE_CAVE01` on frame 10909 from `cConsoleFX`'s first cave water drop as `UI_CHARACTER` opened; docs/re/menus.md, "The sound").

The claims it bears: docs/re/sound.md, "The interface"; docs/re/menus.md, "The menu over a game (Esc)".

## Portal unlock and travel never reach SPELL_TELEPORTER_ENGAGE

**Seen** 2026-12-25 for #6362 under the driver (`--mute`, docs/03 §3.8) in the Ancaria Seraphim and Underworld Dwarf runs of `docs/re/evidence/netscript.md`, "Quick-travel portals in Ancaria and the Underworld".

- Traced: `0x67E5D0` (the `(9, 0x47)` handler in `cMSS::receive_event`), `playSFX` (`0x693510`), and `0x6934E0` (looped `playSFX`).
- Across unlocking portals 0, 1, 14, and 15, opening modes 5 and 6, closing via Escape and Cancel, and traveling via `EE_USEPORTAL` for ids 0, 1, and 14, `0x67E5D0` fired 0 times and `2088` (`SPELL_TELEPORTER_ENGAGE`) never played.
- Only `2087` (`SPELL_TELEPORTER`, looped via `0x6934E0` whenever an `802` or `1180` stood nearby) and `7000` (`UI_CLICK01`, on clicking Cancel) played.

The claims it bears: docs/re/sound.md, "Spells and arts".
