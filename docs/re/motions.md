# Motions: the clip a creature plays

A model's motion slots are in [docs/02 §4.1](../02-data-formats.md#41-the-mdlmdt-container-and-caches) (`ModelDesc +0x70`).
The weapon kinds are in [docs/02 §6.2](../02-data-formats.md#62-creaturepak-cif-and-weaponpak-wpn), the hands in [docs/re/equipment.md](equipment.md).
Status: **confirmed** on the code unless marked otherwise.
Implemented in `opensacred-game` (`attack`, `crowd`, `forms`, `hit_clips`, `motions`, `npcs/animating`, `npcs/morphing`, `npcs/striking`, `npcs/walking`) and `opensacred-rules` (`arts/clips`, `arts/daemon`, `minds/pursue`, `minds/senses`) (generated from the code's citations of this note).

## The slots of the actions

`0x5467A0` gives the motion slot that a creature plays for an action, of six: 0 standing, 1 walking, 2 running, 3 the fight stance, 4 an attack, 5 defending; for another number it gives 0.
`0x593320` then plays that slot of the creature's model, blending from the clip before; where the model has nothing in the slot, it plays the stand-in that the models' clip getter gives for an attack's slot, else nothing new ("Where the model lacks the slot" below).

A table at `0x956E40` gives each action a row of 20 slots, one for each class of what the creature holds (below):

- standing, 1 to 13 for the classes 0 to 12;
- walking, 27 to 39;
- running, 40 to 52;
- the fight stance, 14 to 26;
- defending, 53 to 65;
- an attack, the first of five, 79 + 5 × the class.

Class 13 has slots of its own (235 standing, 237 walking, 238 running, 236 the stance, 241 an attack, 239 defending), class 14 takes class 12's, and the rest of each row is 0.

For an NPC (`+0x200` bit `0x40` clear) the attack's slot is the single fixed override ("The other cases" below) or the table's first slot for its class (`0x956F80[class]`) whether its model fills it or not (`0x5467A0` at `0x546AF0`–`0x546C44` and `0x546F4D`, **confirmed**).
An NPC never scans or rolls among `first + 1` to `first + 4`, and neither `0x4E4CF0` nor `0x4DCB80` adds an offset to the slot `0x5467A0(4)` returns (**confirmed**).
Where the model lacks that slot, the clip getter `0x4118B0` supplies a stand-in for slots 79 to 153 ("Where the model lacks the slot" below).
A grave's skeleton warrior (`grab_21` and the like: the type 32 holding the dagger 1712, class 5 `DOLCH`) has no attack of its dagger's class: its model `SKEL_WARRIOR` fills the slots 79 (`SKLW_ATTACK_BH_A`), 84 and 85 (`SKLW_ATTACK_1H_A`, `_B`), 99 and 114 of the attacks, so that the getter gives it the slot 84's clip for the slot 104 ("Where the model lacks the slot" below).

The classes agree with the names of the clips in the slots, over the 231 models in `Models.tmp` that have a slot 1: 0 `BH` (bare hands), 1 `1H`, 2 `2H`, 3 `2H_AXT`, 4 `STAB`, 5 `DOLCH`, 6 `WURF`, 7 `BOGEN`, 8 `2WAFFEN`, 9 `1H_KLINGE`, 10 `2H_KLINGE`, 12 `ARMBRUST`; no model has a clip named for class 11.
Most models fill few slots: a thief's idle `THFM_IDLE_BH` fills 1, 14 and 21, its walk 27, its run 40, and its `THFM_HORSE_IDLE`, a rider's idle in the saddle, 169.

## Where the model lacks the slot

`0x5467A0` tests the model's slot (`0x4117B0`) and, where it is empty:

- standing, takes slot 2 where the model has it, else 1;
- walking, takes the first of 27, 28 and 29 that the model has, as a walk (it sets the creature's gait, `+0x1F8`, to 1), then of the runs 40, 41 and 42, as a run (gait 2), else the standing slot as above;
- running, takes the runs first, as a run, then the walks, as a walk, else the standing slot;
- in the fight stance or defending, takes the standing slot of its class from the table.

A creature that walks on a run's clip so moves at its run speed, which `0x4F75F0` takes by the gait (docs/re/movement.md, "The speed").

The actions that play a slot themselves through `0x593320` (an attack's of the table, a shot's, the Seraphim's bolts' 145 and 164) take none of those stand-ins; the models' clip getter gives one of its own for an attack's slot alone (**confirmed** by code; **seen** through 300 shots of three ice druids: docs/re/evidence/fight.md, "The shot's steps: a soldier's, druids' and the Mage's shots").

- **The getter** (`cGrannyModelManager::getMotion`, `0x4118B0`): a model's slot table (`ModelDesc +0x70`, docs/02 §4.1) holds 0 for a slot it lacks.
  For such a slot from 79 to 153 the getter gives the clip of the slot 89 where the model has it (`0x4117B0`), else of 84, else of 79: the first attacks of the classes 2, 1 and 0, `*_ATTACK_2H_A`, `*_ATTACK_1H_A` and `*_ATTACK_BH_A`.
  It gives no clip where the model has none of the three, and for a slot outside 79 to 153.
- **The player** (`0x593320`, its arguments the slot, a blend, the loops and a rate): it asks the getter for the slot's clip, the slot 174 trying 173 after it.
  With a clip it starts a control of it at the call, so that the clip's start on Granny's clock is the call's moment, with its loops and at the speed `GameSpeed` times the rate and the creature's time factor `+0x2C9` (`0x413610`), and blends to it over the blend divided by the rate and that factor, at most 0.2 s.
  It gives the clip in play, which blends out, the same rate (`0x413610` at `0x5935D6`; "The rate of the clip in play" below).
  The blend is Granny's weights: the new clip's rising from 0 to 1 over its length, laid over the clip in play ("A clip over the clip in play" below).
  Until the blend's end (`+0x22D` on Granny's clock) the clip in play (the control at `+0x48`) and the slot in play (`+0x64`) are the old ones, the new control waits at `+0x235` and the slot asked at `+0x241`.
  The creature's animation step (`0x5941A0`, which its render and its update call) then makes the new control the clip in play, `+0x64` the slot asked and `+0x241` 0.
  It does so at the first frame at which Granny's clock has reached the blend's end (`0x59444E` to `0x594534`), or where that end lies more than 150 s ahead (`0x59453B` to `0x5945D8`).
  There the control at `+0x235` is copied to `+0x48`, `+0x241` to `+0x64`, and six dwords from `+0x22D` on are zeroed by one string store (`rep stosd` at `0x594534`, and at `0x5945D8`), clearing the end, the new control and the slot asked at once; an end of 0 clears the end and `+0x241` alone (`0x5945DF` to `0x5945E6`).
  The queued clip's start ends a blend still running the same way (`0x5949C1` to `0x5949D4`, `0x5949EB`), then writes its own slot (`+0x214`) into `+0x241` and its end into `+0x22D` (`0x5949F9` to `0x594A15`).
  Each clear is a string store through `EDI` rather than a store at `+0x241`'s displacement.
  **Seen**: each blended clip wrote its slot into `+0x241` and `0x594534` cleared it about 0.2 s later for a 0.2 s blend, moving the slot into `+0x64` (docs/re/evidence/motions.md, "Blend-in slot +0x241 written and cleared at blend end").
  A play that comes while a blend runs first ends that blend at once, and one that finds no slot in play (`+0x64` 0) takes its clip into play with no blend.
  Before adding the new control, it empties the queued clip ("A queued clip" below: `+0x214` to `+0x228`, `0x593476` to `0x59348C`), so that a clip it starts drops any queued clip; with no clip from the getter it returns before that, leaving the queue intact (docs/re/arts.md, "Which arts end at their act").
  So with a stand-in the slot in play is the slot that was asked, which the model lacks, and the stand-in's own slot is kept nowhere.
  With no clip it sets the creature's `+0xB0` bit of the value 1 and returns: nothing starts, the clip in play goes on, and `+0x64` and `+0x241` stay.
- **The bit** (`+0xB0`, the value 1): the three starters of a clip alone write it, setting it where the getter gave no clip and clearing it where one started: `0x593320`, `0x593770` (a clip over the one in play, "A clip over the clip in play" below) and the animation step's start of a queued clip (`0x594BE5`–`0x594C2D`).
  Nothing reads bit 1 of `+0xB0`: `.text` tests bits 2, 4, 8, `0x10`, `0x20` and the high bits, never bit 1 (**confirmed**).
  So it ends no action and sends no creature to its idle; an action goes on as its own states have it.
- **A queued clip**: `0x5491F0` keeps a clip to come at `+0x214` (its slot, its loops at `+0x218`, its rate at `+0x21D`, its blend over the attack speed at `+0x221`); the attack action, the mover and the arts' executors call it.
  Once what is left of the clip in play is at most that blend, the animation step starts it as `0x593320` does, at `GameSpeed` times `+0x21D` and `+0x2C9` (`0x594BB1`, `0x413610` at `0x594BE0`: the clip it starts alone, not one already in play).
  A clip that the player (`0x593320`) starts empties it ("The player" above).
- **The fractions**: an action that times itself by the clip in play reads the motions' record of the slot in play (`0x4135D0` with the model, `+0x64` and an index `k`: the record whose number the model's slot table holds, its float `+0x80 + 4k`, so `+0xA0` for 8 and `+0xA4` for 9).
  For a slot the model lacks that is the record 0, `INVALID_MOTION`, whose `+0xA0` is 0.401854, `+0xA4` 0.508987 and `+0x9C` 0.6 (`MOTIONS.PAK`, docs/02 §4.1).
  So a stand-in clip is timed by those two fractions and not by its own record's, and its speed takes no factor of its own, 0.6 lying below the 0.8 from which `0x413610` takes one (docs/re/movement.md, "The motions' own factors").
  **Seen**: the Mage's shot of lacking slot 119 read 0.6 and played at `GameSpeed` times its rate alone (docs/re/movement.md, "The motions' own factors").

The ice druid (141, the model `ICEELVE_DRUID`, which fills 79, 84 and 89 and neither 145 nor 164) shows both cases (**seen**; the shot's own steps are docs/re/fight.md, "The archers"):

- With the effect 16 its shot asks for the slot 145 at the rate 2.1, and the getter gives `ICEF_ATTACK_2H_A`, the slot 89's clip of 3.26 s, which plays in 1.2419 s (`GameSpeed` 1.25 times 2.1), blended in over 0.119 s; the slot in play is 145 from the blend's end.
  Its bolt leaves at the first tick at which the clip has played 0.401854 of its length, which is 0.499 s after the shot began, so at the fifth tick: through 194 bolts the least fraction at a bolt's tick was 0.4025 and the greatest at a tick before one 0.3892, where the clip's own record has 0.343319.
- With the effect 17 its shot asks for the slot 164 at the rate 1.0: the getter gives nothing, the bit is set, and the clip in play stays, the druid's stance (`ICEF_FIDLE_BH`, the slot 14, its hands emptied by the effect) or its walk.
  The two bolts leave by that clip and its slot's record, whose fractions are 0: the first at the shot's first tick after its start, the second once at most 0.4 of the clip's loop in play is left (through 106 pairs the second's least fraction was 0.6056, the greatest at a tick before one 0.5982).
- Its first shot after its art's cast is as the later ones: the cast's clip (154) has ended and its stance (18 with the staff of the effect 16) or its walk is in play as the shot starts.
  **Seen**: its bolt left 0.53 s after asking slot 145 (0.52 s beside a Vampiress; docs/re/evidence/fight.md, "The shot's steps: a soldier's, druids' and the Mage's shots", docs/re/evidence/ai.md, "Ice druids' orders by a Vampiress's start").
- Its walks and runs are the mover's plays (`0x4F54E6`–`0x4F5537`): the slot of `0x5467A0` for its gait (`+0x1F8`), looped 10,000 times and blended in over 0.125, at `0x585070` times its time factor `+0x2C9` over 100 (1.3 for the druid).
  **Seen**: its walk and run slots 27, 31, 40 and 44 played at 1.3 from `0x4F553C`, and its stances 14 and 18 at 1.0 from the standing action and the shot's end (docs/re/evidence/motions.md, "Ice druid's walk, run and stance clip rates").
- Its stance after a shot of the slot 164 loops in 0.656 s or in 0.5046 s: `ICEF_FIDLE_BH` (0.82 s) at the rate 1.0, or at its pace's 1.3, `0.82/(1.25·1.3)`, which its own search of a way sets after the stance's start ("The rate of the clip in play" below; **seen**: docs/re/evidence/motions.md, "Ice druids' stances paced or left at 1.0 after effect-17 shots").
  The shot's end starts the stance at the rate 1.0 and blends to it over 0.2 s; the druid, which holds no ranged weapon, then takes its target up again in its idle handler, whose search of a way to the target (`0x4F7710` at `0x544217`) sets the clip in play to `GameSpeed` times its pace (`0x4F75F0`).
  Where that search comes before the blend's end, the clip in play is still the stance before, which blends out at that rate, and the new stance plays on at 1.0; where it comes at or after the blend's end, the new stance is in play and plays at 1.3 until the next shot's end starts another, the shot of the slot 164 starting none.
  **Seen**: of 651 stances read in a shot, 284 looped in 0.5046 s (paced at 1.3 after the 0.2 s blend ended) and 367 in 0.656 s (searched during the blend, pacing the outgoing stance) (docs/re/evidence/motions.md, "Ice druids' stances paced or left at 1.0 after effect-17 shots").
  The search comes in the tick of the hero's first look after the end's tick, one to three ticks after the end, because the end-tick look runs before the druid's update while its shot still plays (docs/re/fight.md, "At range: the AI's state 8").
  **Seen** through 356 shots (docs/re/fight.md, "The archers"): a search one tick after the end (100 to 134 ms) came before the blend's end and left the stance at 1.0 (150 of 152), two ticks (200 to 234 ms) paced it save six at 200 ms (77 of 83), and three ticks (300 to 417 ms) paced it always, a walk aside.
  So the stance plays at 1.0 exactly where the hero's look comes at the tick right after the shot's end.
- Its second bolt leaves by the stance's place in its loop at that rate (the shot's steps, docs/re/fight.md, "The archers"), and a fast stance comes with a late search, so later in the stance's loop.
  **Seen** (docs/re/evidence/motions.md, "Ice druids' stances paced or left at 1.0 after effect-17 shots"): at the shot's first read a fast stance had played 0.17 of its loop (median of 284 shots) and the second bolt waited for 0.6 of the next loop (0.32 to 0.55 s, median 0.43 s; shots 0.88 s apart).
  In the same run, a slow stance had played 0.66 of its loop (of 367) and the second bolt left at the next tick, 0.20 to 0.25 s after the start, with shots 0.80 s apart.
  In ticks (**seen**: docs/re/fight.md, "The archers"): the shot starts two ticks after the waking look and its first bolt leaves at the next tick, so a stance at 1.0 (searched one tick after end) has played four ticks (about 0.66) of its 0.656 s loop and looses the second bolt one tick later.
  A stance paced two ticks after the end stood at 0.93 to 0.96 of its loop at the first bolt, one paced three ticks after stood at 0.08 to 0.18, and the second bolt left two to four ticks after the first, three in most.
  The shots came 6 or 8 ticks apart after a stance at 1.0 (0.833 s the median) and 8, 9 or 11 after one at 1.3 (0.95 s), seldom 7 or 10.

