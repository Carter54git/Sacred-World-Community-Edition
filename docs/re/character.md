# The character's sheet: the statistics window and the level's points

**Confirmed** by code in the GOG `Sacred.exe` 2.28 unless marked otherwise.
Places are pixels of the 1024 × 768 screen, or of the window where it says so, and "image N" is the entry N of the interface's images' table (`0x9ECEB0`, docs/02 §6.7).
The values are docs/re/fight.md's; the points that each level gives are its "The hero's levels".
Implemented in `opensacred-game` (`fight`, `points`, `statistics`, `tooltip/art`) and `opensacred-rules` (`arts`, `fight/items`, `fight/skills`, `hero`, `statistics`) (generated from the code's citations of this note).

## The window (`cUI_StatisticsChar`, `UI_WND_STATS_CHAR`)

- The manager makes it among the game's windows (`0x759DE0`), and the inventory's show shows it with the inventory and the equipment (`0x6C5A50`); its constructor (`0x6A5D70`) puts it at (656, 0), 256 × 388; its input is `0x6A6110`, its draw `0x6A9F20`, its show `0x6A5FA0`, which leaves the learning mode (`+0xF84`).
- It shows the creature whose portrait in the column is under the mouse (`0x75B340`, `0x6D65D0`), else the local hero (`0x603E30`), its stats at `+0x3A8`.
- Its controls (`0x6AC470`):
  - `UI_STAT_BTN_BASE` at (242, 10), image 132 (34 × 33, a round frame with a cross), which closes the inventory's windows (`cCommand_onInvClose`, `0x756870`) and sparkles for a second at a level-up (`0x57F023`);
  - the header bar at (9, 49), 203 × 21, a toggle: image 1605 (the skills) while its flag `0x10` is clear, image 1604 (the attributes, its two gems swapped) while it is set;
  - eight "+" buttons at (232, 72 + 19i), 16 × 16, image 110 (pressed 111, which never shows: the window tests the clicks itself);
  - two backgrounds tinted `0x9FFFFFFF`: image 376 at (0, 20) stretched to 256 × 286 and image 380 at (0, 306), 256 × 256;
  - its frame: along the top eight pieces from x −4, 32 apart, image 54 at y 11, image 21 at y 17 for the six between and image 55 at y 10; down the sides ten rows of image 34 from y 28 at x −4 and 255, and at y 348 image 52 at the left and image 53 at x 251; no bottom edge.
- Its children are the frame's 30 `UI_STATIC` alone; the window keeps its other controls embedded in its object of `0xF88` bytes (`0x759D94`), the buttons `cUI_Button2` and the backgrounds `cUI_Static2` (**seen**, docs/re/evidence/character.md, "The interface's list of the statistics window"):

| Field | Name | Rectangle (screen) | What it is |
|---|---|---|---|
| `+0x154` | `DEFAULT_BUTTON` | (665, 49) 203 × 21 | the header bar |
| `+0x210` | `UI_STAT_BTN_BASE` | (898, 10) 34 × 33 | the close button |
| `+0x2CC + 0xBC · i`, i < 8 | `DEFAULT_BUTTON` | (888, 72 + 19i) 16 × 16 | the "+" buttons, hidden at a new game but for the first under `DEFAULT_SKILLS` 0 ("The setting `DEFAULT_SKILLS`") |
| `+0x8AC + 0xBC · i`, i < 8 | `DEFAULT_BUTTON` | 0 × 0 at (0, 0), hidden at a new game, no parent | not read (**seen**, docs/re/evidence/character.md, "The driver's list of the statistics window's backgrounds") |
| `+0xE8C`, `+0xF08` | `STATIC` | (656, 20) 256 × 286, (656, 306) 256 × 256 | the two backgrounds |

- The field `+0xE48` holds a busy dialog of its own, `DEFAULT_BUSYDLG`, hidden (**seen**, docs/re/evidence/character.md, "The interface's list of the statistics window"; what asks through it not read).
- `0x6AC310` sets or clears the flags 5 (shown, taking a press) of the eight "+" together (`0x6AC3DD`–`0x6AC40D`).
  **Seen** at the level 2, the points waiting: the skills' panel had the "+" 0 and 1 alone flagged shown, the attributes' panel all eight, six of them drawn (docs/re/evidence/character.md, "The driver's list of the statistics window").
- Its draw, the window's colour white, its font the interface's first:
  - the name, green `0xFF00EF00`, at (8, 24): the creature's key `+0x3C`, else its type's (`sdk_REFKEY`); text 1070 right in (8, 24, 188), the level `+0x56` right in (8, 24, 220);
  - separators, a pixel of `0xFFAC8A67` across at y 48, 222, 263, 305 and 365;
  - the "+" shown while attribute points (`+0x23`) or skill points (`+0x42`) wait, or while the learning mode is on (`0x6AC310`), and drawn by the lists: the attributes' six while attribute points wait, the skills' at each slot that holds one and at the first empty slot while skills wait to be learnt, the learning mode's at each skill to learn; a "+" shown but not drawn still takes a click;
  - the skills' list, drawn after (`0x6AAA0C`, `0x6AAA46`), hides the "+" of every empty slot (`0x6A9E22`) while no skills wait to be learnt (`+0x44 == 0`), and while skills wait to be learnt shows and draws the "+" of the first empty slot (`0x6A9EFE`, `0x6A9F08`) and returns immediately (`0x6A9F0B`);
    so at the level 2 (`+0x44 == 0`) the skills' panel has the "+" 0 and 1 alone, under `DEFAULT_SKILLS` 0 with no points waiting it has "+" 0 alone ("The setting `DEFAULT_SKILLS`"), and while both `+0x44 > 0` and points wait (`0x6AC310`), empty slots strictly past the first empty slot stay flagged shown though undrawn and still take clicks in `0x6A6110`;
  - the header bar (`+0x154`), drawn only while `+0xF84 == 0` (`0x6AA993`), even if bit `0x10` (attributes) was toggled on during learning mode;
  - the upper panel, from y 48: over the header bar its text (1096 the skills', 1145 the attributes') centred in (26, 47, 180), a shadow of `0xA0000000` 2 pixels down and right, `0xFFFFFF80`, `0xFFFFFF10` under the mouse, and the points of the list right in (8, 48, 236) in `0xFFFFFF80`;
  - the skills (`0x6A9790`): each held slot `i` draws at y `69 + 19·i` (`0x6A9CA6`), its name (9399 + the skill) left in `(8, y, 180, 18)` and its level (`+0x2C` + `+0x34`, at most 255) right in `(189, y, 39, 18)`.
    Its colour is `0xFF41A4FF` where the bonus raises it, then overwritten by `0xFFFF6347` where the base reaches `+0x56` (`0x6A9C36`–`0x6A9C7B`, so red takes precedence over blue).
    At the first empty slot `i` while skills wait to be learnt (`+0x44 != 0`), it draws text 1099 left and `+0x44` right in `(8, 67 + 19·i, 220, 16)` in yellow `0xFFFFFF00` (`0x6A9E4E`–`0x6A9EE4`);
  - the learning mode, in the skills' list: while skills wait to be learnt, text 1099 in yellow at (8, 48) in place of the header and its points, and the skills to learn below, their names (9399 + the skill) in the window's colour at y 67 + 19i (below);
  - the attributes (`0x6A8DF0`): each of `a0` to `a5` at y `67 + 19k`, text 1090 + k and its value (the stats' words `+0x10`…) right ending at x 228, in `0xFF41A4FF` where `+0x22` bit k is set (`0x5796A0` at `0x57B156`–`0x57B19E`: set for any creature whose worn or held items carry a non-zero clamped sum of effects 815 to 820; set bonuses in `0x571710` do not set `+0x22`).
    At y 181 stand text 1071 and the experience `+0x0C`, and at y 200 text 1072 and the level's end `X(L)`;
  - the lower panel: at y 222 text 1073 and the health `current/most`, and at y 241 text 1119 and `X(L)` less the experience.
    At y 264 text 1074 and `A` stand right in a box of 135, with text 1117 right in the line; at y 283 text 1075 and `D` stand the same, with the hero's hit chance against its last foe `⌊min(100, 100·h(A, D′))⌋%` (`0x424000`, `0x43EEE0`, `D′` the last foe's of the player's statistics, `0x424700`) right, and the last foe's portrait (`0x4345C0`) in (148, 264)–(188, 304).
    At y 306 stand text 1087 and the weapon's damage `least-most`, at y 325 text 1089 and the selected art's (`0x6A6550`), at y 344 text 1077 and the resistances' sum `Σ ⌊r_k·m_k + 0.5⌋`, and at y 365 text 1082 and the gold, `%s %8d`, centred.
  - the kinds' icons beside the damages, images 205 to 208 from (154, 308) and (154, 327), and the resistances', images 209 to 212 framed, from (154, 347), each the next to the left by its width less 4, at the alpha of its share of the greatest (`0x6A7140`).
  - **Seen** at the Seraphim's start: docs/re/evidence/character.md, "Statistics window values at the Seraphim's start".
- The weapon's damage (`0x563FD0` to `0x5641B0`): each kind's least and most (the stats' `+0x86`, `+0x76`), halved where the class of what the creature holds (`0x546F80(0)`) is 8, two weapons (`0x54A470`), or 0 with an item in its right hand (`+0x1D8`), times the kind's multipliers (`+0x96`, `+0xA6`).
  In the lower-panel line (`0x6AB60F`–`0x6AB663`), each end is raised by `SB` (`curve + 10·D` from `0x6AA062`) as `⌊d·SB·LongivityCombatFactor·0.01 + d + 0.5⌋` stored as a float (scaling set 28 by `LongivityCombatFactor`, 0.5), and the four are summed.
  The strike halves where the class is 8 or both hands hold items with no shield in the left (docs/re/fight.md, "Melee: the AI's state 4"), so that with two weapons the line tells a hit's damage, each of a strike's two dealing half.
  The class 0 with an item in the right hand alone is the Dark Elf's, the Daemon's and the Vampiress's fixed weapons (7903, 7908, 7905, `Weapon.pak +0x1E` 0), whose strikes take the damage whole.
  **Seen**: the Dark Elf at her start shows `11-19` while her strikes on a level-1 thief took 23 to 25 health (docs/re/evidence/character.md, "Dark Elf fixed weapon damage line against level-1 thief strikes").
- The survival bonus (`0x6AA062`): `100·(1 − 1/(1 + (m − 1)/120))` of the survival counter's whole minutes `m`, 0 below one (`0x565D70(0, m, 120, 50)`), and 10 times the difficulty's factor more where the hero's count `+0x4F8[0x1C]` reaches 6: six pieces of the set 28 worn (docs/re/sets.md, M12).
  The counter (`+0x570C`) is the time that the hero has stood in its fight stance since its last death (**confirmed** by code and **seen**, docs/re/questbook.md, "The statistics' book"; docs/re/evidence/questbook.md, "Survival counter and time played probed at 0x424A60").
- While a line of the lower panel is under the mouse, the upper panel shows its details instead (the last foe's panel `0x6A7390`, the weapon's kinds `0x6A7C60`, the arts' `0x6A82F0`, the resistances' `0x6A8A00`) and four more lines: the bonus of the damage or of the resistances (1152, 1153), the pace (1101), the attack speed (1100) and the survival bonus (1159).
  A skill or an attribute under the mouse shows its description below (9499 + the skill, `UI_ATTRIB_*`, and the skill's effect at this level and the next, `0x566070`).

## Spending the points (`0x6A6110`)

- A left click on the header bar (`+0x154`, `(665..868, 49..70)`, `0x72B560`) toggles its bit `0x10` between the skills and the attributes with its click sound, and any non-left press inside `(680..780, 50..70)` toggles bit `0x10` silently (`0x6A61FD`–`0x6A625F`, a fallback from the unreachable `0x81F5E0() != 0` 16 × 16 button layout).
  Neither path tests or clears `+0xF84`, so clicking the header area during learning mode toggles to the attributes list without drawing the header bar control (`0x6AA993`), leaves `+0xF84` set (`0x6AC310` keeping the "+" shown), and returns to learning mode on the next toggle (`+0xF84` clears only on learning a skill at `0x6A6443` or showing the window at `0x6A5FA0`).
- A shown "+" i:
  - in the attributes' list with attribute points and i up to 5: `0x580E90(i)` adds 1 to the attribute's extra points (`+0x1C + i`), takes 1 from `+0x23` and makes the stats anew (`0x5796A0(0, 1)`), with no sound;
  - else, the learning mode off, in the skills' list: the slot i holding a skill and skill points left, where its base is below the hero's level, (9, `0x13`) and `0x5824A0(i, 1, 1)`, which adds 1 to the base, takes 1 from `+0x42` and makes the stats anew, else (9, `0x14`) and nothing (docs/re/sound.md: neither plays).
    Where the slot is empty or no skill points are left, with skills to learn, it turns the learning mode on.
  - else, the learning mode on, in the skills' list: the list of `0x581070`, the class's `Creature.pak` skills (its 16 bytes at `+0x16`) less those held, the first eight in order; a "+" i learns its skill (`0x581120`) into the first empty slot at the base 1, takes 1 from `+0x44` and makes the stats anew, with no sound, and the mode is left;
  - after any, the taskbar's message 7 with 2, which stops the "+"'s glow; `0x580E90`, `0x581120` and `0x5824A0` (`0x582635`–`0x582742`) each send it with 1, which hides the "+", once attribute points (`+0x23`), skill points (`+0x42`) and skills to learn (`+0x44`) are all 0 on the local player's hero.
- The stats made anew keep the current health while the most rises (**seen**: the Seraphim's 155/155 at level 3 became 155/161 with two points on `a0`; docs/re/evidence/character.md, "Point spending and skill learning at Seraphim levels 3 and 5").
- A click at the gold (x from 723, y from 368) drops gold: none below 10, all below 1,000, else a tenth, thrown as a pile 20 to 50 about the hero (`0x4AEBD0` of the code `0x7E60`: 5132 below 50, 5133 below 350, 5134 below 1,000, else 5135).
- The taskbar's "+" (`0x6E1BC0`): the message 8 shows it glowing (a level-up, `0x57EFCE`, and the hero's set-up where points wait, `0x585260`), 7 with 2 stops the glow, 7 with 1 hides it; its click opens the inventory.
  `0x585260` is the load of the hero's stats, which the hero's own load calls (`0x54B3D0`, `cCreature`'s virtual `+0x1C`; docs/02 §9, the creature `0xC7`; docs/re/saves.md).

## The skills

The name of the skill n is text 9399 + n and its description 9499 + n, for 1 to 33.
A new game's hero holds two skills, its type's record's `skills` (`Creature.pak +0x14`, `+0x15`), each at the base 1, and no other (`0x586C00`; docs/re/saves.md, "A new game's hero"), where `DEFAULT_SKILLS` is 1, its default; where it is 0, it holds none and two to learn ("The setting `DEFAULT_SKILLS`").
The classes' lists at `Creature.pak +0x16` begin with those two again; the first eight offered, with only those two held:

| Class | The first eight skills offered |
|---|---|
| the Seraphim | 12, 25, 1, 3, 4, 10, 9, 22 |
| the Gladiator | 5, 6, 24, 7, 4, 10, 11, 8 |
| the Mage | 15, 17, 16, 18, 2, 4, 3, 22 |
| the Dark Elf | 13, 27, 26, 6, 10, 8, 23, 22 |
| the Wood Elf | 14, 12, 19, 7, 25, 10, 22, 3 |
| the Vampiress | 10, 28, 25, 4, 5, 11, 9, 23 |
| the Dwarf | 29, 31, 5, 21, 11, 7, 25, 9 |
| the Daemon | 32, 12, 4, 5, 6, 3, 25, 10 |

The templates' creature section `0xC7` holds their skills and points (docs/02 §9): a template holds the same two skills at the base 1 and no point, which a new game does not read.
The slots' order matters: the list shows them in order, a new skill takes the first empty one, and the stats take the skills in that order (`0x5823E0`, `0x582450` the first slot that holds a skill).

### The setting `DEFAULT_SKILLS`

The key `DEFAULT_SKILLS` of `Settings.cfg` starts a new hero with its type's two skills, or with none and two of the player's choosing.

- Its getter (`0x81F5F0`, on the settings `0x182EE78`) answers whether the key's value read as a number (`0x84B24A`) is not 0; where the key is missing it writes 1 into the store (`0x662DF0`) and answers yes.
- Its one caller is the end of the engine's constructor (`cEngine_ctor`, the call at `0x60C8CE`), which runs as a game starts from the main menu: a new game of a class, a new game of an imported hero and a load.
  **Seen**: the getter ran at each of those three starts, and not at a load from within a game, which keeps the engine (docs/re/evidence/character.md, "`DEFAULT_SKILLS` 0: a new Seraphim, a load and an import").
- Answered no, it takes the local hero (`0x603E30`) where its experience (the stats' `+0x0C`) is 0 and its level (`+0x56`) 1: the slots 0 and 1 hold no skill (`+0x24`, `+0x25` set to 0) and two skills wait to be learnt (`+0x44` set to 2) (`0x60C8D7`–`0x60C8F9`).
- Nothing else changes: the slots' bases (`+0x2C`, `+0x2D`) stay 1, the skill and attribute points 0, and the stats are not made anew, so that the values made with the type's two skills stand until the stats are next made anew (`0x5796A0`), as the first learning makes them.
- So a new hero starts with no skill, two to learn and no point (**seen**: the driver's `skills` of a new Seraphim read no slot, 0 skill points and 2 to learn; docs/re/evidence/character.md, "`DEFAULT_SKILLS` 0: a new Seraphim, a load and an import").
- The test is the hero's alone: every start from the main menu of a hero at the level 1 without experience empties its first two slots again, the skills it learnt there to be learnt anew.
  **Seen**: a Seraphim that had learnt 12 and 9, saved at the level 1 and loaded from the main menu, held none and two to learn; one saved with 1 experience kept her two; an exported new Seraphim that had learnt 25 and 14 held none and two to learn in the Ancaria campaign's game of her import (docs/re/evidence/character.md, "`DEFAULT_SKILLS` 0: a new Seraphim, a load and an import").
- A hero imported into a single player's Underworld campaign is of the level 25 at least (docs/re/underworld.md, "The choice"), so that the key never reaches it.
- A template's hero, the network's new hero, is of the level 1 without experience (docs/re/saves.md, "What a template holds beside it"), and the test reads no network flag.
  **Hypothesis**: a network game's client empties its slots so; what its server keeps of them is not read.
- The learning mode is open at once, at the level 1: the skills' list shows text 1099 and the count 2 in yellow at the slot 0 with its "+" (`0x6A9EFE`, "The window"), which opens the learning mode with no point waiting (**seen**, docs/re/evidence/character.md, "`DEFAULT_SKILLS` 0: a new Seraphim, a load and an import").
- It offers the first eight of the class's list less those held (`0x581070`): with none held, the type's two skills and the first six of its row above (the Seraphim's 14, 2, 12, 25, 1, 3, 4, 10).
  The first learnt takes the slot 0, and the "+" of the slot 1 then offers the first eight of the rest (**seen**: after 12, the Seraphim's 14, 2, 25, 1, 3, 4, 10, 9; 9 learnt into the slot 1; docs/re/evidence/character.md, "`DEFAULT_SKILLS` 0: a new Seraphim, a load and an import").
- The taskbar's "+" stays hidden at that start (**seen**: the driver's `ui` listed no `points`; docs/re/evidence/character.md, "`DEFAULT_SKILLS` 0: a new Seraphim, a load and an import").
- The levels give the same points as to a hero of the type's skills, the skills to learn counted with the slots held (docs/re/fight.md, "The hero's levels").
  **Seen** with none learnt: 1 skill point at the level 2, then 2 more and a third skill to learn at the level 3 (docs/re/evidence/character.md, "`DEFAULT_SKILLS` 0: a new Seraphim, a load and an import").
- No window shows or writes the key: the options window writes fifteen others (docs/re/menus.md, "What each control reads and writes").
  It stands in the file because the getter's default goes into the store, which the program writes whole (`0x662AD0`, from `WinMain` and `initApp` as from the options' OK).

## The hovered lines and their panels

**Confirmed** by code (`0x6A9F20`'s callees), and **seen** in the running original where marked; places are the window's pixels.

- The lower panel's lines are zones over x 2 to 248, both edges in (`0x6AA169`): C from y 222 to 263 (the health and the next level), D 264 to 305 (the attack and the defence), E 306 to 325 (the weapon's damage), F 326 to 346 (the art's), G 347 to 366 (the resistances).
- While the mouse is in one, the upper panel takes a fill of `0x60FFFF80` (`0x6A72F0`, an untextured quad) from (3, 50) to (254, 221) before its content, the hovered block its own (C (3, 224)–(254, 262), D (3, 265)–(254, 304), E (3, 307)–(254, 326), F (3, 326)–(254, 346), G (3, 346)–(254, 365)), and the header bar's control is not drawn (`0x6AA993`).
  Zone C shows the list that the header did not choose, out of the learning mode (`0x6AAA1C`; **seen** with the skills chosen: the attributes', docs/re/evidence/character.md, "Hovered panels and killed goblin warrior at the Seraphim's start"), and D, E, F and G show a panel in the list's place, each from (8, 48), rows 19 apart, 240 wide.
- The last foe's panel (`0x6A7390`, D): of the player's statistics' 16 records of `0x24` bytes at `+0x30A4`, the latest whose first word is not 0, which `0x424250` keeps as the hero kills a creature (**seen**: empty after a strike, filled at the kill, its health the creature's most; docs/re/evidence/character.md, "Hovered panels and killed goblin warrior at the Seraphim's start").
  It keeps the creature's type, name's text, level, health, `A` and `D`, damage (`0x564800`: each kind's most times its multipliers, or its least where the most is 0, summed), resistances' sum (`0x553A00`) and each kind's share of those times 255 (`0x564470`, the float 255 at `0x890908`); `0x424700` adds the two hit chances, the hero's against it and its against the hero.
  Its rows: text 1120 at (78, 48) in `0xFFFFFF80`; the name at (78, 67), cut to what fits 180; text 1070 and the level, text 1073 and the health right in (78, y, 170) at y 86 and 105; texts 1121 and 1122 with the chances `%d%%` right in (8, y, 240) at y 124 and 143.
  Texts 1076 and 1077 with the damage and the resistances stand at y 181 and 200, each with its kinds' icons from (154, y + 1) leftwards (`0x6A7140`: each kind of an alpha not 0, its image at (x, y + 1), the next by its width less 4); the type's portrait (`0x4345C0`) stretches to (8, 56)–(72, 120).
  An empty record shows the labels and zeros (**seen**, docs/re/evidence/character.md, "Hovered panels and killed goblin warrior at the Seraphim's start").
- The weapon's kinds (`0x6A7C60`, E): text 1087 and the total `least-most` (sum of the rows' truncated ends, `0x6A7E88`–`0x6A7EBF`) at y 48; at y 67 to 124 texts 1078 to 1081 at x 24 and the kind's icon (205 + k) at (4, y + 3).
  Each kind's ends are raised as `d·SB_p·0.01 + d + 0.5` stored as float with `SB_p = curve·LongivityCombatFactor + 10·D` (set 28 whole after `LongivityCombatFactor`, `0x6A7D34`–`0x6A7DAB`).
  A kind of none shows `0-0` (**seen**: the code's `-` takes ends of 0.0, which a raise by a half never leaves; docs/re/evidence/character.md, "Hovered panels and killed goblin warrior at the Seraphim's start").
  The resistances' (`0x6A8A00`, G): text 1077 and their sum at y 48; at y 67 to 124 texts 1078 to 1081 and each `⌊r_k + 0.5⌋`, the icons 209 + k at (4, y + 3).
- Under E, F and G four more lines (`0x6AAA6E`), left at x 8 and their values right in (8, y, 240): at y 143 text 1152 with the damage's bonus (`0x5642A0`: each kind's most, or its least where the most is 0, before its multipliers against itself times them, `%d%%`), and for G text 1153 with the resistances' (`0x564250`: each resistance before its factor `+0xD6` against itself times it).
  At y 162 stands text 1101 with the pace (`0x585070`), at y 181 text 1100 with the attack speed (`0x584FE0`, at most 220), and at y 200 text 1159 with the survival bonus `%d%%` without `LongivityCombatFactor`.
  The fight takes half of that line (**confirmed** by code): the attack record (`0x56A50F`–`0x56A63D`) and the strike's fixed damages (`0x56C156`–`0x56C303`) raise the local hero's four damages by `0.5·c + 10·f` (set 28 whole).
  A boss's or a champion's levelling at its first fight against a player (`0x550E50`, `0x5510C5`–`0x55122C`) adds `⌊0.1·c⌋` (and `f` with the set) to `OffLevelProz`, so that the time played also raises the bosses' levels.
- The rows' fills (`0x6A72F0`): an attribute's row k at y 67 + 19k, hit for x 8 to 8 + w (w 220, 240 while attribute points wait) and 16 down, filled (6, y + 4)–(12 + w, y + 21); a skill's slot at y 69 + 19i, its name x 8 to 188 filled (6, y + 2)–(188, y + 19), its level x 189 to 248 filled (189, y + 2)–(230, y + 19); the learning mode's rows at y 67 + 19i, x 8 to 252, filled (6, y)–(228, y + 24).
- The descriptions: a hovered skill's or attribute's row replaces the whole lower panel with a fill (3, 224)–(254, 379) and its text in (8, 224, 234, 158) (`0x6ABDC6`, `0x6AC14E`).
  A skill's name or a skill to learn shows its name in `0xFFFFFF80` and its description (9499 + the skill), wrapped and justified; an attribute shows text 1090 + k and its `UI_ATTRIB_*` text (STRENGTH, RESISTANCE, GESCHICK, PHYREG, MAGREG, CHARISMA) (**seen**, docs/re/evidence/character.md, "Skill and attribute descriptions at Seraphim level 14").
  A skill's level shows its name, text 1070 and its level, and its effect now (and text 1072's line at the next level) by `0x566070`'s text mode, each skill its own lines from its `Balance.bin` curves (`v = off + 2(w − off)(1 − 1/(1 + (L − 1)/S))`, truncated, `%+d%%`), in the first font where it fits, else in the font 7.
  Both the skill's name or skill to learn (`0x6ABDC6`–`0x6ABE9E`) and an attribute (`0x6AC14E`–`0x6AC224`) format `\cFFFFFF80%s\n%s` (`0x9E0450`) and draw it in `(8, 224, 234, 158)` with font 1 (`0x64E9C0`) and the flags `0x500` (word-wrapped and justified), never measuring, clipping vertically or switching font.
- **The skills' effects**: the panel of a hovered skill's level is `\cFFFFFF80%s - %s: %d\n%s\n\cFFFFFF80%s:\n%s` (`0x9E03FC`, `0x6ABF7C`): the skill's name (9399 + the skill), text 1070 and its level (`0x582450`: its first slot's base and bonus, at most 255), its lines at that level, text 1072, and its lines at the next.
  `0x566070`'s text mode writes them for the level `L` (the sum over the slots that hold the skill of each one's base and bonus, plus 0 or 1), none at 0, each value the curve of its triple at `L` truncated (`__ftol`), no format ending its text with a line break.
  The skills (T the text of a number, K a named text; `+` a signed per cent `%+d%%`):
  Skill 2 gives four lines `%s %s %+d%%`, T1174 and the kinds' texts 1078, 1080, 1079 and 1081, each `WK…`; 14 gives the same with T1080 first and the kinds by `MK…` (its value truncated after times 100 and 0.01).
  Skills 3, 4 and 24 give T1074 + of `STK…AW`, `SK…AW` or `FK…AW`, then T1100 + of their `…SP`; 5, 6, 7 and 13 give first their weapon's key alone (`EWT_AXT`, `EWT_2Waffen`, `EWT_FERNKAMPF`, `EWT_KLINGENWAFFE`), then T1074 + and T1100 + of `AK…`, `BK…`, `FEK…` or `KK…`.
  Skill 8 gives T1074 + `W…AW` and T1075 + `W…VW`; 9 gives T1075 `%d%%` of `P…S` with a shield in a hand (`0x54A660`, the category 13), else `P…`; 10 gives T1073 + `HP…VW`, then T1093 + `HR…AW`; 11 gives K`INVENTAR_RES_PHYSICAL`, `_FIRE`, `_MAGIC`, `_POISON` + of `R…Ph`, `R…Fe`, `R…Ma`, `R…Gi`, then T1098 + `R…SP`; 12 gives T1094 + `Med…`; 21 gives K`UI_SKILL_MERCHANT` alone; 30 gives none.
  The arts' skills (`0x565DC0`) list no art: T1107, their name's text (9399 + the skill, 1147 for 25) and + of their triple, then for 1, 15 to 19, 26, 28 and 29 T1100 + of the bow's speed `FEK…SP`; the triples `HM` (1), `FM` (15), `WM` (16), `EM` (17), `LM` (18), `MM` (19), `KO` (20, 25, 27, 31), `BA` (26), `BL` (28), `WT` (29) and `HOM` (32).
  22, riding, of the hero's level H and the curve r of 1, 100 and 50: K`UI_EFFECTIVE_UEBERREITEN` `L + H`, at most `⌊1.25·H + 0.5⌋`; K`UI_SCHADEN_UEBERREITEN` `⌊100·(1 + r/100)^1.5 + 0.5⌋` signed; K`UI_DAUER_UEBERREITEN` `(1 + r/100)·HorseOverrideTime` `%.1fs`; T1166 `⌊c + 0.5⌋%` of the integers `ReitenSkOff`, `ReitenSKLev` and `ReitenSKMW`.
  T1166 evaluates the riding attack curve at `L` (`0x568264`–`0x5684E5`), one level below the `L + 1` that `0x57C549` applies in combat (docs/re/horses.md, "Fighting from horseback").
  23 (`0x568524`–`0x5685E6`) K`UI_TT_ENTWAFFNEN` `%2.2f%% - %2.2f%%`, `⌊((L·1.1f)/(H + 1.0f))·100.0f⌋·0.01f` and `⌊((L·1.1f)/(H·(1.0f/3.0f) + 1.0f))·100.0f⌋·0.01f` on the render thread's 53-bit x87 unit (`1.1f` at `0x890CA8`, `1.0f/3.0f` at `0x890910`, `1.0f` at `0x89066C`, `100.0f` at `0x890998`, `0.01f` at `0x890CB0`).
  33 K`UI_TOOLTIP_SCHMIEDEN` alone, `_ITEM` `⌊L/4 + H⌋`, `_NEXT` `40·⌊y⌋ − 20` of `y = min(5, L/40 + 1.5)`, `_COST` `%5.2f%%` of `100/(L + 79)`.
  In the skill-level branch (`0x6ABEA3`–`0x6AC0D0`), to choose the font (`0x6AC01E`–`0x6AC069`), it copies `(8, 224, 234)` into a scratch rectangle of height 768 (`0x300`) and measures the formatted string in font 1 (`0x64E9C0`, flags `0x200`, no wrap), receiving the widest `\n`-delimited line's width (`0x650F70`) and the line count.
  It multiplies the line count by font 1's `tmHeight` (20, from vtable `+0x28`, `0x651780`) and switches from font 1 to font 7 (`AntiquaSSK 8`, em 11 px, `tmHeight` 13) where either `lines · tmHeight > 158` (`0x6AC07D`, the lower panel rectangle's height at `0x017EA03E`) or `width > 246` (`0x6AC08E`, its un-inset width at `0x017EA03C`).
  It then draws the string with the chosen font in `(8, 224, 234, 158)` with the flags `0x0` (left-aligned, no wrap and no clip), with no further check if it exceeds the rectangle in font 7.
  **Seen**: docs/re/evidence/character.md, "Skill-level effects in font 7 at Seraphim level 14".
- **The combat art's damage**: `0x6A6550` fills each kind's least and most and their totals of the right button's art of the creature under the column's portrait, else the hero, at its level with its bonus (`0x580A10`), nothing where it holds none.
  The art's id is mapped by the bow (the class `Rundum` arts 1061, `Hardhit` 1062), and a weapon art that casts a spell takes that spell's record (1018→8, 1019→51, 1044→47, 1049→45, 1050→6, 1051→48, 1052→12, 1053→46).
  A spell's kinds are `⌊(e_k)·(m_k + n_k)⌋` of its effects' words `+0x42 + 4k` and `+0x44 + 4k`, `n_k` the spells' `+0xB6` but the weapon's `+0xA6` for 56 and 1018, times the traps' factor for 1049, 1050 and 1052, both ends alike with nothing added.
  A weapon art's ends are `f·d + 0.5` of the weapon's damages times their multipliers (`+0x96` and `+0xA6`, via `0x563FD0` to `0x5641B0`, already halved for two weapons or a class-0 right-hand item), or of its own values for its own cases, by a switch on its id less 1004 (`0x6A6AB7`, the tables at `0x6A7090` and `0x6A70D8`).
  `f` is the record's `W50 = L·[+0x54] + [+0x50]` for 1004, 1009, 1060, 1064, 1068, 1072 and 1076, `W58 = L·[+0x5C] + [+0x58]` for 1008, 1 for 1007, `((0.1·L + 1.5)·100 − 99.5)·0.01` for 1041.
  For 1013 and 1054 `f` is `W50` too, and `d` the damages of the item in hand as hurled rather than the weapon's: the item of `+0x1D4`, else of `+0x1D8`, by its own record (`0x5BEB30(−1)`), through `0x56ACD0(record, 0, buf)` on the stats, with no attacker (`0x6A6E7A`, `0x6A6F28`–`0x6A6FF4`).
  So they take the hurled item's own damages, its glance factor in them and none of the kinds' multipliers (docs/re/arts.md, "The damages of a hurled item").
  The arts of their own cases take `f` 1, a kind not written staying 0: the physical 0 for 1014, 1015 and 1031, `W50` for 1030, `10·W50` for 1033, `(1 + 0.01·c₂ + a0/BalanceGeschick)·W50` for 1016, the fire `W58` for 1032, `W58·m1` for 1085 and with the physical `W50·m0` for 1086 and 1087 (times the Dwarf's factor `0x4D21C0`).
  1101, 1102 and 1103 take `f` 1 too: 1101 writes poison `W50·0x4D2250`, 1102 fire `W50·0x4D2280`, and 1103 (`0x6A6CD0`–`0x6A6D83`) both physical `W50·0x4D22E0` (`0x4D22E0` always `1.0`, `W50` 0 on shipped data) and magic `W58·0x4D22B0`.
  Else `f` is `0x4D1EB0(L)`, `d` the weapon's: `W50` of most of the arts, `W58` of 1003 and 1083, `√L/[+0x5C] + [+0x58]` of 1024 and 1025, `0.1·L + 1` of 1010, 0 of the rest.
  The line at y 325: text 1089 and `%d-%d` of the totals each raised `T·LongivityCombatFactor·SB·0.01 + T + 0.5` (`SB` the survival bonus with the set's part), its icons 205 to 208 at (154, 327) leftwards at the alphas of the kinds' mosts where the raised most is below 10,000.
  The panel (`0x6A82F0`) of the hovered line: text 1089 and the rows' sums at y 48, each kind's text 1078 + k at (24, 67 + 19k) and its ends each `SB_p·d·0.01 + d` (`SB_p = c·LongivityCombatFactor + set`) as `%d-%d`, `-` where both are 0, all four icons opaque at (4, 67 + 19k + 3), then the weapon's four more lines.
  **Seen**: docs/re/evidence/character.md, "Selected art 1071 damage at Seraphim level 15".
- The close button (`UI_STAT_BTN_BASE`, a `cUI_Button2`): its press runs `cCommand_onInvClose` (`0x756870`), which checks `0x75AA30` (`UI_WND_TRADE` at `cUI_Manager + 0xD8`, players' trade alone, not `UI_WND_CHEST` at `+0xC0`).
  When `UI_WND_TRADE` is hidden (`0x7568C9`–`0x7569A5`), it sends `cEventUI2` kind `0x12` with flags `5` to `UI_WND_INVENTORY`, clearing flags `5` (`0x731CE0`) and calling `cUI_Inventory3`'s hide (`0x6C5A50`, hiding inventory, equipment, statistics, merchant, blacksmith, purchase, combat master, town stash and trade windows).
  When `UI_WND_TRADE` is shown (`0x75689B`–`0x7568B1`), it fetches `cUI_Trade` (`0x75A860`) and calls `0x6EBF20` to send `cEventNetwork` `0x198` (payload `0x30`) cancelling the trade instead.
  At a level-up (`0x57F023`) it sparkles a second (in its draw `0x72B700`, a star of `PARTICLE_SPARK04` and `PARTICLE_SPARK07` at its centre of half-size `30·cos(πt/2)` and twenty at random over it of `9·sin(πt)`; **seen**, docs/re/evidence/character.md, "Close button sparkle at a level-up").
- The items' bonuses of the skills: the stats' `+0x34 + i`, cleared, then raised by each worn item's bonus 600 to 798 (the skill `id − 599` added to the first slot that holds it, its value grown by its attribute and truncated before adding, `0x57AC6E`) and 849 (every slot), held within 0 and 255 (`0x57A5B2`, `0x5824A0`), with the sets' bonuses too (`0x571710`).
  **Seen** at the Seraphim's level 14 with four set pieces and the two-hander 2024: Magic Lore 5 and Weapon Lore 7 (docs/re/evidence/character.md, "Item skill bonuses at Seraphim level 14").
- The set's part of the survival bonus: `+0x4F8` holds a count by set (its readers test a set's index against a count no greater than its pieces in `sets.bin`), written by `0x571710` as the recomputation counts the pieces worn (docs/re/sets.md §1).
  The whole set 28 (six pieces, items 7597 to 7602) adds 10 times the difficulty's factor and raises values in the fight at `0x551126` and `0x56C25D`.
- A portrait of the column under the mouse (`0x75B340`): `0x6D65D0` answers the id of the entry whose control is under the mouse, the hero's for its own, and the draw `0x6A9F20` takes that creature (`0x5FE000`, cast to `cCreature`), its stats `+0x3A8`.
  - Its name (`sdk_REFKEY`, its own key else its type's) and level `+0x56` are drawn, and the header bar's control is not drawn.
    The upper panel shows the list that the header did not choose, as under C, out of the learning mode (`0x6AAA1C`), of its own values: the skills its slots' ids with `min(255, base + bonus)`, the attributes its words with their blue bits `+0x22`, its experience `+0x0C` and its level's end, and its attribute points `+0x23` or skill points `+0x42` beside the header with its "+" (`0x6AC310`).
  - Its health, the experience still to gain, `A` and `D`, its damage, its resistances and their kinds' icons, and its gold `+0x46`; the hit chance is its `A` against the player's last foe's `D` (`0x424000`), whose portrait stays the player's.
  - The survival bonus stays the player's: the survival counter's minutes and the local hero's count of set 28, which raise the creature's damages in the line though the fight raises the hero's alone.
  - The selected art's line reads the creature's art bar (`0x6A6550`, the inventory entry of its id), which only a player's id holds (**hypothesis**: a follower's id is never below 32), so a follower's shows `0-0`, its zeros raised by the survival bonus, with no icons.
  - Four fills before the content, the upper panel (3, 50)–(254, 221), C, D and E to G (3, 307)–(254, 364), in `0x605FFF80`, `0x60FFFF80` for the hero's own portrait; the mouse being at the column, no zone, row, panel, line or description of the window shows.
  - A creature that is no hero holds its type's skills (`0x586C00`: `Creature.pak +0x14`, `+0x15`, and for a type of no hero's class `+0x16`…`+0x1B`), the level's setter's levels (`0x564D60`: the first slots at a third of the level, the others at 0) and no gold (nothing writes its `+0x46`, **hypothesis**).
    Its `+0x22` blue bits are set by `0x5796A0` (`0x57B156`–`0x57B19E`) whenever its worn or held items carry non-zero `815`–`820` attribute bonuses.
    `addExperience` (`0x57E160`) counts its attribute and skill points at each level it reaches by its kills, which it never spends.

## Open questions

- The flag `0x40000` of the headers; the "+"'s step `h + 9` is 19, `h` the system font's line of 10 (docs/re/questbook.md, "The statistics' book (type 3, `cUI_StatsTab`)").
