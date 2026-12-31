# NetScript: the reader of the original

The record format is in [docs/02 §7](../02-data-formats.md#7-netscript-scripts); this document describes how Sacred Gold 2.28 reads it.
Status: **confirmed** on the code and on all 2,203,278 records of the 20 trees, unless marked otherwise.
Implemented in `opensacred-convert` (`flow`, `luau`, `portraits`, `script_repairs`, `ui`), `opensacred-data` (`luau`, `netscript`, `tables`, `text`), `opensacred-formats` (`netscript`, `portraits`), `opensacred-game` (`bodies`, `carried`, `cinema`, `fades`, `fight`, `frame`, `group_looks`, `icons`, `lens_creatures`, `mercenaries`, `npcs`, `npcs/added`, `npcs/animating`, `npcs/levels`, `npcs/morphing`, `npcs/objects`, `npcs/queue`, `npcs/records`, `npcs/running`, `npcs/states`, `npcs/tests/levelling`, `npcs/walking`, `pause`, `pictures`, `portals`, `rewards`, `riding`, `saves`, `script_attacks`, `script_particles`, `scripts`, `talk`) and `opensacred-rules` (`drops`, `fight/rules`, `minds`, `minds/senses`, `minds/tests/casters`, `portals`, `quests`, `quests/eval`, `quests/npcs`, `rewards`, `shaddar`, `ways`) (generated from the code's citations of this note).

## Record walker `FUN_00475680`

- The walker copies a record into a stack buffer before it handles it.
  Records longer than 500 bytes (0x1F4) take another path, which was not traced.
  The longest record in the release is 169 bytes.
- It dispatches on the record type through a 141-entry jump table at `0x4784C0` (bound check `cmp eax, 0x8C`).
  18 entries go to the default case `0x4784B3`, which returns 1 and continues the section.
- Type 40 copies the 80-byte body as is into a table of 0x50-byte entries at `this+0x755C` (`0x476A05`), after the entries that the tree's load put there ("The tree's load and its tables" below).
  Where the table held none, the first entry is added twice and the first copy's `+0` dword and name are cleared (`0x476AC9`–`0x476ACF`), leaving its `+0x48` icon word intact (**confirmed** by code).
- Type 41 reads the body as a u16 and accepts 1..5, which it dispatches through a jump table at `0x478768`; type 42 ends the block it opens ("Control flow" below).
- Type 43 returns 0 and ends the section.
- Every other record reads its operands through the operand reader, one call per operand.

## Control flow

**Confirmed** by code (`FUN_00475680`, `FUN_0046BA90`) and on the 20 trees.

- **One record a call.** The walker reads the record at the cursor (its type and its length, a `u16` each), moves the cursor past it and handles it; it answers 1 to go on, 0 to stop the function, 2 and 3 (below).
  The runner (`WorkFunktion`) reads the function's bytes (`Vectoren.bin`'s offset and length) and calls the walker until the cursor reaches the function's end, when the function **ran to its end** and the runner answers 1, or until the walker answers 0, when it answers 0.
  The walker's 2 marks the function done (`+0x50` of its entry in the table of 84-byte functions, `0x46BDB9`) and returns `1` on that first run (`0x46BF25`) (**confirmed** by code).
  Later calls see `+0x50` set and return `0` without running it (`0x46BD87`–`0x46BD95`), and 3 starts the function again from its first record.
  The runner runs a function only while its entry is not done and, for a function of a quest (`+0x48` of its entry 0 or more), only while that quest is in the quest store with its flag 1.
  It refuses, answering that they did not run, the functions whose names begin with `InitRg`, case aside, and hold `Pools` or `(DQ_Quest)`, as written, and those beginning with `DQTrgRegion` or `DQStartRegion`, case aside (`0x46BB72` to `0x46BC0A`).
  These are the functions that would start the dynamic quests: `DQStartRegion<n>` checks a region's quest pool, `DQTrgRegion<n>` makes its givers, `InitRg<n>Pools` fills its pools; the Seraphim's tree calls them 244 times.
- **No offsets.** No record or operand carries an offset to jump to: the conditional records below move the cursor by the records' lengths alone, so that a record put into a function moves nothing else (sacred-sdk's report of shifted jump offsets, docs/02 §7.4, is not the walker's).
- **`IF` (58).** Its condition (`0x4987B0`) holding, the next record runs.
  False, the walker reads on, record by record by their lengths, and stops at the first `ELSEIF` (66) whose condition holds, or at the first `ELSE` (59): the record after it runs next.
  It counts no inner `IF`: an `IF` within a branch shares the first `ELSEIF` or `ELSE` after it.
  A record of type 0 or above 140, or the function's end, before either, logs `IF mit offenem Ende` and answers 0.
- **`ELSEIF` (66)** reached in the flow, its branch having run: the walker reads on to the first `ELSE` and moves past the one record after it; without an `ELSE`, `ELSEIF mit offenem Ende` and 0.
- **`ELSE` (59)** reached in the flow moves past the one record after it: an `ELSE`'s branch is that one record.
- **Blocks, 41 and 42.** Type 41 sets the walker's skip (`0xAB7898`); while it is set every record is passed over but 42, which clears it.
  41 clears it again at once where its selector's flag holds: of the entry of the interpreter's quest table (`this+0x31C`, entries of `0x34` bytes, the flags at `+0x10`) that the creature's `+0x94` names, without its flag `0x20`, the selector 1 to 5 tests the flag 1, 2, 4, 8 or `0x10`.
  For 1 and 2, where the creature is in the list `+0x39C` of `0x603E30`'s object and the flag holds, the flag first becomes 4 (**hypothesis**: a quest given and taken by the speaker).
  So a block runs by the state of the creature's quest, as a dialogue's section.
- **The guards.** `GroupIsDead` (24) answers 0 on a false result, `ExitDlg` (43), `DelDlg` (44, after it takes the creature's dialogue away; "Dialogues" below) and a record of type 0 always, so that the function stops; `QuestDone` to `QuestNotInProgress` (10 to 13) do too, but none of them occurs in the release.
  `DeleteFunktionBlock` (14) marks done each function that its string operands name, or with the operand `0x0B` the function running, and answers 0; without such an operand it answers 2, the function done.
  `ToBegin` (111) answers 3.
- **The forms in the release:** every `IF` (31,463) reaches an `ELSE` but 2, a chain of `ELSEIF`s in 20,015 of them, and every `ELSEIF` reaches an `ELSE`; the 2 are `IF`s at the end of the function `OMO-1teleportTrigger13_rg1` of two trees, before one record, so that a false condition answers 0 (a guard).
  In 227 chains an `IF` stands in the last branch, after an `ELSEIF`, and shares the chain's `ELSE`: `IF a; A; ELSEIF b; B; IF c; C; ELSE; x` runs A for a, B and C for b and c, B and x for b alone, and x alone otherwise.
  In 31 chains the record after the `ELSE` is an `IF` (`… ELSE IF c; R; ELSE x`): with an earlier branch run, the `ELSE` moves past the `IF` alone, so that R runs whatever c, and the second `ELSE` past x; with none run, the `IF` decides between R and x.
  In 11 chains the record after an `ELSE` is another `ELSE` (`IF d; r; ELSE; ELSE; s`): with d the second `ELSE` is passed over with r's branch and s runs; without d the first `ELSE`'s branch is the second, which moves past s.
  The 4,950 blocks of 41 each end at a 42, none within another, none with an `IF` chain open at its 42; type 43 occurs 4,981 times, 24 915, 44 566, 14 352, 111 1,125.

## Operand reader `FUN_00472BC0`

**Calling convention.**
`__thiscall reader(this, u32 *cursor, record *rec)`.
`*cursor` is the offset of the next tag from the start of the record, header included.
The reader returns 0 when `*cursor >= rec->length`.

**Dispatch.**
The tag byte `t` dispatches in two steps:

- `t - 1` above 0xA0 jumps to the error exit `0x475504`, which logs an error and returns 0.
  This covers tag 0 and every tag from 0xA2 up.
- Otherwise the byte table at `0x4755D4` selects one of the 40 handlers of the jump table at `0x475534`.

**Results.**
Each handler stores the value in the reader's slots: numbers at `this+0xA860…`, strings at `this+0xA460…`.
It then advances `*cursor` past the tag and the payload, logs the operand and returns the tag.

**Handlers.**
The table lists every handler with its cursor advance, payload first, then the tag byte.
"str" is a NUL-terminated string.

| Handler | Tags | Payload |
|---|---|---|
| `0x474C47` (default) | 66 tags: 06 07 08 0E 0F 10 12 13 14 1A 1B 23–27 2B–2F 30 31 32 39 3F 42–46 4C 4E 4F 50 51 58–5C 61 62 64 65 66 70 72 74 78 7B 7C 80 85 8A 8D 8E 91 96–9A 9E A0 A1 | none |
| `0x474C52` | 71 | none: the code tests the byte before the cursor for 1, which is the tag itself |
| `0x4747F3`, `0x473A11` | 28; 8B | u8 |
| `0x474DA2`, `0x473A58` | 03 0A 6B 6C 9B 9C; 93 | u16 |
| `0x4739D2` | 84 | u16 × 2 |
| `0x47478C` | 15 | u16 × 4 |
| `0x473A27` | 02 | i32; logged through `0x43CED0` as a name |
| `0x474A46`, `0x474A1E`, `0x474F90`, `0x473F54`, `0x473A86` | 11 36 75; 1C 53–57 86; 1D (logged as `res:%d`); 3B 73; 7E 7F 8C 90 | i32 |
| `0x473FBC`, `0x47402C` | 33 87 88 89; 34 79 | i32 × 2 |
| `0x473F69`, `0x474065`, `0x473FF5` | 19 (the first logged as a name); 20 2A 4D; 35 | i32 × 3 |
| `0x474731` | 3D | i32 × 4 |
| `0x472C4D`, `0x474823`, `0x474DCD`, `0x4751C4`, `0x473DF1`, `0x4738E8`, `0x473A99`, `0x473257` | 01 29 63 68 69 6A 9D; 05 09 41 60 83; 16; 1E; 3E 77 81 82; 40 95; 47 52 7D 8F; 67 | str; several handlers resolve `res:` names, `CPOS:` positions and `ECS_*` spell names |
| `0x473607` | 3A | str, str; the second string's length is measured from its second byte, so an empty second string would desynchronize the cursor (none occurs) |
| `0x4740AF` | 92 | str, str |
| `0x473AF2`, `0x474A6E` | 6F; 7A | i32, str |
| `0x473C48` | 48 49 4A 5D 5E 6D 6E | i32, str (`ConstructVar` at `0x473C72`); then, if i32 < 0 and next byte != 0, a second str (`A+VAR(B)`, `ConstructVar` when `+` appears at `0x473CF1`, `0x473D02`) whose value in `this+0x7550` replaces i32 if found, else keeping the negative i32 (`0x473D43`–`0x473DA9`) |
| `0x474181`, `0x47463F` | 04 0C 0D; 3C | i32 × 3, or u32 0xFFFFFFFE and a str: a position name (`CPOS:hero`, `CPOS:RES:…`) |
| `0x47487C` | 0B 38 5F | i32, or u32 0xFFED2979 and a str: a variable name looked up in `this+0x7550` |
| `0x474C4F` | 37 4B | u8, and a str when it is 1 |
| `0x4749AC` | 1F | i32, or a variable reference in its place |
| `0x4754A7` | 9F | a variable reference starting at the tag itself |
| `0x475504` (error exit) | 17 18 21 22 76 94, and 00 and A2–FF by the bound check | ends the record; no record of the release contains one |

**Strings built as they run.**
The strings' handler of `01 29 63 68 69 6A 9D` (`0x472C4D`) and the texts' of `1E` (`0x4751C4`) expand any string holding `+` in the walker's buffer `+0xA460` through `ConstructVar` (`0x460720`, at `0x472CAC` and `0x4751ED`) (**confirmed** by code).
`0x473C48` (`48 49 4A 5D 5E 6D 6E`) also calls `ConstructVar` unconditionally on its first string (`0x473C72`), and on its second string when `+` appears (`0x473CF1`, `0x473D02`), replacing `+Var(NAME)` before looking up the outer variable.
`ConstructVar` (`0x460720`) scans left-to-right for `+` (`0x460743`, `0x460971`) and tests the next four bytes against `VAR(` case-insensitively (`0x85AA60` at `0x46077F`) (**confirmed** by code).
For a `+Var(NAME)` whose variable is found in `[0xAB44D0..0xAB44D4]` (`0x859690` at `0x4607FC`, exact length at `0x46081E`), it formats the signed 32-bit integer in base 10 via `_itoa` (`0x854059` at `0x4608D1`: `0` as `"0"`, negative values as `"-N"`), zeroes the spare bytes and shifts any suffix left (`0x460858`–`0x46090C`).
When `NAME` has never been set, it deletes the entire `+Var(NAME)` span (`0x460851`–`0x460897`, `0x460911`–`0x46092A`), expanding to the empty string `""` rather than `"0"`.
A bare `+` without `VAR(` after it strips only the `+` itself (`0x46092C`–`0x46095B`), which joins literal suffixes such as `+_+Var(…)`, while a `+Var(` with no closing `)` jumps back to the `+` search without advancing (`0x4607A3`), looping indefinitely on malformed input.
So a function's name of `CallFunktion`, a dialogue's of `Popup`, a button's function and a text's key are built so: the gravestones' `setvar_*` sets `GNr` and `GTO` and calls `grabsteintake` (or sets `GNr2` and calls `grabsteintake_2`), which tests `grabstein_dialog_+Var(GNr)` (or `GNr2`) and opens `grabsteintext` (whose text is `GRAB_+Var(GNr)`), `grabsteintext2` or `grabsteintext_+Var(GTO)`.
Its `grab_ok` opens `grabsteintext_+Var(GTO)` (`GTO < 5`), spawns a random item (`GTO == 5`), or calls `grab_+Var(GNr)` (`grab_11` and the others).
Each Ancaria tree calls 8 such names 97 times, each Underworld tree `grab_uw_+Var(GNr_uw)`.

**Variable references.**
`FUN_00453970` reads the bytes `9F EF BE ED FE` followed by a name string and looks the name up in the variable vector at `this+0x7550` (entries of 0x24 bytes: `char name[32]`, `i32 value`).
It moves the cursor past the name whether or not the name is found.

- If the name is not found, the handler of tag 0x1F reads 4 more bytes as the number.
  The data relies on every reference resolving (**hypothesis**: the script defines its variables before using them).
- The handler of tag 0x9F reads 4 bytes at the tag itself when the reference does not resolve.

**Named integer operands (`0x0B`, `0x38`, `0x5F`).**
When the `i32` after tag `0x0B`, `0x38` or `0x5F` equals `0xFFED2979` (`-0x12D687`), `0x47487C`–`0x4749A7` initializes `this+0xA860` to 0 and reads a NUL-terminated variable name immediately following.
It scans `this+0x7550..0x7554` (`0x24`-byte variable entries, case-insensitive via `0x859690` with an exact-length match and no `ConstructVar` `+Var(…)` expansion) and copies `entry+0x20` (`i32`) into `this+0xA860`, leaving 0 when the variable is unset.
Across all 20 trees, 60 operands carry the `0xFFED2979` sentinel, all on `AddGold` (18) tag `0x0B` (none on `0x38`, `0x5F`, or any other record type): `belohnung203` (`RG0203aGold`, 11 trees), `verkaufe_whiskey` (`Belohnung_Whiskey`, 20 trees × 2 branches = 40) and `Exit65` (`HQ65Gold`, 9 campaign trees).

**Truncated operands.**
A payload that runs past the record end is read from whatever follows the record in the copy buffer.
In the release, 11 records of type 50 (`TriggerPatch`) end with tag 0x2A and no payload; each names `chestTrigger`, one in the `StartCode.bin` of each of the 9 Underworld trees and of both multiplayer trees.
The handler of 0x2A reads 12 bytes past the record.

**A creature's place.**
A position's name that begins with `CPOS:` the reader resolves as it reads the record (`0x474222`, `0x474295`), case aside.
`CPOS:hero` takes the local player's hero's world coordinates (`+0x1C`, `+0x20`, in world units, 53.66563 per cell) and floor (`+0x24`), which `0x45FF80` moves, for a hero on the ground, to a free point about it where another object stands on it or no way leads there.
`CPOS:RES:<key>` takes the world coordinates and floor of the creature that the scripts' map of names holds for that key (`0x464BD0`), and another `CPOS:` name an object's; a creature gone leaves the position as it was.
In the Seraphim's tree 774 records of `CreateNPC` and `CreateObj` are placed so, 654 in the quests' functions.
The free point is sought only where another object stands first in the hero's cell (`0x634AF0`'s `+8` not the hero) or no straight way leads to it (`0x4FCC80`): twelve points 60 from the hero, every 30 degrees from 0 (`0x45FF80`, the floats `0x890DC4` and `0x890DC8`, **confirmed** by code).
So the hero's own point is taken where the hero stands first in its cell, and a grave's undead stands on the hero (docs/re/fight.md, "Melee: the AI's state 4": its step back from there goes nowhere and it strikes).
The point asked is tested first, then the twelve in the order of their angles from 0, each the hero's `+0x1C` and `+0x20` plus 60 times the cosine and the sine, truncated (**confirmed** by code).
The first is taken whose cell holds no object or the hero first and to which a straight way leads; none taken, the hero's own point; a hero on a floor (`+0x24` not 0) keeps its own with no test.
A container's raised creature asks for a point of two of `FillChest`'s values (docs/re/containers.md, "The contents"), which no test passes, and so takes the first free one about the hero.

**`DefPos` as a record's cell.**
Any other name in a cell's field (`0x04`, `0x0C`, `0x0D`) is looked up in `0x472BC0` in the `DefPos` list (`+0x334`, entries of 100 bytes, the name at `+4`, the four numbers at `+0x44` to `+0x50`, `0x474483`; **confirmed** by code).
Its third number is a radius in cells: where it is above 0, the reader draws up to 10 cells about the place, x and then y each `rand() % (2r + 1) − r` from it (`0x474528` to `0x47463A`, the C library's `rand()` `0x849B40`), and keeps the first that `0x472AF0` finds free, else the tenth.
`0x472AF0` refuses a cell whose byte `+0x1E` has bit 0 or 3, whose `+0x1F` low nibble is 1 or 2 (a mass, a wall or water), or whose objects hold one of the kinds 2, 3 or `0x20` of `items.pak +0x2E` (**hypothesis**: the creatures), and takes a cell of no sector for free; fetching the cell loads its sector (`0x634AF0`, `0x634340`, `0x637790`).
Its fourth number is the level (`+0xA868`), 0 where it is below 0.
`CreateNPC` draws its heading first (`rand() % 361`, `0x482671`), then reads the place; its creature stands at the cell drawn and takes it for its home (`+0x2B9`, `0x4833EF`), and a sector's load puts its objects again at their own places with no draw (`0x637AF0`).
With radius 0, `0x472AF0` is not called, and `CreateNPC` (`0x482510`, via `sdk_CREATE` `0x5FBA40` and `0x5FCCB0`) places the creature at that cell without testing `0x4EBCA0`, lifting floor 0 only when the cell belongs to a building with ground flag bit 0 (docs/re/movement.md, "Changing layers").
So the start's soldiers of `posSoldatenDMG` (1321, 2254, radius 6) stand on different cells about it at each new game (**seen**: docs/re/evidence/netscript.md, "Radius draw of posSoldatenDMG soldiers").
Of the Seraphim's 1,908 places 139 have a radius (up to 20), named by 1,887 `CreateNPC`s, 10 `Teleport`s and 3 `NPC_Goto`s; 195 have a fourth number above 0.
17 of the Seraphim's 1,311 `MouseEvent`s name a `DefPos` place, among them quest 61's four elements (`posElementLuft1` and the others).

## Keyword resolvers of the compiler

The script compiler built into the client maps keywords to record types in five functions.
Each function fills two parallel stack arrays: names ending in a null pointer, and codes.
It compares the token with each name through `0x451AD0` and returns `codes[i]`.

| Function | Names → codes | Keywords |
|---|---|---|
| `0x451BE0` | `esp+0x0C` → `esp+0x104` | 61 statements (`AddExp` … `MachVersteck`) |
| `0x452370` | `esp+0x14` → `esp+0x108` | 60 statements (`CreateNPC` … `GiveSkill`, `IF`, `ELSE`) |
| `0x452130` | `esp+0x0C` → `esp+0x2C` | 7 quest directives: `MaxOffen:` 27, `Delay:` 28, `Rettungsmission:` 29, `ToDoBloecke:` 30, `Schatzsuche:` 34, `Toete_NPC` 101, `Begleite` 102 |
| `0x452200` | `esp+0x0C` → `esp+0x28` | 6 quest sections: `Text:` 26, `Dialog:` 31, `Belohnungen:` 32, `HideTmpToDo:` 33, `SolveTime:` 122, `Strafen:` 123 |
| `0x4522C0` | `esp+0x0C` → `esp+0x1C` | 3 dialog commands: `ExitDlg` 43, `DelDlg` 44, `ToBegin` 111 |

**Coverage.**
Together the five resolvers hold 137 keyword entries naming 135 of the 141 types (**confirmed** by code).
Two types have two keywords: `DelNPC` and `DelOBJ` both compile to 55 (`0x452370`), and `Text` (`0x452370`) and `Text:` (`0x452200`) both compile to 26.
Types 0, 39, 40, 41, 42 and 47 have no keyword: the compiler emits them itself.
Types 39–42 occur in the release.

## Operand signatures

The tags each record type carries, over the 2,203,278 records of the 20 trees: the 30 commonest types, which hold 88.3 % of the records, with the number of distinct tag sequences and the two commonest (`-` for none, the count in brackets).
Types 40 and 41 are no tag streams ("Record walker `FUN_00475680`" above); type 39 is a tag stream (`01 0B`, "Base triggers" below).
What the tags mean in each type is told where the type is read, in the sections below; `CreateNPC` is read in docs/02 §7.3.

| Type | Name | Records | Sequences | Commonest |
|---|---|---|---|---|
| 115 | MakeGroup | 455,240 | 38 | `02 02 87 88 89 (90060)`; `02 02 02 87 88 89 (70660)` |
| 100 | SpawnValues | 229,960 | 1 | `0b 0b 0b (229960)` |
| 8 | CreateObj | 170,401 | 78 | `01 02 04 20 7e (91447)`; `01 02 29 04 20 (22640)` |
| 51 | FillSector | 106,180 | 8 | `36 35 19 (34480)`; `36 34 35 33 19 19 19 19 (28500)` |
| 1 | CreateNPC | 99,560 | 577 | `01 02 2b 04 20 (12320)`; `01 02 42 04 20 (11480)` |
| 50 | TriggerPatch | 77,586 | 6 | `01 2a (68395)`; `01 2a 2a (7931)` |
| 67 | SetVar | 67,037 | 2 | `01 0b (56593)`; `01 01 (10444)` |
| 48 | CreateTrigger | 64,890 | 3 | `01 28 27 (63333)`; `01 28 2c (1337)` |
| 66 | ELSEIF | 60,624 | 57 | `7d (14256)`; `48 (12366)` |
| 26 | Text | 51,253 | 2 | `1e (40473)`; `7c 1e (10780)` |
| 53 | QuestBook | 51,041 | 2 | `0b 0b 01 (51030)`; `0b 0b (11)` |
| 108 | AddPoolPos | 45,231 | 2 | `01 0b 0b (44682)`; `01 0b 0b 0b (549)` |
| 60 | SetButton | 40,307 | 1 | `01 01 (40307)` |
| 23 | DefPos | 38,774 | 4 | `01 0b 0b (29590)`; `01 01 (3132)` |
| 78 | FillChest | 37,329 | 5 | `53 (36556)`; `02 (585)` |
| 94 | MouseEvent | 35,208 | 16 | `1e 04 41 10 (26306)`; `1e 04 0c 0d 41 10 (3459)` |
| 3 | SetNPCState | 33,167 | 186 | `01 09 (6895)`; `01 0a (3980)` |
| 58 | IF | 31,463 | 50 | `48 (6422)`; `49 (5111)` |
| 59 | ELSE | 31,256 | 2 | `- (31245)`; `4a 12 11 01 (11)` |
| 62 | NOP | 29,734 | 1 | `- (29734)` |
| 22 | CallFunktion | 28,551 | 3 | `01 (27835)`; `01 01 (705)` |
| 63 | QuestKompassPos | 23,606 | 5 | `01 0b (10876)`; `0b 0b 0b (9786)` |
| 114 | Waffenpool | 18,120 | 1 | `0b 02 (18120)` |
| 86 | SetIcon | 18,082 | 2 | `01 0b (15738)`; `0b (2344)` |
| 64 | QuestKompassObj | 17,564 | 2 | `01 0b (15794)`; `01 (1770)` |
| 20 | TriggerQuest | 16,978 | 1 | `0b (16978)` |
| 118 | SetClientVars | 16,830 | 2 | `0b 0b (10494)`; `0b 0b 0b (6336)` |
| 31 | Dialog | 16,830 | 1 | `1c 16 (16830)` |
| 122 | SolveTime | 16,830 | 1 | `1c 38 (16830)` |
| 32 | Belohnungen | 16,830 | 1 | `1c 0b 0b (16830)` |

## The tree's load and its tables

**Confirmed** by code unless marked otherwise.

- The tree's loader (`0x46F9B0`, a `__thiscall` on the script manager `0xAACF80`) runs for a new game (`cEngine_ctor`, `0x60C2DC`) and for a saved game's load (`sdk_SAVELOAD_SERIAL`, `0x4676B7`).
- It opens the tree's `StartCode.bin`, `FunkCode.bin`, `QuestCode.bin` and `QuestPoolCode.bin`, and empties the `DefPos` places (`+0x334`) and the dialogues' table (`+0x755C`).
- Before any record runs it fills three tables: the `DefPos` places (100-byte entries), the dialogues' table (80-byte entries) and the `TriggerPatch`es' cells (`0xAB7820`, 76-byte entries of the cell and the trigger's name).
- It takes the three from the tree's cache `DefPos.bin` where that file opens, begins with `0x4D2` and holds more than 9 cells (`0x46FC5C`, `0x46FE71` to `0x46FF68`, the cells' count tested at `0x46FF20`; docs/02 §7.1).
- Where the file opens without them, it reads `StartCode.bin` and then `FunkCode.bin` through, every record whatever the flow, the walker's flag `+0x14` set (`0x45F220`, called from `0x46FC8A` to `0x46FCC5`), and writes the cache anew (`0x46FCD4`).
  That pass keeps a `DefPos` (23) as the walker's handler keeps it (`0x478780`), appends a type 40 to the dialogues' table (the first twice with the first copy's `+0` dword and name cleared), and keeps each cell of a `TriggerPatch` (50) with its trigger's name (`0x496F20`, its flag 1).
  It passes over every other record.
- The pass reads each of the two files from its start to its end in its bytes' order (`0x46FC74` to `0x46FCC5`, their handles at the manager's `+0` and `+4`), and neither `QuestCode.bin` (`+8`) nor `QuestPoolCode.bin` (`+0xC`).
  Neither of those holds a `DefPos` in any of the 20 trees (**confirmed** on the data).
  `Vectoren.bin` lists the function blocks of `FunkCode.bin` in that order, each beginning where the one before it ends, in each of the 20 trees (**confirmed** on the data; docs/02 §7.1), so that the pass meets the functions in the table's order.
- A `DefPos` of two names takes in the pass its second name's place as the pass has kept it so far, and keeps nothing where the pass has not met that name yet ("Spawns and markers" below).
  In the release each of the 3,132 such records meets its second name already kept, and none is the last definition of its first name: the start defines each of a tree's 76 first names, and a later function defines it last, every such definition with the numbers (0, 0) (**confirmed** on the data).
- No `DefPos` of the 20 trees takes a number from a variable (a `0x0B` by a name), so that the pass's table depends on nothing that a game has run (**confirmed** on the data).
- **Confirmed** on 10 `0x4D2` caches (the 8 Ancaria class trees, and the Daemon's and Dwarf's of the Underworld): a replay of the pass over the files matches every entry's name, four numbers and order.
- Where the file does not open (`0x46FC3E`), the loader neither reads the scripts so nor writes a cache, and the tables fill only as the records run.
  The GOG installation holds the 20 trees' files (docs/02 §7.1), so that its every load fills them first.
- A new game then runs the start through (`0x470AC0` to `0x470B0D`, the flag `+0x14` set), its walker's type 40 appending each entry again after the load's ("Record walker `FUN_00475680`"), so that after the start each of the start's entries stands in the table twice, the load's copy first.
- The records that look a dialogue up by its name take the table's first entry of that name: `CreateNPC`'s `0x09` (`0x482B0C`), `SetNPCState`'s (`0x48C0DA`), `SetRgnDialog`'s (`0x465280`) and `SetGroupState`'s.
  So each finds the load's copy, whether the name's type-40 record stands before or after it in the start's flow, and the start's n-th type-40 record is the index n.
  **Seen**: the Dwarf's table held 1,020 entries as the start began, 1,974 as quest 1's `QIS_OnEnter1` gave the captain `res:17085` the index 956 of `dlg_HQDWARF_Romata03`, a record the start had not reached, and 2,039 after the start (docs/re/evidence/netscript.md, "The Dwarf's captain given his dialogue before its entry").
- A `DefPos` likewise names its place from the load on, wherever it stands: in the start after a record that names it, or in a function that has not run.
  A name defined more than once holds, after the load, its last definition in the files' order, the functions' after the start's, until a run of a `DefPos` of it defines it again.
  No cell's operand (`0x04`, `0x0C`, `0x0D`) of the 20 starts' flows names a place before the flow defines it, but functions do (**confirmed** on the data).
  In each of the 9 Ancaria campaign trees 483 names are defined by functions alone, and 162 of them are named by 517 records of other functions (519 in the Mage's), as quest 2002's `monster2_2002` names `pos_arena2002_1`, which `Region20Init` defines.
  In each of the 9 Underworld trees they are 16 and 6 (51 records), quest 6001's places of `Region26Enter`, and in the two multiplayer trees 447 and 138 (465 records).
- The start's own `DefPos`s give each place the value that the load gave it: of every name that a start defines, the last definition in the files holds the start's last numbers, and the names that a start defines twice (`tpstart_dun2_rg1` in each tree, `tptarget_g_01` in two) it defines outside any branch, the last as the files hold it (**confirmed** on the data).

**Through a save.**

- A save keeps the whole `DefPos` list in its scripts' part (`sdk_SAVELOAD_SERIAL`, `0x465690`; its count and its 100-byte entries, `0x46616F` to `0x4661BB`; docs/re/saves.md, "The file").
- The load runs the tree's loader first (`0x4676B7`), which empties the list and fills it from the files as above, and reads the saved list after it (its count at `0x4686B9`, its entries at `0x468765`).
- Of the saved entries it gives back only those whose names begin with `POOL_` or `LOC_RG`, case aside (`_strnicmp`, `0x85AA60`, the strings at `0x94E3E8` and `0x94E3E0`), and those whose first number, the x (`+0x44`), is 0; it drops the others (`0x468793` to `0x4688EF`).
- Each entry given back replaces the place of its name, case aside (`_stricmp`, `0x859690`), or is appended where the files define none.
- So after a load a place holds its last definition in the files, but for those names, which hold what the saved game's runs gave them: the 440 names of `LOC_RG` of each Ancaria campaign tree, the 76 dungeons' targets `LOC_RG<n>_DUNGEONZIEL<k>` among them (no tree defines a name of `POOL_`), and any place that a run set to the x 0.
- In the release a run gives a place other numbers than its last definition in the files, and a load so turns it back, for 13 names of each Ancaria campaign tree and 1 of each of the other 11 trees (**confirmed** on the data):
  - `pos_UW12_Start`, which `QIS_OnSetUp9512` sets by its roll to one of four cells and which only the demon's `CreateNPC` after the roll names (9512 in "Spawns and markers" below);
  - 12 places of the tutorial, `Tutorial_Kiste1` and the others, which `Positionenset_Tutorial`, called by the start, defines by the hero's class: the files' last definition of each is that of the last class's branch that defines it, the Daemon's for 10 of them.
- After a load a hero of another class finds those 12 at another class's cells, where `Dialog:Hilfetext` and `TT_KEINEMEHR` take the tutorial's base triggers away by them, the triggers' boxes having come back with their sectors (docs/re/saves.md, "The file") (**hypothesis**: by the code, not seen).
  `DelBaseTrigger` with corners looks only in the sector of the lower corner and its eight neighbours ("Base triggers" below): the Seraphim's chest box, (3233, 2510) to (3234, 2513) in the sector 50,39, lies five sectors west of the Daemon's corners in 55,38, so that the trigger would stay and its help show again at each entry into the box.

## Quests

**Confirmed** by code unless marked.

- The quests are records of 0x124 bytes in a vector at `0xAABF18` (index 0 unused), the first u32 the quest's number.
  As it loads a tree (`0x465690`), the client finds each quest's section functions by name in the function table (`0xAAB708`, entries of 0x54 bytes: the name, `+0x40` the offset, `+0x44` the size, `+0x48` the owning quest, `+0x50` done; `0x460590` finds one).
  It keeps their indices at `+0x10C` `QIS_Trigger<n>`, `+0x110` `QIS_OnEnter<n>`, `+0x114` `QIS_OnSetUp<n>`, `+0x118` `QIS_OnExit<n>` and `+0x11C` `QIS_OnLose<n>` (the compiler `0x45A370` names a quest's sections so).
  `+0x120` holds the quest's flags: 1 set up, 4 entered, 2 finished, 8 while it is set up.
- `0x46BA90` runs a function by its index: none for the index 0, −1 or one out of range, nor for a function whose quest is not set up; it answers whether the body ran to its end, so an empty body runs through.
- `SetUpQuest` (21, `0x48F7F0`, `0x46DB20`) sets a quest up once: the flags 1 and 8, its `OnSetUp`, its trigger (the answer ignored), then the flag 8 off; it does not enter it.
- `TriggerQuest` (20, `0x48F030`) needs the flag 1, runs the quest's trigger, and if that runs through enters the quest (`0x46C160`): unless the flag 4 is set, a quest log entry, the flag 4, then the quest's `OnEnter`.
  The `OnEnter` runs within the record, the runner (`0x46BA90`) called last in `0x46C160`, so that a start's `TriggerQuest` runs the quest's records among the start's own, before the start's next record; nothing of it is deferred.
- `ExitQuest` (15) and `LoseQuest` (54) (`0x48EE20`, `0x46CBE0`) need the flag 4 and not 2, run `OnExit` or `OnLose`, and set the flag 2; `UnTriggerQuest` (77, `0x48E600`) takes the flag 4 off and the log entry out.
  The record walker hands `0x48EE20` the running function's quest (its entry's `+0x48`, from `0x46BA90`), and `ExitQuest` and `LoseQuest` share it, the second with a flag of the loss.
  Each of its operands names a quest by its number (`0x0B`) or its name (`0x01`, case aside) in the quests' vector, and where the record has none, or none of them is found at an index other than 0, it ends the running function's quest instead.
  So the scripts' common `ExitQuest` and `LoseQuest` of no operand (about 5,200 and 3,250 across the 20 trees, against 2,700 and 4,800 of a number, none of a name) end the quest of the function they stand in.
- A new game runs its tree's start script through, record by record, once the tree's load has filled its tables ("The tree's load and its tables" above; `0x46F9B0`, `0x470AC0`, from `0x60C2DC`); a saved game's load does not.
  The Seraphim's start script sets quest 1 up and triggers it at once, and its `QIS_Trigger1` is empty: the world starts with quest 1 entered and its `QIS_OnEnter1` run, which creates the novice (`CreateNPC`, creature 679, at the `DefPos` `novizin1`) and sends her to the chapel's benches (`NPC_Goto` to (3237, 2514, 0)).
  The other heroes' start scripts trigger a quest 1 of their own the same way, but the Daemon's, which triggers none itself: its quest 1's `QIS_OnSetUp1` triggers quest 1 as the start sets it up, so that the Daemon's world starts with quest 1 entered too (**confirmed** on the data).
  The Underworld trees' start scripts trigger none.
- `NPC_Goto` (72, `0x49E210`) takes the NPC's name, then a cell (`0x04`, through `0x6224B0`) or raw coordinates (`0x20`), and an optional flag (`0x66`): it does not move the creature, but posts it an event of walking there (a `cEvent_creature`, id 4), starting a motion first; `Teleport` (46, `0x491D40`) places the creature at once.
  Tag `0x20` (`0x49E2EE`–`0x49E30C`) copies `(world_x, world_y, floor)` directly without converting from cells or remapping `floor == 0` to `-1`, whereas `0x04` converts cells by `__ftol((cell + 0.5) * 53.66563)` and maps `floor <= 0` to `-1` (`0x49E30E`–`0x49E37A`); 0 of the 20 trees' 2,272 `NPC_Goto` records carry `0x20`.
  A creature of `+0x200` bit `0x10` drops that event; under the anim mode the record queues a walk that writes the order itself, which such a creature takes (docs/re/ai.md, "The bit `0x10` of `+0x200`"; "The anim mode and the creatures' queues" below).
- `QuestKompassObj` (64, `0x49AC80`) and `QuestKompassPos` (63, `0x49A4B0`) point a quest's compass at a named object or a cell: the compass's markers on the bar, the quest log and the map read them (docs/re/interface.md, "The markers").

## Variables and groups

**Confirmed** by code unless marked.

- The scripts' variables are a vector of the interpreter (`+0x7550`, entries of 0x24 bytes), found by name without regard to case (`0x859690`) and of equal length.
- `SetVarBit` (68, `0x49B840`) ORs `1 << (n mod 32)` into the variable for each `0x0B`, bits counted from 0; a missing variable is created with the mask.
  Its first `0x01` is the variable, or `HeroQBit` to set a hero's quest bit of the difficulty (`0x424DA0`).
  A second `0x01` beginning with `res` (3 bytes, case aside, `0x94F510`) names a creature (the `HERO` test at `0x94DA74` inside that branch is unreachable), else a variable whose value's bit it ORs in too (**confirmed** by code).
  Under the anim bit, with a creature found, the variable existing and a bit, it queues the kind 7 for that creature with the variable's index and the bit, and changes nothing at once; `HeroQBit` sets the hero's quest bit instead.
  No `SetVarBit` or `UnsetVarBit` of the 20 trees names a creature (across the 20 trees: 15,780 `SetVarBit`s, 40 of them under the anim mode, and 1,934 `UnsetVarBit`s, each of one name), so the kinds 7 and 8 never queue and every `SetVarBit` and `UnsetVarBit` changes its variable at once.
- `UnsetVarBit` (69, `0x49C160`) clears the bit of its last `0x0B`, and does nothing to a missing variable; for `HeroQBit` (case aside) it clears the hero's quest bit instead (`0x49C380`–`0x49C3BF`; docs/re/saves.md, "The hero's quest bits").
- `IncVar` (75, `0x49C930`) adds the last `0x0B`, or a named variable's value, keeping the old value where the sum is smaller (a negative increment, an overflow); a missing variable is created with the increment.
- `DecVar` (76, `0x49CEC0`) subtracts the last `0x0B` or a named variable's value (default 1), clamping below 0 to 0, and creates a missing variable at 0 (**confirmed** by code).
- All four of `SetVar` (`0x49B441`), `IncVar` (`0x49CAB8`, `0x49CAC1`), `DecVar` (`0x49D04E`) and `RndVar` (`0x49D64D`) invert their `_strnicmp(name, "atmo_rg", 7)` branch (**confirmed** by code).
  Names starting with `atmo_rg` skip `+0x7750`, while every other name parses `atoi(name + 7)` clamped to `0..149` and writes or updates one of the 150 counters at `+0x7750`.
- The `IF` operands (`0x4987B0`): `0x48` holds where the variable exists and equals the number, `0x49` where the bit is set and `0x4A` where it is clear, both false for a missing variable.
  For `0x48` alone, a name starting with `LOC_RG` (6 bytes, case aside, `0x85AA60` at `0x49911E`) scans `+0x334` (`DefPos`, `+0x00` equal to 0, exact-length case-insensitive match at `+0x04`) and compares only `+0x44` (`x`) against the number (`0x4991BD`–`0x4991DB`).
  When that `LOC_RG` name is absent from `+0x334`, `0x48` answers true (`0x49914F`, `0x4991B8`).
  `0x47`, `0x49`, `0x4A`, `0x6D` and `0x6E` have no `LOC_RG` branch and scan `+0x7550` directly (`0x498CD3`, `0x4992A3`, `0x4993A0`, `0x498F6A`, `0x499045`).
- The `IF` and `ELSEIF` operand `0x93` (compiler keyword `HasGold:` at `0x94D668`, resolved in `0x454420` at `0x454626`–`0x454640`) reads a `u16` threshold zero-extended to `u32` in `this+0xA880` (`0x473A58`–`0x473A81`) and tests the local hero's gold (`0x4987B0`, `0x498C3C`–`0x498C83`, fail exits `0x499956`–`0x4999A1`).
  It fetches the local hero via `0x603E30` (failing when null) and compares the unsigned 32-bit gold field `*(u32*)(hero + 0x3EE)` (`cInventory + 0x46` with `cInventory` at `hero + 0x3A8`, clamped by `0x57FD80` to `0..0x7FFFFFFE`) against `this+0xA880`, failing on `<` and passing on `>=`.
  Because `0x4987B0` loops over every operand in the record and returns 0 on the first failure, repeated `0x93` operands in one `IF` or `ELSEIF` must all hold (no record in the 20 trees repeats `0x93`).
  Because the operand is `u16`, script thresholds above 65,535 wrap modulo 65,536 in the shipped bytecode: `trigger5001` and `btn_FinishLose9520` test `34464` (`100000 mod 65536`) before deducting `100000` gold via `AddGold`.
  Across all 20 trees, `0x93` occurs 280 times (102 in `IF`, 178 in `ELSEIF`, none in other record types) across 9 functions:
  - `belohnung203` (11 trees): `500`;
  - `Whiskeylieferant` (11): `800`;
  - `onenter2303` (11): `1000`;
  - `Dialog:DlgHure56` (9): `50`, `100`, `25`, `250`;
  - `trigger5001` (20): `34464`;
  - `rghs_goodie1_offen` (11): `800`;
  - `Dialog:dlg_UW14_AUFTRAG` (20): `1`;
  - `btn_Instrumente9515` (20): `3000`;
  - `btn_FinishLose9520` (20): `34464`, `50000`, `10000`, `5000`, `1000`, `500`, `100`.
- The groups of creatures are one map of the global interpreter (`0xAACF80`, `+0x7510`), keyed by the group's number alone, each a list of object ids: no quest, area or function enters the key.
  `CreateNPC`'s `0x11` adds the creature to its number's group (`0x4A9EF0`) and keeps the number in the creature (`+0x249`); a destroyed creature leaves its group (`0x463A70`).
  During an `Enter`, creatures of some types also join a group keyed `0xFFFF0000` with the creature's word `+0x18` (**hypothesis**: its sector), which never meets the scripts' numbers.
- `GroupIsDead` (24, `0x48C860`) answers alive at the first member that lives (`0x549080`) and lacks `+0x1F4` bit `0x2000000`, wherever it stands, and takes the others out of the group.
- `SetGroupState` (73, `0x49E760`) takes out of the group the members of `+0x14` bit `0x10`; with `0x51` it makes an object of type `0x30C` (780, `FX_PUZZLE_SOLVED`) at each other creature's place, posts it the FX event `0xC` and destroys the creature where it lives, wherever it is ("`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`" below).
- `GroupGoto` (74, `0x49FC50`) walks or teleports each creature in a group from the same map ("`GroupGoto`" below).
- `Attack` (92, `0x4A2B40`) looks both of its groups up in the same map.

Not read: when the map of groups is emptied, and whether a save keeps it.
Destroying a creature runs no death's function ("The deaths' functions" below).

## Base triggers

**Confirmed** by code unless marked otherwise.

- `SetBaseTrigger` (4, `0x4819A0`) takes the trigger's name (`01`), a corner (`0C`, or `04` in 6 records: a cell or a `DefPos` name, the cell's third number the layer, a place's fourth, 0 to 16 else 0; "`DefPos` as a record's cell" above) and the other corner (`0D`), a box of one cell without it; the corners are ordered.
  Each `0C` or `04` puts the first corner anew, and the other corner, where no `0D` gives it, is the first of them (**confirmed** by code): the 22 records that give two `DefPos` names under `0C`, the exit of each tree's second dungeon (`teleportTrigger12_rg1`, 4824..4825,387, to 3180,2673), make a box of the two.
  `0x63C970` splits the box at the sectors' edges and appends each part to its sector's list (`+0x204`, entries of 0x4C bytes: `x0`, `y0`, the layer, `x1` and `y1` as `u16`, the name from `+0xC`; `0x622E80`).
- `DelBaseTrigger` (5, `0x4817F0`) with the name alone takes that name's boxes out of every sector, and with corners out of the sector of the lower corner and its eight neighbours (`0x63CB10`); each box goes as the sector's last box is moved into its place, the names compared without regard to case (`0x622FA0`).
- The trigger of a cell (`0x6230C0`) is the first box of the cell's sector that holds it on its layer, the layers 0 and 1 counted as 0.
- Type 39 (`0x4918B0`), which has no keyword, names a trigger (`01`) and the index of a function (`0B`), which it adds to the cache of the triggers' functions (`0xAB44AC`, `0x4636C0`), sent to the clients in a game of the network.
  The start script of every tree holds them, 656 in the Seraphim's; in each of the 20 trees each name they give has the one function `OMO<quest><name>` (the compiler's `OMO%d%s`, `0x45C192`), whatever the case, two of them where the function's name is written twice (`rg24g3_start` of the Seraphim's).
- As a creature's cell changes in its update (`0x5941A0`, at `0x597E2C`) and it is the local player's hero, or a horse whose rider it is, the trigger of its new cell and layer runs.
  Each function of the cache's entry of its name runs in order, the quests' hook `0x471790` called with the event 5 first for a function of a quest, then the function by the runner `0x46BA90`, which runs a function of a quest only while the quest is set up.
  A name without an entry runs `OMO-1<name>`, and without that a function `OMO`, which no tree defines.
  **Seen**: walking onto a trigger cell runs its function while teleporting onto it runs none (docs/re/evidence/netscript.md, "Base trigger fires on walk and not on teleport").
- `Teleport` (46, `0x491D40`) takes the creature (`01`; `hero`, or none, the local player's hero), a heading (`03`), and a cell (`04`, `0C` or `0D`: a cell or a `DefPos` name, the cell's third number the layer, a place's fourth) or a world point (`20`).
  Tag `0x20` (`0x491E3B`–`0x491E75`) converts `(world_x, world_y)` to cells via `__ftol(coord / 53.66563 + 0.5)` (`0x890DC0`, `0x890670`) and keeps `floor` verbatim; 0 of the 20 trees' 11,197 `Teleport` records carry `0x20`.
  `sdk_ENGINE_TP` (`0x54D9D0`) puts it there; where that fails, it tries 15 cells at random within 3 cells on the layer, then 25 within 6 on the layer and the two above it; then it sets the creature's flag `0x40000000` and turns it to the heading.
  A mounted hero's branch is in "Order traps" below.
- The first step of the local hero, or of the horse he rides, after a teleport or a change of building or layer, where the step's cell's trigger has a key in the cache, is refused and the walker stopped, nothing run (`0x593CE0`, the flag `0x40000000`; docs/re/movement.md, "The first step after a placement").

The quests' hook's event 5 is a base trigger's, called once for each of the hero's followers (the hero's list at `+0x39C`) with the function's quest, and it serves the dynamic quests alone ("The hook and the end" below).

`0x491D40` turns the creature to the record's heading (`03`) through `0x44DDC0` as it lands, where the record gives one not below 0; a record without one leaves it facing as it faced.
**Seen**: `OMO-1tpreinR07_MH_1` lands the Seraphim facing heading 135 (docs/re/evidence/netscript.md, "Teleport heading on OMO-1tpreinR07_MH_1").
In the Seraphim's tree the base triggers' `Teleport`s take the hero into the caves and the dungeons by their entrances and out by their exits: into 2.3 by 3047,2892 to 4086,83 and out by 4083,83 to 3042,2892.

## Quick-travel portals (`Teleporter`, `EE_USEPORTAL`)

**Confirmed** by code and on the 20 trees unless marked otherwise.

- **`Teleporter` (record type 130).**
  The walker's jump table `0x4784C0` entry 130 (`0x4786C8`) jumps to `0x475D37`, which calls `0x4AE040`.
  `0x4AE040` initializes `idx = −1` and loops `0x472BC0`: for each tag `0x0B` it reads `idx` from `this + 0xA860`, sets `mask = 1u << (idx & 0x1F)`, logs `cInterpretSQW::Teleporter(hex=%x)`, and calls `0x55D0C0(mask, 1)` on the local hero (`0x603E30`).
  It then calls `0x54E6D0(1, 0)` on the local hero to stop movement and reads the hero's portal bitmask at `+0x578`.
  For `0 <= idx < 14` it posts `cEventUI2` (`0x39`, kind 2, mode 5, `param[4] = bitmask`) to `DEFAULT_BUSYDLG`; for `idx >= 14` it posts mode 6 instead (docs/re/menus.md, "Portal selection (modes 5 and 6)").
  For `idx < 0` (omitted or negative `0x0B`) it posts no UI event, though a negative `0x0B` still sets `1u << (idx & 0x1F)` in `+0x578`.
- **The hero bitmask (`cCreature + 0x578`, `u32`).**
  `cCreature`'s constructor (`0x52DE40`) zeroes `+0x578`, and `0x55D0C0(mask, notify)` is its sole mutator.
  `0x55D0C0` ORs `mask` into `+0x578` and, in multiplayer (`0x182EBEC != 0`) when the hero is locally owned and `notify != 0`, broadcasts network event `0x131` with `(id, bitmask)`.
  Readers are `cCreature::query` (`0x55D260`) case `0x41`, `0x4AE040`, and `0x604690`.
  Full saves persist `+0x578` inside part `0x8E` (docs/re/saves.md, "A creature's record"), and hero exports carry it verbatim in `0xC7` across imports, campaigns, and difficulties (docs/re/underworld.md, "What the hero's file carries").
- **Shipped waypoint scripts.**
  Every Ancaria tree registers 13 waypoints (`0..12`) in `StartCode.bin`; every Underworld tree and multiplayer tree registers both the 7 Underworld waypoints (`14..20`) and the 13 Ancaria waypoints (`0..12`).
  Each waypoint has a `StartCode.bin` triple: type 39 linking `Wegpunkte_*` to `OMO-1Wegpunkte_*`, type 4 (`SetBaseTrigger`) on a single ground cell `(tx, ty, 0)`, and type 97 (`SetMapIcon`) with `kind = 1` and no text.
  Every `OMO-1Wegpunkte_*` function has the same 6-record body: `Teleporter(N)`, `IF` bit `N` of variable `Teleporter_WP` is set, `NOP`, `ELSE`, `CreateObj` of `802` (`FX_STARGATE`, Ancaria) or `1180` (`FX_STARGATE_UW`, Underworld) at `(tx, ty, 0)`, and `SetVarBit` bit `N` of `Teleporter_WP`.
  Only `cheat_tp` (developer function) also emits `Teleporter` records (`0..12`); index `13` and index `27` (`UI_PORTAL_ISLE`, multiplayer islands) occur in no shipped `Teleporter` record.
- **`EE_USEPORTAL` (`cEngine_receiveEvent` `0x618090`, event `0x16`).**
  Clicking an unlocked portal row in `DEFAULT_BUSYDLG` posts engine event `0x16` with `(i16)param_2[2]` as the portal id.
  The switch maps ids `0..27` to ground cells `(x, y)` (ids `21..26` and any out-of-range id map to `(0, 0)`), calls `sdk_ENGINE_TP(x, y, 0, 1)` (`0x54D9D0`) on the local hero, and logs `EE_USEPORTAL id=[%d] to [%d,%d]`.
  Floor is always `0` and heading stays unchanged; travel snaps the camera synchronously with no loading screen, no screen fade, no teleport flash effect, and no travel sound (**seen**, docs/re/evidence/netscript.md, "Quick-travel portals in Ancaria and the Underworld").
  Landing directly on a `Wegpunkte_*` trigger cell does not re-open the dialog because `sdk_ENGINE_TP` sets `+0x14` bit `0x40000000`, suppressing base triggers until the hero steps onto another cell ("Base triggers" above).
- **Followers, summons, mounts, and unmounted horses.**
  Both hired followers (`sdk_HIRE`, `0x54CF70`) and summoned or bound creatures (`0x52E590` at `0x52E824`, `0x52EB90`, `0x530467`) reside in the hero's `+0x39C` list (`0x54B200`).
  `sdk_ENGINE_TP` relocates up to 99 entries of `+0x39C` around the landing cell via `0x4EBF20` (**seen** for a hired follower, docs/re/evidence/netscript.md, "Quick-travel portals in Ancaria and the Underworld").
  When the hero rides a horse (`0x4266F0`) or boat (`1879`) in slot 18 (`+0x1EC`, `+0x14` bit 2 set), `sdk_ENGINE_TP` delegates to the mount (`0x54DBAC`–`0x54DC34`, "Order traps" below).
  None of the 21 destination sectors (`0..20`) is a dungeon in `sectors.keyx` (`0x63D1C0`), so the mount teleports, carries its rider (`+0x200` bit 8), and relocates the rider's `+0x39C` followers via `0x4EBF20` (**seen** for a ridden horse and a hired follower, docs/re/evidence/netscript.md, "Quick-travel portals in Ancaria and the Underworld").
  An unmounted owned horse (`+0x570`) is not in `+0x39C` and stays where left until called (docs/re/horses.md, "The horse's button, the call and the horse left alone").

| Id | Trigger suffix (`Wegpunkte_*`) | Text key (`UI_PORTAL_*`) | Trigger / FX cell | `SetMapIcon` cell | `EE_USEPORTAL` cell |
|---|---|---|---|---|---|
| 0 | `Schoenblick` | `UI_PORTAL_SCHOENBLICK` | (3355, 2457) | (3355, 2457) | (3357, 2459) |
| 1 | `Kernland` | `UI_PORTAL_KERNLAND` | (2642, 3057) | (2643, 3058) | (2642, 3057) |
| 2 | `NördlicheGrenzen` | `UI_PORTAL_NGRENZEN` | (1343, 2239) | (1343, 2239) | (1343, 2239) |
| 3 | `Lindwurmpass` | `UI_PORTAL_LINDWURM` | (2383, 4160) | (2383, 4160) | (2383, 4160) |
| 4 | `westlichenWälder` | `UI_PORTAL_WWALDER` | (1393, 2832) | (1393, 2832) | (1393, 2832) |
| 5 | `WestlichesKernland` | `UI_PORTAL_WKERNLAND` | (1860, 3496) | (1860, 3496) | (1860, 3496) |
| 6 | `OrkHauptstadt` | `UI_PORTAL_CAPITAL_ORC` | (3500, 3590) | (3500, 3590) | (3500, 3590) |
| 7 | `KöniglicheHauptstadt` | `UI_PORTAL_CAPITAL_KING` | (2455, 2010) | (2455, 2010) | (2455, 2010) |
| 8 | `SeraphimKloster` | `UI_PORTAL_SERAKLOSTER` | (1395, 1508) | (1395, 1508) | (1395, 1508) |
| 9 | `östlichesKernland` | `UI_PORTAL_OKERNLAND` | (3132, 2220) | (3132, 2220) | (3132, 2220) |
| 10 | `östlicheMoorgebiete` | `UI_PORTAL_OMOOR` | (3291, 1397) | (3291, 1397) | (3291, 1397) |
| 11 | `MagierEnklave` | `UI_PORTAL_MAGIERENKLAVE` | (4062, 2508) | (4062, 2508) | (4062, 2508) |
| 12 | `ShaddarNur` | `UI_PORTAL_SHADDARNUR` | (4625, 2488) | (4625, 2488) | (4625, 2489) |
| 13, 27 | (none; multiplayer) | `UI_PORTAL_ISLE` | — | — | (3251, 2857) |
| 14 | `Zwergenruinen` | `UI_PORTAL_UW_01` | (1778, 1463) | (1778, 1463) | (1778, 1463) |
| 15 | `Purgatori` | `UI_PORTAL_UW_02` | (1027, 996) | (1027, 996) | (1027, 996) |
| 16 | `NukNukWald` | `UI_PORTAL_UW_03` | (578, 904) | (578, 904) | (578, 904) |
| 17 | `PiratenInsel` | `UI_PORTAL_UW_04` | (3188, 4537) | (3188, 4537) | (3188, 4537) |
| 18 | `Dryadenwald` | `UI_PORTAL_UW_05` | (2098, 552) | (2098, 552) | (2098, 552) |
| 19 | `GratDerHoelle` | `UI_PORTAL_UW_06` | (1234, 263) | (1234, 263) | (1234, 263) |
| 20 | `TalDerTraenen` | `UI_PORTAL_UW_07` | (142, 2257) | (142, 2257) | (142, 2257) |

## `SetHP`

**Confirmed** by code unless marked otherwise.

- `SetHP` (52, the walker's case `0x4758F7`, `0x48E280`) takes a creature's name (its last `01`; `hero`, without regard to case, or none the local player's hero) and a number (its last `0B`), held to 0..100.
- Where the creature's most health is below 1 it is first set to `(level + 1)·100`; its health then becomes `most·n/100`, truncated, and a creature that has health and is not alive (`0x549080`) stops its motion; its byte `+0x4CF` is set (not read).
- So quest 201's horse 18007 (creature 551, `Region2Init`'s `SetHP` of 50) stands at 37 of its 75, and a `SetHP` of 0 leaves a creature without health: the quests kill their targets so (1202's `QIS_OnEnter1202` and its timer).
  Quest 51's `Init51` makes the dying soldier `res:18203` and sets him to 0 at once, and his dialogue holds his body to be spoken to.
- That a creature left without health by a `SetHP` drops nothing as it dies is a **hypothesis**.
- The stop (`0x54E6D0(1, 0)`, **confirmed** by code) does nothing where the creature already stands (the action 0 and the AI's state 0) or its health is below 2; otherwise it starts the standing clip, sets the action 0 of the sub-state 1 and the AI's state 0 of the sub-state 0, and clears `+0x200` bit `0x10`.
  Outside a death function, a `SetHP` above 0 lifts a body where it lies at that share of its most health.
  The rise to full health (`+0x4D4`, with a share of gold lost for a hero, `0x53E460`; docs/re/fight.md, "Health") is the dying state's after a death function (`0x53E915`, `0x52F769`), clearing effects 23, 30 and 31 (`0x582B30(0)`), recomputing stats (`0x5796A0(0, 1)`) and overwriting any partial `SetHP`, and a hired follower's letting go's (docs/re/ai.md, "Letting go") (**confirmed** by code).
  The Underworld's `the_end_of_uw` lifts Vilya at 1 % and sets her to 0 again in the same run, which lays her down again, her dialogue `endofall` holding her body; `Game_over` lifts her at 100.

## `SetCV`

**Confirmed** by code unless marked otherwise, and **seen** where marked.

- `SetCV` (103, the walker's case `0x475C21`, `0x48DF30`) takes a creature's name (its `01`; the hero's name the local player's hero) and two numbers (its `0B`s): the first an index, the second a value, held to 0..100 (`0x48E008`: above 100 it takes 100; below 0, 0).
- It finds the creature by its name in the map of names (`0x464BD0`), so a creature that exists as the record runs; none found, it does nothing.
- It writes the value into the creature's base attribute of that index, the stats' `b0` to `b5` (`+0x3F2` to `+0x3FC`, the stats' `+0x4A` to `+0x54`, docs/re/fight.md, "An NPC's attack, defence and damage"; `0x48E0B9`, a jump table of six cases, an index past 5 writing nothing).
- It tests no life check (`0x549080`), takes health and most health (`0x549460(2)`, `(1)`), and calls `0x564D60` with level `+0x56`, `param_3 = 1` (no difficulty scaling) and `param_4 = 0` (applying the sector-highest cap at `0x565400`–`0x5654EB` for non-hero, non-horse creatures) (**confirmed** by code).
  It then recomputes stats (`0x5796A0`), sets health to `⌊m'·⌊100·h/m⌋/100⌋` (`0x549480(…, 2)`) per record, and for the local hero refreshes its stats copy and marks `+0x4CF` (not read).
- So a base attribute so set holds for good: the attributes `a_i = b_i + ⌊b_i·(L − 1)/10⌋` at every later level, `A`, `D`, the unarmed damage and the `Creature.pak` bonuses scaled by `a0`… (docs/re/fight.md, "An NPC's attack, defence and damage"), and the most health, whose sum `S` and exponent read the stats' `b0` and `b3` (`0x565912`, `0x56591E`; docs/re/fight.md, "Health").
- **The records** (across the 20 trees' `*Code.bin`, **confirmed** on the files): 1,934 `SetCV`s, 1,925 in `FunkCode.bin` and 9 in `StartCode.bin`, each one name and two numbers; the indices 0 to 4 (374, 331, 339, 427 and 463 of them), never 5; their values 1, 5, 15, 50, 100 and 200, and 600, 650, 850, 900, 1,000, 1,200 and 1,400, so that 1,798 of them are held to 100.
  The Sacred campaign's trees hold 92 each (93 the Mage's), the Underworld's 99 each and the two multiplayer trees 107 each:
  - `grab_uw_138` to `grab_uw_153`, in every tree, 80: each makes a boss (`0x1F` 1000) at the hero and sets its `b0` to `b4` to 1,000, 600, 1,000, 650 and 1,000, all held to 100;
  - `QIS_OnEnter301` (4: two creatures' `b0` to 1 and `b3` to 100), `QIS_OnEnter9521` (2: `b0` 15, `b3` 50), `Region24Init` (`b3` 100), `Region25Init` (`b3` 200, held to 100), `OMO-1hetz1_1502` and `OMO-1hetz2_1502` (`b3` 100), and the start script's one (`res:18204`, `b3` 50), in the campaign's trees;
  - `OMO-1nomage107` (`res:17310`'s `b2` to 1) in the campaign's trees but the Mage's, whose `prüfung_start` gives its own `res:17310`, the test's troll, `b3` 50 and `b0` 5 ("The Mage's test in the stone circle (quests 1 and 10)");
  - `Zwergenaufstand` (12) and `zwergenkingkampf` (5) in the Underworld's and the multiplayer trees.
- **Seen**: the Mage's test troll's base attributes and health follow its `SetCV` writes before and after release (docs/re/evidence/netscript.md, "SetCV on the Mage's test troll").

## `EquipNPC`

**Confirmed** by code unless marked otherwise.

- `EquipNPC` (7, the walker's case `0x47595D`, `0x481D80`) takes a creature's name (`01`, a `res:` key resolved as `CreateNPC`'s, `sdk_RESOLVE_CONTENT`) and its items (each `02`, one or more); `7B` or `9E` set a flag (none of the trees' 164 records carries them).
- With no `0x02` item it calls `0x54CCC0(1)` on the creature (`0x481F45`–`0x481F5F`), which skips heroes (`+0x200` bit `0x40`) and loops slots `0..=18`, stripping and destroying every non-default equipped item (`0x556A30`, `sdk_DESTROY`) while restoring innate defaults (`0x426580`) and recomputing stats (`0x5796A0`).
  Else, for a creature without `+0x200` bit `0x2000`, each item that `0x54B0E0` admits is made (`sdk_OBJ_CREATE_NPOS`), for a creature above the id 16 by the item maker at the creature's level (`+0x3FE`, `0x5D5080`; with the flag by `0x5C29A0`), and equipped as `CreateNPC`'s items are (`0x54B130`, the slot by `0x54ACC0`).
  `0x54B0E0` (`0x54B0E0`–`0x54B11F`) admits an item whenever `0x54ACC0(creature, item_type) != 0x13`: torches (`0x1600`/`0x1601`, `0x427CD0`), weapons (`0x427A40`), shields, bridles (`0x427BE0`/`0x426740`/`0x427D00`/`0x427A70`), and armor/accessory slots with empty-slot checks for amulets (`6..=7`) and rings (`8..=11`), where NPCs (`id > 16`) bypass the `0x43F3B0` class-slot check.
  Before equipping, the item of each hand's slot (12 and 13, `0x556F50`) that is a weapon (`0x427A40`) of the kinds 2, 3, 4, 7 or 12, or of the types 4067 to 4072 (`0x5CECD0`), is taken out of it (`0x556F10`, `0x556A30(slot, 1)`).
  A creature with bit `0x2000` has the pairs of its id and each item's type kept in the interpreter's list `+0x7650` instead, which the merchant's page adds as its own items (docs/re/trade.md, "The stock").
- Either way an item counts only where the name of the creature's key (`0x44A200`, its script resource's, `0x672BA0`) equals the record's `01`, case aside (`0x859690`; `0x481F8A` to `0x481FB3`), as `DelNPC` tests its creature ("`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`").
  Across the 20 trees (`2,956` `EquipNPC` records), 0 have an empty `0x02` list, 44 in `tot2103` (4 per Ancaria tree) have no `0x01` name and exit early, and all 2,912 named records resolve in `global.res` to non-empty non-digit strings of at most 34 bytes so 0 fail `0x44A200` (**confirmed** on the data).
- `AddHandel` (36, the walker's case `0x4758DD`, `0x48E4D0`) reads its `01`, the creature of that name or the local hero for `hero` (`0x94E118`), and does nothing with it: no field is written and no event posted, in the release a record without an effect; its one record, quest 901's, names the hero.
- **Seen**: the Daemon's quest 209 captive Seraphim wears her `EquipNPC` armour while a stable's horse stands bare (docs/re/evidence/netscript.md, "EquipNPC on captive Seraphim and stable horse").
- Of the Daemon's tree's 164 records, 143 name a creature that a `CreateNPC` before them in the same function makes (the start's guards, captains, traders, horses; the regions' and the quests' creatures made and equipped at once), and 21 one made elsewhere (the quests' changes, as `change1203`'s `res:17167`).

## The deaths' functions

**Confirmed** by code unless marked otherwise.

- The script manager (`0xAACF80`) keeps one list at `+0x358` of entries of 68 bytes, a creature's id and a function's name of 64 bytes, at most 60,000 (`0x464330` logs a broken list beyond).
  Its names of the prefixes `Take:` and `Use:` are an item's taking and use (`0x558080` reads `Take:` alone, `0x6C0150` `Use:`; `CreateObj` writes no `See:`), `See:` a creature's sight (below); the others are the creatures' death's functions.
- `CreateNPC` adds its `0x05`'s name, the death's function, with the creature's id (`0x4B9740`), and its `0x60`'s as `See:` and the name, a sight function, setting `+0x1F4` bit `0x400000` (its reader not read): both copy the string at `0x94E1D4` before the name (`0x482510`'s case `0x60`, `SetNPCState`'s reader `0x48BB40` alike).
- `SetNPCState`'s `0x05` first takes out the creature's entries that a death takes out (below; `0x464330(id, 0, 1)` at `0x461FBC`), then adds its name; its `0x60` adds its `See:` entry and sets `+0x1F4` bit `0x400000` (`0x46204B`).
  The `0x05`s and `0x60`s of the Seraphim's tree: 757 and 17 in `CreateNPC`s, 371 and 2 in `SetNPCState`s, and 11 and one in `SetGroupState`s; 13 `SetOnKill`s and one `SetOnCollect` name a function by `0x05` too; three of the functions they name are defined by no tree (`Zombies_OnSee`, `Zombies_OnSee2`, `tot1602`), none differs only by its case.
  `sdk_WAKE` runs a sight function as the creature first sees the hero (docs/re/ai.md, "Dormant and awake"); quest 11 of the Underworld is entered as its guards see the hero (`tq_11`).
- A death runs one of them, at the AI's state 9 (`0x53E7C0`, at `0x53E915`) and in the creature's events' handler (at `0x52F769`), which run the same steps:
  - the first entry of the creature's id whose name has none of the items' prefixes (`0x4A71F0` with an empty name), else nothing;
  - the creature's entries of no `:` or of `See:` taken out, but those starting with `wegw` (`0x464330(id, 1, 1)`), the second and later logged as an `OnDeath` twice;
  - the function of that name, its length from 1 to 63, found in the functions' table by its name case aside (`0x46BF40`, `0x859690`) and run by the runner (`0x46BA90`), a quest's function only while its quest is set up ("Quests" above);
  - then, the creature's health above 0, it rises through `0x53E460(1)` — clearing effects 23, 30 and 31 (`0x582B30(0)`), recomputing stats (`0x5796A0(0, 1)`) and refilling health to 100% (`+0x4D4`), overwriting `SetHP`'s share — and skips the quest hook (**confirmed** by code).
    Otherwise the quests' hook takes the death (`0x471790` with the event 4), which serves only the dynamic quests and does nothing in the release ("The dynamic quests").
- The death's function runs after drops, `SetOnKill` (`0x4AA630` at `0x534795`, `0x52F453`) and killer experience (docs/re/items.md, "Drops"; docs/re/fight.md), so a creature lifted by its death's function has already counted for `SetOnKill` (**confirmed** by code).
  A class-5 rising undead (`0x426A80`, `+0x4D4 != 0`) skips loot (`0x533C7F`), `SetOnKill` and experience (`0x534775`–`0x534786`) on its first death, yet still enters AI state 9 sub-state 0 (`0x533BAC`) and runs its death's function there (`0x53E915`).
  The death's `GroupIsDead` finds the creature dead already, its health 0 (`0x549080`), so a group's function runs on at its last member's death.
- In the Seraphim's tree, 32 of the functions so named give their own creature health again (`SetHP` above 0: a target beaten rather than killed, quest 2203's `tot2203` at 50, a hireling's `rg2_nachhause` at 100 after its `Teleport` home), and so it rises.
- A creature destroyed, by `SetGroupState`'s `0x51` (`0x49E760`, at `0x49F741`) or as it is removed (`0x463A70`), has its entries taken out without their functions run: neither calls the runner `0x46BF40`, whose callers are the timers (`0x416F00`), the deaths above, the items' handlers, the AI's state 1 (`0x53A170`), `sdk_WAKE` and a few of the engine's events.

## The rewards: `AddExp`, `AddGold` and `Gewinn`

**Confirmed** by code unless marked otherwise.
The trees hold 1,023 `AddExp` (17), 1,473 `AddGold` (18) and 5,666 `Gewinn` (125), mostly in the quests' functions of their delivery (**confirmed** on the data).

- Each acts only outside a function whose quest is finished (`+0x120` bit 2) or not set up (bit 1 clear), by the running function's index `0x94E07C` and its quest (trigger names' `+0x48`, quests' store `0xAABF18`), as `CreateObj` does (`0x48D480` at `0x48D4BD`, `0x48DA40` at `0x48DA81`, `0x48DD32`, `0x4AC940` at `0x4AC99B`, `0x485D9C`).
  Because `0x46BA90` resets `0x94E07C` to `-1` whenever any nested function returns (`0x46BDAD`, `0x46BF20`) — including `ExitQuest`'s `QIS_OnExit<n>` — rewards after a nested call or `ExitQuest` (`Exit65`, `zwergenbelohnung`, `rg6_goodie1_start2`) bypass that guard (**confirmed** by code).
  `SetQuestInfo` (`0x4A6EA0`), `QuestKompassPos` (`0x49A4B0`), `QuestKompassObj` (`0x49AC80`) and `ExitQuest`/`LoseQuest` (`0x48EE20`) read the saved-and-restored `this+0x18` (`DAT_00aacf98`) instead, unaffected by nested calls.
- `AddExp` (`0x48D480`) and `AddGold` (`0x48DA40`) name a creature by `0x01`, `HERO` (case aside) the local hero (`0x603E30`), and take a number by `0x0B`; a name that resolves to no object (the id −1) acts on the function's creature (the walker's argument).
  A record without a name differs between the two: `AddGold`'s name starts as `hero` (the string at `0x94E118`, copied at `0x48DA5B`), so that it acts on the local hero; `AddExp`'s starts empty (the byte at `0xAA453C`), so that it acts on the function's creature, and on nothing where the function runs without one, as a dialogue's button's does ("Dialogues").
  `AddExp` adds the points through the creature's `addExperience` (`0x549520`), with no difficulty's factor.
  `AddGold` adds the amount through the gold's handler (`0x57FD80`), less than 0 too, and sends the creature the engine's event 6, a line over it of the amount and the game's text 1004 (the word for gold), `0xFFFFFF80` for a gain and `0xFFFF4040` for a loss (**seen**: docs/re/evidence/netscript.md, "AddGold floating line on F_Gold").
  `AddGold`'s `0x0B` operand resolves variable names after the `0xFFED2979` sentinel in `0x47487C` ("Operand reader `FUN_00472BC0`" above) before `0x48DA40` reads `this+0xA860`: 60 `AddGold` records across the 20 trees read a variable (`belohnung203`'s `RG0203aGold`, `verkaufe_whiskey`'s `Belohnung_Whiskey` and `Exit65`'s `HQ65Gold`).
  Neither `AddGold` (`0x48DA40`) nor `0x57FD80` emits an insufficient-gold notice (`0x57FD80` clamps negative deductions to `-gold` at `hero + 0x3EE`); insufficient-gold notices (`res:17751`) come from `InfoPlayer` mode 0 (`0x4AE350`) in the `ELSE` branch of a `0x93` (`HasGold:`) guard.
  Of the trees' records, 659 `AddGold` and 231 `AddExp` name `HERO`, and the others no one: the prices of services (`AddGold` of −100 to −2,000) among them.
  The 792 `AddExp` without a name, of −50 to −200 by the function's creature's type, stand in the functions `Strafe:<n>.<m>` of nine trees, the dynamic quests' failures (`Strafen`, 123), which no script calls by name and only a template reaches, so that none runs in the release ("The dynamic quests").
- `Gewinn` (`0x4AC940`) reads up to three numbers from the tags `0x0B` and `0x9F` in their order: its flags, a value `v` and a step `s` held to 0 to 5.
  Of the trees' 5,666 `Gewinn`s, the orders are `0B 0B 0B` (4,606), `0B 9F 9F` (1,000), `9F 9F 9F` (20) and `0B 9F 0B` (40, a variable's value between two numbers, as quest 10259's level).
  - Each counts the hero's quests (`+0x2CF`) and a set's count (`+0x2CD`), before its gold, its experience and its item; once the latter passes `R(1, 56)` it starts again and the hero drops a piece of a set not 33 to 38 whose least level is at most the hero's, 6 at least, at random (`0x559BF0`).
    The count since the last piece rises first and the piece comes where `rand() % 56 + 1` lies below it (`0x4ACBDC`), so in some 10 rewards on the average (**confirmed** by code).
    The list takes the sets of `sets.bin` from its second record on but the 33rd to the 38th, of each the pieces of its count whose `Weapon.pak` record asks a least level (`+0x94`) up to the hero's, 6 at least.
    One of them at `R(0, n − 1)` goes to the drop's call with its type forced (`0x559BF0(T, 0, 0, 0)` on the hero), which makes a set's piece of the key 1 raised to the hero's level and throws it from the hero as a creature's drop is thrown (docs/re/items.md, "A pass: what it makes").
    The roll is the first after the reward's `srand(time())` (`0x4AC97E`), so it follows the clock's seconds, rising by about 3 a second: rewards within a second roll alike.
    The hero's object keeps both counts and its file with them: a creature's load reads its 253 bytes from `+0x1F0` whole, an older file's clearing the counts (`0x54B8A5`).
    **Seen**: repeated `Gewinn` calls increment both counters, drop a set piece when the roll falls below the counter, reset it, and preserve both across a save and load (docs/re/evidence/netscript.md, "Gewinn set counter and save persistence").
  - The flag 1 gives gold, `(G[s]·v + 100)·(H/2 + 1)` for the hero's level `H`, `G` = 5, 8, 12, 20, 4, 25, through the gold's handler and with the line of `AddGold`.
  - The flag 2 gives experience: the middle of the hero's sector's levels `m` (`(lowest + highest)/2` of its world record's `+0xD3` and `+0xD5`, 0 without one) makes `⌊(m + 2)·(E[s]·v + 100)/2⌋`, `E` = 10, 8, 12, 8, 4, 15, times the difficulty's factor, 1, 2, 10, 20 or 30, truncated, times the decay of a high hero (`0x57E050`), truncated, through `addExperience`.
  - The flags 4, 8, `0x10` and `0x20` choose a type each, of a category at random among 7, 8, 9, 15, 16, 20, 29, 30 and 31, among 5 and 13, among 6, 13, 17, 18, 19 and 21 to 25, and of 8, by the drops' type (`0x5C7FA0`, of the hero's class, the weapon kind any) at `v + R(0, 3)`.
    Each replaces the one before, so at most one item is made through `0x5D5080` (**confirmed** by code; **seen**: docs/re/evidence/netscript.md, "Reward item, side-quest rune and floating lines").
  - Their quality (`0x4AD461`): `S` the step's number of 50, 100, 80, 200, 500 and 800, `F` the difficulty's items' factor of 1.0, 1.4, 1.9, 2.9 and 4.2; a key rolled on the drops' weights as a death's pass rolls it, with the bonus `⌊S·F/10⌋` (at most 700) and the factor `g = 10·((1 − ItemThrowFactor)·S/400 + ItemThrowFactor)`; the item maker's `16 − key` for the keys 2 to 15, else 0.
  - The flag `0x40`, or no type made, takes a rune of the hero's class instead (`0x45F410`) and counts it among the class's runes given (the player's `+0x5710`, `0x424690`).
    `0x45F410` draws from a list of 12 to 21 runes per hero type (1 to 9; for any other type `5375 + rand() % 257`), retrying up to five times (six draws at most) when the drawn type fails any of three checks.
    It retries when the type has a `wpmod.bin` template of word 38 `-1` (`0x42CA70`), lacks a `Weapon.pak` record or has `+0x84` bit `0x40` set (`0x4340B0`), or has `items.pak +0x6A` equal to 0 (`0x43AF10`), returning the sixth draw if all five retries fail.
    Five entries in the per-class lists are disabled runes with `+0x84` bit `0x40` set and no hero class bits (`5622` for class 2, `5383` for class 3, `5564` for class 5, `5776` for class 8 and `5635` for class 9), so each is redrawn unless rolled six times in a row.
  - The item is made 40 units before the hero along its facing (`0x450680`), on its layer (`sdk_CREATE`), at rest: neither the reward nor the side quest's rune below calls the flight `0x44DED0` (**confirmed** by code).
    Its level (`0x4AD8CB`…`0x4ADA15`, **confirmed** by code): a bound of 1; where the hero's sector (`0x63CFC0` of its place) has a highest above 0, its lowest and highest are each raised by the difficulty's addition (`OffLevel`, `LevelKap`; column 5 on bronze, 0 to 3 from silver to niobium) and then by `OffLevelProz` %, truncated, as a container's items' bounds (docs/re/containers.md).
    The highest adds the global `0xAB4680`, which nothing writes, and the bound is the greater of the lowest and of the least of 1 and the highest (the compiler folds the bound's 1 into the test of the highest), scaled through the difficulty's level scaling with no time played (`0x552230(b, 0)`).
    Then a roll (`rand()`) between the hero's level `H` and `⌊1.05·H⌋` (the float a little below 1.05, `0x890CA4`) is held at most at the bound.
    So on bronze the item is at most at the sector's lowest, whatever the hero's level, and at 1 in a sector without levels (**seen**: docs/re/evidence/netscript.md, "Reward item, side-quest rune and floating lines").
- The end of a side quest (`ExitQuest`, `0x46CBE0`, of a quest numbered 100 or more, at `0x46D362`) may give the hero a rune of its class (`0x45FC60`, **confirmed** by code; **seen**: docs/re/evidence/netscript.md, "Reward item, side-quest rune and floating lines"):
  - `r = 0x5595A0(1000, 1)`: the hero's runes carried `n` (in its backpack and its storage) and its arts' levels `a`, against the class's runes given `c`, set to `n + a` where it is 0 or above 10,000, and where `n + a` falls below it `a` counts as `2c/3` and `n` as `c/3`;
    `x = (⌊n/2⌋ + a)/H/p`, `p` the runes per level of the hero's type 1 to 7 (`RunenProLevel_*`) and 1 for the Dwarf and the Daemon, `H` its level; `x⁵·1000`, at most 32,767, whole;
  - the rune comes where `rand() % (r + 1)` falls below `UpgradeDrop` (50), made 40 before the hero at rest as the reward's item, and counted among the class's runes given.
  - So a young hero of few arts gains a rune with nearly every side quest: the Seraphim of level 1 with one art at level 1 has `r = 46`, every roll below 50.
- `addExperience` (`0x57E160`) sends a player's creature the engine's event 6 of each positive gain, a line of the points and the game's text 1071 (the word for experience) in `0xFFFFFF20`, whatever the gain's cause: the kills', `AddExp`'s and `Gewinn`'s (**seen**: docs/re/evidence/netscript.md, "Reward item, side-quest rune and floating lines").

In the release, every reachable `AddExp` (`0x48D480`) names `HERO` (all 792 nameless ones stand in unreachable `Strafe:` dynamic-quest functions), while nameless `AddGold` (`0x48DA40`) defaults to `"hero"` (`0x94E118`) (**confirmed** by code and on the data).
No record of any tree gives a reward to another creature than the hero.

## `SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`

**Confirmed** by code unless marked otherwise.

**`SetGroupState`** (73, `0x49E760`):

- Its tags (the switch at `0x49E82D`; a tag without a case, such as quest 9010's `0x37` and `0x39`, is skipped): `0x11` the group; `0x08` and `0x0E` hostile and peaceful; `0x05` a death's function; `0x60` a sight function, kept as `See:` and the name.
  Also `0x09` a dialogue by name and `0x0A` by number, looked up at once in the dialogues' table as `SetNPCState`'s are; `0x1F` the level; `0x36` a value for `+0x255`; `0x6B` the `+0x2B7` bit 8; `0x75` the quest word; `0x01` a key; `0x51` the removal.
- The flags tags build one word from 0 as `SetNPCState`'s do, without `0x45`.
- With a group above 0 it walks the group's ids from the first (a list of more than 1,000 is emptied instead, `0x49FB11`); an id that is no creature in the world is passed over and stays in the group (**hypothesis**: a creature of a sector not loaded); outside `0x51` a dead member is changed like a living one.
- A member destroyed already (`+0x14` bit `0x10`) is taken out of the group, and the handler then takes the list's last id out too (`0x49ED0F` to `0x49ED35`), which keeps its `+0x249` and is not changed.
- With `0x51`, at each other member an object 780 (`FX_PUZZLE_SOLVED`) is made and sent the FX event `0xC` (`0x49ED51`), the soul's sparks of its figure rising where it stands as a vanishing body's (docs/re/fight.md, "The bodies' end").
  A member alive (`0x549080`) is destroyed (`sdk_DESTROY(id, 1, 0, 1)`, at `0x49FAF0`), which takes it out of the group, the walk starting again; a dead one keeps its body; no other tag applies and no function runs.
  **Seen**: `SetGroupState` `0x51` removes a group's living members in rising pale green sparks (docs/re/evidence/netscript.md, "SetGroupState 0x51 removal on group 703").
- Without `0x51`, for each member in this order:
  - a word other than 0 replaces `+0x1F4` but for its bits `0x6682304`, and the word so written is kept for the next member (`0x49F0ED`), so that each later member also takes the kept bits of the members before it;
  - `0x01`'s number becomes the key `+0x3C` of a member whose `sdk_REFKEY` answers its type (two records in the Seraphim's tree; **confirmed** by code, `0x49F0F7` to `0x49F10E`).
    With a number above 0, the member's `sdk_REFKEY` (`0x44A1C0`: its key `+0x3C` where it has one, else its type's name key, the types' table's `+0x20` by `0x428830`) is compared with its type (`+0x10`), and the key is written (`0x44A1B0`) only where they are equal.
    In `Items.pak`, of the 472 records of kind 2 and category 3 (the creatures), 471 have `+0x20` equal to their slot and type 7 has 6, so a member already named by a `CreateNPC` or `MakeGroup` rule (docs/re/spawning.md, "`MakeGroup`") keeps its name and a type of no such key is never named so;
  - `0x08` puts a member not hostile to its controlling player on the side 2, or 14 where the word has the guards' mode `0x4000` or its side is 7, and `0x0E` a hostile one on the side 3, or 7 so, with no animals' case (`0x52E420`).
    A side changed makes an object 856 (`FX_GENERIC`) at the member, sent the FX event `0x50` with the member its target, of variant 0 and colour `0xFFFF4040` as it turns hostile (`0x49F172`) or `0xFFF0F0F0` as it turns peaceful (`0x49F276`, generic sparks as in `0x541BDB`), and either tag clears `+0x200` bit `0x40`, a player's hero's, which no group's member holds;
    **Seen**: turning Malorka's guards hostile with `0x08` plays red sparks over each figure (docs/re/evidence/netscript.md, "SetGroupState 0x08 hostile sparks on Malorka's guards").
  - `0x60` adds its `See:` entry and sets `0x400000` in the kept word, not the member's, so that the bit reaches only the later members (the one record, 1401's `schmuggler1402` for the group 14011);
  - `0x75` sets the quest word, which no `SetGroupState` of the 20 trees gives;
  - the dialogue is always written: an index above 0 by `0x09` or `0x0A` becomes the member's (`sdk_STAMP_IDX`), and with neither, a name not found or `0A:0` it is taken away, so that 64 of the Seraphim's tree's 98 `SetGroupState`s take their members' dialogues away;
  - `0x1F` 1000 makes it a boss (`+0x1F4` bit `0x80000`, `0x549500(1, 0)`), another level above 0 goes to `0x564D60(L, 0, 0)`; `0x36` writes `+0x255`, which no `SetGroupState` of the 20 trees gives, `0x6B` the `+0x2B7` bit 8;
  - `0x05` takes out the member's death's and sight functions, but those starting with `wegw` (`0x464330(id, 1, 1)`, at `0x49F741`), and adds its name;
  - last a network event in a network game; it wakes no member, adds none to a group, and runs no function.

**`DelNPC`** (55, `0x497F80`): each `0x01`, its number or its name resolved, is looked up in the map of names, which gives at most one object.
A creature in an art's action (`+0xFC` 10) is stopped and marked vanishing, and an item held is taken out of the hero's slots or inventory.
Any other object is destroyed where its resource name (`0x44A200`) equals the record's string case aside or its key lies within 8,500 to 8,700.
Across all 20 trees no `DelNPC` carries more than one `0x01` or a key in `8500..=8700`, and each of the tree's 311 `DelNPC`s passes on its own `0x44A200` name (**confirmed** on the data).
Then the name is erased from the map; it makes no effect object, and the destruction runs no function (`0x463A70`).
With the tag `0x51` before them in the record (`0x497FC7`), the names of creatures (`0x426610`) burst instead (`0x4E8DA0(1, 2)` at `0x49809C`), living or not, and none of the above applies to them: quest 11110's `KillBaur` is the one such record (docs/re/fight.md, "The senders of the event 9").
A `DelNPC` reaches the creatures that the records before it made, not those of the same run's later records, as the records run in their order: quest 45's `Init45` removes Prince Valor (`res:18104`) and its section `QIS_OnEnter45` makes him again at his camp at once.
The start sets quest 45 up and its `TriggerQuest` enters it at once (`0x48F030`, `0x46C160`), which runs `QIS_OnEnter45` after `Init45` (**confirmed** by code).
**Seen**: `DelNPC` removes a named non-creature object such as quest 209's bubble (docs/re/evidence/netscript.md, "DelNPC removes quest 209's bubble").

**`SetOnKill`** (135, `0x4AF190`) and **`SetOnCollect`** (136, `0x4AF8C0`):

- Each reads a type (`0x02`), a function's name (`0x05` or `0x41`, at most 64 bytes) and a count (`0x0B`), the first of each, and does nothing without a type and a count; their lists of 76-byte entries (the type, the count left, the count asked, the name) are at `+0x7614` and `+0x7620`.
- A type already listed takes the new count as both counts and the new name if any; a count of 0 takes it out; a new type is listed only with a name.
- A kill counts the dead creature's type (`0x4AA630`) in its events' handler at its death after its drops (`0x534795`), whoever killed it (the hero, a follower or a creature), but not a death without a killer (`0x534F60`).
  It also skips class 5 whose most health is not 0 (`0x5337AB`: an undead that rises again, docs/re/fight.md, "The undead that rise again"; no `SetOnKill` of the Seraphim's tree names a type of class 5).
  It also counts at a sudden death with a killer (`0x52F453`), and by the hero's look's kill (`0x5475F0`, not read further).
- The type's entry counts down, and each count shows an info line (**confirmed** by code; `0x4AA630` and `0x4AAAE0`, the branches of a game of one player):
  - above 0, the line of the format `%s:%d %s %d` (`0x94F6D8`, wide): the type's name (the types' table's `+0x20` by `0x428830`, its text by `0x672C90`), the count done (asked less left), the text of the key `COUNT_MIDDLE` and the count asked.
    So the name and a colon stand before the count done and the middle text between it and the count asked, built at `0xAB7888` for kills and `0xAACF70` for items;
    the engine's event `0xB` carries it as an `InfoPlayer`'s, `+8` `0x10`, but its `+0xC` `0x80000003`, whose bit `0x80000000` tells the engine's case (`0x6194D9`) that `+0x10` is the string itself and not a text's id: so it is one of the info lines of `UI_WND_TEXTLINES` (docs/re/interface.md, "The info lines (`cUI_TextLines`)"), glowing, then orange, held 8 s, each under those before;
  - at 0, first the info line of the text 17631 (`0x44DF`) for a kill and 17643 (`0x44EB`) for an item, by the event of an `InfoPlayer`'s `(0xB, 0x10, 3)` with the text's id, the texts that quest 2101's and 2203's `InfoPlayer`s name `res:17631` and `res:17643` (a text's id goes through `sdk_RES_HASH` as a `res:` name does, `0x672C90`).
    Then the function, found by its name case aside (`0x460590`), runs through the runner (`0x46BA90`, a quest's only while it is set up) and the entry is taken out.
  A network game's branch counts alike and shows the line of the end alone.
  **Seen**: partial `SetOnKill` kills show stacked count info lines and a final kill shows text 17631 alone (docs/re/evidence/netscript.md, "SetOnKill info lines for partial and final kills").
  Unlike `InfoPlayer` mode 3, neither `0x4AA630`, `0x4AAAE0` nor `0x6194CE` plays `UI_CLICK01` (7000) (**confirmed** by code; **seen**, docs/re/evidence/sound.md, "SetOnKill completion notice is silent").
- A pickup counts the item's type (`0x4AAAE0`, from `cCreature::pickupItem` at `0x558175`), but an item of `+0x14` bit `0x4000`: first every entry whose type is a creature's takes the item of that creature's `SetDrop` (`+0x762C`).
  Then the item's entry counts down as a kill's does, and an item counted is kept among the main quest's items and destroyed (docs/re/items.md, "What becomes of the item").
- The Seraphim's tree has 13 `SetOnKill`s and 17 `SetOnCollect`s.

## `GroupGoto`

**Confirmed** by code (`0x49FC50`) and on all 20 trees unless marked otherwise.

- **Operands** (`0x49FC78`–`0x49FD85`, switch `0x4A0200` over tags `0x04..=0x8A`): locals start at `group = -1`, `world_x = -1`, `world_y = -1`, `floor = -1`, teleport flag 0 and FX flag 0.
  Only five tags are handled, and every other tag (including `0x66`, `0x37`, `0x0B`, `0x0C` and `0x0D`) is ignored:
  - `0x11` (`0x49FCD3`) sets the raw script group number (without the `0x40000000` AI-group bit); a repeated `0x11` overwrites.
  - `0x04` (`0x49FD02`) reads a cell or `DefPos` name through `0x472BC0`, drops the operand's floor in `sdk_BUILD_POS(0, x, y, 0)`, computes cell-centre world coordinates `trunc((c + 0.5) * 53.66563)` (`0x890670`, `0x890DC0`), and sets `floor = -1`.
  - `0x20` (`0x49FCE2`) copies raw `(world_x, world_y, floor)` directly; when tag `0x04` holds `CPOS:HERO` or `CPOS:RES:...`, `0x472BC0` (`0x47427D`–`0x474445`) resolves the creature's world position and returns `0x20`, so `CPOS:` runs this case and keeps `floor`.
  - `0x7B` (`0x49FD59`) sets the teleport flag; `0x8A` (`0x49FD60`) sets the FX flag.
  - A repeated `0x04` or `0x20` overwrites the target; missing coordinates are not checked, leaving `world_x = -1` and `world_y = -1`.
- **Immediate run and group walk** (`0x49FD89`–`0x49FE5F`): `GroupGoto` (74) never reads the anim-mode word (`0xAB73DC`) and always runs at once, outside or inside `SetAnimMode` and `SetCinemaMode` spans.
  It returns immediately if `group <= 0`, looks up `group` in the interpreter's group map `+0x7510` (`0x4C4E40`), and returns if absent or empty.
  If the group holds more than 1,000 ids (`0x49FDC8`–`0x49FDDE`), it empties the list (`0x6AFD20`) and returns without moving anyone.
  It walks the stored object ids in vector order (`i = 0 .. count - 1`), resolving each via `cObjectManager::get` (`0x5FE000`) and `dynamic_cast<cCreature*>` (`0x84A961`).
  It skips null or non-creature slots and does not filter dead, deaf, fighting, mounted or hero creatures itself.
  In a network game (`DAT_0182EBEC != 0`), it claims ownership (`+0x39`) for non-player ids above 16 (`0x7DB090`).
  It leaves each member's script queue (`+0x588`) and own home (`+0x2B9`) untouched.
- **Walk mode** (`0x7B` absent, `0x49FF40`–`0x4A00FF`): index `i` is the raw vector index (counting skipped slots), and member `i == 0` targets `(world_x, world_y)` directly (`0x49FF86`).
  For `i >= 1`, it chooses ring radius `r = 20` for `1 <= i <= 4`, `r = 40` for `5 <= i <= 12` and `r = 60` for `i >= 13` (`0x41A00000`, `0x42200000`, `0x42700000`).
  It draws `deg = rand() % 360` (`0x849B40`) with `rad = deg * 3.1415 / 180` (`0x890E18`, `0x890E14`) and computes `tx = trunc(world_x + r * (cos(rad) - sin(rad)))` and `ty = trunc(world_y + r * (sin(rad) + cos(rad)))` (grid radius `r * sqrt(2)`, no walkability test).
  When `floor < 0`, it reads the member's floor `*(u8*)(member + 0x24)` (`0x49FFED`) and stores it back into the shared local `floor` (`0x49FFF6`), so later members `i >= 1` inherit the first live member's floor rather than reading their own.
  If the member's model is unloaded (`0x44C320 == 0`), it calls `vtable+0x28(1)` (`0x44C330(1)`, which loads only while timer bit `+8` bit 7 is set) and starts the standing clip `0x5467A0(0)` via `vtable+0x2C` (`0x49FFFA`–`0x4A0025`).
  It posts `cEvent_creature` type 4 (`0x4A0070`–`0x4A00FF`) with gait `+0x14 = 2` (always running; `0x66` is ignored), `(tx, ty)`, `+0x20 = 0` and `floor`.
  In `cCreature::receive` (`0x52E62B`, `0x52EE60`–`0x52F19A`), dead (`+0xFC == 9`), deaf (`+0x200 & 0x10`; docs/re/ai.md, "The bit `0x10` of `+0x200`") and heroes in dialogue (`+0xC <= 16`, `+0xFC == 10` or `+0x150 == 7`) drop event 4.
  Mounted riders forward event 4 to their mount, and standing creatures within `|dx| < 30 && |dy| < 30` (60 for a horse) turn in place; otherwise it sets AI state `+0xFC = 2` and `+0xFE = 0` (interrupting idle or combat) with running target `(tx, ty, floor)`.
- **Teleport mode** (`0x7B` present, `0x49FE64`–`0x49FF3B`): replaces `floor < 0` with `0`, converts `(world_x, world_y)` back to cell `(cx, cy)` via `0x6224E0` (`trunc(w / 53.66563)`), and computes a 3-wide grid cell `base_x = cx + (i % 3) - 1`, `base_y = cy + (i / 3) - 1`.
  It calls `sdk_ENGINE_TP(base_x, base_y, f, 1)` (`0x54D9D0` at `0x49FEDD`); if that returns 0, it scans a 5 × 5 fallback (`dx = 0..4`, `dy = 0..4`) calling `sdk_ENGINE_TP(base_x + dx - 2, base_y + dy - 2, f, 1)` until the first non-zero return (`0x49FEEA`–`0x49FF33`).
  This branch skips model preloading and does not filter dead or deaf members.
  `sdk_ENGINE_TP` registers the timer listener (`0x640640`), forwards riders to their mount, checks walkability (`0x4EBCA0`) and horse-in-dungeon (`0x63D1C0`), moves to cell centre, stamps fog explored (`0x5997C0`), resets AI state and action to 0, and moves followers and slot-18 mounts (updating followers' `+0x2B9` home, not the member's own).
- **Per-member FX** (`0x8A` present, `0x4A0107`–`0x4A01BD`): after walking or teleporting each member, tag `0x8A` spawns object 856 (`FX_GENERIC`, `0x4A0120`) at the member's current `cPos` (`+0x18`) and sends FX event `0x50` with `caster = target = member_id`, colour `+0x38 = 0x000080FF` and variant `+0x3C = 1` (docs/re/effects.md, "The generic system's flashes").
- **Across the 20 trees**: there are 340 `GroupGoto` records (32 unique entries): 30 in `netscript` and `addon-netscript`, 19 in `type_npc_seraphim`, 18 in the other 8 Ancaria trees, and 13 in the 9 Underworld campaign trees.
  Observed tags are `0x11` (340), `0x04` (340), `0x7B` (44, in quests 32, 34 and 35), `0x8A` (22, in quests 32 and 34) and `0x37` (11, ignored, in `Dialog:take403`); none uses `0x20`, `0x66`, negative coordinates or a floor above 0.
  Of the 340 records, 285 stand outside anim/cinema mode, 33 inside `SetAnimMode` (`ding1002`, `ablehnen9010`, `belohnung1_9010`) and 22 inside `SetCinemaMode` (`QIS_OnEnter35`).
  Destinations comprise 287 literal positive floor-0 cells, 42 `DefPos` names (4 floor-0 places: `pos_kuh403`, `pos_go2_703`, `pos_schergengo1111`, `posgehFeenbach`) and 11 `CPOS:HERO` (`spinnen1503`).

## Dialogues

**Confirmed** by code unless marked otherwise; counts are on the Seraphim's tree.
**Seen**: clicking a talkable NPC sends the hero to approach and opens the centred dialogue window (docs/re/evidence/netscript.md, "Opening a chapel dialogue at the Seraphim's start").

### The talk's start

- The hero's AI state 1 (`0x53A170`, the left click's event 7) takes the talk for a creature of the type categories 2 or 3 (`0x426220`) whose talk (`0x549920`, below) is above 0 or which trades (`+0x200 & 0x7000`): the AI's state 10 (`0x529C60`), the creature at `+0x100`.
  A creature alive, hostile to the hero (`0x548F30`) and of no talk is attacked instead, so that a hostile one with a dialogue is talked to.
  Where the hero's nearest hostile list (`0x547070`, count at `0xAD3BC8` written at `0x539244`) is non-empty and its first creature (`0xAD3CE0`) is alive, hostile and at distance `0xAD3CE4 <= reach(hero, hostile) + 15` (`0x4DBC60`), the hero refuses the talk (dialogue or trader) and stays idle in AI state 0 (**confirmed** by code).
- The state 10's first step: farther than 1.5 times the two creatures' reach (`0x4DBC60`, the mean of their sizes) the hero walks to the creature's place, stopping within the reach, and the creature ends what it does (`0x54E6D0`) and has its AI's timer put back 5 s (`+0x208`), so that it waits.
  Nearer, or once the walk ends, the hero takes the talk's action 7 (`0x52AB70`) toward it; a trader without a talk opens its windows instead (`UI_WND_BLACKSMITH`, `UI_WND_MERCHANT`, `UI_WND_MASTER` for `0x1000`, `0x2000`, `0x4000`).
  In `0x529C60` sub-state 1, while the hero or its mount still walks (`+0x150` 1), it waits until the distance is strictly below `reach` (`0x529FE7`–`0x52A008`); once the walk stops (`+0x150` not 1), sub-state 1 tests no distance at all (`0x52A00E`–`0x52A01D`).
  After a stopped approach, a target with a talk (`0x549920` above 0) still goes through action 7 and event `0x10C` to its own sub-state 0 check of `⌊1.5·reach⌋` (dropping the talk beyond it at `0x529E8C`).
  A blacksmith, merchant or combat master with no talk (`0x549920` at most 0, including after `DelDlg`) opens its windows (`0x52A031`, `0x52A587`) at any distance once the walk stops.
- The hero's action 7: on foot it plays its model's slot 177 (`*_TALK_A`, the blend 0.25), or its standing clip without it, turns to the creature and calls the quests' hook (`0x471790(hero, creature, 1, 0)`, "The dynamic quests"); unless the creature is in a dialogue already (`+0x200` bit `0x80`) it posts it the event `0x10C`, and sets its own `+0x200` bit `0x10`.
- The event `0x10C` (`0x52E590`, at `0x5304EE`) gives the creature the AI's state 10 toward the hero: within 1.5 times the reach it takes its own action 7, the same clip and a turn to the hero; farther, once it stands, it drops the talk, so that it never walks to the hero.
  Its action 7 runs the dialogue for a talk from 1 to 200,000, and opens the trade windows for a talk of 0 or above 200,000; its idle AI waits while the talk lasts.
- A creature in a talk (`+0x200` bit `0x10`) shows no dialogue cursor (`MOUSE_DIALOG04.TGA`, `cEngine_updateWorldCursor` at `0x612685`, which wants a talk above 0, no `+0x1F4` bit `0x40000` and an id above 16).
- The case of a strike's event drops a strike at a creature in the AI's state 9 or 10 or in the action 6 or 7 before its resolution (`0x531DE0`–`0x531E10`, the resolution `0x56B130` called at `0x532047`).
  A talking creature holds the state 10 and its action 7 only until that action runs the dialogue, within the tick of its talk's start where the hero stands within reach.
  From the next tick it stands in the AI's state 0, its standing action playing its talk's slot 177 again and again with `+0x200` bit `0x10`, while the dialogue's window stands; so that test spares it no strike then (docs/re/fight.md, "Sides", for a strike at a holder of the bit).
  **Seen**: Vilya in the state 10 within her talk's first tick alone, then so in the state 0 (docs/re/evidence/netscript.md, "A talking creature's states through its dialogue").
- `CreateNPC`'s `0x09`, a dialogue's name, gives its creature that dialogue (**confirmed** by code): the name is looked up in the dialogues' table, one not found logged (`0x482B0C`–`0x482BA9`), and an index above 0 is stamped by `0x5498F0` at `0x483AFA`, as `SetNPCState`'s `0x09` stamps its own ("`SetNPCState`" below).
  The dialogue's entry that named the creature before loses its id, the new one takes it, and the creature's `+0x14` bit `0x80000` is set (`0x483A51`–`0x483AFF`).
- A dead creature speaks too while it holds a dialogue: the dying action keeps a body whose dialogue icon is not `0xFFFF` (including 160,000–180,000), whose flags word has `0x2000`, whose `+0x2B7` has bit 8, whose `+0x200` has bit `0x40`, or for which a script's entry stands (`0x53ECA0`'s lying sub-mode 2, `0x5407A6` to `0x54299D`, `0x54101B`; docs/re/fight.md, "The bodies' end").
  A click on it sends the hero to it as to a living one's (`0x6178B2`, the order 7), and the cursor shows the speech bubble over it (**confirmed** by code; the talk opening on order 7 is a **hypothesis**, the order's handler not traced).
  The quests rely on it: quest 45's `AttackHero45` lets the captain's soldiers kill Wilbur, whose death's function `WillbursTot45` gives him `DlgWillbur45`, and that dialogue, spoken to his body, plays the second act's movie and then starts quest 51 (`Init51`).
  The `0x10000` that `AttackHero45` gives him (tag `0x50`) only makes the hostile creatures take him for their target (`0x542B20` at `0x54336F` and `0x54349E`).

### The dialogue's run

- The creature sets `+0x200` bit `0x80` and finds its function (`0x46B480`): `Dialog:<name>` of its talk's entry among the functions, case aside (`0x859690`), else `<name>`, else the entry's `+0x44` (the type-40 body's first value, **hypothesis**: a function's index).
- It becomes the speaker (`0x465590`: the script manager's `+0x75C0`, which the operand name `DLGNPC` names), and the five button slots are emptied (`+0x9A00`, `+0x9A14`); the function runs through the runner (`0x46BA90(function, creature, 0)`), its records collecting the window's contents.
- `Text` (26): its `0x1E` key names the `global.res` string of its `sacred_hash` (`0x80EAA0`), pushed on the list of texts (`+0x99F4`), the creature's `+0x200` bit `0x400` set.
  Without `0x7C` the record first empties the list, so that a `Text` replaces the text; with `0x7C` (902 of the 4,303 `Text`s, before the key in the bytecode) it adds to it; no `Dialog:` function's first `Text` has it.
  Nothing stands between two texts: the paragraphs are the strings' own line breaks; a string's `<sound=…/>` tag would name a sound for the window's opening, and no string of the release has one.
- `SetButton` (60, `0x499BA0`): its first `0x01` is the label, its second the function's name; a label of `res:<digits>` (case aside; 3,194 of the 3,201) keeps its number, whose string is `sacred_hash` of its decimal, so that `res:1024` is the string of `"1024"`; one of fewer than 2 characters adds nothing.
  It fills the first of five slots, a sixth dropped, and the window shows the first four (`0x6E7260`), each with the function found by its name case aside as the window is made (`0x460590`); a number of 0 shows no button.
- `PlaySound` (104, `0x4A9730`) plays the sound its `0x01` names at once (the client's table `0x964870`), so as the window opens: the dialogues' voice-overs, under their texts' keys (`sound.pak`'s `SOUND_FX_<key>` samples).
  It plays one as a line by name (`0x693FE0`), the sound manager's one at a time (`+0xB7E0`, docs/re/sound.md), so that a voice-over stops the line by name that plays, the hero's own lines' too, and the window's close stops it (`0x693FB0`; **seen**: docs/re/evidence/netscript.md, "Dialogue close stops voice-over line").
  A name whose first eight letters are not `SOUND_FX` (case aside, `0x85AA60`) takes `SOUND_FX_` before it, so that the voice-overs name their texts' keys and the announcements of the other functions (`Audio`, the `*_audiomeldungen`) their sounds' whole names; a name that no sound has (`0x676170` answering 0) plays nothing.
  Any function's `PlaySound` plays so, not a dialogue's alone; outside the anim mode a second `0x01` changes nothing, and under it a second name of `HERO` or of a creature in the world queues the sound in that one's queue ("The anim mode and the creatures' queues" below).
  Tag `0x16` (`0x474DCD`–`0x474F8B`) appends its raw string to `this+0x79F4` (`0xAB4974`, zeroed on each `WorkFunktion` entry at `0x46BC97`–`0x46BCA7`), and `PlaySound` (`0x4A97AD`–`0x4A97DD`) copies `0xAB4974` over any earlier `0x01` name (**confirmed** by code).
  Across the 20 trees, 11 of 14,994 `PlaySound` records carry `0x16`, one per Ancaria tree in `rg5g1_ok` (payload `SOUND_FX_VERRUECKTER_SFX`), reachable from NPC `Res:19006`'s dialogue `rg5g1_d1` (`SetButton`) (**confirmed** on the data).
- `ExitDlg` (43) only stops the function (`0x476387`), and the window shows what came before it.
- `DelDlg` (44, `0x477CA7`) takes the creature's talk away (its entry's `+0x4C` cleared, `sdk_STAMP_IDX(0, 1)`, `+0x14` bit `0x80000` cleared) and stops the function, whatever came before; what came before still shows.
- `ToBegin` (111) runs the function again from its start without emptying the buttons; no `Dialog:` function holds it (91 other functions do).
- After the run, with a text, the creature makes the window (`cUI_Manager` at `0x756F40`, a `cUI_Tooltip` `UI_WND_TOOLTIP`, `0x75AF90`) at the point (512, 384) of the 1,024 × 768 screen, 640 wide ("The window's layout" below); without a text the talk ends, the function's records having run all the same.
  When the function (`0x46BA90` at `0x52BBB9`) emits no `Text` (`+0x200` bit `0x400` clear at `0x52BBC1`, or `0xAB4974` empty at `0x52BBCD`), `0x52AB70` ends the talk (`0x52BD60`, `+0x152` 2) with no fallback to `UI_WND_BLACKSMITH`, `UI_WND_MERCHANT` or `UI_WND_MASTER` on that click.
  Where such an empty run called `DelDlg`, the creature's talk becomes 0, so the next click opens its service window directly (`0x52A010`, `0x52AE8D`).

### The window and its buttons

- The name is the string of the creature's key, `CreateNPC`'s `0x01` (`sdk_REFKEY`, `0x44A1C0`: `res:17095` the string of `"17095"`), else its type's name; drawn first in the colour `0xFFFFFF80`, then two line breaks and the texts in their order (`0x6E70D0`).
- The portrait is an image of the interface chosen by the creature's type through a table of the client (`0x4345C0`, the type 1 the image 964), an index into the interface's images (`0x9ECEB0`, entries of 0x54 bytes: the index, a TGA's name and a rectangle, as 964's 96 × 128 of `GUI_portraitX34.TGA`), drawn 8 pixels in from the window's corner (`0x6E76C0`).
- The window's layout (`cUI_Tooltip`'s `0x6E7AF0`, run once its contents change; the class's vtable at `0x896B3C`, its draw `0x6E76C0`):
  the text is laid out in the window's width less 16, so 624, and a portrait widens the window by its own width and 16, to 752 with a portrait of 96;
  the window is as high as the text's lines times the font's line and 4, at least as high as the portrait;
  the buttons (the first four of the slots, each with its label's width, `0x6E6D20`) take rows of `Σ(32 + w)/W + 1`, each row a line and 4 more at the window's foot, and within a row the window's width less the labels' is shared out evenly before, between and after them, `(W − Σw)/(n + 1)` each;
  the window then stands centred on (512, 384).
  `cUI_Tooltip::draw` (`0x6E76C0`, `0x6E779D`–`0x6E7816`) passes the text rectangle's top `y` and height unmodified to `cFontTTF2::draw` (`0x64E9C0`) with flags built from base `0x400` plus style bits (`0x500` for dialogues, word-wrapped and justified), never setting the vertical-centring flag `0x80`; dialogue text is top-aligned, not vertically centred.
  **Seen**: measured chapel dialogue windows match the text, portrait and button positions, with 2 extra units below the buttons (docs/re/evidence/netscript.md, "Dialogue window measurements on chapel frames").
  The layout takes the rows of the text and of the buttons alike from one font's height of the letter `A` (`0x6E7BAD`, `0x6E7C5C`), so the 2 units are no line of a font of the buttons' own; their cause is not read.
  The window's ground is black at the alpha 160/255, the name `0xFFFFFF80`, the texts white and justified, a button green (`0x00FF00`) and yellow (`0xFFFF00`) under the cursor, all in AntiquaSSK (font size in docs/re/menus.md and docs/re/interface.md).
  The texts' colours' tags are of three kinds, which `0x673AD0` turns into the renderer's codes `\d`, `\c` and `\w`, read by the text's draw (`0x64E9C0`, **confirmed** by code):
  - `<color=AARRGGBB>` paints the words after it and makes its colour the base, across the line breaks, until another tag;
  - `<colorl=…>` paints up to the text's next line break, through the word wraps;
  - `<colorw=…>` paints up to the next space between words, a wrap or a line break;
  - a line break and the end of a `<colorw=…>`'s word bring the base back, and the code `\r` brings back the draw's own colour and makes it the base;
  - the draw's flag `0x10` makes `<colorl=…>` and `<colorw=…>` do nothing.
  The base (`[esp+0x74]`) is initialized to the draw's own colour (`param_4`, `0x64E9EE`, white `0xFFFFFFFF` for dialogue body text) and updated only by `\d` (`0x6500DF`) and `\r` (`0x650109`).
  **Seen**: `<color=…>` persists across paragraphs until reset by another colour tag (docs/re/evidence/netscript.md, "Colour tag persistence on the first window").
  About the window stand eight `UI_STATIC_BORDER`s (`cUI_Static2`, `0x727B30`, **confirmed** by code): image 21 (`gui_main_03`'s 32 × 6 at (224, 0)) stretched `W − 4` wide at `(4, −4)` on top and turned upside down at `(4, H − 3)` along the bottom (3 below).
  Image 34 (6 × 32 at (120, 112)) stretches `H` high at `x = −4` (4 left) and `x = W` (6 right), and image 55 (`gui_main_02`'s 38 × 18 at (114, 180)) stands at the corners, 13 left and 14 right, 11 above (`y = −11`) and 10 below (`y = H − 8`), stored as top right and turned about across, along or both at the others.
- A click on a button (`0x6E74E0`) hides the window and sends `(9, 0x5D)` to the sound manager (`0x67A7A0` at `0x67ED45`, which plays no click sound and calls `0x693FB0` to stop any active voice-over line) (**confirmed** by code).
  `0x499DA0` then ends the talk of every player's hero (the event `0x10C` of the end) before running the button's function with no creature (`0x46BA90(index, 0, 0)`), the speaker still the dialogue's.
  So the function's own `Text`s and `SetButton`s open no window: a conversation goes on only where the function begins another talk (`Popup`, `NPC_TalkTo`) or gives the creature its next dialogue for the next click (`SetNPCState`'s `0x09`), as the novice's does.
- Without buttons the window closes at the talk's next tick on Enter (`GetAsyncKeyState(VK_RETURN)`) or a mouse button held (`0x655920`, bit `0x100`, `0x52BED1`–`0x52BF32`).
  With buttons, `cUI_Window2::receiveEvent` (`0x726FF0`) dispatches Enter (`0x0D`) to `vtable+0x38` (`0x6E7460`, running button 0 if `+0x2180 != 0`) and Esc (`0x1B`, where not taken by the Esc menu) to `vtable+0x34` (`0x6E74A0`, checking button 1 `+0x2194 != 0` yet still running button 0 `+0x2180`) (**confirmed** by code).
- The talk's end clears the bits `0x80` and `0x10` and destroys the window; the hero, the first button chosen, calls the quests' hook (`0x471790(hero, creature, 0, 0)`).

### The talk's own end, and the world meanwhile

- The creature's talk ends once its partner leaves the talk or stands farther than 1,500 (`0x5370B0`), and after 31 ticks where it opened no window; the hero's ends once the creature's window is gone or the creature leaves the talk.
- Nothing pauses: the talk's steps are the creatures' ticks of the world, which runs on.
- The hero in a talk acts on no click on the world (**seen**: docs/re/evidence/netscript.md, "World clicks, keys and saves while a dialogue is open").
  The world's mouse handler still takes such a click and sends the hero its order (`0x6172C0` calling `0x617030`; engine state `+0x54` lacks bit `0x4000`, on which, as on the cinema bit, the handler leaves at once): it is the hero in its talk that does not act on the order (where its handler drops it is not read).
  The window itself takes only presses inside its rectangle (docs/re/window.md, "The interface's controls"), and clicks inside it off its links do nothing (**seen**: docs/re/evidence/netscript.md, "World clicks, keys and saves while a dialogue is open").
- Keys go on through a talk: Esc opens and closes the menu over a game, P pauses and resumes, and I opens the inventory (**seen**: docs/re/evidence/netscript.md, "World clicks, keys and saves while a dialogue is open").
  `M` alone among in-game letters is blocked while a dialogue with buttons is shown (`0x758379`, `0x17EA2E4`), whereas clicking `UI_TB_MAP` outside the dialogue box opens the world map behind it and `M` still closes it (**seen**, docs/re/evidence/maps.md, "World map key and taskbar button over a dialogue"; docs/re/maps.md, "The window").
  While the menu over a game shows, the dialogue's window is not drawn, though the interface still lists it as shown, and it is drawn again as the menu closes; the dialogue's window takes none of the menu's presses.
  Under the key P's pause the window is drawn, darkened with the rest of the screen under the busy dialog.
- No save is made while the window shows (**seen**: docs/re/evidence/netscript.md, "World clicks, keys and saves while a dialogue is open").
  The rule is `0x75ADB0`'s (**confirmed** by code; docs/re/blacksmith.md, "The Dwarf's smithing"): the window is one of the interface manager's list at `+0x124`, where the manager's maker of a tooltip's window puts it (`0x75AF90`), and any window of that list shown answers that no save is allowed.

### Other records

- `Popup` (95, `0x4A7760`) gives the local hero the named dialogue and a talk with itself (`0x54CBB0(hero, 2)`): its function runs with the hero, the window showing no name and the image of the entry's `+0x48` (the fixed images `0x400` to `0x42A`, `0x457` the hero's class's portrait); then the hero's dialogue is taken away (241 functions, none a `Dialog:`).
  The talk's handler (`0x52AB70`, the hero's own talk's branch from `0x52C758`) reads the entry's `+0x48` (`0x499E90`) before it runs the talk's function (`0x46BA90`), lays the window out, sets the hero's type's portrait (`0x4345C0`) and then the picture of that value (`0x6E8230`), which replaces it (**confirmed** by code); a value below `0x400` or above `0x80000000` shows none.
  `0x6E8230` maps `0x400` to `0x411`, `0x401` to `0x412`, `0x402` to `0x417`, `0x403` to `0x412` to `0x447` to `0x456` in order, `0x413` to `0x419`, `0x414` to `0x423` to `0x46B` to `0x47A`, `0x424` to `0x686`, `0x425` to `0x662`, `0x426` to `0x45F`, `0x427` to `0x42A` to `0x6D6` to `0x6D9`.
  It maps `0x457` to the local hero's class's portrait (types 1 to 9: `0x3C4`, `0x3C5`, `0x3C3`, `0x34E`, `0x383`, `0x3C8` for 6 and 7, `0x6C3`, `0x6C2`); any other value shows none.
  The tutorial's tips set their pictures so: `Hilfetext`'s entry starts at 1042 (`0x456`, a cell of `gui_portraitx70` with no pixel, so the first tip's window is wider by an empty picture), and each base trigger's function sets its own before its `Popup` (the chest's 1030, the class's equipment 1031 to 1066).
  `Dialog:Hilfetext` ends by setting its class's (the Seraphim's 1035) for the next tip, so a tip shows the picture that stood before its function ran.
  **Seen** (the statue of 50,39, docs/re/containers.md, "The stones, the statues and the gravestones"): the window of a `Popup` has no name of its own (`0x52C926`–`0x52C94E`: a talker of class 1, the hero, passes no name, `0x426650`, where another passes its own, `0x44A1C0`).
  Any heading that shows in a `Popup` is its text's own first line, the stones' and statues' texts beginning with the object's name and an empty line.
- The new game's first window is the start script's own: every hero's start script, after its tips' names (the records 39 of `TT_*`) and its dialogue entry `Pre_Tutorial`, ends its setting up with the `Popup` of `Pre_Tutorial`, whose OK runs `Tutorial_Trigger` and whose other button `TT_KEINEMEHR` (the Daemon's `btn_Deamonstart`).
  The engine names no tutorial (no string of it in `Sacred.exe`).
  `Tutorial_Trigger` begins the first tip, `Hilfetext`, with OK and No more Tips (`TT_KEINEMEHR`).
- `NPC_TalkTo` (71, `0x49DCF0`) gives its first `0x01` the dialogue `0x09` and a talk toward its second (`HERO` the local hero), which takes its action 7 toward the first (4 records, none of them naming two creatures).
  It wants both names and a dialogue of the table: of the Seraphim's 4 records, the 3 of one name do nothing, and the fourth, quest 2002's `nein2002`, its giver's "no", has its giver begin the talk again.
  Its first creature takes the talk's start of the mode 1 (`0x49E1BE`, `0x54CBB0`): the action 0, the AI's state 10 in its sub-state 0 toward the second, and its `+0x200` bit `0x10` cleared (`0x54CC08`).
  Its second takes the mode 0 (`0x49E1F7`): the action 7 in its sub-state 1, the AI's state 10 in its sub-state 2, and the bit set (`0x54CCA5`).
  Of the release's trees, its records of `res:Anducar01` and `res:17267` name one creature alone, and only quest 2002's `nein2002` names two (**confirmed** by the scripts).
  The creature's last dialogue's entry loses it (`+0x4C` 0) and the dialogue's entry takes it, as a stamp does.
- `Dialog` (31, `0x48F9E0`) gives the function's creature a dialogue by its `0x16` or `0x01` name or its `0x0B` number (1,870 records, in the dynamic quests' `ToDo` functions).
- `GameActive` (131) is handled in the record walker itself (`0x475D50`, the jump table `0x4784C0`'s entry 131, **confirmed** by code): its `0x0B` value, 1 without one; 0 stands the game's time (`0x6413E0(1)`, `0x641720`), as the options and the busy dialog do (docs/re/menus.md), any other value lets it run.
  The Seraphim's tree holds three: `Dialog:Hilfetext` begins with `GameActive 0` and its buttons' functions (`TT_OK` among them) give `GameActive 1`, so each tutorial tip stands the game while it shows.
- `SetIcon` (86, `0x4A1A50`) writes the entry's `+0x48`, of the first entry of its `0x01` name, case aside, or, without one, of the running dialogue (`+0xA458`), its `0x0B` number; a name the table does not hold is logged.
  The unnamed ones stand in the `Dialog:` functions (213 of the 214 in the Seraphim's tree) and in `QIS_OnEnter901` (`SetIcon 13`), which runs nested from `Dialog:ziel901`'s `TriggerQuest 901` while `+0xA458` holds `ziel901`'s index (**confirmed** by code and on the data).
- `InfoPlayer` (132, `0x4AE350`) gathers its operands' values in order, a `0x01`'s (and `0x16`'s, `0x1D`'s, `0x1E`'s) a text's id, a `0x0B`'s a number, and takes the first for its mode.
  Tags `0x16`, `0x1D` and `0x1E` share the same `+0xA880` / `+0xA460` operand path as `0x01` (`0x4AE3E2`–`0x4AE424`, with `0x16` supplying 0 in `+0xA880`); 0 of the 20 trees' 5,936 `InfoPlayer` records carry `0x16`, `0x1D` or `0x1E` (**confirmed** by code and on the data).
  Modes 0 and 1 post sound manager events `(9, 0xC8)` and `(9, 0xC9)`, which play nothing, and 2 posts `(9, 0xC9)` with 7009 through the music once (`0x1B61`, an id without a music file; **hypothesis**: silent; docs/re/sound.md, "The sources").
  Each of modes 0 to 2 then posts engine event `(0xB, 0x10, 3)` with the second value, its text, which the engine hands the interface's info lines (docs/re/interface.md, "The info lines", **confirmed** by code); mode 3 plays sound 7000 and posts `(0xB, 1, 3)`.
  Modes 5, 6, 7, 10 and 27 are below; 26 has no case (default index byte at `0x4AEB60`, with 4, 8, 9, 11 to 22 and 28 to 99); 23, 24 and 25 play the intro, the Underworld's intro and its extro, and 100 to 107 the chapters' movies `act1` to `act8`, none in a network game (docs/re/movies.md).
  In the Seraphim's tree its modes are 1 (233 records), 0 (116), and 5, 6, 7, 23, 27 and 100 to 103 a few times each.
  The add-on's side quest 7618 asks for the mode 3's sound 7000 as it is entered.
- `InfoPlayer`'s modes 5, 6, 7, 10 and 27 (the jump table `0x4AEB0C`, **confirmed** by code):
  - 5 posts the engine event `(0x13, 4, 1, 0)` (`0x613370`'s case 4, `cEngine::setFadeMode`): the whole screen, the interface with it, fades to black over 2.5 s (`cEngine_renderFadeOverlay` `0x60E060`, alpha `min(255, t·255/2500)` by frame milliseconds) and holds black.
    7 posts it with 0, fading from black back to play over 2.5 s; each starts its time anew, so 5 then 7 at once snaps to black and fades in; neither runs in a network game.
    The start script's 5 and `Pre_Tutorial`'s 7 (with `act1`), Malorka's boat and the cutscenes of quests 45, 55 and 81 use them.
  - 6 leaves the game for the main menu as the Esc menu's Quit does after its OK (`cCommand_armaStop::execute` `0x756250`, the message `0x8001` to `0x811A20`), with no question and no save, the menu on its main screen with no credits; the Ancaria campaign's end runs it after `GameEnd`'s extro (`GAMEEND_WIRKLICH81`), the Underworld's does not.
  - 10 loads the executable's bitmap that its first text names, case aside (`LoadImageA`: `witz1.bmp` the bitmap 125, `witz2.bmp` 124, `witz3.bmp` 126, another name none), and appends it to the engine's list at `0xAD6EA8`.
    While the list holds one, the render thread copies the first over the frame, 1024 × 768 from the top left, in place of the rest of its drawing, and a press and release of the left button via `GetAsyncKeyState` (latch `0xAD6F04`) takes that one off the list (`0x60E76A`).
    The add-on's quest 11105 alone has it: `funnyBook`, the function of the taking of its book (3135), shows the three in turn.
    Whether the world takes the click that takes a picture off is not read.
  - 27 adds 1 to the player's wins of the current difficulty (`0x424CF0` on the statistics' `+0x5704`).
- `SetRgnDialog` (106, `0x465280`) keeps a creature type (`0x02`), a dialogue by name (`0x09`) or number (`0x0A`, with `0x0A:0` setting index 0 to clear) and a region (`0x0B`, 0 for none) in the list `+0x7568` (stride `0x58`).
  It overwrites the first existing entry matching `(entry.region == region || region == 0) && entry.creature_type == creature_type` (`0x465485`–`0x4654C8`), else appends a new entry (**confirmed** by code).
  Across the 20 trees, all 2,560 `SetRgnDialog` records (128 per tree) stand in `StartCode.bin` with tags `(0x02, 0x09)` alone: 0 appear at runtime outside `StartCode.bin`, 0 carry `0x0A` and 0 carry `0x0B` (**confirmed** on the data).
  A creature's talk (`0x549920`) is its `+0x245` where that is above 0.
  Else, alive, without `+0x200` bit `0x40`, of the side `+0x1F0` 3, 7, 8, 12, 14 or 15, with a bit of `+0x1F4 & 0x1006DCF8` and not `0x40000`, and hostile neither way with its controlling player, it returns the first `+0x7568` entry of its type whose region equals its place's (`0x602290`) or 0 (`0x549A23`–`0x549A47`), found anew at each query.
  In the regions 50 to 69 a creature of neither gets a generic line (`NPCUWR_…`) by its type and the chapter's flags, its talk 54,321 running `Dialog:NPC_UW_DLG`, the line in place of its first text.
  The line's rule (**confirmed** by code): at each query `srand` takes the creature's id, so that a creature says the same line while the regions' atmospheres stand, and of `rand()`:
  - in a case of 3 the chapter's line, by the first of the regions 52, 53, 54 and 57 whose atmosphere is 0: the farmers' (kinds 220, 221, 242 to 244, 361, 362 and 368) `11`, the others' `12`; region 55's `21`, the others' `22`.
    Kinds 170 to 181, 214, 215, 356 and 357 take `31`, the others `12` or `22` by a roll; kinds 216 to 219 and 238 take `41`, the others `12` or `22`; past them all `51`;
  - else in a case of 2 the region's, the regions 51, 52, 55, 53, 54 and 56 the lines `52` to `57` in that order and every region from 57 on `58`, the region 50 none;
  - else the kind's, its region's atmosphere `k` 1 below 1, 2 at 1 and 3 above: the farmers' `6k`, the kinds 232, 233, 239 to 241 and 364 `7k`, the kinds of the line `31` `9k`, the kinds 192, 329, 342, 343 and 363 `8k` (`0x549660`), the kinds of the line `41` `ak` (`0x549610`), the kinds 34, 131, 355 and 709 to 714 `bk` (`0x549630`), any other none;
  - each line's number `R(1, 5)`, the name `NPCUWR_<group><n>` written to `0xAB4928` (the formats at `0x95641C` on, as `NPCUWR_11%d`); none written (the buffer's default `Schrott`), the creature has no talk.
  The regions' atmospheres are the interpreter's array `+0x7750`, updated on an inverted `atmo_rg` test by `SetVar` (`0x49B441`), `IncVar` (`0x49CAB8`, `0x49CAC1`), `DecVar` (`0x49D04E`) and `RndVar` (`0x49D64D`) (**confirmed** by code).
  Every variable not starting with `atmo_rg` updates slot `atoi(name + 7)` clamped to `0..149` (the add-on's `atmos_rg<n>` variables parse from byte 7, while no variable in the nine Underworld campaign trees parses to `50..=69`; only `eisrune61` in Ancaria's trees and `Addon/NetScript` parses to 61).
  So in the Underworld campaign every slot in `50..=69` stays 0, keeping chapter 1 and `k` at 1 (**confirmed** on the data).
  In `Addon/NetScript`, killing the Ancaria Ice Dragon runs `IncVar eisrune61 1`, incrementing `+0x7750[61]` to 1 and shifting Underworld region 61's `k` from 1 to 2 (**confirmed** on the data).

### The talks' binds and `SelfTriggerQuest<n>`

**Confirmed** by code unless marked otherwise.

- The compiler gives every quest a function `SelfTriggerQuest<n>` of one record, `TriggerQuest n` (`0x45C73D`–`0x45C7DC`; `SelfTriggerQuestPool<n>` for a pool's quest), so that each tree holds one for each of its quests (601 in the Seraphim's).
- Two records bind such a function, both handled before the walker's dispatch (`0x47578D`–`0x4757DE`) and only while the walker's flag is set, their entries of the jump table `0x4784C0` doing nothing.
  They are `TalkTo` (6, `sdk_DIALOG_CHECK`, `0x491170`), which takes a creature's name (`0x01`, a `res:` name as its shown string) and a dialogue by name (`0x09`) or number (`0x0A`), and `MoveOver` (16, `0x4915A0`), which takes a base trigger's name.
  The flag is the script manager's byte `+0x14`, which only the new game's walk of its start script sets (`0x470AC1`, cleared at `0x470BCB`) and which `SetUpQuest` hands its sections (`0x48F8A6`, `0x46DB20`): so they would bind only in the set-up sections that the start script runs (**hypothesis** that no other writer of the byte exists).
- `TalkTo`'s bind (`sdk_TALKBIND_FIRE_FUNNEL`, `0x463240`) gives the creature the dialogue's entry (its `+0x4C`, `sdk_STAMP_IDX`, the creature's `+0x14` bit `0x80000`) and adds the index of `SelfTriggerQuest<quest>`, the running function's quest, under the key `Talk <name> Dlg <entry>` to the script manager's map at `+0x752C` (`0xAB44AC`).
  That is the same map that the start's records of type 39 fill with the base triggers' functions; `MoveOver` adds it under the trigger's name (`0x4636C0`).
- A talked-to creature's talk, at its end (its talk's step 6, `0x52AB70`, `0x52C364`–`0x52C5CD`, after its window is gone and a button's function ran), runs the first function under its key with the creature (`0x52C503`), the key taken out and put back only where the function did not run to its end; the talk's start runs none (`0x52BDB7`).
- No record of the types 6, 16 or 47 stands in any of the 20 trees (every `FunkCode`, `StartCode`, `QuestCode` and `QuestPoolCode`), so the release binds nothing and never runs a `SelfTriggerQuest<n>`: they are the compiler's leftovers.
  Every side quest of the trees has a `TriggerQuest` outside it.
  Of the Seraphim's 221 campaign side quests, 210 are entered by a dialogue's button's function (`trigger<n>`, `btn_accept_<n>_start`, `trgquest<n>`, 44 of them by another function too), 10 in their own `QIS_OnSetUp<n>` (5081 to 5089, 9522) and one by its base trigger (301); her other 352 are the dynamic quests 2600 to 3056, which never run.

### The icons over the creatures

**Confirmed** by code unless marked otherwise.

- `cCreature_render` (`0x599F2E`) draws an icon over a creature whose `+0x14` has the bit `0x80000`, or whose type's flags (`0x428460`, the types' table `0xAAB5E4`) have the bit 19, which no type of `Items.pak` has.
  The bit `0x80000` is set by every record that gives a creature a dialogue (`CreateNPC`'s `0x09` at `0x483AFF`, `SetNPCState`'s at `0x461F16`, `Dialog` at `0x48FD61`, `SetGroupState` at `0x49F6BB`), by the traders' tags of both (`0x484326` to `0x4843BB`, `0x462400`) and by the stables' horses (`0x63`, `0x484FB9`, `0x4626FC`).
  It is cleared by `DelDlg` and a stamp of no talk (`sdk_STAMP_IDX`, `0x5498F0`).
  Without it, while Alt is held, a creature of the townsfolk's flags (`+0x1F4 & 0x1006DCF8`) whose activity (`+0x261`, through `0x959830`) is 1 to `0x5A` shows that activity's icon instead.
- The icon (`0x499E90(talk, creature)`): `4` where `talk` is 160,000 (`0x27100`) or more, unsigned (the stamps 180,000 of the trader of the tag `0x64`, `HorseMerchant`, and 160,000 or 170,000 of the stables' horses, docs/re/horses.md, and any negative value).
  Else, where `creature` is not null, a trade's: `0x20` for the smiths (`+0x200` bit `0x1000`), `0x21` the merchants (`0x2000`), `0x22` the wizards (`0x4000`) and `0x23` the trader of `0x64` (`0x4000000`); callers that pass null (`0x4FC59E`, `0x52C79F`, `0x54FC05`) skip the trades.
  Else, where the dialogues' table (`+0x755C`) is not empty and `talk` lies below its length, that entry's `+0x48`, the type-40 body's second value as the `SetIcon`s leave it.
  A `talk` of `0` therefore reads entry 0's `+0x48` (`0` in Ancaria's single-player and campaign trees, `10` in Underworld's, `13` in both multiplayer trees), since the loader (`0x45F220`, `0x476A05`) clears only entry 0's `+0` and name.
  Else `0` (an empty table, or an index at or past the table's length, the Underworld generic line's `54,321` among them, no tree exceeding 2,053 entries).
  Across the 20 trees `+0x48` takes only `-1` (`0xFFFFFFFF`), `0`, `1`, `3`, `4`, `8`, `10`, `11`, `13`, `14`, `15`, `18`, `126` and the popups' images `1024` to `1111` (`0x400` to `0x457`), never `0xFFFF` (which `0x4E984B`, `0x52E679`, `0x52F723` and `0x541434` test `0x499E90` against).
- `0x4090D0` draws nothing for 8, 13 and 126, and else picks the image by a switch: 0, 1, 4 and 5 `NPC_DIALOG_01`, `02`, `05` and `07`, tinted `0xFFFFFF00`, and 10, 11, 14 and 15 the same, tinted `0xFF3F3F3F`.
  `0x20` to `0x23` take `npc_dialog_smith`, `trader`, `combo` and `trader` tinted `0xFFFFFF00`, the townsfolk's `sim_*` from `0x40` to `0x5A` and `0x80` to `0x83` untinted (`0xFFFFFFFF`), and any other `NPC_DIALOG_02` tinted `0xFFFF0000`.
  It draws a square from −10 to 10 across and from 20 to 40 up, in the models' units, in the frame of the display's matrix (`+0x250`) at the creature's bone `Bip01 Head`, twice: the image with the tint, then the image again, added in a grey of `(sin(t · 0.005) + 1) · 127` at `t` milliseconds and 100 more for each of the creature's ids.
- The tints show, unlit by the day's light and the dark places (**seen**: docs/re/evidence/netscript.md, "Overhead dialogue icon tints and pulse pixels").

## The dynamic quests

**Confirmed** by code unless marked otherwise; none of it seen in the running original.
The engine keeps a system of dynamic quests, offered by givers that it picks at random among a region's creatures, and in the release none of it ever runs.

### The templates and the table

- A quest's template, a "pool", is an entry of 136 bytes at `0xAAC738`: a number at `+0`, a name at `+4`, the most quests open at `+0x4C` and the count open at `+0x50`, headers of 36 bytes at `+0x58`, and lists of functions: the `ToDo`s at `+0x64`, the successes at `+0x70` and the failures at `+0x7C`.
- Only the script compiler's `QuestPool:` (`0x45A370`, which nothing but itself calls) and a save's load (`0x46772A`) fill the templates, and every tree's `QuestPoolCode.bin` is empty, so the release has none.
  The walker passes over `MaxOffen`, `Rettungsmission`, `ToDoBloecke`, `Schatzsuche`, `Toete_NPC` and `Begleite` (27, 29, 30, 34, 101, 102) as doing nothing.
- The quests made from them stand in the script manager's table at `+0x31C`, records of 52 bytes:
  - `+0` the kind, from the header's `+0xC` (**hypothesis** by the flows below: 1 bring items, 2 bring a creature to the giver, 5 kill, 6 take a hired creature to a trigger);
  - `+1` to `+3` the pool, the header and the `ToDo`;
  - `+4` and `+5` the success's and the failure's functions (`Belohnungen`, 32, `0x490BE0`; `Strafen`, 123, `0x491090`), `+8` the count needed, `+9` 1 where the quest is reported to its giver and 0 where it is solved on the spot;
  - `+0x10` the state: 1 offered, 2 taken, 4 solved, 8 failed, `0x10` failing while the giver's talk runs, `0x20` closed, `0x40` all its targets dead, `0x80` its items in hand;
  - `+0x14` not 0 while it runs, `+0x18` its time limit (`SolveTime`, 122), `+0x1C` its list of entries, `+0x28` the `ToDo`s that `HideTmpToDo` (33, `0x4630A0`) hides.
- An entry of the list (44 bytes) holds an object's id at `+0`, its flags at `+4`, the record's index at `+8`, and 8 words that `SetClientVars` and `GetClientVars` (118, 119) keep.
  Its flags: 1 the giver; 4 a creature to bring (`CreateNPC`'s `0x1A`); 8 an item (`CreateObj`); `0x10` that creature joined; `0x20` the one to report to (`0x70`); `0x40` a hired creature (`0x71`, `SetNPCState`'s `0x71` too, `0x462AC2`); `0x80` a target to kill with every member of its group (`0x72`).
  `CreateNPC`'s tags `0x1A` and `0x70` to `0x72` give the creature the kept bit (`+0x200` `0x200`) and join it to a running record (`+0x14` not 0) whose list holds the creature that the call carries (`[esp + 0x6FC]`), or else the speaker (`+0x75C0`, `DLGNPC`); with no such record it joins none (`0x483D1A`–`0x483F86`).
  Inside that running dynamic-quest record (`-1 < dq_idx < dq_count`), tag `0x72` gives the creature the boss's bit (`+0x1F4` `0x80000`, `0x48407D`), whatever its level, and joins each creature of its group (`+0x249` above 0, through `+0x7510`, up to 1,000 of them, `sdk_JOIN`, `0x48414E`) without the boss's bit (**confirmed** by code).
  Across all 20 trees no `CreateNPC` outside a dynamic-quest `ToDo:` function carries `0x72` (**confirmed** on the data).
  A creature belongs to its record by its `+0x94`, which is −1 for none (`0x44A40B`); its quest's number, which `SetNPCState`'s `0x75` writes at `+0x96` (`0x450E20`), is compared where a trigger reports.

### The maker and the `ToDo`s

- `CheckForQuestPool` (25, `0x490A30`) names a template by its `0x01` name or its `0x0B` number and calls `0x46EDD0`, which first destroys the givers of the quests offered and never taken (**hypothesis**), and then, while the count open is below the most, picks givers at random by weight among the template's creatures alive and in no quest (`+0x200` without the bit `0x200`).
  A template's creatures are those that `CreateNPC`'s `0x15` (the pool, a low and a high, a weight) registered under it (the map `+0x340`, `0x483B16`).
- For each giver, `0x46DFC0` picks a header of the giver's range and a `ToDo` not hidden, adds a record with the giver's entry (flags `0x21`), joins the giver to it, logs `CreateDynamicQuest`, and runs the `ToDo` with the giver for its creature (`0x46E7E0`).
  The giver takes bit `0x200` where the `ToDo` ran to its end, and for kinds 1, 2 and 5 the `ToDo` runs again while it adds no entry.
- A `ToDo` is named `ToDo:-1.<m>` by the compiler (`0x45BA71`), `<m>` its block's number in `ToDoBloecke:`; the runner finds it through the template, not by its name.
  It gives its giver the offer's dialogue with `Dialog` (31, `0x48F9E0`), which wants the function's creature (the walker's fourth argument, `0x4756BB`) and does nothing without one:
  by a name (`0x01`, `0x16`) it takes the first entry of the dialogues' table of that name, case aside, and by a number (`0x0B`) the first entry of that number.
  The creature's former entry loses it, the found entry (above 0) takes its id, its talk becomes the entry (`sdk_STAMP_IDX`) and its `+0x14` bit `0x80000` is set, or cleared for index 0; a name or number not found is logged and clears the bit alone.

### The hook and the end

- The quests' hook `0x471790(actor, id, event, arg)` takes the creature's record by its `+0x94` and returns at once for −1.
  Its events: 0 a talk's end on its first button (`0x52C631`), 1 a talk's start (`0x52BDB7`), 2 an item taken into the inventory or a follower let go (`0x462BD9`), 3 the hero's AI, which changes nothing, 4 a death (`0x52F7D7`, `0x53E95F`), 5 a base trigger, once for each of the hero's followers with the function's quest (`0x598106`), 6 a creature's timer (`0x41717B`).
- By its entries' flags and the record's kind it moves the state: a target's death passes the entry to the next living member of its group and, with none left, marks `0x40`, solving a quest of `+9` 0; an item taken solves a quest of kind 1, or marks `0x80`; a creature to bring that joins at a talk's end takes the state 2; a hired creature's trigger with its quest's number solves kind 6.
  At the talk's start with the one to report to, kind 2 with enough of its creatures in the party releases them to the giver and is solved, kind 1 with enough items takes them and is solved, and kind 5 with `0x40` is solved.
  An offer's talk's end starts its time limit (1,440 to 4,320), and its timer's end runs the giver's talk with state `0x10` and fails the quest.
- Its end (`0x471000`) runs the success's function, or the reward `0x4AC940` without one, or the failure's, and closes the record (`0x20`): the giver loses its talk and its `+0x94`, and takes `+0x200` bit `0x20000000` for the bit `0x200`.
- The table's other readers: the blocks of type 41 (`0x477C10`), `ExitQuest` and `LoseQuest` (`0x46CBE0`), the hero's AI state 1 (`0x53AE9A`), `0x46A910`, which joins again the items and creatures of the quests in progress, the saves (`sdk_SAVELOAD_SERIAL`) and the network's handlers; the quest log and the compass read none of it.

### None of it runs in the release

- With no template, `CheckForQuestPool` finds nothing; besides, all 22 of the Seraphim's tree stand in `DQStartRegion<n>`, and the givers (`DQ<n>_AUFTRAGGEBER1` to `4`) are made only by `DQTrgRegion<n>`, the functions that the runner refuses by their names ("Control flow").
- So the table stays empty, every creature's `+0x94` stays −1, the hook returns at once, and no `ToDo` and no `Dialog` ever runs (**hypothesis** to see in the original: the count of the table's records, `([0xAAD2A0] − [0xAAD29C]) / 0x34`, stays 0 through the play, and the log never shows `CreateDynamicQuest`).
- The Seraphim's tree holds them all the same: 1,870 `ToDo` functions (85 blocks, one copy per each of the 22 pools), each with one `Dialog` by `0x16` naming one of 110 offers of five kinds (`DQ<pool>_BRINGE_NPC`, `_BRINGE_ITEM`, `_TOETE_NPC`, `_TOETE_ITEM`, `_ESCORT_NPC`).
  They hold 748 `CreateNPC`s of `0x72` and 506 of `0x1A`, and the quests 2600 to 3056, which name the givers, hold 704 `SetNPCState`s of `0x75` and 88 of `0x71`.

Not read: the headers' `+8` (**hypothesis**: a level) and the bytes `+6` and `+7` of a template's header; what becomes of the givers not picked (`0x46F240`); whether `0x45A370` is reached through a pointer that Ghidra did not mark.

## `ReplaceSpawn` and `RegionChange`: the world's changes

**Confirmed** by code unless marked otherwise, and **seen** where marked; counts are on the Seraphim's tree.
In both records `0x69`'s number is an area (a sector's `+0xD7`, keyx `+0x2C0`), not a region.

### `ReplaceSpawn`: the fills of an area

- `ReplaceSpawn` (96, the walker's case `0x475BA4`, `0x4A79D0`) appends an entry of `0x3C` bytes to a vector of the interpreter (`+0x394`): a sector by `0x04` (`+0`, `+2`), `0x69`'s area (`+4`, a string read as a number), and up to four `0x02` types replaced (`+8`).
  It also holds up to four `0x19` replacements (a type, a weight and a hostile flag, `+0x18`, `+0x28`, `+0x30`), the flags word of the same tags as `RegionChange`'s (`0x46` giving `0x4000`, `+0x34`), and the side, 1 with `0x08`, else 0 (`+0x38`).
  The word is its tags' bits added up (`0x4A7B1D`–`0x4A7B8B`, **confirmed** by code): `0x12` 1, `0x13` 2, `0x2B` 8, `0x2E` `0x10`, `0x30` `0x20`, `0x2F` and `0x31` `0x40`, `0x32` `0x80`, `0x42` `0x400`, `0x43` `0x800`, `0x44` `0x1000`, `0x45` `0x2000`, `0x46` `0x4000`, `0x4C` `0x8000`, `0x50` `0x10000`, `0x85` `0x2000000` and `0x74` `0x8000000`.
  `0x14` clears the low half of what stands so far; no mode puts another out, as the fill's own tags and `CreateNPC`'s do.
  The side starts at 0 (`0x4A7A38`), so that a record of neither `0x08` nor `0x0E` is peaceful, where `RegionChange`'s keeps −1.
  A record of exactly two `0x02`s and no `0x19` is a pair, the first type replaced by the second, keeping the line's weight and hostile flag; any other record without a `0x19` stores nothing (`0x4A7BC8`).
- Before it appends, it overwrites every entry of the same sector or area with the same types, and then appends all the same, so that a function run twice leaves its entries twice.
  It changes no creature that exists.
- Its one reader is the fill (`FillRegion` 35 and `FillSector` 51, `0x47C610`), and only while an `Enter` runs (the interpreter's byte `+0x12`, `0x47CF39`).
  An entry applies where its sector is the fill's or its area the fill's sector's, in the entries' order, each `0x19` line of a listed type taking the entry's type, weight and hostile flag where given, and the run its side and flags word (docs/re/spawning.md, "A run that a `ReplaceSpawn` changes"); a later entry can swap back what an earlier one swapped.
  The side and the word are the run's whole, in place of the fill's own: the side on every line of the run, the word added to each creature's `+0x1F4` by the creature maker (`0x480FBE`).
  So an entry of `0x08` and `0x46` makes hostile creatures of the word `0x4001` and one of `0x0E` and `0x46` peaceful ones of `0x4000` (**confirmed** by code; docs/re/ai.md, "The guards' mode on a hostile creature").
- `FillRegion` (35) and `FillSector` (51) share the identical handler `0x47C610` (`0x47854C`, `0x47858C` -> `0x477BB5`), spawning creatures immediately across a cell box from `0x04`/`0x0C` and `0x0D` (supporting `DefPos`) or a sector `0x34` rather than storing a per-sector fill rule.
  It reads `0x35` `(min, max, denom)` density scaled over `(x1 - x0 + 1) * (y1 - y0 + 1)` cells (`0x47D3BB`–`0x47D522`), `0x33` `(min_lvl, max_lvl)` (overridden by `SpawnValues` `0xAB7860`/`0xAB7864` when `> 0`), `0x19`/`0x02` creature lines, `0x08`/`0x0E` side, and flags-word tags (`0x47C7FD`–`0x47CA9C`).
  Before spawning, `0x47D17E` requires the sum of `0x19` weights to exceed 1, returning early to `0x47F673` with 0 spawns whenever `sum(weights) <= 1`.
  Across the 20 trees (`29` `FillRegion` records, 0 in Underworld): `Region20Init` holds 1 record in each of the 11 Ancaria trees (`sum(weights) = 29`), and `ZurWaldfeste54` holds 2 records in each of the 9 Ancaria campaign trees, each with a single `0x19` of weight 1 that exits early at `0x47D17E` and spawns nothing (**confirmed** on the data).
  Because no release `FillRegion` runs inside a sector `Enter`, `+0x12` is 0 and `ReplaceSpawn` (`0x47CF39`) never rewrites any release `FillRegion`.

### `RegionChange`: the creatures of an area, and its later ones

- `RegionChange` (116, `0x4ABB60`) changes the existing creatures of its area ("The NPCs that later events remove" below), and its applier (`0x4ABFE0`, the areas 0 to 49) also keeps its pairs in a table of 50 lists of `0xAC` bytes (`+0x1048`), the flags word in each new type's high half.
  Within one function a later record of an area replaces the earlier one's list; one that follows a `call` (the runner sets the running function's index −1 as any function ends, `0x46BDAD`, `0x46BF20`) adds its pairs to it, with no bound on the list's 20 slots.
  The applier adds where the record's index equals the running function's (`0x94E07C`) or that is −1, and the record's index is `0x94E094`, which nothing writes and the image holds at −1, so a record adds exactly while no function runs and replaces while one runs (`0x46BD0D` sets the index as a function begins), whatever function left the list: `BadToGood` replaces `GoodToBad`'s lists.
  A list never added to before takes the record whole; one added to keeps its first record's flags word and side, each pair its own record's flags.
  The record's flags word is its tags' bits added up (`0x12` 1, `0x46` `0x4000` and the rest of `CreateNPC`'s modes, `0x45`, `0x50`, `0x74`, `0x85`), `0x14` clearing the low half; its side 1 with `0x08`, 0 with `0x0E`, else −1; its area 0 without a `0x69`.
- Its one reader is `CreateNPC` (`0x482F41`), for a record that makes no trader and carries `0x6B` of 0, whose value is −1 in a record without the tag (`0x482F28`; **seen**: docs/re/evidence/netscript.md, "GoodToBad RegionChange across sector reload in area 22").
  A creature of a type that the list of its cell's area holds takes the first pair's new type, and the pair's flags word where it is not 0; it keeps the record's side.
  The pair's flags are the low half of its record's word, and replace the low half of the `CreateNPC`'s, their top bit spread over the high half (`SAR 0x10`); the `CreateNPC`'s side then follows from its own tags and the new type as ever.
- Neither reader reads the other's list; both are saved with the game (`0x465690`), and only the interpreter's reset empties them (`0x461040`): no record removes an entry, and `BadToGood`'s `RegionChange` variable set to 0 is the music's (docs/re/sound.md), not this table.

### In the Seraphim's tree

- 351 `ReplaceSpawn`s in 15 functions, 327 of them pairs; 24 of one type store nothing (`GoodToBad`'s five of area 6, `belohnung2411`'s and `belohnung2412`'s seven each, `untote_goodie_wueste`'s five), and none carries `0x04` or `0x19`.
  Two have no tag (`Dialog:DlgHologram50`'s and `ElementAbfrage`'s), which make their runs peaceful with the flags word 0 (**hypothesis**: slips of the scripts, their siblings carrying `0x08` and `0x46`).
  Of the word's tags the records carry `0x46` and `0x12` alone (**confirmed** on the 20 trees): 252 pairs of `0x08` and `0x46` in 11 functions (quests 50, 55, 57, 58, 61, 67 and 9000 and `OMO_trigger_HQ`), and `BadToGood`'s 30 pairs of `0x0E` and `0x46`.
  They also include 19 records of `0x0E` and `0x46` that store nothing (quests 2411, 2412 and 9000), and 43 pairs of `0x08` and `0x12` (`GoodToBad`'s 32 and quest 67's 11) with `GoodToBad`'s five that store nothing.
  The nine trees of the campaign hold the same 351; the two multiplayer trees hold 81 each, the 32 pairs of `0x08` and `0x12` and the 30 of `0x0E` and `0x46` beside 19 that store nothing, and the Underworld's nine campaign trees none.
  No `FillSector` of the 20 trees carries a tag of the word or a side of its own, and the `FillRegion`s, at most three a tree, carry `0x08` and `0x12`.
- 34 `RegionChange`s in 7 functions: `GoodToBad` 14 over 13 areas (4 to 8, 10, 11, 20 to 24, 31), `BadToGood` 13 over the same, `Init55` 3 in area 3, `Init45`, `WillbursTot45`, `feuerrune61` (whose pairs keep each type and only make the creatures hostile) and `untote_goodie_wueste`.
- `GoodToBad` (from `WillbursTot45`, quest 45) turns the soldiers 279, 286, 288, 295 and 297 of its 13 areas into the hostile 276, 277, 278, 287 and 296 where they stand, and swaps the same types in the fills of areas 2, 4, 5, 7, 11 and 24.
  Its lists turn none of their later `CreateNPC`s, which carry no `0x6B` of 0 (the tree's one record of `0x6B` 0 is `Help11`'s, of type 700, which no list holds, and 718 carry 1).
  `BadToGood` (quest 72) turns them back and reverses the lists and the fills of areas 4 to 7, 11 and 24, so area 2's fills stay swapped and area 6's hostile soldiers turn good though `GoodToBad` never swapped them there.
- `Init58` (quest 58) makes the fills of the areas 1 and 10 the hostile undead (the skeleton warrior 32 and the types 33, 34, 44, 48, 64, 66, 80 and 81, in place of 23 types) in the guards' mode, for good.
- **Seen**: `GoodToBad` turns existing area 22 soldiers hostile, while reloading the sector respawns peaceful soldiers of their original types (docs/re/evidence/netscript.md, "GoodToBad RegionChange across sector reload in area 22").
  A creature that `RegionChange` changes keeps its existing stats without recomputation (`0x4ABFE0` updates only type, model, `+0x1F4`, side and equipped items' types, **confirmed** by code).

`0x182EBEC`, by which `ReplaceSpawn` posts its entry over the network (`0x1CF`), is the byte of a network game (docs/re/saves.md, docs/re/menus.md).
A fill's bare `0x02` lines are replaced only as far as they stand among its first lines by the count of its `0x19` ones, which no record's do, none having a bare line (docs/re/spawning.md, "`FillSector`", 4).
`RegionChange` (`0x4ABFE0`) walks only live `cObjectManager` objects and never reaches unloaded sectors' kept creatures (`+0x5A0`), which return unchanged (**confirmed** by code).

## The community's quest defects

**Confirmed** by code and on the 20 trees' scripts unless marked otherwise.
The quests are named by their numbers, the community's names beside them only to identify them; the day counts that their strings state were read on the English `global.res` and are given as numbers.

### `SetDrop`'s one entry per creature

- `SetDrop` (137, `0x4AFFF0`) keeps at most one entry per creature type in its list.
  With two types, the creature is the one whose category (`+0x2E`) is 2, 3 or 32 (`0x426610`).
  It finds the list's entry by the creature alone, and with a chance of 0 removes it, else overwrites its chance and its item; only where no entry names the creature does it append one, and a chance of 0 then appends an entry of chance 0, which drops nothing.
- The quests' collecting lists (`SetOnCollect`, `+0x7620`, `0x4AAAE0`) are kept by item, so each quest still counts its own item; only the drop is shared.
- Each quest of the pairs below gives, in its `QIS_OnEnter<n>`, a `SetOnCollect` for its item and a `SetDrop` of its creature and item, and in the function that its count runs (`ot_<n>` or `oc_<n>`) the same `SetDrop` with the chance 0.
  So of two quests that name one creature type, the one entered later overwrites the earlier one's entry, whose item stops dropping; and as the later one reaches its count, its chance 0 removes the creature's entry, so the earlier one's item never drops again and that quest cannot be finished by drops.
- Over all 20 trees exactly five creature types are named by `SetDrop`s of more than one quest, the five pairs that the community reports:

| Quests | Creature types | Items and chances |
|---|---|---|
| 15015 (Stolen Iron Bars), 10259 (Collect Orc Rings) | 38 | 6005 at 75 %, 4931 at 65 % |
| 15052 (Ornate Staff of Rituals), 15028 (Books of Faith) | 312 | 6025 at 75 %, 5162 at 75 % |
| 15067 (Antidote), 15072 (Special Flavor) | 99 | 1355 at 75 %, 1331 at 75 % (the item named first, the types swapped by the handler) |
| 7618 (A Brother in Need), 7620 (New Potions) | 178 to 181 | 5142 at 80 %, 1330 at 80 % (four records each) |
| 15080 (The Epidemic), 7630 (Salvation of the Doomed) | 94 | 1366 at 75 %, 4937 at 50 % |

The first three pairs are in all 20 trees, the fourth in the ten Underworld trees and `bin/NetScript`; quest 15080 is in both campaigns' trees and 7630 only in the Underworld's, so the last pair clashes there alone.
- The defect is the scripts' data, two quests on one creature type, meeting the handler's one entry per creature, which the client makes so; whether the designers expected one quest at a time is a **hypothesis**.

### `SetTimer`'s minutes and the calendar

- `SetTimer` (56, `0x4982D0`; the walker's case at `0x475A2C`) takes a function's name (`01`), the timer's id (`0B`, at least 0) and a time above 0 (`38`), and stores the id, the time and the moment it is set, `((((year·12 + month)·30 + day)·24 + hour)·60 + minute)` of the clock; a timer of the same id is replaced, which starts it anew (`0x417710`).
- At each minute that the clock completes (`0x416F00`; not at the minute that ends a day), the first timer whose time is at most the clock's count less its moment runs its function, unless the function's quest is finished (the flag 2), and every timer of its id is removed after it ran, so that a function that sets its own timer again loses it.
  The scan then starts again from the list's first, so every timer due runs in that minute.
  Nothing else runs them: `0x416F00` is reached only from the clock's advance (`0x4176C0`), so the timers stand while the clock stands, at rates of 0 that only a write past the clock's setters makes (**confirmed** by code; docs/re/daynight.md, "The clock").
  The function runs by its name (`0x46BF40`), so only while its quest is set up (`0x46BA90`); an id of `0x10000000` or more names a creature, with which the function runs, after the quests' hook `0x471790` with the event 6.
- `DelTimer` (57, `0x4985E0`, `0x4177E0`) takes the first timer of its id (`0B`) out, the list's last moved into its place.
- So `38` is in minutes of the game's clock: 1,440 a day, 4,320 three days, 10,080 seven (a game day lasts 1 hour of unpaused play at rate 1.0; docs/re/daynight.md, "The clock").
- The count takes months of 30 days and years of 12, but the date's carry (`0x416DA0`) makes eleven months of 29 days and the fifth of 34.
  So the count leaps a day ahead at the end of each other month, falls four days behind at the end of the fifth, and 31 days ahead at the end of the year: a timer across such an end runs a day early, four days late, or at once (not yet seen in the running original).
- The `IF` tags `0x49` and `0x4A` test that a variable's bit is set or clear, both false where the variable is missing (`0x4987B0`).

The quests whose time the community reports:

- **1202 (Magical Thistle)**: `QIS_OnEnter1202` sets `zeit1202` for 4,320, three days; it sets bit 4 of the variable `1202`, takes the target NPC's health to 0, writes the failure in the log and loses the quest, and the giver's dialogue at bit 2 deletes the timer.
  The giver's start dialogue (`R12NQ02_NPC_Auftrag_Qstart`) states four days, the log's start (`R12NQ02_Log_Qstart`) and the giver's dialogue while the quest is open (`R12NQ02_NPC_Auftrag_Qoffen`) three: the timer agrees with two of the three, and the report is the start dialogue's number.
  The same in the 11 trees that hold the quest.
- **1803 (Kalim-Khor)**: `QIS_OnEnter1803` sets `zeitum1803` for 4,320 where bit 9 of `1803` is set, which `take1803` sets as the item 6068 is picked up before the quest is taken, and for 10,080, seven days, where it is clear, the usual way from the giver; `take1803` does not start it again once the quest is open, and `exit1803` deletes it.
  Only the giver's start dialogue (`R18NQ03_NPC_Auftrag_Qstart`) states a number, three days, so the usual way lasts seven days where three are stated; the report's "about 8" being the seven read loosely, or the count's leap at a month's end, is a **hypothesis**.
  The same in the 11 trees that hold the quest.
- **1102 (Compromising Situation)**: `QIS_OnEnter1102` sets `Zeitum1102` for 1,440, one day, which writes the failure in the log, sets bit 3 and loses the quest; `extquest1102` deletes it.
  The giver's start dialogue (`R11aNQ02_NPC_Auftrag_Qstart`) states one day, so the data does not explain a limit of three days never announced, nor can the count's drift, at most four days at the fifth month's end.
  The quest beside it, 1101 (Blackrobes), has a limit that no string of it announces (`QIS_OnEnter1101`, `Zeitum1101` for 1,440); that the report confuses the two, or that a save and a load set the date back, is a **hypothesis**, and the original is to be checked: 1102 taken, the date noted, and `Zeitum1102` seen to run.

### The handlers that these quests rely on

**Confirmed** by code and on the 20 trees unless marked otherwise.

- An `IF`'s tags (`0x4987B0`) are tested in their order, all of them to hold: `0x48` holds where a variable equals the number, `0x6D` where it is greater and `0x6E` where it is less, each false where the variable is missing.
- `0x3A` takes a creature (`HERO` for the local hero) and an object's name, and holds where the object is in that creature's inventory (its 256 slots, compared by the object's key); for the local hero it also tests the main quest items list (`0x498860`, `0x4988B4`; "The log's quest items (10260)" below).
- `0x40` holds where the named creature is in the local hero's list of followers (`+0x39C`, entries of 9 bytes, the id first), or is its horse (`+0x570`, which `0x55C630` answers; docs/re/horses.md); a name that no creature has is false.
  The tag stands 1,614 times in the 20 trees: the followers' remarks as the hero enters places (`*_audiomeldungen`), the region borders' `OMO-1leave_rg1`, and main quests' triggers such as the Seraphim's `OMO44nachkrahfels44`, which turns the compass to Baron DeMordrey only with Wilbur following.
- `QuestBook` (53, `0x496080`) takes the text (`0x01`), the quest's number and the line's index (the two `0x0B`s), and finds the quest's entry in the log (the vector at `+0x424`, entries of 0x174 bytes, the number at `+8`): an index divisible by 10 sets the entry's title (`+0x24`), another writes the text into the first free one of its ten lines (`+0x28`).
  It tests none of the quest's flags, so a line still goes into the log of a quest finished or lost, and nowhere for a quest never entered, whose entry its entering makes (`0x46C160`); an eleventh line is dropped.
  The text may come as `0x16`, `0x1D` or `0x1E` too, and the quest and the line as a pair `0x04`; no text, a quest or a line below 0, does nothing; a second title takes the first's place.
- `SetQuestInfo` (87, `0x4A6EA0`) sets the chapter (`+0x16C`) of the entry of the running function's quest (the manager's `+0x18`) to its last `0x0B`, which the quest book's bookmarks follow (docs/re/questbook.md); a quest's entry takes the chapter of the player's newest main quest's entry as it is made (`0x46C160`), and its `+0xC` bit 0, which no save keeps.
- `SetTimer` keeps the last `0x0B` as the id and the last `0x38` as the time, which start at −1 and 0 before its tags are read (`0x4982D0`, at `0x49830A` and `0x498315`), and sets no timer where its name is empty, its id below 0 or its time not above 0 (`0x49839A`–`0x4983BB`): a record without `0x38` sets none.
  The name's first byte starts as the character `0` (`0x49831C`), so that a record without `01` would pass that test, named by that character and what the stack held after it.

### Moorbrook

- **9009 (Whisky Supplier)**: `QIS_OnEnter9009` creates the barrel 17542 (item 6081), whose function `rg22_goodie1_start` (`0x41`) sets bit 25 of `goodies`, and the win is the target's branch on that bit.
  The target's dialogue, `Dialog:rg22_goodie1_ziel`, tests `0x3A` of the barrel 17713 first, which quest 2203 gives as its reward (`exit2203`), and offers to buy it; while the hero carries it the branch of bit 25 is never reached, and selling it frees it, or drinking the supplier's own barrel 17562, whose `Fass_gesoffen` deletes 17713 too.
- **2203 (Pure Water)**: `Region22Init` creates its six objects (item 6081, `0x41` `obj2203`) and its hostile target 17260 (`0x05` `tot2203`).
  `obj2203` counts the variable `2303a` whatever the quest's state, setting bit 3 of `2203a` at a count of 6, or bit 3 of `2203`, the win, where bit 3 of `2203b` is set; `tot2203` tests bit 3 of `2203a` first, which sets the win, ahead of the branch that triggers the quest where the target is beaten before it is taken.
  So with the objects taken before the quest and the target killed after them, the giver offers the win with the quest never entered: its `QuestBook` lines go nowhere, `ExitQuest` does nothing, and `QIS_OnExit2203` never runs (that the objects can be taken first is unconditioned in the data, not seen in play).
- The count `2303a` is also set by `Dialog:ziel2303` (bit 2), a dialogue of R23NQ03, which has no quest file, once: the same branch sets bit 2 of `2303`, which sends the dialogue's next showing elsewhere.
  `SetVarBit` ORs the bit in ("Variables and groups"), so with k of the six objects taken as it runs, the count becomes 4 or 5 for k = 0 or 1 and `obj2203`'s `== 6` holds at the second object; 6 or 7 for k = 2 or 3, with no test run, so that the quest cannot be won; and nothing changes for k = 4 to 6.
  Nothing reads that bit: the five records of `2303a` in each tree that holds the quest are the start script's `SetVar 0`, `obj2203`'s `IncVar` and two tests, and this `SetVarBit`.
- The same in the 11 trees that hold the two quests.

### The log contradicting itself

- **1303 (Goods Messenger)**: `zeit1303`, set for 4,320 minutes by `QIS_OnEnter1303`, writes the failure line and then `NQ_Log_Qend`, the generic completion line, and sets bit 3, on which the giver's branch writes `NQ_Log_Qfail` and loses the quest.
  The target 17177 keeps its dialogue `ziel1303`, which tests nothing: after the failure it still writes `NQ_Log_Qend`, and its button `exit1303` gives the reward and exits the quest that the timer did not lose.
- **7619 (Death to the Dead)**: `QIS_OnEnter7619` hires its follower 19545 and gives him the death function `od_threepwood_7619`, which writes the failure line, shows the failure and loses the quest, and which nothing takes away.
  `od_7619` runs at each death of the group 761901 and, the whole group dead, shows the completion while the quest stays open until the follower's button `btn_ok_threepwood_7619_c`.
  His death between the two loses the quest after completion, and after the button writes the failure line after the win, `LoseQuest` doing nothing to the finished quest (his death as a follower being likely is a **hypothesis**; `0x39` lets a follower go, "`SetNPCState`" below).
  The same in the 10 Underworld trees and `bin/NetScript`.
- **5005 (Pony Express)**: at the last leg the mage 17277 takes the dialogue `dlg_zwischenpe`, whose branch on bit 5 runs `exitpe`; `losepe`, which `timepe` starts 5 minutes after a leg's time runs out, writes the failure lines, loses the quest and removes the stations 17763 to 17766, but does not give the mage his dialogue back, which `exitpe` does (`NPC_Dialog_Magician`).
  So after a failure on the last leg the mage still offers `exitpe`: the win line and `NQ_Log_Qend`, which `QuestBook` writes whatever the quest's flags (below), while its reward does nothing, `LoseQuest` having set the quest's flag 2 ("The rewards" above), and `ExitQuest` nothing to the lost quest either.
  The same in all 20 trees.
- **10255 (Arachnophobia)**: each of its seven spider areas spawns a spider and calls `LoseQuest_10255`, which writes the line `DQ_10255_LOG_LOSE2` and gives the giver the dialogue `dlg_10255_Lost`, but has no `LoseQuest`, so the quest stays entered; its restart (`btn_accept_10255_REstart`) and its win (`btn_ok_10255_sieg`, which exits it) write no line.
  So after one failure the log's last line stays the failure line, even once the quest is won (that the report means this line is a **hypothesis**); under its siblings' names (`DQ_<n>_LOG_SIEG`, as 10258 and 10261 write) the file has no line of its win or restart.
  The same in all 20 trees.
- **1401 (Ancarian Snow)**: `QIS_OnEnter1401` sets `zeit1401` (the id 1401) for 1,440 minutes, whose one record writes `NQ_Log_Qend`, and only `OMO1401tgilde1401` deletes it: the trigger `tgilde1401` with `0x40` naming 17180, the hero entering the area with him among its followers.
  So a day after the start without that, the log says the quest is completed while it stays open, with no bit, reward or `ExitQuest`; the follower's death (`tot1401`) writes the failure line and leaves the timer running.
  `tot1401`'s `SetTimer` (`hinterhalt1401`) carries two `0x0B`s, 1401 and 4320, and no `0x38`, so that it sets no timer and his death brings no ambush; that 4320 was meant as the time, the record then replacing `zeit1401`, of the id 1401, with `hinterhalt1401`'s ambush at the hero three days on, is a **hypothesis**.
  The same in the 11 trees.
- **1001 (Captain Pigface)**: `QIS_OnEnter1001` writes `R10NQ01_Log_Qziel01`, the line of the kill, and points the compass at the target 17041 where bit 20 of `1001` is clear (`0x4A`), as it is while the target's item 6046 is not taken (`take1001` sets it): a quest taken the usual way logs the kill at once while the target lives, and one triggered by the item's taking gets no line of the kill.
  The same in the 11 trees.
- In the 11 trees, quest 1401's soldier 17181 names the death function `attack1401`, which no tree defines, while `attacke1401` is defined and named by nothing; the 13 smugglers of `Region13Init` (the groups 14011 and 14012) name `0x60` `schmugler1402`, while the function is `schmuggler1402`.

The log window shows a quest as running, lost or won by its state, an icon of each in its row and an ended one's colour (docs/re/questbook.md, "The left page"), whatever its lines say; `SetNPCState`'s `0x39` lets a follower go ("`SetNPCState`" below).
An object's `0x41` function runs as it is picked up ("The log's quest items (10260)" below; **seen**: docs/re/evidence/netscript.md, "Pickup 0x41 function on quest 15001's plant").

### The NPCs that later events remove

**Confirmed** by code and on the 20 trees' scripts unless marked otherwise.

- `SetGroupState` (73, `0x49E760`; the walker's case at `0x475ADB`) with `0x51` destroys every living creature of the group that its `0x11` names, wherever it is ("Variables and groups"); `DelNPC` (55, `0x497F80`) destroys the creature that its `0x01` names and takes the name out.
  Neither runs the creature's death's functions ("The deaths' functions").
- `RegionChange` (116, `0x4ABB60`, applied by `0x4ABFE0`) takes pairs of types (`0x02`, from and to) and a number 0 to 49 (`0x69`), compared with the byte `+0xD7` of the creature's sector (`0x622D50`), the area (keyx `+0x2C0`, copied from `keyx +0x1E9` to `sector +0x17C` at `0x638160`, **confirmed** by code).
  It skips an object of another area, a trader (`+0x200` bits `0x4007000`), or one of `+0x2B7` bit `0x08`, which `0x6B` above 0 sets; the others take the pair's second type, the record's flags word (keeping `0x2000`), and with `0x08` a hostile side (2, or 14 where `+0x1F0` is 7) or with `0x0E` a peaceful one (3, or 7 with the guards' mode `0x4000`), their items of the pairs' types swapped too.
  It reads no `0x6B` of its own, so the `6B:0` of quest 55's three records does nothing.
  It walks every object of the world's list (`0x5FE6D0`, `0x5FE000`), and for each the pairs in order, so that a pair whose new type is not 0 turns the type the object has then, a later pair the type an earlier one gave; an object that is no creature takes the type alone.
  At each turn of a creature, a record's flags word other than 0 replaces the creature's (its `0x2000` kept), and the side follows only where its hostility to the hero differs from the record's.
  Each of its 19 items' slots (`0x556F50`) applies every pair in order to the item's type without skipping `to == 0` in the inner item loop (`0x4AC33B`–`0x4AC3C3`, **confirmed** by code).
- **301 (Orcs!)**: `Region3Init` creates its farmer 17033 and his daughter 17032 with four cows in the group 3012, in area 3, whose dialogues hold the win once its orcs (the group 301) are dead.
  `Init55`, the start of quest 55 (the button of `Dialog:DlgPrinzValor55`), removes the groups 3012 and 301 with `SetGroupState` `0x51`, testing nothing of 301: an open 301 whose orcs are beaten but whose farmers are not yet spoken to stays entered and cannot be won; with its orcs alive its timer still loses it.
  It removes quest 302's cattle (the group 302) and robbers (3021) too, but not its giver 17029, and 302's ending runs through its death functions `tot302` and `tot2_302`, so an open 302 stays entered, for the removal runs none of them.
  That the community's "start of act 2" means quest 55's start is a **hypothesis**.
- **501 (Nucquam Astralis)**: `Region5Init` creates its Lady 17070 and Lord 17071 in the group 501, in area 11, through whom both its wins go.
  `NimmtDaemonenhorn`, the end of quest 55 (`Dialog:Cinematic2`), removes the groups 501, 551 and 50013, testing nothing of 501; its ghost 17069 stays, but offers the win only once the group 501 is dead (`tot501`), so an open 501 cannot be won after quest 55, for the removal runs no `tot501`.
- **1702 (Robber Baron)**: `Region17Init` creates its target 17215 hostile (creature 296, with the death function `tot1702`, which drops the item 6065 that the win needs), in area 31.
  `BadToGood`, which only quest 72's `ScriptAnimShareef` calls (The Forge of the Ancestors), has a `RegionChange` of area 31 with the pair (296, 297) and `0x0E`, which makes him a creature 297 of the peaceful side, testing nothing of 1702, so that the item can no longer be won by fighting him.
  This holds where `Region17Init` ran before the forge, as the first sector of the region 17 came near (docs/re/spawning.md, "The sectors' functions").
  Of the named `CreateNPC`s of the Seraphim's tree he is the only quest target of area 31 so changed, and `BadToGood` makes the bounty targets 18708 and 18712 of `Kopfgeldauswahl` peaceful too (that it blocks an open bounty is a **hypothesis**).
- **670 (Glubba-Jar)**: `Init81` takes the dialogue of Glubba 18308 away and his health to 0 only where bit 1 of `670` is clear, which only `QIS_OnEnter670` sets, so he dies only where 670 was never entered: the data leaves no quest taken unfinishable, and the report fits a quest declined or never offered (**hypothesis**).
  But `QIS_OnEnter670` gives him the death function `lose670`, which is empty, so his death as a follower leaves 670 entered with no way to finish (**hypothesis**: that `0x6B` 0 lets him die), and `QIS_OnLose670` writes the completion line on a loss.
- **1202 (Magical Thistle)**: `ok1_602`, the button of quest 602's `Dialog:ziel602` once its knight 17136 is beaten, walks 17136 once, and then names 17163 in its three `NPC_Goto`s, its `Partikel` and its call of `ritterweg_602`, which deletes 17163 (`DelNPC`).
  17163 is quest 1202's target (`Region13Init`, in area 22, some 1,470 cells from the knight), whose dialogue holds 1202's win and then a trade, and nothing in 602 tests 1202: beating the knight before 1202's end deletes its target, and the quest stays entered, neither won nor lost, once its giver has deleted its timer; after its end, the trader is gone.
  That 17163 is 17136 with two digits swapped is a **hypothesis**: the function's name and its first `NPC_Goto`, which names the knight, support it.
- The functions above are in the 9 trees of the Sacred campaign (`Init55`, `NimmtDaemonenhorn`, `ScriptAnimShareef`, `Init81`) and the side quests in 11 (those and `netscript`, `addon-netscript`).
- The group number 5001 is named by quest 501's 13 ghosts (`QIS_OnEnter501`), quest 5002's camp, the seven NPCs 17691 to 17697 that `Region20Enter` and `Region21Enter` make, and quest 5002's test (`od_5002`), attacks (`timer2_5002`, `OMO5002Hinterhalt5002`) and removal (`schatzsucher5002`).
  The groups are global by number ("Variables and groups"), so 5002's test answers alive while any of 501's ghosts lives, anywhere, its removal destroys them, and its attacks send group 5002 at them; nothing else names the group, so 501 itself never counts them.
  `QIS_OnEnter501` also creates again the four ghosts of the group 551 that `Region5Init` made, so `exx501` waits for eight.

`0x549080` answers whether a creature lives, and the event `0xC` is the FX event sent to the object 780 made at each member ("`SetGroupState`, `DelNPC`, `SetOnKill` and `SetOnCollect`" above).
A removal runs no death's function, and a `DelNPC` runs none either: it destroys the creature (`0x463A70`), which calls no runner ("The deaths' functions" above).

### Order traps

**Confirmed** by code and on the 20 trees' scripts unless marked otherwise.

- `SetObjState` (2, `0x48AE90`) resolves its `0x01` name through the scripts' map of names (`+0x7668`, `0x464BD0`), which answers the id kept for the name without testing that its object still exists, and else scans the objects by their keys.
  For an object found, `0x07` clears bit `0x8000` of its trigger's state (the object's `+0x34`, `0x634150`, the word at `+0x0A`) and `0x06` sets it; `0x0F` and `0x10` set and clear bit 0.
  `CreateTrigger`'s `0x2C` (`0x496520`) clears bit 0 and sets `0x8000`, and `0x2D` clears `0x8000`: a trigger made with `0x2C` is closed and locked.
- `SetTriggerState` (49, `0x4968A0`, the walker's case `0x476138`) makes a whole new state word of its tags, none without one: `0x06` and `0x2C` set the bar `0x8000` and clear the open bit 0, and `0x07` and `0x2D` clear the bar (clearing it from the trigger first).
  `0x0F` and `0x26` set bit 0, `0x10` and `0x27` clear it, and `0x0B` gives the word; the word replaces the trigger's state.
  Its trigger is that of the building at a cell (`0x04`: `0x6354D0`, `0x635E50`, the building's `+0x27`), else the trigger of the name (`0x01`) in the interpreter's list of triggers (`+0x765C`, entries of 0x48 bytes, the trigger at `+0x40`, its object at `+0x44`), whose object, opened or closed, plays its clip 170 or 171 and its sound (`0x695800`).
  By a name it takes only an entry of that list, the name compared without case: a name that the list does not hold changes nothing and is not kept for a later trigger, unlike the state that `SetObjState` keeps for a name not yet held (below).
  The list's entries come from `CreateTrigger` (`0x496520`), which adds its name with its new trigger and keeps the trigger of a name already held unless that one is 0 or −1, and from `CreateObj` and a sector's `Enter` (`0x487FA5`, `0x495155`), all through `0x464760`; the save keeps the list (`0x46637B`, read back at `0x468C25`).
  So a `SetTriggerState` by the name of a trigger that a sector's `Init` makes does nothing before that `Init` has run.
  The Seraphim's tree holds 150: 35 by a name (`Init57`'s `KanalisationTür`, the sewers' door to the catacombs, unbarred and opened; `LindwurmPass`; `WachenPrinzValor`) and 115 by a building's cell with a word of 1 or 2.
  Those by a name set 20 triggers: 10 that the start script makes, 4 made by the function setting up their quest before it (`Region16Init`'s `nogo1603`, `Region18Init`'s `quest1802`, `Region20Enter`'s `tr_5001_stopper1` and `Region21Enter`'s `tr_5002_stopper1`).
  They also set `Region26Init`'s `trigger6001`, whose quest `Region26Enter` sets up, and 4 that quests' and other functions make.
  The one that a sector's `Init` makes, `Sector13062Init`'s `64`, is set only by `waldfeste`, which only the chapters' skip `kap55` calls; the `kap` functions and those that call them (`hure`, `hauptstadt1`, `buch` and others) are named by no record but their own calls, a debugger's.
  The buildings' by a cell: the word replaces the building's state as the hero's steps replace it (docs/re/movement.md, "Changing layers"), so the last change stands, a step out of the building leaving it 1, and its parts of that mask are drawn (docs/re/drawing.md, "Buildings: masks and layers").
  The 115 of each class's tree of the campaign are the land's banners, 52 buildings that `GoodToBad` turns to the state 2 (the dark banner) and `BadToGood` back to 1 (the green one), main quest 59's eight buildings of rocks in the pass, main quest 65's gate of sector 55,20, side quest 1603's crates and one of `waldfeste`.
  A save keeps building states set by `SetTriggerState` (**seen**: docs/re/evidence/netscript.md, "Building banner states kept across save and load").
  For a named FX object (a `cObjectFX`), the tag `0x3C` sends the object's handler an FX event of the object's own kind (`0x4B2F20` reads its `+0x44`) with its `+0x3C` 1, its point and direction 0 (`0x48B8C4` to `0x48B95E`), which a kind's case may take for a signal: the forge's elements fade by it (docs/re/effects.md, "The forge's elements").
- On a name that the map does not hold, `SetObjState` keeps the state in a list by name, the first kept and a later one dropped; on a name whose id has no object any more it does nothing, neither applying nor keeping the state.
  `CreateObj` (`0x486BAD`–`0x486CB2`) scans `this+0x7520` case aside (`0x859690`), copies any kept open or lock word (`!= 0xFFFF`) into the new object's state, and removes the entry (**confirmed** by code).
- `CreateObj` (`0x485C10`) during the start's walk (the script manager's byte `+0x14`) keeps a container (category 4) of a `Take:` name, whose own name stands in the list of triggers and whose sector no `Enter` has marked, in the interpreter's list `+0x364` instead of making it.
  That sector's `Enter` makes it, shut where its trigger was never opened, else emptied (`+0x14` bit `0x4000`) and posed open (docs/re/fight.md, "Doors in the way").
- `CreateObj` (`0x485C10`) sets bit `0x80000000` of an object's `+0x14` while an `Enter` runs (the interpreter's byte `+0x12`), and the sector's exit (`0x4954C0`) destroys such objects (`sdk_DESTROY` from `0x495E7B`), whose cleanup (`0x463A70`) erases the key from the map of names only where `+0x14` bits `0x90000000` are clear (`0x463AE4`).
  Before removing the object (`0x5FC8B0`) and calling `sdk_DESTROY`, the sector exit (`0x4954C0` at `0x495C7D`–`0x495D00`) looks up the object's `sdk_REFKEY` (`0x44A1C0`) in `+0x7668` and erases it (`0x4BDB60`), so an `Enter`-made door leaves no stale entry in the map of names when its sector unloads (**confirmed** by code).
- `sdk_ENGINE_TP` (`0x54D9D0`) does not place a creature of `+0x14` bit 2 whose slot 18 (`+0x1EC`, `0x556F50`) holds a horse (`0x4266F0`) or the type 1879: it teleports that instead and answers 1, whatever the horse's teleport answered (`0x54DBAC` to `0x54DC34`).
  The horse's teleport answers 0 and moves nothing into a dungeon's sector (`0x63D1C0`, `0x622E20`), else the horse brings its rider; `Teleport` (46, `0x491D40`) tries other cells only on an answer of 0, so a mounted hero sent into a dungeon stays where he is, and nothing is logged.
  `+0x14` bit 2 marks an object out of the world, as a rider is (`0x5FC8B0`, `0x5FCCB0`); slot 18 holds the mount, the dismount `0x551E40` emptying it (docs/re/horses.md).

The quests:

- **2411 (Scroll of Mhic'Dar-Mon)**: its door `R24NQ11_Tür` (item 5700) is made by `Sector38094Enter` on the trigger 519, which `Sector38094Init` makes locked, and unlocked by name by `QIS_OnEnter2411`, at the giver in sector 54,56, and by `OMO-1Goodie_02_rein`, the cave's entrance, where bit 1 of `2411` is set and bit 2 clear; the scroll behind it is made by `QIS_OnEnter2411` whatever the order.
  The quest taken first, its unlocks meet a name never seen and are kept in `+0x7520` for the door that the next `Enter` makes (**confirmed** by code).
  Because sector exit (`0x4954C0` at `0x495C7D`–`0x495D00`) erases the door's key from `+0x7668` as the 3 × 3 changes (docs/re/spawning.md), unloading leaves the name absent rather than pointing to a dead id (any trap in 2411 or 2201 has another cause, not read).
- **2201 (Spider Monster of Moorbrook)**: the same pattern: its door `R22_NQ1_Tür1` (item 5707) is made by `Sector94054Enter` in the dungeon R22.1b on the trigger 1099 that `Sector94054Init` locks.
  Its only unlock is the bit-11 branch of `postchange2201`, as item 6079 is taken from the giver's corpse, on the path that answers the target's dialogue with `change2201`; the path of `nochange2201` is won at the giver without the dungeon, as the community reports declining to avoid the trap.
- In the Seraphim's tree the scripts unlock by name 38 objects that an `Enter` makes; each meets the same reading where its unlock can run after its sector was entered and left, and only 2411 and 2201 are reported.
- **2002 (Panem et Circensis)**: the start script sets bit 0 of `2002`, and the building's exit `OMO-1tpraus20.2c` runs `monster2002` where bit 30 is clear and bit 0 set, then sets bit 30 and clears bit 0, testing nothing of the quest.
  Before the quest is taken `2002a` is missing, so `monster2_2002` makes no creature, and Vladimir's `Dialog:auftrag2002` then holds no branch, bits 0 to 4 all clear; only `ja2002` (bit 2) and `neu2002` (quest 5001's dialogue, where bit 1 is set) set bit 0 again, so the quest can never be taken (not seen in the running original).
- **10254 (Abducted)**: `QIS_OnSetUp10254` makes the note (item 4098) with the function `ot_Brief_10254` and no `0x61` or `0x8E`, unlike its sibling 10257's note; the function tests nothing, so each run makes the giver anew with its start dialogue, and accepting makes the pirates.
  The giver's death function loses the quest only once it is entered (`LoseQuest` needs flag 4), so a giver killed before is replaced by picking the note up again, which the community reports as the way out rather than a trap.
  The function running at each pickup is **community-reported**, and a second giver of the same name while the first lives is a **hypothesis**.
- **1404 (Rescue of a Noble Lady)**: `QIS_OnEnter1404` gives Zaphod 17190 the death function `tot1404`, which makes the key 17193 (item 6061) at `CPOS:res:17190`, and its `take1404` unlocks the two doors of `Sector38030Enter` in the same sector, so 2411's pattern does not apply; the data does not depend on where he dies.
  That the key lands on a cell or floor out of reach, or is not made, where the corpse lies on the veranda is a **hypothesis** about `CreateObj`'s placement at a creature's cell; the original is to be checked.
- **5003 (H'Runga'zz)**: `preritual5003` sets the trigger `omo_ritualstart5003` and takes the shaman's dialogue away; `OMO5003omo_ritualstart5003` deletes the trigger, teleports `HERO` to `pos_zielwaldgott5003` in sector 15,85, a dungeon sector, makes the god there and writes the log's line.
  A mounted hero is not moved, yet the teleport answers success, the trigger is gone, and only the god's death function gives the shaman's dialogue back, so the quest is stuck (that the trigger fires for a mounted hero is **community-reported**).
  `Dialog:dlg_sucher5003`'s decline button names `ablehnen5000`, which no tree defines, while `ablehnen5003` exists and is named by nothing, so a declined seeker keeps bit 2 of `5003`, and a quest later taken from the shaman takes the seeker's branch (that a button naming a missing function does nothing is a **hypothesis**).
- 2411, 2201, 2002 and 1404 are the same in the 11 trees that hold them; 5003, 10254 and the sectors' functions above in all 20.

To check in the original: 2411's cave entered before the quest and the trigger 519's state; the same for 2201's dungeon before `change2201`; Zaphod killed on the veranda and his key's cell and layer; 5003's altar stepped on mounted.

### The log's quest items (10260)

**Confirmed** by code and on the 20 trees' scripts unless marked otherwise.

- The local hero's inventory entry keeps a list of main quest items, pairs of an item type and a key of 8 bytes each, which only a reset (`0x5D8520`, from `0x55D260`) empties; `0x6B0E00` walks it and shows an entry of the key 0 or −1 by its item type's name: the quest book's hero's book, its chapter of the main quest's items (docs/re/questbook.md, "The hero's book").
- `cInventoryEntry::addMainQuestItem` (`0x5D8280`) appends a pair unless an entry already has its type, or any entry has the key 0, and otherwise only logs that the item is there already: once an entry of the key 0 is in the list, no later quest item is ever added (that the add meant to compare with the new key, as its sibling `0x5D8490` does, is a **hypothesis**).
- Every caller but one passes the object's key from `sdk_REFKEY` (`0x44A1C0`), the key of its script name (`+0x3C`), else its item type's name key (`+0x20`, `0x428830`): the pickup of a quest item (`0x558080`, at `0x558267` and `0x55923C`) and the collecting lists (`0x4AAAE0`, at `0x4AAEFB`), each destroying the picked object after the add, so that a picked quest item lives only in the list.
- The exception is `CreateObj` (8, `0x485C10`): with `0x61` or `0x62`, an item type and no `0x8E`, it makes no object and gives the item straight to the local hero's list (`0x4868F6`), with the key of the record's first `0x01` name, or 0 where it names none (`0x4868DB` to `0x4868EA`), never the type's name key.
  With a `0x41` it then runs that function (the name kept behind the prefix `Take:`), unless it runs inside that very function, where it skips `addMainQuestItem` and makes the object in the world instead (`0x48680B`); with `0x8E` it makes the object in the world, marked as a quest item (`+0x14` bit `0x800`).
  Inside a function whose quest is finished or not set up it does nothing (the running function's index `0x94E07C`, which `0x46BA90` sets and resets).
- `0xA0` (`0x4987B0`) holds in a game of one player and `0x91` in a network game (`0x182EBEC`); the start scripts play the intro under `0xA0`.
- `0x3A` (`0x4987B0`) holds where the hero's list holds the named key, where the name maps to an existing object whose type is in the list or any entry of the list has the key 0 (`0x498860`, `0x4988B4`), or where the creature carries it.
  For the creature, it checks the 19 equipped slots by resolved name (`0x5493C0`, `0x498933`) and then the 256 backpack slots by key (`0x498949`–`0x4989B6`).
  Multiple `0x3A` operands in one `IF` or `ELSEIF` are tested in order and must all hold (`0x4987E4`–`0x4997DB`).
  For a non-`HERO` creature (`0x4988E7`, `0x464BD0`), the 256-slot scan passes `(u16)creature+0xC` to `0x5DEC90` and calls `0x5DA2D0` without a null check (`0x498949`–`0x498966`), crashing when `(u16)creature+0xC >= 0x20`.
  Across the 20 trees, 0 of the 426 `0x3A` operands name a non-`HERO` creature, and 22 `ELSEIF` records in quest 9007 carry two `0x3A` pairs.
- **10260 (The Riddle in the Desert)**: `CreateVasen_10260` makes six vases; the right one's function `fillchest_chestQJ_03` gives the item 4609 with `0x61` and no `0x01`, so the entry (4609, 0) enters the hero's list.
  The other five lose the quest, so the entry comes with the win alone (a chest's `0x41` runs as it is opened, **confirmed** by code; docs/re/containers.md).
  From then on no quest item of any quest reaches the list, the community's "the log stops recording quest items".
  The record is identical in all 20 trees and the only one of its kind: of the 1,982 `CreateObj`s of `0x61` or `0x62`, 42 name nothing, 20 of them this one and 22 those of 2501 and 502, which carry `0x8E` and so take their type's name key as they are picked up (that their types have a name key is a **hypothesis**).
- The quests that break test their items with `0x3A`:
  - **154 (Where is the Blacksmith?)**: `drop154` makes 17630 (item 1749, `0x41` `take154`, `0x61`, `0x8E`); picked up, `take154` runs, but the add is refused and the object destroyed, so `Dialog:ziel154` never holds `0x3A` of 17630 and the quest cannot be finished.
  - **9011 (Jacquaire's Revenge)**: its giver waits for bit 5 of `154`, which only `exit154` sets, and its own item 17684 is refused the same way.
  - **402 (Whispers in the Wind)** and **601 (The Painting)**: `take402` and `takeit601` give 6029 and 6033 with `0x61`, which never enter the list, so their givers' `0x3A` branches are never reached.
  - **204 (The Book of Wisdom)**, which the community does not report, ends without its reward: `exit204` gives the class's item only where `0x3A` of 17640 holds.
  - In the Seraphim's tree these four names are the only ones that a `0x61` record makes and `0x3A` tests; the quests and their dialogues are the same in the 11 trees that hold them.
  - **9006 (The Unknown Warrior)** has no item of its own, and its successor 9007's items 17525 to 17528 are world objects counted by their own function.
    With an entry of the key 0, `0x3A` of each holds while it merely lies in the world, so its giver's dialogue takes an item's branch early and deletes with `DelOBJ` an item never taken, which is then never counted (**hypothesis**: that this is the community's "last stage", which its guide does not tie to the riddle, and that `DelOBJ` destroys an object lying in the world).
- Raven Rock 1.3b reports fixing it in the interpreter, the fix applying as an old save loads (**community-reported**); that the list is saved with the hero is a **hypothesis** that fits it.
- So the defect is the interpreter's, set off by one record of the data.

A `CreateObj` of an item's type without `0x8E` (and without `0x61` or `0x62`) lays an item that the hero picks up as any lying item, not placed again once taken (**seen**: docs/re/evidence/netscript.md, "Plain CreateObj items from beweise209 picked up"): quest 204's reward 5570 lies at the hero as `exit204` runs.
Its `0x41` runs as it is taken: the pick-up (`0x558080`) runs the function that the object's name `Take:` keeps on each of its ways, into the list of the main quest's items, the hand, the backpack or onto the cursor, for a picker of `+0x200` bit `0x40`, a hero.
**Seen**: picking up quest 10254's note runs its `0x41` function `ot_Brief_10254` (docs/re/evidence/netscript.md, "Pickup 0x41 function on quest 10254's note").
Its type is one a creature may pick up (`0x427920`; docs/re/items.md, "The walk"): the signposts that the start scripts make with `CreateObj`, of the types 4993 to 4999 with the first word's bit 22, are objects that nobody picks up.
An item that a plain `CreateObj` lays is an object that keeps its key wherever it goes, so that `0x3A` finds it among the hero's 256 slots while the hero carries it, and a `DelNPC` of its name takes it out of the hero's slots or inventory.
`CreateObj`'s tag `0x83` names the item's use's function, kept behind the prefix `Use:` as `0x41`'s behind `Take:` (`0x486263`), which the right button runs on the item in the backpack (docs/re/inventory.md, §3): six records of the Seraphim's tree carry it, in quests 2203 and 9512 and in the whisky supplier's function, one of them, quest 2203's barrel of `0x8E`, a quest's item.
A quest's item never reaches the grid, so its use's function never runs (**confirmed** by code; **seen**: docs/re/evidence/netscript.md, "Quest 2203 barrel with 0x8E bypasses backpack").
The pick-up (`cCreature::pickupItem`, `0x558080`) gives an object that the collecting lists do not take (`0x4AAAE0`) the list of the main quest's items, and destroys it, where its type passes `0x428680` or the object has `+0x14` bit `0x800`, the mark of `CreateObj`'s `0x8E`; only an object of neither goes on to the gold, the hands, the backpack or the cursor.
So quest 2203's barrel 17713 goes into the list as it is taken: the hero can sell it (`verkaufe_whiskey`, which tests `0x3A`), never drink it, and `Fass_gesoffen2203` never runs.
**Seen**: taking one of quest 2203's `0x8E` barrels leaves the backpack grid empty (docs/re/evidence/netscript.md, "Quest 2203 barrel with 0x8E bypasses backpack").

An item laid by a `CreateObj` of a `res:` name goes by that name's text under the cursor rather than by its type's (docs/re/cursor.md, "The chooser's tests").

The object maker of the records (`sdk_OBJ_CREATE_NPOS`, `0x5FB530`) passes the type through `0x43FC40` before it makes the object, turning old potions into the new ones of their kind and size and leaving every other type unchanged (**confirmed** by code).
Bottle 3999 and 5056 become 5171, 5057 5145, 5058 5140, 5059 5169, 5060 5143, 5061 5138, 5062 5172, 5063 5146 and 5064 5141; the difficulty, its second argument, is not read.
So the bottles of `BOTTLE01`–`03.GRN` that the scripts make (the well's at the Seraphim's start, `BRUNNEN`, the start's objects, the chests' fills, the rewards) never show, as the drops never make them either (docs/re/items.md).
**Seen**: running `BRUNNEN` puts the new vial 5145 into the backpack (docs/re/evidence/netscript.md, "Old potion converted to 5145 by BRUNNEN").
A `CreateObj` that gives its item straight to the hero (above) makes no object, so that its type stays as it is: quest 9522 gives the old 5061 so into the list of the main quest's items.
The quest book draws the list as the hero's book's chapter of the main quest's items (docs/re/questbook.md, "The hero's book"), and the glitter over a quest's item lying in the world is the objects' draw's (docs/re/items.md, "The glitter").
Not read: the engine's event that `CreateObj` posts before the add (`cEvent_engine` 6) and the pickup's other branch (`0x55923C`) beyond its add and destroy; to check in the original: 10260 won through the right vase, then any quest item picked up, the client's log expected to say that it has the item already.

### The items' levels

`CreateObj` (`0x485C10`) makes again an item that it lays once it has made its object (`0x487AB0`…`0x487EB8`, **confirmed** by code; **seen**: docs/re/evidence/netscript.md, "CreateObj item levels and quality rolls in sector 50,39"):
- Gold (`0x43AF50`), a potion (`0x428110`) and the categories 28, 26, 30 and 31 stay as their types' records hold them; another is switched to the local hero's class's variant of its type (`0x5C7370`, which keeps a hero's own, docs/re/items.md).
- Its level is the local hero's (`+0x3FE`) held within the levels of the sector at the object's place (`sdk_SECTOR_RESOLVE`, `0x63CFC0`, its `SpawnValues`' lowest `+0xD3` and highest `+0xD5`) where that highest is above 0.
  The highest `h + LevelKap` and the lowest `l + OffLevel` of the difficulty's column (`0xAD4E1C`, `0xAD4C18`, docs/re/objects.md) each become `v + ⌊v·OffLevelProz/100⌋` in ints (`0xAD5648`), the highest plus the global `0xAB4680`, which nothing writes.
  The level is held at the highest first and then at the lowest, so that the lowest prevails.
- An item of the tag `0x9E` (`0x485E70`: the scripts' own uniques 7911 to 7930 at the hero and 3072, 22 records of the Seraphim's tree), or a unique, is only raised to the level by `0x5C29A0` (docs/re/items.md, "A pass: making the item", **confirmed** by code).
  Uniqueness checks template word 40 equal to 15 via `0x42CA70` (following one parent for `2001..=2998` and `6501..=7998`), else its `Weapon.pak` record's `+0x84` bits `0xF0000` all set (`0x487CDE`–`0x487D1B`).
- Another is made again by the item maker (`0x5D5080`) at the level: a roll `R(1, 10000)` against the running sums of the quality keys' weights times `10·((1 − ItemThrowFactor) + ItemThrowFactor)`, which is 10, with no bonus, takes a key `k`, and the maker's key is `min(16 − k, 10)` for `k` of 2 to 15, else 0; its fourth argument is a `rand() % 4` that it never reads.
- So the random item of `0x54` (`0x4863D4`, docs/re/containers.md, "The hidden stashes"), whose roll's level only chooses its type, is made at this level too.
**Seen**: `beweise209` and `F_Gold` items scale to the sector-clamped level and bypass the maker on `0x9E` (docs/re/evidence/netscript.md, "CreateObj item levels and quality rolls in sector 50,39").

### Spawns and markers

**Confirmed** by code and on the 20 trees' scripts unless marked otherwise.

- `CreateNPC` (`0x482510`) fails and logs where the record has no creature or no cell (`0x485A35`).
  A `0x01` name matching `"NON_UNIQUE"` case-insensitively (`_stricmp`, `0x94E228`) is treated as unnamed (`res_key = -1`): `sdk_RESOLVE_CONTENT` (`0x465070`, at `0x4650BD`, along with `"hero"` at `0x4650A7`) returns `-1`, and `CreateNPC` (`0x482D9D`) clears the name buffer and forces `res_key = -1`, skipping duplicate checks and map-of-names registration (`+0x7668`).
  `CreateNPC`'s duplicate lookup (`0x464BD0`, at `0x4830DF`–`0x4830E4`) runs only when `res_key` is neither `0` nor `-1` (skipping unnamed and `"NON_UNIQUE"` records, and checking both positive keys and bit-31-set `res:` hashes) and skips duplicate reuse during `initSector` (`+0x13 != 0`, `0x4830EC`), spawning a new creature instead.
  Thus `Sector*Init` creatures sharing names such as `Res:R25_DRACHENGARDE` all spawn separately, while `Region*Init` runs with `+0x13 == 0` (docs/re/spawning.md, "The sectors' functions").
  When a duplicate is found outside `initSector` (`+0x13 == 0`), `CreateNPC` logs the name as given twice and, if that creature still exists with `+0x14` bits `0x30` clear, teleports it to the record's cell and continues applying the rest of `CreateNPC`, making a new creature only where it is gone or has `+0x14` bits `0x30`.
  Into a sector not loaded (its `+0x30` bit 16 clear) it makes the creature with no place (`sdk_OBJ_CREATE_NPOS`) and then places it (`0x5FEE50`); during an `Enter` an unnamed creature that is not hostile is made only where the byte `0x182EE78` is set (`0x482DF0`).
  A new creature's type is replaced through a list per area at `+0x1048` (`0xAC` bytes each, pair count at `+0x1050`, `0x482F41`; the lists that `RegionChange` keeps, "`ReplaceSpawn` and `RegionChange`" above), and the creature 86 at (3275, 4108) on layer 2 loses the hostility of its `0x08` (just after `0x482DA2`).
- `CreateObj` (`0x485C10`) treats `"NON_UNIQUE"` the same way (`0x4869F3`, case-insensitive `_stricmp`, `0x94E228`), clearing the name buffer and forcing `res_key = -1`, skipping duplicate checks and map-of-names registration (`+0x7668`).
  It enters its duplicate-object block (`0x485EE6`–`0x486117`) only when the tag `0x01` reader's key `+0xA880` is `0` or `-1` (`0x485ED3`–`0x485EE0`), skipping it completely for every resolved `res:` name (whose new object overwrites its `+0x7668` entry at `0x48813B` or `0x488FEE` without destroying the older object).
  Inside that block it first clears prior `"LRes:"` entries of the name in `+0x765C` (`0x485F6C`) so `sdk_RESOLVE_CONTENT` (`0x485FD7`) allocates a fresh unused key in `0x2076..=0x20CE` (returning `-1` for `"NON_UNIQUE"` or `"hero"`).
  Where `0x464BD0` still finds an existing object for that key, it logs a warning, calls `sdk_DESTROY` (`0x4860E2`) only when `_stricmp(0x44A200(obj), name) == 0` (`0x4860C7`), and erases the key from `+0x7668` (`0x4860E7`) before making the new object.
  Same-name `CreateObj` records (such as `barriere_dem_tut` ×17, `gitter3_10` ×2 and `barriere_11103_e` ×2) therefore keep their earlier objects instead of destroying them.
- `RndVar` (105, `0x49D450`) sets its variable to `rand() % (high − low + 1) + low`; `SetBaseTrigger` (4, `0x4819A0`) orders the two corners itself, takes the layer from the third number of `0x0C` (0 to 16, else 0), and makes a box of one cell without `0x0D`.
- `DefPos` (23, `0x478780`, a `__thiscall` on the script manager, the record on the stack) keeps a place in the list `+0x334`, entries of 100 bytes ("`DefPos` as a record's cell" above):
  - its first name (`0x01`) names the place, and each number (`0x0B`) goes into the first of the place's four numbers still −1, with which the record starts them: x, y, the radius and the level; so a number −1 fills none, which no record of the release gives;
  - a second name copies the first three numbers of the place of that name, x, y and the radius, as the list holds it at that moment, case aside (`_stricmp`, `0x859690`), and leaves the level −1, which a cell's reading takes for 0; a second name that the list lacks copies nothing;
  - the record keeps nothing where it has no name or its x or its y is still −1, so that a second name not yet defined leaves the first name's place as it was;
  - otherwise its entry replaces the place of its name, case aside, or is appended (`0x4789C3` to `0x478D5E`);
  - in a game of the network (`0x182EBEC`), outside the load's pass (the flag `+0x14` clear), it posts the entry in a network event of the kind `0x1BF` (`0x478A87` to `0x478BDA`, `0x478BE1` to `0x478D1D`) (**hypothesis**: to the other players).
- The release's 3,132 records of two names, 348 in each Ancaria campaign tree, each give a place `LOC_RG<n>_DUNGEONZIEL<k>` the place `LOC_RG<n>_ZIEL<k>`, which the tree defines once, by three numbers (**confirmed** on the data).
  In the Dwarf's tree they stand in the `QIS_OnEnter` of 228 quests from 2600 to 3032, which only the dynamic offers' confirmations (`DQ_RG<n>_BRINGE_NPC_CONFIRM` and the others) set up, so that none of them runs in the release (**hypothesis**, by "None of it runs in the release" above).
  Only `QuestKompassPos` (63) names the first names, by its `0x01` (116 records in the Dwarf's tree, the dungeons' entry triggers `OMO-1tprein…_MH_…` among them), and no cell's operand does (**confirmed** on the data).
- `GroupIsDead` (24, `0x48C860`) answers dead for a group it does not find, skips members gone or out of the group, and answers alive at the first living member wherever it stands, keeping the nearest within 25,000 at `+0x7704` for 60 s of the real time, the compass's blinking pin (docs/re/interface.md, "The markers").
- A region's `Enter` (`0x492C90`) and `Exit` (`0x493040`) run first in each sector's `Enter` (`0x4939F0`) and exit (`0x4954C0`) for the region of the hero's sector, which its area gives by the table at `0x95CBFC` (the area 39 the region 23, 15 the region 24, 10 the region 6).
  The `Enter` runs once per entry into the region, and the `Exit` as the hero's region changes (docs/re/spawning.md, "The regions' `Enter` and `Exit`").
  A name that a tree defines more than once runs its last function and then its first (docs/re/spawning.md, "The sectors' functions"): the Seraphim's tree defines `Region<n>Enter` twice for the regions 2 to 10, 13, 15 to 23, 110 and 111, `Region13Enter` three times and `Region13Exit` twice.
  Each later definition in table order is the dynamic quests' part: it clears a bit of `DQ_AktivRgn` (the region's, 11 and 12 for the regions 110 and 111) and, an `Enter`, calls `DQStartRegion<n>` of that number, which the runner refuses ("Control flow"), so that none changes the play.
  The second of `Region13Enter`'s three definitions, which would call `DQTrg13`, defined by no tree, never runs.
- **9512 (Extraordinary Demon)**: `QIS_OnSetUp9512`, from the start script of all 20 trees, rolls `pool_9512` from 0 to 3 and places the demon 19502 at one of four cells of area 51.
  Nothing points at it before its death, the compass set only by `QIS_OnEnter9512` once its dropped scroll is used, so in three games of four it stands elsewhere than in another (**hypothesis**: that this is the report, or its death at other creatures' hands leaving the scroll and no demon); the data is consistent.
- **7622 (Remembrance)**: `QIS_OnEnter7622` makes its target at (3223, 4731), two sectors from the giver, among creatures of its own type that `Sector50073Enter` fills, and points the compass there, testing nothing; the data does not explain the report.
- **2404 (Evacuation)**: `QIS_OnEnter2404` makes nine hostile creatures in the groups 24041 to 24043 within the giver's sectors, each with the death function `sieg2_2404`, the win needing all three groups dead.
  Since `GroupIsDead` counts a creature never made as dead, one that failed to spawn cannot block the quest, but one alive anywhere else does, which fits a creature that follows a defender out of the camp; where both 2402 and 2403 have bit 4 set, `flucht2404` runs at once and the groups never walk in.
  The data does not explain an undead that never spawns.
- **52 (chapter 2's water bottle)**: the bottle 18261 (item 6103, `0x62`, `0x8E`) is made only by `OMO52ZombiesBeiSterbSoldat`, as the hero first enters the start script's box (2738, 4260)–(2797, 4322) whatever the quests' states.
  `PferdTot52`, which would make it again at the horse's corpse, and `Dialog:PferdTot52` are named by no record, though the start script lists the dialogue, so a pass through the box before chapter 2 makes the bottle then and nothing makes it again (that this is the report is not shown).
  **Seen**: entering the box in chapter 1 creates the bottle at (2775, 4295) and spawns the zombies (docs/re/evidence/netscript.md, "Chapter 2 water bottle box triggered in chapter 1").
  Made by a function, not by an `Enter`, it is not destroyed with its sector, so it lies there from the first pass until it is taken: an early pass does not lose it, and the data does not explain the report.
  Taken while bit 2 of `52` is clear, `NimmtWasserflasche52` calls `Init52`, which exits 51 and triggers 52, so that the bottle taken in chapter 1 may start 52 early (**hypothesis**, by the data: the pickup was not reached).
- **61 (the IceCreek Pass marker)**: its compass is moved only by the 5.7 dungeon's teleports (`OMO-1tpreinHQ_5.7.*`, `OMO-1tprausHQ_5.7.*`) and by `NimmtElementLuft_2`, which sets it to the 5.7.4 mouth by Frostgard (1093, 1750) after `ElementAbfrage`.
  That overrides its compass once the four elements are held (**hypothesis**: one compass a quest, shared by `QuestKompassPos` and `QuestKompassObj`).
  Entering 5.7.4 with bits 6 and 9 of `61` set matches none of its branches, and the exits 5.7.3 and 5.7.4 set the same cell again, so the marker points back at Frostgard's side until the hero leaves by 5.7.1 or 5.7.2 (that this is the report is a **hypothesis**, a strong fit).
- **Jacquaire in Braverock (9006)**: Jacquaire 17523 is made at `auftrag_goodie5` (in Braverock) only by `OMO9006rg6_goodie1_waldrand`, where bit 11 of `goodies` is set, the trigger that `rg6_goodie1_start2` places on a 6 × 6 box in region 6 as it exits 9006; a hero who leaves by a portal or another road never makes him, and 9007 and 9011 wait on him.
  The trigger is no region's border, though `Region23Enter`, which teleports him onward and sets 9011 up once 9007 is done, is one; that the box lies on one road of several is a **hypothesis**.
- Named by no record: the debug functions `goodie5` and `setuptest`; quest 45's `region_change` and 9000's `replace_spawn` name `0x69` 15, the oasis's area, which was not checked.

To check in the original: 7622's target at its cell; 9512's demon at the four cells over several new games; 2404's groups with `creatures` once the quest stalls; the bottle taken in chapter 1; Jacquaire after leaving region 6 without crossing the box.

A save keeps the calendar and the scripts' timers (docs/re/saves.md, "The file").
Not read: the drift seen in the running original, and a test by which a quest's drop could know that its partner quest is open (these quests set no bits of their own).

## The Mage's test in the stone circle (quests 1 and 10)

**Confirmed** on the records of the Mage's tree (quests 1 and 10), and **seen** where marked.

- The end of quest 1's dialogue (`exit01`) runs `prüfung_start`, which, while the variable `10` lacks its bit 0, makes the troll `res:17310` (the type 50, heading 90) at `monster10` (3289,2490), hostile (`0x08`) with its flags word's mode 0 (`0x14`) and the death's function `tot10`.
  It gives the troll two `SetCV`s (`b3` 50 and `b0` 5, "`SetCV`" above) and makes the bubble prison `buble2` (853, docs/re/effects.md, "The bubble prison") at its place.
  It also sets the base trigger `prüfung_beginnen` on the cells of y 2496 from x 3280 to 3310 across the circle's mouth, and makes the trigger `trigger2_10` closed (`0x27`, its kind 0), patching under it the eight cells about the troll (3288 to 3290, 2489 to 2491).
- **What holds the troll** is not the bubble but two things:
  - its flags word of the mode 0, without bit 0: the hero's look wakes no hostile creature without that bit and its own timer runs only for the bits `0x3` or `0x408` (docs/re/ai.md, "Dormant and awake"), so it stays dormant; each look gives it the idle action instead, a fidget or, in 22.5 % of the looks, a step to a point within 150 of itself (docs/re/ai.md, "The idle action");
  - the eight closed cells about it, which the cell's test refuses to every creature (docs/re/movement.md, "The objects in the way"), so that the step's way finds no cell out and it stands in its own (**hypothesis** that the steps are tried and refused: not traced).
  **Seen**: the troll stands caged inside the pink cylinder with closed door cells around it (docs/re/evidence/netscript.md, "Mage's test troll caged before crossing the trigger").
- **What lets it go** is the hero's crossing of the base trigger's cells (a teleport across them does not fire it).
  `OMO1prüfung_beginnen` then, while the troll lives (the variable's bit 1 clear), makes the trigger `trigger10` closed and patches under it the circle's mouth (3289,2498, 3290,2499, 3291,2499 and 3292,2499), with a magic bar on each (854, `gitter1_10` to `gitter3_10`, the last name twice, docs/re/effects.md, "The magic prison").
  It gives the troll `0x08` and `0x12`, its flags word 1, whose bit 0 `SetNPCState` wakes at once ("`SetNPCState`" below); opens `trigger2_10` (`0x26`); sends the sergeant `res:17437` to 3290,2500; and deletes its base trigger.
  It leaves the bubble.
  **Seen**: crossing the trigger opens the cage, closes the mouth, wakes the troll and leaves the bubble standing (docs/re/evidence/netscript.md, "Mage's test troll released while bubble remains").
- **What ends the field** is the troll's death alone: `tot10`, its death's function, sets the variable's bit 1, deletes `buble2`, opens `trigger10` and deletes the bars, sets the tutorial's base trigger, gives the hero 80 experience and a prize, sets the icons and the compass, makes twelve mouse events of the circle's mouth for `prüfung_start`, and sets the variable `dragon`.
  **Seen**: killing the troll removes the bubble and opens the circle's mouth (docs/re/evidence/netscript.md, "Mage's test bubble removed and mouth opened on death").
- So the field stands empty from the release to the death, about the cell the troll left.
  Two readings (**hypothesis** either way): the `DelNPC` of the bubble was left in the death's function as the cage's opening moved to the release, the bubble being the cage's look.
  The tree's two other bubble prisons, quest 209's `buble1` and quest 210's `buble210`, each about a captive in a cage of a closed trigger, end with their cages in one function (`tot209`, `die210`), at the death of the captive's guard, which is their release.
  Or the bubble was meant to stand as the arena's, with the bars, until the test's end.
  No other of the 20 trees holds the test (quests 1 and 10).

So a `CreateTrigger` and its `TriggerPatch`es of any function, as the function runs, close the patched cells of a closed trigger to every creature at once, and the trigger's `SetTriggerState` opens them: the troll stands caged until the release, and the circle's mouth is barred from the release to the troll's death.

## `SetNPCState`

**Confirmed** by code unless marked otherwise.
`SetNPCState` (type 3, the handler `0x48BB40`) reads its tags into a record of its own, a later tag overwriting what an earlier one of its kind wrote, and hands it to `0x461540`, which changes the creature that its `01` names (the local player's for the name it keeps for the hero; nothing without a name or a number).
In the order of `0x461540`:

- The operand-less tags make a flags word as `CreateNPC`'s do (docs/02 §7.3), but each mode replaces the word's low 16 bits, so that a mode after `0x45` takes its `0x2000` away.
  A word other than 0 replaces the creature's (`+0x1F4`) but for the bits `0x6682304`, which stay (`0x2000` and a boss's `0x80000` among them); the mode `0x800` (`0x43`) given to a trader (`+0x200` bits `0x4007000`) takes those bits away and is dropped itself.
- `0x75` is the creature's quest, the word `+0x96` (`0x450E20`), which `ExitQuest`, `LoseQuest` and the quests' hook `0x471790` compare with a quest's number.
- `0x4D` `(x, y, floor)` is its home (`+0x2B9`, docs/re/ai.md), at the cell's centre; the scripts give one to the hero too, where it rises after its death (**confirmed**, docs/re/fight.md, "The hero's death"), as `StartPosition` (45, `0x491B30`) also sets it.
- `0x85` (**confirmed** by code) is the mode `0x2000000` of the word, the Vampiress's raised dead's bit (docs/re/arts.md, "The Vampiress's", 1034), which also clears the word's low half (`0x48BE22`); a word that holds it gives the creature the look of one raised (`0x46176A` to `0x4618E7`), as `CreateNPC`'s `0x85` does (`0x48343C`):
  - it puts the creature on the side 2, hostile, whatever its side (`0x52E420(1, 2)`), and clears its `+0x200` bit `0x40`, a player's hero's, which none of the trees' creatures of `0x85` (below) holds;
  - it sends the creature the event `0x109` of the overlay's state 11, 0 seconds and the texture `FX_BLOODLINES.TGA`, the skin of the raised dead, which never ends (docs/re/effects.md, "The light strikes");
  - it makes an object 866 (`FX_LIVE_UNDEAD`) at the creature's place, sent the FX event `0x5A` with the creature its caster and its target: the raising's pentagram, turning and fading at its feet for 1.67 s (docs/re/effects.md, "The Vampiress's domination and raising");
  - the bit stays: the body vanishes at its first tick of lying in black smoke (docs/re/fight.md, "The bodies' end"), `GroupIsDead` does not count the creature among the living (`0x48C860`), and its kills raise nobody where it has no master (`+0x251`, `0x52F4F3`).
  An `0x08` or `0x0E` of the same record is applied after it and may turn the side again.
  The trees' records: quest 10252's boss `ENDGEGNER_10252_A`, made hostile by its `CreateNPC` just before, in every tree that holds the quest, and seven in the Vampiress's tree (`change1_vampsq`), the seven creatures of the group 3001 morphed into the types 307 and 325, each `0x85` then `0x12`, the word `0x2000001`, before the group is made hostile.
  **Seen**: `0x85` sets the raised bit and hostile side, shows the turning red pentagram and pulsing red skin, and vanishes killed corpses in black smoke (docs/re/evidence/netscript.md, "SetNPCState 0x85 pentagram, skin and black smoke").
- `0x08` and `0x0E`, the last of them, make it hostile or peaceful by its side (docs/re/fight.md, "Sides"), and its followers with it: `0x08` puts one that is not hostile to the hero already, or an animal, on the side 2, or 14 where the record's word has the guards' mode `0x4000` or its side is 7; `0x0E` puts one that is hostile to the hero on the side 3, or 7 so.
  The test is `0x549000` against the creature's controlling player (`+0x39`, the local player's id in a game of one), where `CreateNPC` asks `0x548F60` of the hero, to the same answer.
  For followers (`0x461BCC`–`0x461CD5`), `0x08`/`0x0E` iterates `cCreature + 0x39C..+0x3A0` (stride 9, `0 < count < 100`) and calls `0x52E420(follower, side, 1)`: `0x0E` sets `7` when `(flags & 0x4000) != 0 || side == 7` else `3`, while `0x08` always sets `2`, with no recursion onto followers' followers and no alignment-change FX flash on followers.
- `0x84` `(v, s)` (**confirmed** by code; the pair's two words at the record's `+0x154`, `0x48BCA3`): with both above 0 it gives the creature the effect 23 of the whole value 1 and the value `v` for `s` seconds, keyed by no art (`0x582D50(23, 1, v, s, 0, 0, 0, 0)` at `0x461D1F`), the bleeding of docs/re/arts.md ("The Vampiress's", 1033).
  About once a second the bearer is sent the event 5 of `v − 1` or `v` physical fixed damage, of the kind 17, the poison's own, as its key is not 1033 (`0x560538`), and from itself, as the entry names no source (`0x5604FB`); no object is made at it (the branch makes none, unlike the poison's).
  With both 0 it ends every effect 23 of the creature, their seconds set to 0.001 (`0x461D29` to `0x461DBD`); any other pair does nothing.
  The trees' records all name the hero, in quest 2203 (Pure Water), three in each tree that holds it: `change2203`, the button by which the hero agrees in the target's dialogue, and `giftig2203`, which no record of the trees names, give `(10, 600)`, about 10 a second for ten minutes.
  `heilung2203`, the use of the item 6080 that the target's death makes at its body (`tot2203`), gives `(0, 0)` and ends it.
  **Seen**: `change2203` starts effect 23 ticking 9–10 damage about once a second with no visual, and `heilung2203` stops it (docs/re/evidence/netscript.md, "SetNPCState 0x84 bleeding and cure in quest 2203").
- `0x03` turns it as `CreateNPC`'s does (`0x44DDC0`), and a word with the mode 1 wakes it (`sdk_WAKE`).
- `0x09` names a dialogue and `0x0A` gives one by its number: the dialogues' table (`this+0x755C`, filled by the tree's load before the start runs, "The tree's load and its tables") is searched for the first entry of that name, case aside (`0x859690`, at `0x48C0DA`), or whose `+0` holds that number.
  An index above 0 becomes the creature's dialogue (`+0x245`, `sdk_STAMP_IDX` at `0x461F11`), the entry's `+0x4C` taking the creature's id (`0x461EF9`); a name not found, the index 0 or a number not found take the creature's dialogue away (`0x461DFF` to `0x461E5C`), and a record of neither tag leaves it.
  A name not found is logged (`0x48C141`) and stands as −1; as the load has put every type-40 record of the tree into the table, a name is not found only where no type-40 record of the tree carries it, wherever the `SetNPCState` stands in the start's flow.
  The entries' `+0` is −1 in every one, and every `0x0A` of the scripts is `0A:0` (11,121 records): `0x0A` takes the dialogue away.
- `0x73` writes `+0x25F` when not `-1` (`0x461F23`–`0x461F32`; the mark, docs/re/fight.md), and `0x6B` clears `+0x2B7` bit `0x08` for 0 and sets it above 0 (the strikes' resolution and the deaths read it with `+0x251`, not read further).
  Tag `0x67` (`0x461F39`–`0x461F83`) zeroes `+0x25F` for `-1` (`ECS_NOSPELL`), else when non-zero writes `+0x2B6 = (u8)val` and `+0x261 = (u16)(val >> 16)`, and then unconditionally zeroes `+0x2B6` whenever `(val & 1) != 0` (`0x461F72`–`0x461F7C`).
  Across the 20 trees (`33,167` `SetNPCState` records), 0 carry `0x67` or `0x73` (**confirmed** on the data).
- `0x05` keeps a function's name for the creature in the script manager's list at `+0x358`, its old death's and sight functions taken out first: the function its death runs; `0x60` adds a sight function, `See:` and its name, and sets `+0x1F4` bit `0x400000` ("The deaths' functions", **confirmed** by code).
- `0x1F` is its level, 1000 a boss (docs/re/spawning.md, "`SetNPCState`'s level"); `0x36` writes `+0x255`, which serves nothing (docs/re/ai.md).
- `0x8C` with a number `n` above 0 gives the creature the effect 31 of the whole value 0 and the value 0 for 10 s, its art `n` (`0x582D50(31, 0, 0.0, 10.0, n)` at `0x46217B`; docs/re/arts.md, "The effects"), whose object 874 shows butterflies by its head (**seen**: docs/re/evidence/netscript.md, "SetNPCState 0x8C effect 31 trace on Fass_gesoffen2203").
  The 22 records of `0x8C` in the trees all name the hero, with 500 in `Fass_gesoffen` and `Fass_gesoffen2203`, the uses of the whisky barrels.
- `0x7F` `n` and `0x80` write one word of the record (`+0x14C`, 0 by default; `0x48BCD2`, `0x48BCC6`), `0x80` writing −1 (**confirmed** by code, `0x462180` to `0x4622B6`):
  - `0x7F` with `n` above 0 makes an object 874 (`FX_KNOCKOUT`) at the creature's place, sent the FX event `0x62` with the creature its caster, `+0x38` `1000·n` and `+0x3C` `0xFFFFFFFF`: white butterflies circling its head for `n` seconds, as a knock-down's (docs/re/effects.md, "The butterflies over a head"), with no effect 31 and nothing else;
    the trees' records are quest 2101's five, `tot2101_1` to `tot2101_5`, the death's functions of its five peaceful creatures of the group 2101 (17476 to 17480, made by `QIS_OnEnter2101` with `0x45`, so that their bodies lie on), each `0x7F` 20 before it calls `tot2101`: so each body lies with white butterflies over its head for 20 s from its death.
    **Seen**: `tot2101_1` circles white butterflies over creature 17476's head for 20 s (docs/re/evidence/netscript.md, "SetNPCState 0x7F butterflies on quest 2101 creature").
  - `0x80` lets the body go: it clears the flags word's `0x2000` (the tag `0x45`'s, by which a body lies on) and takes the creature's talk away (`sdk_STAMP_IDX(0, 1)`, `0x5498F0`).
    Where the creature is dead already (its AI's state `+0xFC` 9), it puts its death's stamp (`+0x104`) back to the clock less 19, 4 or 1 s at `DETAILLEVEL` 2, 1 or 0, so that its body vanishes about a second later and is destroyed about 6 s later (docs/re/fight.md, "The bodies' end"); a living creature's body goes at its time after its death.
    The trees' records: 12 in each class's tree of Ancaria, 3 in each of the Underworld's; in the Seraphim's `weg2303` (after its `SetHP` 0, before its `DelNPC`), quest 1402's 17185, 201's 18007, 2401's 17271 (with its `0x05` empty), 501's three, 51's 18103 (`Init51`), 6001's two, 74's Prince Valor 18104 (`ShaddarGeht74`, after his `SetHP` 0) and 9006's 17518.
    A `SetHP` 0 leaves its creature in AI state 0 until the next tick, so a same-function `0x80` finds state 0 rather than 9 and does not set the death stamp back (**seen**: docs/re/evidence/netscript.md, "SetNPCState 0x80 after SetHP 0 on Prince Valor").
    So the release of a body about a second after the record holds only for a creature dying already as the record runs; `weg2303` and quest 501's first branch, whose `0x80` follows a `SetHP` 0 of the same function as `ShaddarGeht74`'s does, should go the same way (**hypothesis** by the order of their records).
    The records with no `SetHP` before them name bodies that died earlier (**hypothesis**, not run).
- `0x23`, `0x24` and `0x25` make it a trader (`+0x200` bits `0x1000`, `0x2000` and `0x4000`), each in the script manager's list of traders, and `0x64` too (`0x4000000`) with a dialogue stamped (`0x2BF20`).
- `0x63` (`SetOwner:`) names a trader whose stock of horses the creature joins (the list at `+0x79E8`, up to six horses each, at their levels), its dialogue taken away, or the hero, who then owns it (docs/re/horses.md, "The stables and the horse traders").
- `0x11` puts it in a group (`+0x249`, `0x4A9EF0`), and `0xA1` sets `+0x14` bit `0x200000`.
  `CreateNPC`'s `0x11` does too, its number the group's (`0x483A46`).
- `0x37`, `0x4B` and `0x71` hire it (`sdk_HIRE`, docs/re/movement.md), the hero's follower for the number 0; `0x37` and `0x71` also clear its `+0x1F4` bit `0x100` and set `0x4`, and `0x71` marks it in its quest's list (`+0x31C`); `0x39` and `0x65` call the quests' hook `0x471790` instead and tell the hero's client (an event `0x10B`).
- Last its stats are computed again unconditionally on any resolved creature before returning (`0x5796A0(creature + 0x3A8, 0, 1)` at `0x462BA3`–`0x462BB1`).

`0x90` sets a horse's class (`SetHorseClass:`, docs/re/horses.md, "The stables and the horse traders"; no `SetNPCState` of the 20 trees carries it), and `0x8A` is the mode `0x10000000` of the word, the jugglers', clearing its low half as `0x85` does (`0x48BEC4`).
In the Seraphim's tree, of the records of the start script and of the quests' `OnSetUp` and entered `OnEnter` functions, 66 of the start script and one of an `OnSetUp` are `SetNPCState`s, and those that name a creature made before carry `0x1F` 62 times (the stables' horses), `0x63` 59, `0x09` once (the captain of 52,39, `auftrag22`) and `0x6B` once.
**Seen**: the Seraphim's start captain holds dialogue index 958, the 1-based position of `auftrag22` given by the doubled first entry (docs/re/evidence/netscript.md, "Seraphim start captain dialogue index 958").
Across the 20 trees the start's flow (its records, and the quests' sections and the functions that it runs: `OnSetUp`, `Trigger`, `OnEnter` and `call`, every branch of an `IF` counted) looks a dialogue up by its name 2,864 times in `CreateNPC`s, 2,560 in `SetRgnDialog`s and 14 in `SetNPCState`s, and every such name is carried by a type-40 record of its tree (**confirmed** on the data).
One of them stands before its name's type-40 record: the Dwarf's quest 1, which the start's `TriggerQuest` enters, gives the captain of 52,39 (`res:17085`) `dlg_HQDWARF_Romata03` in its `QIS_OnEnter1`, four records before the start reaches that dialogue's entry.
**Seen**: the captain holds the dialogue 956, that name's place from 1 in the load's table, from the start on, and talks with it (docs/re/evidence/netscript.md, "The Dwarf's captain given his dialogue before its entry").

In the Seraphim's tree the `SetNPCState`s carry `0x03` 4 times, `0x11` 3 times and `0x63` 59 times (the stables' horses, of no dialogue already).
The Gladiator's arena gives its dark gladiator 17087, made hostile as quest 10 is entered, `0x08` and `0x12` as the hero steps on `gladattack10`: the flags word 1, whose bit 0 the hero's look wakes within 800 to fight (docs/re/ai.md, "Dormant and awake").
`SetNPCState`'s quest (`0x75`) serves only the dynamic quests' table, which the release never fills ("The dynamic quests").

## The anim mode and the creatures' queues

**Confirmed** by code unless marked otherwise.

`SetAnimMode` (88) runs nothing itself: it turns on the "anim" bit of the script manager's mode word (`0xAACF80 + 0xA45C`, bit 1), under which the records that name a creature wait their turn in that creature's own queue instead of acting.
`SetCinemaMode` (134) turns on the same bit and the "cinema" bit 2, and stops the local player's hero where its queue is empty.
`SetPlayMode` (89) with no creature turns both bits off at once, waiting for no queue; naming a creature while the mode is on, it queues an end marker instead, and the mode ends as that creature's queue reaches it (`0x4A4040`, `0x59E926`).
Every `SetPlayMode` of the Seraphim's tree (76) names none, so its mode always ends within the same function's run.
No `SetPlayMode` of the 20 trees names a creature (1,160 records).
The add-on's trees leave the mode on past a function's run, for another function to end it: `hq15_close_gate` and `hq26_close_gate` turn the cinema on and set the timer whose function (`timer_hq_1501`, four minutes of the clock later) turns it off; `Dialog:vilya_dankt_held` turns it on, and the ritual that its button runs and the timers after it queue their records under it.
Both post the engine's event `0x13` of subtype 3 with 1 or 0, which the interface manager takes as a flag (`0x757840`'s case 5, **confirmed** by code; **seen**: docs/re/evidence/netscript.md, "Cinema bars slide in and out during hq15_close_gate").
On, it notes the real clock (`+0x78`) and sets `0x10` of its `+0x08`; off, after a mode of a second or more it sets `0x20` and notes the clock again, else it clears `0x10` at once.
While `0x10` holds, its render (`0x758ED0`) draws only the Esc menu (`+0xB0`), the windows of its list `+0x124` (`0x758DC0`) and two opaque black bars over the 1,024 × 768 screen, at the top and the bottom, each `30 · t` pixels high at the most 64 (`t` the seconds since the clock was noted), under `0x20` `64 − 30 · t`, the flags cleared once that is 0 or less.
Its events go to the window `+0x144`, the Esc menu and its own handler alone, and keys I, L, M and Esc open no window because they are read past the branch of `0x10`.
Turned on and off within one frame it changes nothing on the screen.
`SetPlayMode` posts its 0 whether a mode was on or not (`0x4A4040`, where it names no creature or the anim bit is clear), and the manager's on keeps `0x20`: so after a lone `SetPlayMode` of no cinema a second or more since the clock was last noted, the next cinema's bars stand whole at once and slide out, and the interface comes back while the mode still holds.
**Seen**: `hq15_close_gate` hides the HUD, slides the 64-pixel bars in and refuses world clicks until `SetPlayMode` slides them out (docs/re/evidence/netscript.md, "Cinema bars slide in and out during hq15_close_gate").

- The records that queue, each testing the anim bit and adding an entry of 68 bytes to the creature's vector `+0x588` (its first word the entry's kind): `NPC_Goto` (72, kind 1, `0x49E210`), `Wait` (90, kind 2), `PlayAnim` (91, kind 3), `Attack` (92, kind 4), `SetPlayMode` with a creature (kind 5), `ActObj` (93, kind 6), `SetVarBit` and `UnsetVarBit` naming a creature (kinds 7 and 8).
  Also `Teleport` (46, kind 9, `0x491D40`), `Morph` (79, kind 10), `CreateObj` (8, kind 11), `CallFunktion` with a creature (22, kind 12), `Partikel` (99, kind 13) and `PlaySound` with a creature (104, kind 14).
  Every other record acts at once, the mode on or not: `SetNPCState`, `SetTimer`, `Popup`, `GroupGoto` and `NPC_TalkTo` among those of the Seraphim's spans.
  The kind 14 is `PlaySound` (104, `0x4A9730`) naming a creature, not the type 100 (`SpawnValues`, `0x4A9670`, which never queues), so a `PlaySound` acts at once only where it names no creature.
  Its second `0x01` names the creature, `HERO` the local hero; where the anim bit is clear, or where the name is no `HERO` and its id is −1 or 0 (no creature found), it plays at once as the line by name.
- The creature's update (`0x5375C0`) calls the queue's step (`0x59A840`) while its queue is not empty, once a tick of the world (about 0.1 s), which takes the first entry alone (a switch on its kind, `0x59F390`); an entry done is removed and the rest shift down, a queue of more than 500 is emptied, and the queue is saved with the creature (`0x54B3D0`).
  Every entry done goes through one path (`0x59F2AA`, 75 jumps to it; **confirmed** by code): with more entries waiting it sets the creature's AI state and its sub-state to 0, unless the state is 6 (a cast) or 11 (`0x59F34A` to `0x59F36F`).
  So an entry which waits for no fight (a sound, a call, a teleport) ends the creature's fight, its idle handler leaving its own behaviours while the queue holds.
  While it is not empty, the creature's idle handler (`0x542B20`, at `0x542D9E`) and its standing action (`0x544890`) leave their own behaviours; a fight goes on.
- A walk (kind 1, `0x59A885`): while the creature fights or strikes it waits; moving, it is steered on to its target; standing, it ends once the creature stands within 40 of the target along each axis (less than a cell) and on the walk's layer, else it is ordered again, and its count goes up, the creature's place noted as the count starts.
  The entry holds its target in world units (a cell operand `0x04` its cell's centre, `(n + 0.5) · 53.66563`), its floor byte (above 0 as written, else the creature's `+0x24` as the record runs; a world point `0x20` as written), its count and the place noted; the count starts at 1 for a record of the tag `0x66`, else at 0 (**confirmed** by code).
  Moving (its action 1), the step writes the target and its floor into the action's target (`+0x158`, `+0x15C`, `+0x160`), `+0x164` 0, the AI's state 2 of the sub-state 100 (which does nothing, `0x4EE030`) and the gait; standing, the same and the action 1 of the sub-state 0, a new order.
  The gait (`+0x1F8`) is a run where the count is 0, else a walk: a run only at the first order of a record without `0x66` and after the count starts anew.
  As the speed follows the gait only at a search (docs/re/movement.md, "The way's points and the walk along them"), a creature's run becomes a walk at its first search after the first tick, while the hero's moving action makes a walk a run again at each search unless Shift is held (`0x4F5193`, `0x4F6155`).
  The creature's update calls the queue's step (`0x5396CC`) before its AI's and its action's (`0x53993D`), so that a moving walker's target is set again before its action tests it, at every tick (docs/re/movement.md, "Searching again").
  Past 5 orders the walk is dropped where the creature has not moved since, and counted anew where it has: the only time-out (**confirmed** by code, `0x59A9A3`–`0x59A9EA`, and **seen** where marked).
  The count rises at each order given standing, never while the creature moves, and the order that finds it 0 notes the creature's place, its x and y in world units and its floor byte.
  The order that raises it to 6 is given all the same, and the creature's action takes it in that tick; then the walk is dropped where the creature stands exactly on the place noted, else the count goes to 0, so that the next order notes the place anew and is a run.
  So a walker that stops for good is dropped at the sixth order of the first count begun where it stands, within 12 orders of the stop, an order a tick.
  **Seen** (docs/re/evidence/movement.md, "A scripted walk into an idle sector"): two walkers stopped on an idle sector's first cell (docs/re/movement.md, "The active sectors") were ordered at each tick; the fifth order after the stop raised the count, begun at the walk's start, to 6 away from its place and began it anew, and the eleventh, 1.2 s after the stop, dropped the walk.
  The record's layer 0 is the creature's layer as the record runs (`0x49E210`).
- A teleport (kind 9, `0x59EF1A`) puts the creature on its cell and layer as written, 0 the ground, turned to its heading, at once.
- A wait (kind 2, `0x59CAA5`) holds until its condition holds: while the mode is on (`0x58`, the creature stopped meanwhile), while or until another creature fights, lives or stands idle (`0x59` to `0x5C`, the other may be itself), until a variable's bit is set or clear (`0x5D`, `0x5E`), or for a time in seconds, in hundredths where negative (`0x5F`).
- A clip (kind 3, `0x59E151`) waits while a clip of the scripts plays, then starts its own and is done at once: a walk after it does not wait for it, a second clip does.
- The player is not held by the anim mode (**seen**: docs/re/evidence/netscript.md, "Novice's queued walks and teleport out of the chapel").
  The cinema bit alone refuses the player's input on the world (`0x6172C0` at `0x6172ED`, the world's mouse handler left at once) and stops the hero at each tick (`0x539613`, where its queue is empty and its AI state is neither 0 nor 10), in the Daemon's two functions of the Seraphim's tree.
- **Seen**: the chapel novice runs her queued walks at run speed and drops the second walk after teleporting to ground because it kept floor 1 (docs/re/evidence/netscript.md, "Novice's queued walks and teleport out of the chapel").

In the Seraphim's tree 65 functions hold 74 spans, 72 of `SetAnimMode` and 2 of `SetCinemaMode`, each closed by a `SetPlayMode` of no creature in the same function; in them 84 `NPC_Goto`s, 43 `PlayAnim`s, 41 `CallFunktion`s, 14 `Wait`s, 13 `Teleport`s and fewer of the other records.

### The other kinds, the waits and the cinema

**Confirmed** by code unless marked otherwise.

- **The frame.** Every case of the step ends in one of two tails: `0x59F376` keeps the entry (it waits) and `0x59F2AA` removes it (it is done); after a removal that leaves entries the creature's AI state and sub-state are set to 0, unless the state is 6 or 11, its action left as it is.
  So a creature takes at most one entry a tick, and an entry done at once lets the next start at the next tick.
  The kind 0 is removed at once; the kinds 5, 6, 7, 8, 10, 11, 12, 13 and 14 are done at once; 1, 2, 3 (slots other than 255 wait on standing sub-states `0x64`–`0x66`), 4 and 9 may wait.
- The records' handlers through the walker's table `0x4784C0`: `SetPlayMode` 89 `0x4A4040`, `Wait` 90 `0x4A1F20`, `PlayAnim` 91 `0x4A2550`, `Attack` 92 `0x4A2B40`, `ActObj` 93 `0x4A4310`, `Partikel` 99 `0x4A8BB0`, `PlaySound` 104 `0x4A9730`, `CallFunktion` 22 `0x4813D0`.
- **`PlayAnim`** (kind 3, the step `0x59E151`): the first `0x01` the creature (`HERO` the local hero), a second `0x01` another object; the first `0x0B` the slot, a second `0x0B` a count, 1 by default; nothing without a name, a creature or a slot above 0.
  Before checking anim mode, slot or creature lookup, `0x4A2550` tests `_stricmp(name, "schmiede")` (`0x4A268A`), opening `UI_WND_INVENTORY` and `UI_WND_BLACKSMITH` and sending event 8 with the hero id (`0x4A269A`–`0x4A287D`); 0 of the 20 trees' 637 `PlayAnim` records name `schmiede` (**confirmed** by code and on the data).
  Outside the mode the creature is sent the event `0x108` with the slot and the count, which its receive (`0x52E590`, at `0x52E8AB`) takes for a creature of the type 700 alone, Shaddar: the action 0, the sub-state `0x65` and the event's words from `+0x14` at `+0x154` (the slot and its loops), whatever its life; any other creature ignores it (**confirmed** by code).
  The slot 163 of the type 700 is held so that it never ends (**confirmed** by code, `0x544C58` to `0x544DC3`, and Granny's `granny.dll`):
  - at every tick of the clip's play (standing action sub-state `0x66`, before its end tests below), unless the clip in play (`+0x64`) is another slot's while a blend into the ordered one (`+0x154`) still runs (`0x544C62` to `0x544C88`), the action reads Granny's clock `now` (`GrannyGetCurrentTime`, `0x890464`).
    It reads the control's parameters 0 and 1 (`GrannyGetAnimationParameter`, `0x890490`), its start `a` and its end `b`, and clears `+0x174`;
    in `granny.dll` the parameter 0 is the control's start alone (`0x100014B0`), and the end is not kept but made of it, the start plus the clip's duration times the control's loops over its speed (`0x10001480`, the parameters 3 and 2), so that setting the start moves the end with it;
  - for the slot 163 (`+0x64`) of a creature of the type 700 (`+0x10`), its share left `r = (b − now)/(b − a)`; where `r` is below 0.35 (`0x891078`) or above 0.85 (`0x891220`), the start is set to `now − (b − a)/2` (`GrannySetAnimationParameter`, `0x89046C`, parameter 0; 0.5 at `0x890C58`).
    That puts `now` at the half of the control's span, `r` 0.5, and the start and the end are fetched anew;
  - so at its first tick the clip leaps to its half (`r` near 1), plays on to 0.65 of its span (`r` 0.35) and leaps back to its half, over and over, a loop of 0.15 of its span, cut without a blend, and its end is never reached.
    Quest 81's `GAMEFINALWIN81`, Shaddar's death's function, and its two timers' functions play it on him dead (outside the mode, the event `0x108`), so that his body stands in that stretch of the clip until the game ends.
  A Shaddar fighting the hero leaves slot 163 at once as combat leaves the standing action; while still, his slot 163 loops at its midpoint until `GAMEEND_WIRKLICH81` (**seen**: docs/re/evidence/netscript.md, "Shaddar's held slot 163 loop in GAMEFINALWIN81").
  In the mode the entry waits while the creature stands (action 0) in sub-states `0x64` to `0x66` (a one-off clip ordered or playing: the scripts', the instrument's of docs/re/ai.md, the pick-up's alike), then sets action 0, sub-state `0x65`, the slot at `+0x154` and its loops at `+0x158` to 1, and is done.
  A queued clip plays once whatever its count; a creature walking does not make it wait, its walk overwritten.
  The standing action plays it (`0x544B6A`) through `0x593320` blended in over 0.25 s at the creature's attack speed (`0x584FE0`) times `+0x2C9` over 100 (times 1.8 for the slot 172, docs/re/items.md); a creature with no clip at all starts it unblended at 1.0; then the sub-state `0x66`.
  It ends (`0x544C58`) by Granny's times of the creature's animation, which stop with the world: a slot outside 53 to 65 at its end, the standing slot (`0x5467A0(0)`) blended in over 0.05 s, looped, at 1.0 (`0x544F06`); the slots 53 to 65 (the defending row) 0.2 s before their end, blending to standing over 0.15 s (`0x545204`); a clip with more than 150 s left (50 s for 53 to 65) is ended at once.
  While the sub-state is 100 or more the idle handler leaves the creature be, so that idle behaviours do not cut the clip once the queue is empty.
  **Seen**: `OMO-1malorka_dance` steps the five dancers through their clips one after another (docs/re/evidence/netscript.md, "Malorka dancers queued clips").
  The slot 255 makes the creature carry the object of the second name in its right hand (`+0x1D8`, `Bip01 Pelvis` to `Bip01 R Hand` by `0x44C670`, the slot 175 looped) or put it down again (the Underworld's `nimm_vilya` alone).
  For slot 255 (**confirmed** by code, and **seen** where marked; "the carrier" is the creature whose queue holds the entry, "the carried" is the creature of the second name):
  - **The entry.** The record's handler (`0x4A2550`) queues it in the anim mode alone, outside which the slot goes out as the event `0x108` that only Shaddar takes (above): the kind 3, the slot at `+4`, and at `+8` the second `0x01`'s key, 1 where the record has no second name; the count is not kept (**seen**: docs/re/evidence/netscript.md, "Demon carrying Vilya via PlayAnim slot 255").
  - **The step** (`0x59E151`): unlike any other slot the 255 does not wait for a clip of the scripts in play; it looks the key up (`0x464BD0` on `0xAACF80`: a key up to 16 is a player's id, another the map of names', else a scan of objects by their keys).
    It takes the object as a creature (`0x5FE000`, a dynamic cast to `cCreature`), and is done at once, the entry removed, where it finds none.
  - **The take-up**, where the carrier's right hand (`+0x1D8`) does not hold the carried's id, in this order and in the step's one tick:
    1. the carried's model is unloaded (`0x44D7B0`: its method `+0x28`, `0x5559E0`, with 0), its position (`+0x7C`…`+0x84`) and its root (`+0x88`…, the `__Root` bone's point) set to 0, its `+0x70` passed to `0x44DBF0` (**hypothesis**: its heading to its model), and its `+0x14` bit `0x200` set;
    2. the carrier's right hand takes the carried's id, whatever item it held, which is kept nowhere (the Gladiator's backbreaker keeps his at `+0x17C`, docs/re/arts.md, "The Gladiator's");
    3. the carried is taken out of its cell's chain (`0x5FC8B0`: its `+0x14` bit 2, out of the world's cells, still in its sector's list; docs/re/horses.md, "The types and the links");
    4. the carrier takes `+0x200` bit `0x10` (`0x59E253`; the bit that an art's clip takes, sparing it the reactions to strikes but not their damage, docs/re/arts.md, "The Gladiator's", docs/re/fight.md, "Sides"; with it a creature takes none of the orders and reactions of docs/re/ai.md, "The bit `0x10` of `+0x200`"), which nothing of the 255 clears again;
    5. the carried's model is loaded anew and attached (`0x44C670` with the carrier's model's handles `+0x40` and `+0x44`, `Bip01 Pelvis`, `Bip01 R Hand` and flags `0x3F`; **seen**: docs/re/evidence/netscript.md, "Demon carrying Vilya via PlayAnim slot 255").
       The carried's `Bip01 Pelvis` and carrier's `Bip01 R Hand` are linked by `granny.dll`'s `GrannyAttachSequence` (`0x1002B520`), making the carried's sequence a child of the carrier's with masks `0x3F` and `0x1FF` (not read; **hypothesis**: which transform parts the child takes);
    6. the carried takes `+0x14` bit `0x1000` (attached) and `+0x1F4` bit `0x8000000`, the bit that `CreateNPC`'s tag `0x74` gives too (docs/02 §7.3; **seen**: docs/re/evidence/netscript.md, "Demon carrying Vilya via PlayAnim slot 255");
       with it the moving action moves no creature of an id above 16 (`0x4F47E0`), the standing action takes no stroll (`0x5454F2`) and the idle action does nothing (`0x54EACB`; docs/re/ai.md, "The idle action");
    7. it stops what it does (`0x54E6D0(1, 0)`: a creature in an action or an AI's state, of a health above 1, takes the action 0 of the sub-state 1, its standing clip, the AI's state 0 and its `+0x200` bit `0x10` cleared; one standing idle keeps all, as Vilya does);
    8. it plays its slot 175, its hit clip (docs/re/fight.md, "The struck creature's hit clip"), through its method `+0x2C` (`0x5930B0`) with the loops `FLT_MAX` and the rate 1.0 times its pace `+0x2C9`, cut in without a blend (`0x44A6C0`), its start set back by up to 0.5 s at random where no clip of it played: a loop that never ends;
    9. its `+0x259` takes the carrier's id.
  - **While carried.** The carried's update (`0x5375C0` at `0x53976C`–`0x5397DF`), for a creature of `+0x14` bit `0x1000`, neither of the `+0x200` bits 4 and 8 (a rider's and a ridden horse's) and `+0x1F4` bit `0x8000000`, copies the place of the creature its `+0x259` names (`+0x18` to `+0x24`: sector, `x`, `y` and floor byte).
    It skips its AI's state and its action (`0x539833`, `0x539928`) to the update's tail (`0x5399CC`), while its queue's step before them (`0x5396CC`) still runs.
    So it decides nothing, no action of its plays a clip over the 175, and its place, its cell and its sector's own follow the carrier's at each tick, though it is in no cell's chain (**seen**: docs/re/evidence/netscript.md, "Demon carrying Vilya via PlayAnim slot 255").
    The placement of its model from its place (`0x44D520`) returns at once for an object of `+0x14` bit `0x1000`, so its model is where Granny's attachment puts it: its pelvis on the carrier's right hand, turned as the hand turns (**seen**: docs/re/evidence/netscript.md, "Demon carrying Vilya via PlayAnim slot 255"); the carrier's walk carries it so, and nothing else moves it.
  - **Its draw.** The world's walk of the cells no longer finds it; the carrier's draw (`cCreature_render`, `0x599910`) draws, after its own model, the object of each of its 19 slots (`+0x1A4` on) that is not itself by that object's own draw (method `+0x14`), so the carried in slot 13 by its own `cCreature_render` with its slots' items.
    The carrier's `+0x14` bit `0x2000` leaves out its weapons and shields alone (`0x427A40`, `0x427CD0`), and an object of `+0x14` bit `0x1000` is not attached again as an item is (`0x555300`).
    Its model's shadow is drawn in its own `cObject3D` draw (`0x44B230`, docs/re/drawing.md, "The models' shadows") on the plane of its `+0xF0` (**hypothesis**: the height of its place at the take-up, which its skipped placement no longer writes; not read).
  - **The put-down**, where the carrier's right hand holds the carried's id (asked by no record of the trees, whose only 255 is `nimm_vilya_1`'s, the creatures then deleted while carried): the carried's `+0x1F4` bit `0x8000000` and `+0x14` bit `0x1000` are cleared, the carrier's hand emptied and the attachment undone (`0x44CA10`, `GrannyDetachSequence`).
    The carried is put into the world at the carrier's place (`0x5FCCB0` with the carrier's `+0x18`), its model placed at that place's height (`0x44D520(1, 0)`) and its `+0x259` zeroed.
    The carrier keeps its `+0x200` bit `0x10`, and the carried its 175 looping, which nothing of the put-down ends (**hypothesis**: its standing action, running again, ends it; not read); the bit `0x8000000` goes even where `CreateNPC` gave it.
  - **A deletion.** `DelNPC` of the carrier destroys with it every object of its 19 slots (`0x463A70`: each id above 16 that is not its own, slot 18 only for a horse, taken out of the world where in it and destroyed by `sdk_DESTROY`), the carried creature among them.
    The add-on's `hq_dlg_anzeigen`, deleting the demon and then Vilya, destroys both by its first record (**seen**: docs/re/evidence/netscript.md, "Demon carrying Vilya via PlayAnim slot 255").
    A carried creature deleted alone is destroyed and its id stays in the carrier's hand, for which the carrier's draw finds no object and draws nothing; a later 255 that names it finds none and is done.
  - **The slots 79 and 80** keep the second name's key in their entries too, and the step does nothing with it: for any slot but 255 it starts the clip on the carrier alone (above) and writes 10 over that word as the entry goes (`0x59E2C0`–`0x59E2F2`); so `nimm_vilya_1`'s 79 and `nimm_vilya_2`'s 80 are the demon's clips alone, of Vilya and of the dead mage nothing.
  - **Seen**: the Underworld demon takes Vilya into his right hand on slot 255, carries her hanging from `Bip01 R Hand` while her place tracks his at each tick, and `hq_dlg_anzeigen` removes both (docs/re/evidence/netscript.md, "Demon carrying Vilya via PlayAnim slot 255").
- **`CallFunktion`** naming a creature (kind 12, the step `0x59CE5B`): the first `0x01` is the function, the second the creature; without the anim bit or a creature it runs at once (`0x46BA90`).
  In the mode a creature not in the world runs nothing, else the function is looked up as the record runs (index at `+4`, 0 for an empty name, −1 for none) and run by the step with the creature as the walker's object, done the same tick, waiting for nothing.
- `CallFunktion` (`0x4813D0`) finds its function in the functions' table by its name case aside, the table's names compared by the runtime's `_stricmp` (`0x859690`) and their lengths, the first found; with a creature under the anim mode it keeps that index for the step, else it runs it at once.
  A name that the table lacks runs nothing, at once or at the step (the index −1), and the caller goes on with its next record; the Underworld's start calls `rg24_goodie1`, which no file of its tree defines, before its last three `SetRG`s.
  In the Seraphim's tree 10 calls name their function only so (`init43` three times, `init50`, `init55`, `init58`, `init73`, `init81`, `extQuest09` and `TT_SCHMIED`), 9 in each other campaign tree, one in each of the add-on's (`zwergenaufstand`), and no two functions of a tree have names that differ only by their case.
  So quest 72's `AnimEnd72` runs `Init73` by its call of `init73`, which signals the forge's elements (docs/re/effects.md, "The forge's elements").
  So in the `audiomeldungen` functions the line plays as its creature's queue reaches it, after any walk or clip queued before it.
  The announcements, 50 in a tree, call the hero's line of their place (`sprich_<N>` or `sprich_2.<N>`, `N` the bit of `audiomeldungen` or `audiomeldungen_2` that all but one test and set); 24 first test a companion with the hero (`0x40`), and that branch plays the companion's line before it calls the hero's with the companion (across the 20 trees).
  All 24 name the companion's line `SFX_Loc<N>_SH`, the same in the 20 trees, which no sound matches, where the samples are `SFX_LOC<NN>_SH<COMPANION>`, so that the original never plays them.
  Two lack the number too (`SFX_Loc_SH3`, Vilya's of location 3, and `SFX_Loc_SH`, Glubba's of 43, as the hero's line that their branches call tells), and no sample is Prince Valor's of location 36.
  The desert bridge's (`OMO-1Wüstenbrücke_audiomeldungen`, the bit 21 of `audiomeldungen_2`) calls `sprich_2`, the hero's line of the location 2, in Vilya's branch, after her line of the location 67, where its other branch calls `sprich_2.21`, whose line is the location 67's.
  The companion's line plays at once, its `PlaySound` naming no creature, and the call of the hero's line, queued in the companion's queue, runs at the companion's next tick, so that the hero's line, the line by name, would stop the companion's within a tenth of a second.
- **`Wait`** (kind 2, the step `0x59CAA5`): the first `0x01` the creature whose queue takes it, the second the other (`HERO` allowed); one of the tags `0x58` to `0x5F` the condition; outside the mode it does nothing (quest 72's `Wait` after its `SetPlayMode` is a no-op).
  The entry keeps the condition (`+4`), the other's id (`+8`) and a value (`+0xC`): for `0x5D` and `0x5E` the variable's index (found as the record runs; a variable missing queues nothing; no `Wait` of any tree carries either) and the bit's number shifted by 16; for `0x5F` a deadline of the real clock (`0x6413E0`, the frame's performance counter `0x641520`), not the world's ticks.
  The conditions (table `0x59F538`), any of `0x59` to `0x5C` done where the other is gone: `0x58` while the anim bit holds; `0x59` while the other fights (AI state 4 or 8 with target `+0x104`, or action 3 or 5 or AI state 6 or 11 with target `+0x158`); `0x5A` while it lives (`0x549080`).
  `0x5B` waits while it stands idle and `0x5C` until it stands idle (action 0 and AI state 0, sub-states at most 1, so a script's clip, `0x65` or `0x66`, is waited for too); `0x5D` while the variable's bit is set; `0x5E` while it is clear.
  `0x5F` for `n >= 0` (`0x4A222D`) waits while `floor(start_s) + n >= floor(now_s)` (`jae` at `0x59CE42`, ending at `floor(start_s) + n + 1`, so `n == 0` waits for the next whole second), and for `n < 0` waits while `floor(start_cs) + |n| >= floor(now_cs)` (`jae` at `0x59CDEF`, ending at `floor(start_cs) + |n| + 1`) (**confirmed** by code).
  For `0x58` to `0x5C` the waiting creature takes `+0x200` bit `0x10` (docs/re/ai.md, "The bit `0x10` of `+0x200`") and is stopped (`0x54E6D0(1, 0)`) at each tick its AI state is not 0; for `0x5D` to `0x5F` it takes neither.
  The step sets the bit before its stop (`0x59CACE`, `0x59CC25`, `0x59CCB1`, the stop at `0x59CCCA`), and the stop clears it again (`0x54E788`), so that between two ticks the creature holds the bit only from a tick that found its AI's state 0.
  An entry of any condition but `0x58` that ends, by its condition or by the other's going, clears the bit, whatever set it (`0x59CB56`, `0x59CBA4`, `0x59CC0C`, `0x59CC9E`, `0x59CD2C`, `0x59CD97`, `0x59CDF5`, `0x59CE48`), so that a wait of `0x5D` to `0x5F` takes off a bit that something else set, an emerging creature's among them (docs/re/fight.md, "Sides").
  The condition `0x58` ends where the mode's bit is clear and leaves the bit as it stands (`0x59CABB`–`0x59CAC2`).
  No `Wait` of the add-on's trees carries it.
- **`Attack`** (92, `0x4A2B40`; counts across the 20 trees): `0x01` names and `0x11` groups, `0x04` a cell or `0x20` a world point, `0x67` an art or a spell by name (`+0xA880`).
  Tag `0x20` (`0x4A2D1A`–`0x4A2D56`) converts `(world_x, world_y)` to cells via `__ftol(coord / 53.66563 + 0.5)` (`0x890DC0`, `0x890670`) and keeps `floor` verbatim; 0 of the 20 trees' 1,951 `Attack` records carry `0x20`.
  The first `0x01` or `0x11` is the attacker and the next the target, a later name the target again, so the operands' order is the record's meaning: `01 11` (280 records) a creature against one member of a group, `11 01` (298) a group against the hero (170) or a creature.
  `11 11` (498) is group against group, and `01 01` (179) a creature against a creature or the hero; `HERO` (case aside) is the local hero, and no record names it first.
  A group attacker sends every member; a group target gives each attacker one member, drawn for each by `rand() % n`; a name not found, an empty group or no second party with no art does nothing.
  Outside the mode, for each pair, where the two are hostile neither way (`0x548FB0`), the attacker turns to the side 13, hostile to and from every side, where it is hostile either way to the hero, else the target where it is, and always the target where a group attacks a group (`0x4A3193`); `+0x4CF` set beside (**hypothesis**: a mark for the network); nothing undoes it.
  Then the attacker is sent the event `0x100` with the target: the AI's state 4, or 8 with a ranged weapon, whose first decision drops a target it is not hostile to (`0x4E0A06`), so a pair that stays friendly fights not; the target is sent nothing and fights back by its own mind.
  The handler does not stop the attacker: it loads the model of one not loaded and starts its standing clip; the group paths empty the attacker's and the target's queues.
  In the mode a single attacker queues the kind 4 (the step `0x59E3D6`): when a creature target is given (`target != 0`, `0x59E4CE`), the entry ends at once if the target is dead or not hostile (`0x549000`, checked before the art test at `0x59E568`, leaving the side-13 block at `0x59E4FE` unreachable) (**confirmed** by code).
  A place-targeted cast (`target == 0`, such as `ECS_TELEPORT`) skips `0x549000`; with an art it sends `0x105` once and waits while the attacker's AI state is 6 or 11 or its action 4.
  An attacker of `+0x200` bit `0x10` drops the event `0x100` and the event `0x105` alike, in the mode or outside it, so that its `Attack` does nothing and a queued one ends at the next tick (docs/re/ai.md, "The orders of `0x105`").
  Its test of the art is unsigned, so an `Attack` without `0x67` (−1) orders the weapon art 65535, which the AI's state 11 refuses above 5000, stopping the creature (`0x4FE81B`): the entry ends at the next tick, and a queued `Attack` without an art never fights (quest 1602's killer at its target).
  A group's entries in the mode go to odd queues (a group against a name into the target's queue, never ending), which no record of the 20 trees reaches.
  A name's key is the record's `+0xA880`, the number of a `res:<digits>` or the hash of the text after `res:` with its top bit kept, the key `CreateNPC` keeps the creature by (docs/02 §8 before its mask: `ENDGEGNER_10252_A` is `0xCF0288D9`).
  `Attack` takes it only where it is positive as a signed number (`0x4A2C52`, and so the second name), else it looks the name up among the scripts' own names (`0x465070`: a prefixed name in `+0x765C`, which holds no creature of `CreateNPC`), finds none, and a single attacker not found ends the record (`0x4A38D6`).
  So the attacker of a word whose hash has its top bit set never acts: of the 20 trees, 133 of `ECS_METEOR`'s 161 records name one (`ENDGEGNER1` of `bum`, quest 10252's `ENDGEGNER_10252_A`), and every other `Attack` names `res:<digits>` (**confirmed** by code; **seen**: docs/re/evidence/netscript.md, "Attack skips signed-negative hash on ENDGEGNER_10252_A").
  With an art and an attacker found, a single attacker outside the mode is sent `0x105` with the low 16 bits of `0x67`'s `+0xA880`, the target (the next name, `HERO` or none the local hero) and the `0x04` place (`0x4A3E0B`, `0x4A3F9A`).
  Both `0x4A3EBD` and the queued step (`0x59E65E`) set the event's kind at `+0x2C` to 0 for an art below 1000 and 1 for 1000 or above, from which `0x53027B` sets AI state 6 (spell) or 11 (weapon art), the target and the order block `+0x104`.
  Because `0x4A3E0B` masks `+0xA880` to 16 bits before `0x4A3E92` shifts it into `+0x261`, an unqueued `Attack` always writes 0 to `+0x261`, and `ECS_NOSPELL` (−1) falls into the `0x100` melee path (`0x4A3F2D`).
  The tag `0x67` handler (`0x473257`–`0x473602`) matches only `ECS_BIGSUMMON` and its 27 `ECS_*` names (docs/re/ai.md, "The creatures' spells"), parsing no weapon art names or decimal numbers, and leaves any unknown name as 255 (`0x4732B0`).
  An unknown name's 255 enters AI state 6 (`0x51CFD0`), whose action 4 rejects any spell outside `1..=72` (`0x51D184`–`0x51D195`) and stops the creature (`0x54E6D0`), while all `Attack` records across the 20 trees name only `ECS_TELEPORT`, `ECS_FIRESTRIKE`, `ECS_METEOR`, `ECS_WINDSTRIKE` and `ECS_FLASH`.
  **Seen**: the captive Seraphim of quest 209 leaves via `Attack` `ECS_TELEPORT`, casting sights 774 and 775 (`0x522742`; docs/re/evidence/netscript.md, "Quest 209 captive Seraphim ECS_TELEPORT sights").
  The spell 1's executor makes the 775 at `0x522B28` and the 774 at `0x522C00` (**confirmed** by code).
  For `ECS_TELEPORT` (`spell == 1`), an unqueued single-attacker `Attack` checks `0x6405D0` (`+8` bit 7, timer-listener registration for active 3 × 3 sectors within `6,900` world units, never screen visibility; `0x4A3E19`–`0x4A3E8B`).
  When `0x6405D0` is 0, it takes `abs(wx)` and `abs(wy)` (`0x4A3E29`–`0x4A3E46`), converts back to cell via `0x6224E0` (shifting negative cell `-c` to `c - 1`), preserves `floor` unchanged, skips `0x522742` range and line-of-sight tests, and calls `sdk_ENGINE_TP(cx, cy, floor, 1)` (`0x4A3E75`).
  That direct teleport moves followers and slot-18 mounts and stamps fog explored (`0x5997C0`), without spawning sights 774 or 775 or playing sound 2023.
  When `0x6405D0` is 1, or on the queued kind-4 step (`0x59E5A6`, ticked only by `cCreature::update` `0x5375C0` while `+8` bit 7 is set and carrying no `sdk_ENGINE_TP` shortcut), it sends event `0x105` (`PHASEN`) regardless of screen visibility.
  Both 774 and 775 spawn on the timer list, so 774 ticks off-screen (`0x771410`) and teleports the caster after `3.347 / s` seconds (`s = +0x3E6 * 0.01`), while `0x54D6E0(0)` keeps an active `PHASEN` caster on the timer list even if its sector deactivates.
  In `0x522742` (`0x522742`–`0x52277F`), negative coordinates (`wx < 0 && wy < 0`) take `abs(wx)`, `abs(wy)` and `abs(floor)`, preserving non-zero floors such as `posMagierEnklaveShareefECS` floor 1 in `Init61` (docs/re/arts.md, "The Mage's other spells").
  Across all 20 trees, 506 `Attack` records name `ECS_TELEPORT` (45 unique entries, all `[0x01, 0x04, 0x67]`): 484 unqueued and 22 queued under `SetAnimMode` (`ding1002` and `rg1_goodie2_addon_sieg`).
  Their destinations are 230 literal negative floor-0 cells and 276 `DefPos` names across 20 definitions (19 negative, including floor-1 `posMagierEnklaveShareefECS`, and 1 positive, `pos_valor_hq_11` in `gd_1101`).
- **The others, done at once**:
  - `SetPlayMode` naming a creature (kind 5, `0x59E926`) queued only while the bit holds and the creature is found, the mode then ended at its turn (none in the 20 trees, whose 1,160 name none);
  - `ActObj` (kind 6, `0x59E9D5`), a creature and an object, tags `0x07`, `0x0F`, `0x26` and `0x2D` opening (default) and `0x06`, `0x10`, `0x27` and `0x2C` closing, a mount (`0x4266F0`) mounted or left via event 7, a door's trigger set or cleared with slot 170 or 171 (quest 1602);
  - `SetVarBit` and `UnsetVarBit` naming a creature (kinds 7 and 8);
  - `Morph` (kind 10, the type and the model replaced in the same object, below);
  - `CreateObj` whose second `0x01` names a creature (kind 11, `0x486CB2`, made by `0x5FBA40` at its turn, a colour's tag queueing a kind 13 after it; quest 72's five objects);
  - `Partikel` with a second creature name (kind 13, `0x59CE78`: FX event `0x50` in its colour at the first creature, or for `n0 == -2` two `FX_CAST_SPELL` (791) objects via FX event 23, below);
  - `PlaySound` naming a creature (kind 14, step `0x59ED41`: sound id kept as the record ran, played once by `playSFX` `0x693510` in the middle, creature −1, rate factor 0.5, sample's own rate, volume 1.0, not as a line by name; outside the mode it goes through `0x693FE0`, docs/re/sound.md).
- **`ActObj`** (93, `0x4A4310`): the first `0x01` the creature, `HERO` the local hero, the second the object, each found by its name (`0x464BD0`); the last of its tags opens or closes, opening without one; nothing without both names, without the creature found as a creature, or without the object.
  Under the anim bit it queues the kind 6 with the object's id and the flag; otherwise it acts at once.
  On an object that is no mount (`0x4266F0` of its type false) it takes the object's trigger (`+0x34`, `0x634150`): opening, where the trigger's open bit (bit 0 of `+0x0A`) is clear, it clears the bar `0x8000`, sets bit 0 and plays slot 170 (virtual `+0x2C` with `0xAA`, 1.0, 1.0).
  Closing, where bit 0 is set, it clears it and plays slot 171; either marks `+0x14` bit `0x2000000` and, on a server, posts network event `0x170` with the slot; a door already in that state does nothing.
  The step `0x59E9D5` does the same at its turn without testing the bit first.
  The creature itself neither walks nor plays a clip: quest 1602 walks its killer to the door first with an `NPC_Goto` of its own.
  On a mount (`0x4266F0` true; no record of the 20 trees names one) opening mounts it through the creature's event 7, after a stop (`0x54E6D0(1, 0)`) and, where it stands farther than 200 from it or fights, a put at a place by it (`0x59A3E0`; through the engine teleport at once, `0x54D9D0` at its turn), and closing leaves it where the creature rides (its `+0x14` bit 2).
- **`Morph`** (79, `0x475B27` calling `0x4A15A0`): its first `0x01` names the creature (`res:` keys, `DLGNPC`, `QUESTNPC` and `QUESTFELLOW` too), its `0x02` the new type; `HERO` names nobody, and no name, no type or a creature not found does nothing.
  A ridden horse throws its rider off first, at once, the mode on or not.
  The change (`0x464170`) keeps the same object: its id, name, place, heading, floor, group, side, dialogue, death's functions, flags, queue, AI state, master and followers and worn items stay, while its type `+0x10` is written and its Granny model unloaded and loaded again for the new type, the worn items detached and attached again, a clip in course cut and a dead creature laid in 173.
  Under the anim bit it queues the kind 10 with the type, whose step `0x59F266` does only that; at once it also writes the mark `+0x25F` of the new type (`0x43C540`) and rebuilds the stats (`0x586C00`).
  Rebuilding sets the level via `0x564D60(1, 0, 0)` (scaled and held as a `CreateNPC`'s level tag; a boss takes its marker level), resets experience to 0 and health to the new most, sets the new type's base attributes and skills, and sets speeds to 100, 100 and 130.
  So almost every one of the 430 is followed by a `SetNPCState` of `0x1F` 1000; the 11 queued are `rg23g1_hasentot`'s, keeping their level and health.
  No effect, clip or sound marks it: the red rings of `OMO-1D1Change`, whose 18 villagers become zombies (33), are its `Partikel`s before each.
- **`Partikel`** (99, `0x4A8BB0`): each `0x01` in turn and up to five `0x0B`s, `n0` to `n4`, whose defaults are −1, −1, −1, 0 and 0: the cell's x and y, the colour, the **variant** of the generic system (not a count) and the floor.
  The colour is `n2 | 0xFF000000`, `0x00RRGGBB` made opaque (16711680 red, −1 white, 0 black, which adds nothing); a cell counts only where both `n0` and `n1` are above 0, at its centre `(n + 0.5) · 53.66563`.
  It makes one FX object 856 (`FX_GENERIC`, `cParticleSystem_generic`) and sends it the FX event `0x50` with the colour (`+0x38`) and the variant (`+0x3C`): at the creature of its first name in the world (`hero` the local hero) as caster and target, else at its cell's centre on the floor `n4`, else nowhere.
  The fifth `0x0B` (`n4`, default 0, `0x4A8CEE`–`0x4A8D5E`) is truncated to `u8` (`0x4A9351`) and stored in `cPos.floor` (`+0x0C`) as the floor/layer index (0 ground, `> 0` building floor) on the unqueued world-point path (`count >= 3`, no creature matched, `n0 > 0 && n1 > 0`), ignored on the creature-attached path (`0x4A91B5`) and absent from anim queue kind 13 (`0x4A8F80`).
  Across the 20 trees (`2,294` `Partikel` records), 186 carry two `0x0B`s, 2,108 carry four, and 0 carry five (**confirmed** on the data).
  It queues the kind 13 only under the anim bit and with a **second** name of a creature, into that second creature's queue, the effect still made at the first's (the step `0x59CE78` does the same at the turn).
  No record of the eight class trees nor of `netscriptcamp` has a second name, so every one there acts at once, inside an anim span too, and kind 13 queues in the add-on's and the multiplayer trees alone.
  At the turn, an entry of `n0` −2 makes no generic system but two objects 791 (`FX_CAST_SPELL`, docs/re/effects.md, "The casts' sights") at the first creature, its FX event 23 of `(r, 0, 1)`, `r` the creature's `+0x3E6` over 100, by `n1` through table `0x59F558` (**confirmed** by code).
  In that table, −1 to −8 attach at both hands (bones 21 and 22) of styles 0, 1, 2, 3, 5, 6, 7 and 8, −10 at both feet (36 and 37) of style 8, and −9 does nothing.
  Every `Partikel` of a second name in the 20 trees is of this form, the caster naming itself twice: `magisches_ritual_beginnen`'s six (`n1` −1, −5, −2, −6, −3 and −7 in turn, the ritual's mage `res:17791`) in the add-on's nine trees and quest 55's one (−1) in the add-on's and the multiplayer trees.
  **Seen**: the Underworld ritual mage plays magenta and successive cast sights at both hands via queued `Partikel` (docs/re/evidence/netscript.md, "Underworld ritual queued Partikel cast sights").
  Of fewer than three numbers only the form of two and no name does anything, the statues' power-up (`statue_ok`, `0x4A9502`): hero's effect 33 of whole value `n0`, value 0 and `n1` seconds (which the adder heals with and turns into 0.5, docs/re/inventory.md), hero stopped with clip 172, and jingle 7002.
  It also plays variant 2 in `0xD0A527` on the hero: 500 sparks of its body of size 7 ± 3 falling by 5 a second, still, with no light (`0x796E10`'s case 2).
  A second name with −1, −1, −1 removes the 856 that an earlier `Partikel` labelled by that name (`0x4A90DD` to `0x4A9132`), and a second name that is no creature labels the 856 it makes by that name, a form no record of the 20 trees takes.
  **Seen**: `statue_ok` does nothing until a `PowerupN` sets `statue_powerup` (docs/re/evidence/netscript.md, "Statue power-up requires PowerupN variable").
  Each tree's 22 statues call `Powerup1` 7 times, `Powerup2` 3, `Powerup3` 4, `Powerup4` 1 and `Powerup5` 7, and in the add-on's ten trees and `netscript` 4 more call `PowerupUW1` and `PowerupUW5` twice each; none calls `Powerup0` or `PowerupUW0` to `PowerupUW4`, so that no power-up gives the whole value 0 (**confirmed** on the data).
  Each of the 12 functions is two records, a `SetVar` of its number into its variable and a `Popup` (95) of its dialogue: `Powerup0` to `Powerup5` set `statue_powerup`, `PowerupUW0` to `PowerupUW5` set `statue_powerupUW` (**confirmed** on the data of every tree that holds them).
  `Powerup_Statue`'s text is the key `STATUE_POWERUP_0` followed by `statue_powerup`'s value and its one button runs `statue_ok`, which tests `statue_powerup`; `Powerup_StatueUW`'s are the same of `statue_powerupUW`, its button `statueUW_ok`, which gives the same power-ups of the same numbers (**confirmed** on the data).
  `PowerupUW2` to `PowerupUW5` open `Powerup_StatueUW`, but `PowerupUW0` and `PowerupUW1` open the surface's `Powerup_Statue`, so that a statue of `PowerupUW1` sets a variable that its dialogue never reads (**confirmed** on the data of the 11 trees).
  The start script's `MouseEvent`s put the two statues of `PowerupUW1` at the cells 537,1073 and 3214,4703 and those of `PowerupUW5` at 396,971 and 2714,5042, the same in the 11 trees (**confirmed** on the data).
  So a statue of `PowerupUW1` gives the power-up of the last surface statue whose dialogue opened, its window telling that statue's text (**seen**: docs/re/evidence/netscript.md, "The underworld's statues of `PowerupUW1`").
  Before any surface statue's dialogue opened, it opens no window and gives nothing, the variable not set adding nothing to the key `STATUE_POWERUP_0` (**seen**: docs/re/evidence/netscript.md, "The underworld's statues of `PowerupUW1`").
  That key alone names no string of `global.res` (**confirmed** on the data), so `0x472BC0`'s tag `0x1E` (`0x4751C4`–`0x475456`) expands it via `0x460720`, gets the empty string from `0x672CF0` (`0x4751FD`), empties `0xAB6974` and `0xAB4974` unless the append tag `0x7C` holds (`0x4752A2`–`0x4752E5`), and leaves `0xAB4974` empty (**confirmed** by code).
  `0x52AB70` opens `UI_WND_TOOLTIP` only when both `+0x200` bit `0x400` is set and `strlen(0xAB4974) != 0`, for both NPC talks (`0x52BBC1`–`0x52BBDC`) and hero `Popup` talks (`0x52C7FB`–`0x52C813`), ending the talk without opening a window (`0x52BD60`, `0x52C999`) whenever `0xAB4974` is empty (**confirmed** by code).
  A statue of `PowerupUW5` opens `Powerup_StatueUW` and its OK gives the power-up 5 (**seen**: docs/re/evidence/netscript.md, "The underworld's statues of `PowerupUW1`").
  `statueUW_ok` with `statue_powerupUW` at 1, run by its name, gives the effect 33 of the whole value 1 for 60 s, the fire's multiplier 1.5 (**seen**: docs/re/evidence/netscript.md, "The underworld's statues of `PowerupUW1`").
  The variants (`0x796E10`, `0x7962F0`, drawn by `0x7967B0`): **1**, 150 particles of `PARTICLE_SPARK02` added in the colour (`SRCALPHA`, `ONE`, turned, unlit by night) on a ring of radius 25 about the place, rising at 2 with buoyancy −(10 + 80·U), size 20 falling by 8/s, turning 3 rad/s, gone at 2.45 s (life −104), light 150 (74 of the Seraphim's tree's 80).
  Variant **4** is 500 such on a ring of 10, rising at 1, size 7, gone at 0.875 s, light 100, with `SOUND_FX_SPAWN` (2050) from the object; **5**, 250 sparks of `PARTICLE_SPARK06` at a creature's body that fall and bounce for 2 s.
  Variant **10** is 25 puffs of `PARTICLE_SMOKE04` in the colour rising and fading over 1.275 s, darkened by the night; **3**, a spinning gold arrow over a place with a helix and a pulsing light, never ending (`netscriptcamp`'s quest 30).
  With a creature the system is placed once at its root and does not follow it (the ring stands where it stood, **hypothesis** on the first update's order); with a cell it stays.
  `CreateNPC`'s and `CreateObj`'s tag `0x79` (a colour and a variant) make the same 856 at the new creature's or object's place: 541 `CreateObj`s of (white, 4) and 56 `CreateNPC`s of the variant 1 in the Seraphim's tree.
  A `CreateObj` makes it only with a random item's `0x54` at 0 or above (`0x4878CA`; the queued kind 11's kind 13 likewise, `0x486FA1`; **confirmed** by code; **seen**: docs/re/evidence/netscript.md, "CreateObj tag 0x79 sparks require 0x54 on BRUNNEN and grab_6"), so of the Seraphim's tree's 541 only 5 sparkle.
- A teleport (kind 9, `0x59EF1A`–`0x59F2AA`) immediately moves the creature (`0x5FC8B0`, `0x54E6D0`, `0x6224B0`, `0x5FCCB0`, heading `0x44DDC0`), then enters its wait check only for the local active hero (`creature->+0xC == 0x7F5F60()`) arriving on floor `> 0` inside a building cell (`+0x1E` bit 0 with non-zero parent object ID via `0x6354D0`).
  When `cWorld::getObject` (`0x635E50`, `0x59F094`) or `cWorld::getBuildingGroup` (`0x634150`, `0x59F0B4`) returns null, it jumps to `0x59F376` leaving the kind-9 entry unpopped and skipping follower and mount sync on that tick; otherwise it updates roof visibility (`0x416280`, `0x415F00`) and the hero's interior IDs (`0x4498F0`, `0x449940`).
  It then moves every follower (`0x51CE60`, `0x51CEB0` -> `0x4EBF20` at `0x59F11B`–`0x59F16C`, skipping horses into dungeons `0x63D180` and sweeping a walkable circle on the leader's floor).
  When `(+0x200 & 0x8) != 0`, it also copies the rider's `cPos` onto its slot-18 mount (`0x556F50(0x12)`, `0x4B4ED0` at `0x59F16C`–`0x59F202`) and moves the mount's own followers (`0x59F207`–`0x59F264`).
- **The modes.** `SetAnimMode` (`0x47738B`) and `SetCinemaMode` (`0x47740E`) post the event `0x13` of the subtype 3 with 1 and set the bit 1, or the bits 1 and 2, of `0xAB73DC`; `SetCinemaMode` then stops the local hero (`0x54E6D0(1, 0)`) where its queue is empty.
  The anim bit is read only by the 14 queuing handlers and the wait `0x58`; the cinema bit only at `0x6172ED`, where the engine's mouse handler does nothing (no move, attack, talk, art or pick-up from the mouse), and at `0x539613`, where the local hero whose queue is empty and whose AI state is neither 0 nor 10 is stopped at each tick.
  The interface (`0x757840`'s case 5) takes the flag as "The anim mode and the creatures' queues" above tells (**confirmed** by code; **seen**: docs/re/evidence/netscript.md, "Cinema bars slide in and out during hq15_close_gate").
  With 1 it notes the real clock and sends its events to the window `+0x144`, the Esc menu and its own handler alone, and with 0 it returns at once, or after its bars' slide out where a second or more passed.
  In the eleven trees of the Sacred campaign every span closes in its own run, so the per-tick stop, the mouse's refusal and the interface's flag never show there, the stop at `SetCinemaMode` and the queues alone outliving the run; the Underworld's and the multiplayer trees keep the mode on (`hq15_close_gate`, `hq26_close_gate`, `Dialog:vilya_dankt_held`).
- **`NPC_Goto`'s creature** (`0x49E210`): each `0x01` replaces the one before, so the record walks the creature of its last name; it does nothing without a name or without a cell or a point (`0x04`, `0x20`), the target's x read as −1 (`0x49E39D`).
  Outside the mode it sends the creature the walk's event at once, at a run or at a walk with `0x66`.
  Only the add-on's trees give `NPC_Goto` the tag `0x66` with a place (`res:17801`'s two walks, one to `cpos:res:17790` in `demon_handelt`).
- **The Daemon's start**: Skip Tutorial runs `btn_Deamonstart`, which stops the hero for the cinema and walks nobody because its `NPC_Goto` (and `Daemonin_Tutorial`'s) carries no cell and queues nothing (**seen**: docs/re/evidence/netscript.md, "Daemon's start NPC_Goto carries no cell and walks nobody").
- **The hero's own queue**: the local hero's update steps its queue as a creature's, as in `annehmen2003` (the Sacred campaign's one span moving the hero), keeping running gait (`+0x1F8` 2) after the walk drops and then running a nameless `Teleport` (**seen**: docs/re/evidence/netscript.md, "Hero's own queue stepping annehmen2003").
  So a `Teleport` of no creature, the local hero's, waits in the hero's queue under the mode.
- Not read: the creatures' order in a tick and the walker's object in a called function's records.
- A save keeps the mode word: the save writes the running dialogue `+0xA458` and the mode word `+0xA45C` (`0x465DAD`, `0x465DBE`) and the load reads them back (`0x467685`, `0x467696`), so the anim bit holds through a save and a load (**confirmed** by code).
  Every exit of `0x46BA90` (`0x46BB2E`–`0x46BF1B`) resets `+0xA458` to `-1`, so a save always writes `-1` there.

### A dead creature's queue

**Confirmed** by code unless marked otherwise; the Underworld's ending, quest 56, needs it.

- The creature's update (`0x5375C0`) steps its queue (`0x59A840`, at `0x5396CC`) whenever it is not empty, testing no AI state, action or health; it leaves early only for an object marked removed (`+0x14` bit `0x10`), and the dying state's handler (`0x53E7C0`) and the dying action's (`0x53ECA0`) come after the step in the same tick.
  The steps of `Wait`, `PlayAnim`, `CallFunktion`, `PlaySound` and `Morph` test the owner's life nowhere, and the records' handlers do not call the life test (`0x549080`), so the records that name a dead creature queue as they do a living one's.
  **Seen**: a dead creature in AI state 9, action 6 still reaches the queue check `0x5396A9` every tick (docs/re/evidence/netscript.md, "Dead goblin reaches queue step check every tick").
- A body whose death's function stands (`0x4A71F0`), whose flags word holds `0x2000`, whose dialogue icon is not `0xFFFF` (including 160,000–180,000), whose `+0x2B7` has bit 8, or whose `+0x200` has bit `0x40` lies on (`0x53ECA0`, lying sub-mode 2; `0x54101B`; docs/re/fight.md, "The bodies' end"; "Dialogues" above).
  Anducar (`res:17810`, created with `0x45` in `QIS_OnEnter55` and `start_ek`, preserved by `endkampf_go`) lies on by his `+0x1F4` bit `0x2000` after `Ende_teil2` is removed at death, until his queue lifts him (**confirmed** by code and on the data).
- A `PlayAnim` at its turn (`0x59E151`) waits only while the creature stands in the sub-states `0x64` to `0x66`, so on a dying creature (the action 6) it writes the action 0 of the sub-state `0x65` with its slot at once, and the standing action plays the clip in the same tick in place of the lying clip.
  With more entries waiting, the entry done (`0x59F2AA`) sets the AI's state and its sub-state to 0 (the state 9 is not spared), so the creature stands with health 0, which the life test still counts as dead.
- A creature standing with health exactly 0 and an AI state other than 1 dies again at the standing action's tail (`0x546060`, the sub-states other than 0 and `0x65` to `0x67`), running its death's functions again at the next tick.
  It sets the AI's state 9 and its sub-state 0, and in a network game the action 6, then tells the network (`0x54D760(0x11A)`; **confirmed** by code).
  A dead creature stands only as a clip lifts it: a queued `PlayAnim` (above) or, outside the mode, the event `0x108` of Shaddar alone ("`PlayAnim`" above); so no script of the campaigns comes to a second death: Anducar's `SetHP` of quest 56 comes 0.5 s into his clip of 4.78 s, and Shaddar's clip 163 at quest 81 is held and never ends ("`PlayAnim`" above).
  Anducar's clip 144 (`ANDU_ATTACK_SPECIAL01`, 4.78 s at 1) plays past `refresh_a` (~0.51 s into the clip), whose `SetHP 100` gives him health while sub-state `0x66` still holds, so `0x546060` is never reached (**confirmed** by code).
- `QIS_OnEnter56` queues on the dead Anducar `PlayAnim` 144, two `PlaySound`s, two `Wait`s, two `PlaySound`s, a `Wait` and `CallFunktion refresh_a` (four `PlaySound`s in all); its nine `Partikel`s name one creature and act at once (**confirmed** on the data).
  Its waits of `0x5F` −50 share one deadline on the real clock, 0.51 s at most after the record ran, and `refresh_a` runs with the anim bit clear, the mode ended by the function's own `SetPlayMode`.
  `refresh_a` gives him health (`SetHP` 100, his body already standing), turns him into type 183 in place (`Morph` `0x464170`, keeping the same object and id in `0x464BD0`, at the new type's full health), arms him (`GiveItem 1804`) and makes him hostile with `the_end_of_uw` (**confirmed** by code).
  It then casts `ECS_METEOR` from that same morphed type-183 object at Vilya (`cpos:res:17790`) before setting her health to 0.

## Differences from the openheilig table

openheilig's tag table (MIT; derived from a Linux build with addresses `0x08xxxxxx`) differs from the GOG client in eight places:

- 0x1F carries 4 bytes, not 3, or a variable reference.
- 0x9F is a variable reference, not 3 bytes.
- 0x92 carries two strings.
- 0x37 and 0x4B carry a byte and an optional string.
- 0x71 is a marker.
- 0x0B, 0x38 and 0x5F can carry a name after the sentinel 0xFFED2979.
- 0x6F carries an i32 before its string.
- In openheilig, an unconsumed tail ends a record at a 0x00 tag.
  With the GOG table, every tag-stream record of the release consumes its body exactly, except the 11 truncated `TriggerPatch` records ("Operand reader `FUN_00472BC0`" above; docs/02 §7.3) and the non-tag-stream types 40 and 41.