Who else meets a lacking slot (`ModelDesc +0x70` against `items.pak`'s creature models, **confirmed** on the data):

- Every play goes through the getter (the attack action `0x4E4CF0`, the arts' executors, the spells' cast, the shot), so the stand-in serves the attacks and the slots 144 to 153 of the kicks and the specials, and a cast's slot from 154 up that a model lacks plays nothing.
  Of the casters of `0x4D4E50` (docs/re/ai.md, "The creatures' spells"; **confirmed** on the data against `0x522030`'s slot for each spell, the aid's heal and shields among them), these cast with a slot that their model lacks:
  - goblin mages 127 and 143, the god 144, terror sprinter mage 212, and prince's guards 187, 205 to 208, 253 to 255 and 330 to 332: plant cage (40, slot 158);
  - wood elf 02 (105, `WALDELFE_DARK`, which has 154 and 155 alone): every spell — 34, 38, 40, heal 7 and shields 24 and 2 (slots 157, 162, 158, 161, 162, 163);
  - dryad druid 216 and priestess 311 (whose models hold no cast's clip): every spell;
  - Sharifa 697: spell 39 (slot 159);
  - the god's child 145: lightning 13 (slot 158).
  Every other caster's model holds its spells' slots: the mummies, the magic skeletons, the orc shaman, the black magicians 258 to 271, the priest 312, Anducar, his demon, his guard, the demon prince, the dark elf 693, Sharifo, the ice elf, its champion and the ice druid; the dragons' 81 and the big demons' 144 and 145 lie in the getter's range.
  Such a cast starts no clip, and its spell acts at the first test of the cast's action (`0x51D150` at `0x51D515`), which `0x521D60` answers with 100 for a clip of more than 1,000 s (a stance or move looped 10,000 times).
  **Seen**: a priestess 311 asked lacking slot 157 from `0x521C14` at blend 0.2 and rate 1.2, and `0x521D60` answered 100 about 0.1 s later while her run 40 or stand 1 played on (docs/re/evidence/motions.md, "Priestess 311 casting with lacking slot 157").
- The slots 145 and 164 are asked for a shot of the effects 16 and 17 alone (the Seraphim's 1018 and 1019), which of the creatures the ice druid alone orders itself (docs/re/ai.md, "The creatures' spells"); of the creature types' models only the Seraphim's fill both slots (`SERAPHIM`, the types 1 and 132, and `SERAPHIM_HOLO`, 135), so the two cases above are the druid's alone in play.
- A plain shot asks for its holder's attack slot (`0x5467A0`'s action 4: 114 with a bow, 139 with a crossbow or a musket), and the makers of the creatures' weapons give no ranged weapon to a model without the slot 114, nor a crossbow or a musket to one without 139 (docs/re/spawning.md, "`MakeGroup`"), so a plain archer's model has its shot's clip.
  A weapon of the kind 13 asks for the slot 241, which the Dwarf's model alone fills and for which the getter has no stand-in; the fills' weapon pools (`wea.bin`) hold no weapon of the kinds 13 and 14.
  Neither do the scripts' records (**confirmed** on the data: no `CreateNPC`'s or `EquipNPC`'s items of the 20 trees name the types of those kinds, 1849, 1853 to 1857, 7724 and 7816 to 7821).
  A hireling takes a weapon only where its model has the slot of its kind's first attack, 241 for the kind 13 (`0x6D6B90`, docs/re/ai.md, "A hireling's hands"), so that no creature asks for 241 but of a model that fills it.
- A melee strike of a class the model lacks takes the stand-in: its clip is the slot 89's, 84's or 79's, timed by the record 0, whose second fraction above 0 marks a second hit (`0x4EA1F0`) that a creature of the heroes' class alone takes (docs/re/fight.md, "The second hit is the heroes' class's alone").
  An NPC's attack leaves its step at its first hit, so a grave's skeleton warrior with its dagger swings `SKLW_ATTACK_1H_A` and hits once, at the first tick past 0.401854 of it.
  **Seen**: the grave skeleton warrior asked slot 104 (blends 0.25 first, 0.2 chained, rate 1.4), received stand-in slot 84 (`SKLW_ATTACK_1H_A`), read record 0's 0.401854 and 0.508987, and struck once per swing (docs/re/evidence/motions.md, "Grave skeleton warrior swinging stand-in slot 84 with a dagger").
- No model with attack clips lacks all three of 89, 84 and 79 but those of the types 199 and 340 (`STACHELALBAUFBLUTSCHRECKE` and `STACHELALBAUFBLUTSCHRECKE01`, the slots 109 and 114 alone).
- The getter gives the slot 79's clip where a model fills 79 and neither 84 nor 89 (**confirmed** on `ModelDesc +0x70`).
  Of the models with an attack's slot past 83, these are `VLADY_N` (79, 80, 144 to 153), `MEDUSA` (79, 99, 100), and the monsters whose other attacks are 80 and specials 144 to 146 (`ANDUCAR_DEMON`, `BIG_DEMON`, `BLUTSCHRECKE` and its saddled one, `EITERBLUME`, `EITERBLUME01`, the three `GEHIRNFUESSLER`, the three `KILLERKRABBE`, `RINGELWUERGER`).
- **Who strikes with the slot 79's clip as a stand-in** (**confirmed** on `ModelDesc +0x70` against `items.pak`'s creature models; **seen**: docs/re/evidence/motions.md, "Gargoyle and capital-gate rebels swinging stand-in slot 79"): 155 creature types have a model that fills the slot 79 and neither 84 nor 89, most of them beasts whose one attack is the bare hands' 79.
  Of those with other attacks, the Vampiress's night form (`VLADY_N`, 7) takes the class 0 whatever she holds (`+0x14` bit `0x2000`, "The class of what a creature holds" below), so that she asks 79 itself.
  - No fill arms any of them: every `MakeGroup` rule of the 20 trees that names one of these types gives its first item at the chance 0, so that no second follows, and the general maker gives a weapon only of a kind whose first attack's slot the model fills (`0x8B`, `0x54`, `0x59`, `0x5E`, `0x68`, `0x6D`, `0x72`, `0x77`; docs/re/spawning.md, "`MakeGroup`"), none of which these models fill.
  - The scripts arm a few with a weapon of a class their model lacks, so each strikes with its model's `*_ATTACK_BH_A` as stand-in:
    - quest 2002's arena foes (`monster2_2002`, 11 trees): gargoyle 02 (61, `GARG_ATTACK_BH_A`) in 45 records and mummy (44, `MUMY_ATTACK_BH_A`) in 5, with two-handed weapon 1726 (kind 2), asking slot 89;
    - quest 56's rebels at the capital's gates (`OMO56HauptstadtTor1` and `Tor2`, 9 trees): three of type 653 (`citizen_mal`, `CITM_ATTACK_BH_A`) with weapon 1729 (kind 1) and shield 1207, asking slot 84;
    - quest 1501's `Res:17014` (656, `citizen_mal`, 11 trees) with bow 1782, which `CreateNPC` converts to kind 1 because its model lacks slot 114 (docs/re/spawning.md, "`MakeGroup`"), asking slot 84;
    - quest 10260's chest guards (`fillchest_chestQJ_01`, 20 trees): mummy 01 (64, `MUMY_ATTACK_BH_A`) and ghoul (36, `GHUL_ATTACK_BH_A`) with weapon 1719 (kind 1), asking slot 84.
  - Anducar's demon (183, `ANDUCAR_DEMON`, the slots 79 and 144) at the Underworld's end: the `refresh_a` of the add-on's ten trees and of `netscript` (their quest 56, the same function in the 11) turns Anducar (`res:17810`, 182) into his demon by a `Morph` and then gives him the ogres' two-handed weapon 1804 of the kind 2 by an `EquipNPC`, so that his strikes ask 89 and take the slot 79's clip.
    The weapon's values are made at the level that the `Morph` set, 1 scaled and held as a `CreateNPC`'s level (`0x564D60(1, 0, 0)`, docs/re/netscript.md, "The other kinds, the waits and the cinema"), since the item maker takes the creature's level `+0x3FE` (`0x5D5080`, docs/re/netscript.md, "`EquipNPC`") and the `SetNPCState` of 1000 comes after (**confirmed** by code, not seen).
  - Quest 2502's `change2502` is none of these: it turns `res:17298` (692, `citizen_mal`) into the black magician 270 by a `Morph` and then gives it the staff 1877 of the kind 4 by an `EquipNPC`, and the model `BLACK_MAGICIAN` fills the slot 84 (with 79, 104 and 109 of the attacks), so that its strikes ask 99 and take the slot 84's clip (**confirmed** on the data).
    The staff is made, at the level that the `Morph` set as for Anducar's demon above: the quest's entry has made the creature anew without the merchant's tag that `Region25Init` gave it (docs/re/trade.md, "The stock"), and that tag alone turns an `EquipNPC` into entries of the traders' list (docs/re/netscript.md, "`EquipNPC`"; **confirmed** by code, not seen).
    **Seen** with `change2502` run on `Region25Init`'s merchant itself, which no play does: it became a hostile 270 and the item maker never ran (docs/re/evidence/motions.md, "Quest 2502's merchant morphed: no weapon made").
  - The other `Morph`s of the 20 trees into these types turn creatures made without items and given none after (a flight lizard into a dragon, two horses into a flight lizard and a harpy, a farmer into a gargoyle, a townswoman into a farmer, a wolf back from another type into a wolf).
  - **Seen**: gargoyle 02 (slot 89) and capital-gate rebels 653 (slot 84) received stand-in slot 79 and struck once per swing at record 0's first fraction 0.401854 (docs/re/evidence/motions.md, "Gargoyle and capital-gate rebels swinging stand-in slot 79").

## The rate of the clip in play

A clip's speed on Granny's clock is Granny's parameter 2 of its control, set by `0x413610` (the model, the slot, the control, a rate): `GameSpeed` times the rate, times the slot motion's own factor where that lies in [0.8, 5) and is not 1 (`MotionDesc +0x9C`, docs/re/movement.md, "The motions' own factors": the bows' and crossbows' of seven classes).
**Seen**: the Mage's bow clip played at `1.25 · rate · 1.4` (docs/re/evidence/movement.md, "Mage bow and crossbow motion factors in 0x413610").
Its callers:

- the clip player `0x593320`, for the clip it starts (`+0x235`) and for the clip in play that it blends from (`+0x48`, at `0x5935D6`), both at the play's rate times `+0x2C9`; `0x593770` for its own clip; the queued start (`0x594BE0`) for the clip it starts, at `+0x21D` times `+0x2C9`; the objects' player `0x44A6C0`;
- the time factor's setter `0x537160` (the effect 15, docs/re/arts.md, "The effects");
- the objects' play of a slot `0x44A6C0` (the creature's `0x5930B0`, its virtual `+0x2C`), at its rate times `+0x2C9`.
  A load calls it for the slot in play of each model with the speed that its save read as the rate, so the clip plays again from its start `GameSpeed` times the own factor faster than at the save (**seen**: docs/re/saves.md, "What a load gives back of the doings");
