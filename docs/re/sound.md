# Sound: music, atmosphere and the ground

Recovered from the GOG `Sacred.exe` 2.28 with capstone on 2026-10-17.
The formats are in [docs/02 §10](../02-data-formats.md#10-sound-music-video), the natures of the cells in [docs/02 §5.2](../02-data-formats.md#52-a-sector-in-sectorswldx-the-32-b-floor-cell).
Status: **confirmed** on the code unless marked otherwise.
Implemented in `opensacred-convert` (`idle_noises`, `voices`), `opensacred-data` (`tables`, `world`), `opensacred-formats` (`type_names`, `voices`, `world`), `opensacred-game` (`ambience`, `arrows`, `art_sounds`, `atmosphere`, `compass`, `drops`, `fight`, `fx_loops`, `held`, `hums`, `music`, `pickup`, `remarks`, `scripts`, `sectors`, `settings`, `sfx`, `sound`, `spells`, `spells/acting`, `statistics`, `steps`, `voices`, `volumes`, `waterfalls`) and `opensacred-rules` (`music`, `quests`) (generated from the code's citations of this note).

## Sound names

A table in `.data` at VA `0x964870` names every sound id: 6,869 records of `{u32 id; char name[64]}` from `SOUND_FX_INVALID` (docs/02 §10.2).
The music files carry the same names (`MUSIC_WOOD01.mp3` is `SOUND_FX_MUSIC_WOOD01`, id 6,560), so a sound id names a sample of `sound.pak` or a file of `mp3/` alike.

## Profile groups

A second table in `.data`, at VA `0x9D6908`, names the 8 groups of a profile for each kind of profile: 49 records of 68 B `{u32 group; char name[64]}`, six sets of eight and `SND_MAX` (8):

| Set | Groups 0–7 |
|---|---|
| creatures | `APPROACH`, `ATTACK`, `NORMALHIT`, `CRITICALHIT`, `FOLLOW`, `FOLLOW_HEROFLEE`, `FLEE`, `DEATH` |
| weapons | `MISS`, `HIT`, `PARADE`, `SHOOT`, `DROP`, `WOOSH`, two reserved |
| footsteps | `ENVIRONMENT`, `FOOTSTEP_GRASS`, `_WATER`, `_SNOW`, `_SWAMP`, `_STONE`, `_SAND`, `_WOOD` |
| objects | `USE`, `OPEN`, `KNOCK`, `CLOSE`, four reserved |
| music | `PEACE`, `NEARBY`, `FIGHT`, `JINGLE_DANGER`, `JINGLE_FIGHT_NORMAL`, `JINGLE_FIGHT_HARD`, `JINGLE_FIGHT_OVER`, `JINGLE_FIGHT_EASY` |
| generic | `SOUND00` to `SOUND07` |

The footstep profiles' samples bear the footstep names out (`FOOTSTEP_HEROMALE_GRASS01` in group 1, the horse's neighing in group 0), and so do the music profile's (below).

## The fight's sounds

Read in Ghidra 2026-10-23 (#708, #709), **confirmed** by code unless marked, and seen with the driver of #448 (the Seraphim of level 1, the button held on an immortal goblin warrior of level 1 for three spells of 15 s, the god mode on: `trace sound-pick`, the `sound` group, a trace of `0x6852B0`).

**The voices.**
A creature speaks through `0x6852B0` (`this` the sound manager `0x6770E0()`; the creature's type `+0x3B0`, its id `+0xC`, the group, a special: 0 a line of the profile, 1 a cast's line, 2 an "unconscious" line, both of fixed ids).

- The type picks a case by a byte table at `0x68BBD0` (the types 1 to 714, the index type − 1) and the jump table at `0x68B9F8`: 118 cases, `0x75` no voice; 328 types have another case, of which the cases `0x49`, `0x4A`, `0x67` and `0x6A` (six types) name the profile 0, so that 322 types speak; `Creature.pak` has no part in it.
- Each case names the profile, a roll `rand() % N` (the line on 0; the `DEATH`, group 7, forced for most) and a wait, 1 s by default, 10 s for the cases that end the switch, else 2 to 5 s.
  The wait is kept per sound id, not per creature: a table of 128 entries at `+0xAF88` (`0x679170` tests it, `0x679120` records it).
- The heroes take one of two profiles at random at each call: the Seraphim 1008 or 1009, the Gladiator 1002/1003, the Mage 1006/1007, the Dark Elf 1000/1001, the Wood Elf 1004/1005, the Vampiress 1010/1011 (her case names 1012 too, for her night form, below), the Dwarf 1013/1014, the Daemon 1015/1016; one in four, 10 s.
  Their profiles fill the groups 1 to 3 alone.
- **Checked** 2026-10-23 for every type (#710): `0x6852B0` called in the running original from a second Frida session for each type, the groups 1, 2, 3 and 7 and the specials 1 and 2, with `rand()` controlled and the play and the waits' test stubbed, gives each of the 118 cases the same values for all its types: the profiles, the rolls one in 1 to 7 (the thief's case one in seven for `ATTACK`, five for the hits; the death forced in every case that speaks), the waits of 1, 1.5, 2, 3, 4, 5, 10 or 20 s, and the special lines' fixed ids of 23 types.
- The start's creatures: the goblin warrior 76 2031 (one in four, the death always, 5 s), the thief 313 2023 (`ATTACK` one in seven, the others one in five, 10 s), the black magician 271 2033 (one in four, 10 s, cast lines), the novice 677 2055 (one in four, 10 s), the boss 689 2026 (one in four, 10 s), the bears 536–538, 591 and 600 2009 (one in two, 1 s), the wolves 512 and 567–588 2014 (one in two, 1 s), the boars 543 and 545 2004 (always, 1 s); the rabbits 516, 592 and 593, the pigs, chickens, cows and horses have none.

The groups are passed by eight calls:

| Group | When | Where |
|---|---|---|
| 1 `ATTACK` | a melee strike's start, the attack action's sub-state 0; a shot | `0x4E52D1`, `0x4DF06C` |
| 2 `NORMALHIT` | a hit that did damage, the event 5's handler after `0x56B130` | `0x532161` |
| 3 `CRITICALHIT` | such a hit when the target's sound record's `+0x2C` is below 26 (its health in per cent, "The hero's comments" below) | `0x532161` |
| 7 `DEATH` | death, without the roll, stopping the creature's line | `0x536389`, `0x533504` |
| specials | a cast, the unconscious | `0x51D438`; `0x53EAD1`, `0x56E428` |

`APPROACH`, `FOLLOW`, `FOLLOW_HEROFLEE` and `FLEE` are passed by no call of the fight; the sound manager's update passes them, by the creature's state, as its idle noises ("The idle noises" below).
A line plays only when its id waits for nothing (groups 1, 2), when the record's `+0x34` is 0 (3), and always (7); while the creature speaks (`0x678AF0`) the groups 0, 1, 4–6 and 3 give way, a normal hit stops the line and plays, a death always plays; one sample a creature (`0x678980`).
`playSFX` (`0x693510`) plays a voice at its place's volume and at a rate of 0.45 + (`rand() % 10`) / 90 + 0.5 times its sample's, 0.95 to 1.05: its third argument is a factor of the rate, not a volume, the sample's rate times the argument + 0.5 (**confirmed** 2026-10-26 in the code of the menus' sounds, docs/re/menus.md, "The sound"; #1140), with the distances of `AIL_set_3D_sample_distances` (100 and 10.1, then by the place's factor `f`, `f` × 100 and `f` × 0.3 + 10, "A sound's place" below; the units' scale not read); 28 channels.

- **Seen:** a strike that the held button chains (docs/re/fight.md, "The hero's attack") starts in sub-state 1, not 0, and calls no `ATTACK`: the hero's voice took group 1 three times in the 45 s of strikes, the goblin's, whose own strikes chain too, 32 times.
  Of those 32 the goblin's line (2031, group 1) was picked and started 15 times, of its 42 `NORMALHIT`s 11, of the hero's 21 `NORMALHIT`s 4 (1008 or 1009, group 2): the hits about as the roll of one in four gives, the goblin's `ATTACK` about twice as often, though `0x6852B0` picks a line only once its roll gives 0 (**hypothesis**: another caller picks the profile's group 1 too; not read).
- **Seen:** every sample of the fight started through `AIL_start_sample`, none through `AIL_start_3D_sample`: `playSFX` takes the 2D path when the sound manager's `+0x80` is 0 or the channel has no 3D sample (**hypothesis**: the driver's settings leave the 3D provider off).

**The line of one that falls unconscious** (the special 2; read 2026-11-22 for #3087, **confirmed** by code and **seen**, the last item).

- **Who asks it.**
  Two calls, each with the group 0 and the fallen creature's own type (`+0x10`) and id (`+0xC`).
  - The AI's dying state (`0x53E7C0`, the block `0x53E9FA`–`0x53EAD1`), once, at its first run for a death (its sub-state `+0xFE` 0), after the death's function of the scripts has run and left the health below 1: for a creature whose master (`+0x251`) is a player, an id of 1 to 16, and that the scripts keep to rise again (`+0x2B7` bit 8, the tag `0x6B` above 0 of `SetNPCState` and `CreateNPC`, docs/re/ai.md, "The scripts' hired followers").
    Before the line it makes an object 874 (`FX_KNOCKOUT`) at the follower's place and sends it the FX event `0x62` of the follower's id, its `+0x38` 20,000 and its `+0x3C` white (`0x53EA1E`–`0x53EAB3`): white butterflies circling its head for 20 s, the time after which it rises (`0x53FBDC`), as a player's knock-down's circle 6 s (docs/re/effects.md, "The butterflies over a head"); the line is asked whether the object was made or not.
  - A player's knock-down (`0x56E428`, docs/re/fight.md, "A knock-down"): the struck player's own type and id, so that it says nothing, no hero's type having such a line (below).

  A follower without the bit, which its master dismisses at its death, a creature of the bit that follows no player, and every other death ask no such line.
- **Which line.**
  The type's case of the voice function (the byte table `0x68BBD0`) holds the lines' ids as constants: a case of one line takes it, and a case of four takes one by a roll of its own, `rand() & 3`, each one in four (`0x68A975`, `0x689E9A`, `0x689B5F`, `0x689BF4`); a case without such a line ends the call with no sound.
  The 13 types and their ids, of eleven cases, four of them of four lines:

  | Types | Ids |
  |---|---|
  | 77 | 19508 |
  | 83 | 20207 |
  | 224 | 20831 to 20834 |
  | 322 | 20179 |
  | 323 | 19538 |
  | 324 | 19480 to 19483 |
  | 361 | 20689 to 20692 |
  | 368 | 20766 to 20769 |
  | 677 to 679 | 19518 |
  | 697 | 20170 |
  | 699 | 20189 |

- **Whether it plays.**
  No roll gates it: the case's own roll of its groups (`rand() % n`) is passed over on the way of a fixed id (`0x68A72D`) or set to 0 (`0x689B9D`).
  It gives way, the call ending at once, while the creature speaks a line of its own (`0x678AF0` answering 1, at `0x685473`, as the groups 0, 1 and 4 to 6 do), and it plays only while its id waits for nothing (`0x679170`, at `0x68A77B`), as a line of the groups 1 and 2; the cast's line, the special 1, plays through a wait (`0x68B811`).
  Like every line it wants a quality above 0 (the manager's `+0x82`, "The quality" below) and a sound record of the speaker and of the hero (`0x6781D0`, the records of the creatures about the hero, "The hero's comments" below).
- **How it plays.**
  As any line of a voice: `playSFX(id, 0, r, 0.5, 1, the creature's id, 1.0, 0, 0)` (`0x68A7D2`), so placed at the creature, at its place's volume times the effects' level, at the voice's rate factor `r` of 0.45 + (`rand() % 10`)/90, the sample's own rate times 0.95 to 1.05 ("The weapons", "Their calls" below).
  Then its id waits 1 s, the function's default, or 3 s in the three cases that end through `0x689B9D` (those of the ids 20831 to 20834, 20689 to 20692 and 20766 to 20769), not the wait of the case's profile lines, and the creature's record keeps the channel as its line (`0x678980`), so that a later line of its groups 0, 1 and 3 to 6 gives way while it sounds.
  The record keeps a channel, and a creature counts as speaking, only in the first of the manager's three lists of records, its 32 at `+0xDA4` (`0x678980`, `0x678AF0`, `0x6789D0`; `0x6781D0` finds a record in any of the three).
- **Seen** 2026-11-22 in the running original (the driver of #448, `--mute`; the voice function and `playSFX` traced with their arguments, the function's two records by a probe at `0x685372`, the dying state and the strikes by their presets): Sharifa, the type 697, made by the driver's `spawn` beside the Mage in a new game, hired by its `hire` (her master the hero, her flags `0x300`), her health set to 1, and four goblin warriors of level 15 made about her.
  - She fought them, one struck her dead (her health 5 to 0), and in the strike's frame the voice function was asked for her the group 2, which started her profile's line 20171, and the group 7, which started none.
    A tick later, 0.116 s, the dying state ran and asked the group 0 with the special 2, her own type and id, and `playSFX(20170, 0, 0.4833, 0.5, 1, her id, 1.0, 0, 0)` started her one line, 20170, 0.12 s into her hit's line, which it did not give way to: a creature peaceful to the hero is of the second list and never counts as speaking.
  - She rose and fell again, and the line 20170 started again; white butterflies circled by her head as she lay.
  - In a run before, the same follower made after some ten minutes of fights with spells at one place, the function was asked 17 times for her, casts, strikes, hits, deaths and the special 2 twice, and started no sample at all, while the goblins' lines sounded (**hypothesis**: the second list's 256 records were full of the effects' objects', which stay while the listener is within 1,200 pixels, "The records' reach" below, so that she had no record and the function left at its head).

**The weapons.**

- **Their calls** (read 2026-11-22 for #3343, **confirmed** by code, and **seen** the same day, the list's last item): each sound of this list is one call `playSFX(id, 0, r, 0.5, 1, object, 1.0, 0, 0)`, so no channel taken where none is free, the rate's factor `r`, the pan 0.5, which a placed sound never takes, the sound placed at an object at the place's factor 1, and no loop.
  A weapon's number, 0.5 or the swing's (0.975 + (`rand() % 5`) / 90) × 0.5, is that `r`, `playSFX`'s third argument, and no share of the volume, as these notes read it before: the sample plays at its own rate times `r` + 0.5 (`0x693E64`–`0x693E7F`), so at its own rate for the `r` of 0.5, and at its place's volume times the effects' level `+0x78`, held to 0…1 (`0x693D0D`–`0x693E40`), as every placed sample ("A sound's place" below, "`playSFX`'s part").
  Nothing in these paths scales the volume besides: the picks `0x4261D0` and `0x425EC0` answer a sound's id alone, each caller drops the channel that `playSFX` answers, and the update's tail sets the channel again to its place's volume at the factor 1 times `+0x78` (`0x6A006E`–`0x6A009E`).
- **The swing** (`WOOSH`, group 5): the sound event (5, 2) of `0x67A7A0`, with six values after its type and sub-command: the striker's side (`+0x1F0`), the class of what it holds (`0x546F80(0)`), a third that the case does not read (the hit's kind at the hit's post, 0 at the start's), a fourth, the striker's id and its attack speed (the getter `0x584FE0` of its stats, a whole number, 220 at most, docs/re/fight.md, "An NPC's attack, defence and damage").
  Two calls post it (a scan of the calls of `0x67A7A0` for the pushes of 2 and 5; read 2026-11-22 for #3346, **confirmed** by code and **seen**, below).
  **At a hit within reach** (`0x4EA6FD`, in `0x4EA3F0`, after the event 5 is sent to the target), with the fourth value 0, once for each hit of a strike: twice for a strike of two hits, as two weapons' is (docs/re/fight.md, "Melee: the AI's state 4").
  `0x4EA3F0` comes to the post only for a target that is a creature alive (`0x549460(2)`) on the striker's own level (`+0x24`) without `+0x14` bit `0x10`, and the hit's test `0x4EA1F0` calls it only within its reach, the distance `0x5370B0` answering 32,000 for an id that names no object.
  So a strike without a target, or one whose target stands out of reach, swings nothing at its hit moments.
  **At a strike's start without a target** (`0x4E52B7`), with the fourth value 6: in the attack action (`0x4E4CF0`, the action 3, called by the creatures' update `0x5375C0` alone, at `0x539952`), in its sub-state 0, where a strike that does not chain begins, right after it asks its clip (`0x593320` at `0x4E526C`) and before the voices' `ATTACK` (`0x4E52D1`), where the action's target id (`+0x158`) names no object (`0x5FE000`, the test at `0x4E5271`).
  The sub-state strikes without a target only for a creature of the heroes' class (`0x426650`), or for another whose action holds the mark `0x6F` at `+0x164`: without a target its test of a strike nearer than `R − 15` takes the distance 0, and any other is sent back to its AI's state 4 (`0x4E55F8`, `0x4E51FD`–`0x4E5226`, `0x4E6303`; docs/re/fight.md, "Stepping off its target").
  The mark's one store is the melee's sub-state 2's, as a creature that stands strikes at a target nearer than `R − 15` (`0x4E49A7`).
  So it is the swing of the hero's strike in the air, a click on the ground with Ctrl held (docs/re/fight.md, "The hero's attack"), once, at the strike's start; a strike at a target posts none at its start, the hero's or a creature's, and a creature's start without a target is not seen (**hypothesis**: only where its target is gone between its AI's step and its action's).
  The action's next post, at every start in the sub-state 0, with a target or without, of the sub-command 0 with the side, the class, the id and the attack speed (`0x4E5316`), plays nothing: the handler leaves the event 5's sub-command 0 (`0x682654`–`0x68265D`).
  The handler's case (`0x68266C`–`0x6828DB`, the jump table `0x6851AC`) rolls `w` = 0.975 + (`rand() % 5`) / 90 (the floats `0x896208` and `0x891AFC`), does nothing for a side outside 0 to 16 or a class above 10, and plays the group 5 (`0x4261D0(profile, 5)`) of a profile by the class, 0 and 5 503, 1 and 2 500, 3 509, 4 505, 6 504, 8 500, 9 and 10 506, 7 none, at the striker, by `playSFX(id, 0, w × 0.5, 0.5, 1, the striker, 1.0, 0, 0)`.
  So `w` × 0.5 is the rate's factor, one of 0.4875, 0.4931, 0.4986, 0.5042 and 0.5097: the sample at 0.9875 to 1.0097 of its own rate.
  The class 8's case alone reads the fourth value and the attack speed (`0x682757`–`0x6827CA`): with the fourth value 6, so at the start's post alone, it plays the profile 516 (`woosh_2h` of `sound.ron`, whose group 5 alone holds samples, the four 712 to 715, `BIGWOOSH_2H_01` to `04`) at the rate's factor of the attack speed over 300 (the float `0x890E78`) times `w` × 0.5 (`0x68276C`–`0x68279F`); with any other, 500 at `w` × 0.5, as the classes 1 and 2.
  So two weapons' swing in the air is one sample of 516 at the strike's start, below its own rate at every speed: the factor 0.1625 to 0.1699 at the attack speed 100, 0.2275 to 0.2379 at 140 and 0.3575 to 0.3738 at the most, 220, the sample at 0.66 to 0.67, 0.73 to 0.74 and 0.86 to 0.87 of its rate; only at 300, which no speed reaches, would it be the plain swing's.
  For every other class the start's post plays what a hit's plays, its profile at `w` × 0.5: its case reads neither value.
  For the classes 1 and 2 a striker whose record's type is 140 plays `MAGE_BLITZSCHLAG` (2011) as well, by the swing's same arguments (`0x682707`–`0x68274D`; "Spells and arts" below).
  The striker's record is sought in the first list alone (`0x6788B0` at `0x68270A`, its type at the record's `+0x08`), so that only the first list's creatures, those hostile to the hero, play it ("The idle noises" below).
  **Seen:** the goblin's swings picked 503's group 5 at each of its strikes, the Seraphim's 500's group 5 at each of hers.
  **Seen** 2026-11-22 (#3346) under the driver, the original muted, in a Gladiator's new game under the god mode: the two posts and the action's sub-state 0 probed with their values (`0x4E52B7`, `0x4EA6FD`, `0x4E5316`, `0x4E4E20`), the handler's two calls of `playSFX` with their arguments (`0x682702`, `0x6828D6`), the picks `0x4261D0` and the hit's test `0x4EA1F0` traced.
  With his one sword 7900 (the class 1), a click on the ground with Ctrl held began the action's sub-state 0 with the target 0 in the click's frame, and in that frame the start's post (5, 2, 1, 1, 0, 6, 1, 140), one `playSFX(650, 0, 0.4875, 0.5, 1, 1, 1.0, …)` of 500's group 5 and the post of the sub-command 0; the hit's test then ran at each step of the strike, about 0.1 s apart, and `0x4EA6FD` posted nothing.
  With a second sword in his other hand (the driver's `wear` into the slot 12, the class 8), each of 11 strikes in the air posted (5, 2, 1, 8, 0, 6, 1, speed) at its start and played one sample of 516's group 5 (712, 713, 714 or 715), its factor the speed over 300 times `w` × 0.5: 0.16435, 0.16620, 0.16806 and 0.16991 at the attack speed 100, and 0.36157, 0.36972 and 0.37380 at 220; none posted at `0x4EA6FD`.
  One of them, of the factor 0.36972, had its sample's rate set to 38,354 from its own 44,100 (`AIL_set_sample_playback_rate`): the factor plus 0.5.
  At an immortal goblin warrior 76 within reach, each of six strikes of his two swords posted twice at `0x4EA6FD`, 0.77 to 1.0 s apart at the attack speed 100, (5, 2, 1, 8, 0, 0, 1, 100), each with one sample of 500's group 5 at a factor of 0.4875 to 0.5097; the goblins' strikes at him posted there alike, (5, 2, 8, 0, 0, 0, the goblin's id, its attack speed), with 503's group 5.
  Of the 57 starts in the sub-state 0, the 12 without a target, all his, posted the swing, and the 45 with one, 4 of his and 41 of the goblins', did not.
- **At the target** (the creature's event 5's handler after `0x56B130`, `0x5320B2`–`0x532146` and `0x532731`–`0x5329D0`): a hit that did damage plays the striker's weapon's `HIT` (1) by the item's profile (`items.pak +0x24`, docs/02 §6.1, read by `0x425EC0`, which falls back on a weapon of the record's kind when it is 0), the fist's (502) for a strike of no weapon (below); else its `PARADE` (2), the fist's `FIST_MISS`; for the target types 512, 536, 543, 545 and 567–591 the weapon's `MISS` (0) or nothing ("The fight" below, "The animals' parade").
  Each of the five calls is `playSFX(id, 0, 0.5, 0.5, 1, the target, 1.0, 0, 0)` (the pushes at `0x5320E6`–`0x532107` and `0x532113`–`0x532136` for the hit, `0x532856`–`0x53287D` and `0x532899`–`0x5328B3` for the parade, `0x53299C`–`0x5329C2` for the animals' miss): the sample at its own rate, at the target's place's volume.
  The strike's record, the event's `+0x14` (read 2026-11-22 for #3348, **confirmed** by code and **seen**, below): `+0x00` the weapon's type, `+0x04` its object's id, `+0x08` the attacker's id, `+0x0C` to `+0x12` the four kinds' fixed damages, which the resolution writes over with the blow's parts as they came through the resistances (`0x56DF81`–`0x56DFAF`, docs/re/fight.md, "A strike's resolution"), so that the handler finds at `+0x0C` the blow's physical part.
  The weapon whose sounds play is the one that `0x56B130` answers through its second argument (`0x56B5F8`–`0x56B602`, the handler's `[esp + 0x48]`, 0 before the call): the type of the record's `+0x04` object where that is a weapon (`cWeapon`, `0x56B32F`), else of the attacker's item of the slot 13, else of 12 (`0x556F50`), else none.
  Where the record's type is one of the category 12, an effect's object (`0x4280B0`, `items.pak +0x2E`), neither branch plays a sound, and the hit that did damage calls no voice either (`0x5320D2`, `0x532745`): the strikes of the spells' objects, whose damage event names the object itself, its type and its id (`0x5ABD80` at `0x5ABE3F`–`0x5ABE5D`; docs/re/arts.md, "The objects' hits").
  Else a hit of no weapon plays the fist's `HIT` where the blow's physical part (`+0x0C`) is above 0 (`0x5320E0`), and where it is 0 the type 0's, which `0x425EC0` answers 0 for, and `playSFX` plays nothing for the sound 0 (`0x69357F`); a strike of no weapon that did nothing plays the fist's `PARADE` whatever its parts (`0x532856`).
  **Seen:** the goblin's hits at the hero picked 502's group 1, its strikes that did nothing (the god mode) 502's group 2.
  **Seen** 2026-11-22 under the driver (the Vampiress at 3250,2511 under the god mode, probes at `0x5320D0` and `0x532737` reading the record, the weapon and the damage): a goblin warrior's bare-handed strikes at her the records (0, 0, its id, the physical part 13, 8, 6, 9, 10), no weapon, the hits' fist; her sword's at a goblin the record (7906, its object 19, 1, 27) and the weapon 7906; a goblin mage's ball (its spell 53, the object 867) the record (867, the object 1408, the mage 1182, 9), `0x4280B0` true, and no sound at her in that frame.
  The starting weapons sound as their parents (read 2026-11-10 for #2488, **confirmed** by code): the items' table's loader (`0x4257A0`, at `0x425A1A`–`0x425AB3`) copies each `Weapon.pak` type's parent's entry of `items.pak` onto the type's, keeping the type's `+0x18` and `+0x20`, so that the type takes its parent's sound profile `+0x24`, and no derived type on file has a slot of its own; the Seraphim's 7901 of the parent 1724 plays the sword's profile 500, `SWORD_HIT01` to `08` after a hit that did damage and `SWORD_PARADE01` to `08` after a strike that did none, the Gladiator's 7900, the Dark Elf's 7903 and the Vampiress's 7906 the same, the Mage's 7904 the iron staff's 506, the Dwarf's 7909 the warhammer's 508, the Daemon's 7908 (through 7803) the brass knuckles' 513, and the Wood Elf's 7902 the bow's 501.
  A missed strike and a blocked one sound alike: every strike that does no damage plays the weapon's `PARADE` and the streaks 773; `MISS` is the animals' alone.
  Where a type's profile is 0, `0x425EC0` takes a weapon of its family's by `srand(type)` (#2496): for a type below 8,191 of a `Weapon.pak` record (the item's `+0x18` its index, the record's `+0x80` the type), its family `+0x85` picks five weapons (0: 1724, 1725, 1726, 1728, 1729; 1: 1727, 1712, 1713, 1714, 1712; 5 and 6: 1722, 1723, 1737, 1738, 1754; 8 and 9: 1743, 1731, 1730, 1732, 1733; 10 to 12: 1862 to 1866; 21 to 24: 1875, 1852, 1717, 1716, 1850; none for the others), one by `srand(type)` and `rand() % 5` (the C library's, its state times 214,013 plus 2,531,011, `0x849B40`), whose profile it takes, the shared `rand()` then seeded again from a counter (`0xAAB5E8`); some 129 types take it, the Daemon's swords 1242 to 1245, 1711, 1833 and 1858 among them (read 2026-11-10 for #2488, **confirmed** by code).
  The earlier reading that the starting weapons are silent came from a trace of `0x4261D0`, which `0x425EC0` never calls.
- **The shot** (`0x4DCB80`): the bow's group 3 (`SHOOT`) of the profile of the weapon's item type (`0x425EC0(type, 3, 0)` at `0x4DF047`), at the shooter, by `playSFX(id, 0, 0.5, 0.5, 1, the shooter, 1.0, 0, 0)` (read 2026-11-21 for #3208, **confirmed** by code); the arrow's event takes that type at its `+0x08` (`cEventArrow`, `0x4EB700`, called at `0x4DEFD7`), which the arrow keeps at `+0x20C` (`0x5BD2D0`).
  The plain arrow's hit (`0x5BB010`'s case `0xBFE`), where it ends in what it hits rather than passing through, plays that type's group 1 (`HIT`, `0x425EC0(type, 1, 0)` at `0x5BBE00`) by the shot's same arguments but the object, `playSFX(id, 0, 0.5, 0.5, 1, the arrow, 1.0, 0, 0)` (`0x5BBDC9`–`0x5BBE0D`, the object the arrow's own id, its `+0x0C`), before the strike that it sends; no other arrow's case plays one (3069's `0xBFD` none).
  That sample is not heard (read 2026-11-22 for #3343, **confirmed** by code, and **seen**, below): the sound manager holds no record of an arrow, so that the sample starts at the volume 0 and the pan 0.5 (`0x693D8C`) and the update leaves its channel as it is ("A sound's place" below, "The update's part").
  An arrow never reports itself as a creature and an effect's object do ("The records' reach"): the update and the draw of its class (`0x5BAFD0` and `0x5BAF00`, the second and the sixth entries of its table at `0x891AB4`, where the effect's object's table at `0x89199C` holds `0x5A6210` and `0x5A9C50`) call `0x5BB010` and the arrow's own drawing and never the report `0x5A6680`, and the arrows' code (`0x5BA000`–`0x5BF800`) posts no sound event.
  An arrow that takes the id of an object gone whose record is left would sound at that record's place (**hypothesis**, from the records' keeping alone).
  Then the strike's resolution sounds at the target as a blow's, for every arrow (**seen** 2026-11-20, #3132, docs/re/arts.md, "The Wood Elf's"), which is all that is heard of a plain arrow's hit.
- The pick `0x4261D0(profile, group)` takes one of the group's 8 slots by `rand() & 7`.
- **Seen** 2026-11-22 (#3343) under the driver, the original muted, in a Seraphim's new game under the god mode at the zoom 1, an immortal goblin warrior 76 made two cells from her: `playSFX` traced with its nine arguments, the volume and the pan it sets probed at `0x693E40`, the rate it sets and the sample's own at `0x693E7F`, the picks of `0x4261D0` traced.
  Every weapon's call had the arguments above but its id, its `r` and its object, and every sample's own rate was 44,100.
  The swings, 8 of her sword 7901 (500's group 5) at her and 30 of the goblin's bare hands (503's group 5) at it, had `r` one of 0.4875, 0.49306, 0.49861, 0.50417 and 0.50972 and the rate set 43,548, 43,793, 44,038, 44,283 or 44,528.
  The sounds at the target, her sword's 3 `HIT`s and 5 `PARADE`s at the goblin, each in the frame of her swing and before it, and the fist's 7 `HIT`s and 23 `PARADE`s at her, had `r` 0.5 and the rate set 44,100.
  Every sample at her, a swing's or a target's sound's, was set to the volume 0.3731 and the pan 0.5, and every one at the goblin to 0.3375 and 0.6365: the place's volumes 0.746 and 0.675 times the effects' level 0.5, whatever the `r`.
  With the Wood Elf's bow 7902 put into her slot 12 (the driver's `wear`), her 8 shots each played the bow's `SHOOT` at her (`r` 0.5, the rate 44,100, the volume 0.3731), then 50 to 70 ms later, in one frame, the bow's `HIT` at the arrow, an object's id of its own each time, set to the volume 0 and the pan 0.5, and the bow's `HIT` at the goblin, the strike's resolution's, at 0.3375.
  For three of those arrows the update's tail was probed too (`0x6A0073`, the answer of `0x678260`): it asked for the arrow's place 5, 10 and 12 times while the sample played and was answered none each time, where her own and the goblin's channels were answered every time.

**The hero's lines**, samples by name (`0x693FE0`), most of them of the 3,404 MP3s of `sound.pak` (docs/02 §10.2), the battle cries and `ENEMYKILLME` WAVs, of every class (counted on `sound.pak` 2026-11-28 for #3938, **confirmed** by the data):

- `HITENEMY_nn_<class>` (11 a class) from `0x6852B0` when a creature not the hero takes the group 2 or 3, 10 s since the last, one in five;
- `BATTLECRY_nn_<class>` (10 a class) at the art's event (5, 1) of a combat art started at its order, one in three, one in two for the types 2, 6 and 7 (the Gladiator, the Vampiress by day and by night), surely after the own cries of 1003, 1009 to 1011 and 1013, never after the Gladiator's 1012, nor for an art started after the hero walked to its reach, nor while a line by name of the hero still plays ("Spells and arts" below, "The battle cry");
- `ENEMYKILLME_nn_<class>` (6 a class) at the hero's `DEATH`, with `MUSIC_DEATH` (6505, `0x694FE0`).

The lines by name are one at a time (`+0xB7E0`), the dialogues' voice-overs among them (`PlaySound`, docs/re/netscript.md, "Dialogues"): each stops the one that plays, and `0x693FB0` stops it, at the hero's critical-hit cry and as a dialogue's window closes; the hero's breath gives way to one, and `FOE_ON_THE_RUN`/`ENEMYFLEES` wait for silence.
The Vampiress's case of the voice function (5, at `0x689AD4`) takes one of her profiles 1010 and 1011 at even odds by day, and 1012 `realvamp` while the manager's `+0xAF48` holds her night form's flag, which the event (9, `0x49`) sets as her form changes (read 2026-11-04 for #2009, **confirmed** by code).
`realvamp` holds the groups 1 to 3 alone (`ATTACK`, `NORMALHIT`, `CRITICALHIT`), so that in her night form her attack's and her hits' cries are its own and she has no other voice of the profile.
The flag is the manager's, not the speaker's: a creature of her case speaks so while the local hero wears the night form (**hypothesis**: only the heroes take that case).

### A sound's place

Recovered 2026-10-23 (#731).
On the 2D path the sound manager places a sample by its method `0x678260(id, factor, x, y)`, which answers a pan and a volume: by the place `x`, `y`, else, both 0, by the place of the object `id` from its sound record (`+0xC`, `+0x10`, found by `0x6781D0` in the manager's three lists), against the listener's (`+0xAF2C`, `+0xAF30`).
It answers nothing for an object of which the manager holds no record.

- **The units:** the world's screen pixels at the zoom of 1, `48 (cx − cy)` right and `24 (cx + cy)` down for the cell `cx`, `cy` (**confirmed** against the creatures' cells: the Seraphim at 3236,2511 was the listener at 34,799 and 137,944, the creature at 3238,2518 at 34,560 and 138,167).
- **The distance:** the offsets as integers, then 1,007 of the longer side and 441 of the shorter per 1,024, less 40 of the longer while it is under 16 times the shorter, rounded (`+ 512 >> 10`); at most the hearing distance `H` = `+0xB790` × (1.5 − `+0x84`) × `factor`.
- **The volume** falls along three lines: from `+0x84` at the listener to `V1` = ((0.5 − `+0xB7A4`) × (`+0x84` − 0.5) + `+0xB7A4`) × `factor` at `+0xB7A0` × `H`, to `+0xB7AC` × `factor` at `+0xB7A8` × `H`, to 0 at `H`.
  The factor scales the hearing distance and the curve's two later points, never the volume at the listener (`0x67837C`–`0x6783ED`), so that a sound of a factor above 1 grows louder with its distance (**confirmed** by code, 2026-11-21, #3068).
- **The pan,** from 0, left, to 1, right: with the sound right of the listener, 1 − `r` / 2, left of it `r` / 2, where `r` is the share of the (capped) distance that runs up or down the screen; straight above or below it, `r` with its sign, a quirk the next step mostly hides.
  Then it is pulled back to the middle by 1 − `d` / `+0xB798`, wholly at the listener, not at all from `+0xB798` on; the creature id 1, the hero, is always in the middle.
- **The values** (the driver of #448, the Seraphim's new game, a second-session probe of `0x678260` as creatures came at the hero, 40 calls): `+0x84` 0.75, `+0xB790` 1,200, `+0xB798` 260, `+0xB7A0` to `+0xB7AC` 0.5, 0.5, 0.9 and 0.1, the factor 1; so `H` = 900 pixels, and the volume runs from 0.75 to 0.5 at 450 pixels, to 0.1 at 810, to 0 at 900.
  Every call's volume and pan came out as above to three decimals, as the creature at 813 pixels (0.097, 0.711), the one at 322 (0.571, 0.346) and the one beyond 900 (0, 0.515).
  `+0x84` is the volume at the listener, which the zoom sets, 0.75 at the zoom 1 ("The listener and the zoom" below); what sets the other values is not read.
- **`playSFX`'s part** (read 2026-11-21 for #3068, **confirmed** by code, the original not run): `playSFX` (`0x693510`) takes nine arguments, the sound's id, a flag by which the sound takes the first channel where `0x693040` finds none free, the rate's factor, the pan of a sound not placed, the flag of a placed sound, the object's id or −1 for the middle, the place's factor, the flag of a loop, and a ninth that it never reads; `0x6934E0` passes its seven on with the loop's flag set.
  As it starts a placed sample at an object it asks `0x678260(object, 1.0, 0, 0)` (`0x693D0D`–`0x693D19`): no place of its own, and the factor the constant 1 whatever its seventh argument.
  It sets the sample to the volume answered times the effects' level `+0x78`, held to 0…1 (the compares with `0x890668` and `0x89066C`), and to the pan answered; where the manager holds no record of the object, the sample starts at the volume 0 and the pan 0.5 (`0x693D8C`).
  It keeps the sound's id, the pan, the flag, the object and the seventh argument in the channel's record (`+0x98`, `+0xA4`, `+0xA8`, `+0xAC` and `+0xB0` of the 28 records of `0x30` bytes).
- **The update's part** (**confirmed** by code): the tail of the manager's update (`0x6A0035`, in the block that runs once the time gathered in `+0xB7B0` is above 0.05 s, so at each of the world's ticks, the update being called from the tick's function `0x60F130` after the kernel's call `0x809170`) goes through the 28 channels' records and, for each placed one of an object, asks `0x678260(object, the channel's +0xB0, 0, 0)` (`0x6A006E`), then sets the sample to the volume answered times `+0x78`, held to 0…1 (`0x6A0D30`), and to the pan.
  A channel whose object has no record it leaves as it is.
  So `playSFX`'s seventh argument is the factor of `0x678260`, in force from the first update after the start and not at the start itself, and a sound follows its object and the listener while it plays.
  What these notes call a call's volume of 1 is that factor of 1.
  No volume above 1 reaches Miles (`AIL_set_sample_volume_pan`).
- **The records' reach** (**confirmed** by code): an object has a record once it has reported itself within `+0xB790` of the listener, 1,200 pixels whatever the zoom and the factor (`0x68407F`, `0x68425F`): a creature by its animation step (the event 6, `0x59435B`), an effect's object by its update and its draw (`0x5A6680` at `0x5A67CD`, from `0x5A6210` and `0x5A9C50`).
  An arrow reports itself by neither and has no record, so that a sample placed at it is not heard ("The weapons" above, the plain arrow's hit).
  The event (6, 2), which the world view's pass posts (`0x6300D3`), measures the records again and drops those beyond 1,200 pixels, but the hero's and those of the flag 2 (`0x683964`–`0x683B65`); nothing else is found to take a record of the second list away but the manager's reset (`0x676488`), so that one of an object gone stays until the listener is 1,200 pixels from it.
  So beyond 1,200 pixels an object's sound is not placed at all, whatever its factor: it keeps the volume it had, 0 where it started there.
  An effect's object reports itself only once its particle system has started: its report wants the bit of the value 2 of its `+0x48`, which the object's event handler sets after it has started the system (`0x5A3840`: the start `0x7CC040` at `0x5A3C00`, the bit at `0x5A3C40`), and that start is what plays the object's sound (**confirmed** by code).
  So such a sample starts with no record, at the volume 0, unless a record of an earlier object of its id is left, and is heard from the first update after its object's first report (**hypothesis**: read off the order of the code, not traced; a silence of a world's tick at most at the sample's head, none if the kernel updates the new object in the tick that made it).
- **The factors passed** (a scan of the pushes before the 217 calls of `playSFX` and the 40 of `0x6934E0`, the registers among them followed; **confirmed** by code for the three): every placed call passes 1.0 but the gun's fire, 5.0 (`0x7C3C19`, "Spells and arts" below), the fires' loop, 0.3, 0.4 or 0.6 by the fire's type and 0.25 for a type not listed (`0x690587`, "Ambience" below), and the torch's loop, 0.4 (`0x7753CB`, `TORCHFIRE_LOOP` 219 of the object 787).
  A factor below 1 leaves the sound as loud as any sample at its object and makes it fall sooner; one above 1 makes it rise with the distance.
  At the zoom 1, in pixels, before the effects' level and the hold at 1:

  | Factor | At the object | First point | Second point | Silent from |
  |---|---|---|---|---|
  | 1 | 0.75 | 0.5 at 450 | 0.1 at 810 | 900 |
  | 0.25 | 0.75 | 0.125 at 112.5 | 0.025 at 202.5 | 225 |
  | 0.3 | 0.75 | 0.15 at 135 | 0.03 at 243 | 270 |
  | 0.4 | 0.75 | 0.2 at 180 | 0.04 at 324 | 360 |
  | 0.6 | 0.75 | 0.3 at 270 | 0.06 at 486 | 540 |
  | 5 | 0.75 | 2.5 at 2,250 | 0.5 at 4,050 | 4,500 |

- **A gunshot against a plain sample** (the factor 5 at the zoom 1, `e` the effects' level, 0.5 at the default; computed from the code's lines and the values seen for #731, not heard): at its object a shot plays at 0.75 `e`, as any sample at the listener, so that the hero's own shots are no louder than its other sounds.
  From there its volume rises with the distance `d`, (0.75 + 1.75 `d` / 2,250) `e`: 1.1 `e` at 450 pixels, where a plain sample has 0.5 `e`; 1.38 `e` at 810, where a plain one has 0.1 `e`; 1.45 `e` at 900, where a plain one is silent; and 1.68 `e` at 1,200, 2.24 times a plain sample at the listener.
  The hold at 1 cuts it from 2,250 (1 / `e` − 0.75) / 1.75 pixels on: nowhere within 1,200 at the default level, from 321 pixels at the level 1.
  It is heard as far as its object has a record, 1,200 pixels, against a plain sample's 900, and not to the 4,500 of its curve.
- **The 3D path** (the manager's `+0x80` 1, by code alone): `0x6785A0(object, factor, 0, 0)` answers the sample's place, the offsets over 100 with 1 added to the depth, none for the listener's own id (`+0xAF40`), a volume by the same three lines, and the factor, by which the distances are set, `f` × 100 and `f` × 0.3 + 10 (`0x69389A`, `0x6A00EF`); `playSFX` passes it the factor 1 too (`0x69381D`) and the update the channel's (`0x6A00A5`).
  Its hearing distance takes the factor on the zoom's term alone, `+0xB790` × (0.75 − (`+0x84` − 0.75) × `f`), 900 at the zoom 1 whatever the factor.

## The idle noises

Recovered 2026-10-23 (#714) from the sound manager's update (`0x69B770`) and its event handler (`0x67A7A0`), and checked in the running original under the driver of #448.

- **The lists.** The sound events 6 and 11 report the objects near the hero (the sub-command 0 or 1 with the object's id, place and type; 2 measures the distances again and drops those beyond `+0xB790`, 1,200 pixels, "A sound's place" above; 4 and 5 set and clear a record's flag 2; 6 sets the flag 4 or 8): the sub-command 1 and the hero go into the first list, 32 records of `0x88` bytes at `+0xDA4`, the others into the second, 256 at `+0x1EA4` (a third, 16 at `+0xA6A4`, takes the event 10's objects, `+0xAF34` to `+0xAF3C` counting them).
  **Seen** (a trace of `0x67A7A0` at the Seraphim's start, 32,000 calls): the thieves and bandits, hostile to the hero, came with the event 6's sub-command 1, the rabbits, pigs and novices and the type 679 of the start, peaceful, with its 0, the fires `FX_FIRE_L` (type 886, which this reading first took for birds) with the event 11, the hero (id 1) with 0 into the first list by its id.
- **The tick.** The update runs at the world's tick (**seen**: a call every 0.1 to 0.13 s, its time as the argument), and its idle noises' block when the time it gathers is above 0.05 s, so at each tick.
- **The first list**, within `+0xB790` (1,200 pixels) by the integer distance of `0x678260` (above): `rand() % 20` gives 0, the record's state `+0xDBC` is neither 2 nor 6, the creature does not speak (`0x678AF0`); the state gives the group, 0 → 0, 1 → 1, 3 → 4, 4 → 5, 5 → 6 (the names' `APPROACH`, `ATTACK`, `FOLLOW`, `FOLLOW_HEROFLEE`, `FLEE`), and the type a case through the byte table at `0x6A03C8` (the types `0x20` to `0x2CA`) and the jump table at `0x6A0240`: a roll of one in 2 to 5 or none, a profile, a wait of 0.5 to 60 s, a volume added.
  A record of the flag 4 or 8 takes another path by the type's name (not read).
  `0x68BEA0` keeps the state from the record's counters (`+0xDFE` to `+0xE08`, the shares in per cent of the stand, the walk, the run, the defence, the strike and the cast among its motions of the last 16 updates, "The hero's comments" below) and its moves against the hero's ("The states" below); a new record is in the state 0.
- **The states** (`0x68BEA0`, at each update right after each record's shares are made anew, "The motions' classes" below; read 2026-11-25 for #3335, **confirmed** by code and **seen** below), at a record's offsets (the record at `+0xDA4 + 0x88·i` of the manager):
  - **The move against the hero** (`+0x1E`, `0x68C6FF` to `0x68C765`): the record's direction `d` (`+0x20` to `+0x28`, normalised) is the step that the creature's last walk or run posted, the sound event (6, 3) of each step (`0x5943C9` in `0x5941A0`), its three values times 0.0001 (`0x683BB9`), and it stays while the creature stands; `u` is the unit vector from the hero's record's place to the record's (`+0x0C`, `+0x10`), for the hero's own record from the nearest other record's.
    By their `x` and `y` alone: 0, towards the hero, where `d + u` lies within 0.2 of 0 on both axes; else 1, away from the hero, where `d − u` lies within 0.2 of 0 on both; else 2, aside, or a record with no step yet.
  - **The state** (`+0x18`, `0x68C773` to `0x68C82F`), by the record's shares (the stand `+0x5A`, the walk `+0x5C`, the run `+0x5E`, the strike `+0x62`, the cast `+0x64`; the defence's `+0x60` is read by none), the first rule that holds:
    - the cast's share 2 or more (one cast among the 16): 2;
    - else the strike's 31 or more: 1;
    - else, with the walk's and the run's both 50 or less: 0 where the stand's is over 50, else the state stays;
    - else (the walk's or the run's over 50), for a record other than the hero's while the hero has one: where the hero's own run share is 70 or less, 3 for the move 0 and 5 for the move 1 within 500 pixels (the record's distance `+0x14`, at the zoom 1), else the state stays; where the hero's run share is over 70, 4 for the move 0, else the state stays;
    - then 6, whatever came before, where the record's health in per cent (`+0x2C`) is under 1; the same test at the head of the update makes a dead record 6, and takes one of the state 6 that is not the hero's out of the list once its sample no longer plays (`0x692F30` not 4).
  - So a state lasts until a rule gives another: a creature that stops walking at the hero stays in 3 until its stand's share passes 50, and one that walks aside keeps the state it had.
  - The idle noises' groups by the states (above): 0 `APPROACH`, 1 `ATTACK`, 3 `FOLLOW` (the group 4), 4 `FOLLOW_HEROFLEE` (5), 5 `FLEE` (6); the states 2 and 6 roll none.
  - **Seen** 2026-11-25 (the driver of #448, the Seraphim's new game under the god mode at 3300,2560 of the sector 51,39, three dormant goblin warriors 76 there, an orc shaman 67 and two goblin warriors 76 made hostile beside her, a second Frida session reading the first list's records at `0x69CB23` at every tick for some 180 s):
    - the dormant goblins standing 500 to 1,190 pixels off: 0 and 1 by turns, as their idle fidget's attack clip (79) took the strike's share to 31 and let it fall to 25, as on 2026-11-23 ("The motions' classes" below);
    - a goblin running at her (the run's share 56, the move 0): 3, then 1 as it struck;
    - the shaman casting (its slot 157): 2 from the tick its cast's share reached 6, back to 0 as its stand's share passed 50 with no cast left among its 16;
    - a goblin following her as she ran away along a line (her run share 100): 4 from the tick its walk's share reached 62 and its strike's fell to 25, kept while it followed, its distance growing to 1,199 pixels, where its record was dropped; taken in again at 1,142 pixels as a new record (its 16 classes the stand's at first, its walk's share 12), 0, then 3 from its walk's 62 while she stood;
    - three killed by the driver's `kill`: 6 at once, at the health 0;
    - not seen: the state 5, no creature walking away from her within 500 pixels.
- **The second list**, within `+0xB790` × (1.5 − `+0x84`) (900 pixels): `rand() % 70` gives 0, the state is 0 (which nothing changes in this list), the creature does not speak and its own sample does not play (`+0x1ED8`, `0x678E40`); the type a case through a switch: a roll, a variant of a profile's group 0 or a sound id of a run at random, a wait of 0 to 10 s, a volume added.
  The townsfolk's murmurs (the runs from 13,450, 13,600 and 16,050) also wait for the flag 2 to be clear; the types 702 to 705 take one run while the manager's `+0x8C` is 1 and another while it is not (`+0x8C` not read); 52, 74, 88 and 100 to 103 ask `0x678DA0` for the group.
- **The noise** plays as a voice: unless its id waits (`0x679170`), at a factor of the rate of 0.45 + (`rand() % 10`) / 90 plus the case's value (−0.2 to 0.7; **hypothesis** that it acts as the voices' factor does, #1140), the id then waiting the case's seconds (`0x679120`; the second list only for a wait that is not 0), one sample a creature (`0x678930`, `0x678980`).
  A roll of the first list that fails leaves the profile of the record before it, at first 0, which picks nothing.
- **The cases**, read off the two switches by a walk of the code with the type known and `rand()` free (311 types of the first list, 241 of the second): the first's profiles are the creatures' voices' (the wolves 2014 one in two, the bears 2009 and the boars 2004 one in three, the goblins 2031 one in three, 30 s, the thieves 2023 one in three, 60 s, the boss 2026 one in five, 5 s); the second's add the animals' (the pigs 2011 and the rabbits' none), the novices 2055, the townsfolk's murmurs and the children's.
  **Checked** at the start (the trace of `0x4261D0`, `sound-pick`): three pigs made 11 picks of 2011's group 0 in 64 s against 12.6 by these rolls, three thieves 38 of 2023 against about 30.

## Footsteps by the ground

A function around `0x68EDDA` plays a footstep: it switches on the nature (`nature − 0x10`, byte table `0x68FED0`, jump table `0x68FEB0`) and calls `0x4261D0(sound, group)` with the footstep group:

| Natures | Group |
|---|---|
| `DESERT`, `KIESROAD`, `KIES` | 6 `FOOTSTEP_SAND` |
| `ARCTIC` | 3 `FOOTSTEP_SNOW` |
| `WALD`, `GRASS`, none and any other byte | 1 `FOOTSTEP_GRASS` |
| `SUMPF` | 4 `FOOTSTEP_SWAMP` |
| `LAVA`, `BRIDGE`, `DUNGEON`, `STONEROAD`, `IND-STONE` | 5 `FOOTSTEP_STONE` |
| `WATERA`, `WATERB` | 2 `FOOTSTEP_WATER` |
| `IND-WOOD` | 7 `FOOTSTEP_WOOD` |

Before the switch it skips three values of a word in `esi` (`0x22D`, `0x22E`, `0x48`: the types 557 and 558, horses, and 72, the unicorn) to a path that checks for water (`0x68EE24`) (**hypothesis**: the horses' branch that "The other creatures' footsteps" below reads, the horse's profile 105 by the ground).

Read 2026-10-19 (#141, **confirmed** by code): a creature's step, `0x639080`, calls the footstep with the nature of the ground's cell under it, but with `BRIDGE` (`0x70`) on a `WATERA` or `WATERB` cell whose second corner heights (`+0x18`, left, top, right, bottom) differ from its first and lie above 0 at the right or the bottom corner, or at both the left and the top: on a bridge over the water the steps are stone's, as the creature stands on the bridge's deck (docs/re/movement.md, "The height").

The same step makes the footprint, a decal that the ground's nature chooses (`0x6392AE`; docs/re/drawing.md, "The footprints"), and for a player of the creature's `+0x1FC` bit 1 (six pieces of set 23, docs/re/sets.md M8) an object 878 (`FX_SMALLFIRE`) at the foot in its place (`0x63918C`–`0x6392A9`); the footstep's sound follows either way (read 2026-11-02).

## Footprints

A function around `0x6392AE` loads a footprint texture by the nature of the cell (`nature − 0x10` up to `0x90`, byte table `0x639AB0`, jump table `0x639A9C`): `DESERT` `FOOTSTEPDESERT.TGA`, `ARCTIC` `FOOTSTEPSNOW.TGA`, `SUMPF` `FOOTSTEPSWAMP.TGA`, `WATERA` and `WATERB` the ripples `footstepWaterA_01.tga` to `05`; the other natures leave none.
On the two waters it then compares the cell's second corner heights (`+0x18`) with the first (`+0x10`), as for the footsteps above, and reads the cell's liquid material, the byte `+0xF8` of the sector's record (the sector's `+0x17C`, docs/re/daynight.md) on a bridge over the water and on `WATERB`, else the one at `+0xF7`.
Where the material is 13 and the building at the global cell (3563, 1336) has the state 2, the drained basin of sector 55,20 and its dungeon's pools, the step leaves neither ripple nor footprint and sounds as on `BRIDGE`, the stone group (`0x63968C` to `0x6397C3`, read 2026-11-21 for #3021, **confirmed** by code and **seen** by a trace of `0x68EB90`: the nature `0xA0` before the basin was drained and `0x70` after, on one cell; docs/re/drawing.md, "The liquid cells").
The two bytes choose nothing else: both waters take the `A` ripples, the `footstepWaterB` series of `texture.pak` is named nowhere in `Sacred.exe`, and the bridge's test changes the sound's nature alone, the ripple laid all the same (read 2026-11-21 for #3066).
No pak holds `FOOTSTEPSWAMP.TGA`, and the world's draw passes over the swamp's cells, so a step on `SUMPF` shows nothing (the picture's absence **confirmed** on the files; the draw read in the code, not seen).
What a footprint is, which creatures lay one, where it lies, how it is drawn and how long it stands: docs/re/drawing.md, "The footprints".

## The atmosphere by the region

The sound manager's `0x696A90` chooses the ambient loop (an `ATMO_*` file of `mp3/`, or a music that stands for one) by the region's music and the nature of the hero's sector (read 2026-11-04 for #1093, **confirmed** by code and seen in the original, below).
Its object holds the state at fixed offsets, which the region's event and the renderer's set ("The region's music" below, docs/re/daynight.md):

| Offset | Size | Meaning |
|---|---|---|
| `+0x692` | u16 | the region's music, its sieges' and world change's overrides applied |
| `+0xA34` | u16 | the phase of the day, from the renderer's event of type 3: 0 the day, 1 the dusk, 2 the night, 3 the dawn |
| `+0xA36` | u16 | the nature of the hero's sector, `sectors.keyx +0x1D8` (docs/02 §5.1), a cell's nature byte, which the region's event carries (the sector's object's `+0x2C`); not the cell's under the hero, as was supposed before (**seen**: `0x40` in 50,39, `0xB0` in the capital's 17,13) |
| `+0xA38` | u32 | the value of `Globalchange1` |
| `+0xA3C` | u32 | the value of `RegionChange`, a bit set: the bit of the region at `+0xA40` selects `MUSIC_VILLAGE_SIEGE_UNDEAD` |
| `+0xA40` | u32 | the region of the sector's area (`0x602250`); `0x6E` is replaced by `0xB` |

A sector without music posts no region's event, so that all of them stay the last sector's of music there ("The region's music" below, #2001).
It plays a loop through `0x694510(id, 0, 0)`, `cMSS::playMusic` (its log line), which plays the music too: it takes the volume at `+0x78` for a name that starts with `ATMO` (after `SOUND_FX_`) and the one at `+0x7C` for the rest.
It answers whether it played one: where it plays none, the loop that plays stays, and a switch of the peace stream from the music to the ambient loop fails and is tried again at each frame, the music playing on ("The peace stream's alternation" below).
An ambient loop and a music track sound together only in a crossfade of the one stream they share (#1211).

It plays nothing while the sound or the music is off (the globals `0x17E9FA0` and `0xA1CD68`, the manager's `+0x11` and `+0x89`) or with `+0x69C` 1.
Else, with the region's music:

1. **The regions of a loop of their own.**
   `MUSIC_PUB` (6518) takes itself; `MUSIC_VILLAGE_SIEGE_MILITARY` (6551) takes `ATMO_VILLAGE_SIEGE_MILITARY_WINTER` on `ARCTIC`, else `…_SUMMER`; `MUSIC_MASCARELL` and `MUSIC_VILLAGE01` take the military siege's too in the regions where the handler turns them into its music (which it has already done, so that the test is moot).
   For these the loop is the nature's of the night's column below at any hour, and their own only on a nature outside the table; so the winter's never plays, as the night's `ARCTIC` comes first.
   A region whose bit `+0xA3C` holds takes `MUSIC_VILLAGE_SIEGE_UNDEAD` (6552) as its loop, whatever the nature and the hour: the siege's music plays on in the ambient phase.
2. **By night** (the dusk and the night), the nature's loop of the night (a switch on `nature − 0x10` at `0x696BDA`: byte table `0x696E54`, jump table `0x696E40`), else the music's of the night (a switch on `music − 6504` at `0x696D20`: byte table `0x697148`, jump table `0x69712C`).
3. **By day** (the day and the dawn), for `MUSIC_PILZWALD`, `MUSIC_KARIBIK`, `MUSIC_HELL`, `MUSIC_WAYTOHELL` and `MUSIC_PIRATENPUB` the music's loop of the day whatever the nature (a switch on `music − 6504` at `0x696C6B`: byte table `0x697058`, jump table `0x697034`); for the others the nature's loop of the day (at `0x696C27`: byte table `0x696F50`, jump table `0x696F38`), else the music's.

| Nature | Day | Night |
|---|---|---|
| `DESERT`, `KIES` | `ATMO_DESERT` | `ATMO_DESERT_NIGHT` |
| `ARCTIC` | `ATMO_ICE` | `ATMO_ICE_NIGHT` |
| `WALD`, `GRASS`, `SUMPF` | `ATMO_WOOD` | `ATMO_WOOD_NIGHT` |
| `LAVA` | `ATMO_VULCANO` | `ATMO_VULCANO_NIGHT` |
| `DUNGEON` | `ATMO_DUNGEON` | `ATMO_WOOD_NIGHT` |
| the rest (`BRIDGE`, the waters, the roads, the floors), none | the music's | the music's |

| Region's music | Day | Night |
|---|---|---|
| `ATMOSPOT_CEMETERY`, `ATMOSPOT_ARENA_OUTDOOR`, `MUSIC_MASCARELL`, `MUSIC_VILLAGE01`, `MUSIC_WOOD01`–`03`, `MUSIC_DRYADEN` | `ATMO_WOOD` | `ATMO_WOOD_NIGHT` |
| `ATMOSPOT_ARENA_INDOOR`, `MUSIC_DUNGEON01`–`04` | `ATMO_DUNGEON` | `ATMO_DUNGEON_NIGHT` |
| `MUSIC_DESERT01` | `ATMO_DESERT` | `ATMO_DESERT_NIGHT` |
| `MUSIC_LAVA01` | `ATMO_VULCANO` | `ATMO_VULCANO_NIGHT` |
| `MUSIC_ICE01` | `ATMO_ICE` | `ATMO_ICE_NIGHT` |
| `MUSIC_PILZWALD` | `ATMO_PILZWALD` | `ATMO_WOOD_NIGHT` |
| `MUSIC_KARIBIK` | `ATMO_KARIBIK` | `ATMO_WOOD_NIGHT` |
| `MUSIC_PIRATENPUB` | `ATMO_KARIBIK` | none |
| `MUSIC_NUKNUK` | none | `ATMO_WOOD_NIGHT` |
| `MUSIC_WAYTOHELL`, `MUSIC_HELL` | `ATMO_HELL` | `ATMO_HELL` |
| the rest (`MUSIC_HAUPTSTADT`, `MUSIC_DUNGEON_NUKNUK`, `ATMO_ICE_NIGHT`, none) | none | none |

The sectors' natures take 12 values (docs/02 §5.1), none of them `LAVA` or `SUMPF`: the lava's sectors, 83 of 88 on `STONEROAD`, take `ATMO_VULCANO` by their music, and the capital's 13 sectors, but two of `WALD` and `GRASS`, have no loop at all, so that their music plays on.

**Seen** 2026-11-04 in the original under the driver of #448 (`--mute`, the Seraphim's new game, traces of `0x694510` and `0x696A90`, the manager's fields read at `0x69BD18`):

- in 50,39 by day the nature `0x40` and the loop `ATMO_WOOD`;
- in the capital's 17,13 by day (`+0x692` 6702, `+0xA36` `0xB0`), `0x696A90` answered 0 at each frame once the timer passed 180 s, and the stream stayed in the music's phase;
- in the mushroom forest's 24,13 by day (6701 on `0x40`), `ATMO_PILZWALD` (6712), not the grass's `ATMO_WOOD`;
- in 52,39 in the dusk (6550 on `0x40`), `ATMO_WOOD_NIGHT`.

A static whose type has a sound profile (`items.pak +0x24`, docs/02 §6.1; the 22 waterfall types 15531 to 15560 have `atmospot_waterfall`, 10) sends the sound manager the event 13 with its key, its screen position (`+0x0E`, `+0x12`) and its type at every frame it is drawn (`cWorldView_renderTileRow`, `0x62B9D5` to `0x62B9FE`).
The manager keeps such statics in a list of 16 records (`+0xA6A4`, 0x88 bytes each, the count `+0xAF3C`; read 2026-11-03 for #1170): a static already listed is marked seen and its place and type taken anew (`0x684330`), a new one added while fewer than 16 are listed and its distance is under the manager's limit (`0x6843CC`, `+0xB790`); each frame the records' distances from the listener (`+0xAF2C`, `+0xAF30`) are measured in screen pixels by `0x6912B0`, the octagonal estimate `(1007·max + 441·min + 512) >> 10` of the two offsets' larger and smaller, less `40·max` inside where `max < 16·min` (`0x6838C3`).
Its profile 10 is played by no record (**seen** 2026-10-25, #227, check 25: nothing of it picked beside nine of them at 51,28), but six of the types loop the waterfall ("Ambience" below).

The scripts' variables `atmos_rg<N>` drive no sound (read 2026-11-04 for #1093, **confirmed** by code): the campaign's functions set them (`bekannter1` does `IncVar atmos_rg1`; 163 records of the Seraphim's tree, every one `atmos_rg`), and the variables' records `SetVar`, `IncVar`, `DecVar` and the fourth that names one (`0x49B2B0`, `0x49C930`, `0x49CEC0`, `0x49D450`) each copy a variable whose name's first seven characters are `atmo_rg` (`0x94F4FC`, compared with `0x85AA60`) into the interpreter's array of 150 regions' values (`+0x7750`, the number after the seven its index, held within 0 and 149).
  No name of the trees begins so (`atmos_r` is not `atmo_rg`), so the array is never written; nor is it read but by the interpreter's start, which clears it (`0x4613EA`), and its save and load (`0x467415`, `0x46A547`): a scan of `Sacred.exe` for the displacement `0x7750` finds no other code.
  So these variables play no ambient loop: they stay the scripts' own, which their tests read.

## The music profile

The sound profile `music` (slot 1 of `sndProfiles.pak`) names music by sound id in its groups, which the table above names: 0 `PEACE` and 1 `NEARBY` `MUSIC_WOOD01`–`03`, 2 `FIGHT` `MUSIC_FIGHT01`–`04`, 3 `JINGLE_DANGER01`–`08`, 4 `JINGLE_FIGHT_NORMAL01`–`08`, 5 `…HARD01`–`08`, 6 `JINGLE_FIGHT_OVER01`–`08`, 7 `JINGLE_FIGHT_EASY01`–`08` (docs/02 §10.3).
A function around `0x697730` plays `PEACE`: `0x4261D0(1, 0)` picks a variant of the `music` profile's group 0 and returns its sound id, which goes to `cMSS::playMusic`; the same function plays the `JINGLE_FIGHT_OVER` group (6) through `0x694FE0`.
Its conditions are read below, with the region's music.

### A music played once

Recovered 2026-10-23 (#734).
`0x694FE0(id, force, p4)`, a method of the sound manager, plays a music once on the music's stream, `+0x60C`: `MUSIC_DEATH` at the hero's death (`0x6852B0`, `0x694FE0(0x1969, 1, 0)`), the jingles of the `music` profile's groups.

- **When it plays nothing:** with the sound or the music off (the globals `0x17E9FA0` and `0xA1CD68`, the manager's `+0x11` and `+0x89`), with `+0x69C` 1, with `+0x6B1` set unless `p4` (which then forces it), while the music is `ATMOSPOT_ARENA_INDOOR` (`0x196C`), and at a music volume (`+0x7C`) of 0.001 or less or with bit 0 of `+0x64` clear; while the music is `0x196D` and one of the records that the manager follows (`+0xAF34` of them from `+0xDA4`, `0x88` bytes each) holds 689 (`0x2B1`) at its `+8` (**hypothesis**: a creature's type), it plays `0x198A` through `0x695E70` instead.
  `+0x69C` is set while the application is inactive ("The volumes" below) and `+0x89` is not read; `+0x6B1` is the scripts' control ("Scripts and notices" below).
- **The track playing:** unless a track holds the stream (`0x679260`: Miles' `AIL_stream_status` 4, playing) and `force` is 0, the stream is paused (`AIL_pause_stream`), waited for up to 250 polls of a millisecond to report it stopped or done (`0x692790`: statuses 8 and 2), closed and forgotten (`0x678100`): the track stops at once, with no fade.
- **In peace or with `+0xAF4A` set** it plays only when forced; then, with `force` 1 and a music other than `0x198D`–`0x198F`, it calls `0x697710` first when `+0xAF4A` is 1, and in peace (`+0x698` 3) sets the double at `+0xB7B8` to 200.
  `+0xB7B8` is the timer of the peace stream's alternation, and 200 makes it switch to the ambient loop at the next frame ("The peace stream's alternation" below, #1211).
- **The music:** its file by the sound id (`0x6761C0`), its id at `+0x68E` and `+0x610`, opened as a stream (`AIL_open_stream`) and started at once at the music's volume times a factor of the id (`0x697820`: a table of 64 pairs of an id and a float at `+0x6B4`, 1 for an id not in it, which `0x69AA80` fills, "The factors" below), played once (`AIL_set_stream_loop_count` 1).
  As a track holds the stream until it ends, a sector entered meanwhile does not switch the music (`0x67A7A0`).

**Seen** (2026-10-23, the driver of #448, the Seraphim's new game, `trace stream` and `0x694FE0`): each of the hero's deaths at the start called `0x694FE0(6505, 1, 0)` and opened `MUSIC_DEATH.mp3` (17.8 s), the first while the `ATMO_WOOD` loop played on the stream; the hero rose at the start some 5 s later and the death's music went on.
After it ended, in the start's building (sector 50,39, whose music is 6560), nothing was opened on the stream for over 7 minutes, neither the loop nor a music; moved to sector 52,39 (music 6550), the game logged `cMSS::playMusic (SOUND_FX_ATMO_WOOD)` at once.
So the stream also carries the ambient loops there, and what restarts the music after a death is the sector's change, not the end of the track (**hypothesis**; `0x697710`'s part in it not read).
Read again 2026-10-27 (#1211): the death's music plays on the once-stream `+0x60C`, while the peace music and the ambient loops share the pair of streams of `cMSS::playMusic` ("The peace stream's alternation" below); the hero's death sets the alternation's timer to 200 s, so that the peace stream turns to the ambient loop as the death's music plays, and the music should come back 180 s later by day.
The 7 minutes without a stream opened are the driver's mute (#1213): under `--mute` a crossfade never ends ("The peace stream's alternation", seen below).

## The region's music

Recovered 2026-10-18.
Each sector names its music: `sectors.keyx +0x2D8` is a sound id, 0 in 1,892 sectors, else one of 24 (docs/02 §5.1): `MUSIC_WOOD01`–`03` (1,406 sectors, the start's `WOOD01`), `MUSIC_DESERT01` (524), `MUSIC_DUNGEON01`–`04` (550), `MUSIC_LAVA01`, `MUSIC_ICE01`, `MUSIC_VILLAGE01`, the regions' `MUSIC_PILZWALD`, `HAUPTSTADT`, `NUKNUK`, `KARIBIK`, `DRYADEN`, `WAYTOHELL`, `HELL`, `MASCARELL`, `DUNGEON_NUKNUK`, and a few loops: `ATMOSPOT_CEMETERY` in the 15 sectors of the start's cemetery (sector 50,40 among them), `ATMOSPOT_ARENA_OUTDOOR`, `ATMO_ICE_NIGHT`.

- **The event.**
  `0x6263B0`, a pass of the world view over its sectors, takes the record that the hero's sector's object points to at `+0x17C` and, when its `+0xEF` is not 0, posts the sound manager's event of type 2 and subtype 0 (`0x67A7A0`, on the manager that `0x6770E0` makes once and gives: its singleton, which takes no event, read 2026-10-27, #1243) with its byte at `+0xD7`, the music `+0xEF` and a byte of the sector's object at `+0x2C`; in sector 59,5 the music is `0x196C` instead (`ATMOSPOT_ARENA_INDOOR`).
  **Hypothesis**: the record holds the sector's keyx record from its `+0x1E9`, as `+0xEF` and `+0xD7` are keyx's `+0x2D8`, the music, and `+0x2C0`, a byte of 56 values, the area, at the same distance.
  The same pass posts subtype 2 with the value of the scripts' variable `Globalchange1` and subtype 1 with that of `RegionChange` (below); the handler keeps them at `+0xA38` and `+0xA3C`, bit sets.
  In a sector without music (`+0xEF` 0) the pass posts none of the three (`0x626915`, read 2026-11-04, #2001, **confirmed** by code and seen in the original): the manager keeps the music, the region and the nature of the last sector of music, and the variables' values as they were there.
- **The handler** (`0x67A7A0`, type 2, subtype 0) keeps the music at `+0x692` (the one before at `+0x694`, when the state at `+0x698` is 3) and the area's region at `+0xA40` (`0x602250`, the table of 69 bytes at `0x95CBFC`).
  It overrides the music: `MUSIC_VILLAGE01` (`0x1996`) and `MUSIC_MASCARELL` (`0x1990`) become `MUSIC_VILLAGE_SIEGE_MILITARY` (`0x1997`) in the regions 8–10 and `0x6F`, and, with bit 1 of `+0xA38`, in the regions 2, 4–10, 12–17, `0x6E` and `0x6F`; a region whose bit is set in `+0xA3C` (bit 11 for the region `0x6E`) takes `MUSIC_VILLAGE_SIEGE_UNDEAD` (`0x1998`).
  Then, in peace (`+0x698` 3) and when nothing else holds the music (`0x679260`), it plays `+0x692` at once (`cMSS::playMusic`, `0x694510`); `0x1968`, `0x196D` and `0x196C` take their own ways (`0x691310`, `0x695400`).
- **When a fight ends** (`0x697710`; read 2026-10-27, #1211, it ends the fight's music, not a track, as the peace stream's tracks loop): with a music at `+0x692`, in the music's phase and not at night (`+0xA34` other than 2) it crossfades to it; with none, to a variant of `PEACE`; otherwise a jingle of group 6 (`JINGLE_FIGHT_OVER`, of the profile `rand() & 1`, whose 0 names none: **hypothesis**, silent half of the time) and a crossfade to the ambient loop (`0x696A90`).

**The regions.**
`0x602250` turns an area (keyx `+0x2C0`) into a region by the table of 69 signed bytes at `0x95CBFC`, constant data: the areas 0–49 become 0, 1, 2, 3, 4, 7, 10, 9, 8, `0x6F`, 6, 5, 0, 25, 26, 24, 24, 24, 24, 0, 15, 12, 13, 0, `0x6E`, 0, 0, 25, 0, 0, 13, 17, 16, 18, 19, 0, 19, 20, 21, 23, 0, 0, 22, 22, 25, 27, 14, 28, 20, 26, and the areas 50–68 the regions 51–69.
The regions 8, 9, 10 and `0x6F` are the areas 8, 7, 6 and 9, of which no sector has `MUSIC_VILLAGE01` or `MUSIC_MASCARELL` (their 97 sectors lie in 19 other areas; every sector of `world.ron`, 2026-10-18): the overrides without the variables change no sector's music.

**The variables.**
The two words are the values of two named variables of the scripts.
The client keeps a copy of those variables, a vector of 36-byte records at `0xAB44D0` (the name, 32 bytes, and the value, a u32 at `+0x20`), which the game server's messages keep, in the client's loop over its message queue (`0x7DC260`): `0xA3` adds a record (`0x807460`), `0xA4` sets the record at an index (`0x8074D0`); `0x460720` puts their values into strings.
`0x6263B0` finds the two by name, the case aside (the scripts write `RegionChange`, `Regionchange` and `Globalchange1`).
In the campaign's trees (`NetScriptCamp`, the heroes' `type_npc_*`; the listings of `opensacred-convert netscript --listing`):

- the start script sets both to 0, so the game starts with no override but the regions';
- quest functions set bits of `RegionChange` (`SetVarBit`), a region's siege each: the quest 50's the bits 7, 8, 13 and 15, the quest 55's 3 and 5, 57's 2 and 4, 58's 1 and 6, 61's 9–12, 16 and 17, 67's 18, 71's 14;
- `GoodToBad`, called by the quest 45, sets bit 1 of `Globalchange1` and changes the creatures of 13 places (the scripts' commands `RegionChange` and `ReplaceSpawn`, of an area, 4–8, 10, 11, 20–24 or 31, docs/re/netscript.md, "`ReplaceSpawn` and `RegionChange`", and pairs of creature or item types: the soldiers of one type become another's); `BadToGood`, called by the quest 72, changes them back, clears the bit and sets `RegionChange` to 0.

The variables `atmos_rg<N>` (above, the atmosphere) are others.
So the sieges' and the world changes' music follows the campaign's quests.
**Hypothesis**: the pass posts the music at each of its runs, so that a quest's siege changes the music of the sector the hero stands in at once.

### The peace stream's alternation

Read 2026-10-27 for #1211 in `Sacred.exe`, code only (**confirmed** by code unless marked otherwise; the original not run).

- **One stream for both.** `cMSS::playMusic` (`0x694510`) plays on a pair of Miles streams, `+0x5D4` (the current one, its id at `+0x68C`) and `+0x5F0` (the one before, `+0x690`), the peace music and the ambient loops (`ATMO_*`) alike, never on the once-stream `+0x60C` of the death and the jingles: the music and the ambient loop never sound together but in a crossfade, and the once-stream sounds over either.
  `+0x698` is the stream's phase: 3 the music, 2 the ambient loop, 0 not started (1 and 4 skip the cycle; **hypothesis**: 1 a pause, set and undone by the event (12, 1, v)).
  The reset `0x676E00` sets `+0xAF28` to 1, the phase to 2 and the timer `+0xB7B8` to 0.
- **`+0xAF28`** is 1 but from the start of a fight's music (`0x695E70` at `0x696036`) to the first crossfade after it (every frame of a crossfade of the peace stream, `0x69C66C`, and the end of a fade-out of both streams, `0x69C490`, set it back) (**hypothesis**: "no fight's music holds the stream").
  With it set, a crossfade back to the music before the one before swaps the two streams, so that the fading track comes back (`0x69C8A6`).
- **The timer.** `+0xB7B8` (a double, seconds) gains each frame's time unless the phase of the day `+0xA34` is 1 (the dusk) or 2 (the night).
  Each frame with `+0xAF28` set, a phase other than 0, no spot loop on its own stream (`+0x6AC` 0; **hypothesis**: the cemetery's and the arenas' of `0x695400`) and a region's music other than `ATMOSPOT_CEMETERY` (6504) and `ATMOSPOT_ARENA_INDOOR` (6508), a timer past 180 s (`0x8961F0`) switches: the music's phase to the ambient loop of the place's nature (`0x696A90`), the ambient phase to the region's music (`playMusic(+0x692)`, or the loop again at a music volume below 0.001, the phase 3 either way), and on success sets the phase and the timer to 0.
  A switch that fails leaves both, so that it is tried again at each frame.
  A sector without music posts no region's event ("The region's music" above), so that the region's music of the last sector of one plays on there in its turns (**seen** 2026-11-04, #2001: the hero put into 53,45 from 50,39 by day, the stream turned to `ATMO_WOOD` and back to `MUSIC_WOOD01` with `+0x692` 6560 and `+0xA36` `0x40`, 50,39's).
  Past 180 s while a crossfade runs, 20 s (`0x896220`) are taken off the timer, and a timer still past 180 s switches at once (`0x69BD71`–`0x69BD9A`; read again 2026-10-27, #1243): a switch due from the timer's own count waits 20 s more, one asked for at 200 s goes through within the crossfade.
  No roll enters the durations.
- **The first phase** is rolled at the first region's event (2, 0) with the phase 0 (`0x6822E5`): `rand() & 1`, odd the ambient loop, even the music; a music volume of 0.001 or less makes it the ambient loop at any phase.
- **A region's change** keeps the timer: in the music's phase it crossfades to the new music unless the once-stream plays; in the ambient phase, and in a crossfade, it only chooses the loop again; with a fight's music (`+0xAF4A`) it only keeps the music and the nature.
- **Requests to switch now** (`0x691310`) set the timer to 200 s: the dusk's and the night's events (3, 2) and (3, 3) ask for the ambient loop, of the night's column of `0x696A90`, so that by dusk and by night the music gives way within a crossfade and the timer stands until the dawn (3, 4), the music coming back 180 s into the dawn or the day; the region's handler asks for it at the cemetery and the outdoor arena.
  So do the death's music forced in the music's phase (`0x694FE0`), the hero's death (`0x6853F7`), and the danger and fight jingles of `0x68BEA0` played in the music's phase (the `music` profile's groups 3, 4, 5 and 7 on the once-stream): the music gives way to the ambient loop as they play.
  After the danger jingle (group 3) in the music's phase, every 10 s (`+0xAF78`) the test of the fight's end (`0x678F80`) is asked, and once out of the fight, in the ambient phase, the timer is set to 200 s: the music comes back.
  A crossfade that fails to open in the music's phase sets 200 s too, unless the track it leaves is `ATMO_WOOD`, `_VULCANO`, `_ICE` or `_DESERT` and still plays (then it keeps it).
- **The dungeons** have no rule of their own: their music alternates with their loop; `0x696A90` takes the nature `DUNGEON` (`0x80`) to `ATMO_DUNGEON` by day and `ATMO_WOOD_NIGHT` by dusk and night, and only a nature outside its table takes the dungeons' musics (6520–6523, 6508) to `ATMO_DUNGEON` or `ATMO_DUNGEON_NIGHT`.
- **A crossfade** (`playMusic` with its second argument 0): the stream before, if any, is stopped, the current one becomes the one before, and the new track opens on the current one at the volume 0, the pan 0.5, looping forever (`AIL_set_stream_loop_count` 0), and set to the place where the track was last left in calm, where the table at `+0x8B4` holds one ("The tracks' places" below); at each frame (`0x69C4BB`–`0x69C974`) the new one rises by its target times the frame's time over 7 s and the old one falls at its own target's rate, both linear, and the crossfade ends when the new one stands at its target and the old one is gone; a frame of 0.1 s or more moves neither.
  The target is the id's factor (`+0x6B4`) times the effects' volume (`+0x78`) for a name that starts with `ATMO`, else the music's volume (`+0x7C`).
  The same id already playing is left alone; the immediate path (a fight's music, a music forced by the scripts) stops the current track at once and starts the new one at its target.
  The levels the crossfade weighs are the streams' own, read back from Miles at each frame (`_AIL_stream_volume_pan` at `0x69C4F4` and `0x69C529`), not values the manager keeps.
- **A fight's music** (`0x695E70`, "The fights' music and jingles" below) cuts in at once at full volume, unless 10 s after the last fight's end (`+0xAF70`), at the indoor arena, at a music volume of 0.001 or less or while the once-stream plays: `MUSIC_FIGHT_NUKNUK` and `_KARIBIK` in their regions, `MUSIC_FIGHT05`–`10` by `rand() % 6` in `MUSIC_DESERT01`, else by the fight's kind and `rand() % 9`; the cycle stands meanwhile while the timer counts on by day.
  Out of the fight (`0x678F80`: no hostile record within 800 and none attacking) a timer past 180 s is set to 120 s, and `0x697710` ends the fight's music (above), the next fight's music held off for 10 s.
- **The tracks' places** (read 2026-11-21 for #3067 in `playMusic`, its lookup `0x678820` and the reset `0x676E00`, and Miles' side in `mss32.dll`; the original not run).
  The manager keeps where the tracks of the pair of streams were left in a table of 32 records of 12 bytes, from `+0x8B4` up to the phase of the day at `+0xA34`: a place in milliseconds (`+0`), the track's length in milliseconds (`+4`) and the track's sound id (`+8`; the id that `playMusic` is given and names the file by, 6560 for `MUSIC_WOOD01`), which is 0 in a free record.
  The key is the track, neither the stream nor the phase: the region's music and the ambient loops, tracks of the same pair of streams, keep places alike, and so do a fight's track and the scripts'.
  `0x678820` gives the first of the 32 records that holds an id.
  - **Kept** by every call of `playMusic` that gets past its refusals (the sound or the music off, an id without a file, the scripts' control, bit 0 of `+0x64` clear) and past the track that already plays, a crossfade and a cut alike, before it stops or opens anything (`0x69498E`–`0x694A3A`): with a current track (`+0x68C` other than 0) and the calm set (`+0xAF24`), it takes the current track's record, else the first free one, has Miles write the current stream's length and place into it (`AIL_stream_ms_position`, the import at `0x8905B8`) and writes the track's id.
    So a place is the track's as its fade-out begins, not as it ends: the 7 s that the track plays on while it falls sound again when it comes back.
    Miles writes nothing for a stream that is not open (`mss32.dll`, `0x211118A3`): the record then takes the id and keeps the place and the length that it held.
    With all 32 records taken by other tracks nothing is kept, and only the reset frees a record: of the tracks of a game, the first 32 left in calm keep places and the others none.
  - **Out of a fight** is the fights' calm ("The fights' music and jingles" below): lost at a strike, back once the hero stands out of the fight.
    A track left without the calm has its record neither written nor cleared: it comes back where it was last left in calm, and at its beginning if it never was.
    A fight's music that cuts in while the calm holds (the weighing of the foes engaged asks for no strike) keeps the place of the track that it cuts; one that cuts in after a strike leaves that track the place of an earlier leaving.
    The update out of the fight sets the calm before it ends the fight's music (`0x68EA15`, then `0x697710`), so that a fight's track takes one of the 32 records as it gives way, with a place that no cut takes.
  - **Taken** by the crossfade alone (`0x694F28`–`0x694F60`), once the new stream is opened, set to the volume 0 and to loop, and started: with a record of the new track whose place is above 0 and below its length, the stream is set to that place (`AIL_set_stream_ms_position`, the import at `0x8905A8`); without one it plays from its beginning.
    Every crossfade takes it: the alternation's two switches (`0x69BDD3`, `0x696A90`), a region's change (`0x68251D`), the ambient loop chosen again, the end of a fight's music (`0x697710`), `MUSIC_WRONGLEVEL` (`0x68D4D3`), the scripts' `PlayMusic` (`0x4ADD38`, a crossfade in every script of the release, "Scripts and notices" below) and the end of the scripts' control (`0x6791C0`).
    A cut (the second argument 1: a fight's music of `0x695E70`, the menus' music) opens its track at its beginning, at its level, looping, and takes no place.
    The tracks loop, so that a place lies within its track; the test leaves out a place of 0 and a record that Miles never wrote (the reset's place 1 and length 0).
  - **Freed** by the reset `0x676E00` alone, all 32 at once (the place 1, the length 0, the id 0): at the manager's construction (`0x6765CF`), in the engine's constructor (`0x60AC5A`; the engine is made for each game by `0x60D6C0` and destroyed by `0x60D740`), at the load of a saved game (`cEngine::load`, `0x61B6F0`: by the sound event (12, 5), and again at `0x61B89C`) and at the menus' start (the sound event (12, 2), `0x6844AA`); a second initializer that calls it, `0x676D00`, has no caller.
    No save keeps a place: the load frees the table and none of its sections is the sound manager's, and a scan of `Sacred.exe` for the table's displacements finds `playMusic`, the lookup and the reset alone.
    The reset leaves the current track's id (`+0x68C`) and the load its stream, so that the next `playMusic` keeps the place of a track that played through it.
  - The spot loops' stream (`0x695400`, `+0x628`) and the once-stream (`0x694FE0`) keep no places.
  - **Hypothesis**: the place is the one heard.
    Miles reckons it from the stream's offset in its file and its rate of bytes (`mss32.dll`, `0x211118A0`), and how far that runs ahead of the sound for an MP3 stream, and how exactly the stream is set back to it, only the running original can tell.

- **Seen** 2026-10-27 with the driver of #448 (the Seraphim's new game at 08:00, the region's music `MUSIC_WOOD01`, 6560, a trace of `0x694510` and probes of the manager at `0x69B770`):
  - With the driver's default volumes of 0, the first phase was the ambient loop (`ATMO_WOOD` at 20 s) and the switch due every 180 s took the ambient loop again, as a music's volume of 0.001 or less does: `ATMO_WOOD` at 20.5, 200.4 and 380.4 s.
  - With `--mute` (the game's volumes 64, every Miles volume set to 0 by the agent), `ATMO_WOOD` at 19 s and no `playMusic` for seven minutes, the hero moved to 54,42 meanwhile; the manager read `+0x698` 2, `+0xAF28` 1, `+0x6AC` 0, `+0x692` 6560, `+0x64` 7 (a crossfade's bit held), the stream B closed and the timer climbing to 180 s and set back to 160: the crossfade, its levels read back as 0, never ended, and the switch waited 20 s again and again (#1213).
  - With the mute reading a stream's volume back as the game asked (#1213), the crossfade's bit cleared within 7 s, and the stream turned `ATMO_WOOD` at 19.9 s, `MUSIC_WOOD01` at 200.0 s and `ATMO_WOOD` at 380.0 s, 180 s each, the hero standing in the chapel of 50,39 by day.

### The fights' music and jingles

Read 2026-11-03 for #1948 in `Sacred.exe`, code only (**confirmed** by code unless marked otherwise).
The sound manager's update weighs the fight about the hero at each tick (`0x68BEA0`, called from `0x69B770` at `0x69BCCA` in the phases 2 and 3), over the first list's records ("The idle noises" above), and plays the jingles of the `music` profile's groups 3 (`JINGLE_DANGER`), 4 (`JINGLE_FIGHT_NORMAL`), 5 (`JINGLE_FIGHT_HARD`) and 7 (`JINGLE_FIGHT_EASY`) or cuts in a fight's music.

- **Its values.** Over the records within 700 of the place's pixels but the hero's: their highest level (`+0xD50`) and their mean level (`+0xD40`); the measure `m` is that mean less the hero's level (0 without such records).
  The foes engaged `n` (`+0xD96`) are the most of the last five updates' counts, counted as for `FOE_ON_THE_RUN` ("Comments", below).
  A record's motions are its shares of the last 16 updates in per cent (`0x679040`): standing (`+0x5A`), walking (`+0x5C`), running (`+0x5E`) and striking (`+0x62`); its flags' bit 0 marks it hostile and alive (**hypothesis**, as for the fight's end).
- **Its timers**, seconds that fall by each frame's time while above 0 (`0x69BC16`): the danger's and the easy fight's jingle `+0xAF58`, the normal fight's `+0xAF60`, the hard fight's `+0xAF68`, and the fight's music held off `+0xAF70`; the quiet `+0xB7C0` counts the time with no foe engaged.
- **The calm** `+0xAF24`: 1 at the reset (`0x676EC4`) and at the end of every update out of the fight (`0x678F80`), which also ends a fight's music that plays (`0x697710`); 0 at the sound event (1, 2), the one event of the type 1 that the handler takes (`0x68224A`).
  The engine posts that event as it takes its own event (`0x20`, 16) of the value 1, a strike's, unless its mark of the strikes holds (`0x613210`: bit `0x40000000` of the engine's `+0x54`, which it then sets; read 2026-11-21 for #3067, **confirmed** by code, where a fade of the screen was supposed before).
  The creatures' events' handler makes the engine's event, with the time 5, for every event 5 that a creature takes, before the strike is resolved (`0x531EE6`–`0x531F2B`; docs/re/fight.md, "A strike's resolution"): a blow or a shot that reaches a target alive and not talking, within 1,500 of its attacker, from an attacker hostile to it (`0x548F60`), whoever the two are in the single player's game, the hero or not.
  The mark falls 5 s after the last such event (the engine's `+0x154`, counted down by its timers `0x60DF00` while the game's time does not stand; they then post the sound events (1, 4) and (1, 3), taken by nothing).
  The hero's fight stance starts those 5 s again every 0.3 s while it holds with a hostile listed: the engine's event (`0x20`, 16) of the value 2 with a second value of 1 sets the stance's mark `0x80000000` and the same timer, and posts the sound event (1, 1), taken by nothing (`0x613290`; docs/re/motions.md, "The fight stance").
  So the calm is lost at a strike that comes with the mark clear, the first of a fight, or one more than 5 s after the last strike and the last of the stance, and is back at the next update that finds the hero out of the fight; a strike under the mark leaves a calm that came back meanwhile.
  What else reads the engine's two marks was not looked for.
- **A jingle** is a variant of its group in the profile 1 (`music`) or 2 (`jingle_extension`, eight more of each), rolled at even odds at each update (`1 + (rand() & 1)`), played once on the once-stream (`0x694FE0(id, 0, 0)`), and none while one plays there (`0x679260`).
  Where the stream is in the music's phase it first sets the alternation's timer to 200 s, the music giving way to the ambient loop.
- **After a quiet minute**: as foes engage after more than 60 s without any, in the ambient phase, without a fight's music, and unless the region's music is `MUSIC_VILLAGE_SIEGE_MILITARY`: one foe plays the easy fight's jingle (its timer 30 s), two or three the normal (45 s), more the hard (60 s); the quiet starts again at each update with foes engaged.
- **Once a second** (`+0xD68`), without a fight's music:
  - Where the highest level is at least the hero's and 4, with foes engaged, each hostile record within 700 of that level: walking or standing above 50, in the ambient phase, its timer out and calm, the danger jingle (45 s); else running above 50 or striking above 30: in the ambient phase and calm, the hard jingle at its timer (45 s); in the music's phase and calm, unless under the military siege, the danger jingle (its timer 5 s) and the watch below; not calm, the record within 500 and the highest level above the hero's and 5, a fight's music of the kind 2 at once, the hold-off cleared.
  - With foes engaged and a music's volume above 0.001: one or two with `|m|` at most 1, in the ambient phase at the danger's timer, the danger jingle where calm, else the easy one (45 s each); one or two with `|m|` above 1, the level's test where `m` is above 10, else nothing.
  - Three to five with `m` at most 2: a fight's music of the kind 0 for an even roll (`rand() & 1`) with four or five, else the normal fight's jingle in the ambient phase at its timer (60 s), or in the music's phase, unless under the military siege, the danger jingle (its timer 4 s) and the watch below.
  - Three to five with `m` above 2 and at most 10: the kind 1 for an odd roll, else as the normal fight's jingle just above; six or seven with `m` at most 10: the kind 1 for an even roll, else in the ambient phase the hard jingle at its timer (60 s), or the kind 2 with the hold-off cleared; more than seven: the kind 2; three to seven with `m` above 10: the level's test.
  - **The level's test**: the hold-off cleared, and where the foes' mean level stands above the hero's by more than the difficulty allows (bronze 10, silver 15, gold 20, platinum 25, niobium 30; `0x182EE44`), `MUSIC_WRONGLEVEL` (6569) by a crossfade (`playMusic(6569, 0, 0)`), which counts as a fight's music where it opens; within, the kind 2.
    With the manager's `+0x8A` set (by the engine's sound event (12, 7) at `0x60EBB9`, its moment not read) the kind 2 at once.
- **The watch** (`+0xAF80`): after a danger jingle in the music's phase, every 10 s (`+0xAF78`) the test of the fight's end, and once out of the fight, in the ambient phase, the alternation's timer to 200 s, so that the music comes back.
- **A fight's music of a kind** (`0x695E70(kind, 0)`): `MUSIC_FIGHT_NUKNUK` in `MUSIC_NUKNUK`'s sectors and `MUSIC_FIGHT_KARIBIK` in `MUSIC_KARIBIK`'s, in `MUSIC_DESERT01`'s one of `MUSIC_FIGHT05` to `10` by `rand() % 6`, else by the kind and the parity of `rand() % 9` (the table at `0x9DF15C`): the kind 0 `MUSIC_FIGHT01` odd and `05` even, 1 `04` and `06`, 2 `02` and `03`.
  It cuts in at once at the music's level (`playMusic(id, 1, 0)`), taking the place of the region's music and the ambient loop, and refuses as "The peace stream's alternation" above tells.

## The volumes

Read 2026-11-08 for #2341 in the code (the original not run); the options window's side is in docs/re/menus.md, "The options window".

- The sound manager (`0x6770E0`) keeps three levels from 0 to 1, the volumes it hands Miles, which Miles raises to the power 5/3 ("From the manager's level to the sound card" below): the effects' `+0x78`, the speech's `+0x74` and the music's `+0x7C` (**confirmed**).
- `initApp` sets them right after the manager starts, from `Settings.cfg`'s `MUSICVOLUME`, `SFXVOLUME` and `VOICEVOLUME` times 1/128 (`0x8906F8`), through `0x677750`, `0x677A60` and `0x677FB0` (`0x817230`, `0x81724A`, `0x817264`), then `0x6780C0(SOUNDQUALITY)` and `0x6902F0(SOUND == 0)` (**confirmed**).
- The options window's draw `0x716E00` calls the same setters with the slider's position over 126, only for a slider that took the press the draw sends it while the left button is held; the window's input calls none, so a slider moved by the wheel or the keys changes what OK writes but not the level heard until it is next pressed, or the next start (**confirmed** by the callers).
- Every setter does nothing while the sound failed, the mute `+0x11` or the block `+0x89` is set, or the application is inactive (`+0x69C`; `0x6934A0`) (**confirmed**).

### The effects' volume (`0x677A60`)

- It needs the samples' permission (`+0x64` bit 1); it shifts every one of the 28 channels' samples playing, but the line by name's (`+0xB7E0`), by the change, `level + (new − old)` held to 0…1, and stores `+0x78` (**confirmed**).
- It sets the playing streams whose name past `SOUND_FX_` starts with `ATMO` (the current and the previous peace streams and the spot loop's `+0x628`) to their factor times the new level (**confirmed**; the previous stream's factor is looked up by the current one's id, a slip).
- `playSFX` (`0x693510`) starts every sample at `+0x78` times its place's volume: `+0x78` in the middle, `(+0x84 + 0.25) × +0x78` placed in the middle (1.0 × `+0x78` at the default listener's 0.75), the place's volume at the factor 1 times `+0x78` at a creature or another object, 0 where the manager holds no record of it (**confirmed**; "A sound's place" above).
- The update re-places every positional channel at its place, by the channel's factor, times `+0x78` (`0x6A0035`); the rain's loop and the idle effects (`0x6772D0`), the water's loops (`0x6906C0`), the ambient loops' start (`0x6945C9`) and their crossfades (`0x69C1B2`–`0x69C9C5`) read it too (**confirmed**).
- Its kind: the interface's sounds, the weapons, the footsteps, the doors and the items, the creatures' voices and idle noises (the heroes' grunts and the critical hit's cry among them), the hero's breath, the spells', the arts' and the objects' sounds and loops, the idle ambience, the rain and the thunder, the water's loops, the ambient and spot loops (`ATMO_*`, `ATMOSPOT_*`) at their factor, the scripts' queued `PlaySound`, and the lines by name whose name holds `_SFX` (**confirmed**).

### The speech's volume (`0x677FB0`)

- It needs the samples' permission, stores `+0x74` and sets the line by name that plays to it (**confirmed**).
- Its one reader is the lines by name (`0x693FE0`), which play in the middle at `+0x74`, each stopping the one before: the hero's comments and battle cries, `ENEMYKILLME`, the hirelings' clicks and remarks, the foes' flight's comment, the dialogues' voice-overs and the scripts' `PlaySound` outside the anim mode (`0x4A9730`), and the choice of the hero's introductions (`0x67E466`); a name holding `_SFX` plays at the speaker at the effects' volume instead and is not the line by name (**confirmed**).

### The music's volume (`0x677750`)

- It needs the streams' permission (`+0x64` bit 0), stores `+0x7C`, and sets the music played once (`+0x60C`) to its factor times the new level; while a crossfade runs it stops there, the crossfade reading `+0x7C` each frame; else it sets the current stream and the spot loop's, unless their names start with `ATMO`, to their factor times the level (**confirmed**).
- At 0.001 or below, unless a crossfade runs (`+0x64` bit 2): the setter turns a stream begun to the place's ambient loop (`0x696A90`, the phase 2 where the loop opens) and calls the fight's end (`0x697710`), which at that level returns at once after its roll, so that a fight's music cut in before goes on unheard, its flag `+0xAF4A` held until an end at a level above it (**confirmed**, read again 2026-11-09 for #2348).
- At that level the music played once (`0x694FE0` at `0x69520D`) and the jingles play nothing, a fight's music is refused (`0x695E70` at `0x695EDB`), the fight's end does nothing (`0x697736`), and the weighing leaves the foes engaged alone (`0x68D108`, every branch of "Once a second" but the strongest foes'); the first phase and every region's event, but under a fight's music, take the ambient loop with no roll (`0x6822CE`, the phase 2 at any phase); and the ambient phase's switch takes the loop again, which plays on, the phase turning to 3 all the same (`0x69BDBE`), so that the stream keeps to the loop (**confirmed**).
- Its kind: the regions' and the fights' music, `MUSIC_WRONGLEVEL`, the scripts' `PlayMusic` of a name not `ATMO`, the pub's and the undead siege's music as loops, the music played once (`MUSIC_DEATH`, the jingles, the fanfares, `PlayJingle`) and the menus' `MENU_ADDON` (**confirmed**).

### The factors

- `0x69AA80` fills a table of an id and a factor at `+0x6B4` once, 1 for an id it does not hold (**confirmed**): the ambient loops 1 but the desert's 0.9 and 0.85 by night, the outdoor arena's spot 0.7 and the cemetery's 0.6; `MUSIC_WOOD01` 0.85, `MUSIC_WOOD03`, `MUSIC_VILLAGE01` and `MUSIC_DESERT01` 0.7, `MUSIC_PILZWALD`, `MUSIC_HAUPTSTADT` and `MUSIC_DRYADEN` 0.8, `MUSIC_NUKNUK`, `MUSIC_WAYTOHELL` and `MUSIC_HELL` 0.6, the Caribbean's and the dungeons' of Nuknuk and the Caribbean and `MUSIC_PUB` 0.5, `MUSIC_PIRATENPUB` 0.35; the fights' music 0.65 to 0.8, the giant spider's 0.5, `MUSIC_WRONGLEVEL` 0.8; `JINGLE_DANGER01` 0.75 and `JINGLE_FIGHT_OVER01`–`16` 0.7.
- At the defaults (64, 0.5) the manager hands Miles half the volume of the highest for the effects and the speech, and half their factor for the music and the ambient loops (**confirmed**); Miles plays a volume of 0.5 in the middle at 0.256 of a sample's amplitude, −11.84 dB ("From the manager's level to the sound card" below).

### The switch (`SOUND`)

- The options' tick calls `0x6902F0(not on)`, `0x678180(on)` and `0x6781A0(on)`; the last two set the streams' and the samples' permissions (`+0x64` bits 0 and 1), with both clear the update skipping its whole body (**confirmed**).
- Off (`0x6902F0(1)`): the mute `+0x11`, which every play function refuses, every sample stopped and every stream paused; on: the mute cleared and the paused streams resumed where they stood, the stopped samples lost (**confirmed**).
- The start gives the mute alone (`SOUND : 0`), a stream that never opened not starting as the tick turns the sound on (**hypothesis** for the menus' music).
- The sliders change no level while the sound is off, and turning it on keeps the levels it had (**confirmed**).
- The movies' audio goes to DirectShow's own renderer (`0x6A0D80`, `AMMSF_ADDDEFAULTRENDERER`), at no volume of these and not silenced by the switch (**confirmed** the calls; **hypothesis** that it is heard so).

### The quality (`SOUNDQUALITY`)

Read 2026-11-21 for #3068 in the code (the original not run).

- `0x6780C0(quality)` keeps the quality in the manager's word `+0x82` and turns the 3D sound on for 2 alone (`0x6928B0(1)`, else `0x6928B0(0)`) (**confirmed**).
- Ten places of the manager's code test `+0x82` and do nothing at the quality 0, the options' low (**confirmed** the tests, each read at its place alone):
  - The creatures' voices, with the hero's comments in the fight and its critical hit's cry (`0x6852B0`, at `0x6852E2`).
  - The idle noises of both lists (the update, at `0x69CB23`).
  - The footsteps (`0x68EB90`, at `0x68EBBF`).
  - The objects' opening and closing (`0x695800`, at `0x695865`).
  - The fires' loops (`0x690420`, at `0x690451`).
  - The water's loops and their count (`0x6906C0` at `0x6906E4`, `0x690690`).
  - The quake's rumble (`0x697220`, at `0x697264`).
  - The hero's breath and its comment on the foes' flight (`0x68BEA0`, at `0x68D571`).
  - `REJECTNQ` (`0x696060`, at `0x6960A4`).
- No other test of the word is found in the manager's code (a scan for its displacement from `0x676000` to `0x6A1000`), so that the weapons', the spells', the arts', the items' and the interface's sounds, the lines by name of the world and the music play at every quality (**hypothesis**: a test outside that code would not show).

### From the manager's level to the sound card

Read 2026-12-01 in `Sacred.exe` and in `mss32.dll` (Miles Sound System 6.6g by its version resource), and **seen** the same day in the original under its driver (`--mute`, the Seraphim's new game at the zoom 1, a second Frida session on mss32.dll's volume calls, its mixer's levels and its mixed output; the levels set through the manager's own setters).

- **The API.** Every sample, line by name and stream plays through Miles: `Sacred.exe` imports no function of DirectSound, waveOut or another sound library, nor Miles' master volume (`AIL_set_digital_master_volume_level`) (**confirmed** by the imports).
  The manager opens Miles' digital driver at its rate, bits and channels (`+0x68`, `+0x6C`, `+0x70`) through `AIL_open_digital_driver` after `AIL_set_preference(15, 0)`, Miles' DirectSound output rather than waveOut (`0x692290`, the calls at `0x6922D6` and `0x6922EA`) (**confirmed** by code).
  Where that fails it tries `AIL_waveOutOpen` (`0x692368`): a driver of it whose name holds `Emulated` it closes and opens again over waveOut (`0x6923B0`–`0x6923FF`), and an open that fails it tries again over waveOut, then at half the rate while that stays at 11,025 Hz or above (`0x692401`–`0x69244A`) (**confirmed** by code, not seen).
  The driver seen was `DirectSound - MSS Mixer` at 44,100 Hz, 16-bit stereo (`AIL_digital_configuration`; the manager's fields 44,100, 16 and 2), the master volume, the dry and the wet levels 1 (**seen**).
  Miles mixes every voice in software itself and hands DirectSound the mix: the DirectSound buffer it names (`AIL_get_DirectSound_info`) is the primary one, 44,100 Hz 16-bit stereo, without a volume control (its capabilities 0x19, `GetVolume` refused), and no `SetVolume`, `SetPan` or `SetFrequency` of a DirectSound buffer was called in 8 s of play (**seen**; **hypothesis** that the secondary buffers share the primary's methods, through which the calls were hooked), nor is a call of them found in `mss32.dll`'s code (**confirmed** by a scan).
- **The game's side.** A level reaches Miles as `AIL_set_sample_volume_pan(sample, v, pan)` or `AIL_set_stream_volume_pan(stream, v, pan)`, `v` from 0 to 1, the game holding it there, and the pan from 0, left, to 1, right (**confirmed** by code, **seen** at each call below).
  The line by name starts its sample through `playSFX` at the volume 0 (`0x693EFF`) and sets it in the same call to the speech's `+0x74`, held to 0…1, at the pan 0.5 (`0x694437`; a name holding `_SFX` to the effects' `+0x78` at `0x694497`).
  `playSFX` sets a sample to its place's volume times `+0x78` (`0x693E40`), and the update sets it so again at each tick (`0x6A009E`) ("A sound's place" above); a stream gets its factor times the music's or the effects' level ("The factors" above).
- **Miles' law** (`AIL_set_sample_volume_pan` at `0x211150D0`, its body `0x2112AD60`; **confirmed** by code): Miles keeps `v` and the pan, and makes the levels of the two channels `left = v^(5/3) · (1 − pan)^0.3` and `right = v^(5/3) · pan^0.3`.
  At the pan 0.5 exactly it makes both `v^(5/3) · 0.8122522`, which is 0.5^0.3; the constants are 1.6666666 (`0x2114C020`), 0.3 (`0x2114C010`) and 0.8122522 (`0x2114C018`), the powers taken by the C library's `pow`.
  `AIL_set_stream_volume_pan` (`0x2111AFA0`) passes its stream's sample to the same function, so that the streams follow the same law.
  A sample is made at the volume 1 and the pan 0.5 (`0x2112AB20`), so at 0.8122 on each channel until the game sets it.
- **The mixer** (`0x2112C1A0`, the levels at `0x2112C218`–`0x2112C29B`; **confirmed** by code): each channel's level is multiplied by the driver's master volume (`+8`) and the dry levels of the driver (`+0x118`) and of the sample (`+0x78`), each 1 as Miles opens a driver or a sample (`0x2112F357`–`0x2112F360`, `0x2112AB8D`) and never changed by the game, then by 2,048, rounded to an integer and held at 2,048.
  `MIXER_copy` (`0x211401FF`) shifts the 32-bit sum of the voices right by 11 and saturates it to 16 bits: a voice at the level 2,048 plays its sample unchanged, no level plays above it, and the sum of the voices clips at full scale.
- **In decibels**, a voice in the middle plays its sample at `20·log10(v^(5/3) · 0.8122) = (100/3)·log10(v) − 1.81` dB a channel: −1.81 dB at the volume 1, −11.84 dB at 0.5, each halving of the volume 10 dB down rather than 6 (**confirmed**).
  A sound wholly to one side plays at `v^(5/3)` on that channel and nothing on the other, 1.81 dB above the middle's.
- **Seen**, the mixer's integer levels of a channel (of 2,048) against the law's, each to the integer, with the music and the other kind at 0:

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
- **The highest levels.** The options' highest, 125, is 125/128 at the start and 125/126 once a slider is moved ("The volumes" above): a line by name then plays at −2.15 dB or −1.92 dB, a sound at the hero at the zoom 1 at −6.31 dB or −6.09 dB (0.75 of the effects' level), the curve above with `v` 1 at −1.81 dB (**confirmed** by the law; the 125/128 **seen**).
- **The rates.** `playSFX` sets a sample's rate to its own times its rate's factor plus 0.5 (`0x693E7F`, and `0x693F3E` on the path of the samples started at the volume 0), the line by name passing the factor 0.5, its sample's own rate, and Miles' mixer resamples each voice to the driver's 44,100 Hz itself: its step is the rate times 65,536 over the driver's rate (`0x2112C2A8`–`0x2112C2C3`), taken as 1 within 131/65,536 of it (0.2 %, `0x21156660`), else resampled with Miles' filter, which is on (`0x211566DC` 1) (**confirmed** by code, the two values **seen**).
  DirectSound resamples no voice of its own: it takes Miles' mix at 44,100 Hz (**seen**).

## The sources: what plays

Read 2026-10-27 for #1093 in Ghidra and with capstone; **confirmed** by code unless marked otherwise, none of it heard in the original.
Sound names are the client's table (`0x964870`, `sound.ron`); the profiles are `sndProfiles.pak`'s slots.

### The play functions and their callers

| Function | What it does | Call sites |
|---|---|---|
| `0x693510` `playSFX` | plays a sound id: (id, a flag that takes the first channel where none is free, the rate's factor, the pan of a sound not placed, the flag of a placed sound, the object's id or −1 for the middle, the place's factor, the flag of a loop, a ninth never read); the rate is the sample's times (factor + 0.5); "A sound's place" above | 217 in 81 functions |
| `0x6934E0` | the same of its first seven arguments, looped, until `0x697410` stops its channel | 40 |
| `0x4261D0` | a profile's group: one of its 8 slots by `rand() & 7` | 83 in 8 functions |
| `0x425EC0` | an item type's profile (`items.pak +0x24`), else, once, a random weapon of the type's `Weapon.pak` kind (`+0x85`): the group's slot by `rand() & 7` | 9 |
| `0x693FE0` | a line by its name (the hero's MP3 lines), one at a time (`+0xB7E0`, the speaker `+0xB7E2`) | 507 in 7 functions |
| `0x694510`, `0x694FE0` | `cMSS::playMusic`; a music once (docs/re/sound.md) | — |
| `0x67A7A0` | the sound manager's events: (type, sub-command, values…) | 154 posts |

The events of `0x67A7A0` that play: 2 the region's music; 5 sub 1 an art's own cry and battle cry, 5 sub 2 the swing; 7 the runes' reading; 8 and 9 the hero's comments and the interface's and the items' sounds (below); 12 sub 2 the menus' music; 13 the statics of a profile; 14 sub 2 the interface's windows.
The event 9 takes sub-commands up to `0x15` by one switch (`0x15` sets `+0x84`, the volume at the listener, from 50 to 200, by `cWorldView_setZoom` and `addZoom`: the zoom in hundredths, below), and `0x25` to `0x100` by the byte table `0x684B58` and the jump table `0x684AF8`: only `0x25`, `0x26`, `0x30`, `0x35`, `0x3F`, `0x40`, `0x42`, `0x44`, `0x46`, `0x47`, `0x49`, `0x5C`, `0x5D`, `0x80`, `0x81`, `0x83`, `0x84`, `0x85`, `0xCA`, `0xCB`, `0xCC` and `0x100` have a case; `0x11`, `0x13`, `0x14`, `0x16`, `0x17`, `0x20`–`0x24`, `0x43`, `0x82`, `0xC0`, `0xC8` and `0xC9` are posted by the client and play nothing.

#### The profiles' groups against their callers

- **Weapons** (500–516): `MISS` (0) is picked only for the animals' parade (below), `HIT` (1), `PARADE` (2), `SHOOT` (3) and `WOOSH` (5) by the fight; `DROP` (4) is empty in all 17 profiles, so an item's landing has no sound.
- **Objects** (602–611): only `OPEN` (1) and `CLOSE` (3) hold samples, picked by `0x695800`; `USE` (0) is the potion's alone (600: `DRINK_POTION02`, `LEVELUP01`, `DRINK_POTION01`, `UI_INV_PUTFAILED01`), picked by no call found (**hypothesis**: unused, the potions and the level-up play their ids directly); `KNOCK` (2) is empty everywhere.
- **Generic** (`SOUND00`–`07`): **hypothesis** the names of the groups of the slots 10, 100 and 101; 100 `death` (`CHAR_SPLASH`, `THUNDER02`–`05`) is picked by no call, 101 `rain` by the rain's loop (`0x41A4F0`), 10 `atmospot_waterfall` by `0x425EC0` for the event 13 (a music's id, silent, docs/re/sound.md).
- **Footsteps** (102–114): the hero's (102, 103) and the other creatures' (104–114, below), by the step `0x68EB90`.
- **Music** (1, 2): `PEACE` (`0x697730`) and the fights' jingles (`0x68BEA0`); `jingle_extension` (2) is the fights' jingles' second profile, rolled against the first at even odds (`0x68BEA0`, "The fights' music and jingles").
- **Creatures and heroes** (1000–2146): the voices' lines and idle noises (`0x6852B0`, `0x69B770`), the Vampiress's 1012 `realvamp` in her night form.

### The sources

| Source | Code | Sound, profile and group | When |
|---|---|---|---|
| Voices, idle noises, swings, hits, parades, shots | `0x6852B0`, `0x69B770`, `0x67A7A0` (5, 2), `0x5320B2` | creatures' profiles, weapons' 1, 2, 3, 5 | docs/re/sound.md |
| Heroes' `HITENEMY`, `BATTLECRY`, `ENEMYKILLME`, `MUSIC_DEATH` | `0x6852B0`, `0x67A7A0` (5, 1) | by name | docs/re/sound.md |
| Footsteps of the hero, rain, thunder, quake, menus, dialogues' voice-overs, introductions | `0x68EB90`, `0x41A4F0`, `0x419A70`, `0x697220`, `0x69B770`, `0x4A9730` | 102/103, 101, 200–204, 209, 7015–7018, `IDLEFX_*`, by name | as read before |
| Weapon's `MISS` on an animal | `0x532731`–`0x5329D0` | the striker's weapon's 0 | a strike that does no damage to an animal, of 78 weapon types by their names |
| The hero's critical-hit cry | `0x6852B0`, `0x686F4F`–`0x686FC9` | 16301 or 16302 | the hero takes `CRITICALHIT` |
| Doors open and close | `0x44BCD0` → `0x695800` | 602–608, groups 1 and 3, by the type | a door turns |
| A locked trigger rattles | `0x415F00` | 331 or 332 | the hero without the trigger's key: never, as no trigger has a key |
| Chests, shrines, vases, graves, book stands | `0x695800` from `0x44BCD0` (a container's opening, docs/re/containers.md), `0x48AE90` (`SetObjState`) and `0x4968A0` (`SetTriggerState`) | 605, 609, 610, 611, 324/325 | an object opened or closed |
| Pick-up of an item, of gold | `0x558080` → (9, `0x80`), `0x57FD80` → (9, `0x83`) | 7103, 7100 | an item into the pack or onto the cursor; every change of the hero's gold through its handler |
| An item taken straight into a slot, a quest's item | `0x558080` → (9, 5), (9, `0x81`) | `UI_INV_PUT*` by kind, 7117 | as said |
| No room in the pack | `0x558080` → (8, 3) | `CANTCARRYMORE` lines | the pack full |
| A rune dropped by a kill | `0x559BF0` at `0x55A4BD` | 7028 | the drop rolls a rune |
| Level-up | `0x57E160` → (9, `0x10`) | 7002 | the hero's level rises |
| Spells' cast | `0x51E110` | 2000–2125 by the spell | the cast starts |
| Spells' act | `0x522480` | 2011–2117 by the spell | the spell acts |
| Spells' and arts' objects | `0x76A440`–`0x7C3AC0` | casts, flights, impacts, loops | the object's life |
| Arts' own cries | `0x67A7A0` (5, 1) | 2098–2104 by the art | an art's start, the battle cry then sure, rolled or none by the art |
| Arts' executors | `0x506770`, `0x50E6C0`, `0x514790`, `0x5192E0` | 2076–2122 by the art | an art's run (where in it not read); of the Daemon's, 1103 alone |
| The Vampiress's night battle cries | `0x67A7A0` (5, 1), flag `+0xAF48` by (9, `0x49`) | `BATTLECRY_nn_REALVAMP` | a battle cry in her night form |
| Other creatures' footsteps | `0x68EB90` | 103–114, 1194–1199 | a creature's step near the hero |
| The medium spider's shot (`GIANTSPIDER_FOOTSTEPS01` to `04`) | `0x4E0300`, `0x4D3CD0` | 1242, 1243, 1248, 1249 | its shot of 801, in its melee |
| In-game idle ambience | `0x69B770` (`0x69FBC0`–`0x69FF5F`) | `IDLEFX_*` | every 0.5 s, by the region's music and the day |
| Water ambience | `0x6906C0`, the count from `0x690690` | 216, 217, 218 loops | water cells drawn |
| Waterfalls | `0x69B770` (`0x69F88C`–`0x69F90D`) | 208 loop | six `WAFA_*` statics within 1,150 |
| Fires, element stones, stargates | `0x690420`, `0x69B770` (`0x69F9EF`–`0x69FAB0`) | 210, 213, 214, 215, 2087 loops | such an object within 300 or 1,150 |
| Crows and bats over the camera | `0x41F1B0` | 126; 103 or 104 | their flight |
| The hero's horse | `0x68EB90`, (9, `0x25`), (9, `0x26`) | 105; 7012–7014; `NOTMYHORSE` | riding, the whistle, another's horse |
| Hero's comments in the fight | `0x6852B0`, `0x68BEA0` | `KILLENEMY`, `BOSSMOB`, `ENDMOB`, `ENEMYHITME`, `ENEMYTOOSTRONG`, `ENEMYTOOWEAK`, `ENEMYTYPE`, `BREATHING`, `FOE_ON_THE_RUN`, `ENEMYFLEES` | below; `ENDMOB` never plays |
| Hero's comments in the world | (9, `0x30`, `0x35`, `0x3F`, `0x40`, `0xCC`, `0x100`), `0x696060` | `REGIONTOOSTRONG`/`WEAK`, `REGIONPACIFIED`, `APPROACHQLOC`, `GETNQ`, `COMEINTOTOWN`/`VILLAGE`, `CANCELMYIDLE`, `REJECTNQ` | below |
| Hero's comments on items and damage | (8, 1–4), (9, 4, 6, 7, 8, `0xCA`, `0xCB`) | `CM_*`, `NOTMYITEM`, `NOTMYITEMLVL`, `NOARMOR*`, `NOWEAPON*` | below; no code posts the `CM_*` lines |
| Companions' click lines, equipment remarks | (9, `0x5C`), (8, `0x10`) | `*_HIRELING_ONCLICK*`, `SFX_CLICKMYSH*`, `*_EQUIPINVALID*`, `SFX_GIVE*` | a click on a companion; its equipment; no code names a `*_EQUIPINVALID*` line |
| Interface windows | (14, 2) | 7000, 7104, 7106, 7108–7112 | a window or a page shows, a bar's button is pressed |
| Inventory | (9, 1, 2, 3, 5), `0x5D8000`, `0x5CAA60` | `UI_INV_*`, 7001/7003/7008, 7006 | an item put, refused, used; a potion drunk |
| Runes read | `0x5CD100` → (7, 2) | 7010 (7009, 7011 by 7/3, 7/1) | an art learned |
| Compass pointer, quest book | (9, `0x46`), (9, `0x81`) | 7027, 7117 | the pointer; a quest's item picked up (`cCreature::pickupItem`, below) |
| Quest's fanfare | `0x46CBE0` → (9, `0x42`) | 6541 or 6542 (music once) | `ExitQuest` of a side quest |
| Scripts' music | `PlayMusic` (127, `0x4ADAA0`), `PlayJingle` (128, `0x4ADD60`), `SetScriptSoundControle` (129, `0x6791C0`) | a music by name | as the script runs |
| `InfoPlayer`'s sounds | `0x4AE350` | mode 3: 7000 | a notice |
| Death extras | `0x53ECA0`, `0x4E8DA0`, `0x5334DD`, `0x536362` | 7029, 3000, the killer's weapon's 7 | below; the killer's weapon's group 7 is empty in every profile |
| Boss and odd sounds | `0x5A3840`, `0x7BCBC0`, `0x797179`, `0x77BD60`, `0x5BB010`, `0x4E3DB9`, `0x77AE90`, `0x79F160` | 11426/11427, 16303, 2050, 710/711, 708, 2070, 11122, 206 | below |
| Music's alternation with the ambience | `0x69B770` (head), `+0xB7B8` | `PEACE` and the `ATMO_*` loop | every 180 s by day |
| The listener's volume by the zoom | (9, `0x15`) from `cWorldView_setZoom` | every placed sound | the zoom changes |

### The sources' facts

#### The fight

- **The animals' parade** (`0x532731`): a strike that did no damage plays, for most targets, the striker's weapon's `PARADE` (`0x425EC0(type, 2)`) or the fist's (`0x4261D0(502, 2)`).
  For the target types 512, 536, 543, 545, 567–570, 573–582, 584–588 and 591 (as compared at `0x53274E`–`0x532850`) it searches the striker's weapon's type name (`0x43CED0`) from its 13th character, past `TYPE_WEAPON_`, for the strings at `0x956024`–`0x956038` (`SWORD`, `MACE` and `AXE` read in the code, `DAGGER` among them) and, with one found, plays the weapon's `MISS` (`0x425EC0(type, 0)`) at the target, else nothing.
- **The hero's critical-hit cry**: when the hero is the speaker of group 3 (`CRITICALHIT`), `0x6852B0` plays 16301 or 16302 at even odds at the hero, at the voice's rate factor, before the line's own test, and stops the hero's playing MP3 line (`0x693FB0`); its rate factor is 0.45 + (`rand() % 10`)/90, the voice's (`0x686F75`).
- **The killer's weapon at a death** (`0x5334DD`, `0x536362`): `0x425EC0(the event's weapon type, 7)`, which every weapon profile leaves empty: silent (**hypothesis** for the argument).
- **Death by fire** (`0x53ECA0`, the death's action, the action 6 of the AI's switch at `0x539918` in `0x5375C0`): an effect `0x50` at the creature and `DIEFLAMES` (7029) at it, at a rate factor of 0.5 (three sites).
  The action's sub-mode (`+0x152`) set, the creature standing (`+0x241`, `+0x214` 0), its type (`+0x10`, 32 to 143) chooses the case by the byte table `0x542A30` (the cases at `0x542A14`, read 2026-10-27): the fire ghoul, 73 (`feuerghul.grn`), makes the FX object 856 at itself, the effect and the sound, unless its flags word (`+0x1F4`) has bit `0x2000`; the magic skeletons 48, 80 and 81 and the undead goblins 142 and 143 each have a case of their own that plays it where their most health (`+0x4D4`) is 0, as they burn away at their last death rather than rise (docs/re/fight.md, "The undead that rise again", #1199).
  So it is not a death by fire's damage but these types' end.
- **`CHAR_SPLASH`** (3000) plays in `0x4E8DA0` (called from `addExperience`, the gold's handler, the deaths, the arrows and the save's load), a creature's burst, with an effect `0x27` at the creature and the event (6, 7); docs/re/fight.md, "The other deaths of class 5", reads the burst.

#### The listener and the zoom

- (9, `0x15`, z) from `cWorldView_setZoom` (`0x6281AE`), `cWorldView_addZoom` (`0x628393`) and `0x6288F0` (`0x628BB9`) sets the volume at the listener `+0x84` from z held to 50…200: 1.0 − (z − 50)·0.005 below 100, 0.75 at 100, 0.75 − (z − 100)·0.0025 above (`0x67C105`); z is the zoom in hundredths, `cWorldView_setZoom` sending its `+0xB60`, held to its bounds, times 100 truncated (**confirmed** 2026-10-27 at `0x62817B`): 1.0 at the zoom 0.5, 0.5 at 2.
  As the hearing distance is `+0xB790`·(1.5 − `+0x84`) and the curve's points follow `+0x84` (docs/re/sound.md, "A sound's place"), the zoom changes how loud and how far every placed sound is heard: zoomed in a sound at the listener is louder and heard less far, zoomed out quieter and heard further.

#### The objects

- **`0x695800(type, object, group)`** plays only the groups 1 and 3, at the object (its id), at a rate factor of 0.45 + (`rand() % 10`)/90, the volume 1.
  By the type: 5200–5213 and 5220 (`0x1450`–`0x145D`, `0x1464`) the chest 605; 5214, 5215 the shrine 609; 5218 the vase 610; 5222 the book stand 611; 5216, 5217, 5219 and 5223–5226 `GRAVE_OPEN01` or `02` (324, 325) at even odds whatever the group; 5674 (`0x162A`) the grid 603; 5673 and 5749 the barn 604; 5700–5709, 5740 and 5741 the fence 606; 5720–5729 the iron door 607; 5743 and 5745 the wooden fence 608; 5650–5672, 5675–5699, 5710–5719, 5730–5739, 5742, 5744, 5746–5748 and 5750–5758 the wooden door 602; any other type whose name holds `TYPE_OBJECT_DOOR` the wooden door, the rest nothing.
  (The comparisons before the switch at `0x6958E4` and the switch at `0x695B00` as read; the bounds are worth a test against `items.ron`.)
- **The doors** (`0x44BCD0`): the open plays group 1 before the clip `0xAA`, the close group 3 before `0xAB`, at the door.
  Every door of the category 10 has a profile but the secret door 5221 (`TYPE_OBJECT_S_DOOR`): the 118 others' names in the types' table (`0x8EC328`, read by `0x43CED0`) hold `TYPE_OBJECT_DOOR`, so the addon's dwarves' doors 5759–5766 (`TYPE_OBJECT_DOOR2_*`) and the second desert gate 5783 sound as wooden doors (counted 2026-10-27 against `items.ron`).
- **A locked trigger** (`0x415F00`, `cTrigger::setState`): a trigger of the flags `0x44` with a key (`+0xC`) that the hero lacks (`0x5DF1D0`) plays `DOOR_CLOSED01` or `02` at even odds in the middle, if its flag 4 is set.
  It never sounds (read 2026-11-04 for #2004, **confirmed** by code): no trigger ever has a key, as docs/re/containers.md, "The triggers' keys", tells.
- `0x695800`'s other callers open the chests and the like: the objects' receive `0x44BCD0` as a click opens a container (docs/re/containers.md), `SetObjState` (`0x48AE90`, `0x48B278`) and `SetTriggerState` (49, `0x4968A0`, the walker's case `0x476138`).

#### Items, gold and levels

- **The gold's handler** (`0x57FD80`, read 2026-11-02, #1792): past its integrity test it adds the amount, a loss held at the gold held and a gain held below `0x7FFFFFFF`, and posts (9, `0x83`) for the local hero's stats while the global `0xAACF94` is 0, whatever the amount; so every change of the hero's gold through it sounds 7100: the pick-up of gold, a purchase and a sale at a merchant (**seen** at the merchant of 50,40, one 7100 each, the purchase window's showing and the item's moves silent), the smith's work, the combat master's combo, the toll as the hero rises (called only for a toll above 0, `0x53E52C`), the sales by Shift and by set 53, the gold dropped from the statistics window and the scripts' `AddGold`.
- **`cCreature::pickupItem`** (`0x558080`, docs/re/items.md "Picking up") posts: a quest's item (9, `0x81`): `UI_QUESTBOOK_WRITING` (7117); gold: through `0x57FD80`, which posts (9, `0x83`): `GOLD01` (7100) at a rate factor of 0.3 + 0.4 `rand()`/32767; an item worn at once (9, 5, its category `0x426220`, `items.pak +0x2E`); onto the cursor or into the pack (9, `0x80`): `PICKUP01` (7103) at 0.4 + 0.2 `rand()`/32767, as 7117; no room (8, 3): the hero's `CANTCARRYMORE` line, more than 2 s since the last; the category 14 (9, `0x82`): nothing.
  All play in the middle (the creature −1), the volume 1.
- **(9, 5) and (9, 1)**, an item by its category: 6, 18, 19, 21, 23, 24 `UI_INV_PUTCLOTHES01` (7116); 8 `UI_INV_PUTRING01` (7007); 9 `UI_INV_POTION01` (7019); 13 `UI_INV_PUTSHIELD01` (7115); 14 `UI_INV_PUTKEYS01` (7114); 16 `UI_QUESTBOOK_TURN02` (7107); 17 `UI_INV_PUTHELMET01` (7113); 20, 28 `UI_INV_PUTAMULET01` (7020); the rest `UI_INV_PUTMETAL01` (7005) at 0.45 + 0.1 `rand()`/32767, the others at 0.4 to 0.6; (9, 2) `UI_INV_PUTFAILED01` (7004), posted by the backpack's grid at a left press with an art or a combo on the cursor (`0x6C092B`, the press doing nothing else) and by the players' trade's grid (`0x6EA79C`); (9, 3) 7005.
- **A rune's drop** (`0x559BF0`, the drop's call, docs/re/items.md): when the roll makes a rune of the 123 at `0x9565A0` and the dying creature is not 516, 592 or 593, `DROPRUNE` (7028) plays at the dying creature, rate factor 0.5.
- **The level-up** (`addExperience`, `0x57E160`, at `0x57EE84`): (9, `0x10`): `LEVELUP01` (7002) in the middle, 0.5.
- **A potion** (`0x5CAA60`, a `cItem` virtual): `DRINK_POTION01`, `02` or `03` (7003, 7001, 7008) by `rand() % 3` in the middle, then `0x5D8000`, the item used up, `UI_INV_USEITEM01` (7006).
- **A rune read** (`cItemUpgrade`, `0x5CD100`, at `0x5CD47F`): (7, 2) `UPGRADE_MOVE01` (7010), with the log's `cItemUpgrade::receive_event() creature %s can't learn %s`, the rune kept.
  It plays only where the reader may use the rune (`0x54ABE0`) but neither the weapon arts' record of its art holds the reader's class (`+0x70`, `0x4D1B20`) nor the spells' (`+0x8C`, `0x4D24C0`), each by the reader's type, or neither table holds the art.
  A rune taught plays none of its own; (7, 1) `UPGRADE_SPELL01` (7011) and (7, 3) `UPGRADE_FAILED01` (7009) are posted by no constant call found.

#### Spells and arts

The cast (`0x51E110`) switches on the spell (1–72) by the jump table `0x521C34`; the sound in each case's code, in the middle of the caster (its id), rate factor 0.5:

| Spells | Sound |
|---|---|
| 1 | `MAGE_TELEPORT` 2023 |
| 2 | `MAGE_STEINHAUT` 2013 |
| 4 | `MAGE_SUPERFLUID` 2012 |
| 5 | `MAGE_FEUERBALL_CAST` 2000 |
| 7 | `SPELL_HEALING` 2086 (at the target) |
| 11 | `MAGE_FIRECIRCLE_CAST` 2018 |
| 13 | `SERA_HIMMELSFEUER_CAST` 2034 |
| 15 | `SERA_HEILIGES_LICHT_CAST` 2030 |
| 17 to 22 | 2035, 2038, 2033, 2037, 2032, 2039 (`SERA_KLINGENWALL_CAST`, `LICHTGRIFF`, `BEKEHRUNG`, `LICHT`, `CRUSADERS_STRENGTH`, `LICHTSCHILD_CAST`) |
| 23 to 26 | 2005, 2003, 2014, 2007 (`MAGE_HELLFIRE_CAST`, `FIRESKIN_CAST`, `VERSTEINERUNG`, `METEORSCHLAG`) |
| 29, 30, 31, 33 | 2015, 2021, 2051, 2043 |
| 36, 37, 40 | `HELF_CAST` 2059 (36 also `HELF_VERWANDLUNG_CAST` 2063 at its ring's objects 0 and 8, docs/re/effects.md, "The Wood Elf's sights") |
| 41 | `HELF_CAST_LANG` 2065 |
| 60, 61, 66 | 2118, 2125, 2121 |
| 62 to 65, 67 | `DEMON_CAST` 2122 |
| the others | none in the case |

The act (`0x522480`, the jump table `0x52947C` by the spell less 1): 8 and 13 `SERA_HIMMELSFEUER` 2041; 16 `SPELL_BANNKREIS` 2029; 33 `MAGE_BLITZSCHLAG` 2011; 34 `MAGE_ICEBULLETS` 2026; 35 `SPELL_FROSTRING` 2052; 39, 40 `HELF_PFLANZENKONTROLLE` 2061; 42 `HELF_GENESUNG` 2060; 50 `VAMP_SPRUNG_HIT` 2084; 55 `DWARF_GIER` 2106; 57 `DWARF_EINGRABEN` 2112; 58 `DWARF_PANZER` 2108; 59 `DWARF_STAHL` 2109; 67 `DEMON_SCHREI` 2117; 71 `SPELL_PENTAGRAMMKILLER02` 2095 and `HELF_VERWANDLUNG_HIT` 2064.

The arts' own cries, by the art in the handler's case of the art's event (5, 1) (`0x6828E0`, the bytes at `0x6851F0` and the cases at `0x6851D8` by the art less 1003; posted by `0x4FD0F0` at `0x4FD87A`, `0x4FDE34`, `0x4FE630`), each in the middle, not placed (`playSFX`'s placing flag 0, its object the post's id), at the effects' level, rate factor 0.5, before the battle cry: 1003 `JUMPINPULK` 2098; 1009–1011 `NECKBREAKER1` or `2` at even odds; 1012 `HANDOFGOD` 2102 where the maker's record is of the type 2, else `AURA` 2101; 1013 `WEAPONTHROW_01` or `_02`; 1014–1016 `AURA` 2101; 1004 to 1008 none (read again 2026-11-28 for #3938, **confirmed** by code and **seen**, "The battle cry" below).
The own cries of 1003, 1009 to 1011 and 1013 make the battle cry sure; `HANDOFGOD` ends the case, so that the Gladiator's 1012 takes no battle cry; `AURA` leaves it to the class's roll.
The swing's event (5, 2) of a striker whose record type is 140 also plays `MAGE_BLITZSCHLAG` 2011, for the classes 1 and 2 of what it holds and at the swing's rate ("The weapons" above).
The executors' (by their jump tables; the branch inside a case not read): the Dark Elf's 1043 `SPELL_TURBOBOOST` 2081 (`0x506770`), the flowers' leap's alone (the types 186 and 333, `0x507DC9`, read 2026-11-07 for #2230: the step of the clip's share left below 0.7 plays it for them and nothing for another leaper, the hero among them); the Vampiress's 1022 `VAMP_VAMPIRISMUS` 2079, 1026–1027 `VAMP_WOLFSRUF` 2080, 1028–1029 `SPELL_TURBOBOOST`, 1030 `VAMP_BLUTBISS` 2076, 1032 `VAMP_SPRUNG` 2083, 1034 and 1035 `VAMP_SHORTCAST` 2078 (`0x50E6C0`, the second switch `0x5146BC`); the Dwarf's 1084 `DWARF_WUCHT` 2107 (`0x514790`, `0x519234`); the Daemon's 1103 `DEMON_CAST` twice (`0x5192E0`).
The Daemon's executor calls `playSFX` at `0x51B233` and `0x51B262` alone, both 1103's, the second where a count it makes exceeds 9, each placed at an object of the art's (the ids 1058 and 1060 seen; read 2026-11-28 for #3936, **confirmed** by code; **seen** the same day, one 2122 at each of two makings of 1103, 1.8 s into its clip 144): her 1091 to 1094 and 1097 to 1102 play nothing of their executor, the forms' `DEMON_CAST` coming from their object 1014 (`0x7B2901`) and 1091's landing's rumble from the weather's quake (docs/re/arts.md, "The Daemon's", 1094, its sounds).
The Vampiress's form posts (9, `0x49`, 1 or 0), which sets `+0xAF48`, under which her battle cries are `BATTLECRY_nn_REALVAMP` (the strings at `0x9D7B44`).

**The battle cry** (read 2026-11-28 for #3938, **confirmed** by code, and **seen** where marked):

- The order of a combat art (`KiSpMove`, `0x4FD0F0`) posts the art's event (5, 1) as the art starts, with the maker's side (`+0x1F0`), the class of what its hands hold (`0x546F80`), the art's id, a value of its attack speed (`0x584FE0`) and an id, from one of three places:
  - at the order (its state `+0xFE` 0, `0x4FE630`), where the art needs no distance (its record's 0, or one taken as 0: docs/re/arts.md, "The order's distance"; Ctrl changing no distance) or the maker stands within 10 of the art's distance from its target (120 in the saddle) on the target's level: the id is the maker's (`+0xC`);
  - after the maker walked to that distance, or stepped back to it about a target too near it (the state 1, `0x4FD87A` and `0x4FDE34`): the id is 0 (the function's `EBX`, which is 0 throughout it).
- The handler's case (`0x6828E0`):
  1. `rand() % 10` names the line (`0x6828E5`);
  2. the record of the id's low 16 bits in the manager's three lists (`0x6781D0`), with none nothing more; the lists are cleared to zeros as the manager is made (`0x676FEC`–`0x677013`), so that an unused record holds the id 0 and the type 0, and the id 0 finds the first of them;
  3. the art's id from 1 to 1104 (`0x68291E`–`0x68292B`), else nothing more;
  4. the art's own cry (above);
  5. while a line by name plays (`+0xB7E0` not −1) whose speaker (`+0xB7E2`) is the listener's id (`+0xAF40`, the hero), nothing more (`0x682A86`–`0x682AAA`): the cry gives way to the hero's own line, and not to another speaker's, as a dialogue's voice-over, which it stops;
  6. the record's type (`+0x8`, the jump table `0x685200` for 1 to 9; another type nothing more): the types 1, 3, 4, 5, 8 and 9 one in three (`rand() % 3` of 0, the Daemon's at `0x6835F4`), the types 2, 6 and 7 one in two (`rand()` even, `0x682ACB` and `0x6831CB`), no roll after a sure own cry; then `BATTLECRY_<n+1>_<class>`, `n` the line's roll, as a line by name whose speaker is the id (`0x693FE0`), for the types 6 and 7 under `+0xAF48` `REALVAMP`'s.
- So an art started at its order rolls its cry, and one started after a walk to its distance takes none, not even the sure one after its own cry, as its post finds an unused record of the type 0, while its own cry still plays, the Gladiator's 1012 then `AURA` 2101 for that record's type 0, not `HANDOFGOD`.
  The id 0 of the two later posts is **hypothesis** a slip of the code, the post at the order carrying the maker's.
- **Seen** 2026-11-28 (the driver of #448, `--mute`, under the god mode, the arts made by the driver's `arts make`, an immortal goblin warrior 76 their target; probes at `0x68290B`, `0x682A86`, `0x682AB3`, the rolls `0x683601` and `0x682AD0`, the three posts, `playSFX` and `0x693FE0`):
  - the Daemon's forms 1097 to 1100 made on herself in turn, 24 starts at the order with no line playing: her record found at each, of the type 9, `rand() % 3` 11 times 0, 8 times 1 and 5 times 2, and 11 cries;
  - her 1092 on the goblin beside her, 9 starts at the order: 7 rolls and 1 cry, the 2 others given way to her idle line (below); on the goblin six cells off, 7 starts after her walk, each posted at `0x4FDE34` with the id 0: an unused record of the type 0 found, no cry;
  - the Gladiator's 1015 and 1016 on himself, 4 starts: `AURA` 2101, then `rand()` 6683, 1495, 30174 and 8380, the two even ones cries;
  - his 1012 on the goblin beside him, 5 starts at the order: `HANDOFGOD` 2102 and nothing more; 3 starts after a step to its distance: `AURA` 2101, the type 0 and no cry; his 1010 (the distance 80), 8 starts each after such a step: `NECKBREAKER1` or `2`, the sure mark set, the type 0 and no cry; his 1013 on the goblin five cells off, 4 starts at the order: `WEAPONTHROW_01` or `_02` and a cry each;
  - his 1003 was not started by the driver's order, so not seen.
- **Seen** too: the hero's idle line `CANCELMYIDLE` (the event (9, `0x100`) after 120 s without input, "The hero's comments" below) is an MP3 line by name, and under the driver's mute its channel answered playing (`AIL_sample_status` 4 at the update's test, `0x69BBE4`) 40 to 126 s after its start, for lines of 1.8 to 5.4 s, until the next line by name stopped it, where the WAV battle cries ended in time (`+0xB7E0` back to −1 by the next start); every battle cry in that while gave way at the step 5 (5 starts, 3 of them past the line's own length), and so it was with the samples' and the digital master's volume 0.0001 in place of 0.
  An MP3 line ends by its length where it is heard: **seen** 2026-11-28 for #3944, the driver's mute moved to the mixer, mss32.dll's volumes left as the game set them, the idle lines `CANCELMYIDLE_06`, `_10` and `_11` ended in 3.43, 3.53 and 1.48 s for their 3.45, 3.55 and 1.46 s (docs/03 §3.8); so the driver's runs under its former mute, with a hero's MP3 line behind them, counted fewer cries than the play does.
  So the 2 cries of 29 starts seen for #3936 (docs/re/arts.md, "The Daemon's", 1094, its sounds) came of her idle line still playing and of her arts on the goblin made after a walk.

The spells' and arts' objects play from their own functions (the particle systems' classes, `0x76A440`–`0x7C3AC0`); by the sound, with the function: `MAGE_FEUERBALL_CAST` and `_HIT` (`0x76BE80`, `0x76BBD0`, `0x7BFA90`), `MAGE_WILDSCHWEIN` (`0x76A440`), `DELF_SOULCATCHER_ABSORP` (`0x76A860`) and `_LOOP` (`0x76AA40`), `VAMP_VAMPIRISMUS_EX` (`0x76D260`), `WATERFOUNTAIN01`/`02` (`0x76E2D0`), `DELF_SCHLACHTENNEBEL` (`0x7709F0`), `MAGE_PENTAGRAMM_HIT`, `_CAST`, `_LOOP` (`0x772C40`, `0x773790`, `0x79AB70`), `MAGE_HEALING` (`0x774330`), `TORCHFIRE_LOOP` (`0x7752B0`), `MAGE_FIRECIRCLE_LOOP` (`0x775DF0`), `MAGE_HELLFIRE_LOOP` (`0x776860`), `DELF_GIFTHAUCH_LOOP` (`0x778D10`), `DELF_VERWIRRUNG_LOOP` (`0x7792C0`), `FIREGHUL_FLAMEBREATH` (`0x77AE90`), `SPIDER_PUKE04`, `_PUKEIMPACT04` (`0x77B180`, `0x77B700`, `0x7C2320`, `0x7C2590`), `BLEEDING01` and `02` (`0x77BD60`), `SERA_PLASMASHOT_BIG` (`0x77F520`), `SERA_HEILIGES_LICHT_LOOP` (`0x7816A0`), `SERA_KLINGENWALL_LOOP` (`0x784C90`), `SERA_LICHTSCHILD_LOOP` (`0x785DE0`, `0x7B64D0`), `MAGE_METEOREINSCHLAG01`/`02` (`0x7866C0`), `MAGE_WIRBELWIND_LOOP` (`0x788D90`), `MAGE_MAGIESCHILD_LOOP` (`0x78B040`), `SPELL_AUE` (`0x78B4B0`), `SPELL_REIKI` (`0x78B900`), `HELF_CAST_LANG` (`0x790CE0`), `VAMP_BEHERRSCHUNG_LOOP` (`0x7938D0` for 1031, `0x79DBF0`), `VAMP_BLUTKUSS` (`0x7938D0` for 1033), `DELF_CAST` (`0x794300`), `DELF_ADRENALIN_LOOP` (`0x794CE0`), `HELF_VERWANDLUNG_HIT` (`0x795E20`), `SPAWN` (`0x796E10`), `SPELL_BANNKREIS` (`0x79CC80`), `HELF_AHNEN_LOOP` (`0x79D310`, `0x7A6370`, `0x7BF3A0`), `VAMP_PENTA` (`0x79E5D0`), `DELF_SPRENGSATZ` (`0x79E730`), `DELF_WURFCAST` (`0x79EA50`), `LAVABURST` (`0x79F160`), `VAMP_BLUTBISS` and `SPELL_LASER` (`0x7A50B0`), `SPELL_BIGSUMMON` (`0x7A8430`), `DEMON_HOELLENDISK_LOOP` (`0x7AE040`), `VAMP_SHORTCAST` (`0x7AFD70`), `DEMON_TENTAKEL_LOOP` (`0x7B1990`, `0x7BEBF0`), `DEMON_CAST` (`0x7B27D0`), `DEMON_HOELLENFEUER` loop (`0x7B3110`), `DWARF_FLAMMENWERFER` (`0x7B3870`), `DWARF_KANONE_ABSCHUSS` (`0x7B4480`), `DWARF_MOERSER_ABSCHUSS` and `_EINSCHLAG` (`0x7B50F0`, `0x7B70A0`), `DWARF_KRIEGSSCHREI` (`0x7B8300`), `DWARF_TELLERMINE_LEGEN` and `_EXPLOSION` (`0x7BA610`, `0x7BAD70`), `PONG` (`0x7BCBC0`), `SPELL_FIRESTRIKE` (`0x7BF720`), `TORCH_HIT01` (`0x7BFA90`), `DWARF_PISTOL` (`0x7C3AC0`).
Which object types each class makes (read 2026-11-03 for #1173, **confirmed** by code): `0x5A0C50` switches on the type less 768 (768 to 1181) through the bytes at `0x5A3570` and the cases at `0x5A3294`, each case allocating its class and calling its constructor; a class's functions follow its constructor, so each function above belongs to the nearest constructor below it:

| Function | Object types |
|---|---|
| `0x76A440` | 777 |
| `0x76A860` | 869 |
| `0x76AA40` | 869 |
| `0x76BBD0` | 778 |
| `0x76BE80` | 778 |
| `0x76D260` | 781 |
| `0x76E2D0` | 771, 810, 811, 812, 813, 876, 879, 881, 882, 884, 885, 886, 904 |
| `0x7709F0` | 868 |
| `0x772C40` | 782 |
| `0x773790` | 782 |
| `0x774330` | 784 |
| `0x7752B0` | 787 |
| `0x775DF0` | 790 |
| `0x776860` | 820 |
| `0x778D10` | 792 |
| `0x7792C0` | 871 |
| `0x77AE90` | 852 |
| `0x77B180` | 880 |
| `0x77B700` | 880 |
| `0x77BD60` | 908 |
| `0x77F520` | 875 |
| `0x7816A0` | 804 |
| `0x784C90` | 814 |
| `0x785DE0` | 819 |
| `0x7866C0` | 823 |
| `0x788D90` | 826 |
| `0x78B040` | 834 |
| `0x78B4B0` | 835 |
| `0x78B900` | 836 |
| `0x790CE0` | 844 |
| `0x7938D0` | 862 |
| `0x794300` | 865 |
| `0x794CE0` | 864 |
| `0x795E20` | 845 |
| `0x796E10` | 856 |
| `0x79AB70` | 846 |
| `0x79CC80` | 854 |
| `0x79D310` | 850 |
| `0x79DBF0` | 857 |
| `0x79E5D0` | 866 |
| `0x79E730` | 867 |
| `0x79EA50` | 867 |
| `0x79F160` | 877 |
| `0x7A50B0` | 901 |
| `0x7A6370` | 905 |
| `0x7A8430` | 916 |
| `0x7AE040` | 1005 |
| `0x7AFD70` | 1010 |
| `0x7B1990` | 1013 |
| `0x7B27D0` | 1014 |
| `0x7B3110` | 1015 |
| `0x7B3870` | 1016 |
| `0x7B4480` | 1017 |
| `0x7B50F0` | 1018 |
| `0x7B64D0` | 1019 |
| `0x7B70A0` | 1020 |
| `0x7B8300` | 1023 |
| `0x7BA610` | 1154 |
| `0x7BAD70` | 1153 |
| `0x7BCBC0` | 1156, 1158 |
| `0x7BEBF0` | 1161 |
| `0x7BF3A0` | 1162 |
| `0x7BF720` | 1164 |
| `0x7BFA90` | 1164 |
| `0x7C2320` | 1170 |
| `0x7C2590` | 1170 |
| `0x7C3AC0` | 1172 |

The Mage's objects (read the same day, **confirmed** by code): the healing's (784, `0x774330`) plays `MAGE_HEALING` (2020) once as it starts, at its object, which follows the target; the fire spiral's (790, `0x775DF0`) loops `MAGE_FIRECIRCLE_LOOP` (2019) from the first of its five flames alone (the event's `+0x38` 0); the purgatory's (820, `0x776860`) loops `MAGE_HELLFIRE_LOOP` (2006), the shield wall's (834, `0x78B040`) `MAGE_MAGIESCHILD_LOOP` (2022), each from its start while it lives, its channel at `+0xB0`.
  A meteor of the hail (26, 823, `cParticleSystem_meteor`, `0x7866C0`'s state 0) plays, as its wait ends and it starts to fall, `MAGE_METEOREINSCHLAG02` (2025) where a coin is even, else `01` (2024), at a rate's factor of `0.4 + (rand() % 10) / 45`, rolled before the coin; as it lands it shakes the screen (the weather's event 7 of 30).
The summoning's object (3, 777 `FX_BIGSUMMON`, `cParticleSystem_bigsummon`; read 2026-11-03, **confirmed** by code): its set-up (`0x76A440`) plays `0x7D2` (2002) once at its place (`0x693510`).
The areas' objects (read 2026-11-03, **confirmed** by code): the holy light's (15, 804, `0x7816A0`) loops `SERA_HEILIGES_LICHT_LOOP` (2031), the blades of light's (17, 814, `0x784C90`) `SERA_KLINGENWALL_LOOP` (2036), the holy shield's (22, 819, `0x785DE0`) `SERA_LICHTSCHILD_LOOP` (2040) and the gust's twister (28, 826, `0x788D90`) `MAGE_WIRBELWIND_LOOP` (2017), each from its start while it lives; the light's (20, 817) and the fire skin's (24, 821) play none.
The regenerations' objects (read 2026-11-03, **confirmed** by code): the mana's spring's (31, 835 `FX_MANAREGEN`, `0x78B4B0`) loops 2028 from its start while it lives (`0x6934E0`, its channel at `+0xB0`), and the regeneration's (32, 836 `FX_HPREGEN`, `0x78B900`) plays 2042 once as it starts (`0x693510`).
  The lives of the shield wall's, the holy shield's and the mana's spring's objects are not read (**hypothesis**: the spell's lasting time).
The Dark Elf's traps (read 2026-11-03, **confirmed** by code): the trap's ball (867, `cParticleSystem_ball`) plays `DELF_WURFCAST` (2057) as it is thrown (`0x79EA50`), and where the explosive charge's lands `DELF_SPRENGSATZ` (2056) with a quake of the screen (`0x79E730`, the art 1049, the weather's event 7 of 21); the pentagram (782, `cParticleSystem_pentagrammKiller`) `MAGE_PENTAGRAMM_CAST` (2008) as it starts (`0x773790`), `MAGE_PENTAGRAMM_LOOP` (2010) once armed, 2 s on, until it goes, and `MAGE_PENTAGRAMM_HIT` (2009) as it bursts (`0x772C40`); the confusion (871, `0x7792C0`) and the ground's poison (792, `0x778D10`) loop `DELF_VERWIRRUNG_LOOP` (2067) and `DELF_GIFTHAUCH_LOOP` (2054) from their starts while they live; each of the fog's four sights (868, `0x7709F0`) plays `DELF_SCHLACHTENNEBEL` (2055) as it starts.
The Daemon's objects (read 2026-11-03, **confirmed** by code): the hell disk's (60, 1005, `0x7AE040`) loops `DEMON_HOELLENDISK_LOOP` (2119), the demon fire's (64, 1015, `0x7B3110`) `DEMON_HOELLENFEUER` (2124) and the tentacles' (65, 1013 of the variant 1, a tentacle at a corpse, and 1161, `0x7B1990`, `0x7BEBF0`) `DEMON_TENTAKEL_LOOP` (2123), each from its start while it lives, the 1013 of the variant 0 (the aura about her) silent; the object 1014 (`0x7B27D0`) plays `DEMON_CAST` (2122) once as it starts.
The call of death (62): each kill by a creature that holds its effect 46 raises the effect's value (`0x5339F3`) and makes the object 1010 (`callofdeath`) at the corpse (`0x533ABD`), whose class plays `VAMP_SHORTCAST` (2078) once as it starts (`0x7AFD9E`), at the volume 1 and the sample's own rate.
The Dwarf's mines (read 2026-11-03, **confirmed** by code): the sign (56, 1154, `cParticleSystem_dwarf_mine_sign`, `0x7BA610`) plays `DWARF_TELLERMINE_LEGEN` (2110) as it lays a mine (the flag 8), at a rate's factor of 0.45 and up to a tenth more at random; a mine (1153, `cParticleSystem_dwarf_mine`, `0x7BAD70`) `DWARF_TELLERMINE_EXPLOSION` (2111) as it goes off, of 0.3 and up to 0.4 more, with a quake of the screen (the weather's event 7 of 21).
The Dwarf's guns and war cry (read 2026-11-03 for #1173, **confirmed** by code): their objects play once as they start, the executor (`0x514790`) making each at him (his `+0x18`): the flames 1016 (`0x516C36`) `DWARF_FLAMMENWERFER` (2113, `0x7B3EFB`), the mortar's grenade 1018 (`0x516A4A`, aimed at its point) `DWARF_MOERSER_ABSCHUSS` (2114, `0x7B577E`), the cannon's flash 1017 (`0x5172F0`) `DWARF_KANONE_ABSCHUSS` (2116, `0x7B4AD8`) and the war cry's 1023 (`0x518ADC`) `DWARF_KRIEGSSCHREI` (2105, `0x7B856A`); the grenade's impact 1020 at its point `DWARF_MOERSER_EINSCHLAG` (2115, `0x7B7622`).
  The frenzy's object 1019 (`kriegsrausch`, 1082) loops `SERA_LICHTSCHILD_LOOP` (2040) from its start (`0x7B65F1`); the executor makes it at him with the effect 47, once the art's clip has less than 0.9 of it left (`0x5160AA`), its life its event's `+0x30`, the effect's time `39 + L` s, and its update fades it in over a second, holds it to its life and fades it out over a second (`0x7B5F30`), so that it sounds `40 + L` s.
  The gun's fire 1172 (`gunfire`, `0x7C3AC0`) plays `DWARF_PISTOL` (2126) or `DWARF_RIFLE` (2127) by its event's `+0x38`, the gun's item type, less 1855 (0 and 2 the pistol, else the rifle), once at its object (`playSFX`, `0x693510`, at `0x7C3C19`) at a rate's factor of 0.4 + 0.2 · `rand()` / 32767, so 0.9 to 1.1 times the sample's, and the place's factor 5.0 (read again 2026-11-04, #1963, and 2026-11-21, #3068, **confirmed** by code); its start also keeps a size by the gun (2.0 for 1855, 0.7 for 1856, 1.4 for 1857, else 1.0, its `+0x20F8`).
  The 5.0 is the factor that `0x678260` takes for the sample's place, not a volume: the start places the sample at the factor 1, and the manager's update at the 5.0 from the next tick on, so that a shot is as loud as any sample where it is fired and the louder the further its object stands from the listener, 2.24 times at the 1,200 pixels within which the manager keeps the object's record and beyond which it is not heard ("A sound's place" above, "A gunshot against a plain sample"; not heard in the original).
  Its makers: the shot (`0x4DCB80`) of any shooter with a gun (the weapon kinds 13 and 14) in its right hand, one as the shot's clip starts (`0x4DD1FE`) and one at each shot repeated (`0x4DF442`, `0x4DFE85`); the Dwarf's executor, his 1078 at each of its clip's hit points (`0x515E27`), his 1079 at its point (`0x515298`) and his 1080 at each point, at any distance (`0x514E8F`).
The Dark Elf's testosterone (1047, `GUI_MOVE_TESTOSTERON`) and adrenaline (1048, `GUI_MOVE_ADRENALIN`) (read 2026-11-03 for #1173, **confirmed** by code): his executor (`0x506770`) makes the object 865 (`dark_sm_cast`) at him in the art's first run as its clip starts (its switch at `0x50A5E1`, the makers at `0x50A996` and `0x50AA5A`, docs/re/effects.md), whose start plays `DELF_CAST` (2066) once by those two arts' variants (`0x794418`; his own Rundum, Hardhit and Attacke, 1065 to 1067, make it with both hands empty, silent); and at the art's point, with its effects, once the clip has less than 0.3 (1047) or 0.2 (1048) of it left, two objects 864 (`dark_sm_hit`) at him (`0x5080F0`, `0x5081CB`; `0x508396`, `0x508471`), each looping `DELF_ADRENALIN_LOOP` (2053) from its start (`0x79503D`) for its life, its event's `+0x2C`, the boon's time `29 + L` s, and a fade of its particles; the other makers of 864 (1042 at each creature it stuns, 1065 to 1068) pass variants that play nothing.
The Wood Elf's changeling (36, 845, `cParticleSystem_changeling`, `0x795E20`) plays `HELF_VERWANDLUNG_HIT` (2064) once as its object starts, at the creature it changes.
The fireball's system (`cParticleSystem_firestrike`, the object 778; read 2026-11-03 for #1173, **confirmed** by code): its start plays `MAGE_FEUERBALL_CAST` (2000) at its object (`0x76BE80`), besides the cast's at the caster, and its object's hit (the flag 2 of `+0x74`) `MAGE_FEUERBALL_HIT` (2001) at it as its explosion begins (`0x76BBD0`), both at the volume 1 and the sample's own rate; a ball whose time runs out fades with no sound.
The Seraphim's bolts and the Mage's whirlwind (read 2026-11-03 for #1173, **confirmed** by code): the shot that makes her two railgun objects plays `SERA_PLASMASHOT` (2072) once, after the first object's making (`0x4DDE12` after `0x4DDD2A`; the one push of 2072); the BFG's system `SERA_PLASMASHOT_BIG` (2073) as it starts (`cParticleSystem_bfg`, `0x77F520`); each at its object, at the volume 1 and the sample's own rate.
  `MAGE_WIRBELWIND_CAST` (2016) is played by no call (no push of it), and `MAGE_WIRBELWIND_LOOP` (2017) belongs not to the whirlwind (29, its object 831 `FX_WINDSTRIKE`, whose class plays nothing) but to the gust's twister (28, 826 `FX_TWISTER`, `0x788D90`), which starts it as it starts and keeps its channel at `+0xB0` (#1900).
The Seraphim's 1018 and 1019 make the object 844 (`sera_sm_cast`, read 2026-11-03 for #1173, **confirmed** by code), whose class (`0x790CE0`) plays once as it starts by its variant, the event's word `+0x3C`, the art: 1018 `HELF_CAST_LANG` (2065, `0x790F5D`), 1019 `SERA_CAST` (2071, `0x790EAF`), another nothing.
  1018 makes one as it starts (`0x506077`, with its clip), 1019 two at its point, as its effect 17 comes (`0x504B96`, `0x504C4F`); **seen** in the running original (a trace of `0x790CFF`): one of the variant 1018, then two of 1019 in one frame.
The Vampiress's flying skull (1033) makes an object 862 (`FX_VAMP_SM_HIT`) at each creature it curses, whose class's start (`0x7938D0`) loops `VAMP_BLUTKUSS` (2077) in its branch of 1033 (`0x793AA4` to `0x793C97`).
  The call is `0x6934E0(2077, 0, r, 0.5, 1, the system's object +0xAC, 1.0)` (`0x793C8E`, the call at `0x793D66`): placed at the object at its place's volume, the factor 1, its channel kept at `+0xB0` until the system goes (`0x761A20`).
  Its `r` = `0.4 + 0.2·rand()/32767` (the floats `0x890E94`, `0x8907D8`, `0x890718`), drawn once as the object starts, is the rate's factor, `playSFX`'s third argument ("A sound's place" above), and no share of the volume: the loop plays at 0.9 to 1.1 times its sample's rate.
  The branch of 1031's master bite loops `VAMP_BEHERRSCHUNG_LOOP` (2075) at `0x793D52`.
  The object 862 of the curse lives 6.7 s, the curse's 5 s of drops and the 1.7 s of the last of them, and each of the master's bite's three objects lives the bite's seconds and a second more (docs/re/effects.md, "The hit sparks").
The homing souls (read 2026-11-03 for #1173, **confirmed** by code): the lost souls' (41, 850 `FX_LOSTSOULS`, `0x79D310`) and the flying skull's itself (905 `FX_FLYINGSKULL`, `0x7A6370`) each loop `HELF_AHNEN_LOOP` (2058) from its start while it flies (`0x79D36C`, `0x7A6399`, the channel at `+0xB0`); the dryad's ghost's class (1162, `0x7BF3A0`) plays it too, of the factors 0.5, 0.5 and the volume 1 as the souls', until its system goes (`0x761A20`; docs/re/effects.md, "The dryad ghost").
The Dark Elf's soulcatcher (1044; read 2026-11-03 for #1173, **confirmed** by code): its object 869 (`FX_SOULCATCHER`), hanging at him for its life, the effect 35's time, loops `DELF_SOULCATCHER_LOOP` (2068) from its start (`0x76AC5F`, the channel at `+0xB0`), and its update plays `DELF_SOULCATCHER_ABSORP` (2069) once at its signal 8 (`0x76A8F7`), then clears it (docs/re/arts.md, "The Dark Elf's").
  The signal's sender is the soul (780, `cParticleSystem_puzzleSolved`): as it reaches him its state turns 2 (`0x5AE42C`) and its particles fade at 250 of their alpha a second; once none is left its update asks for its action 8 (`+0x80`, `0x76CA78`), which the object's tick carries to its caster's object, the 869 (`dopSystemAction`'s case 8, `0x5B5653`), so that 2069 sounds about 1.02 s after each soul heals him.
  The soul's end and its request fall in one update, and the tick tests the object alive (`0x5A671A`) before it reads the request (`0x5A9AA7`) on the systems' thread, so that the original may not always sound it (**hypothesis**).
The laser's segment (901 `FX_LASERBEAM`, `cParticleSystem` at `0x7A50B0`; read 2026-11-03 for #1173, **confirmed** by code) plays by its variant, the event's byte `+0x38` (`0x7A5259`, cases 0 to 5): 0 `VAMP_BLUTBISS` (2076), 1 `SPELL_LASER` (2074), as it starts, at its owner object (the system's `+0xAC`) at a rate's factor of 0.5 (`playSFX(id, 0, 0.5, 0.5, 1, the object, …)`; read again 2026-11-21 for #2844), the others nothing.
  The laser's maker `0x604030` passes its 15th argument's low 7 bits as the variant; its callers are the big demons' eye lasers (`0x527392`, `0x52741C`, in the spells' act `0x522480`), the Vampiress's bite 1030 (`0x510140`), the hellfire's strike (`0x5B0259`), the `Gehirnfüßler`'s (`0x4DA023`, `0x4DA0F7`, `0x4DA1CB`, in `0x4D4E50`) and others (read again 2026-11-21 for #2844 by the maker's callers); docs/re/effects.md, "The laser beams", reads which variant each passes: the eye lasers and the hellfire 1, the bite 0.
The Vampiress's domination (1024, 1025; read 2026-11-03 for #1173, **confirmed** by code) makes its object 857 at its target right after the effect 13 (`0x5124CE`), whose class (`0x79DBF0`) loops `VAMP_BEHERRSCHUNG_LOOP` (2075) from its start while it lives, `max(v, 1) + 1` s for the domination's `v` s (docs/re/effects.md, "The Vampiress's domination and raising").
Outside them: `SERA_PLASMASHOT` (2072) with a railgun's shot (`0x4DCB80` at `0x4DDE12`), `HELF_SPINNENPFEIL` and `TORCH_HIT01` with arrows (`0x5BB010`), `SPELL_LASER` (`0x4D4E50`, `0x570BC3`), `FIREGHUL_FLAMEBREATH` (`0x4D3CD0`, `0x4E0300`, `0x5B2600`), `HELF_PFLANZENKONTROLLE` (`0x4D2E10`, `0x4E0300`, `0x4E4CF0`), `BOSS_SAKKARA_DEMON_GROWL01`/`02` (`0x5A3840`: one of them at even odds as each object of a big demon's summoning is set up, at a rate's factor of 0.5, docs/re/effects.md, "The big demon's summoning"), `SPELL_TELEPORTER_ENGAGE` 2088 by (9, `0x47`, poster not found).
The arrows' hits (read 2026-11-04 for #2007, **confirmed** by code unless marked otherwise) play two sounds of their own, each for an arrow of the local player alone (its `+0x39`), beside the plain arrow's `HIT` at the arrow itself, which is not heard ("The weapons" above), so that a plain arrow's hit sounds are the fight's (502, 503):
- the spider arrow 1006 (`0x5BBF1A`, with `0x4D1AF0(1006)` for its spiders): `HELF_SPINNENPFEIL` (2070) at the creature it hits, at a rate's factor of 0.5; **seen** 2026-11-04 under the driver of #448 (the Wood Elf's new game, 1006 at the level 5 on a goblin, a trace of `0x693510`): 2070 at 0.5 right after the hit's 503, and four spiders;
- an arrow burning with its weapon's fire (`0x5BCCF4`, its object 796 at `+0x1AC`, `cArrow3D: turned on magic-fire`): `TORCH_HIT01` (708) at its target, at a rate's factor of `0.4 + (rand() % 20) / 90`, where its hit sets the target's head burning, and not where an earlier arrow's burn still burns there (docs/re/effects.md, "The arrows' elements").

#### The other creatures' footsteps

`0x68EB90(creature, nature, flying)`, from a creature's step (`0x639080`), plays only for a creature that the manager follows (its first list, else its second; so within the hearing), at the creature, at a rate factor of 0.4 to 0.6:

- flying (the third argument 1) or of type 54: by its type name (the strings at `0x9DED9C`–`0x9DEDEC`), the small wings (1194, 1199) for a name holding `CROW`, `BAT`, `CHICKEN`, `EISVOGEL`, `PAPAGEI` or `VAMPBAT`, the big wings (1197, 1198) for `DRAGON`, `FLIGHT_LIZARD` or `FLIGHT_DEMON`, else the wings (1195, 1196), at even odds;
- the hero (`+0xAF40`): 102, or 103 for the types 1, 6, 7 and 9, by the ground's group as docs/re/sound.md gives it; the Daemon of the type 9 under the manager's `+0xAF49` (1094's form) 1195 or 1196 at even odds (`0x68ECF6`), for a step of hers that comes here with the flying argument 0, which her form's moving steps do not ("The steps" below); of the types 261, 550–558 and 72 (**hypothesis**: mounted, its record taking the mount's type): the horse 105, group 2 on water and swamp (`0x90`, `0xA0`, `0x50`), 5 on `0xB0`–`0xD0`, else 1;
- another creature whose type is in the manager's first sorted table (`+0xBCF4`–`+0xBCF8`): `footsteps_otherhuman` 104 by the ground as the hero's; in the second (`+0xBD00`–`+0xBD04`): `footsteps_otheranimals` 106, group 1; "The two tables" below tells how they are filled;
- else the types 33–36, 47, 50, 57–59, 69, 70, 73, 93, 95–98, 106, 107, 119–124, 189, 192, 197, 204, 210, 213, 329, 334, 339–343, 346, 350, 711, 712: 103 group 4; the types 37, 39–43, 45, 49, 51, 60–62, 68, 77, 84, 89–92, 137, 187, 196, 202, 205–208, 253, 254, 330–332, 344, 359, 360, 365–367: `footsteps_bigone` 107, group 2 on water, else 1;
- else by the type's name after its `TYPE_`: `NATURE_HORSE` and `NPC_UNICORN` 105 by the ground; `NPC_FEUERGHUL` 102 group 4; `NPC_DRAGON` and `NPC_BIG_DEMON` `footsteps_bigger ones` 113; `NPC_ORC_`, `NPC_WARRIOR`, `NPC_GOBLIN`, the three pirates, `NPC_ANDUCAR_GARDE`, `NPC_GLORB` and `NPC_DAEMONENFUERST` `footsteps_metalclothes` 109; `NPC_TATZELANNOY`, `NPC_GIGANT_SPIDER` (at a rate 0.3 lower), `NPC_KILLERKRABBE` and `NPC_RUINENASSEL` `footsteps_tatzeltannoy` 112; `NPC_SPIDER_M`, `NPC_SMALLSPIDER` and `NPC_MED_SPIDER` `footsteps_giant spider` 114; `NPC_SKELETON` and `NPC_DWARF_SKELETON` `footsteps_skelette` 108; all group 1; else none.

The samples `GIANTSPIDER_FOOTSTEPS01` to `04` (1248, 1249, 1242, 1243) are no steps (read 2026-11-04 for #2005, **confirmed** by code): the spider of the type 75 (`med_spider.grn`, `NPC_MED_SPIDER`) plays one of them as it shoots, in its melee state (`0x4E0300`, its branch at `0x4E3513`) and in the ranged state's caster (`0x4D3CD0`, `0x4D3DFC`): it makes an object 801 (`FX_RAILGUN`) at its place toward its target, then in four cases of five (`rand() % 5` of 0 to 3, `0x4E3756`) one of the four at it, at a rate's factor of 0.5.
Its steps are the generic `footsteps_giant spider` 114 above.

Read further 2026-10-27 for #1171 (**confirmed** by code unless marked otherwise):

- **The two tables** are filled once, by `0x697860` from the manager's constructor `0x676200`, with constant name prefixes kept sorted: `+0xBCF4` 35 of `TYPE_NPC_` (`ANDUCAR`, `AMAZONE`, `BAR_FEM`, `BARBARIAN`, `BARONESS`, `BLACK_MAGICIAN`, `BLACKSMITH`, `CITIZEN`, `DARKELVE`, `DEMODREY`, `DRUID`, `DRYAD`, `ELVE`, `FARMER`, `GAUKLER`, `GARGADUK`, `MERCHAND`, `NOBLE`, `NOVIZIN`, `PRIEST`, `PRUTUK`, `RAEUBER`, `ROCHEFORD`, `SHARIFA`, `SHARIFO`, `SOLDIER`, `SORCERESS`, `THIEF`, `TUKTUK`, `VALOR`, `VILYA_UW`, `WIZARD`, `WITCH`, `WIRT`, `WUESTLING`), `+0xBD00` 12 (`TYPE_NATURE_` `BULL`, `BEAR`, `COW`, `DEER`, `PIG`, `RABBIT`, `RED_DEER`, `WILD_BOAR`, `WOLF`, and `TYPE_NPC_TERRORSPRINTER`, `_CHAMP`, `_MAGIER`).
  `0x68EB90` searches them by `strncmp` over the shorter length, so an entry matches as a prefix of the type's name: the `ANDUCAR_GARDE` rule (109) and the `FEUERGHUL` one (102) are never reached.
  Over the types' table (docs/02 §6.9) the cascade gives 104 to 163 creature types, 106 to 51, 103 group 4 to 42, 107 to 38 (its group 2 on swamp too), 109 to 36, 108 to 17, 105 to 10, 113 to 9, 112 to 8, 114 to 8, the wings to 54 always, and nothing to 91.
- **The steps** come from the creature's animation step `0x5941A0` alone, while it walks (its action 1, or 5 for an id above 16): at its clip's motion's moments `floats_46[1]` (the right foot), `[0]` (the left), and `[3]` and `[2]` (the forelegs' hands) where they are not 0, each once a loop of the clip, and only where the model has the bone (but the spiders' right foot); the nature is the cell's under the creature, the bridge's on a bridge, flying 0; a creature in the air (`+0x1F4` bit `0x200000`, which a flying type of the `Creature.pak` flag 1 holds while it flies, docs/re/ai.md, "The flyers") takes the wings instead.
  Read again 2026-11-28 for #3934 (**confirmed** by code, and **seen** for the Daemon in 1094's form, docs/re/arts.md, "The effects", 50):
  - The walk's block (`0x598264` to `0x5987A0`) is reached from the walk's update (`0x59530A`: the move's word `+0x150` 1, or 5 for an id above 16, with a leg of its way left, `+0x36D` + 1 below `+0x371`); a creature that stands or strikes never comes to it.
  - At each update it reads the four moments of the motion of the clip in play (`+0x64`, `0x426270`, `0x4135D0`), takes none where all four are 0, and a fraction of 0 to 1 (`0x5983D7` to `0x59840C`): Granny's clock times the control's loops over its end less its start, its fractional part, that is the whole clock over the clip's loop at its speed, and not the clip's own place, which counts from its start (read again 2026-11-28 for #3939, **confirmed** by code and **seen**: docs/re/motions.md, "Where a clip starts in its loop").
    So the moments fall at a phase of the clock, which a clip started anew or a speed set anew changes, and not where the clip's feet are.
  - A moment plays at the first update whose fraction lies above it while its bit is set, and its bit is cleared, played or not: `+0x14` bit `0x08` for `[0]`, `0x40` for `[1]`, `+0xB0` bit `0x2000000` for `[2]` and `0x4000000` for `[3]`; the four are set again where the fraction is below the last update's, kept at `+0x564`, the loop having wrapped (`0x598765` to `0x598799`).
    So each moment plays once a loop; at a move's first update the moments weighed are those of the clip still in play, its standing one where the moving one has not come in, against the fraction kept from the creature's last move, so that every moment below the fraction whose bit is still set plays in that one update; as the moving clip comes in the fraction takes its loop's span, at another phase of the clock, and its moments passed play at once.
  - The feet: a creature aloft, or one for which `0x691260` answers yes (the Daemon in 1094's form), plays the wings at once, its bone not asked (`0x5984F7`, `0x5985D4`: `0x68EB90` with the nature 0 and the flying argument 1); else the types 55 and 56 step without their bone, as do 75, 71, 99 and 109 for the right foot, and the others where the model has `Bip01 R Foot` (36 of the names `0x8E7200`, for `[1]`) or `Bip01 L Foot` (37, for `[0]`), the step `0x639080`.
  - The hands, where `[2]` or `[3]` is not 0 (`0x5985F0`): the bone first, `Bip01 L Hand` (1) for `[2]` and `Bip01 R Hand` (2) for `[3]` (`0x44CA30`, which asks the creature's model loaded, `+0x14` bit `0x4000000`), whose lack leaves the moment silent; then the wings aloft or under `0x691260`, else the step (`0x598639` to `0x598740`); a hand's moment of 0 beside one that is not plays at the first update after a wrap.
  - A creature of the type 9 aloft that does not walk (`0x5989C6` to `0x598E3F`: the move's word 0, its action `+0xFC` 0, or 2 with `+0xFE` 0, on a cell that may be walked on, its `+0x1F4` bit `0x200000`, which the effect 39 sets, docs/re/arts.md, "The effects") takes the same moments by the same bits and plays the wings alone, never a step.
  - **Seen** 2026-11-28 for #3934: the Daemon in 1094's form, moving, four wing beats a loop of 148 and of 149 at their four moments, none while she stood or struck, up to four at once at a move's start (docs/re/arts.md, "The effects", 50).
- **The lists** are the idle noises': every animation step posts the event (6), and a creature within 1,200 pixels enters the first list (hostile, at most 32) or the second (at most 256); a step is heard within the hearing distance, 900 pixels at zoom 1.
- **The play**: `playSFX` at the creature at a rate's factor of 0.4 + 0.2·`rand()`/32767 (0.3 less for the giant spiders 55 and 237), the volume and pan of its place, no waits; the wings 1194/1199, 1195/1196 or 1197/1198 at even odds.
- **The Big Demon** (53, not 94): each of its steps makes an `FX_SMALLFIRE` (878) at its place and sends the weather's jolt of 18, then its sound 113.

#### Ambience

- **The idle effects in the game** (`0x69B770`, `0x69FB92`–`0x6A002F`; read again 2026-10-27, **confirmed** by code): the timer `+0xB7D0` adds the frame's seconds, and from 0.5 s (`0x890C58`) it is reset and `r = rand() % 10` is drawn; only in the game's states (`+0x698` not 0, 1 or 4).
  On 1: `IDLEFX_GLOBAL01`–`10` (16120 + `rand() % 10`) unless the id waits (`0x679170`), through `playSFX` once at a pan of 0.3 + 0.4·u and a rate factor of 0.3 + 0.4·u (the sample's × 0.8 to 1.2), `u` each a `rand()/32767` of its own (`0x5295A0`); the id then waits 5 s (`0x679120`), even if it did not start; then its volume is set to (0.2 + 0.3·u) of the effects' (`0x6772D0`, a volume's setter: `+0x9C`, times `+0x78`, the effects' volume, `SFXVOLUME`/128).
  After it a `rand() % 3` is always drawn; with `r` 2 and that 0, by the region's music (`+0x692`, the byte table `0x6A0988` into the jump table `0x6A096C`): `MUSIC_DESERT01` (6510) `IDLEFX_DESERT` (16100 + `rand() % 6`); the dungeons' and hell's (6520–6523, 6706, 6707) `IDLEFX_DUNGEON` (16220 + `rand() & 15`); `MUSIC_LAVA01` (6540) `IDLEFX_LAVA` (16180 + `rand() & 15`); `MUSIC_ICE01` (6563) `IDLEFX_ICE` (16140 + `rand() & 15`); the villages' and towns' (6550, 6551, 6544 `MASCARELL`, 6702) `IDLEFX_TOWN` by the phase of the day (`+0xA34`, 0 day, 1 dusk, 2 night, 3 dawn): day and dusk 16200 + `rand() % 14`, dawn one in two 16214 + `rand() % 4`, night one in two 16216 + `rand() % 2`; the woods' and the regions' (6560–6562, 6701, 6703–6705) `IDLEFX_WOOD`: day 16160 + `rand() % 20`, dusk 16170 + `rand() % 10`, dawn 16171 + `rand() % 9`, night 16173 + `rand() % 7`; unless the id waits, at a pan of 0.3 + 0.6·u and a rate factor of 0.3 + 0.6·u (× 0.8 to 1.4) and the same volume; only an id that started waits, 5 s, 60 s for 16202 `IDLEFX_TOWN03` and 120 s for 16169 `IDLEFX_WOOD10`.
  That is the 2D sound, which runs with `SOUNDQUALITY` 0 or 1 (the reference `Settings.cfg` has 1); with 2 and the DirectSound3D hardware provider (`+0x80` 1) the sample is placed instead at −5 to 5 and −8 to 8 of the sound library's units about the listener.
- **The water** (`0x6906C0`, every frame after the fires, but in the states 0, 1 and 4, which stop its loops; read again 2026-10-27, **confirmed** by code): the world view's liquids' pass (`0x62DD00`) counts its list of the liquid cells of the tile rows it drew (`+0x3FF2C`, `+0x80E3C`; the natures `WATERA` and `WATERB` of any material, the lava's too; **hypothesis**: the screen and its margin) and, at `DETAILLEVEL` 2 with a clear water's cell among them (the materials 0 to 3, 10 and 11, of `+0xCC`), hands the count and a place to the manager (`0x690690`), else a count of 0; at a lower detail it hands nothing and the manager keeps the last.
  With `v` the volume at the listener (`+0x84`, 0.75) the count `c` makes `d = c + 2c·((v + 0.5)³ − 1)`, 2.90625·c; from `d` 30 the loop `WATER_TINY` (216) at 0.4·min(d/300, 1), from 300 also `WATER_NORMAL` (217) at 0.4·min((d − 300)/400, 1), from 700 also `WATER_BIG` (218) at min((d − 700)/500, 1), each of the effects' volume (`+0x78`) by the count alone, set each frame; each starts looping at a rate factor of 0.4 + 0.2·u, drawn once, and stops at once below its threshold; with `SOUNDQUALITY` 0 the water is silent.
  The place sums, for each clear water's cell, its sector's bounds in world units (`sectors.keyx +0x3C`, `+0x40`) with its sector's first cell in cells and its column and row, divided by the count of every liquid cell, and turned into the screen's pixels: a slip of units that lands about 1.19 times the sector's coordinate in cells past the sectors' origins, not at the water; the loops' pan is that place's against the listener (`0x678260`), its volume unused.
- **The waterfalls**: an event 13 static (any static whose type has a profile) whose type name is one of `WAFA_FRONT_MITTE`, `WAFA_LINKS_MITTE`, `WAFA_RECHTS_MITTE`, `WAFA_FRONT_SPRITZER`, `WAFA_LINKS_UNTEN_RE`, `WAFA_RECHTS_SPRITZER` (`0x6A0B30`, **hypothesis**: equality; two types share the fifth name) loops `WATERFALL_LOOP` (208) while its distance (`+0xA6B8` of its record) is under 1,150, and stops beyond (`0x697410`).
  The loop (`0x6934E0(208, 0, 0.5, 0.5, 1, key, 1.0)`) plays at the sample's own rate and the volume 1, as a plain sample (not a 3D one) whose pan the manager sets by the static's place.
  **Seen** 2026-11-03 with the driver, the original's volumes on (`--mute`): beside the one `WAFA_RECHTS_MITTE` of 51,28 (3291,1821) the loop started as the hero arrived, a channel stopped as it went 46 cells away, and the loop's pan was 0.62, toward the waterfall's side; with the game's volumes 0, the host's default, the manager started no loop in 20 s.
  1,125 statics of the six types stand in the world (a scan of the masters' sectors).
- **The fires** (`0x690420`): an object of the second list of the types 812, 813, 876 (`FX_FI_SMOKE_*`), 878 (`FX_SMALLFIRE`), 884–886 (`FX_FIRE_L`), 904 (`FX_FIRE_MAGIC`) within 300 and without its flag 1 loops `INDOORFIRE_LOOP` (210) at its place, at the place's factor 0.3 (812, 886), 0.4 (813, 885, 904) or 0.6 (876, 878, 884), at most four at once; beyond 300 it stops.
  The factor is picked by the type less 812 in the byte table `0x690630` (`0x6904F2`–`0x690504`), of the switch's cases `0x69050B` (0.3), `0x690515` (0.4), `0x69051F` (0.6) and `0x690529` (0.25, for a type the table does not name).
  The value is `playSFX`'s seventh argument, the factor of the place and not a share of the volume (read 2026-11-21 for #3068, **confirmed** by code; "A sound's place" above): the loop is as loud as any sample at its fire and silent from 270, 360 or 540 pixels at the zoom 1.
  So the type 886 that "The idle noises" above first took for birds is `FX_FIRE_L`.
  Read again 2026-10-27 (#1170): at each frame, while fewer than four channels play 210, it starts one more at the first such fire of the list within 300 (`0x6934E0`, looping, a rate's factor of 0.5, the sample's own rate, positional at the fire, the place's factor its type's), without asking whether that fire has one already: so four loops play as soon as a fire comes within 300, and a playing one stops when its fire goes or lies beyond 300; any other type of the list takes 0.25.
- **The element stones and the stargates** (`0x69F9EF`–`0x69FAB0`): `FX_ELEMENTSTONE01`–`05` (827–830, 841) loop `ELEMENT_LOOP` (213), `06` (939) `HEART_GOLD_LOOP` (214), `07` (768) `HEART_ROTTEN_LOOP` (215), `FX_STARGATE` (802) and `FX_STARGATE_UW` (1180) `SPELL_TELEPORTER` (2087), each within 1,150 (not at the distance 0), stopped beyond.
  They are the objects of the manager's second list (`+0x1EB8`, records of `0x88` bytes from `+0x1EAC`, the count `+0xAF38`), each its type (`−0xC`), its distance from the listener (`+0x00`) and its channel (`+0x24`, −1 for none); `0x6934E0` with the volume 1, `0x697410` to stop.
  **Seen** 2026-11-03 for #1170 in the running original (muted, `0x6934E0` and `0x697410` traced, the Seraphim's new game): the start's `CreateObj` of 802 at `MPStart2_raus_pos` (3248,2849, beside the combat master) made the object 41 there, listed at the distance 168 with the hero at 3252,2853; the hero taken some 85 cells away and back, the loop 2087 started as it came back.
- **The crows and bats** (`0x41F1B0`, the fliers over the camera, docs/re/weather.md, "The butterflies and the birds"): at each of the flier's timers, the crows (513, 589, 590) `ANIMAL_CROW01` (126), the bat (514) `ANIMAL_BAT04` or `05` at even odds, in the middle.
- **The music's alternation** (`0x69B770`'s head): by day the peace music and the ambient loop take turns of 180 s on one stream, by dusk and by night the ambient loop alone ("The peace stream's alternation" above, #1211).

#### The hero's comments

All are MP3 lines by name (`0x693FE0`), one at a time, `+0xB7E8` the seconds since the last, the class by `+0xAF42` (set by (12, 3)).

- **In the fight** (`0x6852B0`): for a creature other than the hero and not an animal (no record of the types 512 to 596 for it), more than 10 s since the last line, one in three, and its record's flag 4 or 8 (set by (6, 6): a boss, a champion, read again below): at its `DEATH`, `KILLENEMY` by `rand() % 15` over the class's 14; at its hits or flight (groups 2, 3, 4, 6), more than 30 s, one in four, `BOSSMOB` (`rand() % 6`) for the flag 4, else `ENDMOB` for the flag 8.
  At the hero's `ATTACK`, more than 20 s, one in eight: `ENEMYTYPE` of a creature of the first list (its `+0xDB8` at most 149, its distance, below) whose type is one of the kinds named at `0x9DE3E0`–`0x9DE74C`.
  At the hero's `CRITICALHIT`, more than 20 s, one in four: `ENEMYHITME` (`rand() % 6`).
  More than 15 s, one in 20, for a creature's hit (groups 2, 3) with a value of the hero's record (`+0xDD4`) at least 2 above the creature's and another of the record at least 71: `ENEMYTOOWEAK`; for a creature's `ATTACK` with the creature's value 2 above the hero's and the other at most 29: `ENEMYTOOSTRONG` (their levels and the hero's health in per cent, read again below).
- **Read again** 2026-10-27 for #1175 (**confirmed** by code unless marked otherwise):
  - The flags 4 and 8 of a first-list record are set only by the event (6, 6, a), which every animation step of a boss (`+0x1F4` bit `0x80000`) or a champion (`+0x2B8` bit `0x40`) posts (`0x5941A0` at `0x59443B`); its `a`, meant to tell them apart, is computed so that it is always 0 (`0x59441C`), so that both take the flag 4, the flag 8 is never set and `ENDMOB` never plays.
  - The record's `+0x2C` is the health in per cent, `+0x30` the level, `+0x14` the distance in the place's pixels, and `+0x34` 1 while the creature's own line of its profile sounds; the clock `+0xB7E8` gains the frame's seconds and every comment that plays sets it to 0, `BATTLECRY` and `ENEMYKILLME` neither testing nor setting it.
  - In `0x6852B0`, before the speaker's own line and at most one a call: `HITENEMY` at a boss's or a champion's hit (groups 2, 3) while the hero's own line sounds (its `+0x34` 1, the opposite of every other test), more than 10 s on, one in five, one of 11; `ENEMYTYPE` at the hero's `ATTACK`, more than 20 s, one in eight, by the first hostile record within 149 whose type's name names a kind with lines for the class (`ORC` and `THIEF` for every class, ten more kinds for the Dwarf and the Daemon); `ENEMYHITME` at the hero's `CRITICALHIT` after its cry, more than 20 s, one in four, its own line silent, one of 6; then, for a creature not the hero nor an animal, the hero silent: at a boss's or a champion's death `KILLENEMY`, more than 10 s, one in three, `rand() % 15` of 14 lines (the last roll plays nothing and still sets the clock back), at its hit `BOSSMOB`, the same roll and then more than 30 s and one in four, one of 6; and, more than 15 s, one in 20, one of 6, `ENEMYTOOWEAK` at a hit of a creature two levels or more below the hero at 71 % or more of its health, `ENEMYTOOSTRONG` at a strike or shot of one two levels or more above it at 29 % or less (the sixth line a class lacks is its fifth again).
  - A comment plays in the middle at the voices' volume and stops the line by name that plays, whoever speaks it; only `FOE_ON_THE_RUN` and `ENEMYFLEES` wait for silence.
  - `ENEMYTYPE`'s kinds are tested in this order on the type's name (`0x686254`–`0x686CFE`, by substrings of `0x43CED0`'s names): `ORC` (`TYPE_NPC_ORC_`), `THIEF` (`TYPE_NPC_THIEF_`), `DARKELF` (`TYPE_NPC_DARKELVE`), `DEMON` (`BIG_DEMON`, `FLIGHT_DEMON`, `GARGOYLE_LESSERDEMON`, `ANDUCAR_DEMON`, `SPIDER_M2_DEMON`, `GIGANT_SPIDER_DEMON`), `DEMORDREY` (`SOLDIER01` to `05`, `14` and `23`), `DESERTED` (any other `TYPE_NPC_SOLDIER` whose shown name holds the German `desertiert`; without it the search ends with no line), `DRAGON` (`TYPE_NPC_DRAGON`), `GIANT` (exactly `TYPE_NPC_RIESE`, or `TYPE_NPC_BAUMBART`), `MAGE` (`TYPE_NPC_BLACK_MAGICIAN`), `MONSTER` (`TYPE_NPC_` and `GHUL`, `MINOTAUR`, `GARGOYLE`, `TATZELANNOY`, `TROLL`, `HARPIEN`, `FLIGHT_L`, `FEUER`, `GLORBFRESSER`, `FETZER`, `BLUTSCHRECKE`, `STACHERALB` or `SCHLEIMWURM`), `UNDEAD` (`GOBLIN_UNDEAD`, `GOBLIN_MAGIC_UNDEAD`, `UPIRATE`, `ZOMBIE`) and `GOBLIN` (`TYPE_NPC_GOBLIN`); a kind without lines for the class (`SOUND_FX_ENEMYTYPE_<KIND>nn_<CLASS>`, five each, `ORC` and `THIEF` for every class, the others for the Dwarf and the Daemon) passes to the next record.
  - The first list keeps its records in the order they came in, and nothing sorts it (**confirmed** by code):
    - an object not yet listed that reports itself within `+0xB790` is appended after the last record while fewer than 32 are listed (`0x684253`–`0x6842A3`), else it is not listed;
    - a record taken out moves those after it one place down: one beyond the reach at the event (6, 2) (`0x6839DA`, "A sound's place" above) and one dead whose sample no longer plays at the head of the update (`0x68BF5A`–`0x68BF7B`, "The states" above);
    - a record whose object reports itself again is written anew in its own slot (`0x684169`–`0x6841E7`).
  - So `ENEMYTYPE` walks the records from the first listed (`0x6861B5`–`0x6861E1`, the hero's own record among them) and takes the first within 149 whose kind has lines for the class: the foe of the earliest record, not the nearest.
  - **`FOE_ON_THE_RUN`/`ENEMYFLEES`** (`0x68BEA0`): each update the hostile creatures' motions of their last 16 updates are kept (`0x679040`: the stand, the walk, the run, the strike, "The motions' classes" below), the engaged foes counted (the bosses and the champions, and the others with a strike's share above 20, a run's above 30 or a walk's above 50, nearer than 450 and of a level at least the hero's less 2), and the fleeing ones (the same, but the distance and the level, that neither strike nor cast, walk or run at least 51 % of the time, move away from the hero within 0.2 of its direction to them and stand nearer than 500, while the hero runs less than 71 % of the time); where more flee than 0.6 of the most engaged over the last five updates, more than 20 s after the last comment, one in five, `rand() % 15` names `FOE_ON_THE_RUN01`–`10` or `ENEMYFLEES01`–`05` of the hero's class (none for the Dwarf and the Daemon), which plays while no line by name plays and its id does not wait, sets the clock back and waits 60 s.
  - **`BREATHING`** (`0x68BEA0`): the hero breathes hard after more than 20 s of walking or running without a break, rested, a breath of its gait (walking `01`–`05`, running `06`–`10`, the Vampiress's `08`, `09`, `08`, `09`, `10`) by `rand() % 5`, looped with a loop count of 2, which drops to 1 as it stops; after more than 15 s of standing without a break, `01`–`05` once; at the hero by its sound id at a rate's factor of 0.4 to 0.6 (`0.4 + 0.2·rand()/32767`); a breath that ends rests the next 10 s, and a hero's line by name stops it at once without the rest.
    The breath and the flight's comment want a `SOUNDQUALITY` above 0 (the manager's `+0x82`, `0x68D571`; "The quality" above).
  - **The motions' classes** (the weighing's head, `0x68C04E`–`0x68C465`; read 2026-11-21 for #3068, **confirmed** by code): at each update each record of the first list takes the class of its motion, the slot in play that its creature's animation step reports (the creature's `+0x64`, the event 6's last value, the record's `+0x1C`), by that slot's name in the motions' names (`0x8E870C`, 36 bytes a name, `0x414870`) past `MOTION_`: `IDLE` and `FIDLE` 0, `WALK` and `FWALK` 1, `RUN` 2, `DEFEND` 3, `ATTACK` 4, `CAST` 5 (a switch on the name's eighth character, the byte table `0x68EA80` and the jump table `0x68EA5C`).
    `0x679040` pushes the class into the record's last 16 (`+0x3A` to `+0x58`), and the six classes' shares among them, in per cent, are made anew (`+0x5A` the stand, `+0x5C` the walk, `+0x5E` the run, `+0x60` the defence, `+0x62` the strike, `+0x64` the cast).
    A slot of no class (the specials, the deaths, the talks, the pick-up, the fun idles, the fly loop, and the hits and the riding slots but in the rider's case below) pushes nothing, so that the shares stay as they stood.
    **Seen** 2026-11-23 for #3335 (#3601; the driver of #448, the Dwarf at his start under the god mode, a grave's skeleton warrior 32 fighting him and following his walks, a goblin warrior 76 made hostile 16 cells off and left dormant; a probe at `0x69CB23` reading the first list's first five records, each its id `+0x04`, its state `+0x18`, its slot `+0x1C` and its six shares `+0x5A` to `+0x64`, at each tick for some 60 s):
    - the hero's record: its stance's slot 15, the stand 100; running, its slot 41, the run's share rose by 6 or 7 a tick to 100 and fell back as he stood; its state stayed 0;
    - the skeleton fighting: its slot in play 104, the attack's slot that its model lacks (docs/re/motions.md, "Where the model lacks the slot"), classed a strike, the strike's share 87 to 100 and its stance's 0 to 12, the state 1;
    - the skeleton following him: its walk 27 pushed the walk's share up a step a tick, the state 1 kept while the strike's share stayed 31 or more (the walk 62 and the strike 31) and 3 from the walk 68 and the strike 25 on, 3 while it walked at 100 toward him but for one tick of 4;
    - the dormant goblin standing: its idle's fidget plays its attack's slot (79, docs/re/ai.md, "The idle action"), which pushed the strike's class between its stance's (2), so that its shares swung between the stand 100 and the stand 37 and the strike 62 as it fidgeted, and its state went to 1 at the stand 68 and the strike 31 and back to 0 at the stand 75 and the strike 25, without its moving or fighting;
    - the slot word read 0 at about one tick in three, the record's slot not yet reported in that tick, which pushes nothing.
    The clock of the walk and the run (`+0xD70`) gains the update's time while the hero's walk's or run's share is 100 and falls to 0 else, the clock of the stand (`+0xD80`) likewise by the stand's share (`0x68CA34`–`0x68CA6D`).
  - **The rider** (the switch's case of the letter `H`, `0x68C1A6`; read 2026-11-21 for #3068, **confirmed** by code, not heard): the manager's riding flag serves the classes alone, the case of a slot whose name begins `MOTION_H`: the rider's slots (`MOTION_HORSE_MOUNT`, `_RIDE`, `_DISMOUNT`, `_DEATH`, `_IDLE` and the nine `MOTION_HORSE_ATTACK_`, 165 to 169, 193 to 200 and 249) and the two hits' (`MOTION_HIT_A` and `_B`, 175 and 176).
    With the flag `+0xAF44` 1 and a record of the horse `+0xAF46` in one of the three lists (`0x6781D0`, at `0x68C1BF`), the horse's own slot's name is classed in that slot's stead (`0x68C1D8`: `IDLE_` 0, `WALK` and `FWAL` 1, `RUN` 2, `DEFEND` 3, `ATTACK` 4, `CAST` 5) and pushed into the record at hand (`0x68C393`); without the flag such a slot pushes nothing.
    Nothing else reads the flag: no voice, no footstep and no comment asks whether the hero rides.
    So a rider's motions are its horse's, the stand, the walk and the run by what the horse does, whatever the rider's own clip, its strikes from the saddle among them; the mount's clip, which ends before the flag is set, and the dismount's, which starts as it is cleared, push nothing (by the order of the event's posts, docs/re/horses.md, "Mounting", "Getting off and being thrown off").
    What a rider hears by it: the breath of the stand after 15 s on a standing horse, as on foot; no hard breath however long it rides, since the clock of the walk and the run counts the horse's, but the breath is chosen by the hero's own slot's name, which must hold `MOTION_WALK` or `MOTION_RUN` (`0x68D677`, `0x68D73F`, `0x68DB42`) and holds neither on horseback; and its foes weighed by its horse's run as by its own, the followers in the state 4 and none counted fleeing while the horse runs 71 % of the time or more.
    The case does not ask whose record it is: while the hero rides, a creature of the first list in a hit's clip takes the horse's class too.
- **In motion** (`0x68BEA0`): while the hero's motion is a walk (`MOTION_WALK` in its name), `BREATHING` by its type loops twice; every 15 s with none playing, a breathing line by the type (`rand() % 5`); with a value of the record above 0.6 of its `+0xD96` (not read), one in five and more than 20 s, `FOE_ON_THE_RUN` or `ENEMYFLEES` (`rand() % 15`).
- **In the world**, read again 2026-10-27 for #1176 in Ghidra and with capstone, code only (**confirmed** by code unless marked otherwise; none of it heard):
  - The lines by name go through `0x693FE0`: `SOUND_FX_` taken off and the name found (`0x676170`), an unknown one logged (`getSndType: Unknown sndtype`) and silent; a known one stops the line by name that plays and plays in the middle at the voices' volume (`+0x74`) and the sample's own rate (`playSFX`'s factor 0.5), becoming the line by name; it neither tests nor sets the clock `+0xB7E8`.
  - The sound manager keeps a timer for each of these comments (`+0x14`, a map by the event's sub-command), which gains each frame's seconds at the head of its update (`0x69B890`–`0x69B8B3`); `0x691700(key, limit, default, reset)` makes one at `default`, and answers whether it is past `limit`, setting it to 0 when `reset`.
  - Out of the fight (`0x678F80`): no foe engaged at the last update (`+0xD96`), and no record of the manager's first list but the hero's with its flags' bit 0 set and bit 1 clear that lies within 800 and is not in its state 6, or is in its state 1, 3 or 4 at any distance (**hypothesis**: hostile and alive; fighting).
  - `REGIONTOOSTRONG`/`WEAK` (9, `0x30`): the world view's pass `0x6263B0`, as the view's centre sector changes in single play, where the areas of the sector before and the new one differ (`+0xD7` of their information, `0x622D50`): each sector's level `(lowest + highest) / 2` of its `SpawnValues` (`+0xD3`, `+0xD5`, `0x622D70`; 0 without), `L` the hero's: the level before below `L + 5` and the new above it posts 1 (too strong), else the level before above `L − 3` and the new below it posts 2 (too weak); so every crossing of an area's border across the threshold, not once a region.
    Its case (`0x67C32B`): the timer `0x30`, made at 41 s, past 40 s, then 0; no fight's test, no wait; `rand() % 6` over `REGIONTOOSTRONG_0n_<CLASS>` or `REGIONTOOWEAK_0n_<CLASS>`; the Gladiator's too weak roll 0 plays its too strong `01` (`0x67C9F6`), and the Dwarf's too weak `06` is in no table (silent).
  - `REGIONPACIFIED` (9, `0x35`): at the same crossing (`0x6268B5`), the new area pacified and the one before not (the areas' table `0x61D450`, entries of 24 bytes, `0x61DB10`: `+2` above `+3`, which nothing is found to write), with the value 0; and the scripts' `RegionFrei` (124, the walker's case `0x475C70`, docs/re/netscript.md), which sets the entry of its last number to 100 (`0x61D540(N, 1, 100.0, 1)`) and posts 1 where it is then pacified; `0x4AC8A0`–`0x4AC93D` holds the same body, which nothing calls.
    Only the trees' `befriedet_rgN` call `RegionFrei`, as the count `befriedet_rgN` of a region's side quests finished (their `QIS_OnExit`) reaches 2 to 25; their `N` are the scripts' regions (1–25, 110, 111), while the pass looks up the table by the sector's area.
    Its case (`0x67D010`): out of the fight; the timer `0x35`, made at 0, past 40 s, or the value 1; `REGIONPACIFIED01_<CLASS>`; then the timer `0x35` to 0 and `0x30` to 30 s.
  - `APPROACHQLOC` (9, `0x3F`) and `COMEINTOTOWN`/`COMEINTOVILLAGE` (9, `0xCC`) are posted by the test of each frame's step of a walk (`0x593CE0`, from the creatures' update `0x5941A0` at `0x595F92` and `0x59638D`), whether the step changes the walker's cell or not; no other code posts either with immediates.
    The test posts for a walker that this client simulates (`+0x39` the local player) and that is the local hero (an id up to 16) or names him at `+0x1EC` (the horse he rides).
    It runs before the walker is put at the step's place (`0x5FCCB0` at `0x5965CA`) and before the base trigger of the cell it enters runs (`0x597E2C`; docs/re/netscript.md, "Base triggers"), and no later part of that update tests a step again: a step onto a trigger's cell posts as any other step, whether its trigger then runs functions, runs none or teleports.
    One gate skips both posts, the test's returns before them: a walker that does not post (above), a step refused (docs/re/movement.md, "The walk's step into a closed cell"), or no world (`0xAD3560` 0); `APPROACHQLOC` is tested after `COMEINTO*` at the same step, whether that posted or not.
    A trigger skips them only through a refusal: at the walker's first step after a teleport or a change of building or layer (the flag `+0x14` `0x40000000`), onto a cell whose base trigger's name is a key of the map of the triggers' functions (`0xAB44AC`), the key alone asked and nothing run (docs/re/movement.md, "The first step after a placement").
    A teleport tests no step (`sdk_ENGINE_TP`, `0x54D9D0`, calls no `0x593CE0`), so its landing posts nothing; it ends the walker's action and its AI's state (`+0x150`, `+0x152`, `+0xFC` and `+0xFE` set to 0), so the walk that stepped onto a teleporting trigger does not go on at the landing.
    The next test is at the first step of the walker's next walk, from the landing cell: a landing on a settlement's cell posts no `COMEINTO*` 1, the next step's comparison starting from that cell, and `APPROACHQLOC` is tested at that step's place, unless the step is refused as above.
    At a skipped step neither the latch of `APPROACHQLOC` (`0xAD4400`) nor anything of `COMEINTO*` is written: `COMEINTO*` keeps no state, each test comparing the walker's cell at the call (`+0x18`, which a refused step leaves as it was) with the step's cell, so the next step compares from the cell the walker stands in.
    `APPROACHQLOC`: the hero's point within ±1,500 world units on both axes of the compass cell of the quest log's newest main quest, else of its newest side quest, posts once until it is near neither (a latch of the entry's index, `0xAD4400`; the log's first entry posts at every step); the case (`0x67D1D0`) out of the fight, its timer past 180 s and then one in four, every such post setting the timer to 0, `rand() % 6` over `APPROACHQLOC0n_<CLASS>`, waiting for silence (`+0xB7E0` −1) and for the id, then the clock to 0 and the id waiting 60 s (#1091); in a fight the post is lost, the timer kept (read again 2026-10-30, #1563).
    The compass cell is the log entry's cell (`+0x18`, `+0x1C`, read by `0x497540`: its centre, (cell + 0.5) · 53.66563 on each axis, truncated) of the local player's newest main quest, else of its newest side quest (`0x49DA80`, `0x49DA50`) (**confirmed** by code).
    For a compass of `QuestKompassObj` that cell follows its object (**confirmed** by code): the taskbar's compass resolves these two entries' markers at each frame it draws (`0x6E3F70` from `0x6E3D10`), and the resolve writes the object's cell into the entry at each call (`0x4A5E4D`; docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)").
    So the step measures from the object's cell of the last frame drawn.
    Where the object stands in a hidden sector and the hero outside, the cell is the way in's instead (`0x4A61A1`), as for the map's icons; where no frame resolves the entry, the cell stays as last written, at first the object's cell as `QuestKompassObj` or the quest's entry resolved it (`0x4A6450`).
    The step does not ask the entry's state: a newest entry of a state from 100, which the markers no longer resolve (**hypothesis**: a quest finished), keeps posting at its last cell.
    `COMEINTO*`: entering a cell of the settlement's flag (`+0x1E` bit 1, docs/02 §5.2) from one without posts 1, leaving one 0, nothing in a sector of the kind 4 (`0x622E20`: a dungeon, docs/re/daynight.md, "The light"); a town is not told from a village.
    Its case (`0x67F779`): out of the fight; `0x691700(0xCC, 300, 41, 1)`; then only the value 1: `rand() % 12` over the six `COMEINTOTOWN_0n_<CLASS>` and the six `COMEINTOVILLAGE_0n_<CLASS>` (the Wood Elf, without `VILLAGE_05`, says `04` for the rolls 9 and 10), waiting for silence and for the id, the clock to 0, the id waiting 60 s.
  - `GETNQ` (9, `0x40`): the quest's entry (`0x46C160`) posts it after the log's entry and before the flag 4 and its `QIS_OnEnter`, only with the local hero in its AI state 10 (the talk) and a quest above 1, the value 1 for a main quest and 2 for a side quest (100 and above), with the hero's type; its case (`0x67D5CA`) plays nothing for 1, and for a side quest `rand() % 11` over `GETNQ<CLASS>01`–`11`; no timer, no fight's test, no wait.
    A talk's function runs with the hero in the talk, and so does a button's: the click hides the window and calls `0x499DA0`, which sends every hero the talks' end (the event `0x10C`, whose branch of the creature's handler, `0x5304EE`, sets the talk action's step to 2 and writes no AI state) and runs the button's function at once (`0x499E71`; read again 2026-10-27 for #1250, **hypothesis** that nothing else writes `+0xFC` meanwhile).
    The side quests are entered by their dialogues' buttons' functions, 210 of the Seraphim's 221 campaign side quests; the compiler's `SelfTriggerQuest<n>` never run in the release (docs/re/netscript.md, "The talks' binds and `SelfTriggerQuest<n>`").
  - `REJECTNQ`: the scripts' `RejectQuest` (126, `0x47603D`) reads its operands, ignores them and calls `0x696060`: with the manager's word `+0x82` not 0 (`SOUNDQUALITY`, "The quality" above), `rand() % 11` over `REJECTNQ<CLASS>01`–`11` for the classes 1 to 7 (the Dwarf and the Daemon, whose lines the table holds, say nothing); no timer, no fight's test, no wait.
  - `CANCELMYIDLE` (9, `0x100`): the stats manager's clock of the play (`cStatsManager`, `0x424A60`, each frame while a flag is 0 and the local hero exists; **hypothesis**: not paused) posts it once it runs more than 120 s past a stamp, which it then sets anew, and which every input sets (`0x423FD0`: the engine's events of the kinds 1 to 4 and two input handlers; **hypothesis**: the keys and the mouse); so the hero speaks after 120 s without the player's input and every 120 s after; its case (`0x67FE17`) `rand() % 14` over `CANCELMYIDLE_nn_<CLASS>`, the Seraphim's `04` in no table (silent); no fight's test, no wait.
  - `STARTUP_DWARF`/`DEMON` (9, `0x44`): the choice of the hero's introductions (`0x70F9CA`, docs/re/menus.md), which `choice` plays.
- **About items** (#1088): `CM_NOCOMBO`, `CM_WRONGITEM`, `CM_CANTUNMERGEITEMS` (8, 1, 2, 4), which the handler plays (`0x680F80`–`0x680FCC`) but no code posts: neither an immediate nor a register's second argument of `0x6770E0` with the first 8 (scans of `Sacred.exe`, 2026-11-02, #1672; the immediate ones post 8, 3, 16 and 17 alone), so the three never sound; `CANTCARRYMORE` (8, 3, read 2026-10-28 for #1324): the comments' timer 3, made at 2.1 s, past 2.0 s (`0x691610`), then `rand() % 11` over `CANTCARRYMORE01`–`11_<CLASS>` by name and the timer set to 0, no test of the fight, the Dwarf's `10` and `11` in no table (silent); `NOTMYITEM` (9, 4 or 6, one of 6), `NOTMYITEMLVL` (9, 7 or 8, one of 7) from the inventory's window (`0x6B6690`, `0x6E1BC0`); `NOARMOR<kind>` and `NOWEAPON<kind>` (9, `0xCA`, `0xCB`, the kind 1 normal, 2 fire, 3 magic, 4 poison) from the strike's code (`0x56DE0C`, `0x56DF73`), at most once in 400 s.
  Read 2026-11-01 (#1673, by code): the strike's resolution (`0x56B130`) posts `NOARMOR` where the defender is the local hero and the strike's whole damage `T` (after the bloodlust) is not 0, `NOWEAPON` where the attacker is the local hero and `T` stays below an eighth of the defender's most health (`0x549460(1)`); the kind is the first whose test holds of each kind's damage that came through `c_k` (the hint's words), as rolled `d_k` and the defender's resistance `r_k`: the normal where `c₀ ≠ 0` and `T − c₀ < c₀/2`, the fire where `c₁ ≠ 0` and `2·c₁ > c₀`, the magic and the poison where `c₂` or `c₃ ≠ 0` and `3·c₁ > c₀` (the fire, not their own, as the code reads), each for `NOARMOR` where `d_k ≥ r_k`, for `NOWEAPON` where `d₀ < r₀` or for the other kinds `d_k ≤ r_k`.
  Their cases (`0x67F38B`, `0x67EF8C`) take the comments' clock `+0xB7E8`: below 400 s (the double at `0x891A50`) the event is lost, else the line `NOARMOR<NORMAL|FIRE|MAGIC|POISON>_<CLASS>` or `NOWEAPON…` by name (`0x693FE0`), one a class, no roll, no test of the fight, and the clock set to 0, line or not.
  **Seen** in the original (#1673, a probe at `0x56DE0C`): a goblin of level 40 striking the Seraphim of level 15 posted `NOARMOR` at its strikes of 93 and 96, not at those of 88 and 81.
- **Found in no code** (no string, no constant): `QUESTSOLVED`, `COMBATBREATH`, `HIT_BY_FOE`, `IDLE_BREATH`, `COMBATSPE`, `REGIONFIRE`/`MAGIC`/`NORMAL`/`POISON`/`UNDEAD`, `NOWEAPONUNDEAD`, `NOTMYHORDE`, `CHARACTER` (**hypothesis**: unused, or named by the scripts' `PlaySound`).
- The companions: a click on a hireling of the type 361 or on one of nine named companions (by the creature's name, `0x672BA0`) plays one of its four click lines, one in four, when no line plays (9, `0x5C`, from the mouse handler `0x6172C0`; this corrects docs/re/items.md's hypothesis of a click's sound); a hireling's equipment (8, `0x10`, from `0x6D6760`) plays its remark by its type (77, 83, 224, 322, 323, 361) and the event's value, below 41 or from 70, which tells how the item given compares with the hands' old items, not a health's share (docs/re/ai.md, "A hireling's hands").
  Read 2026-11-02 (#1733, by code): the case of (8, `0x10`) rolls `rand() % 4` first (at `0x681B9B`); then for a value below 41 one of four lines of an item worse, from 70 one of four of an item better, between them none; by the key of the hireling's name that the event carries (`sdk_REFKEY`, `0x44A1C0`: its `CreateNPC` name's number, else its type), the four sound ids in a row from the first:

  | Key | Worse | Better |
  |---|---|---|
  | 77 | 19243 | 19271 |
  | 83 | 19267 | 19295 |
  | 224 | 20842 | 20846 |
  | 322 | 19259 | 19287 |
  | 323 | 19251 | 19279 |
  | 361 | 20704 | 20708 |
  | 368 | 20781 | 20785 |
  | 677 to 679 | 19247 | 19275 |
  | 697 | 19255 | 19283 |
  | 699 | 19263 | 19291 |

  Another key says nothing.
  The line plays only while no line by name plays (`+0xB7E0` −1), by its sound's name (`0x6761C0`, then `0x693FE0`, at the hero as the other comments), and sets the comments' clock `+0xB7E8` and `+0xB7EC` to 0.
  The switch of the event 8 has the cases 1 to 4 and `0x10` alone, so a hireling's refusal (8, `0x11`) plays nothing, and no code names a `*_EQUIPINVALID*` line (**hypothesis**: unused).
  Read 2026-11-01 (#1674, by code): the case of (9, `0x5C`) (`0x67E645`) returns at once while a line by name plays (`0x67E691`), before its roll of one in four; it names the line by the creature's type first, 361 `GARGADUKNQ`, 368 `PRUTUKNQ` and 224 `VILYANQ` (`SOUND_FX_<stem>_HIRELING_ONCLICK01` to `04`), else by its name's text, whose beginning it compares with nine names in turn, each by `basic_string::compare(0, n, name)` with `n` the name's length (`0x691460`, from `0x67E83F`: 14, 8, 7, 10, 6, 6, 9, 11 and 6 characters; **confirmed** by code 2026-11-17, #2860), so that a longer name that begins with one speaks too, as the Wood Elf's companion's of the keys 17443 and 17459, whose name is longer than the six characters compared (`SOUND_FX_SFX_CLICKMYSH<stem>_1` to `_4`; Wilbur's first is `SFX_CLICKMYSH_WILBUR_1`, which no sample has, his sample being `SFX_CLICKMYSHWILBUR_1`, so that it never plays).
  Two of the nine names are German, "Novizin" and "Prinz Valor", and match no text of the English `global.res`.
  The other seven names are the beginnings of the texts of the keys 699, 697, 17442, 17443, 77, 323 and 83 of `global.res`, as many characters as each name holds.
  The mouse handler `0x6172C0` posts the event (at `0x617536`) at a press of the left or the right button in the world, for whatever object its pick finds under the cursor, before the press does anything else (**confirmed** by code):
  - the engine's handler of its events (`0x618090`) hands it a press (the event's kind 2) of the left button where neither of the interface's handlers takes it and the cursor is not over the interface, and of the right button where neither handler takes it; the other buttons open the overview map or zoom, and a release, a move or a key posts nothing;
  - the handler returns at once while the engine's flag `+0x54` bit `0x4000` is set (its events `0x0C` and `0x13` of the subtypes 1 and 2, `0x6132E0`, `0x613370`) or the cinema bit of `0xAB73DC` is (`0x6172ED`; docs/re/netscript.md, "The other kinds, the waits and the cinema"), and does nothing without a controlled creature (`+0x13C`);
  - it asks the event's kind (the call at `0x617411`, tested at `0x617414`) and goes on for a press alone;
  - it picks the object under the cursor (`0x626C50` at `0x6174FB`) and, where the object exists, posts (9, `0x5C`) with its type (`+0x10`) and the key of its name (`sdk_REFKEY`, `0x44A1C0`).
  The pick takes the objects whose screen rectangles of the last frame drawn hold the cursor, every creature drawn among them (`0x62E410`, its list `+0x96B30` copied to `+0x96B24` at the render, `0x631CEB`), each of a class from 0 to 3 that it answers to the query 1: a creature 0 where it lives and is hostile to the hero, else 3 (`0x55D260`), and an entry whose id has its top bit set 2.
  Of the first class that holds one in the order 0, 1, 2, 3, with Alt held 2, 1, 0, 3 (`0x95F934`, `0x95F944`), it takes the object whose rectangle's centre lies nearest the cursor.
  So nothing of a dialogue, a hiring or a type, nor the creature's life, is asked before the post; the case of (9, `0x5C`) alone tells who speaks, by the type and the name's key, so that a companion speaks at a left or a right press on it, unless the cursor lies in a living foe's rectangle too, or in one of the classes 1 and 2.
  **Seen** in the original (a trace of the event): a click on quest 1's novice, who has a dialogue, posted the event.
  **Seen**: a click on a creature of the type 361 spawned without a dialogue picked it, posted the event and reached its case (`0x67E645`); clicks where a 361 and a hostile goblin warrior 76 stood on one cell picked the goblin and posted for it; a click on the water picked nothing and posted nothing (docs/re/evidence/sound.md, "A click on a 361, alone and under a goblin").

#### Scripts and notices

Read again 2026-10-27 for #1243 in Ghidra and with capstone, code only (**confirmed** by code unless marked otherwise; none of it heard).
`PlayMusic`, `PlayJingle`, `SetScriptSoundControle` and `ExitQuest` call the local sound manager directly (`0x6770E0`, its singleton), no event and no message of the network.

- **`PlayMusic`** (127, `0x4ADAA0`): its first name (`0x01`) gets `SOUND_FX_` put before it unless its first eight characters are `SOUND_FX` (`0x85AA60`), and is found in the client's sound table case aside (`0x676170`, `_stricmp`); an unknown name plays nothing (the log's `getSndType: Unknown sndtype`).
  Of its numbers (`0x0B`) the first goes to a register that nothing reads and the second, 0 when there is none, would choose `cMSS::playMusic`'s second argument (`0x4ADD24`), so that every `PlayMusic` of the release, each of one number, crossfades: `playMusic(id, 0, 1)`.
  The crossfade is the alternation's ("The peace stream's alternation" above): over 7 s on the pair of streams, looping, at the effects' volume for an `ATMO` name and the music's for the rest, the same id already playing left alone, the stream's phase `+0x698` unchanged; the third argument 1 passes the scripts' control.
  The second argument 1 would stop the current track at once and start the new one at its level, looping, never resumed, the path of the fights' music (`0x696027`).
- **`PlayJingle`** (128, `0x4ADD60`): the same name, its numbers not read, played once on the once-stream, `0x694FE0(id, 1, 1)`: forced, and passing the control.
  It stops whatever plays on the once-stream at once (another jingle, the death's music, a fanfare) and plays at the music's volume, once; it never lowers nor pauses the peace stream, and nothing follows its end (`0x679260` only tells whether it plays).
  In the music's phase or under a fight's music, a jingle other than the fanfares `0x198D`–`0x198F` first ends the fight's music (`0x697710`) and, in the music's phase, sets the alternation's timer to 200 s (`0x6952B8`–`0x695318`), so that the stream crossfades to the ambient loop at the next frame and the music comes back 180 s later by day; in the ambient phase it plays over the loop.
- **`SetScriptSoundControle`** (129, `0x6791C0`) takes its last number (0 without one), whose low 16 bits other than 0 set the control `+0x6B1`, and always sets the control's lapse `+0xB7C8` to 300 s.
  With 1, unless the region's music is `ATMOSPOT_ARENA_INDOOR`, it ends a fight's music (`+0xAF4A`, `0x697710`) and, in the music's phase, sets the alternation's timer to 200 s.
  With 0, unless the indoor arena, it gives the stream back: a crossfade to the region's music `+0x692` in the music's phase, else to the place's ambient loop (`0x696A90`); either nothing where it plays already.
  While the control holds, `playMusic` refuses every call without its third argument (`0x694616`: the region's music, both switches of the alternation, the ambient loops of `0x696A90`, the end of a fight's music, the fight's music itself), `0x694FE0` every call without its own (`0x695045`: the death's music, the fights' jingles, the quest's fanfare), and the fight's music does not start (`0x695EEF`); the region's event still keeps its music in `+0x692` and starts the spot loops (`0x6824AF`).
  The alternation's timer counts on, and a switch that fails is tried again at each frame; the dusk's and the night's requests still set it to 200 s.
  Each update takes the frame's time off the lapse while the control holds, at any hour, and at 0 clears the control and nothing else (`0x69B85C`–`0x69B889`): the control ends 300 s after the last `SetScriptSoundControle`, the stream given back by the next switch.
  The only other writers of `+0x6B1` are the manager's constructor and its reset (`0x676494`, `0x676EA8`; the reset sets the lapse to 500 s).
- **In the scripts** (`play_music { _01, _0B }`, `play_jingle { _01 }`, `set_script_sound_controle { _0B }` in the converted trees, 204, 99 and 329 of them, the campaign's `netscriptcamp` and its eight copies holding most): the campaign's 20 `PlayMusic` name 13 ambient loops (`ATMO_DUNGEON`, `ATMO_ICE`, `ATMO_WOOD`, `ATMO_VULCANO`) and 7 musics of the main quests' scenes, two of them names no table holds (`SOUND_FX_MusicEnterKhoradnur`, `MusicFightGiantSpider`: silent); its 11 `PlayJingle` the meetings of the main quests 42, 43, 53, 54 and 74, the elements' jingles of the quests 61 and 67 and two of the quests 71 and 74.
  A `PlayMusic` comes under a control, mostly `(1)`, `PlayMusic`, `PlayJingle`, `(0)` in one function; the temples of the elements take the stream at their entry and give it back by a timer after the element's jingle, the giant spider's cave and Malorka's arena at their entry and their exit or win; a few controls are given back only by a later quest's dialogue, which the lapse likely comes before (**hypothesis**).
  So in the music's phase a scene that sets and clears the control ends on the ambient loop, the timer past 180 s, the music coming back 180 s later by day.
- **`ExitQuest` and `LoseQuest`** (`0x46CBE0`, with its flag of the exit 1 for `ExitQuest` and 0 for `LoseQuest`, `0x47599A`, `0x475976`) post (9, `0x42`) and (9, `0x43`) with the value `quest < 100` (1 for the main quests) as the first thing they do (`0x46CC4D`), before they test the quest's flags and run its section: the post comes whatever the flags, once `0x48EE20` finds the quest (docs/re/netscript.md, "Quests").
  (9, `0x42`) with the value 0 (`0x67E3D5`) rolls `rand() % 3` and plays `JINGLE_FANFARE01` for 0 and 1, `JINGLE_FANFARE02` for 2 (`03` never), once on the once-stream, `0x694FE0(id, 1, 0)`: forced, but refused under the scripts' control; the fanfares neither end a fight's music nor turn the stream, which plays on under them; (9, `0x43`) plays nothing.
  Before it, in the music's phase or under a fight's music, it asks the music to fall to half over 0.5 s (`0x6792A0(0.5, 0.5)`) and sets `+0xB7D8` to 5 s, after which the update asks it back to its level over 5 s (`0x6792A0(5.0, 1.0)`); `0x6794C0` moves the streams' volumes linearly, but ends a ramp once both its rates are at most 0.001, so that a fall (a rate below 0) stops after its first frame: the music drops by its level times a frame's time and comes back (docs/decisions/sound.md, "Music kept under a fanfare").
  The hero's lines by name call the same pair (`0x69428C`, `0x693460`, `0x693480`).
- `InfoPlayer` (`0x4AE350`): the modes 0 and 1 post (9, `0xC8`) and (9, `0xC9`), which play nothing, so docs/re/netscript.md's "plays the interface's sound 200, 201" reads an event's sub-command as a sound; the mode 2 also plays 7009 through the music once (`0x694FE0(0x1B61, 0, 0)`), an id without a music file (**hypothesis**: silent); the mode 3 plays `UI_CLICK01` (7000) in the middle (`playSFX(7000, 1, 0.5, …)`), with or without a text; of the converted trees only the add-on's side quest 7618 has the mode 3, as it is entered.

#### The interface (#1087, #1088)

(14, 2) when the manager's state (`+0x698`) is not 0, 1 or 4: the window 1 `UI_INV_OPEN01` or `CLOSE01` (7111, 7112) by its value 1 or 0; 2, 3, 4, 11, 16, 24, 64 `UI_CLICK01`; 8 `UI_QUESTBOOK_CLOSE01` (7104); 9, 10 `UI_QUESTBOOK_TURN01` (7106); 30 the smith's (7108); 31 the trader's (7109); 32–34 the combo master's (7110); all in the middle.
The buttons' class `0x72B560` plays its own sound (`+0x18`), `0x7172F0` `UI_CLICK01`; (9, `0x46`) `UI_COMPASSPOINTER` (7027) in the game's states 2 and 3.
(14, 1), which the main menu's credits post with the value 1 as they show and 0 as they end (`0x711DA0`, `0x7125B0`, `0x7128D0`), plays nothing: the handler's kind 14 acts on the sub-kind 2 alone (`0x67A7A0`; docs/re/menus.md, "The credits").
The posts with their window's number as an immediate (`push N; push 2; push 0xE; call 0x6770E0`, a scan of `Sacred.exe`, 2026-11-02): 1 the items page's show (`0x6C00F0`, always the value 0), 2 the spells page's (`0x6C1E60`, the value 1), 3 the combos page's (`0x6BF3F0`, the value 0), 8, 9 and 10 the quest book's, 16 the menu over a game's show and hide (`cUI_EscMenu`, `0x6BB6C0`), 24 the town stash's window's (`cUI_Chest`, `0x6ACD80`), 30 the smith's, 31 the merchant's, 32 the master's, 34 its exchange page's (`cUI_MasterLotto`); no immediate posts 4, 11 or 64 (the master's combos page's 33 is posted otherwise).
**Seen** 2026-11-02 (#1767) in the original under its driver, muted, with `playSFX` (`0x693510`) and `0x6770E0` traced, the hero the Seraphim at the start:
- `I` or the bar's inventory button showing the inventory's windows: (1, 0), (2, 1), (3, 0), (1, 0), (1, 0), that is 7112, 7000, 7000, 7112, 7112 in one frame (the tab sheet's pages shown in turn, then the items page selected by `0x729940(0)`); the button's own 7000 before them; the windows hidden by `I`, Esc, the world map or the statistics window's close button: nothing but that button's own 7000.
- A tab: the items page's 7112, the spells' and the combos' 7000.
- The bar's buttons: the inventory's, the options', the map's, the book's and the collect's each their own 7000 as pressed; the keys none.
- The menu over a game: (16, 1) and 7000 as it shows; nothing as it hides, the pause still holding the manager's state.
- The town stash: (24, 1), 7000, then the inventory's (1, 0), (2, 1), (3, 0), (1, 0) as it opens; (24, 0), 7000 as the inventory hides with it.
- The quest book: (8, 1) 7104 and (10, 0) 7106 twice as it shows, by its key or its button; (8, 1) 7104 as it hides; the inventory hiding under it in silence, and over it (3, 0), (1, 0), (8, 1), (1, 0).
- The world map shows and hides with no event, the inventory hiding under it in silence.
The windows that post them: the inventory's show 1, the spells page's 2 (`0x6C1E60`), the combos page's 3 (`0x6BF3F0`), the smith's 30 (`0x6A41F0`), the merchant's 31 (docs/re/trade.md), the combat master's 32 (`0x6D1360`) and its COMBO page's 33 (`0x6D24A0`).
The smith's show selects the items page as well (its event `0x32` of `UI_TABSHEET_INVENTORY`), whose 7112 comes before its 7108, and its work plays 7108 again (**seen**, docs/re/blacksmith.md); the merchant's show (`0x6DAC77`) sends the tab sheet nothing (the pushes of the tab sheet's name in `Sacred.exe`: the smith's show's `0x6A424D`, `0x6C64F7`, four in the combat master's code from `0x6D24F5` to `0x6D2CBA`, and `0x6D5699` in the exchange page's show beside its (14, 2, `0x22`)).
The buttons' own sounds (read 2026-11-03 for #1671, **confirmed** by code and in the running original): a `cUI_Button2`'s sound `+0x18` is the first of the control's sounds (`0x731C90` sets `+0x18 + 4n`), which both of the class's makers set to `UI_CLICK01` (`0x72A95C`, `0x72AA63`), and which no other call of `0x731C90` and no store of an immediate at `+0x18` in the interface's code changes (a byte scan), so every such button clicks as the left button presses it (`0x72B560`, the control's flag 4).
  The windows that make them (the callers of `0x72A8F0` and `0x72A9E0`): the taskbar's five, the statistics window's two, the quest book's two, the equipment's, the inventory's, the menu over a game's, the world map's two, the busy dialog's, and out of a game the main menu's, the saves', the combo boxes', the network's windows' and two makers of no class's name (`0x710270`, `0x718CA0`).
  **Seen** with the driver in a Gladiator's game, `playSFX` traced: `UI_CLICK01` from the inventory's sort button, the statistics window's header bar at either end, the world map's pin and close buttons, the busy dialog's OK (the key P's pause) and Cancel (the quit's); nothing of their own from the quest book's close button (its 7104 alone) and page arrow (its 7106), the equipment's weapon handle, or the menu over a game's entries.
  Out of a game, seen the same way: the options window's Cancel clicks; the main menu's entries, the choice of the hero's Back and its difficulty's drop-down button play nothing of their own.
  The combat master's pages make no button: the controls of its COMBO and EXCHANGE pages are statics (`cUI_Static2`), whose event handler (`0x753A80`) answers nothing, and neither page's input plays a sound, so that none of them clicks; the COMBO page's presses sound only by the inventory's pages they select (read 2026-11-22 for #3118, **confirmed** by code and **seen**; docs/re/arts.md, "The combat master").
`UI_ELEMENT_*_SFX` (7021–7026), `MUSIC_MENU`, `MUSIC_DEMON_ENDFIGHT`, `JINGLE_MAINQUEST_DONE*`, `SPELL_BLITZSCHLAG`, `SPELL_KUGELBLITZ`, `SPELL_MORPHING`, `SPELL_SHIELD_LOOP`, `TORCH_LOOP01`, `VERRUECKTER_SFX`, `LITTLETHROW_01` (but by its profile 504) and `GLYPHEN`/`HOELLENTOR`/`FLAMME_SFX` (220–222) are played by no call found.
