# Sound: music, atmosphere and the ground

Read from the GOG `Sacred.exe` 2.28.
The formats are in [docs/02 §10](../02-data-formats.md#10-sound-music-video), the natures of the cells in [docs/02 §5.2](../02-data-formats.md#52-a-sector-in-sectorswldx-the-32-b-floor-cell).
Status: **confirmed** on the code unless marked otherwise.
Implemented in `opensacred-convert` (`idle_noises`, `voices`), `opensacred-data` (`tables`, `world`), `opensacred-formats` (`type_names`, `voices`, `world`), `opensacred-game` (`ambience`, `arrows`, `art_sounds`, `atmosphere`, `choice`, `compass`, `creature_casts`, `drops`, `fight`, `fx_loops`, `held`, `hums`, `inventory`, `making/magic`, `music`, `pickup`, `quest_book`, `remarks`, `scripts`, `sectors`, `settings`, `sfx`, `sound`, `spells`, `spells/acting`, `statistics`, `steps`, `tables`, `voices`, `volumes`, `waterfalls`) and `opensacred-rules` (`music`, `quests`) (generated from the code's citations of this note).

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

**Seen**: docs/re/evidence/sound.md, "The fight's sounds traced at the Seraphim's start".

**The voices.**
A creature speaks through `0x6852B0` (`this` the sound manager `0x6770E0()`; the creature's type `+0x3B0`, its id `+0xC`, the group, a special: 0 a line of the profile, 1 a cast's line, 2 an "unconscious" line, both of fixed ids).

- The type picks a case by a byte table at `0x68BBD0` (the types 1 to 714, the index type − 1) and the jump table at `0x68B9F8`: 118 cases, `0x75` no voice; 328 types have another case, of which the cases `0x49`, `0x4A`, `0x67` and `0x6A` (six types) name the profile 0, so that 322 types speak; `Creature.pak` has no part in it.
- Each case names the profile, a roll `rand() % N` (the line on 0, one in 1 to 7; `DEATH`, group 7, forced in every case that speaks) and a wait of 1, 1.5, 2, 3, 4, 5, 10 or 20 s (1 s by default, 10 s for the cases that end the switch).
  The wait is kept per sound id, not per creature: a table of 128 entries at `+0xAF88` (`0x679170` tests it, `0x679120` records it).
- The heroes take one of two profiles at random at each call: the Seraphim 1008 or 1009, the Gladiator 1002/1003, the Mage 1006/1007, the Dark Elf 1000/1001, the Wood Elf 1004/1005, the Vampiress 1010/1011 (her case names 1012 too, for her night form, below), the Dwarf 1013/1014, the Daemon 1015/1016; one in four, 10 s.
  Their profiles fill the groups 1 to 3 alone.
- **Seen**: each of the 118 cases returns the same profile, roll (one in 1 to 7, with `DEATH` forced in every speaking case), wait (1, 1.5, 2, 3, 4, 5, 10 or 20 s) and special fixed ids (23 types) across all its types (docs/re/evidence/sound.md, "The voice function checked for every creature type").
- The start's creatures: the goblin warrior 76 2031 (one in four, the death always, 5 s), the thief 313 2023 (`ATTACK` one in seven, the others one in five, the death always, 10 s), the black magician 271 2033 (one in four, 10 s), the novice 677 2055 (one in four, 10 s) and the boss 689 2026 (one in four, 10 s).
  Case `0x53` (`0x68B24A`–`0x68B29F`, types 269–271) clears the sound id to 0 on special 1 (`0x68B28E`) and returns silently at `0x68A768` without cast lines.
  Among animals, the bears 536–538, 591 and 600 take 2009 (one in two, 1 s), the wolves 512, 567–571, 573–588 and 599 take 2014 (one in two, 1 s) and the boars 543 and 545 take 2004 (always, 1 s); the rabbits 516, 592 and 593, the pigs, chickens, cows and horses have none.

The groups are passed by eight calls:

| Group | When | Where |
|---|---|---|
| 1 `ATTACK` | a melee strike's start, the attack action's sub-state 0; every bow or crossbow arrow release (`0x4DCB80` case 1, including held or chained shots; never guns or bolts) | `0x4E52D1`, `0x4DF06C` |
| 2 `NORMALHIT` | a hit that did damage, the event 5's handler after `0x56B130` | `0x532161` |
| 3 `CRITICALHIT` | such a hit when the target's sound record's `+0x2C` is below 26 (its health in per cent, "The hero's comments" below) | `0x532161` |
| 7 `DEATH` | death, without the roll, stopping the creature's line | `0x536389`, `0x533504` |
| specials | a cast, the unconscious | `0x51D438`; `0x53EAD1`, `0x56E428` |

`APPROACH`, `FOLLOW`, `FOLLOW_HEROFLEE` and `FLEE` are passed by no call of the fight; the sound manager's update passes them, by the creature's state, as its idle noises ("The idle noises" below).
A line plays only when its id waits for nothing (groups 1, 2), when the record's `+0x34` is 0 (3), and always (7); while the creature speaks (`0x678AF0`) the groups 0, 1, 4–6 and 3 give way, a normal hit stops the line and plays, a death always plays; one sample a creature (`0x678980`).
`playSFX` (`0x693510`) plays a voice at its place's volume and at a rate of `0.45 + (rand() % 10) / 90 + 0.5` times its sample's, 0.95 to 1.05: its third argument is a factor of the rate, not a volume, the sample's rate times the argument + 0.5 (**confirmed**, docs/re/menus.md, "The sound").
It uses 28 channels and sets `AIL_set_3D_sample_distances` (100 and 10.1, then by the place's factor `f`, `f` × 100 and `f` × 0.3 + 10, "A sound's place" below; the units' scale not read).

- **Seen**: chained strikes start in sub-state 1 without calling `ATTACK`, and fight samples take the 2D `AIL_start_sample` path when `+0x80` is 0 (docs/re/evidence/sound.md, "Chained strikes' voices and 2D playback in the fight").

**The line of one that falls unconscious** (the special 2; **confirmed**, **seen** in docs/re/evidence/sound.md, "Sharifa falling unconscious as a hired follower").

- **Who asks it.**
  Two calls, each with the group 0 and the fallen creature's own type (`+0x10`) and id (`+0xC`).
  - The AI's dying state (`0x53E7C0`, the block `0x53E9FA`–`0x53EAD1`), once, at its first run for a death (its sub-state `+0xFE` 0), after the death's function of the scripts has run and left the health below 1.
    It runs for a creature whose master (`+0x251`) is a player, an id of 1 to 16, and that the scripts keep to rise again (`+0x2B7` bit 8, the tag `0x6B` above 0 of `SetNPCState` and `CreateNPC`, docs/re/ai.md, "The scripts' hired followers").
    Before the line it makes an object 874 (`FX_KNOCKOUT`) at the follower's place and sends it FX event `0x62` of the follower's id, `+0x38` 20,000 and `+0x3C` white (`0x53EA1E`–`0x53EAB3`).
    Those white butterflies circle its head for 20 s, the time after which it rises (`0x53FBDC`), as a player's knock-down's circle 6 s (docs/re/effects.md, "The butterflies over a head"); the line is asked whether the object was made or not.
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
- **Seen**: on a lethal hit taking Sharifa (697) from 5 to 0, group 2 (`NORMALHIT`, line 20171) started before the dying state's special 2 (`20170`), which overlapped it because peaceful creatures of the second list never count as speaking (docs/re/evidence/sound.md, "Sharifa falling unconscious as a hired follower").

**The weapons.**

- **Their calls** (**confirmed**, **seen** in docs/re/evidence/sound.md, "Weapon calls, rates, volumes and plain arrow hits"): each sound of this list is one call `playSFX(id, 0, r, 0.5, 1, object, 1.0, 0, 0)`, so no channel is taken where none is free, with rate factor `r`, pan 0.5 (ignored for a placed sound), placed at an object at factor 1, and no loop.
  A weapon's number, 0.5 or the swing's `(0.975 + (rand() % 5) / 90) × 0.5`, is that `r`, `playSFX`'s third argument, not a volume share: the sample plays at its own rate times `r + 0.5` (`0x693E64`–`0x693E7F`), so at its own rate for `r = 0.5`.
  Its volume is its place's volume times the effects' level `+0x78`, held to 0…1 (`0x693D0D`–`0x693E40`), as every placed sample ("A sound's place" below, "`playSFX`'s part").
  Nothing in these paths scales the volume besides: the picks `0x4261D0` and `0x425EC0` answer a sound's id alone, each caller drops the channel that `playSFX` answers, and the update's tail sets the channel again to its place's volume at the factor 1 times `+0x78` (`0x6A006E`–`0x6A009E`).
- **The swing** (`WOOSH`, group 5): sound event (5, 2) of `0x67A7A0`, with six values after its type and sub-command: the striker's side (`+0x1F0`), held weapon class (`0x546F80(0)`), an unread third (hit kind at hit post, 0 at start post), a fourth, the striker's id, and attack speed.
  Attack speed comes from stats getter `0x584FE0`, a whole number up to 220 (docs/re/fight.md, "An NPC's attack, defence and damage").
  Two calls post it (**confirmed**; **seen** in docs/re/evidence/sound.md, "Weapon swings in the air and within reach").
  **At a hit within reach** (`0x4EA6FD`, in `0x4EA3F0`, after the event 5 is sent to the target), with the fourth value 0, once for each hit of a strike: twice for a strike of two hits, as two weapons' is (docs/re/fight.md, "Melee: the AI's state 4").
  `0x4EA3F0` comes to the post only for a target that is a creature alive (`0x549460(2)`) on the striker's own level (`+0x24`) without `+0x14` bit `0x10`, and the hit's test `0x4EA1F0` calls it only within its reach, the distance `0x5370B0` answering 32,000 for an id that names no object.
  So a strike without a target, or one whose target stands out of reach, swings nothing at its hit moments.
  **At a strike's start without a target** (`0x4E52B7`), with fourth value 6: in the attack action (`0x4E4CF0`, action 3, called only by creatures' update `0x5375C0` at `0x539952`), sub-state 0 (where an unchained strike begins).
  It posts right after asking its clip (`0x593320` at `0x4E526C`) and before `ATTACK` (`0x4E52D1`), when action target id `+0x158` names no object (`0x5FE000`, tested at `0x4E5271`).
  The sub-state strikes without a target only for a creature of the heroes' class (`0x426650`), or for another whose action holds the mark `0x6F` at `+0x164`: without a target its test of a strike nearer than `R − 15` takes the distance 0, and any other is sent back to its AI's state 4 (`0x4E55F8`, `0x4E51FD`–`0x4E5226`, `0x4E6303`; docs/re/fight.md, "Stepping off its target").
  The mark's one store is the melee's sub-state 2's, as a creature that stands strikes at a target nearer than `R − 15` (`0x4E49A7`).
  So it is the swing of the hero's strike in the air, a click on the ground with Ctrl held (docs/re/fight.md, "The hero's attack"), once, at the strike's start; a strike at a target posts none at its start, the hero's or a creature's, and a creature's start without a target is not seen (**hypothesis**: only where its target is gone between its AI's step and its action's).
  The action's next post, at every start in the sub-state 0, with a target or without, of the sub-command 0 with the side, the class, the id and the attack speed (`0x4E5316`), plays nothing: the handler leaves the event 5's sub-command 0 (`0x682654`–`0x68265D`).
  The handler's case (`0x68266C`–`0x6828DB`, the jump table `0x6851AC`) rolls `w = 0.975 + (rand() % 5) / 90` (the floats `0x896208` and `0x891AFC`), does nothing for a side outside 0 to 16 or a class above 10, and plays group 5 (`0x4261D0(profile, 5)`) at the striker via `playSFX(id, 0, w × 0.5, 0.5, 1, the striker, 1.0, 0, 0)`.
  The profile by class is: 0 and 5 → 503, 1 and 2 → 500, 3 → 509, 4 → 505, 6 → 504, 8 → 500, 9 and 10 → 506, 7 → none.
  So `w` × 0.5 is the rate's factor, one of 0.4875, 0.4931, 0.4986, 0.5042 and 0.5097: the sample at 0.9875 to 1.0097 of its own rate.
  Class 8's case alone reads the fourth value and attack speed (`0x682757`–`0x6827CA`): with fourth value 6 (start post alone), it plays profile 516 (`woosh_2h` in `sndProfiles.pak`, group 5 alone: 712 to 715, `BIGWOOSH_2H_01` to `04`) at rate factor `(attack speed / 300) × w × 0.5` (`0x890E78`, `0x68276C`–`0x68279F`).
  With any other fourth value, class 8 plays 500 at `w × 0.5`, as classes 1 and 2.
  So two weapons' swing in the air is one sample of 516 at the strike's start, below its own rate at every speed: the factor 0.1625 to 0.1699 at the attack speed 100, 0.2275 to 0.2379 at 140 and 0.3575 to 0.3738 at the most, 220, the sample at 0.66 to 0.67, 0.73 to 0.74 and 0.86 to 0.87 of its rate; only at 300, which no speed reaches, would it be the plain swing's.
  For every other class the start's post plays what a hit's plays, its profile at `w` × 0.5: its case reads neither value.
  For the classes 1 and 2 a striker whose record's type is 140 plays `MAGE_BLITZSCHLAG` (2011) as well, by the swing's same arguments (`0x682707`–`0x68274D`; "Spells and arts" below).
  The striker's record is sought in the first list alone (`0x6788B0` at `0x68270A`, its type at the record's `+0x08`), so that only the first list's creatures, those hostile to the hero, play it ("The idle noises" below).
  **Seen**: docs/re/evidence/sound.md, "Weapon swings in the air and within reach".
- **At the target** (the creature's event 5's handler after `0x56B130`, `0x5320B2`–`0x532146` and `0x532731`–`0x5329D0`): a hit that did damage plays the striker's weapon's `HIT` (1) by the item's profile (`items.pak +0x24`, docs/02 §6.1, read by `0x425EC0`, which falls back on a weapon of the record's kind when it is 0), or the fist's (502) for a strike of no weapon (below).
  Otherwise it plays `PARADE` (2), or the fist's `FIST_MISS`, except for target types 512, 536, 543, 545, 567–570, 573–582, 584–588 and 591, which play the weapon's `MISS` (0) or nothing ("The fight" below, "The animals' parade").
  Each of the five calls is `playSFX(id, 0, 0.5, 0.5, 1, the target, 1.0, 0, 0)` (the pushes at `0x5320E6`–`0x532107` and `0x532113`–`0x532136` for the hit, `0x532856`–`0x53287D` and `0x532899`–`0x5328B3` for the parade, `0x53299C`–`0x5329C2` for the animals' miss): the sample at its own rate, at the target's place's volume.
  The strike's record, the event's `+0x14` (**confirmed**; **seen** in docs/re/evidence/sound.md, "Target hit and parade sounds by strike record"): `+0x00` weapon type, `+0x04` object id, `+0x08` attacker id, and `+0x0C` to `+0x12` the four kinds' fixed damages.
  Resolution overwrites `+0x0C` to `+0x12` with post-resistance blow parts (`0x56DF81`–`0x56DFAF`, docs/re/fight.md, "A strike's resolution"), so `+0x0C` holds the physical part.
  Total damage returned by `0x56B130` rounds via `floor(T + 0.5)` (`0x56DAA1`–`0x56DAB5`), whereas `0x56DF95`–`0x56DFA6` truncates each part `c_k` via `floor(c_k)` without `+ 0.5`.
  The weapon whose sounds play is the one that `0x56B130` answers through its second argument (`0x56B5F8`–`0x56B602`, the handler's `[esp + 0x48]`, 0 before the call): the type of the record's `+0x04` object where that is a `cWeapon3D` (`0x9558F0`, `0x56B32F`–`0x56B362`), else of the attacker's item of slot 13 (`0x56B368`), else of 12 (`0x556F50`), else none.
  Hurled weapons (`cWeapon3D::update` at `0x44DFE0`, `0x44F0F5`–`0x44F106`) and arrows (`0x4DE7A0`–`0x4DE7F5`, `cArrow3D + 0x214` at `0x5BD2D0`, copied at `0x5BBE8F`) store the thrown or fired weapon's object id in `+0x04`, so both sound as that weapon even when the hand empties or swaps mid-flight.
  **Seen**: Gladiator's hurled sword 7900 (`1013`) and a mid-flight swapped bow 7902 each sounded as the thrown or fired weapon at impact (docs/re/evidence/sound.md, "Hurled weapon and mid-flight bow swap impact sounds").
  Where the record's type is one of the category 12, an effect's object (`0x4280B0`, `items.pak +0x2E`), neither branch plays a sound, and the hit that did damage calls no voice either (`0x5320D2`, `0x532745`): the strikes of the spells' objects, whose damage event names the object itself, its type and its id (`0x5ABD80` at `0x5ABE3F`–`0x5ABE5D`; docs/re/arts.md, "The objects' hits").
  Else a hit of no weapon plays the fist's `HIT` where the blow's physical part (`+0x0C`) is above 0 (`0x5320E0`), and where it is 0 the type 0's, which `0x425EC0` answers 0 for, and `playSFX` plays nothing for the sound 0 (`0x69357F`); a strike of no weapon that did nothing plays the fist's `PARADE` whatever its parts (`0x532856`).
  A bare-handed strike whose physical damage lies in `[0.5, 1.0)` (or in `(0.0, 1.0)` with elemental damage totaling at least 0.5) thus deals at least 1 damage while truncating `+0x0C` to 0 and stays silent, whereas pure bare-handed physical damage in `(0.0, 0.5)` rounds to 0 and plays `FIST_MISS` (`PARADE`).
  **Seen**: docs/re/evidence/sound.md, "Target hit and parade sounds by strike record".
  The starting weapons sound as their parents (**confirmed**): the items' table loader (`0x4257A0`, at `0x425A1A`–`0x425AB3`) copies each `Weapon.pak` type's parent entry of `items.pak` onto the type's, keeping `+0x18` and `+0x20`, so the type inherits its parent's sound profile `+0x24` and no derived type on file has a slot of its own.
  Thus the Seraphim's 7901 (parent 1724), Gladiator's 7900, Dark Elf's 7903 and Vampiress's 7906 play sword profile 500 (`SWORD_HIT01` to `08` on damage, `SWORD_PARADE01` to `08` on none).
  The Mage's 7904 plays iron staff 506, the Dwarf's 7909 warhammer 508, the Daemon's 7908 (through 7803) brass knuckles 513, and the Wood Elf's 7902 bow 501.
  A missed strike and a blocked one sound alike: every strike that does no damage plays the weapon's `PARADE` and the streaks 773; `MISS` is the animals' alone.
  Where a type's profile is 0, `0x425EC0` takes a weapon of its family by `srand(type)` (**confirmed**): for a type below 8,191 of a `Weapon.pak` record (`items.pak +0x18` index, record `+0x80` type), its family `+0x85` selects one of five weapons by `srand(type)` and `rand() % 5` (C library LCG `state × 214,013 + 2,531,011`, `0x849B40`), then re-seeds shared `rand()` from a counter (`0xAAB5E8`).
  The five weapons by family are: 0 → 1724, 1725, 1726, 1728, 1729; 1 → 1727, 1712, 1713, 1714, 1712; 5 and 6 → 1722, 1723, 1737, 1738, 1754; 8 and 9 → 1743, 1731, 1730, 1732, 1733; 10 to 12 → 1862 to 1866; 21 to 24 → 1875, 1852, 1717, 1716, 1850; none for the others.
  Some 129 types take this fallback, the Daemon's swords 1242 to 1245, 1711, 1833 and 1858 among them; `0x425EC0` never calls `0x4261D0`.
- **The shot** (`0x4DCB80`, **confirmed**): plays the bow's group 3 (`SHOOT`) of the weapon item type's profile (`0x425EC0(type, 3, 0)` at `0x4DF047`), at the shooter, via `playSFX(id, 0, 0.5, 0.5, 1, the shooter, 1.0, 0, 0)`.
  The arrow's event takes that type at `+0x08` (`cEventArrow`, `0x4EB700`, called at `0x4DEFD7`), which the arrow keeps at `+0x20C` (`0x5BD2D0`).
  The plain arrow's hit (`0x5BB010` case `0xBFE`), where it stops in what it hits rather than passing through, plays that type's group 1 (`HIT`, `0x425EC0(type, 1, 0)` at `0x5BBE00`) via `playSFX(id, 0, 0.5, 0.5, 1, the arrow, 1.0, 0, 0)` (`0x5BBDC9`–`0x5BBE0D`, object = arrow id `+0x0C`), before the strike it sends.
  No other arrow case plays one (3069's `0xBFD` none).
  That sample is not heard (**confirmed**; **seen** in docs/re/evidence/sound.md, "Weapon calls, rates, volumes and plain arrow hits"): the sound manager holds no record of an arrow, so the sample starts at volume 0 and pan 0.5 (`0x693D8C`) and the update leaves its channel as it is ("A sound's place" below, "The update's part").
  An arrow never reports itself as a creature and an effect's object do ("The records' reach"): its class's update and draw (`0x5BAFD0` and `0x5BAF00`, the second and sixth entries of vtable `0x891AB4`, where effect objects' `0x89199C` holds `0x5A6210` and `0x5A9C50`) never call the report `0x5A6680`, and the arrows' code (`0x5BA000`–`0x5BF800`) posts no sound event.
  An arrow that takes the id of an object gone whose record is left would sound at that record's place (**hypothesis**, from the records' keeping alone).
  Then the strike's resolution sounds at the target as a blow's, for every arrow (**seen**, docs/re/arts.md, "The Wood Elf's"), which is all that is heard of a plain arrow's hit.
- The pick `0x4261D0(profile, group)` takes one of the group's 8 slots by `rand() & 7`.
- **Seen**: docs/re/evidence/sound.md, "Weapon calls, rates, volumes and plain arrow hits".

**The hero's lines**, samples by name (`0x693FE0`), most of them of the 3,404 MP3s of `sound.pak` (docs/02 §10.2), the battle cries and `ENEMYKILLME` WAVs, of every class (**confirmed** on `sound.pak`):

- `HITENEMY_nn_<class>` (11 a class) from `0x6852B0` when a boss or champion (`flag 4`, not the hero) takes group 2 or 3 while the hero's own profile voice (`+0x34`) sounds, more than 10 s since the last comment, one in five;
- `BATTLECRY_nn_<class>` (10 a class) at the art's event (5, 1) of a combat art started at its order, one in three, one in two for types 2, 6 and 7 (Gladiator, Vampiress by day and night), surely after the own cries of 1003, 1009 to 1011 and 1013.
  It never plays after the Gladiator's 1012, nor for an art started after the hero walked to its reach, nor while a line by name of the hero still plays ("Spells and arts" below, "The battle cry");
- `ENEMYKILLME_nn_<class>` (6 a class) at the hero's `DEATH`, with `MUSIC_DEATH` (6505, `0x694FE0`).

The lines by name are one at a time (`+0xB7E0`), the dialogues' voice-overs among them (`PlaySound`, docs/re/netscript.md, "Dialogues"): each stops the one that plays, and `0x693FB0` stops it, at the hero's critical-hit cry and as a dialogue's window closes.
An active hero breath stops on a hero-spoken line by name (`+0xB7E2` == `+0xAF40`, `0x68D58E`), and `FOE_ON_THE_RUN`/`ENEMYFLEES` wait for silence.
The Vampiress's case of the voice function (5, at `0x689AD4`) takes one of her profiles 1010 and 1011 at even odds by day, and 1012 `realvamp` while the manager's `+0xAF48` holds her night form's flag, which the event (9, `0x49`) sets as her form changes (**confirmed**).
`realvamp` holds the groups 1 to 3 alone (`ATTACK`, `NORMALHIT`, `CRITICALHIT`), so that in her night form her attack's and her hits' cries are its own and she has no other voice of the profile.
The flag is the manager's, not the speaker's: a creature of her case speaks so while the local hero wears the night form (**hypothesis**: only the heroes take that case).

### A sound's place

On the 2D path the sound manager places a sample by its method `0x678260(id, factor, x, y)`, which answers a pan and a volume: by the place `x`, `y`, else, both 0, by the place of the object `id` from its sound record (`+0xC`, `+0x10`, found by `0x6781D0` in the manager's three lists), against the listener's (`+0xAF2C`, `+0xAF30`).
It answers nothing for an object of which the manager holds no record.

- **The units:** the world's screen pixels at the zoom of 1, `48 (cx − cy)` right and `24 (cx + cy)` down for the cell `cx`, `cy` (**confirmed** against the creatures' cells: the Seraphim at 3236,2511 was the listener at 34,799 and 137,944, the creature at 3238,2518 at 34,560 and 138,167).
- **The distance:** the offsets as integers, then 1,007 of the longer side and 441 of the shorter per 1,024, less 40 of the longer while it is under 16 times the shorter, rounded (`+ 512 >> 10`); at most the hearing distance `H` = `+0xB790` × (1.5 − `+0x84`) × `factor`.
- **The volume** falls along three lines: from `+0x84` at the listener to `V1` = ((0.5 − `+0xB7A4`) × (`+0x84` − 0.5) + `+0xB7A4`) × `factor` at `+0xB7A0` × `H`, to `+0xB7AC` × `factor` at `+0xB7A8` × `H`, to 0 at `H`.
  The factor scales the hearing distance and the curve's two later points, never the volume at the listener (`0x67837C`–`0x6783ED`), so that a sound of a factor above 1 grows louder with its distance (**confirmed**).
- **The pan,** from 0, left, to 1, right: with the sound right of the listener, 1 − `r` / 2, left of it `r` / 2, where `r` is the share of the (capped) distance that runs up or down the screen; straight above or below it, `r` with its sign, a quirk the next step mostly hides.
  Then it is pulled back to the middle by 1 − `d` / `+0xB798`, wholly at the listener, not at all from `+0xB798` on; the creature id 1, the hero, is always in the middle.
- **The values**: `+0x84` 0.75, `+0xB790` 1,200, `+0xB798` 260, `+0xB7A0` to `+0xB7AC` 0.5, 0.5, 0.9 and 0.1, the factor 1; so `H` = 900 pixels, and the volume runs from 0.75 to 0.5 at 450 pixels, to 0.1 at 810, to 0 at 900.
  **Seen**: docs/re/evidence/sound.md, "2D volume and pan probed on approaching creatures".
  `+0x84` is the volume at the listener, which the zoom sets, 0.75 at the zoom 1 ("The listener and the zoom" below); what sets the other values is not read.
- **`playSFX`'s part** (**confirmed**): `playSFX` (`0x693510`) takes nine arguments: sound id, steal-first-channel flag (when `0x693040` finds none free), rate factor, unplaced pan, placed flag, object id (or −1 for the middle), place factor, loop flag, and an unread ninth; `0x6934E0` forwards its seven with the loop flag set.
  As it starts a placed sample at an object it asks `0x678260(object, 1.0, 0, 0)` (`0x693D0D`–`0x693D19`): no place of its own, and the factor the constant 1 whatever its seventh argument.
  It sets the sample to the volume answered times the effects' level `+0x78`, held to 0…1 (the compares with `0x890668` and `0x89066C`), and to the pan answered; where the manager holds no record of the object, the sample starts at the volume 0 and the pan 0.5 (`0x693D8C`).
  It keeps the sound's id, the pan, the flag, the object and the seventh argument in the channel's record (`+0x98`, `+0xA4`, `+0xA8`, `+0xAC` and `+0xB0` of the 28 records of `0x30` bytes).
- **The update's part** (**confirmed**): the tail of the manager's update (`0x6A0035`) runs once the time gathered in `+0xB7B0` exceeds 0.05 s, at each world tick (called from `0x60F130` after `0x809170`).
  For each placed channel of an object among the 28 records it calls `0x678260(object, +0xB0, 0, 0)` (`0x6A006E`) and sets the sample to the volume answered times `+0x78`, held to 0…1 (`0x6A0D30`), and to the pan.
  A channel whose object has no record it leaves as it is.
  So `playSFX`'s seventh argument is the factor of `0x678260`, in force from the first update after the start and not at the start itself, and a sound follows its object and the listener while it plays.
  What these notes call a call's volume of 1 is that factor of 1.
  No volume above 1 reaches Miles (`AIL_set_sample_volume_pan`).
- **The records' reach** (**confirmed**): an object has a record once it has reported itself within `+0xB790` of the listener, 1,200 pixels whatever the zoom and factor (`0x68407F`, `0x68425F`).
  A creature reports itself by its animation step (event 6, `0x59435B`), an effect's object by its update and draw (`0x5A6680` at `0x5A67CD`, from `0x5A6210` and `0x5A9C50`).
  An arrow reports itself by neither and has no record, so that a sample placed at it is not heard ("The weapons" above, the plain arrow's hit).
  The event (6, 2), which the world view's pass posts (`0x6300D3`), measures the records again and drops those beyond 1,200 pixels, but the hero's and those of the flag 2 (`0x683964`–`0x683B65`); nothing else is found to take a record of the second list away but the manager's reset (`0x676488`), so that one of an object gone stays until the listener is 1,200 pixels from it.
  So beyond 1,200 pixels an object's sound is not placed at all, whatever its factor: it keeps the volume it had, 0 where it started there.
  An effect's object reports itself only once its particle system has started: its report wants the bit of the value 2 of its `+0x48`, which the object's event handler sets after it has started the system (`0x5A3840`: the start `0x7CC040` at `0x5A3C00`, the bit at `0x5A3C40`), and that start is what plays the object's sound (**confirmed**).
  So such a sample starts with no record, at volume 0, unless a record of an earlier object of its id is left, and is heard from the first update after its object's first report (**hypothesis**: a silence of a world's tick at most at the sample's head, none if the kernel updates the new object in the tick that made it).
- **The factors passed** (**confirmed**): every placed call passes 1.0 except the gun's fire, 5.0 (`0x7C3C19`, "Spells and arts" below), the fires' loop, 0.3, 0.4 or 0.6 by the fire's type and an unreachable 0.25 default (`0x690529`, `0x690587`, "Ambience" below), and the torch's loop, 0.4 (`0x7753CB`, `TORCHFIRE_LOOP` 219 of the object 787).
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

- **A gunshot against a plain sample** (the factor 5 at the zoom 1, `e` the effects' level, 0.5 at the default): at its object a shot plays at 0.75 `e`, as any sample at the listener, so that the hero's own shots are no louder than its other sounds.
  From there its volume rises with the distance `d`, (0.75 + 1.75 `d` / 2,250) `e`: 1.1 `e` at 450 pixels, where a plain sample has 0.5 `e`; 1.38 `e` at 810, where a plain one has 0.1 `e`; 1.45 `e` at 900, where a plain one is silent; and 1.68 `e` at 1,200, 2.24 times a plain sample at the listener.
  The hold at 1 cuts it from 2,250 (1 / `e` − 0.75) / 1.75 pixels on: nowhere within 1,200 at the default level, from 321 pixels at the level 1.
  It is heard as far as its object has a record, 1,200 pixels, against a plain sample's 900, and not to the 4,500 of its curve.
- **The 3D path** (manager `+0x80` = 1): `0x6785A0(object, factor, 0, 0)` answers the sample's place (offsets over 100 with 1 added to depth; none for listener `+0xAF40`), volume by the same three lines, and the factor.
  Distances are set to `f` × 100 and `f` × 0.3 + 10 (`0x69389A`, `0x6A00EF`); `playSFX` passes factor 1 (`0x69381D`) and the update passes the channel's factor (`0x6A00A5`).
  Its hearing distance takes the factor on the zoom's term alone, `+0xB790` × (0.75 − (`+0x84` − 0.75) × `f`), 900 at the zoom 1 whatever the factor.

## The idle noises

The sound manager's update (`0x69B770`) and its event handler (`0x67A7A0`) drive creatures' idle noises.

- **The lists.** The sound events 6 and 11 report the objects near the hero (sub-command 0 or 1 with id, place and type; 2 re-measures distances and drops those beyond `+0xB790`, 1,200 pixels, "A sound's place" above; 4 and 5 set and clear flag 2; 6 sets flag 4 or 8).
  Sub-command 1 and the hero go into the first list, 32 records of `0x88` bytes at `+0xDA4`, the others into the second, 256 at `+0x1EA4`; a third list, 16 at `+0xA6A4`, takes the statics reported by event 13 (`0x62B9D5`), with `+0xAF34` to `+0xAF3C` counting them.
  **Seen**: docs/re/evidence/sound.md, "Event 6 and 11 list membership at the Seraphim's start".
- **The tick.** The update runs at the world's tick (**seen**: a call every 0.1 to 0.13 s, its time as the argument), and its idle noises' block when the time it gathers is above 0.05 s, so at each tick.
- **The first list**, within `+0xB790` (1,200 pixels) by the integer distance of `0x678260` (above): `rand() % 20` gives 0, the record's state `+0xDBC` is neither 2 nor 6, and the creature does not speak (`0x678AF0`).
  The state gives the group: 0 → 0, 1 → 1, 3 → 4, 4 → 5, 5 → 6 (`APPROACH`, `ATTACK`, `FOLLOW`, `FOLLOW_HEROFLEE`, `FLEE`).
  The type selects a case via the byte table at `0x6A03C8` (types `0x20` to `0x2CA`) and jump table at `0x6A0240`: a roll of one in 2 to 5 or none, a profile (or, for types 164–166, sound ids 7015–7016), a wait of 0 to 60 s, and a rate offset.
  A record of the flag 4 or 8 takes another path by the type's name (not read).
  `0x68BEA0` keeps the state from the record's counters (`+0xDFE` to `+0xE08`, the shares in per cent of the stand, the walk, the run, the defence, the strike and the cast among its motions of the last 16 updates, "The hero's comments" below) and its moves against the hero's ("The states" below); a new record is in the state 0.
- **The states** (`0x68BEA0`, at each update right after each record's shares are made anew, "The motions' classes" below; **confirmed**; **seen** in docs/re/evidence/sound.md, "First-list states traced at sector 51,39"), at a record's offsets (at `+0xDA4 + 0x88·i` of the manager):
  - **The move against the hero** (`+0x1E`, `0x68C6FF` to `0x68C765`): on every `0x5941A0` tick, `0x594391`–`0x5943D4` transforms the creature's facing vector (`+0x70`–`+0x78`, `0x44DEC0`, updated by walking, turning, aiming and combat) via `0x622620` (world to 2:1 screen pixels) times 10,000 into sound event (6, 3) (`0x5943C9`), stored times 0.0001 at `+0x20`–`+0x28` (`0x683BB9`).
    `d` is that screen-space vector normalised, and `u` is the unit vector from the hero's record's screen-pixel place to the record's (`+0x0C`, `+0x10`, also transformed via `0x622620` at `0x594326`), or for the hero's own record from the nearest other record's.
    By their screen `x` and `y` alone: 0, towards the hero, where `d + u` lies within 0.2 of 0 on both axes; else 1, away from the hero, where `d − u` lies within 0.2 of 0 on both; else 2, aside, or a record with no direction yet.
  - **The state** (`+0x18`, `0x68C773` to `0x68C82F`), by the record's shares (the stand `+0x5A`, the walk `+0x5C`, the run `+0x5E`, the strike `+0x62`, the cast `+0x64`; the defence's `+0x60` is read by none), the first rule that holds:
    - the cast's share 2 or more (one cast among the 16): 2;
    - else the strike's 31 or more: 1;
    - else, with the walk's and the run's both 50 or less: 0 where the stand's is over 50, else the state stays;
    - else (the walk's or the run's over 50), for a record other than the hero's while the hero has one: where the hero's own run share is 70 or less, 3 for the move 0 and 5 for the move 1 within 500 pixels (the record's distance `+0x14`, at the zoom 1), else the state stays; where the hero's run share is over 70, 4 for the move 0, else the state stays;
    - then 6, whatever came before, where the record's health in per cent (`+0x2C`) is under 1; the same test at the head of the update makes a dead record 6, and takes one of the state 6 that is not the hero's out of the list once its sample no longer plays (`0x692F30` not 4).
  - So a state lasts until a rule gives another: a creature that stops walking at the hero stays in 3 until its stand's share passes 50, and one that walks aside keeps the state it had.
  - The idle noises' groups by the states (above): 0 `APPROACH`, 1 `ATTACK`, 3 `FOLLOW` (the group 4), 4 `FOLLOW_HEROFLEE` (5), 5 `FLEE` (6); the states 2 and 6 roll none.
  - **Seen**: docs/re/evidence/sound.md, "First-list states traced at sector 51,39".
- **The second list**, within `+0xB790` × (1.5 − `+0x84`) (900 pixels): `rand() % 70` gives 0, the state is 0 (which nothing changes in this list), the creature does not speak and its own sample does not play (`+0x1ED8`, `0x678E40`); the type a case through a switch: a roll, a variant of a profile's group 0 or a sound id of a run at random, a wait of 0 to 10 s, a rate offset.
  The townsfolk's murmurs (the runs from 13,450, 13,600 and 16,050) and the children 702 to 705 wait for flag 2 to be clear: flag 2 (`0x67A7A0` sub-commands 4 and 5) marks a hired follower (`+0x1F4` bit `0x100`, set at `0x54B2CB` and `0x5943EF`–`0x59443B`, cleared at `0x54D469` and `0x551381`).
  Manager `+0x8C` holds the language index copied in `initApp` (`0x81729C`, from `0x17E7D34`, `1` = German `DE`): for 702 to 705 (`0x69F61D`–`0x69F74A`), `+0x8C` equal to 1 picks 702 → 16000–16002 (3), 703 → 16018–16024 (7), 704 → 16003–16017 (15) and 705 → 16025–16037 (13), whereas any other language picks 16000–16013 (14) for all four.
  For dragons 52, 74, 88 and 100 to 103 (`0x69EFC2`–`0x69F004`, profile 2040), `0x678BD0` returns 6 for health below 1 per cent, else 1 when the motion slot name past `MOTION_` begins `ATTACK` or `DEFEND`, else 0, and `0x678DA0` maps 0 → 0 (`APPROACH`), 1 → 1 (`ATTACK`) and 6 → 7 (`DEATH`).
  A post-switch guard (`0x69F763`–`0x69F788`) calls `0x678BD0` for every second-list creature and skips `playSFX` when it returns 6.
- **The noise** plays as a voice: unless its id waits (`0x679170`), at a factor of the rate of 0.45 + (`rand() % 10`) / 90 plus the case's value (−0.2 to 0.7, pushed at `0x69EB8B` and `0x69F790` as `playSFX`'s third argument), the id then waiting the case's seconds (`0x679120`; the second list only for a wait that is not 0), one sample a creature (`0x678930`, `0x678980`).
  A roll of the first list that fails leaves the profile of the record before it, at first 0, which picks nothing.
- **The cases** (311 types of the first list, 241 of the second): the first's profiles are the creatures' voices' (wolves 2014 one in two, bears 2009 and boars 2004 one in three, goblins 2031 one in three with 30 s wait, thieves 2023 one in three with 60 s wait, boss 2026 one in five with 5 s wait).
  The second list's cases add the animals' (pigs 2011; rabbits none), the novices 2055, the townsfolk's murmurs and the children's.
  **Seen**: docs/re/evidence/sound.md, "Idle noise pick counts for pigs and thieves".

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

Before the ground switch, the hero branch (`id == +0xAF40`) skips all 11 mount types 261, 550–558 and 72 (`0x22D`, `0x22E`, `0x48`, types 557, 558 and 72 at the tail of `0x68EDDA`) to `0x68EE24`, which plays the horse profile 105 by the ground ("The other creatures' footsteps" below).
`+0xAF40` is written only at world or save load (`0x67A7A0` command `0xC`, sub-command 3) with the hero's own id and never changes on mount, so no horse (id above 16) reaches `0x68EDDA`.

A creature's step (`0x639080`) calls the footstep with the nature of the ground's cell under it, except `BRIDGE` (`0x70`) on a `WATERA` or `WATERB` cell whose second corner heights (`+0x18`, left, top, right, bottom) differ from its first and lie above 0 at the right or bottom corner, or at both left and top.
On a bridge over the water the steps are stone's, as the creature stands on the bridge's deck (docs/re/movement.md, "The height").

The same step makes the footprint, a decal that the ground's nature chooses (`0x6392AE`; docs/re/drawing.md, "The footprints"), and for a player of the creature's `+0x1FC` bit 1 (six pieces of set 23, docs/re/sets.md M8) an object 878 (`FX_SMALLFIRE`) at the foot in its place (`0x63918C`–`0x6392A9`); the footstep's sound follows either way.

## Footprints

A function around `0x6392AE` loads a footprint texture by the nature of the cell (`nature − 0x10` up to `0x90`, byte table `0x639AB0`, jump table `0x639A9C`): `DESERT` `FOOTSTEPDESERT.TGA`, `ARCTIC` `FOOTSTEPSNOW.TGA`, `SUMPF` `FOOTSTEPSWAMP.TGA`, `WATERA` and `WATERB` the ripples `footstepWaterA_01.tga` to `05`; the other natures leave none.
On the two waters it then compares the cell's second corner heights (`+0x18`) with the first (`+0x10`), as for the footsteps above, and reads the cell's liquid material, the byte `+0xF8` of the sector's record (the sector's `+0x17C`, docs/re/daynight.md) on a bridge over the water and on `WATERB`, else the one at `+0xF7`.
Where the material is 13 and the building at global cell (3563, 1336) has state 2, the drained basin of sector 55,20 and its dungeon's pools, the step leaves neither ripple nor footprint and sounds as on `BRIDGE`, the stone group (`0x63968C` to `0x6397C3`; **seen** tracing `0x68EB90`: `0xA0` before draining, `0x70` after, on one cell; docs/re/drawing.md, "The liquid cells").
The two bytes choose nothing else: both waters take the `A` ripples, the `footstepWaterB` series of `texture.pak` is named nowhere in `Sacred.exe`, and `0x639687` switches the sound's nature to `BRIDGE` (`0x70`) without clearing the five ripple textures, falling straight into `+0xF8` at `0x63968C` (bypassing `0x639749`'s `WATERA` `+0xF7` branch).
Across all 6,050 sectors, no sector has a bridge over a material-13 `WATERA` cell (`liquids[0]` 13), while sector 55,20 (`liquids` 0 and 13) has 235 bridges over `WATERA` and 1 over `WATERB` whose ripples the dam's state 2 clears via `+0xF8` (**confirmed** on the data).
**Seen**: walking across a bridge over `WATERA` in sector 52,40 switched the sound nature to `BRIDGE` (`0x70`) while keeping all five ripple textures populated at `0x6397C7` (docs/re/evidence/sound.md, "Water ripples kept on a bridge over WATERA").
No pak holds `FOOTSTEPSWAMP.TGA`, and the world's draw passes over the swamp's cells, so a step on `SUMPF` shows nothing (**confirmed** on the files and code).
What a footprint is, which creatures lay one, where it lies, how it is drawn and how long it stands: docs/re/drawing.md, "The footprints".

## The atmosphere by the region

The sound manager's `0x696A90` chooses the ambient loop (an `ATMO_*` file of `mp3/`, or a music that stands for one) by the region's music and the nature of the hero's sector (**confirmed**; **seen** in docs/re/evidence/sound.md, "Ambient loops by sector nature and region music").
Its object holds the state at fixed offsets, which the region's event and the renderer's set ("The region's music" below, docs/re/daynight.md):

| Offset | Size | Meaning |
|---|---|---|
| `+0x692` | u16 | the region's music, its sieges' and world change's overrides applied |
| `+0xA34` | u16 | the phase of the day, from the renderer's event of type 3: 0 the day, 1 the dusk, 2 the night, 3 the dawn |
| `+0xA36` | u16 | the nature of the hero's sector, `sectors.keyx +0x1D8` (docs/02 §5.1), a cell's nature byte, which the region's event carries (the sector's object's `+0x2C`), not the cell's under the hero (**seen**: `0x40` in 50,39, `0xB0` in the capital's 17,13, docs/re/evidence/sound.md, "Ambient loops by sector nature and region music") |
| `+0xA38` | u32 | the value of `Globalchange1` |
| `+0xA3C` | u32 | the value of `RegionChange`, a bit set: the bit of the region at `+0xA40` selects `MUSIC_VILLAGE_SIEGE_UNDEAD` |
| `+0xA40` | u32 | the region of the sector's area (`0x602250`); `0x6E` is replaced by `0xB` |

A sector without music posts no region's event, so that all of them stay the last sector's of music there ("The region's music" below).
It plays a loop through `0x694510(id, 0, 0)`, `cMSS::playMusic` (its log line), which plays the music too: it takes the volume at `+0x78` for a name that starts with `ATMO` (after `SOUND_FX_`) and the one at `+0x7C` for the rest.
It answers whether it played one: where it plays none, the loop that plays stays, and a switch of the peace stream from the music to the ambient loop fails and is tried again at each frame, the music playing on ("The peace stream's alternation" below).
An ambient loop and a music track sound together only in a crossfade of the one stream they share.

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

**Seen**: docs/re/evidence/sound.md, "Ambient loops by sector nature and region music".

A static whose type has a sound profile (`items.pak +0x24`, docs/02 §6.1; the 22 waterfall types 15531 to 15560 have `atmospot_waterfall`, 10) sends the sound manager the event 13 with its key, its screen position (`+0x0E`, `+0x12`) and its type at every frame it is drawn (`cWorldView_renderTileRow`, `0x62B9D5` to `0x62B9FE`).
The manager keeps such statics in a list of 16 records (`+0xA6A4`, 0x88 bytes each, count `+0xAF3C`): a static already listed is marked seen and its place and type updated (`0x684330`), and a new one is added while fewer than 16 are listed and its distance is under `+0xB790` (`0x6843CC`).
Each frame the records' distances from the listener (`+0xAF2C`, `+0xAF30`) are measured in screen pixels by `0x6912B0`, the octagonal estimate `(1007·max + 441·min + 512) >> 10` less `40·max` inside where `max < 16·min` (`0x6838C3`).
Profile 10 (`atmospot_waterfall`) is picked by `0x425EC0` for event 13, naming a music id (silent; nothing of it picked by `0x4261D0` beside nine of them at 51,28), while seven types (six `WAFA_*` names, two sharing the fifth) loop the waterfall ("Ambience" below).

The scripts' variables `atmos_rg<N>` drive no sound (**confirmed**): the campaign's functions set them (`bekannter1` does `IncVar atmos_rg1`; 163 records of the Seraphim's tree, every one `atmos_rg`).
`SetVar` (`0x49B2B0`, `0x49B441`), `IncVar` (`0x49C930`, `0x49CAC1`), `DecVar` (`0x49CEC0`, `0x49D04E`) and `RndVar` (`0x49D450`, `0x49D64D`) invert their `_strnicmp(name, "atmo_rg", 7)` test (`0x94F4FC`, `0x85AA60`), updating the 150-slot array `+0x7750` at `atoi(name + 7)` clamped to `0..149` for every variable not starting with `atmo_rg`.
`+0x7750` is read only by Underworld generic townsperson lines (`0x549610`–`0x549800`, slots `50..=69`, docs/re/netscript.md, "Other records"), the reset (`0x4613EA`) and saves (`0x467415`, `0x46A547`), never by any sound code (in the Underworld campaign no variable parses to `50..=69`; only `eisrune61` in Ancaria and `Addon/NetScript` parses to 61).
In `Addon/NetScript`, killing the Ancaria Ice Dragon runs `IncVar eisrune61 1`, incrementing `+0x7750[61]` to 1 and shifting Underworld region 61's generic townsfolk lines (`0x549920`) from `k = 1` to `k = 2` (**confirmed** on the data).
So these variables play no ambient loop: they stay the scripts' own, which their tests read.

## The music profile

The sound profile `music` (slot 1 of `sndProfiles.pak`) names music by sound id in its groups, which the table above names: 0 `PEACE` and 1 `NEARBY` `MUSIC_WOOD01`–`03`, 2 `FIGHT` `MUSIC_FIGHT01`–`04`, 3 `JINGLE_DANGER01`–`08`, 4 `JINGLE_FIGHT_NORMAL01`–`08`, 5 `…HARD01`–`08`, 6 `JINGLE_FIGHT_OVER01`–`08`, 7 `JINGLE_FIGHT_EASY01`–`08` (docs/02 §10.3).
A function around `0x697730` plays `PEACE`: `0x4261D0(1, 0)` picks a variant of the `music` profile's group 0 and returns its sound id, which goes to `cMSS::playMusic`; the same function plays the `JINGLE_FIGHT_OVER` group (6) through `0x694FE0`.
Its conditions are read below, with the region's music.

### A music played once

`0x694FE0(id, force, p4)`, a method of the sound manager, plays a music once on the music's stream, `+0x60C`: `MUSIC_DEATH` at the hero's death (`0x6852B0`, `0x694FE0(0x1969, 1, 0)`), the jingles of the `music` profile's groups.

- **When it plays nothing:** with the sound or music off (globals `0x17E9FA0` and `0xA1CD68`, manager `+0x11` and `+0x89`), `+0x69C` 1, `+0x6B1` set unless `p4` (which forces it), while the music is `ATMOSPOT_ARENA_INDOOR` (`0x196C`), or with music volume `+0x7C` of 0.001 or less or bit 0 of `+0x64` clear.
  While the music is `0x196D` and one of the first-list records (`+0xAF34` of them from `+0xDA4`, `0x88` bytes each) holds creature type 689 (`0x2B1`, `TYPE_NPC_WARRIOR_BLOND`) at `+8` (`0x695080`–`0x6950BA`, `0x69523F`), it calls `0x695E70(0, 0x198A)` (`SOUND_FX_MUSIC_ARENA01`, 6538) instead and returns 0 without playing the once-stream.
  `+0x69C` is set while the application is inactive ("The volumes" below) and `+0x89` is not read; `+0x6B1` is the scripts' control ("Scripts and notices" below).
- **The track playing:** unless a track holds the stream (`0x679260`: Miles' `AIL_stream_status` 4, playing) and `force` is 0, the stream is paused (`AIL_pause_stream`), waited for up to 250 polls of a millisecond to report it stopped or done (`0x692790`: statuses 8 and 2), closed and forgotten (`0x678100`): the track stops at once, with no fade.
- **In peace or with `+0xAF4A` set** it plays only when forced; then, with `force` 1 and a music other than `0x198D`–`0x198F`, it calls `0x697710` first when `+0xAF4A` is 1, and in peace (`+0x698` 3) sets the double at `+0xB7B8` to 200.
  `+0xB7B8` is the timer of the peace stream's alternation, and 200 makes it switch to the ambient loop at the next frame ("The peace stream's alternation" below).
- **The music:** its file by the sound id (`0x6761C0`), its id at `+0x68E` and `+0x610`, opened as a stream (`AIL_open_stream`) and started at once at the music's volume times a factor of the id (`0x697820`: a table of 64 pairs of an id and a float at `+0x6B4`, 1 for an id not in it, which `0x69AA80` fills, "The factors" below), played once (`AIL_set_stream_loop_count` 1).
  As a track holds the stream until it ends, a sector entered meanwhile does not switch the music (`0x67A7A0`).

**Seen**: docs/re/evidence/sound.md, "Hero death music on the once-stream".

## The region's music

Each sector names its music: `sectors.keyx +0x2D8` is a sound id, 0 in 1,892 sectors, else one of 24 (docs/02 §5.1).
These include `MUSIC_WOOD01`–`03` (1,406 sectors, the start's `WOOD01`), `MUSIC_DESERT01` (524), `MUSIC_DUNGEON01`–`04` (550), `MUSIC_LAVA01`, `MUSIC_ICE01`, `MUSIC_VILLAGE01`, and the regions' `MUSIC_PILZWALD`, `HAUPTSTADT`, `NUKNUK`, `KARIBIK`, `DRYADEN`, `WAYTOHELL`, `HELL`, `MASCARELL` and `DUNGEON_NUKNUK`.
A few sectors instead name ambient loops: `ATMOSPOT_CEMETERY` in the 15 sectors of the start's cemetery (sector 50,40 among them), `ATMOSPOT_ARENA_OUTDOOR`, and `ATMO_ICE_NIGHT`.

- **The event.**
  `0x6263B0`, a pass of the world view over its sectors, reads the record at `+0x17C` of the hero's sector object and, when `+0xEF` is not 0, posts event `(2, 0)` to `0x67A7A0` (on singleton `0x6770E0()`, which takes no event) with area byte `+0xD7`, music `+0xEF` and sector nature byte `+0x2C`.
  In sector 59,5 the music is `0x196C` instead (`ATMOSPOT_ARENA_INDOOR`).
  `0x638160` (`.\WORLD\SECTORS.KEYX` loader) copies 256 bytes from `keyx +0x1E9` into `sector +0x17C`, so `+0xEF` is `keyx +0x2D8` (music) and `+0xD7` is `keyx +0x2C0` (the 56-value area byte) (**confirmed**).
  The same pass posts subtype 2 with the value of the scripts' variable `Globalchange1` and subtype 1 with that of `RegionChange` (below); the handler keeps them at `+0xA38` and `+0xA3C`, bit sets.
  In a sector without music (`+0xEF` 0) the pass posts none of the three (`0x626915`, **confirmed**): the manager keeps the music, the region and the nature of the last sector of music, and the variables' values as they were there.
- **The handler** (`0x67A7A0`, type 2, subtype 0) keeps the music at `+0x692` (the one before at `+0x694`, when the state at `+0x698` is 3) and the area's region at `+0xA40` (`0x602250`, the table of 69 bytes at `0x95CBFC`).
  It overrides the music: `MUSIC_VILLAGE01` (`0x1996`) and `MUSIC_MASCARELL` (`0x1990`) become `MUSIC_VILLAGE_SIEGE_MILITARY` (`0x1997`) in the regions 8–10 and `0x6F`, and, with bit 1 of `+0xA38`, in the regions 2, 4–10, 12–17, `0x6E` and `0x6F`; a region whose bit is set in `+0xA3C` (bit 11 for the region `0x6E`) takes `MUSIC_VILLAGE_SIEGE_UNDEAD` (`0x1998`).
  Then, in peace (`+0x698` 3) and when nothing else holds the music (`0x679260`), it plays `+0x692` at once (`cMSS::playMusic`, `0x694510`); `0x1968`, `0x196D` and `0x196C` take their own ways (`0x691310`, `0x695400`).
- **When a fight ends** (`0x697710`, ending the fight's music, not a track, as the peace stream's tracks loop): with a music at `+0x692`, in the music's phase and not at night (`+0xA34` other than 2, so at dusk, `+0xA34` 1, it crossfades back to region music) it crossfades to it, or with none to a variant of `PEACE`.
  Otherwise it plays a jingle of group 6 (`JINGLE_FIGHT_OVER`, profile `rand() & 1`, whose 0 names none: **hypothesis**, silent half of the time) and crossfades to the ambient loop (`0x696A90`).

**The regions.**
`0x602250` turns an area (keyx `+0x2C0`) into a region by the table of 69 signed bytes at `0x95CBFC`, constant data: the areas 0–49 become 0, 1, 2, 3, 4, 7, 10, 9, 8, `0x6F`, 6, 5, 0, 25, 26, 24, 24, 24, 24, 0, 15, 12, 13, 0, `0x6E`, 0, 0, 25, 0, 0, 13, 17, 16, 18, 19, 0, 19, 20, 21, 23, 0, 0, 22, 22, 25, 27, 14, 28, 20, 26, and the areas 50–68 the regions 51–69.
The regions 8, 9, 10 and `0x6F` are the areas 8, 7, 6 and 9, of which no sector has `MUSIC_VILLAGE01` or `MUSIC_MASCARELL` (their 97 sectors lie in 19 other areas in `sectors.keyx`): the overrides without the variables change no sector's music.

**The variables.**
The two words are the values of two named variables of the scripts.
The client keeps a copy of those variables, a vector of 36-byte records at `0xAB44D0` (the name, 32 bytes, and the value, a u32 at `+0x20`), which the game server's messages keep, in the client's loop over its message queue (`0x7DC260`): `0xA3` adds a record (`0x807460`), `0xA4` sets the record at an index (`0x8074D0`); `0x460720` puts their values into strings.
`0x6263B0` finds the two by name, the case aside (the scripts write `RegionChange`, `Regionchange` and `Globalchange1`).
In the campaign's trees (`NetScriptCamp`, the heroes' `type_npc_*`):

- the start script sets both to 0, so the game starts with no override but the regions';
- quest functions set bits of `RegionChange` (`SetVarBit`), a region's siege each: the quest 50's the bits 7, 8, 13 and 15, the quest 55's 3 and 5, 57's 2 and 4, 58's 1 and 6, 61's 9–12, 16 and 17, 67's 18, 71's 14;
- `GoodToBad`, called by quest 45, sets bit 1 of `Globalchange1` and changes creatures of 13 places via `RegionChange` and `ReplaceSpawn` (areas 4–8, 10, 11, 20–24, 31; docs/re/netscript.md, "`ReplaceSpawn` and `RegionChange`") across pairs of creature or item types.
  `BadToGood`, called by quest 72, changes them back, clears bit 1 and sets `RegionChange` to 0.

The variables `atmos_rg<N>` (above, the atmosphere) are others.
So the sieges' and the world changes' music follows the campaign's quests.
The pass `0x6263B0` runs only on save load (`0x6288F0`) and on the single frame the camera changes sector (`0x62A5C0` at `0x62AC0E`), so a siege variable changed while standing inside one sector takes effect at the next sector crossing or load.

### The peace stream's alternation

- **One stream for both.** `cMSS::playMusic` (`0x694510`) plays peace music and ambient loops (`ATMO_*`) alike on one pair of Miles streams, `+0x5D4` (current, id `+0x68C`) and `+0x5F0` (previous, `+0x690`), never on once-stream `+0x60C` of death and jingles.
  Music and ambient loop never sound together except in a crossfade, while the once-stream sounds over either.
  `+0x698` is the stream's phase: 3 the music, 2 the ambient loop, 0 not started (1 and 4 skip the cycle; **hypothesis**: 1 a pause, set and undone by the event (12, 1, v)).
  The reset `0x676E00` sets `+0xAF28` to 1, the phase to 2 and the timer `+0xB7B8` to 0.
  Event (12, 5) at game start and load (`0x68462D`–`0x6846BC`) calls `0x676E00` and immediately zeroes `+0x698` (`0x6846A7`) and `+0x69A` (`0x6846AE`) with `+0x64` set to 3, enabling the first (2, 0) phase roll at `0x6822E5`.
- **`+0xAF28`** is 1 but from the start of a fight's music (`0x695E70` at `0x696036`) to the first crossfade after it (every frame of a crossfade of the peace stream, `0x69C66C`, and the end of a fade-out of both streams, `0x69C490`, set it back) (**hypothesis**: "no fight's music holds the stream").
  With it set, a crossfade back to the music before the one before swaps the two streams, so that the fading track comes back (`0x69C8A6`).
- **The timer.** `+0xB7B8` (a double, seconds) gains each frame's time unless the phase of the day `+0xA34` is 1 (the dusk) or 2 (the night).
  Each frame with `+0xAF28` set, a phase other than 0, no spot loop on its own stream (`+0x6AC` 0; **hypothesis**: the cemetery's and the arenas' of `0x695400`) and a region's music other than `ATMOSPOT_CEMETERY` (6504) and `ATMOSPOT_ARENA_INDOOR` (6508), a timer past 180 s (`0x8961F0`) switches.
  The music phase switches to the ambient loop of the place's nature (`0x696A90`), and the ambient phase to the region's music (`playMusic(+0x692)`, or the loop again at a music volume below 0.001, the phase turning to 3 either way); on success it sets the phase and resets the timer to 0.
  A switch that fails leaves both, so that it is tried again at each frame.
  A sector without music posts no region's event ("The region's music" above), so that the region's music of the last sector of one plays on there in its turns (**seen**: in 53,45 entered from 50,39 by day, the stream turned to `ATMO_WOOD` and back to `MUSIC_WOOD01` with `+0x692` 6560 and `+0xA36` `0x40`, 50,39's).
  Past 180 s while a crossfade runs, 20 s (`0x896220`) are taken off the timer, and a timer still past 180 s switches at once (`0x69BD71`–`0x69BD9A`): a switch due from the timer's own count waits 20 s more, one asked for at 200 s goes through within the crossfade.
  No roll enters the durations.
- **The first phase** is rolled at the first region's event (2, 0) with the phase 0 (`0x6822E5`): `rand() & 1`, odd the ambient loop, even the music; a music volume of 0.001 or less makes it the ambient loop at any phase.
- **A region's change** keeps the timer: in the music's phase (`0x6824E6`–`0x682530`) it crossfades to the new music unless the once-stream plays (`0x679260`) or a crossfade runs (`+0x64` bit 2), in which case it does nothing and leaves the previous track playing until the next border crossing or turn.
  In the ambient phase it chooses the loop again even during a crossfade, and with a fight's music (`+0xAF4A`) it only keeps the music and the nature.
  **Seen**: crossing from Porto Vallum into Silver Creek 0.8 s into a crossfade reached `0x6824E6` with `+0x698` 3 and `+0x64` `0x7` and called neither `0x694510` nor `0x696A90` (docs/re/evidence/sound.md, "Crossing a music border during a crossfade").
- **Requests to switch now** (`0x691310`) set the timer to 200 s: dusk and night events (3, 2) and (3, 3) request the night column's ambient loop of `0x696A90`, so by dusk and night music yields within a crossfade and the timer pauses until dawn (3, 4).
  Music returns 180 s into dawn or day; the region's handler also requests the switch at the cemetery and outdoor arena.
  So do the death's music forced in the music's phase (`0x694FE0`) and the hero's death (`0x6853F2` calling `0x697710` on `+0xAF4A` 1, `0x6853F7` writing `+0xB7B8` to 200 directly even under `+0x6B1` 1, and `0x68541B` calling `0x694FE0(0x1969, 1, 0)`).
  The danger-jingle branches of `0x68BEA0` in the music's phase (`0x68D025`–`0x68D058`, `0x68D28A`–`0x68D2BD`, groups 3, 4, 5 and 7 on the once-stream) write `+0xB7B8` to 200 while `+0x698` is still 3 and call `0x694FE0(id, 0, 0)`.
  Because `0x694FE0` refuses non-forced jingles in peace, no danger jingle sounds in the music's phase, while the next-frame switch to the ambient loop, the watch and the timer still take effect.
  After the danger jingle (group 3) in the music's phase, every 10 s (`+0xAF78`) the test of the fight's end (`0x678F80`) is asked, and once out of the fight, in the ambient phase, the timer is set to 200 s: the music comes back.
  A crossfade that fails to open in the music's phase sets 200 s too, unless the track it leaves is `ATMO_WOOD`, `_VULCANO`, `_ICE` or `_DESERT` and still plays (then it keeps it).
- **The dungeons** have no rule of their own: their music alternates with their loop; `0x696A90` takes the nature `DUNGEON` (`0x80`) to `ATMO_DUNGEON` by day and `ATMO_WOOD_NIGHT` by dusk and night, and only a nature outside its table takes the dungeons' musics (6520–6523, 6508) to `ATMO_DUNGEON` or `ATMO_DUNGEON_NIGHT`.
- **A crossfade** (`playMusic` with its second argument 0): the stream before, if any, is stopped, the current one becomes the one before, and the new track opens on the current one at volume 0, pan 0.5, looping forever (`AIL_set_stream_loop_count` 0), set to the place where it was last left in calm if the table at `+0x8B4` holds one ("The tracks' places" below).
  At each frame (`0x69C4BB`–`0x69C974`) the new track rises by its target times the frame's time over 7 s and the old falls at its own target's rate, both linear; the crossfade ends when the new stands at its target and the old is gone, while a frame of 0.1 s or more moves neither.
  The target is the id's factor (`+0x6B4`) times the effects' volume (`+0x78`) for a name that starts with `ATMO`, else the music's volume (`+0x7C`).
  The same id already playing is left alone; the immediate path (a fight's music, a music forced by the scripts) stops the current track at once and starts the new one at its target.
  The levels the crossfade weighs are the streams' own, read back from Miles at each frame (`_AIL_stream_volume_pan` at `0x69C4F4` and `0x69C529`), not values the manager keeps.
- **A fight's music** (`0x695E70`, "The fights' music and jingles" below) cuts in at once at full volume unless within 10 s of the last fight's end (`+0xAF70`), at the indoor arena, at music volume <= 0.001, or while the once-stream plays.
  It picks `MUSIC_FIGHT_NUKNUK` and `_KARIBIK` in their regions, `MUSIC_FIGHT05`–`10` by `rand() % 6` in `MUSIC_DESERT01`, else by fight kind and `rand() % 9`; the cycle pauses meanwhile while the timer counts on by day.
  Out of the fight (`0x678F80`: no hostile record within 800 and none attacking) a timer past 180 s is set to 120 s, and `0x697710` ends the fight's music (above), the next fight's music held off for 10 s.
- **The tracks' places** (`playMusic`, its lookup `0x678820`, the reset `0x676E00` and `mss32.dll`).
  The manager keeps where the tracks of the pair of streams were left in a table of 32 records of 12 bytes, from `+0x8B4` up to the phase of the day at `+0xA34`: a place in milliseconds (`+0`), the track's length in milliseconds (`+4`) and the track's sound id (`+8`; the id that `playMusic` is given and names the file by, 6560 for `MUSIC_WOOD01`), which is 0 in a free record.
  The key is the track, neither the stream nor the phase: the region's music and the ambient loops, tracks of the same pair of streams, keep places alike, and so do a fight's track and the scripts'.
  `0x678820` gives the first of the 32 records that holds an id.
  - **Kept** by every call of `playMusic` that gets past its refusals (sound/music off, an id without a file, scripts' control, bit 0 of `+0x64` clear) and past the track already playing, crossfade and cut alike, before stopping or opening anything (`0x69498E`–`0x694A3A`).
    With a current track (`+0x68C` other than 0) and calm set (`+0xAF24`), it takes the track's record or the first free one, has Miles write length and place (`AIL_stream_ms_position`, import `0x8905B8`), and writes the track's id.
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
  - **Freed** by the reset `0x676E00` alone, all 32 at once (place 1, length 0, id 0): at the manager's construction (`0x6765CF`), in the engine's constructor (`0x60AC5A`; made per game by `0x60D6C0`, destroyed by `0x60D740`), on save load (`cEngine::load`, `0x61B6F0`: event `(12, 5)`, and again at `0x61B89C`), and at menu start (event `(12, 2)`, `0x6844AA`).
    A second initializer that calls it, `0x676D00`, has no caller.
    No save keeps a place: the load frees the table, none of its sections belongs to the sound manager, and only `playMusic`, the lookup and the reset touch the table.
    The reset leaves the current track's id (`+0x68C`) and the load its stream, so that the next `playMusic` keeps the place of a track that played through it.
  - The spot loops' stream (`0x695400`, `+0x628`) and the once-stream (`0x694FE0`) keep no places.
  - **Hypothesis**: the place is the one heard.
    Miles reckons it from the stream's offset in its file and its rate of bytes (`mss32.dll`, `0x211118A0`), and how far that runs ahead of the sound for an MP3 stream, and how exactly the stream is set back to it, only the running original can tell.

- **Seen**: docs/re/evidence/sound.md, "Peace stream alternation between music and ambience".

### The fights' music and jingles

The sound manager's update weighs the fight about the hero at each tick (`0x68BEA0`, called from `0x69B770` at `0x69BCCA` in the phases 2 and 3), over the first list's records ("The idle noises" above), and plays the jingles of the `music` profile's groups 3 (`JINGLE_DANGER`), 4 (`JINGLE_FIGHT_NORMAL`), 5 (`JINGLE_FIGHT_HARD`) and 7 (`JINGLE_FIGHT_EASY`) or cuts in a fight's music.

- **Its values.** Over the records within 700 of the place's pixels but the hero's: their highest level (`+0xD50`) and their mean level (`+0xD40`); the measure `m` is that mean less the hero's level (0 without such records).
  The foes engaged `n` (`+0xD96`) are the most of the last five updates' counts, counted as for `FOE_ON_THE_RUN` ("Comments", below).
  A record's motions are its shares of the last 16 updates in per cent (`0x679040`): standing (`+0x5A`), walking (`+0x5C`), running (`+0x5E`) and striking (`+0x62`); its flags' bit 0 marks an active listed record (`0x684182`, `0x684284`) and bit 1 marks a hired follower (`+0x1F4` bit `0x100`, `0x5943EF`).
- **Its timers**, seconds that fall by each frame's time while above 0 (`0x69BC16`): the danger's and the easy fight's jingle `+0xAF58`, the normal fight's `+0xAF60`, the hard fight's `+0xAF68`, and the fight's music held off `+0xAF70`; the quiet `+0xB7C0` counts the time with no foe engaged.
- **The calm** `+0xAF24`: 1 at the reset (`0x676EC4`) and at the end of every update out of the fight (`0x678F80`), which also ends a fight's music that plays (`0x697710`); 0 at the sound event (1, 2), the one event of the type 1 that the handler takes (`0x68224A`).
  The engine posts that event as it takes its own event (`0x20`, 16) of the value 1, a strike's, unless its mark of the strikes holds (`0x613210`: bit `0x40000000` of the engine's `+0x54`, which it then sets; **confirmed**).
  The creatures' events handler makes the engine's event with time 5 for every event 5 a creature takes, before strike resolution (`0x531EE6`–`0x531F2B`; docs/re/fight.md, "A strike's resolution").
  This covers any blow or shot reaching a live non-talking target within 1,500 of a hostile attacker (`0x548F60`), whoever the two are in single-player, hero or not.
  The mark falls 5 s after the last such event (the engine's `+0x154`, counted down by its timers `0x60DF00` while the game's time does not stand; they then post the sound events (1, 4) and (1, 3), taken by nothing).
  The hero's fight stance starts those 5 s again every 0.3 s while it holds with a hostile listed: the engine's event (`0x20`, 16) of the value 2 with a second value of 1 sets the stance's mark `0x80000000` and the same timer, and posts the sound event (1, 1), taken by nothing (`0x613290`; docs/re/motions.md, "The fight stance").
  So the calm is lost at a strike that comes with the mark clear, the first of a fight, or one more than 5 s after the last strike and the last of the stance, and is back at the next update that finds the hero out of the fight; a strike under the mark leaves a calm that came back meanwhile.
  What else reads the engine's two marks was not looked for.
- **A jingle** is a variant of its group in the profile 1 (`music`) or 2 (`jingle_extension`, eight more of each), rolled at even odds at each update (`1 + (rand() & 1)`), played once on the once-stream (`0x694FE0(id, 0, 0)`), and none while one plays there (`0x679260`).
  In the music's phase, both danger-jingle branches (`0x68D025`–`0x68D058`, `0x68D28A`–`0x68D2BD`) first set `+0xB7B8` to 200 s while `+0x698` is still 3 and then call `0x694FE0(id, 0, 0)`, which returns 0 in peace without playing the jingle, leaving only the next-frame switch to the ambient loop, the watch and the timer to take effect.
- **After a quiet minute**: as foes engage after more than 60 s without any, in the ambient phase, without a fight's music, and unless the region's music is `MUSIC_VILLAGE_SIEGE_MILITARY`: one foe plays the easy fight's jingle (its timer 30 s), two or three the normal (45 s), more the hard (60 s); the quiet starts again at each update with foes engaged.
- **Once a second** (`+0xD68`), without a fight's music:
  - Where the highest level is at least the hero's plus 4, with foes engaged, each hostile record within 700 of that level: walking or standing above 50, in the ambient phase, its timer out and calm, plays the danger jingle (45 s).
    Else running above 50 or striking above 30: in the ambient phase and calm, the hard jingle at its timer (45 s); in the music's phase and calm, unless under military siege, the danger jingle (5 s) and the watch below; not calm, within 500 and highest level above the hero's plus 5, a fight's music of kind 2 at once, hold-off cleared.
  - With foes engaged and a music's volume above 0.001: one or two with `|m|` at most 1, in the ambient phase at the danger's timer, the danger jingle where calm, else the easy one (45 s each); one or two with `|m|` above 1, the level's test where `m` is above 10, else nothing.
  - Three to five with `m` at most 2: a fight's music of the kind 0 for an even roll (`rand() & 1`) with four or five, else the normal fight's jingle in the ambient phase at its timer (60 s), or in the music's phase, unless under the military siege, the danger jingle (its timer 4 s) and the watch below.
  - Three to five with `m` above 2 and at most 10: kind 1 for an odd roll, else the normal fight's jingle just above; six or seven with `m` at most 10: kind 1 for an even roll, else in the ambient phase the hard jingle at its timer (60 s), or kind 2 with the hold-off cleared.
    More than seven: kind 2; three to seven with `m` above 10: the level's test.
  - **The level's test**: the hold-off cleared, and where the foes' mean level stands above the hero's by more than the difficulty allows (bronze 10, silver 15, gold 20, platinum 25, niobium 30; `0x182EE44`), `MUSIC_WRONGLEVEL` (6569) by a crossfade (`playMusic(6569, 0, 0)`), which counts as a fight's music where it opens; within, the kind 2.
    With the manager's `+0x8A` set (at `0x6846D7` by sound event (12, 7) from `0x60EBB9` in multiplayer alone, where `0x182EBEC` is non-zero and `active_class + 0x37F8` is 1) the kind 2 at once.
- **The watch** (`+0xAF80`): after a danger jingle in the music's phase, every 10 s (`+0xAF78`) the test of the fight's end, and once out of the fight, in the ambient phase, the alternation's timer to 200 s, so that the music comes back.
- **A fight's music of a kind** (`0x695E70(kind, 0)`): `MUSIC_FIGHT_NUKNUK` in `MUSIC_NUKNUK`'s sectors and `MUSIC_FIGHT_KARIBIK` in `MUSIC_KARIBIK`'s, in `MUSIC_DESERT01`'s one of `MUSIC_FIGHT05` to `10` by `rand() % 6`, else by the kind and the parity of `rand() % 9` (the table at `0x9DF15C`): the kind 0 `MUSIC_FIGHT01` odd and `05` even, 1 `04` and `06`, 2 `02` and `03`.
  It cuts in at once at the music's level (`playMusic(id, 1, 0)`), taking the place of the region's music and the ambient loop, and refuses as "The peace stream's alternation" above tells.

## The volumes

The options window's side is in docs/re/menus.md, "The options window".

- The sound manager (`0x6770E0`) keeps three levels from 0 to 1, the volumes it hands Miles, which Miles raises to the power 5/3 ("From the manager's level to the sound card" below): the effects' `+0x78`, the speech's `+0x74` and the music's `+0x7C` (**confirmed**).
- `initApp` sets them right after the manager starts, from `Settings.cfg`'s `MUSICVOLUME`, `SFXVOLUME` and `VOICEVOLUME` times 1/128 (`0x8906F8`), through `0x677750`, `0x677A60` and `0x677FB0` (`0x817230`, `0x81724A`, `0x817264`), then `0x6780C0(SOUNDQUALITY)` and `0x6902F0(SOUND == 0)` (**confirmed**).
- The options window's draw `0x716E00` calls the same setters with the slider's position over 126, only for a slider that took the press the draw sends it while the left button is held; the window's input calls none, so a slider moved by the wheel or the keys changes what OK writes but not the level heard until it is next pressed, or the next start (**confirmed**).
- Every setter does nothing while the sound failed, the mute `+0x11` or the block `+0x89` is set, or the application is inactive (`+0x69C`; `0x6934A0`) (**confirmed**).

### The effects' volume (`0x677A60`)

- It needs the samples' permission (`+0x64` bit 1); it shifts every one of the 28 channels' samples playing, but the line by name's (`+0xB7E0`), by the change, `level + (new − old)` held to 0…1, and stores `+0x78` (**confirmed**).
- It sets the playing streams whose name past `SOUND_FX_` starts with `ATMO` (the current and the previous peace streams and the spot loop's `+0x628`) to their factor times the new level (**confirmed**; the previous stream's factor is looked up by the current one's id, a slip).
- `playSFX` (`0x693510`) starts every sample at `+0x78` times its place's volume: `+0x78` in the middle, `(+0x84 + 0.25) × +0x78` placed in the middle (1.0 × `+0x78` at the default listener's 0.75), the place's volume at the factor 1 times `+0x78` at a creature or another object, 0 where the manager holds no record of it (**confirmed**; "A sound's place" above).
  UI clicks (`0x72B560`, `0x7172F0`, `0x6847A4`), pickups and inventory (`0x67A8DE`–`0x67AEDE`, `0x5D8000`), potions (`0x5CAA60`), level-up, `InfoPlayer` mode 3 (`0x4AE671`), weapon-art own cries (`0x6828D6`–`0x682A7A`) and queued `PlaySound` (`0x59ED61`) all pass placing flag 0, playing at zoom-independent `+0x78`.
  **Seen**: at zooms 0.5 and 2.0 with `SFXVOLUME` 64, UI inventory sounds, healing potion and `PlaySound` passed placing flag 0 and set Miles volume 0.5 identically, while footsteps scaled with zoom (docs/re/evidence/sound.md, "UI, potion, and PlaySound volumes across zooms 0.5 and 2.0").
- The update re-places every positional channel at its place, by the channel's factor, times `+0x78` (`0x6A0035`); the rain's loop and the idle effects (`0x6772D0`), the water's loops (`0x6906C0`), the ambient loops' start (`0x6945C9`) and their crossfades (`0x69C1B2`–`0x69C9C5`) read it too (**confirmed**).
- Its kind: interface sounds, weapons, footsteps, doors and items, creature voices and idle noises (heroes' grunts and critical-hit cry included), hero's breath, spells', arts' and objects' sounds and loops (**confirmed**).
  It also scales idle ambience, rain and thunder, water loops, ambient and spot loops (`ATMO_*`, `ATMOSPOT_*`) at their factor, scripts' queued `PlaySound`, and lines by name holding `_SFX`.

### The speech's volume (`0x677FB0`)

- It needs the samples' permission, stores `+0x74` and sets the line by name that plays to it (**confirmed**).
- Its one reader is the lines by name (`0x693FE0`), which play in the middle at `+0x74`, each stopping the one before: the hero's comments and battle cries, `ENEMYKILLME`, the hirelings' clicks and remarks, the foes' flight's comment, the dialogues' voice-overs and the scripts' `PlaySound` outside the anim mode (`0x4A9730`), and the choice of the hero's introductions (`0x67E466`).
  A name holding `_SFX` starts with placing flag 1 and object = speaker id without updating `+0xB7E0`, is overwritten on frame 0 in 2D to `+0x78` held to 0…1 at pan 0.5 (`0x694446`–`0x694497`), and is then re-placed at the speaker on the next 0.05 s tick (`0x6A0035`) whenever the manager holds a record for it (**confirmed**).

### The music's volume (`0x677750`)

- It needs the streams' permission (`+0x64` bit 0), stores `+0x7C`, and sets the music played once (`+0x60C`) to its factor times the new level; while a crossfade runs it stops there, the crossfade reading `+0x7C` each frame; else it sets the current stream and the spot loop's, unless their names start with `ATMO`, to their factor times the level (**confirmed**).
- At 0.001 or below, unless a crossfade runs (`+0x64` bit 2): the setter turns a stream begun to the place's ambient loop (`0x696A90`, the phase 2 where the loop opens) and calls the fight's end (`0x697710`), which at that level returns at once after its roll, so that a fight's music cut in before goes on unheard, its flag `+0xAF4A` held until an end at a level above it (**confirmed**).
- At that level the music played once (`0x694FE0` at `0x69520D`) and the jingles play nothing, a fight's music is refused (`0x695E70` at `0x695EDB`), the fight's end does nothing (`0x697736`), and the weighing leaves the foes engaged alone (`0x68D108`, every branch of "Once a second" but the strongest foes').
  The first phase and every region's event, except under a fight's music, take the ambient loop with no roll (`0x6822CE`, phase 2 at any phase); the ambient phase's switch takes the loop again, which plays on while phase turns to 3 (`0x69BDBE`), keeping the stream on the loop (**confirmed**).
  The threshold compares strictly below 0.001 at `0x6822F2` and `0x69BDBE`, and at or below 0.001 at `0x6822CE`, `0x69520D`, `0x695EDB` and `0x697736`.
- Its kind: the regions' and the fights' music, `MUSIC_WRONGLEVEL`, the scripts' `PlayMusic` of a name not `ATMO`, the pub's and the undead siege's music as loops, the music played once (`MUSIC_DEATH`, the jingles, the fanfares, `PlayJingle`) and the menus' `MENU_ADDON` (**confirmed**).

### The factors

- `0x69AA80` fills a table of an id and a factor at `+0x6B4` once, 1 for an id it does not hold (**confirmed**): the ambient loops 1 except the desert's 0.9 and 0.85 by night, the outdoor arena's spot 0.7 and the cemetery's 0.6.
  By region music: `MUSIC_WOOD01` 0.85; `MUSIC_WOOD03`, `MUSIC_VILLAGE01` and `MUSIC_DESERT01` 0.7; `MUSIC_PILZWALD`, `MUSIC_HAUPTSTADT` and `MUSIC_DRYADEN` 0.8; `MUSIC_NUKNUK`, `MUSIC_WAYTOHELL` and `MUSIC_HELL` 0.6; the Caribbean's, the dungeons' of Nuknuk and the Caribbean, and `MUSIC_PUB` 0.5; `MUSIC_PIRATENPUB` 0.35.
  For fights and jingles: `MUSIC_FIGHT01` 0.8, `02` 0.7, `03`–`04` 0.65, `06`–`10` 0.8, `NUKNUK` and `KARIBIK` 0.7 (`MUSIC_FIGHT05`, `0x1986`, is omitted and defaults to 1), giant spider's 0.5, `MUSIC_WRONGLEVEL` 0.8, `JINGLE_DANGER01` 0.75, and `JINGLE_FIGHT_OVER01`–`16` 0.7.
- At the defaults (64, 0.5) the manager hands Miles half the volume of the highest for the effects and the speech, and half their factor for the music and the ambient loops (**confirmed**); Miles plays a volume of 0.5 in the middle at 0.256 of a sample's amplitude, −11.84 dB ("From the manager's level to the sound card" below).

### The switch (`SOUND`)

- The options' tick calls `0x6902F0(not on)`, `0x678180(on)` and `0x6781A0(on)`; the last two set the streams' and the samples' permissions (`+0x64` bits 0 and 1), with both clear the update skipping its whole body (**confirmed**).
- Off (`0x6902F0(1)`): the mute `+0x11`, which every play function refuses, every sample stopped and every stream paused; on: the mute cleared and the paused streams resumed where they stood, the stopped samples lost (**confirmed**).
- The start gives the mute alone (`SOUND : 0`), a stream that never opened not starting as the tick turns the sound on (**hypothesis** for the menus' music).
- The sliders change no level while the sound is off, and turning it on keeps the levels it had (**confirmed**).
- The movies' audio goes to DirectShow's own renderer (`0x6A0D80`, `AMMSF_ADDDEFAULTRENDERER`), at no volume of these and not silenced by the switch (**confirmed** the calls; **hypothesis** that it is heard so).
- Suspension for loads and movies (`0x67A7A0` command `0xC`, sub-command 8, `0x6846E3`–`0x68478D`; called by `cEngine_ctor` at `0x60AC8C`/`0x60C74B` and `0x6A16E0` at `0x6A1751`/`0x6A1F1C`).
  Value 1 stops all 28 SFX channels (`0x697410`, `0..27`) and pauses every playing stream among the six slots at `+0x5D4` (stride `0x1C`, `0x679940` == 1 → `AIL_pause_stream(..., 1)`) without fading or setting mute `+0x11`.
  Value 0 resumes every paused stream among those six slots (`0x679940` == 2 → `AIL_pause_stream(..., 0)`) without checking mute `+0x11` and without restarting stopped SFX (**confirmed**; **seen** across a new-game load in docs/re/evidence/movies.md, "New Ancaria game movie and Pre_Tutorial order").

### The quality (`SOUNDQUALITY`)

- `0x6780C0(quality)` keeps the quality in the manager's word `+0x82` and turns the 3D sound on for 2 alone (`0x6928B0(1)`, else `0x6928B0(0)`) (**confirmed**).
- Ten places of the manager's code test `+0x82` and do nothing at the quality 0, the options' low (**confirmed**):
  - The creatures' voices, with the hero's comments in the fight, its critical hit's cry, and hero death's `MUSIC_DEATH`, `ENEMYKILLME`, fight-music end and peace-stream turn (`0x6852B0`, at `0x6852E2`).
    **Seen**: Gladiator death in Bellevue at `SOUNDQUALITY` 0 hit `0x6852E2` with 0 and called neither `0x694FE0` nor `0x693FE0` (docs/re/evidence/sound.md, "Hero death silent at SOUNDQUALITY 0").
  - The idle noises of both lists (the update, at `0x69CB23`).
  - The footsteps (`0x68EB90`, at `0x68EBBF`).
  - The objects' opening and closing (`0x695800`, at `0x695865`).
  - The fires' loops (`0x690420`, at `0x690451`).
  - The water's loops and their count (`0x6906C0` at `0x6906E4`, `0x690690`).
  - The quake's rumble (`0x697220`, at `0x697264`).
  - The hero's breath and its comment on the foes' flight (`0x68BEA0`, at `0x68D571`).
  - `REJECTNQ` (`0x696060`, at `0x6960A4`).
- No other test of `+0x82` exists in the manager's code (`0x676000` to `0x6A1000`), so the weapons', spells', arts', items' and interface sounds, the lines by name of the world and the music other than hero death's `MUSIC_DEATH` play at every quality (**hypothesis**: a test outside that range would not show).

### From the manager's level to the sound card

The sound library is `mss32.dll` (Miles Sound System 6.6g; **seen** in docs/re/evidence/sound.md, "Miles mixer and volume trace setup").

- **The API.** Every sample, line by name and stream plays through Miles: `Sacred.exe` imports no function of DirectSound, waveOut or another sound library, nor Miles' master volume (`AIL_set_digital_master_volume_level`) (**confirmed** by the imports).
  The manager opens Miles' digital driver at its rate, bits and channels (`+0x68`, `+0x6C`, `+0x70`) through `AIL_open_digital_driver` after `AIL_set_preference(15, 0)`, Miles' DirectSound output rather than waveOut (`0x692290`, the calls at `0x6922D6` and `0x6922EA`) (**confirmed**).
  Where that fails it tries `AIL_waveOutOpen` (`0x692368`): a driver of it whose name holds `Emulated` it closes and opens again over waveOut (`0x6923B0`–`0x6923FF`), and an open that fails it tries again over waveOut, then at half the rate while that stays at 11,025 Hz or above (`0x692401`–`0x69244A`) (**confirmed**).
  The digital driver is `DirectSound - MSS Mixer` at 44,100 Hz, 16-bit stereo (`AIL_digital_configuration`; manager fields 44,100, 16 and 2), with master, dry and wet levels 1 (**seen**, docs/re/evidence/sound.md, "Miles mixer and volume trace setup").
  Miles mixes every voice in software and hands DirectSound the mix: its buffer (`AIL_get_DirectSound_info`) is the primary 44,100 Hz 16-bit stereo buffer without volume control (capabilities `0x19`, `GetVolume` refused).
  No DirectSound `SetVolume`, `SetPan` or `SetFrequency` is called in `mss32.dll` (**confirmed**; **seen**, docs/re/evidence/sound.md, "Miles mixer and volume trace setup"; **hypothesis** that secondary buffers share the primary's methods).
- **The game's side.** A level reaches Miles as `AIL_set_sample_volume_pan(sample, v, pan)` or `AIL_set_stream_volume_pan(stream, v, pan)`, `v` from 0 to 1, the game holding it there, and the pan from 0, left, to 1, right (**confirmed**; **seen**, docs/re/evidence/sound.md, "Miles mixer levels and peak amplitudes").
  The line by name starts its sample through `playSFX` at the volume 0 (`0x693EFF`) and sets it in the same call to the speech's `+0x74`, held to 0…1, at the pan 0.5 (`0x694437`; a name holding `_SFX` to the effects' `+0x78` at `0x694497`, then re-placed at its speaker on the next 0.05 s tick by `0x6A0035` because it carries placing flag 1).
  `playSFX` sets a sample to its place's volume times `+0x78` (`0x693E40`), and the update sets it so again at each tick (`0x6A009E`) ("A sound's place" above); a stream gets its factor times the music's or the effects' level ("The factors" above).
- **Miles' law** (`AIL_set_sample_volume_pan` at `0x211150D0`, its body `0x2112AD60`; **confirmed**): Miles keeps `v` and the pan, and makes the levels of the two channels `left = v^(5/3) · (1 − pan)^0.3` and `right = v^(5/3) · pan^0.3`.
  At the pan 0.5 exactly it makes both `v^(5/3) · 0.8122522`, which is 0.5^0.3; the constants are 1.6666666 (`0x2114C020`), 0.3 (`0x2114C010`) and 0.8122522 (`0x2114C018`), the powers taken by the C library's `pow`.
  `AIL_set_stream_volume_pan` (`0x2111AFA0`) passes its stream's sample to the same function, so that the streams follow the same law.
  A sample is made at the volume 1 and the pan 0.5 (`0x2112AB20`), so at 0.8122 on each channel until the game sets it.
- **The mixer** (`0x2112C1A0`, levels at `0x2112C218`–`0x2112C29B`; **confirmed**): each channel's level is multiplied by driver master volume (`+8`) and dry levels of driver (`+0x118`) and sample (`+0x78`), then by 2,048, rounded and clamped at 2,048.
  Each of those three levels is 1 when Miles opens a driver or sample (`0x2112F357`–`0x2112F360`, `0x2112AB8D`) and never changed by the game.
  `MIXER_copy` (`0x211401FF`) shifts the 32-bit sum of the voices right by 11 and saturates it to 16 bits: a voice at the level 2,048 plays its sample unchanged, no level plays above it, and the sum of the voices clips at full scale.
- **In decibels**, a voice in the middle plays its sample at `20·log10(v^(5/3) · 0.8122) = (100/3)·log10(v) − 1.81` dB a channel: −1.81 dB at the volume 1, −11.84 dB at 0.5, each halving of the volume 10 dB down rather than 6 (**confirmed**).
  A sound wholly to one side plays at `v^(5/3)` on that channel and nothing on the other, 1.81 dB above the middle's.
- **Seen**: the mixer's channel levels match the law to the integer across speech, effects and ambient loops, peak amplitudes match the 2,048-scaled output without clipping, and lines by name play at pan 0.5 and their sample's own rate of 44,100 Hz (docs/re/evidence/sound.md, "Miles mixer levels and peak amplitudes").
- **The highest levels.** The options' highest, 125, is 125/128 at start and 125/126 once a slider moves ("The volumes" above; 125/128 **seen**, docs/re/evidence/sound.md, "Miles mixer levels and peak amplitudes").
  A line by name then plays at −2.15 dB or −1.92 dB, a sound at the hero at zoom 1 at −6.31 dB or −6.09 dB (0.75 of effects' level), and the curve with `v` 1 at −1.81 dB (**confirmed** by the law).
- **The rates.** `playSFX` sets a sample's rate to its own times its rate's factor plus 0.5 (`0x693E7F`, and `0x693F3E` on the path of the samples started at volume 0), the line by name passing factor 0.5 (its sample's own rate).
  Miles' mixer resamples each voice to the driver's 44,100 Hz itself: its step is `rate × 65,536 / driver_rate` (`0x2112C2A8`–`0x2112C2C3`), taken as 1 within 131/65,536 (0.2 %, `0x21156660`), else resampled with Miles' filter, which is on (`0x211566DC` 1) (**confirmed**; filter and threshold **seen**, docs/re/evidence/sound.md, "Miles mixer levels and peak amplitudes").
  DirectSound resamples no voice of its own: it takes Miles' mix at 44,100 Hz (**seen**, docs/re/evidence/sound.md, "Miles mixer levels and peak amplitudes").

## The sources: what plays

Sound names are the client's table (`0x964870`); the profiles are `sndProfiles.pak`'s slots.

### The play functions and their callers

| Function | What it does | Call sites |
|---|---|---|
| `0x693510` `playSFX` | plays a sound id: (id, a flag that takes the first channel where none is free, the rate's factor, the pan of a sound not placed, the flag of a placed sound, the object's id or −1 for the middle, the place's factor, the flag of a loop, a ninth never read); the rate is the sample's times (factor + 0.5); "A sound's place" above | 217 in 81 functions |
| `0x6934E0` | the same of its first seven arguments, looped, until `0x697410` stops its channel | 40 |
| `0x4261D0` | a profile's group: one of its 8 slots by `rand() & 7` | 83 in 8 functions |
| `0x425EC0` | an item type's profile (`items.pak +0x24`), else, once, a random weapon of the type's `Weapon.pak` kind (`+0x85`): the group's slot by `rand() & 7` | 9 |
| `0x693FE0` | a line by its name (lines by name; most MP3s, `BATTLECRY` and `ENEMYKILLME` WAVs), one at a time (`+0xB7E0`, the speaker `+0xB7E2`) | 507 in 7 functions |
| `0x694510`, `0x694FE0` | `cMSS::playMusic`; a music once (docs/re/sound.md) | — |
| `0x67A7A0` | the sound manager's events: (type, sub-command, values…) | 154 posts |

**Seen**: during play, `0x67A7A0` is called about 1,500 times a second, mostly with event types 6 and 4 (docs/re/evidence/traces.md, "Fight, drop, and sound traces in a Seraphim new game").

The events of `0x67A7A0` that play: 2 the region's music; 5 sub 1 an art's own cry and battle cry, 5 sub 2 the swing; 7 the runes' reading; 8 and 9 the hero's comments and the interface's and the items' sounds (below); 12 sub 2 the menus' music and 12 sub 8 load and movie suspension ("The switch (`SOUND`)" above); 13 the statics of a profile; 14 sub 2 the interface's windows.
Event 9 handles sub-commands up to `0x15` by one switch (`0x15` sets `+0x84`, the volume at the listener, from 50 to 200, via `cWorldView_setZoom` and `addZoom`: zoom in hundredths, below) and `0x25` to `0x100` via byte table `0x684B58` and jump table `0x684AF8`.
Only `0x25`, `0x26`, `0x30`, `0x35`, `0x3F`, `0x40`, `0x42`, `0x44`, `0x46`, `0x47`, `0x49`, `0x5C`, `0x5D`, `0x80`, `0x81`, `0x83`, `0x84`, `0x85`, `0xCA`, `0xCB`, `0xCC` and `0x100` have a case; `0x11`, `0x13`, `0x14`, `0x16`, `0x17`, `0x20`–`0x24`, `0x43`, `0x82`, `0xC0`, `0xC8` and `0xC9` are posted by the client and play nothing.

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
| Voices, idle noises, swings, hits, parades, shots | `0x6852B0`, `0x69B770`, `0x67A7A0` (5, 2), `0x5320B2` | creatures' profiles, weapons' 1, 2, 3, 5 | above |
| Heroes' `HITENEMY`, `BATTLECRY`, `ENEMYKILLME`, `MUSIC_DEATH` | `0x6852B0`, `0x67A7A0` (5, 1) | by name | above |
| Footsteps of the hero, rain, thunder, quake, menus, dialogues' voice-overs, introductions | `0x68EB90`, `0x41A4F0`, `0x419A70`, `0x697220`, `0x69B770`, `0x4A9730` | 102/103, 101, 200–204, 209, 7015–7018, `IDLEFX_*`, by name | steps, weather, menus, dialogues |
| Weapon's `MISS` on an animal | `0x532731`–`0x5329D0` | the striker's weapon's 0 | a strike that does no damage to an animal, of 78 weapon types by their names |
| The hero's critical-hit cry | `0x6852B0`, `0x686F4F`–`0x686FC9` | 16301 or 16302 | the hero takes `CRITICALHIT` |
| Doors open and close | `0x44BCD0` → `0x695800` | 602–604, 606–608, groups 1 and 3, by the type | a door turns |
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
| The medium spider's shot (`GIANTSPIDER_FOOTSTEPS01` to `04`) | `0x4E0300`, `0x4D3CD0` | 1242, 1243, 1248, 1249 | its shot of 801, in its melee and ranged states |
| In-game idle ambience | `0x69B770` (`0x69FBC0`–`0x69FF5F`) | `IDLEFX_*` | every 0.5 s, by the region's music and the day |
| Water ambience | `0x6906C0`, the count from `0x690690` | 216, 217, 218 loops | water cells drawn |
| Waterfalls | `0x69B770` (`0x69F88C`–`0x69F90D`) | 208 loop | six `WAFA_*` names (seven types, two sharing the fifth) within 1,150 |
| Fires, element stones, stargates | `0x690420`, `0x69B770` (`0x69F9EF`–`0x69FAB0`) | 210, 213, 214, 215, 2087 loops | such an object within 300 or 1,150 |
| Crows and bats over the camera | `0x41F1B0` | 126; 103 or 104 | their flight |
| The hero's horse | `0x68EB90`, (9, `0x25`), (9, `0x26`) | 105; 7012–7014; `NOTMYHORSE` | riding, the whistle, another's horse |
| Hero's comments in the fight | `0x6852B0`, `0x68BEA0` | `KILLENEMY`, `BOSSMOB`, `ENDMOB`, `ENEMYHITME`, `ENEMYTOOSTRONG`, `ENEMYTOOWEAK`, `ENEMYTYPE`, `BREATHING`, `FOE_ON_THE_RUN`, `ENEMYFLEES` | below; `ENDMOB` never plays |
| Hero's comments in the world | (9, `0x30`, `0x35`, `0x3F`, `0x40`, `0xCC`, `0x100`), `0x696060` | `REGIONTOOSTRONG`/`WEAK`, `REGIONPACIFIED`, `APPROACHQLOC`, `GETNQ`, `COMEINTOTOWN`/`VILLAGE`, `CANCELMYIDLE`, `REJECTNQ` | below |
| Hero's comments on items and damage | (8, 1–4), (9, 4, 6, 7, 8, `0xCA`, `0xCB`) | `CM_*`, `NOTMYITEM`, `NOTMYITEMLVL`, `NOARMOR*`, `NOWEAPON*` | below; no code posts the `CM_*` lines |
| Companions' click lines, equipment remarks | (9, `0x5C`), (8, `0x10`) | `*_HIRELING_ONCLICK*`, `SFX_CLICKMYSH*`, `*_EQUIPINVALID*`, `SFX_GIVE*` | a click on a companion; its equipment; no code names a `*_EQUIPINVALID*` line |
| Interface windows | (14, 2) | 7000, 7104, 7106, 7108–7112 | a window or a page shows, a bar's button is pressed |
| Inventory | (9, 1, 2, 3, 5), `0x5D8000`, `0x5CAA60` | `UI_INV_*`, 7001/7003/7008, 7006 | an item put, refused, used; a potion drunk |
| Runes read | `0x5CD100` → (7, 2) | 7010 (7009, 7011 by 7/3, 7/1) | a rune whose art the reader cannot learn |
| Compass pointer, quest book | (9, `0x46`), (9, `0x81`) | 7027, 7117 | the pointer; a quest's item picked up (`cCreature::pickupItem`, below) |
| Quest's fanfare | `0x46CBE0` → (9, `0x42`) | 6541 or 6542 (music once) | `ExitQuest` of a side quest |
| Scripts' music | `PlayMusic` (127, `0x4ADAA0`), `PlayJingle` (128, `0x4ADD60`), `SetScriptSoundControle` (129, `0x6791C0`) | a music by name | as the script runs |
| `InfoPlayer`'s sounds | `0x4AE350` | mode 3: 7000 | a notice |
| Death extras | `0x53ECA0`, `0x4E8DA0`, `0x5334DD`, `0x536362` | 7029, 3000, the killer's weapon's 7 | below; the killer's weapon's group 7 is empty in every profile |
| Boss and odd sounds | `0x5A3840` → 11426/11427; `0x7BCBC0` → 16303; `0x797179` → 2050; `0x77BD60` → 710/711; `0x5BB010` → 708/2070; `0x4E3DB9`, `0x77AE90` → 11122; `0x79F160` → 206 | as paired | below |
| Music's alternation with the ambience | `0x69B770` (head), `+0xB7B8` | `PEACE` and the `ATMO_*` loop | every 180 s by day |
| The listener's volume by the zoom | (9, `0x15`) from `cWorldView_setZoom` | every placed sound | the zoom changes |

### The sources' facts

#### The fight

- **The animals' parade** (`0x532731`): a strike that did no damage plays, for most targets, the striker's weapon's `PARADE` (`0x425EC0(type, 2)`) or the fist's (`0x4261D0(502, 2)`).
  For target types 512, 536, 543, 545, 567–570, 573–582, 584–588 and 591 (`0x53274E`–`0x532850`), it searches the striker's weapon type name (`0x43CED0`) from its 13th character, past `TYPE_WEAPON_`, for strings at `0x956024`–`0x956038` (`SWORD`, `MACE` and `AXE` read in code, `DAGGER` among them).
  If one is found, it plays the weapon's `MISS` (`0x425EC0(type, 0)`) at the target; else nothing.
- **The hero's critical-hit cry**: when the hero is the speaker of group 3 (`CRITICALHIT`), `0x6852B0` plays 16301 or 16302 at even odds at the hero, at the voice's rate factor `0.45 + (rand() % 10) / 90` (`0x686F75`), before the line's own test, and stops whichever line by name plays on `+0xB7E0` (`0x693FB0`, including dialogues).
- **The killer's weapon at a death** (`0x5334DD`, `0x536362`): `0x425EC0(the event's weapon type, 7)`, which every weapon profile leaves empty: silent (**hypothesis** for the argument).
- **Death by fire** (`0x53ECA0`, the death's action, the action 6 of the AI's switch at `0x539918` in `0x5375C0`): an effect `0x50` at the creature and `DIEFLAMES` (7029) at it, at a rate factor of 0.5 (three sites).
  With the action's sub-mode (`+0x152`) set and the creature standing (`+0x241`, `+0x214` 0), its type (`+0x10`, 32 to 143) chooses a case via byte table `0x542A30` (`0x542A14`): fire ghoul 73 (`feuerghul.grn`) makes FX object 856, the effect and the sound unless its flags word (`+0x1F4`) has bit `0x2000`.
  Magic skeletons 48, 80 and 81 and undead goblins 142 and 143 each play it where their most health (`+0x4D4`) is 0, burning away at their last death rather than rising (docs/re/fight.md, "The undead that rise again").
  So it is not a death by fire's damage but these types' end.
- **`CHAR_SPLASH`** (3000) plays in `0x4E8DA0` (called from `addExperience`, the gold's handler, the deaths, the arrows and the save's load), a creature's burst, with an effect `0x27` at the creature and the event (6, 7); docs/re/fight.md, "The other deaths of class 5", reads the burst.

#### The listener and the zoom

- (9, `0x15`, z) from `cWorldView_setZoom` (`0x6281AE`), `cWorldView_addZoom` (`0x628393`) and `0x6288F0` (`0x628BB9`) sets the volume at the listener `+0x84` from z held to 50…200: `1.0 − (z − 50)·0.005` below 100, 0.75 at 100, `0.75 − (z − 100)·0.0025` above (`0x67C105`).
  `z` is the zoom in hundredths, `cWorldView_setZoom` sending its `+0xB60`, held to its bounds, times 100 truncated (**confirmed** at `0x62817B`): 1.0 at zoom 0.5, 0.5 at 2.
  As the hearing distance is `+0xB790`·(1.5 − `+0x84`) and the curve's points follow `+0x84` (docs/re/sound.md, "A sound's place"), the zoom changes how loud and how far every placed sound is heard: zoomed in a sound at the listener is louder and heard less far, zoomed out quieter and heard further.

#### The objects

- **`0x695800(type, object, group)`** plays only the groups 1 and 3, at the object (its id), at a rate factor of 0.45 + (`rand() % 10`)/90, the volume 1.
  By type (comparisons before the switch at `0x6958E4` and switch at `0x695B00`): 5200–5213 and 5220 (`0x1450`–`0x145D`, `0x1464`) take chest 605; 5214, 5215 shrine 609; 5218 vase 610; 5222 book stand 611; 5216, 5217, 5219 and 5223–5226 `GRAVE_OPEN01` or `02` (324, 325) at even odds whatever the group.
  Doors take: 5674 (`0x162A`) grid 603; 5673 and 5749 barn 604; 5700–5709, 5740 and 5741 fence 606; 5720–5729 iron door 607; 5743 and 5745 wooden fence 608; 5650–5672, 5675–5699, 5710–5719, 5730–5739, 5742, 5744, 5746–5748 and 5750–5758 wooden door 602; any other type whose name holds `TYPE_OBJECT_DOOR` wooden door 602; the rest nothing.
- **The doors** (`0x44BCD0`): the open plays group 1 before the clip `0xAA`, the close group 3 before `0xAB`, at the door.
  Every door of category 10 has a profile except secret door 5221 (`TYPE_OBJECT_S_DOOR`): the 118 others' names in the types' table (`0x8EC328`, read by `0x43CED0`) hold `TYPE_OBJECT_DOOR`, so the addon's dwarves' doors 5759–5766 (`TYPE_OBJECT_DOOR2_*`) and the second desert gate 5783 sound as wooden doors (**confirmed** on `Items.pak`).
- **A locked trigger** (`0x415F00`, `cTrigger::setState`): a trigger of the flags `0x44` with a key (`+0xC`) that the hero lacks (`0x5DF1D0`) plays `DOOR_CLOSED01` or `02` at even odds in the middle, if its flag 4 is set.
  It never sounds (**confirmed**): no trigger ever has a key, as docs/re/containers.md, "The triggers' keys", tells.
- `0x695800`'s other callers open the chests and the like: the objects' receive `0x44BCD0` as a click opens a container (docs/re/containers.md), `SetObjState` (`0x48AE90`, `0x48B278`) and `SetTriggerState` (49, `0x4968A0`, the walker's case `0x476138`).

#### Items, gold and levels

- **The gold's handler** (`0x57FD80`): past its integrity test it adds the amount (a loss held at gold held, a gain held below `0x7FFFFFFF`) and posts (9, `0x83`) for the local hero's stats while global `0xAACF94` is 0, whatever the amount.
  Every change of the hero's gold through it sounds 7100: gold pick-up, purchases and sales at a merchant (**seen** at the merchant of 50,40, one 7100 each, purchase window show and item moves silent), smith's work, combat master's combo, resurrection toll above 0 (`0x53E52C`), Shift and set 53 sales, gold dropped from statistics, and scripted `AddGold`.
- **`cCreature::pickupItem`** (`0x558080`, docs/re/items.md, "Picking up") posts: a quest item (9, `0x81`) → `UI_QUESTBOOK_WRITING` (7117); gold via `0x57FD80` → (9, `0x83`) `GOLD01` (7100) at rate factor `0.3 + 0.4·rand() / 32767`; an item worn at once (9, 5, category `0x426220`, `items.pak +0x2E`).
  Onto cursor or into pack it posts (9, `0x80`) → `PICKUP01` (7103) at `0.4 + 0.2·rand() / 32767` (as 7117); no room (8, 3) → `CANTCARRYMORE` more than 2 s since the last; category 14 (9, `0x82`) → nothing.
  All play in the middle (the creature −1), the volume 1.
- **(9, 5) and (9, 1)**, an item by its category: 6, 18, 19, 21, 23, 24 `UI_INV_PUTCLOTHES01` (7116); 8 `UI_INV_PUTRING01` (7007); 9 `UI_INV_POTION01` (7019); 13 `UI_INV_PUTSHIELD01` (7115); 14 `UI_INV_PUTKEYS01` (7114); 16 `UI_QUESTBOOK_TURN02` (7107); 17 `UI_INV_PUTHELMET01` (7113); 20, 28 `UI_INV_PUTAMULET01` (7020).
  The rest play `UI_INV_PUTMETAL01` (7005) at `0.45 + 0.1·rand() / 32767`, the others at 0.4 to 0.6.
  (9, 2) plays `UI_INV_PUTFAILED01` (7004), posted by the backpack's grid on a left press with an art or combo on the cursor (`0x6C092B`, doing nothing else) and by the players' trade grid (`0x6EA79C`); (9, 3) plays 7005.
- **A rune's drop** (`0x559BF0` at `0x55A4BD`, the drop's call, docs/re/items.md): only inside the random drop branch (`param_2` 0, never on forced `SetDrop` category-28 runes), when the roll makes a rune of the 123 at `0x9565A0`, the dying creature is not 516, 592 or 593 and `0x43AF10` is non-zero, `DROPRUNE` (7028) plays at the dying creature, rate factor 0.5.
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

The act (`0x522480`, jump table `0x52947C` by spell less 1): 8 and 13 `SERA_HIMMELSFEUER` 2041; 16 `SPELL_BANNKREIS` 2029; 33 `MAGE_BLITZSCHLAG` 2011; 34 `MAGE_ICEBULLETS` 2026; 35 `SPELL_FROSTRING` 2052; 39, 40 `HELF_PFLANZENKONTROLLE` 2061; 42 `HELF_GENESUNG` 2060; 50 `VAMP_SPRUNG_HIT` 2084 (rate factor `0.49 + 0.02·u` at `0x527751`–`0x527788`).
For addon spells: 55 `DWARF_GIER` 2106; 57 `DWARF_EINGRABEN` 2112; 58 `DWARF_PANZER` 2108; 59 `DWARF_STAHL` 2109; 67 `DEMON_SCHREI` 2117; 71 `SPELL_PENTAGRAMMKILLER02` 2095 and `HELF_VERWANDLUNG_HIT` 2064.

The arts' own cries are played by the handler for event (5, 1) (`0x6828E0`, bytes `0x6851F0`, cases `0x6851D8` by art less 1003; posted by `0x4FD0F0` at `0x4FD87A`, `0x4FDE34`, `0x4FE630`).
Each plays in the middle, unplaced (placing flag 0, object = post id), at effects' level and rate factor 0.5, before the battle cry (**confirmed**; **seen**, docs/re/evidence/sound.md, "Battle cries at order, after walking, and over idle lines").
By art: 1003 `JUMPINPULK` 2098; 1009–1011 `NECKBREAKER1` or `2` at even odds; 1012 `HANDOFGOD` 2102 where the maker's record is type 2, else `AURA` 2101; 1013 `WEAPONTHROW_01` or `_02`; 1014–1016 `AURA` 2101; 1004 to 1008 none.
The own cries of 1003, 1009 to 1011 and 1013 make the battle cry sure; `HANDOFGOD` ends the case, so that the Gladiator's 1012 takes no battle cry; `AURA` leaves it to the class's roll.
The swing's event (5, 2) of a striker whose record type is 140 also plays `MAGE_BLITZSCHLAG` 2011, for the classes 1 and 2 of what it holds and at the swing's rate ("The weapons" above).
The executors' sounds (by their jump tables; inner branches unread except as noted): Dark Elf's 1043 `SPELL_TURBOBOOST` 2081 (`0x506770`) plays only for flowers' leaps (types 186 and 333, `0x507DC9`, when clip share left drops below 0.7) and for no other leaper, hero included.
Vampiress's executor (`0x50E6C0`, second switch `0x5146BC`) plays: 1022 `VAMP_VAMPIRISMUS` 2079, 1026–1027 `VAMP_WOLFSRUF` 2080, 1028–1029 `SPELL_TURBOBOOST`, 1030 `VAMP_BLUTBISS` 2076, 1032 `VAMP_SPRUNG` 2083, 1034 and 1035 `VAMP_SHORTCAST` 2078; Dwarf's (`0x514790`, `0x519234`) 1084 `DWARF_WUCHT` 2107; Daemon's (`0x5192E0`) 1103 `DEMON_CAST` twice.
The Daemon's executor calls `playSFX` at `0x51B233` and `0x51B262` alone, both for 1103, the second where a count it makes exceeds 9, each placed at an object of the art (ids 1058 and 1060 **seen**, one 2122 at each of two makings of 1103, 1.8 s into clip 144; docs/re/arts.md, "The Daemon's").
Her 1091 to 1094 and 1097 to 1102 play nothing from their executor; the forms' `DEMON_CAST` comes from object 1014 (`0x7B2901`) and 1091's landing rumble from the weather's quake (docs/re/arts.md, "The Daemon's", 1094, its sounds).
The Vampiress's form posts (9, `0x49`, 1 or 0), which sets `+0xAF48`, under which her battle cries are `BATTLECRY_nn_REALVAMP` (the strings at `0x9D7B44`).

**The battle cry** (**confirmed**, and **seen** where marked):

- The order of a combat art (`KiSpMove`, `0x4FD0F0`) posts the art's event (5, 1) as the art starts, with the maker's side (`+0x1F0`), the class of what its hands hold (`0x546F80`), the art's id, a value of its attack speed (`0x584FE0`) and an id, from one of three places:
  - at the order (its state `+0xFE` 0, `0x4FE630`), where the art needs no distance (its record's 0, or one taken as 0: docs/re/arts.md, "The order's distance"; Ctrl changing no distance) or the maker stands within 10 of the art's distance from its target (120 in the saddle) on the target's level: the id is the maker's (`+0xC`);
  - after the maker walked to that distance, or stepped back to it about a target too near it (the state 1, `0x4FD87A` and `0x4FDE34`): the id is 0 (the function's `EBX`, which is 0 throughout it).
- The handler's case (`0x6828E0`):
  1. `rand() % 10` names the line (`0x6828E5`);
  2. the record of the id's low 16 bits in the manager's three lists (`0x6781D0`), with none nothing more; the lists are cleared to zeros as the manager is made (`0x676FEC`–`0x677013`), so that an unused record holds the id 0 and the type 0, and the id 0 finds the first of them;
  3. the art's id from 1 to 1104 (`0x68291E`–`0x68292B`), else nothing more;
  4. the art's own cry (above);
  5. while a line by name plays (`+0xB7E0` not −1) whose speaker (`+0xB7E2`) is the listener's id (`+0xAF40`, the hero), nothing more (`0x682A86`–`0x682AAA`): the cry gives way to the hero's own line, and not to another speaker's, as a dialogue's voice-over, which it stops;
  6. the record's type (`+0x8`, jump table `0x685200` for 1 to 9; another type nothing more): types 1, 3, 4, 5, 8 and 9 roll one in three (`rand() % 3 == 0`, Daemon at `0x6835F4`), types 2, 6 and 7 one in two (`rand()` even, `0x682ACB` and `0x6831CB`), with no roll after a sure own cry.
     It plays `BATTLECRY_<n+1>_<class>`, `n` the line's roll, as a line by name whose speaker is the id (`0x693FE0`), using `REALVAMP` for types 6 and 7 under `+0xAF48`.
- So an art started at its order rolls its cry, and one started after a walk to its distance takes none, not even the sure one after its own cry, as its post finds an unused record of the type 0, while its own cry still plays, the Gladiator's 1012 then `AURA` 2101 for that record's type 0, not `HANDOFGOD`.
  The id 0 of the two later posts is **hypothesis** a slip of the code, the post at the order carrying the maker's.
- **Seen**: docs/re/evidence/sound.md, "Battle cries at order, after walking, and over idle lines".

The spells' and arts' objects play from their own functions (the particle systems' classes, `0x76A440`–`0x7C3AC0`), grouped by sound:

- `MAGE_FEUERBALL_CAST` (`0x76BE80`) and `_HIT` (`0x76BBD0`, `0x7BF720`), `MAGE_WILDSCHWEIN` (`0x76A440`), `DELF_SOULCATCHER_ABSORP` (`0x76A860`) and `_LOOP` (`0x76AA40`), `VAMP_VAMPIRISMUS_EX` (`0x76D260`), `WATERFOUNTAIN01`/`02` (`0x76E2D0`), `DELF_SCHLACHTENNEBEL` (`0x7709F0`).
- `MAGE_PENTAGRAMM_HIT`, `_CAST`, `_LOOP` (`0x772C40`, `0x773790`, `0x79AB70`), `MAGE_HEALING` (`0x774330`), `TORCHFIRE_LOOP` (`0x7752B0`), `MAGE_FIRECIRCLE_LOOP` (`0x775DF0`), `MAGE_HELLFIRE_LOOP` (`0x776860`), `DELF_GIFTHAUCH_LOOP` (`0x778D10`), `DELF_VERWIRRUNG_LOOP` (`0x7792C0`).
- `FIREGHUL_FLAMEBREATH` (`0x77AE90`), `SPIDER_PUKE01`–`04`, `_PUKEIMPACT01`–`04` (`0x77B180`, `0x77B700`, `0x7C2320`, `0x7C2590`), `BLEEDING01` and `02` (`0x77BD60`), `SERA_PLASMASHOT_BIG` (`0x77F520`), `SERA_HEILIGES_LICHT_LOOP` (`0x7816A0`), `SERA_KLINGENWALL_LOOP` (`0x784C90`), `SERA_LICHTSCHILD_LOOP` (`0x785DE0`, `0x7B64D0`).
- `MAGE_METEOREINSCHLAG01`/`02` (`0x7866C0`), `MAGE_WIRBELWIND_LOOP` (`0x788D90`), `MAGE_MAGIESCHILD_LOOP` (`0x78B040`), `SPELL_AUE` (`0x78B4B0`), `SPELL_REIKI` (`0x78B900`), `HELF_CAST_LANG` and `SERA_CAST` (`0x790CE0`), `VAMP_BEHERRSCHUNG_LOOP` (`0x7938D0` for 1031, `0x79DBF0`), `VAMP_BLUTKUSS` (`0x7938D0` for 1033).
- `DELF_CAST` (`0x794300`), `DELF_ADRENALIN_LOOP` (`0x794CE0`), `HELF_VERWANDLUNG_HIT` (`0x795E20`), `SPAWN` (`0x796E10`), `SPELL_BANNKREIS` (`0x79CC80`), `HELF_AHNEN_LOOP` (`0x79D310`, `0x7A6370`, `0x7BF3A0`), `VAMP_PENTA` (`0x79E5D0`), `DELF_SPRENGSATZ` (`0x79E730`), `DELF_WURFCAST` (`0x79EA50`).
- `LAVABURST` (`0x79F160`), `VAMP_BLUTBISS` and `SPELL_LASER` (`0x7A50B0`), `SPELL_BIGSUMMON` (`0x7A8430`), `DEMON_HOELLENDISK_LOOP` (`0x7AE040`), `VAMP_SHORTCAST` (`0x7AFD70`), `DEMON_TENTAKEL_LOOP` (`0x7B1990`, `0x7BEBF0`), `DEMON_CAST` (`0x7B27D0`), `DEMON_HOELLENFEUER` loop (`0x7B3110`).
- `DWARF_FLAMMENWERFER` (`0x7B3870`), `DWARF_KANONE_ABSCHUSS` (`0x7B4480`), `DWARF_MOERSER_ABSCHUSS` and `_EINSCHLAG` (`0x7B50F0`, `0x7B70A0`), `DWARF_KRIEGSSCHREI` (`0x7B8300`), `DWARF_TELLERMINE_LEGEN` and `_EXPLOSION` (`0x7BA610`, `0x7BAD70`), `PONG` (`0x7BCBC0`), `SPELL_FIRESTRIKE` (`0x7BF720`), `TORCH_HIT01` (`0x7BFA90`), `DWARF_PISTOL` and `DWARF_RIFLE` (`0x7C3AC0`).

Which object types each class makes (**confirmed**): `0x5A0C50` switches on the type less 768 (768 to 1181) through the bytes at `0x5A3570` and the cases at `0x5A3294`, each case allocating its class and calling its constructor; a class's functions follow its constructor, so each function above belongs to the nearest constructor below it:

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

The Mage's objects (**confirmed**): healing (784, `0x774330`) plays `MAGE_HEALING` (2020) once at start at its object, which follows the target; fire spiral (790, `0x775DF0`) loops `MAGE_FIRECIRCLE_LOOP` (2019) from the first of its five flames alone (event `+0x38` 0).
Purgatory (820, `0x776860`) loops `MAGE_HELLFIRE_LOOP` (2006) and shield wall (834, `0x78B040`) loops `MAGE_MAGIESCHILD_LOOP` (2022), each from start while it lives, channel at `+0xB0`.
A meteor of the hail (26, 823, `cParticleSystem_meteor`, `0x7866C0`'s state 0) plays, as its wait ends and it starts to fall, `MAGE_METEOREINSCHLAG02` (2025) where a coin is even, else `01` (2024), at rate factor `0.4 + (rand() % 10) / 45` rolled before the coin; as it lands it shakes the screen (weather event 7 of 30).
The summoning's object (3, 777 `FX_BIGSUMMON`, `cParticleSystem_bigsummon`; **confirmed**): its set-up (`0x76A440`) plays `0x7D2` (2002) once at its place (`0x693510`).
The areas' objects (**confirmed**): holy light (15, 804, `0x7816A0`) loops `SERA_HEILIGES_LICHT_LOOP` (2031), blades of light (17, 814, `0x784C90`) `SERA_KLINGENWALL_LOOP` (2036), holy shield (22, 819, `0x785DE0`) `SERA_LICHTSCHILD_LOOP` (2040) and gust's twister (28, 826, `0x788D90`) `MAGE_WIRBELWIND_LOOP` (2017), each while it lives; light (20, 817) and fire skin (24, 821) play none.
The regenerations' objects (**confirmed**): mana's spring (31, 835 `FX_MANAREGEN`, `0x78B4B0`) loops 2028 while it lives (`0x6934E0`, channel `+0xB0`), and regeneration (32, 836 `FX_HPREGEN`, `0x78B900`) plays 2042 once at start (`0x693510`).
The holy shield (819) and mana's spring (835) die at once past their spell seconds, while the shield wall (834) unbuilds over 1 s and dies 1 s after its seconds (**confirmed**, docs/re/effects.md, "The holy shield", "The shield wall" and "The mana's spring and the regeneration").
The Dark Elf's traps (**confirmed**): trap ball (867, `cParticleSystem_ball`) plays `DELF_WURFCAST` (2057) when thrown (`0x79EA50`), and when explosive charge lands plays `DELF_SPRENGSATZ` (2056) with a screen quake (`0x79E730`, art 1049, weather event 7 of 21).
Pentagram (782, `cParticleSystem_pentagrammKiller`) plays `MAGE_PENTAGRAMM_CAST` (2008) at start (`0x773790`), loops `MAGE_PENTAGRAMM_LOOP` (2010) once armed 2 s on until it goes, and plays `MAGE_PENTAGRAMM_HIT` (2009) when it bursts (`0x772C40`).
Confusion (871, `0x7792C0`) and ground poison (792, `0x778D10`) loop `DELF_VERWIRRUNG_LOOP` (2067) and `DELF_GIFTHAUCH_LOOP` (2054) while they live; each of the fog's four sights (868, `0x7709F0`) plays `DELF_SCHLACHTENNEBEL` (2055) at start.
The Daemon's objects (**confirmed**): hell disk (60, 1005, `0x7AE040`) loops `DEMON_HOELLENDISK_LOOP` (2119), demon fire (64, 1015, `0x7B3110`) loops `DEMON_HOELLENFEUER` (2124), and tentacles (65, 1013 variant 1 at a corpse, and 1161, `0x7B1990`, `0x7BEBF0`) loop `DEMON_TENTAKEL_LOOP` (2123) while they live.
Variant 0 of 1013 (the aura about her) is silent; object 1014 (`0x7B27D0`) plays `DEMON_CAST` (2122) once at start.
The call of death (62): each kill by a creature that holds its effect 46 raises the effect's value (`0x5339F3`) and makes the object 1010 (`callofdeath`) at the corpse (`0x533ABD`), whose class plays `VAMP_SHORTCAST` (2078) once as it starts (`0x7AFD9E`), at the volume 1 and the sample's own rate.
The Dwarf's mines (**confirmed**): sign (56, 1154, `cParticleSystem_dwarf_mine_sign`, `0x7BA610`) plays `DWARF_TELLERMINE_LEGEN` (2110) when laying a mine (flag 8) at rate factor `0.45` plus up to 0.1 at random; mine (1153, `cParticleSystem_dwarf_mine`, `0x7BAD70`) plays `DWARF_TELLERMINE_EXPLOSION` (2111) when detonating, at 0.3 plus up to 0.4, with screen quake (weather event 7 of 21).
The Dwarf's guns and war cry (**confirmed**): their objects play once at start, made at him (`+0x18`) by executor `0x514790`: flames 1016 (`0x516C36`) `DWARF_FLAMMENWERFER` (2113, `0x7B3EFB`), mortar grenade 1018 (`0x516A4A`, aimed at point) `DWARF_MOERSER_ABSCHUSS` (2114, `0x7B577E`), and cannon flash 1017 (`0x5172F0`) `DWARF_KANONE_ABSCHUSS` (2116, `0x7B4AD8`).
War cry 1023 (`0x518ADC`) plays `DWARF_KRIEGSSCHREI` (2105, `0x7B856A`), and grenade impact 1020 at its point plays `DWARF_MOERSER_EINSCHLAG` (2115, `0x7B7622`).
  The frenzy's object 1019 (`kriegsrausch`, 1082) loops `SERA_LICHTSCHILD_LOOP` (2040) from its start (`0x7B65F1`); the executor makes it at him with effect 47 once the art's clip has less than 0.9 left (`0x5160AA`), its life event `+0x30` (`39 + L` s), fading in over 1 s, holding to its life, and fading out over 1 s (`0x7B5F30`), sounding `40 + L` s.
  Gun fire 1172 (`gunfire`, `0x7C3AC0`, **confirmed**) plays `DWARF_PISTOL` (2126) or `DWARF_RIFLE` (2127) by event `+0x38` (gun item type less 1855: 0 and 2 pistol, else rifle), once at its object (`playSFX`, `0x693510`, at `0x7C3C19`).
  It uses rate factor `0.4 + 0.2·rand() / 32767` (0.9 to 1.1×) and place factor 5.0; its start keeps a size at `+0x20F8` (2.0 for 1855, 0.7 for 1856, 1.4 for 1857, else 1.0).
  The 5.0 is the factor that `0x678260` takes for the sample's place, not a volume: the start places the sample at factor 1, and the manager's update at 5.0 from the next tick on, so a shot is as loud as any sample where fired and louder farther away, 2.24× at 1,200 pixels, beyond which it is not heard ("A sound's place" above, "A gunshot against a plain sample").
  Its makers: the shot (`0x4DCB80`) of any shooter with a gun (the weapon kinds 13 and 14) in its right hand, one as the shot's clip starts (`0x4DD1FE`) and one at each shot repeated (`0x4DF442`, `0x4DFE85`); the Dwarf's executor, his 1078 at each of its clip's hit points (`0x515E27`), his 1079 at its point (`0x515298`) and his 1080 at each point, at any distance (`0x514E8F`).
The Dark Elf's testosterone (1047, `GUI_MOVE_TESTOSTERON`) and adrenaline (1048, `GUI_MOVE_ADRENALIN`) (**confirmed**): executor `0x506770` makes object 865 (`dark_sm_cast`) at him in the first run as its clip starts (switch `0x50A5E1`, makers `0x50A996` and `0x50AA5A`, docs/re/effects.md).
Object 865 plays `DELF_CAST` (2066) once for those two variants (`0x794418`), while Rundum, Hardhit and Attacke (1065–1067) make it empty-handed and silent.
At the art's point, once the clip has less than 0.3 (1047) or 0.2 (1048) left, it makes two objects 864 (`dark_sm_hit`) at him (`0x5080F0`, `0x5081CB`; `0x508396`, `0x508471`), each looping `DELF_ADRENALIN_LOOP` (2053) from start (`0x79503D`) for event `+0x2C` (`29 + L` s) plus the 0.31875 s particle fade (alpha decay −800/s at `0x7946A0`, stopped in `0x761A20`).
Other makers of 864 (1042, 1065–1068) pass silent variants.
The Wood Elf's changeling (36, 845, `cParticleSystem_changeling`, `0x795E20`) plays `HELF_VERWANDLUNG_HIT` (2064) once as its object starts, at the creature it changes.
The fireball's system (`cParticleSystem_firestrike`, object 778; **confirmed**): its start plays `MAGE_FEUERBALL_CAST` (2000) at its object (`0x76BE80`) beside the cast's at the caster, and its hit (`+0x74` flag 2) plays `MAGE_FEUERBALL_HIT` (2001) as its explosion begins (`0x76BBD0`), both at volume 1 and sample rate; a timed-out ball fades silently.
The Seraphim's bolts and the Mage's whirlwind (**confirmed**): the shot that makes her two railgun objects plays `SERA_PLASMASHOT` (2072) once after the first object (`0x4DDE12` after `0x4DDD2A`); the BFG's system plays `SERA_PLASMASHOT_BIG` (2073) at start (`cParticleSystem_bfg`, `0x77F520`), each at its object at volume 1 and sample rate.
  `MAGE_WIRBELWIND_CAST` (2016) is played by no call, and `MAGE_WIRBELWIND_LOOP` (2017) belongs not to whirlwind (29, object 831 `FX_WINDSTRIKE`, silent) but to gust's twister (28, 826 `FX_TWISTER`, `0x788D90`), started at launch with channel at `+0xB0`.
The Seraphim's 1018 and 1019 make the object 844 (`sera_sm_cast`, **confirmed**), whose class (`0x790CE0`) plays once as it starts by its variant, the event's word `+0x3C`, the art: 1018 `HELF_CAST_LANG` (2065, `0x790F5D`), 1019 `SERA_CAST` (2071, `0x790EAF`), another nothing.
  1018 makes one as it starts (`0x506077`, with its clip), 1019 two at its point, as its effect 17 comes (`0x504B96`, `0x504C4F`); **seen** tracing `0x790CFF`: one of variant 1018, then two of 1019 in one frame.
The Vampiress's flying skull (1033) makes an object 862 (`FX_VAMP_SM_HIT`) at each creature it curses, whose class's start (`0x7938D0`) loops `VAMP_BLUTKUSS` (2077) in its branch of 1033 (`0x793AA4` to `0x793C97`).
  The call is `0x6934E0(2077, 0, r, 0.5, 1, the system's object +0xAC, 1.0)` (`0x793C8E`, the call at `0x793D66`): placed at the object at its place's volume, the factor 1, its channel kept at `+0xB0` until the system goes (`0x761A20`).
  Its `r` = `0.4 + 0.2·rand() / 32767` (the floats `0x890E94`, `0x8907D8`, `0x890718`), drawn once as the object starts, is the rate's factor, `playSFX`'s third argument ("A sound's place" above), and no share of the volume: the loop plays at 0.9 to 1.1 times its sample's rate.
  The branch of 1031's master bite loops `VAMP_BEHERRSCHUNG_LOOP` (2075) at `0x793D52`.
  The object 862 of the curse lives 6.7 s, the curse's 5 s of drops and the 1.7 s of the last of them, and each of the master's bite's three objects lives the bite's seconds and a second more (docs/re/effects.md, "The hit sparks").
The homing souls (**confirmed**): lost souls (41, 850 `FX_LOSTSOULS`, `0x79D310`), flying skull (905 `FX_FLYINGSKULL`, `0x7A6370`) and dryad's ghost (1162, `0x7BF3A0`) each loop `HELF_AHNEN_LOOP` (2058) from start while flying (`0x79D36C`, `0x7A6399`, channel `+0xB0`, rate factor 0.5, pan 0.5, volume 1) until their system goes (`0x761A20`; docs/re/effects.md, "The dryad ghost").
The Dark Elf's soulcatcher (1044; **confirmed**): its object 869 (`FX_SOULCATCHER`), hanging at him for effect 35's time, loops `DELF_SOULCATCHER_LOOP` (2068) from start (`0x76AC5F`, channel `+0xB0`), and its update plays `DELF_SOULCATCHER_ABSORP` (2069) once at signal 8 (`0x76A8F7`), then clears it (docs/re/arts.md, "The Dark Elf's").
  The signal's sender is the soul (780, `cParticleSystem_puzzleSolved`): as it reaches him, or when an unwalkable cell stops it (without healing him, docs/re/arts.md, "The Dark Elf's"), its state turns 2 (`0x5AE42C`) and its particles fade at 250 alpha/s.
  Once none is left its update asks for action 8 (`+0x80`, `0x76CA78`), which the object's tick carries to its caster's 869 (`dopSystemAction` case 8, `0x5B5653`), so 2069 sounds about 1.02 s after state 2 begins.
  The soul's end and its request fall in one update, and the tick tests the object alive (`0x5A671A`) before it reads the request (`0x5A9AA7`) on the systems' thread, so that the original may not always sound it (**hypothesis**).
The laser's segment (901 `FX_LASERBEAM`, `cParticleSystem` at `0x7A50B0`; **confirmed**) plays by its variant, event byte `+0x38` (`0x7A5259`, cases 0 to 5): 0 `VAMP_BLUTBISS` (2076), 1 `SPELL_LASER` (2074), at start at its owner object (`+0xAC`) at rate factor 0.5 (`playSFX(id, 0, 0.5, 0.5, 1, the object, …)`), the others nothing.
  The laser's maker `0x604030` passes its 15th argument's low 7 bits as the variant; callers include big demons' eye lasers (`0x527392`, `0x52741C` in `0x522480`), Vampiress's bite 1030 (`0x510140`), hellfire's strike (`0x5B0259`) and `Gehirnfüßler` (`0x4DA023`, `0x4DA0F7`, `0x4DA1CB` in `0x4D4E50`).
  docs/re/effects.md, "The laser beams", records each caller's variant: eye lasers and hellfire pass 1, the bite passes 0.
The Vampiress's domination (1024, 1025; **confirmed**) makes its object 857 at its target right after the effect 13 (`0x5124CE`), whose class (`0x79DBF0`) loops `VAMP_BEHERRSCHUNG_LOOP` (2075) from its start while it lives, `max(v, 1) + 1` s for the domination's `v` s (docs/re/effects.md, "The Vampiress's domination and raising").
Outside them: `SERA_PLASMASHOT` (2072) with a railgun's shot (`0x4DCB80` at `0x4DDE12`), `HELF_SPINNENPFEIL` and `TORCH_HIT01` with arrows (`0x5BB010`), `SPELL_LASER` (`0x4D4E50`, `0x570BC3`), `FIREGHUL_FLAMEBREATH` (`0x4D3CD0`, `0x4E0300`, `0x5B2600`), `HELF_PFLANZENKONTROLLE` (`0x4D2E10`, `0x4E0300`, `0x4E4CF0`).
Also `BOSS_SAKKARA_DEMON_GROWL01`/`02` (`0x5A3840`: at even odds as each object of a big demon's summoning is set up, rate factor 0.5, docs/re/effects.md, "The big demon's summoning").
`SPELL_TELEPORTER_ENGAGE` (2088, `0x828`) has a dead handler at `0x67E5D0`–`0x67E616` for sound event `(9, 0x47)` (the sole `playSFX(0x828)` call in `Sacred.exe`) with no poster anywhere in the executable; unlocking, opening, and using Ancaria and Underworld portals never reach `0x67E5D0` (**seen**, docs/re/evidence/sound.md, "Portal unlock and travel never reach SPELL_TELEPORTER_ENGAGE").
The arrows' hits (**confirmed** unless marked otherwise) play two sounds of their own where the arrow's `+0x39` equals the local player's id, beside the plain arrow's unheard `HIT` at the arrow itself ("The weapons" above), leaving the fight's sounds (502, 503).
In single-player `+0x39` holds the local player's id for every shooter, so creatures' burning arrows also play `708` (docs/re/effects.md, "The arrows' elements"):
- the spider arrow 1006 (`0x5BBF1A`, with `0x4D1AF0(1006)` for its spiders): `HELF_SPINNENPFEIL` (2070) at the creature it hits, at rate factor 0.5 (**seen** tracing `0x693510` with Wood Elf's 1006 at level 5 on a goblin: 2070 at 0.5 right after the hit's 503, and four spiders);
- an arrow burning with its weapon's fire (`0x5BCCF4`, its object 796 at `+0x1AC`, `cArrow3D: turned on magic-fire`): `TORCH_HIT01` (708) at its target, at a rate's factor of `0.4 + (rand() % 20) / 90`, where its hit sets the target's head burning, and not where an earlier arrow's burn still burns there (docs/re/effects.md, "The arrows' elements").

#### The other creatures' footsteps

`0x68EB90(creature, nature, flying)`, from a creature's step (`0x639080`), plays only for a creature that the manager follows (its first list, else its second; so within the hearing), at the creature, at a rate factor of 0.4 to 0.6:

- flying (the third argument 1) or of type 54: by its type name (the strings at `0x9DED9C`–`0x9DEDEC`), the small wings (1194, 1199) for a name holding `CROW`, `BAT`, `CHICKEN`, `EISVOGEL`, `PAPAGEI` or `VAMPBAT`, the big wings (1197, 1198) for `DRAGON`, `FLIGHT_LIZARD` or `FLIGHT_DEMON`, else the wings (1195, 1196), at even odds;
  That maps aloft bats (514, 515, 594–596), chickens (560–566), 589 and 590 to small wings, and aloft dragons (52, 74, 88, 100–103), flight lizards (35, 57–59, 96–98) and 54 to big wings.
- the hero (`+0xAF40`): 102, or 103 for types 1, 6, 7 and 9, by the ground's group as docs/re/sound.md gives it; the Daemon (type 9) under `+0xAF49` (1094's form) plays 1195 or 1196 at even odds (`0x68ECF6`) for steps arriving with flying 0 (which her moving steps do not, "The steps" below).
  The Wood Elf (type 5) takes profile 102 (`footsteps_hero_male`); **seen**: Wood Elf steps invoked `0x4261D0(102, 6)` returning 1030 or 1032 (docs/re/evidence/sound.md, "Wood Elf steps play male profile 102").
  In the hero branch, `0x68EDDA` checks mount types 261, 550–558 and 72 for horse profile 105, group 2 on water and swamp (`0x90`, `0xA0`, `0x50`), 5 on `0xB0`–`0xD0`, else 1.
  No horse reaches this branch because `+0xAF40` always holds the hero's id, so every horse takes the `TYPE_` name cascade below, leaving 261 (`TYPE_NPC_BLACK_RIDER_HORSE`) silent even when hero-ridden;
- another creature whose type is in the manager's first sorted table (`+0xBCF4`–`+0xBCF8`): `footsteps_otherhuman` 104 by the ground as the hero's; in the second (`+0xBD00`–`+0xBD04`): `footsteps_otheranimals` 106, group 1; "The two tables" below tells how they are filled;
- else types 33–36, 47, 50, 57–59, 69, 70, 73, 93, 95–98, 106, 107, 119–124, 189, 192, 197, 204, 210, 213, 329, 334, 339–343, 346, 350, 711, 712: 103 group 4.
  Types 37, 39–43, 45, 49, 51, 60–62, 68, 77, 84, 89–92, 137, 187, 196, 202, 205–208, 253, 254, 330–332, 344, 359, 360, 365–367: `footsteps_bigone` 107, group 2 on water and swamp, else 1;
- else by the type's name after `TYPE_`: `NATURE_HORSE` and `NPC_UNICORN` 105 by the ground; `NPC_FEUERGHUL` 102 group 4; `NPC_DRAGON` and `NPC_BIG_DEMON` `footsteps_bigger ones` 113; `NPC_ORC_`, `NPC_WARRIOR`, `NPC_GOBLIN`, the three pirates, `NPC_ANDUCAR_GARDE`, `NPC_GLORB` and `NPC_DAEMONENFUERST` `footsteps_metalclothes` 109.
  `NPC_TATZELANNOY`, `NPC_GIGANT_SPIDER` (rate 0.3 lower), `NPC_KILLERKRABBE` and `NPC_RUINENASSEL` take `footsteps_tatzeltannoy` 112; `NPC_SPIDER_M`, `NPC_SMALLSPIDER` and `NPC_MED_SPIDER` `footsteps_giant spider` 114; `NPC_SKELETON` and `NPC_DWARF_SKELETON` `footsteps_skelette` 108; all group 1; else none.

The samples `GIANTSPIDER_FOOTSTEPS01` to `04` (1248, 1249, 1242, 1243) are no steps (**confirmed**): medium spider 75 (`med_spider.grn`, `NPC_MED_SPIDER`) plays one when shooting in melee (`0x4E0300`, `0x4E3513`) and ranged (`0x4D3CD0`, `0x4D3DFC`).
It makes an object 801 (`FX_RAILGUN`) toward its target and then in four cases of five (`rand() % 5` of 0–3, `0x4E3756`) plays one of the four at rate factor 0.5.
Its steps are the generic `footsteps_giant spider` 114 above.

- **The two tables** are filled once by `0x697860` from constructor `0x676200` with constant sorted name prefixes.
  `+0xBCF4` holds 35 of `TYPE_NPC_`: `ANDUCAR`, `AMAZONE`, `BAR_FEM`, `BARBARIAN`, `BARONESS`, `BLACK_MAGICIAN`, `BLACKSMITH`, `CITIZEN`, `DARKELVE`, `DEMODREY`, `DRUID`, `DRYAD`, `ELVE`, `FARMER`, `GAUKLER`, `GARGADUK`, `MERCHAND`, `NOBLE`.
  The remaining 17 of `+0xBCF4` are `NOVIZIN`, `PRIEST`, `PRUTUK`, `RAEUBER`, `ROCHEFORD`, `SHARIFA`, `SHARIFO`, `SOLDIER`, `SORCERESS`, `THIEF`, `TUKTUK`, `VALOR`, `VILYA_UW`, `WIZARD`, `WITCH`, `WIRT` and `WUESTLING`.
  `+0xBD00` holds 12 (`TYPE_NATURE_` `BULL`, `BEAR`, `COW`, `DEER`, `PIG`, `RABBIT`, `RED_DEER`, `WILD_BOAR`, `WOLF`, and `TYPE_NPC_TERRORSPRINTER`, `_CHAMP`, `_MAGIER`).
  `0x68EB90` searches them by `strncmp` over the shorter length, so an entry matches as a prefix of the type's name: the `ANDUCAR_GARDE` rule (109) and the `FEUERGHUL` one (102) are never reached.
  Over the types' table (docs/02 §6.9) the cascade gives 104 to 163 creature types, 106 to 51, 103 group 4 to 42, 107 to 38 (its group 2 on swamp too), 109 to 36, 108 to 17, 105 to 10, 113 to 9, 112 to 8, 114 to 8, the wings to 54 always, and nothing to 91.
- **The steps** come from animation step `0x5941A0` alone while walking (action 1, or 5 for id above 16): at the clip motion's moments `floats_46[1]` (right foot), `[0]` (left), and `[3]` and `[2]` (forelegs' hands) where non-zero, each once per loop, where the model has the bone (except spiders' right foot).
  The nature is the cell's under the creature (bridge on a bridge), flying 0; a creature in the air (`+0x1F4` bit `0x200000`, held while a flying `Creature.pak` flag-1 type flies, docs/re/ai.md, "The flyers") takes wings instead.
  - The walk's block (`0x598264` to `0x5987A0`) is reached from the walk's update (`0x59530A`: the move's word `+0x150` 1, or 5 for an id above 16, with a leg of its way left, `+0x36D` + 1 below `+0x371`); a creature that stands or strikes never comes to it.
  - At each update it reads the four motion moments of the active clip (`+0x64`, `0x426270`, `0x4135D0`), taking none when all four are 0, and computes a fraction in 0 to 1 (`0x5983D7` to `0x59840C`).
    That fraction is Granny's whole clock times control loops over end less start (fractional part), not the clip's own place from start (**confirmed**; **seen**, docs/re/motions.md, "Where a clip starts in its loop").
    So the moments fall at a phase of the clock, which a clip started anew or a speed set anew changes, and not where the clip's feet are.
  - A moment plays at the first update whose fraction lies above it while its bit is set, and its bit is cleared, played or not: `+0x14` bit `0x08` for `[0]`, `0x40` for `[1]`, `+0xB0` bit `0x2000000` for `[2]` and `0x4000000` for `[3]`; the four are set again where the fraction is below the last update's, kept at `+0x564`, the loop having wrapped (`0x598765` to `0x598799`).
    So each moment plays once a loop; at a move's first update the moments weighed are those of the clip still in play (its standing one where the moving one has not come in) against the fraction kept from the last move, firing every passed moment with its bit set in one update.
    As the moving clip comes in, the fraction takes its loop's span at another clock phase, and its passed moments play at once.
  - The feet: a creature aloft, or one for which `0x691260` answers yes (the Daemon in 1094's form), plays the wings at once without asking its bone (`0x5984F7`, `0x5985D4`: `0x68EB90` with nature 0, flying 1; four wing beats per loop of 148 and 149, none while standing or striking, up to four at a move's start; **seen**, docs/re/arts.md, "The effects", 50).
    Otherwise types 55 and 56 step without their bone, as do 75, 71, 99 and 109 for the right foot, and the others where the model has `Bip01 R Foot` (36 of `0x8E7200`, for `[1]`) or `Bip01 L Foot` (37, for `[0]`), calling `0x639080`.
  - The hands, where `[2]` or `[3]` is non-zero (`0x5985F0`), check the bone first: `Bip01 L Hand` (1) for `[2]` and `Bip01 R Hand` (2) for `[3]` (`0x44CA30`, requiring model loaded, `+0x14` bit `0x4000000`), leaving missing bones silent.
    Then they play wings aloft or under `0x691260`, else the step (`0x598639` to `0x598740`); a 0 hand moment beside a non-zero one plays at the first update after a wrap.
  - A creature of the type 9 aloft that does not walk (`0x5989C6` to `0x598E3F`: the move's word 0, its action `+0xFC` 0, or 2 with `+0xFE` 0, on a cell that may be walked on, its `+0x1F4` bit `0x200000`, which the effect 39 sets, docs/re/arts.md, "The effects") takes the same moments by the same bits and plays the wings alone, never a step.
- **The lists** are the idle noises': every animation step posts the event (6), and a creature within 1,200 pixels enters the first list (hostile, at most 32) or the second (at most 256); a step is heard within the hearing distance, 900 pixels at zoom 1.
- **The play**: `playSFX` at the creature at a rate's factor of `0.4 + 0.2·rand() / 32767` (0.3 less for the giant spiders 55 and 237), the volume and pan of its place, no waits; the wings 1194/1199, 1195/1196 or 1197/1198 at even odds.
- **The Big Demon** (53, not 94): each step of a Big Demon 53 not made by a sector's `Enter` (`+0x14` bit `0x80000000` clear) makes an `FX_SMALLFIRE` (878) with its system at the stepping foot (docs/re/effects.md, "The steps' small fire (878, `cParticleSystem_smallfire`)"), sends the weather's jolt of 18, and plays sound 113.

#### Ambience

- **The idle effects in the game** (`0x69B770`, `0x69FB92`–`0x6A002F`, **confirmed**): the timer `+0xB7D0` adds the frame's seconds, and from 0.5 s (`0x890C58`) it resets and draws `r = rand() % 10`, only in the game's states (`+0x698` not 0, 1 or 4).
  On 1: `IDLEFX_GLOBAL01`–`10` (16120 + `rand() % 10`) unless waiting (`0x679170`), through `playSFX` once at pan `0.3 + 0.4·u` and rate factor `0.3 + 0.4·u` (0.8 to 1.2×), each `u` an independent `rand() / 32767` (`0x5295A0`).
  The id then waits 5 s (`0x679120`), even if it did not start, and its volume is set to `(0.2 + 0.3·u)` of effects' `+0x78` (`SFXVOLUME`/128) via `0x6772D0` (`+0x9C`).
  After it `rand() % 3` is always drawn; with `r = 2` and that 0, region music `+0x692` switches via byte table `0x6A0988` and jump table `0x6A096C`.
  Desert, dungeon, lava and ice tracks pick: `MUSIC_DESERT01` (6510) → `IDLEFX_DESERT` (16100 + `rand() % 6`); dungeons and hell (6520–6523, 6706, 6707) → `IDLEFX_DUNGEON` (16220 + `rand() & 15`); `MUSIC_LAVA01` (6540) → `IDLEFX_LAVA` (16180 + `rand() & 15`); `MUSIC_ICE01` (6563) → `IDLEFX_ICE` (16140 + `rand() & 15`).
  Villages and towns (6550, 6551, 6544 `MASCARELL`, 6702) play `IDLEFX_TOWN` by day phase (`+0xA34`, 0 day, 1 dusk, 2 night, 3 dawn): day and dusk 16200 + `rand() % 14`, dawn one in two 16214 + `rand() % 4`, night one in two 16216 + `rand() % 2`.
  Woods and regions (6560–6562, 6701, 6703–6705) play `IDLEFX_WOOD`: day 16160 + `rand() % 20`, dusk 16170 + `rand() % 10`, dawn 16171 + `rand() % 9`, night 16173 + `rand() % 7`.
  Unless waiting, each regional effect plays at pan `0.3 + 0.6·u`, rate factor `0.3 + 0.6·u` (0.8 to 1.4×) and the same volume; only a started id waits: 5 s, 60 s for 16202 (`IDLEFX_TOWN03`) and 120 s for 16169 (`IDLEFX_WOOD10`).
  That is the 2D sound, which runs with `SOUNDQUALITY` 0 or 1 (the reference `Settings.cfg` has 1); with 2 and the DirectSound3D hardware provider (`+0x80` 1) the sample is placed instead at −5 to 5 and −8 to 8 of the sound library's units about the listener.
- **The water** (`0x6906C0`, every frame after the fires, except in states 0, 1 and 4 which stop its loops; **confirmed**): the world view's liquids pass (`0x62DD00`) counts the drawn tile rows' liquid cells (`+0x3FF2C`, `+0x80E3C`; `WATERA` and `WATERB` of any material, lava included; **hypothesis**: screen and margin).
  With no liquid cells drawn (`+0x80E3C` is 0), it exits before testing `DETAILLEVEL` (`0x62DD50` → `0x62E3FD`) and hands count 0 and the view's position to `0x690690` on singleton `0x6770E0()`.
  When liquid cells are drawn, at `DETAILLEVEL` 2 with any clear-water cell (materials 0–3, 10, 11 of `+0xCC`) it hands the total count and a place to `0x690690`, else count 0 (`0x62E078`, `0x62E093`); at lower detail it skips `0x690690` and the manager keeps the last count while any liquid cell stays in view.
  With `v` the volume at the listener (`+0x84`, 0.75) the count `c` makes `d = c + 2c·((v + 0.5)³ − 1)` (`2.90625·c`): from `d = 30`, `WATER_TINY` (216) at `0.4·min(d/300, 1)`; from 300 also `WATER_NORMAL` (217) at `0.4·min((d − 300)/400, 1)`; from 700 also `WATER_BIG` (218) at `min((d − 700)/500, 1)`, each scaled by `+0x78` every frame.
  Each loop starts at rate factor `0.4 + 0.2·u` drawn once and stops immediately below its threshold; with `SOUNDQUALITY` 0 the water is silent.
  The place sums, for each clear water cell, its sector's bounds in world units (`sectors.keyx +0x3C`, `+0x40`) with its sector's first cell and column/row, divided by total liquid cell count and turned into screen pixels.
  This slip of units lands about 1.19 times the sector's coordinate in cells past the sectors' origins, not at the water; the loops' pan is that place's against the listener (`0x678260`), its volume unused.
- **The waterfalls**: an event 13 static (any static whose type has a profile) loops `WATERFALL_LOOP` (208) while its distance (`+0xA6B8`) is under 1,150, stopping beyond (`0x697410`).
  The matched type names are `WAFA_FRONT_MITTE`, `WAFA_LINKS_MITTE`, `WAFA_RECHTS_MITTE`, `WAFA_FRONT_SPRITZER`, `WAFA_LINKS_UNTEN_RE` and `WAFA_RECHTS_SPRITZER` (`0x6A0B30`, **hypothesis**: equality; two types share the fifth name).
  The loop (`0x6934E0(208, 0, 0.5, 0.5, 1, key, 1.0)`) plays at the sample's own rate and the volume 1, as a plain sample (not a 3D one) whose pan the manager sets by the static's place.
  **Seen**: docs/re/evidence/sound.md, "Waterfall loop start, stop and pan at sector 51,28".
  1,125 statics of the seven types (six `WAFA_*` names, two sharing the fifth) stand in the world.
- **The fires** (`0x690420`): an object of the second list of the eight types 812, 813, 876 (`FX_FI_SMOKE_*`), 878 (`FX_SMALLFIRE`), 884–886 (`FX_FIRE_L`) and 904 (`FX_FIRE_MAGIC`) within 300 loops `INDOORFIRE_LOOP` (210) at its place, at factor 0.3 (812, 886), 0.4 (813, 885, 904) or 0.6 (876, 878, 884), at most four at once; beyond 300 it stops.
  A fire qualifies only while its playing flag (`+0x34` of its second-list record, `+0x1ED8`, set to 1 by `0x678E40` at `0x69CB1E` while channel `+0x1EDC` plays) is not 1.
  The factor is picked by the type less 812 in the byte table `0x690630` (`0x6904F2`–`0x690504`), of the switch's cases `0x69050B` (0.3), `0x690515` (0.4), `0x69051F` (0.6) and `0x690529` (0.25, unreachable because the outer guard accepts only those eight types).
  The value is `playSFX`'s seventh argument, the factor of the place and not a share of the volume ("A sound's place" above): the loop is as loud as any sample at its fire and silent from 270, 360 or 540 pixels at the zoom 1.
  At each 0.05 s tick (`0x69FAF3`, after `0x678E40` at `0x69CB1E`), while fewer than four channels play 210, it starts one loop (`0x6934E0`, looping, rate factor 0.5, positional at the fire, place factor its type's) on each fire within 300 with `+0x1ED8` not 1 and stores its channel at `+0x1EDC` (`0x69058C`).
  Thus at most one loop plays per fire (up to four distinct fires simultaneously), and a playing loop stops when its fire goes or lies beyond 300.
- **The element stones and the stargates** (`0x69F9EF`–`0x69FAB0`): `FX_ELEMENTSTONE01`–`05` (827–830, 841) loop `ELEMENT_LOOP` (213), `06` (939) `HEART_GOLD_LOOP` (214), `07` (768) `HEART_ROTTEN_LOOP` (215), `FX_STARGATE` (802) and `FX_STARGATE_UW` (1180) `SPELL_TELEPORTER` (2087), each within 1,150 (not at the distance 0), stopped beyond.
  They are the objects of the manager's second list (`+0x1EB8`, records of `0x88` bytes from `+0x1EAC`, the count `+0xAF38`), each its type (`−0xC`), its distance from the listener (`+0x00`) and its channel (`+0x24`, −1 for none); `0x6934E0` with the volume 1, `0x697410` to stop.
  **Seen**: docs/re/evidence/sound.md, "Stargate loop start and restart at the combat master".
- **The crows and bats** (`0x41F1B0`, the fliers over the camera, docs/re/weather.md, "The butterflies and the birds"): at each of the flier's timers, the crows (513, 589, 590) `ANIMAL_CROW01` (126), the bat (514) `ANIMAL_BAT04` or `05` at even odds, in the middle.
  Types 589 and 590 are dead branches in `0x41F1B0`, as the weather flier spawner `0x637060`'s sole caller (`0x6260D1`) spawns only 513 and 514.
- **The music's alternation** (`0x69B770`'s head): by day the peace music and the ambient loop take turns of 180 s on one stream, by dusk and by night the ambient loop alone ("The peace stream's alternation" above).

#### The hero's comments

All are lines by name (`0x693FE0`; most MP3s, `BATTLECRY` and `ENEMYKILLME` WAVs), one at a time, `+0xB7E8` the seconds since the last, the class by `+0xAF42` (set by (12, 3)).

- **In the fight** (`0x6852B0`, `0x68BEA0`):
  - The flags 4 and 8 of a first-list record are set only by the event (6, 6, a), which every animation step of a boss (`+0x1F4` bit `0x80000`) or a champion (`+0x2B8` bit `0x40`) posts (`0x5941A0` at `0x59443B`); its `a`, meant to tell them apart, is computed so that it is always 0 (`0x59441C`), so that both take the flag 4, the flag 8 is never set and `ENDMOB` never plays.
  - The record's `+0x2C` is health in per cent, `+0x30` (first record `+0xDD4`) level, `+0x14` (first record `+0xDB8`) distance in place pixels, and `+0x34` 1 while the creature's own profile line sounds.
    The clock `+0xB7E8` gains the frame's seconds and every comment that plays sets it to 0; `BATTLECRY` and `ENEMYKILLME` neither test nor set it.
  - In `0x6852B0`, before the speaker's own line and at most one per call:
    - `HITENEMY`: on a boss's or champion's hit (groups 2, 3) while the hero's own profile line sounds (`+0x34` = 1, opposite of every other test), > 10 s on, one in five, one of 11.
    - `ENEMYTYPE`: on the hero's `ATTACK`, > 20 s, one in eight, by the first hostile record within 149 whose type name matches a kind (`0x9DE3E0`–`0x9DE74C`) with lines for the class (`ORC` and `THIEF` for every class, ten more for Dwarf and Daemon).
    - `ENEMYHITME`: on the hero's `CRITICALHIT` after its cry, > 20 s, one in four, hero's own line silent, `rand() % 6` (one of 6).
    - For a creature other than the hero and not an animal (types 512 to 596), with the hero silent: at a boss's or champion's `DEATH`, `KILLENEMY` (> 10 s, one in three, `rand() % 15` over 14 lines; roll 14 plays nothing yet resets `+0xB7E8`); at its hit, `BOSSMOB` (same roll, then > 30 s and one in four, `rand() % 6`, flag 4; flag 8 would be `ENDMOB`).
    - More than 15 s on, one in 20, one of 6 (classes lacking a sixth replay their fifth): `ENEMYTOOWEAK` on a hit of a creature at least 2 levels below the hero at 71 % or more health; `ENEMYTOOSTRONG` on an `ATTACK` of one at least 2 levels above the hero at 29 % or less health.
  - A comment plays in the middle at the voices' volume and stops the line by name that plays, whoever speaks it; only `FOE_ON_THE_RUN` and `ENEMYFLEES` wait for silence.
  - `ENEMYTYPE`'s kinds are tested in this order on the type's name (`0x686254`–`0x686CFE`, by substrings of `0x43CED0`'s names): `ORC` (`TYPE_NPC_ORC_`), `THIEF` (`TYPE_NPC_THIEF_`), `DARKELF` (`TYPE_NPC_DARKELVE`), `DEMON` (`BIG_DEMON`, `FLIGHT_DEMON`, `GARGOYLE_LESSERDEMON`, `ANDUCAR_DEMON`, `SPIDER_M2_DEMON`, `GIGANT_SPIDER_DEMON`), `DEMORDREY` (`SOLDIER01` to `05`, `14` and `23`).
    Next: `DESERTED` (any other `TYPE_NPC_SOLDIER`, for Dwarf and Daemon alone at `0x68699C`–`0x6869A9`: `0x686938`, in `0x686934`–`0x686946`, passes the record's runtime object id `+0xDA8` instead of its name text id to `0x672C90` and searches the lowercased text for German `desertiert` at `0x9DE5D0`, which has 0 matches in English `global.res`; on failure the search ends with no line).
    Then `DRAGON` (`TYPE_NPC_DRAGON`), `GIANT` (exact `TYPE_NPC_RIESE` or `TYPE_NPC_BAUMBART`), `MAGE` (`TYPE_NPC_BLACK_MAGICIAN`).
    Then: `MONSTER` (`TYPE_NPC_` and `GHUL`, `MINOTAUR`, `GARGOYLE`, `TATZELANNOY`, `TROLL`, `HARPIEN`, `FLIGHT_L`, `FEUER`, `GLORBFRESSER`, `FETZER`, `BLUTSCHRECKE`, `STACHERALB` or `SCHLEIMWURM`), `UNDEAD` (`GOBLIN_UNDEAD`, `GOBLIN_MAGIC_UNDEAD`, `UPIRATE`, `ZOMBIE`) and `GOBLIN` (`TYPE_NPC_GOBLIN`).
    A kind without lines for the class (`SOUND_FX_ENEMYTYPE_<KIND>nn_<CLASS>`, five each; `ORC` and `THIEF` for every class, the others for Dwarf and Daemon) passes to the next record.
  - The first list keeps its records in the order they came in, and nothing sorts it (**confirmed**):
    - an object not yet listed that reports itself within `+0xB790` is appended after the last record while fewer than 32 are listed (`0x684253`–`0x6842A3`), else it is not listed;
    - a record taken out moves those after it one place down: one beyond the reach at the event (6, 2) (`0x6839DA`, "A sound's place" above) and one dead whose sample no longer plays at the head of the update (`0x68BF5A`–`0x68BF7B`, "The states" above);
    - a record whose object reports itself again is written anew in its own slot (`0x684169`–`0x6841E7`).
  - So `ENEMYTYPE` walks the records from the first listed (`0x6861B5`–`0x6861E1`, the hero's own record among them) and takes the first within 149 whose kind has lines for the class: the foe of the earliest record, not the nearest.
  - **`FOE_ON_THE_RUN`/`ENEMYFLEES`** (`0x68BEA0`): each update keeps hostile creatures' last 16 motions (`0x679040`: stand, walk, run, strike; "The motions' classes" below), counting engaged foes (bosses, champions, and others with strike > 20, run > 30 or walk > 50, nearer than 450, level >= hero − 2).
    Fleeing foes are hostile creatures (regardless of distance/level caps above) that neither strike nor cast, walk or run >= 51 %, move away from the hero within 0.2 of its direction to them, and stand nearer than 500, while the hero runs < 71 %.
    Where fleeing exceeds 0.6 of the most engaged over the last five updates, > 20 s after the last comment, one in five, `rand() % 15` picks `FOE_ON_THE_RUN01`–`10` or `ENEMYFLEES01`–`05` (none for Dwarf or Daemon), playing while no line by name plays and its id does not wait, resetting `+0xB7E8` and waiting 60 s.
  - **`BREATHING`** (`0x68BEA0`): after > 20 s of walking or running without a break, rested, the hero plays a gait breath (walking `01`–`05`, running `06`–`10`, Vampiress `08`, `09`, `08`, `09`, `10`) by `rand() % 5`, looped with count 2 (dropping to 1 as it stops); after > 15 s of standing, `01`–`05` once.
    It plays at the hero by sound id at rate factor `0.4 + 0.2·rand() / 32767`; a finished breath rests 10 s, while a hero's line by name stops it at once without the rest.
    Only stopping an active breath tests `+0xB7E0` != −1 and `+0xB7E2` == `+0xAF40` (`0x68D58E`–`0x68D5C8`), whereas starting a new breath (`0x68D721`, `0x68E03C`) does not check `+0xB7E0`.
    The breath and the flight's comment want a `SOUNDQUALITY` above 0 (the manager's `+0x82`, `0x68D571`; "The quality" above).
  - **The motions' classes** (the weighing's head, `0x68C04E`–`0x68C465`; **confirmed**): each update takes each first-list record's motion slot (`+0x1C`, reported by animation step from `+0x64`) and classifies its name in `0x8E870C` (36 bytes/name, `0x414870`).
    Past `MOTION_`, it switches on the 8th character (byte table `0x68EA80`, jump table `0x68EA5C`): `IDLE`/`FIDLE` 0, `WALK`/`FWALK` 1, `RUN` 2, `DEFEND` 3, `ATTACK` 4, `CAST` 5.
    `0x679040` pushes the class into the record's last 16 (`+0x3A` to `+0x58`), and the six classes' shares among them, in per cent, are made anew (`+0x5A` the stand, `+0x5C` the walk, `+0x5E` the run, `+0x60` the defence, `+0x62` the strike, `+0x64` the cast).
    A slot of no class (the specials, the deaths, the talks, the pick-up, the fun idles, the fly loop, and the hits and the riding slots but in the rider's case below) pushes nothing, so that the shares stay as they stood.
    **Seen**: the hero's running share ramps over 16 ticks (6 or 7 per tick to 100) and falls back on standing, while an idle goblin's attack-slot fidget (79) toggles its state between 0 and 1 (docs/re/evidence/sound.md, "Motion classes and 16-tick shares at the Dwarf's start").
    The clock of the walk and the run (`+0xD70`) gains the update's time while the hero's walk's or run's share is 100 and falls to 0 else, the clock of the stand (`+0xD80`) likewise by the stand's share (`0x68CA34`–`0x68CA6D`).
  - **The rider** (the switch's case of the letter `H`, `0x68C1A6`; **confirmed**): the manager's riding flag serves the classes alone, for a slot whose name begins `MOTION_H`: the rider's slots (`MOTION_HORSE_MOUNT`, `_RIDE`, `_DISMOUNT`, `_DEATH`, `_IDLE` and the nine `MOTION_HORSE_ATTACK_`, 165 to 169, 193 to 200 and 234) and the two hits' (`MOTION_HIT_A` and `_B`, 175 and 176).
    Slot 234 (`MOTION_HORSE_ATTACK_ARMBRUST`) sits at 0-based index 249 of `0x8E8708`.
    With the flag `+0xAF44` 1 and a record of the horse `+0xAF46` in one of the three lists (`0x6781D0`, at `0x68C1BF`), the horse's own slot's name is classed in that slot's stead (`0x68C1D8`: `IDLE_` 0, `WALK` and `FWAL` 1, `RUN` 2, `DEFEND` 3, `ATTACK` 4, `CAST` 5) and pushed into the record at hand (`0x68C393`); without the flag such a slot pushes nothing.
    Nothing else reads the flag: no voice, no footstep and no comment asks whether the hero rides.
    So a rider's motions are its horse's, the stand, the walk and the run by what the horse does, whatever the rider's own clip, its strikes from the saddle among them; the mount's clip, which ends before the flag is set, and the dismount's, which starts as it is cleared, push nothing (by the order of the event's posts, docs/re/horses.md, "Mounting", "Getting off and being thrown off").
    A rider hears standing breath after 15 s on a standing horse, never hard breath while riding (the moving clock counts the horse's, yet breath checks the hero's own slot name for `MOTION_WALK` or `MOTION_RUN` at `0x68D677`, `0x68D73F`, `0x68DB42`).
    Foes are weighed by the horse's run as by the hero's: followers enter state 4 and none count as fleeing while the horse runs 71 % of the time or more.
    The case does not ask whose record it is: while the hero rides, a creature of the first list in a hit's clip takes the horse's class too.
- **In the world**:
  - The lines by name go through `0x693FE0`: `SOUND_FX_` taken off and the name found (`0x676170`), an unknown one logged (`getSndType: Unknown sndtype`) and silent; a known one stops the line by name that plays and plays in the middle at the voices' volume (`+0x74`) and the sample's own rate (`playSFX`'s factor 0.5), becoming the line by name; it neither tests nor sets the clock `+0xB7E8`.
  - The sound manager keeps a timer for each of these comments (`+0x14`, a map by the event's sub-command), which gains each frame's seconds at the head of its update (`0x69B890`–`0x69B8B3`); `0x691700(key, limit, default, reset)` makes one at `default`, and answers whether it is past `limit`, setting it to 0 when `reset`.
  - Out of the fight (`0x678F80`): no foe engaged at the last update (`+0xD96` 0), and no record of the manager's first list but the hero's with flags bit 0 set and bit 1 clear that lies strictly under 800 pixels and is not in state 6 (dead), or is in state 1 (striking), 3 (following) or 4 (following fleeing hero) at any distance.
    Bit 0 marks an active listed record (`0x684182`, `0x684284`) and bit 1 marks a hired follower (`+0x1F4` bit `0x100`, `0x5943EF`).
  - `REGIONTOOSTRONG`/`WEAK` (9, `0x30`): posted by `0x6263B0` as the view's centre sector changes in single play where the old and new areas (`+0xD7`, `0x622D50`) differ.
    With each sector's level `(lowest + highest) / 2` of `SpawnValues` (`+0xD3`, `+0xD5`, `0x622D70`; 0 without) and hero level `L`: old `< L + 5` and new `> L + 5` posts 1 (too strong), else old `> L − 3` and new `< L − 3` posts 2 (too weak), at every border crossing.
    Its case (`0x67C32B`): the timer `0x30`, made at 41 s, past 40 s, then 0; no fight's test, no wait; `rand() % 6` over `REGIONTOOSTRONG_0n_<CLASS>` or `REGIONTOOWEAK_0n_<CLASS>`; the Gladiator's too weak roll 0 plays its too strong `01` (`0x67C9F6`), and the Dwarf's too weak `06` is in no table (silent).
  - `REGIONPACIFIED` (9, `0x35`): at the same crossing (`0x6268B5`), the new area pacified and the old not (areas table `0x61D450`, 24-byte entries, `0x61DB10`: `+2` above `+3`, nothing found to write), posting 0.
    The scripts' `RegionFrei` (124, `0x475C70`, docs/re/netscript.md) sets the entry of its last number to 100 (`0x61D540(N, 1, 100.0, 1)`) and posts 1 when pacified; `0x4AC8A0`–`0x4AC93D` holds the same body with no callers.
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
    `APPROACHQLOC`: posted once when strictly within 1,500 world units (`< 1500`, `0x59413B`–`0x594160`) on both axes of the compass cell of the newest main quest (else newest side quest) until near neither (latch `0xAD4400`; entry 0 posts every step, including sub-cell steps where the cell does not change).
    **Seen**: walking one cell near main quest 1 (log index 0) invoked `0x67D1D0` on 16 consecutive frames of sub-cell movement (docs/re/evidence/sound.md, "APPROACHQLOC posts on every sub-cell step for log entry 0").
    Its case (`0x67D1D0`): out of the fight (in a fight the post is lost and the timer kept), timer past 180 s (every such post resets it to 0), then one in four, `rand() % 6` over `APPROACHQLOC0n_<CLASS>`, waiting for silence (`+0xB7E0` −1) and for the id, then resetting the clock to 0 and waiting 60 s on the id.
    The compass cell is the log entry's cell (`+0x18`, `+0x1C`, read by `0x497540`: its centre, (cell + 0.5) · 53.66563 on each axis, truncated) of the local player's newest main quest, else of its newest side quest (`0x49DA80`, `0x49DA50`) (**confirmed**).
    For a compass of `QuestKompassObj` that cell follows its object (**confirmed**): the taskbar's compass resolves these two entries' markers at each frame it draws (`0x6E3F70` from `0x6E3D10`), and the resolve writes the object's cell into the entry at each call (`0x4A5E4D`; docs/re/interface.md, "The markers (`sdk_MARKER_RESOLVE`, `0x4A5980`)").
    So the step measures from the object's cell of the last frame drawn.
    Where the object stands in a hidden sector and the hero outside, the cell is the way in's instead (`0x4A61A1`), as for the map's icons; where no frame resolves the entry, the cell stays as last written, at first the object's cell as `QuestKompassObj` or the quest's entry resolved it (`0x4A6450`).
    Once the hero is inside the target's hidden sector, `0x4A6132` jumps to `0x4A61D8` and resolves the target's actual cell rather than the way in (an outside target seen from inside leaves `+0x18`/`+0x1C` unchanged).
    The step (`0x59407C`–`0x594174`) calls `0x49DA80`/`0x49DA50` and `0x497540` without testing the entry's finished state (`+0x04` at least 100, which the markers no longer resolve) or excluding side quests 9000–9499.
    Because `0x46CBE0` clears `+0x3A8` to `log.len()` on a tracked side quest's exit or loss while leaving `+0x3A4` intact, a finished newest main quest or an active 9000–9499 side quest keeps posting at its last cell, whereas a finished tracked side quest stops (**confirmed**).
    `COMEINTO*`: entering a cell of the settlement's flag (`+0x1E` bit 1, docs/02 §5.2) from one without posts 1, leaving one 0, nothing in a sector of the kind 4 (`0x622E20`: a dungeon, docs/re/daynight.md, "The light"); a town is not told from a village.
    Its case (`0x67F779`): out of the fight; `0x691700(0xCC, 300, 41, 1)`; then only the value 1: `rand() % 12` over the six `COMEINTOTOWN_0n_<CLASS>` and the six `COMEINTOVILLAGE_0n_<CLASS>` (the Wood Elf, without `VILLAGE_05`, says `04` for the rolls 9 and 10), waiting for silence and for the id, the clock to 0, the id waiting 60 s.
  - `GETNQ` (9, `0x40`): quest entry (`0x46C160`) posts it after the log entry and before flag 4 and `QIS_OnEnter`, only with the local hero in AI state 10 (talk) and quest > 1 (value 1 main quest, 2 side quest ≥ 100, with hero type).
    Its case (`0x67D5CA`) plays nothing for 1, and for a side quest `rand() % 11` over `GETNQ<CLASS>01`–`11`, with no timer, fight test or wait.
    A talk's function runs with the hero in the talk, and so does a button's: clicking hides the window and calls `0x499DA0`, which sends every hero talk-end event `0x10C`.
    Its creature handler branch (`0x5304EE`) sets talk action step to 2 without writing AI state, and `0x499DA0` runs the button's function at once (`0x499E71`, **hypothesis** that nothing else writes `+0xFC` meanwhile).
    The side quests are entered by their dialogues' buttons' functions, 210 of the Seraphim's 221 campaign side quests; the compiler's `SelfTriggerQuest<n>` never run in the release (docs/re/netscript.md, "The talks' binds and `SelfTriggerQuest<n>`").
  - `REJECTNQ`: the scripts' `RejectQuest` (126, `0x47603D`) reads its operands, ignores them and calls `0x696060`: with the manager's word `+0x82` not 0 (`SOUNDQUALITY`, "The quality" above), `rand() % 11` over `REJECTNQ<CLASS>01`–`11` for the classes 1 to 7 (the Dwarf and the Daemon, whose lines the table holds, say nothing); no timer, no fight's test, no wait.
  - `CANCELMYIDLE` (9, `0x100`): `cStatsManager` (`0x424A60`, each frame while its timer flag is 0 — unpaused, **confirmed** and **seen**, docs/re/questbook.md, "The statistics' book" — and the local hero exists) posts it after > 120 s past a stamp it resets.
    Every input resets that stamp (`0x423FD0`: engine events 1–4 and two input handlers; **hypothesis**: keys and mouse).
    Its case (`0x67FE17`) rolls `rand() % 14` over `CANCELMYIDLE_nn_<CLASS>` (Seraphim's `04` is in no table, silent), with no fight test or wait, repeating every 120 s without input.
  - `STARTUP_DWARF`/`DEMON` (9, `0x44`): the choice of the hero's introductions (`0x70F9CA`, docs/re/menus.md).
- **About items**: `CM_NOCOMBO`, `CM_WRONGITEM`, `CM_CANTUNMERGEITEMS` (8, 1, 2, 4) have handler cases (`0x680F80`–`0x680FCC`) but no code posts them to `0x67A7A0` (on singleton `0x6770E0()`; only 8, 3, 16 and 17 are posted with immediates), so the three never sound.
  `CANTCARRYMORE` (8, 3): timer 3, made at 2.1 s, past 2.0 s (`0x691610`), then `rand() % 11` over `CANTCARRYMORE01`–`11_<CLASS>` and timer reset to 0, no fight test (Dwarf's `10` and `11` silent).
  `NOTMYITEM` (9, 4 or 6, one of 6) and `NOTMYITEMLVL` (9, 7 or 8, one of 7) come from the inventory window (`0x6B6690`, `0x6E1BC0`); `NOARMOR<kind>` and `NOWEAPON<kind>` (9, `0xCA`, `0xCB`, kind 1 normal, 2 fire, 3 magic, 4 poison) come from the strike code (`0x56DE0C`, `0x56DF73`), at most once in 400 s.
  The strike's resolution (`0x56B130`) posts `NOARMOR` where the defender is the local hero and whole damage `T` (after bloodlust) is non-zero, and `NOWEAPON` where the attacker is the local hero and `T` stays below an eighth of the defender's max health (`0x549460(1)`).
  The kind is the first passing test over post-resistance damage `c_k`, rolled `d_k` and resistance `r_k`: normal where `c₀ ≠ 0` and `T − c₀ < c₀/2`; fire where `c₁ ≠ 0` and `2·c₁ > c₀`; magic/poison where `c₂` or `c₃ ≠ 0` and `3·c₁ > c₀` (fire's share, not their own), requiring `d_k ≥ r_k` for `NOARMOR` and `d₀ < r₀` (or `d_k ≤ r_k`) for `NOWEAPON`.
  Their cases (`0x67F38B`, `0x67EF8C`) take the comments' clock `+0xB7E8`: below 400 s (the double at `0x891A50`) the event is lost, else the line `NOARMOR<NORMAL|FIRE|MAGIC|POISON>_<CLASS>` or `NOWEAPON…` by name (`0x693FE0`), one a class, no roll, no test of the fight, and the clock set to 0, line or not.
  **Seen**: docs/re/evidence/sound.md, "NOARMOR threshold probed against a level 40 goblin".
- **Found in no code** (no string, no constant): `QUESTSOLVED`, `COMBATBREATH`, `HIT_BY_FOE`, `IDLE_BREATH`, `COMBATSPE`, `REGIONFIRE`/`MAGIC`/`NORMAL`/`POISON`/`UNDEAD`, `NOWEAPONUNDEAD`, `NOTMYHORDE`, `CHARACTER` (**hypothesis**: unused, or named by the scripts' `PlaySound`).
- **The companions**: equipment remarks `(8, 0x10)` from `0x6D6760` (how the given item compares with the hands' old items, not a health share; docs/re/ai.md, "A hireling's hands") roll `rand() % 4` first (`0x681B9B`).
  Values `< 41` pick one of four worse-item lines and `>= 70` one of four better-item lines (none between), keyed by `sdk_REFKEY` (`0x44A1C0`: `CreateNPC` name number, else type):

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
  Click lines `(9, 0x5C)` (`0x67E645`–`0x67E91A`, posted by mouse handler `0x6172C0`; docs/re/items.md) return at once while a line by name plays (`0x67E691`).
  Next, if `0x6781D0` finds a sound record for the clicked object id (`0x67E6C2`), it requires state not 6 (`+0x18`), health in per cent above 0 (`+0x2C`) and record flag bit 1 (`+0x00` & 2, set by `(6, 4)` for followers with `+0x1F4` bit `0x100` at `0x5943EF`).
  It then rolls a single `rand() % 4` (`0x67E6DD`–`0x67E6F0`) to pick one of the four lines with no separate chance gate, checking creature type first: 361 `GARGADUKNQ`, 368 `PRUTUKNQ` and 224 `VILYANQ` (`SOUND_FX_<stem>_HIRELING_ONCLICK01` to `04`).
  **Seen**: six consecutive silent left clicks on a hired type 361 played a click line every time (6 of 6, docs/re/evidence/sound.md, "Companion click lines play on every silent click").
  Else they compare the creature's name (`0x672BA0`) against nine prefixes via `basic_string::compare(0, n, name)` (`0x691460`, from `0x67E83F`: lengths 14, 8, 7, 10, 6, 6, 9, 11 and 6, **confirmed**), so longer names sharing a prefix speak too (keys 17443 and 17459).
  Lines are `SOUND_FX_SFX_CLICKMYSH<stem>_1` to `_4` (Wilbur's first is `SFX_CLICKMYSH_WILBUR_1`, unmatched by sample `SFX_CLICKMYSHWILBUR_1`, silent).
  Two of the nine names are German, "Novizin" and "Prinz Valor", and match no text of the English `global.res`.
  The other seven names are the beginnings of the texts of the keys 699, 697, 17442, 17443, 77, 323 and 83 of `global.res`, as many characters as each name holds.
  The mouse handler `0x6172C0` posts the event (at `0x617536`) at a press of the left or the right button in the world, for whatever object its pick finds under the cursor, before the press does anything else (**confirmed**):
  - the engine's handler of its events (`0x618090`) hands it a press (the event's kind 2) of the left button where neither of the interface's handlers takes it and the cursor is not over the interface, and of the right button where neither handler takes it; the other buttons open the overview map or zoom, and a release, a move or a key posts nothing;
  - the handler returns at once while the engine's flag `+0x54` bit `0x4000` is set (its events `0x0C` and `0x13` of the subtypes 1 and 2, `0x6132E0`, `0x613370`) or the cinema bit of `0xAB73DC` is (`0x6172ED`; docs/re/netscript.md, "The other kinds, the waits and the cinema"), and does nothing without a controlled creature (`+0x13C`);
  - it asks the event's kind (the call at `0x617411`, tested at `0x617414`) and goes on for a press alone;
  - it picks the object under the cursor (`0x626C50` at `0x6174FB`) and, where the object exists, posts (9, `0x5C`) with its type (`+0x10`) and the key of its name (`sdk_REFKEY`, `0x44A1C0`).
  The pick takes the objects whose screen rectangles of the last frame drawn hold the cursor, every creature drawn among them (`0x62E410`, its list `+0x96B30` copied to `+0x96B24` at the render, `0x631CEB`), each of a class from 0 to 3 that it answers to the query 1: a creature 0 where it lives and is hostile to the hero, else 3 (`0x55D260`), and an entry whose id has its top bit set 2.
  Of the first class that holds one in the order 0, 1, 2, 3, with Alt held 2, 1, 0, 3 (`0x95F934`, `0x95F944`), it takes the object whose rectangle's centre lies nearest the cursor.
  Nothing of a dialogue, hiring, type or life is asked before posting; the `(9, 0x5C)` case alone decides who speaks, unless a living foe or a class 1/2 object also covers the cursor (**seen**, docs/re/evidence/sound.md, "Click event posted on a dialogue novice" and "A click on a 361, alone and under a goblin").

#### Scripts and notices

`PlayMusic`, `PlayJingle` and `SetScriptSoundControle` call the local sound manager directly (`0x6770E0`, its singleton), with no event and no network message.

- **`PlayMusic`** (127, `0x4ADAA0`): its first name (`0x01`) gets `SOUND_FX_` put before it unless its first eight characters are `SOUND_FX` (`0x85AA60`), and is found in the client's sound table case aside (`0x676170`, `_stricmp`); an unknown name plays nothing (the log's `getSndType: Unknown sndtype`).
  Of its numbers (`0x0B`) the first goes to a register that nothing reads and the second, 0 when there is none, would choose `cMSS::playMusic`'s second argument (`0x4ADD24`), so that every `PlayMusic` of the release, each of one number, crossfades: `playMusic(id, 0, 1)`.
  The crossfade is the alternation's ("The peace stream's alternation" above): over 7 s on the pair of streams, looping, at the effects' volume for an `ATMO` name and the music's for the rest, the same id already playing left alone, the stream's phase `+0x698` unchanged; the third argument 1 passes the scripts' control.
  Because it writes straight to the shared stream pair (`+0x5D4`/`+0x5F0`), `PlayMusic` replaces any active fight music without clearing `+0xAF4A`.
  The second argument 1 would stop the current track at once and start the new one at its level, looping, never resumed, the path of the fights' music (`0x696027`).
- **`PlayJingle`** (128, `0x4ADD60`): the same name, its numbers not read, played once on the once-stream, `0x694FE0(id, 1, 1)`: forced, and passing the control.
  It stops whatever plays on the once-stream at once (another jingle, the death's music, a fanfare) and plays at the music's volume, once; it never lowers nor pauses the peace stream, and nothing follows its end (`0x679260` only tells whether it plays).
  In the music's phase or under a fight's music, a jingle other than the fanfares `0x198D`–`0x198F` first ends the fight's music (`0x697710`) and, in the music's phase, sets the alternation's timer to 200 s (`0x6952B8`–`0x695318`), so that the stream crossfades to the ambient loop at the next frame and the music comes back 180 s later by day; in the ambient phase it plays over the loop.
- **`SetScriptSoundControle`** (129, `0x6791C0`) takes its last number (0 without one), whose low 16 bits other than 0 set the control `+0x6B1`, and always sets the control's lapse `+0xB7C8` to 300 s, even in `ATMOSPOT_ARENA_INDOOR` (`0x196C`, where only the stream-switch body is skipped).
  With 1, unless the region's music is `ATMOSPOT_ARENA_INDOOR`, it stores `+0x6B1` = 1 before calling `0x697710` on `+0xAF4A` (so `0x697710`'s inner peace crossfade is refused under `+0x6B1` 1 unless `+0x6B0` is 1, leaving `+0xAF4A` set) and, in the music's phase, sets the alternation's timer to 200 s.
  With 0, unless the indoor arena, it gives the stream back: a crossfade to the region's music `+0x692` in the music's phase, else to the place's ambient loop (`0x696A90`); either nothing where it plays already.
  While the control holds, `playMusic` refuses every call without its third argument (`0x694616`: region music, both alternation switches, `0x696A90` ambient loops, fight end, fight music), `0x694FE0` refuses calls without its own (`0x695045`: death music, fight jingles, quest fanfare), and fight music does not start (`0x695EEF`).
  Meanwhile the region's event still keeps its music in `+0x692` and starts the spot loops (`0x6824AF`).
  The alternation's timer counts on, and a switch that fails is tried again at each frame; the dusk's and the night's requests still set it to 200 s.
  Each update takes the frame's time off the lapse while the control holds, at any hour, and at 0 clears the control and nothing else (`0x69B85C`–`0x69B889`): the control ends 300 s after the last `SetScriptSoundControle`, the stream given back by the next switch.
  The only other writers of `+0x6B1` are the manager's constructor and its reset (`0x676494`, `0x676EA8`; the reset sets the lapse to 500 s).
- **In the scripts** (`PlayMusic`, `PlayJingle`, `SetScriptSoundControle`: 204, 99 and 329 records across campaign trees, mostly in `NetScriptCamp` and its eight copies): the campaign's 20 `PlayMusic` name 13 ambient loops (`ATMO_DUNGEON`, `ATMO_ICE`, `ATMO_WOOD`, `ATMO_VULCANO`) and 7 main-quest scene tracks.
  Two scene tracks are unnamed in the table (`SOUND_FX_MusicEnterKhoradnur`, `MusicFightGiantSpider`: silent).
  Its 11 `PlayJingle` accompany meetings in main quests 42, 43, 53, 54 and 74, the elements' jingles of quests 61 and 67, and two in quests 71 and 74.
  A `PlayMusic` comes under a control, mostly `(1)`, `PlayMusic`, `PlayJingle`, `(0)` in one function; the elements' temples take the stream at entry and return it by timer after the element's jingle, and the giant spider's cave and Malorka's arena at entry and exit or win.
  A few controls are given back only by a later quest's dialogue, which the lapse likely comes before (**hypothesis**).
  So in the music's phase a scene that sets and clears the control ends on the ambient loop, the timer past 180 s, the music coming back 180 s later by day.
- **`ExitQuest` and `LoseQuest`** (`0x46CBE0`, exit flag 1 for `ExitQuest` and 0 for `LoseQuest`, `0x47599A`, `0x475976`) first post (9, `0x42`) and (9, `0x43`) with value `quest < 100` (1 for main quests) at `0x46CC4D`, before testing quest flags or running the section.
  The post fires whatever the flags once `0x48EE20` finds the quest (docs/re/netscript.md, "Quests").
  (9, `0x42`) with the value 0 (`0x67E3D5`) rolls `rand() % 3` and plays `JINGLE_FANFARE01` for 0 and 1, `JINGLE_FANFARE02` for 2 (`03` never), once on the once-stream, `0x694FE0(id, 1, 0)`: forced, but refused under the scripts' control; the fanfares neither end a fight's music nor turn the stream, which plays on under them; (9, `0x43`) plays nothing.
  Before it, in the music's phase or under a fight's music, it asks the music to fall to half over 0.5 s (`0x6792A0(0.5, 0.5)`) and sets `+0xB7D8` to 5 s, after which the update asks it back to its level over 5 s (`0x6792A0(5.0, 1.0)`).
  `0x6794C0` moves the streams' volumes linearly but ends a ramp once both its rates are at most 0.001, so a fall (rate below 0) stops after its first frame: the music drops by its level times one frame's time and rises back.
  The hero's lines by name call the same pair (`0x69428C`, `0x693460`, `0x693480`).
- `InfoPlayer` (`0x4AE350`): the modes 0 and 1 post (9, `0xC8`) and (9, `0xC9`), which play nothing; the mode 2 also plays 7009 through the music once (`0x694FE0(0x1B61, 0, 0)`), an id without a music file (**hypothesis**: silent).
  The mode 3 plays `UI_CLICK01` (7000) in the middle (`playSFX(7000, 1, 0.5, …)`), with or without a text; in the campaign trees only the add-on's side quest 7618 has the mode 3, as it is entered.
  `SetOnKill` (`0x4AA630`) and `SetOnCollect` (`0x4AAAE0`) post `(0xB, 0x10, 0x80000003 / 3)` directly to `0x6194CE` without calling `playSFX(7000)`, so their count and completion notices are silent.
  **Seen**: completing quest 10252's `SetOnKill` ran `0x4AA630` with zero `playSFX(7000)` calls (docs/re/evidence/sound.md, "SetOnKill completion notice is silent").

#### The interface

(14, 2) when the manager's state (`+0x698`) is not 0, 1 or 4: the window 1 `UI_INV_OPEN01` or `CLOSE01` (7111, 7112) by its value 1 or 0; 2, 3, 4, 11, 16, 24, 64 `UI_CLICK01`; 8 `UI_QUESTBOOK_CLOSE01` (7104); 9, 10 `UI_QUESTBOOK_TURN01` (7106); 30 the smith's (7108); 31 the trader's (7109); 32–34 the combo master's (7110); all in the middle.
The buttons' class `0x72B560` plays its own sound (`+0x18`), `0x7172F0` `UI_CLICK01`; (9, `0x46`) `UI_COMPASSPOINTER` (7027) in the game's states 2 and 3.
In `cUI_Options` (`0x7172F0`), each sound-quality radio plays one `UI_CLICK01` as a `cUI_Button2`, and `0x7172F0` plays a second `7000` only when switching across the active 2D/3D mode (`+0x80` 1 for low or medium at `0x717466`/`0x7174D7`, 0 for 3D at `0x717547`).
**Seen**: in 2D mode (`+0x80` 0), clicking low and all-effects quality each played `7000` once (docs/re/evidence/sound.md, "Options sound quality clicks in 2D mode").
(14, 1), which the main menu's credits post with the value 1 as they show and 0 as they end (`0x711DA0`, `0x7125B0`, `0x7128D0`), plays nothing: the handler's kind 14 acts on the sub-kind 2 alone (`0x67A7A0`; docs/re/menus.md, "The credits").
The posts with their window number as an immediate (`push N; push 2; push 0xE; call 0x67A7A0` on singleton `0x6770E0()`): 1 items page show (`0x6C00F0`, value 0), 2 spells page (`0x6C1E60`, value 1), 3 combos page (`0x6BF3F0`, value 0), 8, 9 and 10 quest book, 16 menu over a game (`cUI_EscMenu`, `0x6BB6C0`), 24 town stash (`cUI_Chest`, `0x6ACD80`).
Also posted: 30 smith (`0x6A41F0`), 31 merchant (docs/re/trade.md), 32 combat master (`0x6D1360`), 33 its COMBO page (`0x6D24A0`, non-immediate) and 34 its exchange page (`cUI_MasterLotto`); no immediate posts 4, 11 or 64.
**Seen**: opening the inventory emits `(1, 0), (2, 1), (3, 0), (1, 0), (1, 0)` — `[7112, 7000, 7000, 7112, 7112]` in one frame (after the bar button's `7000` if clicked), while hiding it is silent; tabs emit `7112` (items) or `7000` (spells, combos) (docs/re/evidence/sound.md, "Interface window and taskbar sounds at the Seraphim's start").
**Seen**: taskbar buttons emit `7000` (keys none), the Esc menu emits `7000` on show alone, the town stash emits `7000` on open and close, the quest book emits `7104` and two `7106` on show and `7104` on hide, and the world map is silent (docs/re/evidence/sound.md, "Interface window and taskbar sounds at the Seraphim's start").
`cUI_EscMenu::show` (`0x6BB6C0`) posts `(14, 2, 16, shown)` (`0x6BB70D`) before posting pause `(12, 1, 1)` (`0x6BB8C9`, setting `+0x698` to 1) or unpause `(12, 1, 0)` (`0x6BBA46`), and `0x6847B9` drops `(14, 2)` whenever `+0x698` is 0, 1 or 4.
All five entries (`UI_ESC_OPTIONS`, `UI_ESC_SAVE`, `UI_ESC_EXPORT`, `UI_ESC_QUIT`, `UI_ESC_CONTINUE`) are `cUI_StaticText64` controls whose `0x754390` plays no sound, so opening plays `7000` once while closing by Esc or clicking any of the five entries plays no `7000`.
Clicking `UI_ESC_EXPORT` plays `7017` (`SOUND_FX_WATERDRIPPLE_CAVE01`) from `cConsoleFX`'s first cave water drop when `UI_CHARACTER` opens (docs/re/menus.md, "The sound").
**Seen**: opening the Esc menu played `7000` once each time, whereas Esc to close and all five entries played zero `7000` clicks (docs/re/evidence/sound.md, "All five Esc menu entries play no click").
The smith's show selects the items page as well (event `0x32` of `UI_TABSHEET_INVENTORY`), whose 7112 comes before 7108, and its work plays 7108 again (**seen**, docs/re/blacksmith.md, "Who opens it").
The merchant's show (`0x6DAC77`) sends the tab sheet nothing; the tab sheet's name is pushed by the smith's show (`0x6A424D`), `0x6C64F7`, four sites in the combat master (`0x6D24F5` to `0x6D2CBA`), and `0x6D5699` in the exchange page's show beside `(14, 2, 0x22)`.
The buttons' own sounds (**confirmed**): a `cUI_Button2`'s sound `+0x18` is the first of the control's sounds (`0x731C90` sets `+0x18 + 4n`), set to `UI_CLICK01` by both makers (`0x72A95C`, `0x72AA63`) and changed by no other call or store, so a button whose window routes clicks to `cUI_Button2::input` (`0x72B560`, flag 4) clicks on left press.
  Callers of `0x72A8F0` and `0x72A9E0`: taskbar (6 plus the belt's 10: five via `0x72A9E0` in `0x6E4DF0`, plus the points' "+" at `0x6DF5E4` and belt buttons via `0x72A8F0` in `0x6DF590`), statistics (2), quest book (2), equipment, inventory, menu over a game (embedded `+0x168` alone; its five entries are `cUI_StaticText64`), world map (2), busy dialog.
  Out of game: main menu, saves, combo boxes, network windows, `cUI_Character` (`0x710270`) and `cUI_Options` (`0x718CA0`) (docs/re/menus.md, "The choice's controls" and "The window, its openings and closings").
  Windows that draw and test their own buttons without routing clicks to `cUI_Button2::input` (`cUI_Savegame`, `cUI_Character`, `cUI_QuestBook`) do not play `UI_CLICK01` through those buttons.
  **Seen**: `UI_CLICK01` (`7000`) plays on the inventory's sort button, statistics header bar, world map's pin and close buttons, busy dialog's OK and Cancel, options' Cancel, and credits' Cancel (docs/re/evidence/sound.md, "Button clicks in game and in the menus"; docs/re/evidence/menus.md, "Credits' Cancel plays UI_CLICK01 on page 3 and off-page").
  **Seen**: quest book's close button (`7104` alone) and page arrows (`7106` alone), equipment's weapon handle, menu over a game's entries, main menu entries, hero choice's Back and difficulty drop-down play no click of their own (docs/re/evidence/sound.md, "Button clicks in game and in the menus").
  The combat master's pages make no button: the controls of its COMBO and EXCHANGE pages are statics (`cUI_Static2`), whose event handler (`0x753A80`) answers nothing, and neither page's input plays a sound, so none clicks; COMBO page presses sound only by the inventory pages they select (**confirmed**; **seen**, docs/re/arts.md, "The combat master").
`UI_ELEMENT_*_SFX` (7021–7026), `MUSIC_MENU`, `MUSIC_DEMON_ENDFIGHT`, `JINGLE_MAINQUEST_DONE*`, `SPELL_BLITZSCHLAG`, `SPELL_KUGELBLITZ`, `SPELL_MORPHING`, `SPELL_SHIELD_LOOP`, `TORCH_LOOP01`, `LITTLETHROW_01` (but by its profile 504) and `GLYPHEN`/`HOELLENTOR`/`FLAMME_SFX` (220–222) are played by no call found.