- the shot's action at `0x4DF306`, for a shooter without the effect 17's bit and without a gun: the hero's shot going on, for the slot in play (**seen**: docs/re/fight.md, "The archers");
- the gait's speed `0x4F75F0`, which sets the clip in play (`+0x48`, its slot `+0x64`), whatever that clip is, to `GameSpeed` times the pace's factor, the pace times `+0x2C9` over 100 (docs/re/movement.md, "The speed"), and leaves a clip that a blend is bringing in (`+0x235`) as it is.

`0x4F75F0` runs at every search of a way (`0x4F7710`, docs/re/movement.md, "Searching again"), in the straight mode's line (`0x4FB7E0`, which the mover calls at `0x4F559C` and `0x4F6922`), as the hero takes the walk (`0x4F50F4`) and at two of the network's events of a gait (`0x531062`, `0x531187`).
Where a move follows the search, the mover's play gives its walk or run the same rate and the clip it blends from too, so nothing shows; a creature that walked and then stands takes its stand from the walk's end at the rate 1.0 (`0x4F7192`).
Where no clip starts after the search, the clip in play keeps the pace's rate until the next start of a clip; where a blend runs at the search, the clip blending out takes it and the one coming in keeps its own.
The hero's cursor update tests the right button's art at the cursor twice a frame (`cEngine_updateWorldCursor` calling `0x51D840` at `0x612E28`), and the launch test on an enemy without a line of sight asks a way (`0x4F7710` at `0x51DDC5`; docs/re/arts.md, "The special weapon arts"), whose `0x4F75F0` paces the hero's stance while the cursor rests there.
Granny keeps a clip's own time through the change: its start on Granny's clock moves later, so that its end is where its loops end at the new speed from the place the clip had reached.
**Seen**: the starts of the druids' paced stances lay within two frames of `T1 − (T1 − T0)/1.3` (`T0` the start, `T1` the change, 33 to 85 ms after `T0`; docs/re/evidence/motions.md, "Ice druids' stances paced or left at 1.0 after effect-17 shots").

