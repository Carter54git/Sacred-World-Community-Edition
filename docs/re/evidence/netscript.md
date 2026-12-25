# The evidence of docs/re/netscript.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## A talking creature's states through its dialogue

**Seen** 2026-12-09 for #4866 under the driver of #448, two runs.
- The setup: the Underworld campaign's start with the shipped Dwarf (`hero06.pax`) on bronze, Vilya (224) 3 cells from him; a click on her body.
- The probes: the AI's state 10 `0x529C60`, and the standing action's sub-states `0x65` (`0x544B7B`) and `0x66` (`0x544DC3`), with the AI's state and sub-state, the action and its sub-state, the slot in play and `+0x200`.
- In the click's tick the state 10 ran once for the hero and once for Vilya, in its sub-state 0, and her dialogue's function ran in the same frame; a reading of the driver's `creatures` right after found her in the state 10's sub-state 2 with the action 7 of the sub-state 1.
- From the next tick on, while the dialogue's window stood and the world's ticks went on, she was in the AI's state 0 with the action 0, its sub-state `0x65` and then `0x66`, playing her slot 177 at the rate 1.4 and starting it again every 1.6 s or so, her `+0x200` `0x90` at the first tick and `0x10` after; the state 10 did not run for her again.

The claims it bears: docs/re/netscript.md, "The talk's start".

## The Dwarf's captain given his dialogue before its entry

**Seen** 2026-12-16 for #5478 under the driver of #448, one run.
- The setup: a new game of the Dwarf in Ancaria on bronze, the tree's cache `bin/TYPE_NPC_ZWERG/DefPos.bin` in place as an earlier run of the original wrote it (`0x4D2`, 1,908 places, 1,020 dialogues' entries, 4,306 cells), its dialogue `dlg_HQDWARF_Romata03` at the place 956.
- The probes, set at the main menu: the loader's cache branch `0x46FE71` and its rebuild `0x46FC67`; the start's run `0x470ABA` with the table's bounds (`+0x755C`, `+0x7560` of the script manager in `ESI`); `SetNPCState`'s gift of a dialogue `0x461F0C` (the index in `ECX`, the creature in `EBP`, the table's bounds by `EBX`) and its taking away `0x461DFF`.
- The load took the cache (`0x46FE71` reached, `0x46FC67` not), and the table held 1,020 entries as the start began.
- The one gift of the start's flow gave creature 38 (the type 297 at 3349,2534) the index 956 while the table held 1,974 entries, the start's own copies 954 of them; nothing was taken away, and the game's log held no line of a dialogue not found.
- Right after the start, the hero 245 cells off at 3470,2779, the driver's `creatures 300` listed creature 38 with the dialogue 956, and quest 1's NPC (694, `res:17437`) with 954.
- With the hero brought to 3353,2536, creature 38 still held 956; a click on him ran `Dialog:dlg_HQDWARF_Romata03` for him and opened his dialogue's window on the branch of its first `IF`, the variable bit 03 not set.
- `QIS_OnEnter1` run again afterwards gave him 956 once more, the table then holding 2,039 entries.

The claims it bears: docs/re/netscript.md, "The tree's load and its tables" and "`SetNPCState`".

## The underworld's statues of `PowerupUW1`

**Seen** 2026-12-21 for #5824 under the driver of #448, one run.
- The setup: the Underworld campaign's start with the shipped Dwarf (`hero06.pax`, the level 29) on bronze, `god on`; the driver's `cell` beside each statue, the hostile creatures there killed by `kill`, a click on the statue's figure, inside its event's box, and the window's OK pressed by `ui press UI_WND_TOOLTIP` on its link.
- The probes: the functions' run `0x46BF40` (its name), the power-up's branch of `Partikel` at `0x4A952B` (its two numbers) and the effects' adder `0x582D50` (the effect, the whole value, the value and the seconds); the game's own log, which names each function it runs and each text's key it builds.
- The statue of `PowerupUW1` at 537,1073, the game's first statue: `PowerupUW1` ran, then `Dialog:Powerup_Statue`, whose key was built as `STATUE_POWERUP_0` alone; no window showed (none in the driver's `ui` nor in the frame), nothing reached the branch or the adder, and the hero's damage multipliers stayed 1.15, 1, 1 and 1.
- The statue of `PowerupUW5` at 396,971: `Dialog:Powerup_StatueUW` with the key `STATUE_POWERUP_05` and its window's link `statueUW_ok`; the OK ran it, the branch took 5 and 60, and the adder the effect 33 of the whole value 5, the value 0 and 60 s, the multipliers unchanged.
- A surface statue of `Powerup2` at 1418,2287: `Dialog:Powerup_Statue` with `STATUE_POWERUP_02` and the link `statue_ok`; the OK gave the effect 33 of the whole value 2 for 60 s, the magic's multiplier 1.5, which was 1 again some 60 s later.
- The statue of `PowerupUW1` at 537,1073 again: `Dialog:Powerup_Statue` with `STATUE_POWERUP_02`, its window the surface statue's of the magic's power-up with the link `statue_ok`; the OK gave the effect 33 of the whole value 2 for 60 s, the magic's multiplier 1.5.
- Then, `statue_powerupUW` at 1 from that statue, the driver's `script Dialog:Powerup_StatueUW` built the key `STATUE_POWERUP_01` and opened no window, a dialogue's function run without its `Popup`; `script statueUW_ok` gave the effect 33 of the whole value 1 for 60 s, the fire's multiplier 1.5.

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Radius draw of posSoldatenDMG soldiers