**Seen**: ice druids' idle searches (669), the hero's cursor art tests (5,516), and townsfolk and goblins' mover searches paced the clip in play (docs/re/evidence/motions.md, "Way searches pacing the clip in play across creatures and hero").

## Where a clip starts in its loop

- The clip player (`0x593320`) adds the clip it starts as a Granny control (`0x4040D0`, `GrannyAddControlledAnimation`) given no start of its own, so that it starts at Granny's clock as it is (docs/re/effects.md, "Granny's parameters"), at the beginning of its clip; it sets the control's loops, weights and speed (`0x413610`), never its start.
- The play of a slot with no blend (the creature's virtual `+0x2C`, `0x5930B0`, with the objects' `0x44A6C0` under it), which the mover calls at a leg whose gait's slot is neither the clip in play nor the one blending in (`0x4F69A2`, "The Daemon's form" below), starts its clip so too.
  For a creature that plays no clip yet (`+0x64` 0, as it is made) and a clip of more than one loop, it instead sets the start to Granny's clock less `(rand() % 51) · 0.01` s (`0x593201`–`0x593258`), so that it begins 0 to 0.5 s into its loop.
- **A creature's first clip** comes, for nearly every creature made, from its standing action's start (`0x544890` at `0x5453F6`–`0x545411`, sub-state 0): `0x5467A0(0)` through the clip player at blend 0.15, 10,000 loops and rate 1.0, so at its beginning.
  A creature whose first act is a walk takes its walk's clip from the moving action's order through the clip player too, at blend 0.125 (`0x4F553C`), at its beginning.
  The random start is reached only where a creature's first clip is played looped without a blend before its standing action runs:
  - the stop `0x54E6D0`, which plays the standing slot with loops `FLT_MAX` for a creature in an action or AI state (at `0x54E778`);
  - the teleport `sdk_ENGINE_TP` (`0x54D9D0`, standing slot with 10,000 loops at `0x54DEB6`);
  - the scripts' anim mode in standing sub-state `0x65` (`0x544BAA`, slot `+0x154` with loops `+0x158` when above 1; docs/re/netscript.md, "The anim mode and the creatures' queues");
  - the mover's leg (`0x4F69A2`).
  **Seen**: 20 of 21 newly spawned or loaded creatures started their first clip at its beginning, and only one (type 50, stopped by `0x54E778`) took the random offset (0.06 s into its loop) (docs/re/evidence/motions.md, "First clips of 21 spawned and loaded creatures").
  So the creatures that a fill, a spawn or a script makes together start their idles in the same frame at their beginning, and idle in step until their idles' rolls or their walks part them.
- So a creature's walk and run, the hero's among them, start at their beginning whether they follow a stance, an idle or another clip: neither a phase kept from the clip in play nor the fraction `+0x564` sets their place, and a speed set later keeps the clip's own place (`0x413610`, docs/re/effects.md, "Granny's parameters").
- The walk's block's fraction (`0x5983D7` to `0x59840C`, docs/re/sound.md, "The other creatures' footsteps") is not that place: it reads Granny's clock (`GrannyGetCurrentTime`) and control parameters 0, 1 and 3 (start, end and loops, `GrannyGetAnimationParameter`).
  It keeps the fractional part of the clock times the loops over the end less the start, which is the whole clock over the clip's loop at its speed, where the clip's own place is the clock less its start over that loop.
  The two differ by the phase of the clip's start on the clock, new at each start of a clip and at each speed set anew.
- **Seen**: across 21,945 walker updates `+0x564` matched Granny's clock over the clip's loop within 0.0001, while every walk and run started at 0 on its own clip (docs/re/evidence/motions.md, "Walk and run start phase and +0x564 clock fraction").

## A looping clip's wrap

In `granny.dll` 1.2b (base `0x10000000`, **confirmed** by code, and **seen** where marked):

- A control's clip time is Granny's clock less the control's start, times its speed, wrapped by its clip's length while it lies below its loops' count of lengths (`0x100016E0`, docs/re/effects.md, "Granny's parameters").
- The length is the controlled animation's `+0x80` (its virtual `+4`, `0x1001AA80`), which its maker copies from the animation's `+8` (`0x1001AC40`): the clip's last key's time (docs/02 §4.2).
- Each time step samples every bone but the root at that clip time with the tracks' own wrap off: the bones' pass `0x1001B270` hands `0x1001B120` the flag 0, under which it neither wraps the time nor takes keys across the clip's end, and a split track's sampler (`0x100022B0`) evaluates curves padded to hold their first and last keys (docs/02 §4.2).
  The root's track goes another way ("A clip over the clip in play" below).
- So at a clip time of 0 each bone stands at its first keys, and as the time nears the length at its last keys.
- Nothing blends one loop into the next: the first step past the length samples the clip near its start, so that a bone whose last keys lie off its first moves by that difference within one frame, at each wrap.
- **Seen**: at each of 5,891 and then 6,830 steps of 21 and 26 controls the clip time was `fmod((clock − start)·speed, length)` exactly, the lengths those of the clips of the creatures about (docs/re/evidence/motions.md, "A rabbit's run wrapped by Granny's clock").
  A rabbit's run (`RABT_RUN_BH`, 0.38 s, at the speed 1.625) passed its end 12 times in 2.97 s, each time between two frames in a row, from 0.367 to 0.376 s of the clip to 0.014 to 0.075 s.