So the start's soldiers of `posSoldatenDMG` (1321, 2254, radius 6) stand each on a cell of its own about it, on other cells at each new game (**seen** in the original 2026-11-10: seven soldiers at 1324,2249, 1323,2251, 1320,2253 and four more, then at 1320,2251, 1318,2252, 1320,2256 and seven more at the next game).

The claims it bears: docs/re/netscript.md, "Operand reader `FUN_00472BC0`".

## Base trigger fires on walk and not on teleport

Seen in the original 2026-10-26 with #448's driver: a walk of the Seraphim's over 3086, 3085 and 3084 of the row 2549 looked each cell up (`0x6230C0`), and on 3084,2549 `OMO-1tpreinR16_MH_1` ran and teleported her to (3619, 5076); the driver's `cell` onto 3047,2892 and 3084,2549, triggers' cells, looked nothing up, so a teleport runs no trigger.

The claims it bears: docs/re/netscript.md, "Base triggers".

## Teleport heading on OMO-1tpreinR07_MH_1

**Seen** 2026-11-07: `OMO-1tpreinR07_MH_1` (heading 135) lands the Seraphim on the stairs of 4140,5975 facing down and to the left.

The claims it bears: docs/re/netscript.md, "Base triggers".

## SetCV on the Mage's test troll

**Seen** 2026-11-26 at the Mage's test, the troll made at the level 2 (the level of `CreateNPC`'s roll, "`CreateNPC`'s level" of docs/re/spawning.md, the level 1 in another game): its health 190 of 190 before the first `SetCV` (`b3` 50, a probe at `0x48E0B0` and one at `0x48E127`), 219 of 219 before the second (`b0` 5), and then 126 of 126; `stats` gave the base attributes 5, 34, 24, 50, 0 and 50, the attributes 5, 37, 26, 55, 0 and 55, `A` 15.5, `D` 21.8, the physical damage 2.5 to 3 and the poison's 2, and the same after the release.
The type's own base (`Creature.pak`) is 33, 34, 24, 43, 0 and 50: the troll fights with the strength of 5 for its type's 33, and its health is `⌊S^g · 10/31⌋` of `S` 60 (5 + 50 and their tenths) rather than 83, times the level's factor.
The troll of #3867, of the level 1, had 108.

The claims it bears: docs/re/netscript.md, "`SetCV`".

## EquipNPC on captive Seraphim and stable horse

**Seen** 2026-11-16: the Daemon's quest 209's captive Seraphim (`res:17436`, type 132), whom the start makes and then equips with 4015, 4011, 4013, 4014 and 4012 (`SeraShoulder02`, `SeraArmor02`, `SeraBoots02`, `SeraGloves02`, `SeraBelt02`), wears that armour; a stable's horse, which the start equips with its bridle, stands bare, the bridle in its slot 1 that no draw reads (docs/re/horses.md, "The bridle").

The claims it bears: docs/re/netscript.md, "`EquipNPC`".

## Gewinn set counter and save persistence