**The clips that jump most** (**confirmed** on the data: the bones' places in the model composed from its bind pose and the clip's keys, at 17 times evenly spaced from the clip's start to its end).
Of the 851 clips of the looping slots (1 to 52, standing, the stance, walking and running, and the class 13's 235 to 238) that the creature types' models fill, 75 have a bone whose last place lies off its first by more than twice its largest move between two of those times in a row, and by more than 2° or a hundredth of the model's size.
In them, the bones whose own last keys lie farthest from their first, the turn between the two, and the vertices weighted on each bone:

| Clips (types) | Bones | Drawn |
|---|---|---|
| The dark elves' (`DELV`, `DLNP`, `DLN2`: 4, 319, 320, 326, 327) and the ice elves' (`ICEE`, `ICEC`: 140, 146) `*_FIDLE_1H_KLINGE` and `*_FIDLE_2H_KLINGE` | `elve_magician_body` 90° | none |
| Their `*_IDLE_1H` | the tail's `Bip01 Tail1` to `Tail3`, 10° to 24° | none |
| Their walks and runs (`*_WALK_*`, `*_RUN_*`) | `elve_magician_body` 89° to 91° in the walks and `*_RUN_ARMBRUST`; the tail up to 19°; the legs' bones up to 28°; the left forearm 17° in `DLNP_WALK_1H_KLINGE` and `DLN2_WALK_1H_KLINGE` | none on the first two; 11 to 74 on each leg's bone, 32 on the forearm |
| `RABT_RUN_BH` (516) | the left foot 102°, the left thigh 94°, the right calf 73°, the right thigh 64° | 7, 17, 17 and 16 |
| `CITF_RUN_BH` (657); `CIFC_RUN_BH` (702) and `WFC1_RUN_BH` to `WFC3_RUN_BH` (229 to 231) | the left foot 52°; 36° | 25; 36 |
| `MEDU_IDLE_STAB`, `WOGG_IDLE_STAB`, `WOCH_IDLE_STAB` (136, 144, 145) | the mouths' bones `1_mouth1` to `12_mouth2`, up to 45° | 2 to 8 on each |
| `MEDU_FIDLE_STAB` | `Bone132` 170°, `Bone133` 126°, `Bone202` 93°, `Bone58` 89° | 5 to 13 on each, 58 to 78 with the bones under them |
| `SERA_FIDLE_2H` (1, 135), `ELFF_FIDLE_2H` (5), `ICEF_FIDLE_2H` (141), `MAGE_FIDLE_2H` (3), `WILB_FIDLE_2H` (83); `MAGE_FIDLE_STAB`, `WILB_FIDLE_STAB` | the left upper arm and hand 8.3°; 16.6°; turned evenly through the clip, at most 0.5° between two times in a row in the stances of two hands | 29 to 45 on the upper arm, 27 to 40 on the hand |
| `ELFF_RUN_STAB`, `ICEF_RUN_STAB` | the head and `Bip01 Neck1` 34° | 185 on the head |
| `ELFF_RUN_1H`, `ELFF_RUN_BOGEN`, `ICEF_RUN_1H`, `ICEF_RUN_BOGEN`, `DRF1_RUN_1H` (218) | the ponytail's `Bip01 Ponytail11` to `14`, `23` and `24`, 11° to 28° | 3 or 4 on each |
| `DWAR_WALK_1H`, `DWAR_WALK_2H_AXT`, `DWAR_WALK_ARMBRUST`, `DWAR_WALK_PISTOLE` (8) | the left thigh 23°, the left calf 21°, `Bone03` 20°, `Bip01 Ponytail1` 13° | 25, 32, 4 and 11 |
| `MINO_RUN_BH` (41 to 43), `BMAG_RUN_BH` (258), `DRUD_RUN_BH` (310), `DPI1_RUN_BH`, `DPI2_RUN_BH` (214, 215), `FEGH_RUN_BH` (73), `DAEM_RUN_2WAFFEN` (9), `PI02_WALK_BH` (172) | the calves, thighs and feet 10° to 40°, the minotaurs' `Bip01 Ponytail23` and `24` 27°, the Daemon's right forearm 22° | 22 to 70 on each leg's bone, 18 on the ponytail's, 32 on the forearm |
| `MESP_IDLE_BH`, `MESP_WALK_BH` (75), `SAAB_RUN_BH`, `SAB1_RUN_BH` (199, 340), `FLIZ_IDLE_BH` (35) | their own bones, `Bone09` to `Bone37` and `Bip01 L wing02`, 5° to 24° | 14 to 31 on each |

- **`elve_magician_body`** in the seven models of the dark and the ice elves (`DARKELVE`, `DARKELVENPC`, `DARKELVENPC2`, `DARKELVE2B`, `DARKELVE_SLAVE`, `ICE_ELVE`, `ICE_ELVE_CHAMP`) is the node of their body mesh's object, which bears its name, a bone under `__Root` with no bone under it (**confirmed** on the data).
  No vertex of their meshes is weighted on it, the body mesh being skinned to the `Bip01` bones, and no string of `Sacred.exe` names it.
  In the clips that move it, it turns about one axis from 3° to 5° at its first key to about 94°, comes within 6° of that 0.26 to 0.29 s into the clip and holds there, so that each wrap turns it back by about 90°, moving nothing drawn.
- The dark elves' tail, `Bip01 Tail` to `Tail3`, and their `Dummy13` carry no vertex either.

## A clip over the clip in play

In `granny.dll` 1.2b (base `0x10000000`: exports `_GrannySetAnimationParameter@24` into `0x10033460`, `_GrannyReleaseControlledAnimation@12` into `0x10033030`, `_GrannyAdvanceTime@12` into `0x10007080`; parameters 0 to 3 are docs/re/effects.md, "Granny's parameters") and in `Sacred.exe` (**confirmed** by code, and **seen** where marked):
Each clip of a model is a Granny control of its own start, speed, loops and weight, and Granny's clock keeps the controls of every model in one list, in the order they were added, the newest last (`0x10006CB0`, `0x10007890`).

- **A control's weight** (`0x10001A30`) at a time `t`, with `e` the time since its start (parameter 0) and `T` its span (clip length over speed times loops):
  - below `e = 0`, parameter 5 (`+0x38`, 0 as made);
  - from there to parameter 4 (`+0x3C`, 1.0 as made) linearly over parameter 6 (`+0x48`, seconds, 0 as made);
  - parameter 4 until `T` less parameter 8 (`+0x50`, 0 as made);
  - from there linearly to parameter 7 (`+0x40`, 0 as made) at `T`, and parameter 7 after `T`.
  The tests come in that order, so where parameter 6 is longer than `T` the rise is still going on at `T` and after it.
- **A time step** (`0x10007420`, once a frame via `GrannyAdvanceTime`): each enabled control in list order whose end lies after the step's start (`0x100013A0`) samples its clip at the step's end, wrapped by its loops and held at the last pose for loops 1.0 (docs/re/effects.md, "Granny's parameters").
  It lays each bone it has a track for over that bone's pose so far: at weight 1.0 it replaces it, else it interpolates position linearly and rotation spherically toward its own by its weight (`0x1001B270`, `0x10020AF0`; the root's track goes another way, `0x1001B390` and `0x1001BA50`, not read).
  Then a released control (its `+0x10` set) whose end lies at or before the step's end is taken out of the list and freed (`0x10007477`–`0x100074E0`).
  So a later control lies over the earlier ones by its weight, and a weight of 1.0 hides every control before it.
- **The clip player's blend** (`0x593320`): it sets the clip in play's parameters 5, 6 and 7 to 1.0, the blend's length and 0 (leaving its weight at parameter 4, 1.0, once it has played longer than the blend), and the new clip's (`+0x235`) to 0, the blend's length and 1.0.
  The new clip thus rises from 0 to 1.0 over the blend and holds 1.0 past its end (a clip played once holds its last pose), fading over the clip in play; at blend end the animation step removes the old control (`0x4047D0` with 1, `GrannyRemoveControlledAnimation`) and sets the new one's parameter 4 to 1.0.
  **Seen**: incoming blended controls held start weight 0, end weight 1.0 and rise 0.15 to 0.2 s, and outgoing controls start weight 1.0 and end weight 0 (docs/re/evidence/motions.md, "Granny control blend weights in 0x593320").
- **A clip over it** (`0x593770`: creature, slot, rate, weight `w`): it asks the getter for the slot's clip ("Where the model lacks the slot" above), adds it as a control (`0x4040D0`, tag 4 where `0x593320`'s is 3), and sets loops to 1.0, parameters 5 and 7 to `w` and 6 to 10.0, leaving 4 at 1.0 and 8 at 0.
  It sets speed via `0x413610` to `GameSpeed` times rate and `+0x2C9`, releases the control at once (`0x4047D0` with 0, `GrannyReleaseControlledAnimation`) keeping no handle, and clears `+0xB0` bit 1; with no clip it sets that bit and returns.
  - So the clip plays once from its start, its weight `w + (1 − w)·e/10` for the `e` seconds since its start, laid over the creature's clip in play and over any blend begun before it, at each frame's step until the one that passes its end, where it lies at its last pose, and is freed at the next.
  - It touches none of the creature's fields of its clips: the clip in play `+0x48` and its slot `+0x64`, the blend `+0x22D`, `+0x235` and `+0x241`, the queued clip `+0x214`; so the action's clip, its times and the fractions that time its strikes and shots run on under it.
  - A clip that `0x593320` starts while it plays is added after it and rises over it from 0 to 1.0 over its blend, hiding it from the blend's end.
  - Its callers play the struck creature's hit clip, the slot 175 at the rate 3.0 and the weight 0.25, or 0.1 for a creature of the heroes' class struck by a blow (docs/re/fight.md, "The struck creature's hit clip").
  - **Seen**: the layered hit-clip control held speed 3.75 and weights 0.1 and 0.25, sat last in Granny's list, and was applied until passing its end (0.496 s for the Seraphim, 0.483 s for a goblin warrior) (docs/re/evidence/motions.md, "Layered hit-clip control in 0x593770").

## The class of what a creature holds

`0x546F80` gives the class from the creature's two hands, the left (`+0x1D4`) and the right (`+0x1D8`), each counted when it holds a `cWeapon3D`:

- with a weapon in each hand and the left one not a shield (category 13), class 8, two weapons, unless neither has a kind, then 0;
- otherwise the kind (`Weapon.pak +0x1E`) of the right hand's weapon, else of the left's, else 0 for bare hands; a weapon without a `Weapon.pak` record has kind 0;
- a kind of 14 counts as 12 (unless its caller asks otherwise; `0x5467A0` does not).

The slot function `0x5467A0` takes class 0 for a creature whose flag `+0x14` has bit `0x2000`, whatever `0x546F80` gives (`0x5467C9`–`0x5467D1`), so that the Vampiress's night form asks the slots of bare hands.
`0x546F80` itself does not test the bit, so that its other callers, the weapon skills and their item-above-level rule among them, take her night form's class from her hands (**seen**: the class 1 with her sword, docs/re/fight.md, "The weapon skills").
A soldier with a sword and a kite shield is of class 1, one with a crossbow 12, a thief with a dagger 5, a dark elf with two blades 8.

## The Dwarf's guns in his hands

- With a musket, the class 12, the Dwarf plays his model's crossbow clips: `DWAR_IDLE_ARMBRUST` (13), `DWAR_FIDLE_ARMBRUST` (26, the stance), `DWAR_WALK_ARMBRUST` (39), `DWAR_RUN_ARMBRUST` (52) and `DWAR_ATTACK_ARMBRUST_A` (139, the shot).
- With a pistol, the class 13, he plays his `*_PISTOLE` clips: the idle 235, the stance 236, the walk 237, the run 238 and the shot `DWAR_ATTACK_PISTOLE_A` (241 and 242).
- His arts with a gun play their own slots (docs/re/arts.md, "The Dwarf's"): `DWAR_SPECIAL_MULTI_PISTOLE` (248) for `Rundum` and `Attacke` with either gun, `DWAR_SPECIAL_HHIT_PISTOLE` (247) for `Hardhit` with a pistol, `DWAR_ATTACK_SPECIAL05` (148) for `Hardhit` with a musket.
  **Seen**: the slots 52, 26, 248 and 148 with the musket 1853, and 236, 241 and 247 with the pistol 1855 (docs/re/evidence/motions.md, "The Dwarf's musket and pistol beside a shield").