**Seen** 2026-11-19 with the Seraphim, `script belohnung203` run 54 times with gold enough: the counts rose by one at each run, at the count 48 and the roll 47 the hero dropped the set's piece 3428 and the count began again, and after a save and its load the next reward counted 7 where the last had counted 6.

The claims it bears: docs/re/netscript.md, "The rewards: `AddExp`, `AddGold` and `Gewinn`".

## SetGroupState 0x51 removal on group 703

**Seen** 2026-11-19 (#2893) in the original: `queststats703` run by the Seraphim at (1842, 2952) took the five creatures of the group 703 away, each a pale green figure of sparks rising where it stood.

The claims it bears: docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`".

## SetGroupState 0x08 hostile sparks on Malorka's guards

**seen** 2026-11-19 (#2893): `malorka_ok` turned Malorka's five guards of the group 60000, made peaceful by `Dialog:malorka_werbung`, hostile, each in red sparks over its figure;

The claims it bears: docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`".

## DelNPC removes quest 209's bubble

**Seen** 2026-11-16: the Daemon's quest 209's bubble (`buble1`), an object of a name, goes as its guard dies.

The claims it bears: docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`".

## SetOnKill info lines for partial and final kills

**Seen** 2026-11-22 in the running original (#3443), the Seraphim's quests entered by their buttons' functions (15013 is a dynamic quest that the release never sets up, docs/re/netscript.md, "The dynamic quests", so the runs took 10253's five kills of the type 190 and 10252's one of 691):
two kills of 190s by the driver's `kill` showed two lines one under the other, centred in the screen's upper part, each fading in as a glowing streak and then orange: the type's name, a colon and the count done with no space between, the middle text and the count asked, 1 and then 2 of 5;
the single kill of 10252's count of 1 showed the line of the text 17631 alone, no count's line before it.

The claims it bears: docs/re/netscript.md, "`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`".

## Opening a chapel dialogue at the Seraphim's start

**Seen** the same day in the running original (the driver of #448, the Seraphim's start): a left click on the novice of the chapel, and on a sister indoors from 7 cells off, sent the hero running to stand about 2 cells from her, where a window opened at the screen's middle with her portrait at its left, her name in light yellow at its top, her text's paragraphs and her buttons in green at its bottom, one centred, two apart; a button closed it at once, and the novice's started quest 1 (a chapter's title shown, the novice walking off).

The claims it bears: docs/re/netscript.md, "Dialogues".

## Dialogue window measurements on chapel frames

**Seen** on the novice's and Sister Faladal's windows the same day (the driver's `ui` and frames): a line of 25 pixels, the name's first letters 6 below the window's top, the text from 117 past its left edge, the portrait's 96 × 128 at (8, 8), one button centred and two at 210 and 484 past the left edge for the labels' widths of 64 and 56, exactly as the rule shares them out.
**Seen** on the maintainer's frames at 3,840 × 2,160: the window ends 2 units lower below its buttons than its line of 25 and 4 put it, its labels 62 pixels above the frame's bottom bar.

The claims it bears: docs/re/netscript.md, "The window and its buttons".

## Colour tag persistence on the first window

**Seen** on the new game's first window: its title white and its paragraphs after the tag `0xFFFFFF80`; the texts reset a colour by a tag of white, which a line's colour would not need.

The claims it bears: docs/re/netscript.md, "The window and its buttons".

## World clicks, keys and saves while a dialogue is open

**Seen** 2026-11-18 with the driver of #448 (#2877), the Seraphim's new game.
- With the first window open, the hero's own talk of a `Popup`, a left click on the walkable cell 3230,2513 beside the window left the hero at 3236,2511; with the novice's dialogue's window open, two clicks on walkable cells beside it, a short one and a held one, left it where it stood, and the same click sent it there once the window was closed.
- At the click, `0x6172C0` calling `0x617030` was traced and the engine's state `+0x54` was `0x404` (without bit `0x4000`).
- Once the driver's `cell` put the hero elsewhere, ending its talk while leaving the first window shown, a click beside the window ran the hero there and a click inside the window, off its links, did nothing.
- With either window open, Esc opened the Esc menu and again closed it, P paused the game and again resumed it, and I opened the inventory with the cursor over the first window; the Esc menu's Continue, inside the first window's rectangle, closed the menu on click.
- With the first window open, F9 wrote no file into `save/` and Save Game stood red; with it closed, F9 wrote the quick save at once and Save Game stood golden.

The claims it bears: docs/re/netscript.md, "The talk's own end, and the world meanwhile".

## Overhead dialogue icon tints and pulse pixels

The start's novice's "?!" is yellow, its brightest pixels (255, 255, 19) as the pulse's grey falls and (255, 255, 223) as it rises, as is the "?!" of the creature 224 at the Underworld's start, (255, 255, 15) to (255, 255, 138); the townsperson's south of the chapel (the creature 709, dialogue 959) is dimmer than the ground about it as the pulse falls and white, (255, 255, 255), as it rises, as an image in the dark grey with the grey added.

The claims it bears: docs/re/netscript.md, "The icons over the creatures".

## GoodToBad RegionChange across sector reload in area 22

**Seen** in the original, after the driver's `script GoodToBad` at 37,32 (#1100) and a trip to 52,39 and back: the `Enter`s of area 22 made the soldiers 279, 286, 288 and 297 again of their own types, peaceful, the side 7 and the guards' mode `0x4000`, the turned ones destroyed as their sector left (#1103); only `RegionChange`'s change of the creatures that exist turns them, hostile with its record's `0x08`.
In the same investigation (#1102), a probe of the `0x6B` test at `0x482F28` read −1 for the soldiers of area 22's `Enter`s.

The claims it bears: docs/re/netscript.md, "`RegionChange`: the creatures of an area, and its later ones" and "In the Seraphim's tree".

## Pickup 0x41 function on quest 15001's plant

An object's `0x41` function runs as it is picked up (docs/re/netscript.md, "The log's quest items (10260)"): **seen** 2026-10-27 (#1256), the Seraphim's quest 15001's plant picked up, its `od_15001` gave its giver the dialogue `DLG_15001_ZIEL` (the giver's `+0x245` 181 to 183) and its "!".

The claims it bears: docs/re/netscript.md, "The log contradicting itself".

## Building banner states kept across save and load

**Seen** 2026-11-19 (#2888) in the original: `GoodToBad` turned the two flagpoles' banners by (2189, 3140) from green to dark, and a save made then and loaded in a new process showed them dark, so a save keeps the states.

The claims it bears: docs/re/netscript.md, "Order traps".

## Pickup 0x41 function on quest 10254's note

**Seen** in the original (2026-11-19): quest 10254's note (4098), which `QIS_OnSetUp10254` lays at (3255, 4867), taken by the Seraphim, ran `ot_Brief_10254`, and its giver, of the type 670 with its dialogue, came walking.

The claims it bears: docs/re/netscript.md, "The log's quest items (10260)".

## Quest 2203 barrel with 0x8E bypasses backpack

**Seen** 2026-11-19 (#2889): one of `Region22Init`'s six barrels (6081, `0x8E`) taken in the cave by (5446, 1438) left the backpack's grid empty.

The claims it bears: docs/re/netscript.md, "The log's quest items (10260)".

## Old potion converted to 5145 by BRUNNEN

**Seen** in the original (2026-10-31): `BRUNNEN` run by the driver made a potion that sat in the backpack as the round vial of 5145, beside two of 5145.

The claims it bears: docs/re/netscript.md, "The log's quest items (10260)".

## CreateObj item levels and quality rolls in sector 50,39

**Seen** in the original (bronze, the Seraphim at the start in the sector 50,39): `beweise209` made its 4304 by the maker at the level 1 for the hero of the level 1 and at the level 4 for the hero of the level 30, of the key 0 in 21 runs of 26, 10 in 4 and 6 in 1, and its 3072 of `0x9E` without the maker; twelve runs of `F_Gold` made their random items at the level 4.

The claims it bears: docs/re/netscript.md, "The items' levels".

## Chapter 2 water bottle box triggered in chapter 1

Seen in the original 2026-10-25 (#960), the Seraphim's new game in chapter 1: a walk into the box ran the function at once, the bottle lay on 2775,4295 with its sparkle's two timers running in turn every 2.5 s, and zombies came.

The claims it bears: docs/re/netscript.md, "Spawns and markers".

## Mage's test troll caged before crossing the trigger

**Seen** 2026-11-26 for #3867 under the driver of #448 (a Mage's new game, god mode, the test taken from Alcalata (271) at 3290,2509):
the cell 3288,2490 a door of the trigger 4226, closed and not walkable; the troll 1424 at 3289,2490, its flags `0x0` on the side 5, in the AI's state 0 and the action 0.1 at each of a dozen readings over some 20 s, the bubble 1426 in its cell, the troll standing inside the pink cylinder.

The claims it bears: docs/re/netscript.md, "The Mage's test in the stone circle (quests 1 and 10)".

## Mage's test troll released while bubble remains

**Seen** in the same run (2026-11-26, #3867): walked from 3290,2499 to 3290,2494 (where a teleport onto 3290,2495 did not fire the trigger), the troll at once with the flags `0x1`, the hero its target, the action 3.2, a cell out at 3289,2492; the cage's cells open (the trigger 4226's state 1); the mouth's closed (the trigger 4234's state 0); the bubble still in 3289,2490 and the troll fighting the hero beside it.

The claims it bears: docs/re/netscript.md, "The Mage's test in the stone circle (quests 1 and 10)".

## Mage's test bubble removed and mouth opened on death

**Seen** in the same run (2026-11-26, #3867): the troll killed by the driver, its cell held nothing and the mouth's cells were open (the trigger 4234's state 1).

The claims it bears: docs/re/netscript.md, "The Mage's test in the stone circle (quests 1 and 10)".

## SetNPCState 0x85 pentagram, skin and black smoke

**Seen** 2026-11-22 in the running original (#3443), in the Seraphim's game with quest 10252 entered (`btn_accept_10252_start`, then `OMO10252TriggerArea_10252` at 2078,889) and in the Vampiress's at 5110,596 (`change1_vampsq`):
the boss 691 stood with the flags word `0x2080200`, on the side 2; a red pentagram in its ring turned under it from about 0.4 s and was gone by 3 s; its whole body showed red lines over its skin, pulsing from frame to frame, where a 691 made by the driver at the same place showed its own pale skin;
the seven of `change1_vampsq` took the types 307 and 325, the word `0x2080201` and the side 2, each a pentagram under it;
killed, the boss lay 0.2 s, was hidden (its action's sub-mode 3) by 0.7 s in black smoke that rose and was gone by 2 s, as were the six of the group 3001 killed after it.

The claims it bears: docs/re/netscript.md, "`SetNPCState`".

## SetNPCState 0x84 bleeding and cure in quest 2203

**Seen** 2026-11-22 in the running original (#3443), the Seraphim at the level 10 (317 health) with quest 2203 set up by `Region22Init` (a quest's function runs only while its quest is set up, docs/re/netscript.md, "Quests"): `change2203` called `0x582D50` with (23, 1, 10, 600, 0), the hero's health fell by 9 or 10 about every 1.05 s between the regeneration's single points (317 to 224 in 13 s), with no object, light or number over her; `heilung2203` made no call of `0x582D50`, and the health only rose from then on.

The claims it bears: docs/re/netscript.md, "`SetNPCState`".

## SetNPCState 0x7F butterflies on quest 2101 creature

**Seen** 2026-11-22 in the running original (#3443): quest 2101 entered (`Region21Init`, `SelfTriggerQuest2101`) and `tot2101_1` run with 17476 (the type 291) standing alive at 3819,2039, white butterflies circled its head at 1, 10 and 18 s and were gone at 22 s.

The claims it bears: docs/re/netscript.md, "`SetNPCState`".

## SetNPCState 0x80 after SetHP 0 on Prince Valor

**Seen** 2026-11-22 in the running original (#3443), at `DETAILLEVEL` 2, which corrects what the records after a `SetHP` 0 do: a `SetHP` 0 leaves its creature alive until its next tick, so that the `0x80` of the same function finds it in the AI's state 0, not 9, and puts no stamp back.
`ShaddarGeht74` run beside Valor (727, at 2916,3290): right after it his health was 0 and his AI's state 0, by 0.5 s the dying state 9 and the action's lying sub-mode 2; with his start's `0x6B` 1 (`+0x2B7` bit 8, docs/re/fight.md, "The bodies' end") his body still lay 27 s on.
`ShaddarKommt74` run instead on a fresh load, whose `0x6B` 0 comes before it calls `ShaddarGeht74`: his body lay until about 20.5 s, was hidden by 20.8 s and destroyed by 25.8 s, the usual times of the detail 2.

The claims it bears: docs/re/netscript.md, "`SetNPCState`".

## Seraphim start captain dialogue index 958

**Confirmed** in the original (2026-10-23, the Seraphim's start under the driver of #448): the captain's dialogue is 958, the place from 1 of `auftrag22` among the start script's dialogues, which the table's doubled first entry gives.

The claims it bears: docs/re/netscript.md, "`SetNPCState`".

## Cinema bars slide in and out during hq15_close_gate

**Seen** 2026-11-09 (#1892) in the original (the carried Dwarf in the Underworld, the driver's `script hq15_close_gate`, frames 0.68 s apart): the taskbar and the portrait gone at once, the bars 5, 25, 45 and 64 pixels high, the hero not moved by a click on the world; at the timer's `SetPlayMode` about 9 s later the bars 56, 35, 15 and 0 pixels high, and the interface back in the frame after.
- Turned on and off within one frame it changed nothing on the screen.
- After `hq_starten`'s lone `SetPlayMode`, running `hq15_close_gate` showed the bars 59, 38, 17 and 0 pixels high at frames 0.7 s apart, the interface back while the hero was still held.
- Meanwhile I, L, M and Esc opened no window.

The claims it bears: docs/re/netscript.md, "The anim mode and the creatures' queues".

## Novice's queued walks and teleport out of the chapel

Seen: the novice ran from the chapel's floor 1 to its entrance cell 3237,2519 (0.3 s), stood, was put on the exit cell 3237,2520 on the ground at the next tick, and ran 4 cells down to the steps at 3237,2524 (0.85 s), at her type's run speed (276 for 170 × 1.25 × 1.3); her second walk, its layer the floor 1 she stood on as the record ran, never counted as arrived and was dropped 2.4 s later, as she stood on the steps.

The claims it bears: docs/re/netscript.md, "The anim mode and the creatures' queues".

## Shaddar's held slot 163 loop in GAMEFINALWIN81

**Seen** 2026-11-22 in the running original (#3443), Shaddar made by the Seraphim's `Help11` at the tower, hired by the driver (`sdk_HIRE`) so that he stood still at the hero's side by the final arena at 6300,1437, then `GAMEFINALWIN81` run: probes at `0x544D10` (every tick) and `0x544D44` (each leap) read `now`, `a` and `b` at `[esp + 0x3C]`, `[esp + 0x4C]` and `[esp + 0x1C]`:
the span `b − a` was 4.011 s; each leap set `a` to `now` less 2.006 s, the half of the span, and came where the share left had fallen to 0.33 or 0.34, about every 0.66 s (0.15 of the span and a tick); one leap came where the share was 0.94, after the next record's clip had started anew; the frames showed him holding one arm stretched out, a pose that did not end, until `GAMEFINALWIN81_2`'s `SetObjState` put him at 6303,1437.
A Shaddar who fights the hero leaves the clip at once: the same function run on him hostile and awake reached neither probe, his fight's action taking him off the standing action's sub-state; the driver's `kill` did not kill him in 30 strikes, so his death by the hero, the campaign's own way to the function, was not run.
The timers of `GAMEFINALWIN81` ran, and `GAMEEND_WIRKLICH81` ended the game about 8 s after the function: the driver's `day-speed 0` had not held, as every recomputation of the hero's stats and every new engine put the clock's rates back to 1.0 (docs/re/daynight.md, "The clock", read 2026-11-23 for #3492); the timers read the clock alone.

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Malorka dancers queued clips

**Seen**: `OMO-1malorka_dance`, run after `Dialog:malorka_werbung`, makes the five dancers go through their clips one after another.

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Demon carrying Vilya via PlayAnim slot 255

**Seen** 2026-11-28 for #3959 under the driver of #448 (the Underworld campaign's start with the shipped Dwarf, `hero06.pax`; Vilya's dialogue and its button run as a player runs them; probes of the clip's step `0x59E2CC`, the take-up `0x59E22E`, the attach `0x44C670` and the place's copy `0x5397C7`; frames between short pauses of the driver's `pause`; two runs):
- probes read the key 17790 for `res:17790` in slot 79's entry and 17791 for `res:17791` in slot 80's, `0x44C670` called with Vilya, `"Bip01 Pelvis"`, `"Bip01 R Hand"` and `0x3F`, and Vilya's initial flags `0x8000000`;
- the demon (the type 185) came to Vilya (224), played the 79 and, after the `Wait` of −70, took her up: the attach and her clip in the step's frame, Granny's log telling `freeControlForSequence() FAILED!` as her model was made anew;
- in the first frame after it his right arm was raised high and Vilya sat upright on his hand, her legs hanging; in the next she lay limp across his hand at his hip as he turned; once his arm hung down again she hung head down at his right side, her pelvis at his hand by his hip, her legs up along his forearm, her head by his knee;
- his 80 and his walk to the gate (`NPC_Goto` with `0x66`) followed, she hanging so from his hand all the way and swinging as his arm swung, her cell equal to his in each of eleven readings (her AI's state 0.1 and her action 0.1 throughout), until `hq_dlg_anzeigen` removed both before the gate, leaving neither.

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Quest 209 captive Seraphim ECS_TELEPORT sights

**Seen** 2026-11-16: the captive Seraphim of the Daemon's quest 209 leaves by her `Attack` of `ECS_TELEPORT` as the quest is handed in (`exit209`), the blue ring of the teleport's sights opening at her feet, rising into a column and closing (774 at her feet and 775 at its end, the end worked out as she casts, as the Mage's own, `0x522742`).

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Underworld ritual queued Partikel cast sights

**Seen** (the carried Dwarf in the Underworld, Vilya's `vilya_dankt_held` and its button): the mage's magenta glows at both hands as the ritual begins, then the sights of the other styles in turn as each barrier rises.

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Statue power-up requires PowerupN variable

**Seen** 2026-11-17: `statue_ok` does nothing until a `PowerupN` sets `statue_powerup`.

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Daemon's start NPC_Goto carries no cell and walks nobody

**The Daemon's start** (**seen** 2026-10-28, #1280, its first window pressed through the driver's `ui press`): the first window's OK runs `Tutorial_Trigger` and its Skip Tutorial `btn_Deamonstart`, which runs `TT_KEINEMEHR`, stops the hero for the cinema (`0x54E6D0(hero, 1, 0)`, traced) and walks nobody.
Its `NPC_Goto` names `HERO` and then `res:Anducar01` and carries no cell, so the handler takes Anducar with no target (target x read as −1, probed at `0x49E39D`) and queues nothing; `Daemonin_Tutorial`'s names Anducar and then `HERO`, again with no cell.
No queue's step ran (`0x59A840`), the hero stood on its cell 352,1722 and Anducar on his for the 14 s watched; the earlier hypothesis that the hero walks to Anducar is refuted.

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Hero's own queue stepping annehmen2003

`annehmen2003` (the accept button of `Dialog:ziel2003`, every hero's tree), the one span of the Sacred campaign that moves the hero, queues its `NPC_Goto` of `HERO` to 3986,1813 and a `Teleport` of no creature to 3432,5455.
Run by the driver's `script` on the Seraphim's start, the hero's queue stepped once a tick (38 steps in 4.2 s), its walk ordered it at a run and set its gait to running (`+0x1F8` 2, kept after), it ran from 3236,2511 to 3227,2517 out of its floor's way and stood, the walk was dropped after its orders without moving, and the teleport then put it on 3432,5455.

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Dead goblin reaches queue step check every tick

**Seen**: a goblin killed by the driver (the AI's state 9, the action 6, health 0) passed `0x5396A9` at every tick.

The claims it bears: docs/re/netscript.md, "A dead creature's queue".

## AddGold floating line on F_Gold

**Seen** in the running original (#1162): `script F_Gold` on bronze gave the Seraphim 1,000 gold and showed the amount and the word for gold in light yellow over her head.

The claims it bears: docs/re/netscript.md, "The rewards: `AddExp`, `AddGold` and `Gewinn`".

## Reward item, side-quest rune and floating lines

**Seen** 2026-10-28 (#1386, #1162) in the running original and on the maintainer's frame:
- six runs of `dq_belohnung` made one item each, by one call of the item maker `0x5D5080`, at the hero's level 1;
- quest 15001's exit made a rune after its `OnExit`;
- a reward's gold line and its experience line showed one under the other over the hero.

The claims it bears: docs/re/netscript.md, "The rewards: `AddExp`, `AddGold` and `Gewinn`".

## Dialogue close stops voice-over line

**Seen** 2026-10-27 (#1234): closing the novice's window at the Seraphim's start called `0x693FB0`, and closing her first window, which gives the quest, played another line by name in its place.

The claims it bears: docs/re/netscript.md, "The dialogue's run".

## Plain CreateObj items from beweise209 picked up

**Seen** in the original (#1296): `beweise209`'s two items lay at the hero's feet and one was clicked into the backpack, not placed again once taken.

The claims it bears: docs/re/netscript.md, "The log's quest items (10260)".

## SetNPCState 0x8C effect 31 trace on Fass_gesoffen2203

**Seen** 2026-11-19 (#2889): `Fass_gesoffen2203` run in the original traced `0x582D50` with `(31, 0, 0, 10, 500)`.

The claims it bears: docs/re/netscript.md, "`SetNPCState`".

## CreateObj tag 0x79 sparks require 0x54 on BRUNNEN and grab_6

**Seen** 2026-11-03 (#1888) in the running original: four runs of `BRUNNEN` (a potion of type 5171 at `CPOS:HERO` with `(white, 4)`) each made the potion and no 856, where `grab_6`'s `0x54` 3 started variant 4.

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Attack skips signed-negative hash on ENDGEGNER_10252_A

**Seen** 2026-11-03 in the running original for quest 10252: `Attack` read key `0xCF0288D9`, lookup returned −1, attacker was 0, art 26 was read, no `0x105` was sent, and the boss stayed in AI state 0 throughout.

The claims it bears: docs/re/netscript.md, "The other kinds, the waits and the cinema".

## Quick-travel portals in Ancaria and the Underworld

**Seen** 2026-12-25 for #6362 under the driver (`--mute`, docs/03 §3.8) in two games of one run: a Seraphim's new game of the Ancaria campaign on bronze (`god on`) and the Underworld save `uw-start-4868` (level 29 Dwarf, `god on`).

- In Ancaria, walking onto Bellevue's trigger `(3355, 2457)` logged `WorkFunktion (11 "OMO-1Wegpunkte_Schoenblick", 1, 0)` and `cInterpretSQW::Teleporter(hex=1)`, spawned `FX_STARGATE` (`802`), and opened `DEFAULT_BUSYDLG` (mode 5) with 1 portal unlocked.
- Moving to Porto Vallum and walking onto `(2642, 3057)` logged `WorkFunktion (12 "OMO-1Wegpunkte_Kernland", 1, 0)` and `cInterpretSQW::Teleporter(hex=2)` and spawned `802`.
- With hired follower `773` beside her on foot at Porto Vallum, clicking row 0 in mode 5 logged `EE_USEPORTAL id=[0] to [3357,2459]`, snapped instantly to `(3357, 2459)` with no loading screen, fade, or flash effect, did not re-open the dialog, and brought follower `773` beside her.
- Mounting spawned horse `1668` (`550`), clicking Bellevue's vortex rode onto `(3355, 2457)` (`WorkFunktion (11 "OMO-1Wegpunkte_Schoenblick", 1668, 0)`), and clicking row 1 logged `EE_USEPORTAL id=[1] to [2642,3057]`, placing the hero still mounted on horse `1668` at `(2642, 3057)` with follower `773` beside her and no dialog re-opened.
- In Underworld `uw-start-4868`, walking onto `(1778, 1463)` logged `WorkFunktion (144 "OMO-1Wegpunkte_Zwergenruinen", 1, 0)` and `cInterpretSQW::Teleporter(hex=4000)` and spawned `FX_STARGATE_UW` (`1180`).
- Walking onto `(1027, 996)` logged `WorkFunktion (145 "OMO-1Wegpunkte_Purgatori", 1, 0)` and `cInterpretSQW::Teleporter(hex=8000)`, spawned `1180`, and opened mode 6; clicking row 0 logged `EE_USEPORTAL id=[14] to [1778,1463]` and snapped instantly to `(1778, 1463)` with no loading screen or fade.

The claims it bears: docs/re/netscript.md, "Quick-travel portals (`Teleporter`, `EE_USEPORTAL`)".