- A gun hangs by its `Bone_weapon_01` from his own `Bone_weapon_01`, a child of his `Bip01 R Hand`, and a shield by his `Shildbone`, a child of his `Bip01 L Forearm` (docs/re/equipment.md, "The bones"; **confirmed** on `DWARF.GRN`).
- In the frame of his `Bone_weapon_01` a gun runs along +x from its butt to its muzzle: the muskets `muskette_1` to `muskette_3` from −11 to −15 to 43 to 55, the pistols `Pistol_multi`, `Pistol_nice` and `Pistol_simple` from −1 to −3 to 20 to 30, in the models' units (**confirmed** on the gun models).
- Where his clips put his left hand and his `Shildbone` in that frame, the medians over each clip (**confirmed** on the clips' keys, interpolated linearly):

  | Clips | The left hand | The hands' bones apart | The `Shildbone` |
  |---|---|---|---|
  | `FIDLE_ARMBRUST` 26, `ATTACK_ARMBRUST_A` 139, `ATTACK_SPECIAL05` 148 | (17.6, 0.3, −5.5): at the barrel, a third of the way to the muzzle | 19.9 to 20.2 through each clip | (15.8, −2.1, −12.2): by the left hand, some 11 off the barrel's axis |
  | `RUN_ARMBRUST` 52 | (28.5, 4.4, −6.2): at the barrel, past its middle | 29.3 to 29.6 | (31.3, 9.9, −10.1) |
  | `IDLE_ARMBRUST` 13, `WALK_ARMBRUST` 39 | some 32 off the gun: free | 32.4 to 34.8 | – |
  | `FIDLE_PISTOLE` 236, `ATTACK_PISTOLE_A` 241, `SPECIAL_HHIT_PISTOLE` 247 | (−1.7, −0.1, −4.3): at the butt, behind the right hand | 5.8 to 5.9, in the `Hardhit` 5.8 to 8.5 | (−5.2 to −5.6, 0, −10.5 to −10.9): behind the butt, off the barrel |
  | `IDLE_PISTOLE` 235, `WALK_PISTOLE` 237, `RUN_PISTOLE` 238 | free | the medians 31.3 to 42.5 | – |
  | `SPECIAL_MULTI_PISTOLE` 248 | free for the most of the clip | 5.7 to 48.6, the median 31.7 | – |

- So with a musket in the stance, the run, the shot and the musket's `Hardhit` his left hand holds the barrel and a shield on his left forearm lies across it; with a pistol both hands hold its butt and a shield lies behind the gun.
  **Seen** with the round shield 1204 (docs/re/evidence/motions.md, "The Dwarf's musket and pistol beside a shield"):
  - in the musket's stance and shot the barrel passed behind the shield, the muzzle out past its one edge and the stock past the other to his shoulder;
  - in the musket's `Hardhit` he fired upward with both hands, the shield behind the barrel at his left hand;
  - at rest the musket hung barrel down in his right hand, his left hand free, and in the `Rundum` he swung it in his right hand alone, the shield held out to his side;
  - with the pistol, in the stance, the shot and the `Hardhit`, both hands met at its grip and it pointed past the shield's edge.

## The Dwarf's two-handed weapons of kind 2

Status: **confirmed** on `Models.tmp`, `MOTIONS.PAK`, `Weapon.pak`, `items.pak` and `DWARF.GRN`, and **seen** where marked.

- `MOTIONS.PAK` holds 50 `DWAR*` motions in all, and none for weapon class 2 (`2H`): `DWARF.GRN` fills 70 slots covering classes 0 (`BH`), 1 (`1H`), 3 (`2H_AXT`), 12 (`ARMBRUST`) and 13 (`PISTOLE`) alone.
- For class 2, `DWARF.GRN` fills only the standing slot 3 (`DWAR_IDLE_2H_AXT`) and the fight-stance slot 16 (`DWAR_FIDLE_2H_AXT`), both shared with class 3 (`2H_AXT`, slots 4 and 17).
- Every other class-2 slot of `DWARF.GRN` is empty: walking (29), running (42), defending (55), all five attacks (89 to 93) and the class-2 art slots (`Hardhit` 203, `Attacke` 212 and `Rundum` 221).
  - Walking falls back through `0x5467A0` to slot 27 (`DWAR_WALK_1H`), running to slot 40 (`DWAR_RUN_BH`) and defending to slot 3 (`DWAR_IDLE_2H_AXT`) ("Where the model lacks the slot" above).
  - Plain attacks ask slot 89, so the clip getter `0x4118B0` supplies the one-handed stand-in slot 84 (`DWAR_ATTACK_1H_A`), timed by `INVALID_MOTION` record 0 (`0.401854` and `0.508987`), which gives two hits per swing ("The heroes' own cases" above).
  - His class-2 `Hardhit` (1079), `Attacke` (1080) and `Rundum` (1078) fall back from empty slots 203, 212 and 221 to the one-handed art slots 202, 211 and 220 (`0x4115D0`, `0x4117B0`; docs/re/arts.md, "The other classes' clips").
- A kind-2 weapon equips in the right hand (slot 13, `0x54ACC0`) and attaches by `Bone_weapon_01` to `DWARF.GRN`'s `Bone_weapon_01` under `Bip01 R Hand` (`0x555300`, `0x44C670`, mask `0x3F`; docs/re/equipment.md, "The bones").
  A kind-3 weapon (`2H_AXT`) equips in the left hand (slot 12) and attaches by `Bone_weapon_02` to `Bone_weapon_02` under `Bip01 L Hand`, and `DWAR_IDLE_2H_AXT` and `DWAR_FIDLE_2H_AXT` pose the Dwarf's hands 29.6 to 30.9 model units apart for a left-hand shaft.
  With a kind-2 sword (`sword_2handed.GRN`) on `Bone_weapon_01` during slots 3 and 16, the blade points sideways and upward out of his right fist while his empty left hand hangs 22 to 23 model units from the pommel.
- Of the 85 category-5 kind-2 records in `Weapon.pak`, 43 carry all-class bits (`0x00C0003F`) and are admitted on the Dwarf by `0x5BF810` (41 two-handed swords across five models and 2 flails, `1770` and `2071`; docs/re/inventory.md, "Who may use an item (`0x54ABE0`, `0x5BF810`)").
  None of the 85 is Dwarf-exclusive or belongs to any Dwarf class set (sets 50 to 53); one (`7688`) belongs to the all-class set 60.
- **Seen** with two-handed sword 1726 beside kind-3 hammer 1848 and executioner's axe 1738 (docs/re/evidence/motions.md, "The Dwarf's two-handed sword 1726 beside kind-3 weapons"):
  - 1726 attached on `Bone_weapon_01` in slot 13 and played slots 3 (idle), 16 (stance), 40 (run) and 27 (walk), holding the blade sideways out of his right fist with his left hand empty in slots 3 and 16;
  - plain attacks with 1726 asked slot 89 at rate 0.65, swung one-handed with stand-in slot 84 and delivered two hits per swing, and his melee arts played slots 202, 211, 220, 144 and 201;
  - 1848 and 1738 attached on `Bone_weapon_02` in slot 12 and played slots 4 (idle), 17 (stance), 43 (run) and 94 (attack, rate 1.4, one hit per swing, swung with both hands).

## The arts' slots

A combat art's executor plays its own slot of the model for the art and the class of what the creature holds, not through `0x5467A0`'s table: the Gladiator's 201 to 222, the Seraphim's 153 and 211 to 216 (docs/re/arts.md, "The arts' clips").
The other classes' executors take the same slots for their own `Rundum`, `Hardhit` and `Attacke` (219 to 225, 201 to 207, 210 to 216), 248, 247 and 148 for the Dwarf's guns, 194 on horseback, 144 to 154 for the kicks and the Vampiress's arts, and the action 4's clip where a class has no slot of its own (docs/re/arts.md, "The other classes' clips").

## The other cases

Before the table, `0x5467A0` decides some creatures' slots itself:

- creature 71, the small spider, always returns slot 27 (`SMSP_WALK_BH`) from `0x5467A0` (`0x5467D3`–`0x5467E3`) without changing `+0x1F8` (gait), so `0x4F75F0` moves it at its `Creature.pak` walk speed 30 (`+0x1F8` 1) or run speed 200 (`+0x1F8` 2).
  `0x4EA1F0` strikes once at 0.5 of `SMSP_WALK_BH` (whose `+0xA0` and `+0xA4` are 0, not its unused slot 79 `SMSP_ATTACK_BH_A` of 0.750564), and `0x4E4F26` rejects 27 (`<= 27`), so it never parries.
  Paths that do not call `0x5467A0` keep their own slots: dying (`0x53EF90`–`0x53F37C`) plays its model's filled slot 173 (`SMSP_DYING_A`), talk (`0x4FC490`) asks its absent slot 177 (playing nothing), and fidgets (`0x54EA30`) test absent slots 180 to 192 before falling back to `0x5467A0(4)` (27) (**confirmed**).
- a creature whose flag `+0x14` has bit 2 and whose owner (`+0x1EC`) is a creature that `0x4266F0` accepts (a rider on its horse, docs/re/horses.md) plays 169 where its model has it, else 166, the `*_HORSE_IDLE` and `*_HORSE_RIDE` clips, and 193 to 196 or 234 attacking, by its class;
- a flyer aloft (`+0x1F4` bit `0x200000`, docs/re/ai.md, "The flyers") other than creatures 190, 335 and 336 plays 179, `MOTION_FLY_LOOP`; a rider plays 169, else 166 (docs/re/horses.md);
- a standing creature whose flag `+0x200` has bit 6 clear takes the fight stance instead where its model has the stance's slot and the first value of a sorted list at `0xAD3CE4` is below 550 ("The fight stance" below);
- with that bit set, the player's hero's ("The fight stance" below), it takes the stance where its flag `+0x200` has bit `0x8000` or it is creature 2 holding class 2, and creatures 5, 6 and 9 have cases of their own ("The heroes' own cases" below), all of them before the flyer's 179;
- an attack has cases of its own: the hero's, one of its class's slots that its model fills, the first four times in five ("The heroes' own cases" below), and an NPC's fixed slots for some creatures, the table's otherwise (`0x546BCE`–`0x546C47`).
  Those fixed NPC attack slots are 84 (`0x956F84`) for barbarian 315 and warriors 689 and 690 holding class 4 or bare hands, 80 for dragons 52, 74, 88 and 100 to 103, and 79 for fire ghoul 73, whether their models have the slot or not.
  **Seen**: bare-handed barbarian 315 and warrior 689 struck with slot 84, dragon 52 with 80, and fire ghoul 73 with 79, each at rate 1.4 (docs/re/evidence/motions.md, "Fixed NPC attack slots for barbarian, warrior, dragon and fire ghoul").

## The heroes' own cases

`0x5467A0` (`0x546971`–`0x546BCE`, **confirmed** on the code and `ModelDesc +0x70`, and **seen** where marked).
For a creature of `+0x200` bit `0x40`, the player's hero ("The fight stance" below), `0x5467A0` decides these after the small spider's and the rider's cases, the stances and the Daemon's form before the flyer's 179 and the attack after it, before the table:

- Standing (the action 0), it takes the stance's action where its `+0x200` has bit `0x8000` or it is of the type 2, the Gladiator, holding the class 2: the Gladiator with a two-handed weapon of that class stands in his stance (the slot 16, `GLAD_FIDLE_2H`) whatever lies near, not in his idle (the slot 3, `GLAD_IDLE_1H`).
- The type 5, the Wood Elf, holding a crossbow (the class 12) takes her standing for her stance; her model fills 13 (`ELFF_IDLE_1H`) and not 26, so that she stands in 13 in a fight or not, as the stance's own fallback to the standing slot of the class would have her: the case changes nothing for her model.
- The type 6, the Vampiress by day, standing out of a fight with a weapon of the class 1 or 2, takes the slot 1 (the table's first entry, `0x956E40`), `VMPD_IDLE_BH`, not her model's 2 or 3 (`VMPD_IDLE_1H`, `VMPD_IDLE_2H`); in her stance with bare hands, the slot 15 (`0x956F34`), `VMPD_FIDLE_1H`, not 14 (`VMPD_FIDLE_BH`).
  By night she is of the type 7 and of the class 0 whatever she holds (`+0x14` bit `0x2000`, "The class of what a creature holds" above), so neither case is hers.
- The type 9, the Daemon, while an effect 50 lies in her list: "The Daemon's form" below.
- An attack (the action 4), of a hero of any type: it counts the slots that its model fills one after another from its class's first (the attack's row of the table, `0x956F80`: 79 + 5 × the class), at most five.
  With more than one counted, a roll `rand()/32767` of at most 0.2 takes the first plus `1 + ⌊r·(n − 1)⌋`, `r` a second such roll and `n` the count: one of the others at even odds, or for `r` of 1, one roll in 32,768, the slot after the last, which the model lacks; any other roll takes the first, so that the first plays four times in five.
  With none counted it gives the first all the same, which the model lacks, so that the getter's stand-in plays ("Where the model lacks the slot" above): the hero falls back to no class 0's clips.
  The slot asked being the lacking one, the strike is timed by the record 0's fractions, 0.401854 and 0.508987, and not by its clip's own, and the hero, of the heroes' class, takes the second hit that they mark (docs/re/fight.md, "The second hit is the heroes' class's alone").
  The first attack slots that the heroes' models lack (`ModelDesc +0x70`; the table's 79 + 5 × class, 241 for class 13, class 14 taking 12's; none lacks a class's first slot while filling a later one of the same class):
  - Dwarf (`DWARF`): lacks 89, 99, 104, 109, 114, 119, 124, 129 and 134 (his attacks are 79, 80, 84, 85, 94, 95, 139, 241 and 242);
  - Mage (`MAGICIAN`): lacks 94, 119, 124, 129, 134 and 241;
  - Daemon (`DAEMONIA`): lacks 109, 114, 134 and 241;
  - Vampiress by day (`VLADY_D`): lacks 94, 124, 129, 134 and 241;
  - Dark Elf (`DARKELVE`): lacks 94, 134 and 241;
  - Wood Elf (`ELVE_SORCERESS`): lacks 119, 124, 129 and 241;
  - Seraphim and Gladiator: lack 241 alone.
- Defending (the action 5) has no case of the heroes': the table's, with its fallback.
- **Seen**: the Gladiator with class 2 stood in slot 16, the Vampiress by day stood in 1 with class 1 or 2 and took stance 15 bare-handed, and 44 of 60 hero strikes (Daemon and Gladiator) played the class's first attack slot (docs/re/evidence/motions.md, "Hero-specific stances and 4-in-5 attack slot selection").
- **Seen**: the Dwarf holding class 2 (rate 0.65) or class 5 (rate 1.0) asked lacking slots 89 and 104, received stand-in slot 84 (`DWAR_ATTACK_1H_A`), and dealt two hits at record 0's fractions 0.401854 and 0.508987 (docs/re/evidence/motions.md, "Dwarf stand-in attack strikes with two-handed weapon and dagger").

### The Daemon's form

- Under an effect 50 in her list (the creature's `+0x4C2` to `+0x4C6`, its stats' list at `+0x11A`, docs/re/arts.md, "The effects"), its first entry of the id 50 whatever its key or its seconds, `0x5467A0` gives the hero of the type 9, after the stance's switch above and without testing her model's slots (`0x5469F2`–`0x546A69`):
  - standing and in her stance (the actions 0 and 3): 145 (`DAEM_ATTACK_SPECIAL02`), or 146 (`DAEM_ATTACK_SPECIAL03`) holding the class 2;
  - walking and running (1 and 2): 148 (`DAEM_ATTACK_SPECIAL05`), or 149 (`DAEM_ATTACK_SPECIAL06`) holding the class 2, her gait (`+0x1F8`) left as it is, so that she moves at her walk's or her run's speed on the same clip;
  - an attack (4): 147 (`DAEM_ATTACK_SPECIAL04`) whatever she holds, so every plain strike (docs/re/fight.md, "Melee: the AI's state 4"), and every shot of a bow or a crossbow, which asks the action 4 too (docs/re/fight.md, "The archers");
  - defending (5): the table's, as without it, so that she does not parry (docs/re/fight.md, "The hero's defence").
  Of the two-handed classes the class 2 alone takes 146 and 149, not 3 or 10, whose idles her model shares with it (`DAEM_IDLE_2H` in the slots 3, 4 and 11).
- **Seen**: the Daemon in 1094's form played 145/146 standing, 148/149 walking (blend 0.125, pace 1.45), 147 striking (8 of 8), and returned to her idle or stance at blend 0.15 when the form ended (docs/re/evidence/motions.md, "Daemon in 1094's form: standing, walking, striking and ending").
- The effect 50 holds from 1094's first run, which gives it before its clip 150 and queues her standing slot after that clip, so that 145 follows 150 (and comes in earlier by the second run's own play of her standing slot), until its taker, a form of 1097 to 1100, a town's cell or 1091's landing ends it (docs/re/arts.md, "The Daemon's"; "The effects", 50); no other code gives one.
  The bit `0x40` of `+0x200` is the player's hero's, set by the constructor, and no part of the form.
- Mounted, the rider's case comes first: she plays the rider's 169, else 166 (docs/re/horses.md).
  Nothing that reads the effect 50 or tests the key 1094 lies on the way to the saddle (**hypothesis**: she may mount in her form; not seen).
  The effect's readers (docs/re/arts.md, "The effects", 50) and the four tests of the key (`0x582B00` with `0x446` pushed, at `0x4EBD62`, `0x51DAE0`, `0x53E836` and `0x59934E`) cover only the cell's test, the order's test, the death and 1091's flight.
- Her arts play their own slots (docs/re/arts.md, "The Daemon's"): 1091's charge her running slot, so 148 or 149; a form 160, its act ending her 1094's form; by the right button in the form 1094 makes 1091 and 1092 makes 1097 (docs/re/arts.md, "The right button").
  The struck's clip 175, laid over the clip in play (docs/re/fight.md, "The struck creature's hit clip"), is no slot of her model, so nothing plays; her dying clips, the slots 173 and 174, are the death's own (docs/re/fight.md), which her form does not change (**hypothesis**: the death's play not read for her).
- Its start and its end: the standing action asks for its slot at every update and changes the clip as the slot changes ("The fight stance" below); a move's start takes 148 or 149 through `0x593320` at blend 0.125, at its beginning.
  At each leg of its way (`0x4F695B`–`0x4F69A2`), the mover asks for its gait's slot and, where that is neither the slot in play (`+0x64`) nor the one blending in (`+0x241`), starts it at once with no blend, looped without end, at rate 1.0 times the time factor (virtual `+0x2C`, `0x5930B0`), at its beginning ("Where a clip starts in its loop" above).
  So as the effect goes, standing she blends to her ordinary idle or stance over 0.15 s, and walking she takes her ordinary walk at her next leg.
- The rates are the actions': the standing's 1.0, the walk's and the run's the mover's pace (`0x585070` times `+0x2C9` over 100, "Where the model lacks the slot" above), and the strike's the attack's (the attack speed over 100 times the chain, docs/re/fight.md, "Melee: the AI's state 4").
  Slot 147 (`DAEM_ATTACK_SPECIAL04`, `MOTIONS.PAK` `+0xA0` 0.269032 and `+0xA4` 0) hits once at 0.269032 with a single weapon, a two-handed weapon or bare hands (**confirmed**).
  When she holds two weapons (class 8 from `0x546F80`), it hits twice at factor 0.5 each (first at 0.269032, second at the next tick), since `0x4EA1F0` (`0x4EA30E`–`0x4EA32E`) and `0x4EA3F0` test `0x546F80` without checking effect 50 (**confirmed**; docs/re/fight.md, "Melee: the AI's state 4").
- **The lift** (`DAEMONIA.GRN`, nine samples of each clip; **confirmed** on the data): the form's clips raise her whole skeleton by its top bone `Bip01`, the node over `Bip01 Pelvis` that the skin does not list among its joints and that every clip moves; its height in model units, with her feet's bones' and her head's:
  - standing (`DAEM_IDLE_BH`): 41.5, the feet about 8.5, the head 66;
  - 145 (1.9 s): 63.5 to 70.9, the feet 33 to 49, the head 87 to 95;
  - 146 (1.9 s): 63 to 74, the feet 29 to 49;
  - 147 (2.18 s): 58 to 82, lunging some 37 forward and back;
  - 148 (3.82 s, two beats): 53.8 to 61.1, the feet 21 to 47;
  - 149: 148's raised by 5.5;
  - 150 (1.58 s): from the standing's 40.3 down to 31 by 0.2 s, up to 70 by 0.8 s, and 57.5 at its end, the first pose of 148.
  So in her form she hovers some 12 to 30 units over her standing height, her feet 13 to 40 off the ground, rising and falling within each loop.
  No placement raises her: her draw places her model at her place's height (`0x44D520(1, 0)` at `0x44B2FB`), the flyers' raise is the flyer bit's (docs/re/ai.md, "The flyers"), which the effect does not set, and none of the effect's readers raises her.
- **Her wings' strokes** (`DAEMONIA.GRN`, sampled every 0.02 s; **confirmed** on the data): each wing hangs from `Bip01 Spine2` by its root bone (`Bone01`, `Bone08`) with three spars under it (`Bone02`, `Bone04`, `Bone06`; `Bone09`, `Bone11`, `Bone13`), and the two beat together.
  The tip of each longest spar (`Bone04`, `Bone11`: the farthest skinned point bound to it alone) rises and falls between about the height of `Bip01 Spine2` and some 30 units over it:
  - 148 and 149, whose wings move alike: 12 strokes a loop, the tips at the top at `k/12` of the loop and at the bottom at `k/12 + 1/24`, so a stroke of 0.32 s at the rate 1.0, its fall 0.16 s;
  - 145 and 146: 4 strokes in their 1.9 s, at the bottom at about 0.12, 0.37, 0.62 and 0.88 of the loop;
  - 147: uneven strokes about its strike, five tops in its 2.18 s;
  - her body rises and falls twice a loop of 148 (`Bip01`, above), at its top at about 0.12 and 0.62 of the loop and at its bottom at 0.37 and 0.87.
  The four wing beats that her steps play per loop of 148 (docs/re/sound.md, "The other creatures' footsteps") come one each three strokes, at no fixed point of a stroke (0.089 just after a top, 0.367 near a bottom, 0.645 within a rise and 0.923 at a top).
  They follow her body's bob instead: the feet's moments 0.089 and 0.367 near the first rise's top and first fall's bottom, and the hands' 0.645 and 0.923 near the second's.
- **Her shadow** lies on the plane of her place's height (`+0xF0`), each point of her deformed meshes moved by half its height along `x` and against `y` (docs/re/drawing.md, "The models' shadows").
  In her form it lies off her feet, below and to the right of her on the screen (**estimate**: for feet 40 up at zoom 1, their shadow lies some 38 pixels right of the point under them and 17 up, the feet 69 pixels above that point).

## The fight stance

The list at `0xAD3CE4` is the hero's, not the standing creature's: the distances from the local player's hero to its nearest hostile creatures, and its first value the nearest's.

- `0x547070` fills it, called only by the creatures' update `0x5375C0` (at `0x53918C`), only for the creature whose id is the local player's, the hero.
  It runs in the periodic block (`+0x204`: 0.3 s for the players' heroes, 5 s for the others, set by constructor `0x52DE40`), at the first world tick taking the timer above it and keeping the remainder (docs/re/ai.md, "The world's tick").
- It takes the creatures (types of category 2 or 3, alive) of the hero's sector and its eight neighbours (`0x634340`) that are hostile to the hero (`0x548F30`, the hero first, or `+0x1F4` bit `0x40000`), whose list at `+0x588` is empty and whose distance is below a range.
  That range is 1,500 in a network game and `(S + 45) · 25` in the single player's.
  It keeps at most 55, nearest first, each stored at `0xAD3CE4 + 8·i` as a 32-bit unsigned integer, `0x4B2710(dx² + dy²)` rounded to the nearest integer in world units (32,000 where `|dx|` or `|dy|` exceeds 32,000; `0x54721B`–`0x547268`, `0x547458`, `0x547484`, **confirmed**; 550 is about 10 cells).
  The range is `(S + 45)·1500/60` (the floats 45, 1,500 and 1/60 at `0x890EA8`, `0x890D64`, `0x891020`; `0x53916A`–`0x539189`), `S` the float at `+8` of the timer `0x6413E0` (its object `0xCD7A4C`).
  `S` is the smoothed rate of the drawn frames: `0x641520`, called once a frame by the render loop (`0x60E72C` in `cEngine_renderThreadRun`, `0x60E439` on the loading screen), sets `S` to `0.75·S + 0.25·f/Δ`, `f` the performance counter's frequency and `Δ` its counts since the last call, and to 1 where that falls below 1.
  The render loop holds its frames to 60 a second (`0x60A9F0(…, 60)` at `0x60EA69`, a spin on `Sleep(0)` until 1/60 s has passed since the last frame), unless the console's bit `0x4000` of `0x182EE3C` is set (`0x60EA47`).
  So the look reaches at most about 2,625 (`S` 60), and less on a machine that draws fewer frames: 1,875 at 30 a second.
  **Seen**: some 2,500 to 2,575 at the 55 to 58 frames a second at which the original ran under its driver (docs/re/ai.md, "The lines over the creatures").
  **Seen** with the look traced: its range at 415 calls had the median 2,625, 2,546 to 2,627 at nine of ten, and 2,375 to 2,851 at its extremes, the smoothed rate jittering about the limiter's 60 (docs/re/evidence/ai.md, "The mark 1's first test with a goblin nearer the hero").
- It keeps the count apart (`0xAD3BC8`, 0 while the hero is dead), which the AI and the scripts' getters read first.
  It writes the values only when it finds a hostile, and nothing else in play writes or clears them, save a hero load (`0x54B3D0` at `0x54BB5F`; docs/re/saves.md, "A creature's record"), so the first value is 0 when the process starts and keeps the last distance found when none is near.
- `0x5467A0` compares that first value with 550 without the count (at `0x546A7E`).
- Bit 6 of `+0x200` is set by the constructor alone (with `0x80000`) for a creature of the heroes' class (`0x426650`, the class record's `+4` is 1) of id 1, or of id 16 or below in a network game: in the single player's game, the hero only, the NPCs of the heroes' classes not.
- Bit `0x8000` of `+0x200` is the hero's, set and cleared by `0x547070`: set while the nearest hostile is within 350, or within 1,000 when the hero holds a weapon of the ranged kinds 7, 12, 13 or 14 (`0x427A40`, `0x427ED0`: bows, crossbows, pistols and muskets; docs/re/equipment.md, "The move into the right hand").
  With it set and the list not empty, `0x5375C0` posts the engine's event `(0x10, 2, 1)`, else `(0x10, 2, 0)`.
  The first sets the engine's mark of the stance (bit `0x80000000` of its `+0x54`) and starts the 5 s of its fight's marks again, the second does nothing (`0x613290`): it plays no music, and of the sound it only keeps a strike from taking the sound manager's calm anew (docs/re/sound.md, "The calm").
  The look clears the bit (`0x548062`) wherever it lists no hostile or the nearest lies beyond that range, and sets it at `0x547E6B`; the creatures' update tests it for the engine's event right after the look (`0x539250`).
  One other store sets `+0x200` bit `0x8000` alone (stores at `+0x200` and through `0x4EB860`, `+0x1F0`): the children's shoo (`0x4F2C8C`, docs/re/ai.md, "Children and jugglers"), whose bit lasts until the hero's next look.
  **Seen**: the bit was cleared 0.083 to 0.333 s after each of 14 shoos, never reaching the engine's event, and the stance's clip played only where a standing action ran between the two (7 of 14), Shift defence taking its place at once (docs/re/evidence/ai.md, "Children shooed by the standing Seraphim"; docs/re/fight.md, "The hero's defence").
- A standing creature's action (`+0x150` 0, `0x544890`) asks `0x5467A0` again on every update of its sub-states 0 and 1 (at `0x545311` and `0x546579`; not in its sub-states `0x65` to `0x67`), and changes its clip when the slot changes, at once where less than 0.15 s of a clip played once is left, else blending over 0.15 s (`0x593320`).

So every standing NPC whose model has the stance's slot for what it holds takes its fight stance while a hostile creature is within about 10 cells of the hero, wherever the NPC stands, and the hero takes its own within 350 (or 1,000 with a ranged weapon).
By the code, the NPCs also take it at the start of the process, before the hero has seen a hostile, and keep it after the hero kills the last hostile near it until another is found; not checked in the game.
**Seen**: a peaceful Amazon (316) and dark elf 693 switched between standing and fight stance (slots 14 and 15) as hostiles entered and left 550 of the hero, while guard 23 kept slot 1 because its model lacks slot 15 (docs/re/evidence/motions.md, "Peaceful NPCs entering and leaving fight stance by hero's hostile list").
**Seen**: a held hostile goblin two cells off kept the Vampiress's `+0x200` bit `0x8000` set and `0x5467A0` returning slot 15 throughout (docs/re/evidence/motions.md, "Vampiress by day in fight stance 15 beside a held goblin").
