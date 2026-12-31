# The evidence of docs/re/equipment.md

What runs of the original showed, as docs/re/evidence/README.md tells.

## The weapons whose model lacks the left hand's socket

**Confirmed** on the data 2026-12-09 for #4762: a scan of the developer's GOG installation and of the converted script trees, no run of the original.

- The setup:
  - the items table as the client builds it: `PAK/Items.pak`'s used slots, then, in `Weapon.pak`'s order, each record's parent's entry copied into its child's, the child keeping its `+0x18` and its `+0x20` (`0x4257A0`);
  - each slot's `Weapon.pak` record, the one whose id (`+0x80`) is the slot (`0x434100`), its kind (`+0x1E`) and its flags (`+0x84`);
  - each type's model by the name at its entry's `+0x37`, its bones from `PAK/models.pak` and `PAK/models03.pak` as `tools/analysis/formats/grn_dump.py` reads their skeletons, the names compared with and without case;
  - the `CreateNPC` and `EquipNPC` item lists of the converted trees (`assets-src/netscript/`), each list's hands worked out by `0x54ACC0` and `0x54B130`, and the trees' `MakeGroup` rules by their three slots' pools of `wea.bin` (`tables/weapon_groups.ron`);
  - in `Sacred.exe`, the 59 instructions after each call of `0x434030` and after each load of the weapons' table's pointer (`+0x563004`), the registers that hold the record followed, for every access of its byte `+0x1E`.
- What was found:
  - 4,756 types have a record, 1,261 of them weapons (the category 5) and 170 shields (13); every shield has `Bone_weapon_02`, as the torches 5632 and 5633 have;
  - 199 weapons lack `Bone_weapon_02`, none of them holding it in another case: 13 ranged ones (7 of the kind 13, 6 of the kind 14) and 186 others of 24 models;
  - the 186: 41 fist weapons of the kind 0 (4067 to 4072 and the types derived from them), 140 of the kind 4 of 15 models, 1777 of the kind 0 and the record's flags `0x80001740`, and 1711, 1846, 3175 and 7087 of the kind 1 and the flags `0x80C0163F`, `0x80C0163F`, `0x80CE053F` and `0x80CF053F`;
  - `models.pak` holds `DWARF_WARHAMMER.GRN` twice (its records 726 and 1416), byte for byte the same;
  - the kinds of the 4,883 records: 0 3,701 times, 1 413, 2 85, 3 59, 4 252, 5 52, 6 3, 7 191, 10 55, 12 59, 13 7 and 14 6;
  - the heroes' models: both sockets in `GLADIATOR.GRN`, `ELVE_SORCERESS.GRN`, `dwarf.grn` (with its `Shildbone`) and `Daemonia.grn`, `Bone_weapon_01` alone in `SERAPHIM.GRN`, neither in `MAGICIAN.GRN`, `DARKELVE.GRN`, `VLADY_D.GRN` and `VLADY_N.GRN`;
  - of 27,036 item lists of the trees, 1,674 hold one of the 145 types that are not fist weapons, and 11 put one into the left hand: the creature 32's `CreateNPC` of 1722 (the kind 1, in the right hand) and 1775 (the kind 4, in the left);
  - the pools that hold one of the 145 types (72, 83, 114, 115, 116, 132, 133, 146, 209, 214 and 215; 209 holds 1711 and 1846) stand only in the first slot of the trees' `MakeGroup` rules;
  - the code's one store of a record's `+0x1E` is `0x555611`; its reads are those of the note's table, two of them in code that nothing calls (`0x42A160` and `0x42B5C0`, neither a call nor a pointer leading there).

The claims it bears: docs/re/equipment.md, "The bones" and "The move into the right hand"; docs/02 §6.2, the kinds on file.

## The right hand's exceptions in the data

**Confirmed** on the data 2026-12-10 for #4873: a scan of the developer's GOG installation, the converter's tables and the converted script trees, no run of the original.

- The setup:
  - the items table and the `Weapon.pak` records as `tables/items.ron` and `tables/weapons.ron` give them, each type's name by `tables/type_names.ron` (docs/02 §6.9), a type without an entry there taking its model's name, as `0x43CED0` does;
  - each type's model by its entry's name, its bones from `PAK/models.pak` and `PAK/models03.pak` as `tools/analysis/formats/grn_dump.py` reads their skeletons, and its motion slots from the models' descriptors (`+0x70`);
  - the `CreateNPC`, `EquipNPC`, `MakeGroup` and `FillSector` records of the 20 converted trees (`assets-src/netscript/`), the rules' first and second slots by `wea.bin`'s lists (`tables/weapon_groups.ron`), the types' own lists of `0x47F8E0` applied to a first item (docs/re/spawning.md, "`MakeGroup`"), and an `EquipNPC`'s creature by the `Morph` or the `CreateNPC` of its name before it.
- What was found:
  - the names that hold `_OGRE`, the case counted, of the types of the category 5: those of 1800 to 1804 alone, whose records have the flags `0x80000040` and the kinds 1 (1800 to 1802) and 2 (1803, 1804), and whose models `o_axe`, `o_club`, `o_mace`, `o_sword_01` and `o_sword_02` have both sockets;
  - the pools that hold them: 75, 128, 129 and 130; the rules of other types than the ogres, the trolls and the Fetzers take none of them as a second item;
  - their `CreateNPC`s: the creature 37 with 1800 (29 records in 20 trees), 39 with 1801 (33 in 11), 41 with 1802 (11 in 11), 43 with 1802 (22 in 11), 51 with 1800 to 1803 (109 in 20) and 84 with 1801 (20 in 20); their `EquipNPC`s: quest 56's 1804 on `res:17810`, after its `Morph` into 183 (11 trees);
  - the holders' skeletons: `Bone_weapon_01` in `Fetzer.grn`, `Fetzer01.grn` and `Fetzer02.grn` (202, 344, 359), none in `OGRE_CLOTH.GRN`, `OGRE_METAL.GRN`, `TROLL.GRN` (49, 51), `ORC_CHAMP.GRN` (37, 84), `MINOTAUR.GRN`, `MINOTAUR_METAL.GRN` and `Anducar_Demon.grn` (183);
  - the Fetzers' `Bone_weapon_01`: the child of `Bip01 R Hand`, its local translation (11.055, 5.875, −0.628), its rotation the quaternion (0.087, 0, 0, 0.996), its scale 1, the hand's own translation (37.172, 0, 0) from `Bip01 R Forearm`, the same in the three models;
  - the Fetzers' rules: every one of the 20 trees' rules that names 202, 344 or 359 (9,420 each) has the first slot of the pool 203 at 23 % and the second of the pool 224 at 0 %, 471 each in the Seraphim's tree, where 56 fill lines name 202 and 41 name 344; their models have the motion slots `0x54` and `0x59` and none of the other six that the general maker asks;
  - the five types of `0xE43` to `0xE49`: `TYPE_WEAPON_GARDE_AXE`, `_AXE01`, `_SWORD01`, `_SWORD02` and `_SWORD03`, the category 5, the kind 1, the flags `0x80000540` (3651, 3652) and `0x80000040` (3655 to 3657), no `_OGRE`; 3653 and 3654 the guards' shields, the category 13;
  - the pools that hold them: 202 (3651, 3655 to 3657 and the shields 3653 and 3654) and 203 (3651, 3652, 3655, 3656), in `wea.bin` as in the start scripts; no `CreateNPC` or `EquipNPC` names them;
  - the rules that take them: the types 187, 205 to 208, 253 to 255 and 330 to 332, the pool 202 at 80 % (26,280 rules each), and 204 and 350, the pool 203 at 23 % (4,300 each);
  - their holders' skeletons: `Bone_weapon_01` in every model of 187, 204 to 206, 208, 253 to 255, 330 to 332 and 350, and none in `Fuerstengarde_var1.grn` (207), which has `Bone_weapon_02` and `Bip01 R Hand`.

The claims it bears: docs/re/equipment.md, "The right hand's bone"; docs/02 §6.9, the names that hold `_OGRE`.

## The shipped Dwarf's sets and heavy hammer 1848 in slot 12

**Seen**: the shipped Dwarf's `save/hero06.pax` holds in its set 0 the heavy hammer 1848 in the half 0 alone (in its set 1 the items 3014 and 7692, in its set 2 the musket 1853 in the half 1, in its set 3 the shield 3096 and the pistol 1856, which the load chose; `tools/analysis/formats/amh_dump.py --saves --sets`), and the key 1 choosing that set equipped the hammer into the slot 12, the slot 13 left empty.

The claims it bears: docs/re/equipment.md, "The hand an item goes in".

## The Dwarf's heavy hammer 1848 and rings attached by 0x555300

**Seen** 2026-11-28 for #3964 under the driver of #448 (the shipped Dwarf at the Underworld's start; probes of `0x555300`, of `0x44C670`, of Granny's attach at `0x44C93E` with the two bones' indices and its mask, and of its answer at `0x44C944`):
- the key 1 chose the set 0: the hammer 1848 into the slot 12, joined by its `Bone_weapon_02` (its bone 7) onto the Dwarf's own `Bone_weapon_02` (his bone 107), the mask `0x3F`, the attach answering 0; in the frames the golden hammer lies across his body, its head before his legs, its haft rising to his hands at his right side;
- a second hammer put into the slot 13 by the driver's `wear 1848 --slot 13`: the `Bone_weapon_01` that its model lacks came as its bone 0, joined onto his `Bone_weapon_01` (his bone 109), the attach answering 0; in the frames it hung by its head from his right hand, its haft reaching down to the ground before him;
- the rings of the slots 8 and 9 joined by their `Bone_weapon_01` (their bone 2) onto his `Bip01 L Finger31` and `Bip01 R Finger31` (24 and 50).

The claims it bears: docs/re/equipment.md, "The bones".

## New-game item model and attach trace across all classes

**Seen** 2026-10-26 for #1132 in the original under the driver of #448: the model loader `0x412590` and the slot's attach `0x555300` traced through a new game of each class.

- Fixed starter weapons: the Daemon's 7908 drew `ORCHIDEE.GRN` (7908 → 7803 → 1773) with texture 8578, a golden clawed hand in her right hand; the Vampiress's 7906 drew the long `SWORD.GRN` with texture 8639 on her `Bip01 R Hand`, her skeleton having no `Bone_weapon_01`.
- Starting worn cosmetic models: the Seraphim wore `SeraHair01.grn` (texture 7363), the Gladiator his white kilt and belt `Gladiator_belt.grn` (7204), the Battle Mage his hood `magician_cowl.grn` (7319), the Vampiress her white hair `vlady_d_hair.grn` (7372) and the Dwarf `dwarf_goggles.grn` (7178); the Daemon wore nothing but her model.

The claims it bears: docs/re/equipment.md, "The item's model" and "Worn items and the classes' defaults".

## The Seraphim's worn armour, wings, brooch and rings

**Seen** 2026-10-28 for #1307 and #1334 in two runs of the original on the Seraphim, comparing worn equipment slots against `opensacred-game`.

- Equipped black helmet 3005 (slot 0), armour 3003 and wings 3111 (slot 17): the helmet, armour and wings all showed on the Seraphim, with her default hair absent beneath the helmet.
- Equipped brooch 4776 (amulet) and rings 4876 in slots 8 and 9 (attached to `Bip01 L Finger31` and `Bip01 R Finger31` by `0x401AE0`): the brooch showed on her chest, while the rings showed nothing on her hands even at the closest zoom.

The claims it bears: docs/re/equipment.md, "The bones" and "Worn items and the classes' defaults"; docs/decisions/items.md, "Rings not drawn on hands".

## Choice and import figures' attachment bones (0x6F3E90)

2026-12-27, for #6727: the original `Sacred.exe` under its driver (`tools/original/host.py`, `--holder equipment-audit-researcher`).

- The setup: from the main menu, traced `0x6F418A` (`GrannyAttachSequence` call in `0x6F3E90`, probing class `ebp+0x2f8`, slot `esi`, item bone index `[esp+8]`, and figure bone index `[esp+0x14]`), opened the Ancaria New Game choice screen (`UI_LABEL_NEWGAME`), then toggled Import (`UI_BTN_TOGGLE`) to display the shipped `save/hero06.pax` (Dwarf) and `save/hero07.pax` (Daemon); bone indices were matched against the converted glTF skeletons (`assets-src/models/`).
- What was seen:
  - Ancaria choice (frame 1891): Wood Elf (class 5) slot 12 bow 1743 attached item bone `2` (`Bone_weapon_02`) onto figure bone `29` (`Bip01 L Hand`, not `Bone_weapon_02` bone `70`); Seraphim (1) slot 13 → bone `69`, slot 17 wings → item bone `74` onto bone `6` (`Bip01 Spine2`); Gladiator (2) slot 13 → bone `67`; Battle Mage (3) slot 13 → bone `29`; Dark Elf (4) slot 12 → bone `19`, slot 13 → bone `11`; Vampiress (6) slot 13 → bone `20`; Dwarf (8) slot 13 musket 1853 → bone `109` (`Bone_weapon_01`); Daemon (9) slot 12 shield 1246 → bone `16` (`Bip01 L Forearm`), slot 13 sword 1242 → bone `72` (`Bone_weapon_01`).
  - Import choice (frame 1904): shipped Dwarf `hero06.pax` (class 8) slot 12 shield 3096 attached item bone `1` (`Bone_weapon_02`) onto figure bone `11` (`Bip01 L Forearm`, not `Shildbone` bone `108`), slot 13 pistol 1856 onto bone `109` (`Bone_weapon_01`), and rings in slots 8–11 onto bones `24` and `50` (`Bip01 L Finger31`, `Bip01 R Finger31`); shipped Daemon `hero07.pax` (class 9) slot 12 → bone `16` (`Bip01 L Forearm`), slot 13 → bone `72` (`Bone_weapon_01`), rings in slots 8–11 → bones `35` and `66`.

The claims it bears: docs/re/equipment.md, "The choice of the hero's figures".

## Socketless weapon 1711 moved on set edit and preserved on hero load

2026-12-27, for #6727: the original `Sacred.exe` under its driver (`tools/original/host.py`, `--holder equipment-audit-researcher`).

- The setup: new game as Dark Elf (class 4, `DARKELVE.GRN`, no `Bone_weapon_01`), `god on`, `level 10`, `skills learn 6 1` (Dual Wielding), starting blade 7903 (ref 17) in active weapon set 0 half 1; spawned socketless kind-1 weapon 1711 (`DWARF_WARHAMMER.GRN`, ref 1350) with `item 1711`, picked it up into the backpack, traced `0x6E14C0`, `0x6E0E30`, `0x6E1690`, `0x555300`, `0x44C670`, and `0x5D8730`, dropped 1711 onto the right half (half 0) of the already-selected set 0 (`weapon0` at 244,723), pressed key `1`, then repeated the half-0 drop, put a second 1711 (ref 1351) into slot 12 via `wear 1711 --slot 12` alongside ref 1350 in slot 13, saved, and reloaded the save.
- What was seen:
  - Dropping 1711 into half 0 of the already-selected set 0 (frame 7213, and repeated at frame 11633 with `0x44C670` string args traced): `0x5D8730` wrote `(0, 0, 1350, 1)`; `0x6E0E30` called `0x6E1690(0, 1)` (and `0x6E14C0` called `0x6E1690(0, 1)` again); `0x555300(hero, 12)` returned slot `13` (`0x0400000D`) and called `0x44C670` on 1711 with `("Bone_weapon_01", "Bip01 L Hand", 0x3f) = 1`; `0x555300(hero, 12)` then attached 7903 (ref 17) returning slot `12` (`0x0400000C`) with `("Bone_weapon_02", "Bip01 L Hand", 0x3f) = 1`; on the same frame, `0x6E29E0` called `0x5D8730(0, 0, 17, 1)` and `0x5D8730(0, 1, 1350, 1)`, swapping set 0's halves; `wear` showed `slot 12: 17 type 7903`, `slot 13: 1350 type 1711`, and the frame showed both 1711 and 7903 overlapping on the Dark Elf's left hand with his right hand empty.
  - Pressing key `1` after the first drop (frame 10205): `0x6E1690(0, 1)` re-equipped the now-swapped set 0, calling `0x44C670` on 7903 with `("Bone_weapon_02", "Bip01 L Hand", 0x3f) = 1` (`0x555300` → `12`) and on 1711 with `("Bone_weapon_01", "Bip01 R Hand", 0x3f) = 1` (`0x555300` → `13`), moving 1711 visually into his right hand.
  - Saving and reloading with `slot 12: 1351 type 1711` and `slot 13: 1350 type 1711` (frame 16134): `0x6E1690` did not run; `0x555300(hero, 12)` returned `12` with `0x44C670("Bone_weapon_02", "Bip01 L Hand", 0x3f) = 1`, `0x555300(hero, 13)` returned `13` with `0x44C670("Bone_weapon_01", "Bip01 R Hand", 0x3f) = 1`, and `wear` stayed `slot 12: 1351 type 1711`, `slot 13: 1350 type 1711`.

The claims it bears: docs/re/equipment.md, "The hand an item goes in" and "The move into the right hand"; docs/decisions/items.md, "Moved left-hand weapon attaches to Bip01 R Hand".

## Fetzers holding ogres' weapons on Bip01 R Hand

2026-12-27, for #6727: the original `Sacred.exe` under its driver (`tools/original/host.py`, `--holder equipment-audit-researcher`).

- The setup: Dark Elf game (`god on`), traced `0x555702` (call to `0x44C670` inside `0x555300`, probing creature type `esi+0x10`, item type `ebx+0x10`, item socket `[esp+8]`, and holder bone `[esp+0xc]`), teleported to sector `(12, 5)` (cell `800,352`, whose `FillSector` fills Fetzers `202` and `344` and `MakeGroup` spawns `202`, `344`, `359` with pool `203` at 23 %).
- What was seen (frame 26331):
  - Fetzer `202` with `1804` (`TYPE_WEAPON_SWORD02_OGRE`): `("Bone_weapon_01", "Bip01 R Hand")`;
  - Fetzer `202` with `1800` (`TYPE_WEAPON_AXE_OGRE`, twice): `("Bone_weapon_01", "Bip01 R Hand")`;
  - Fetzer `344` with `1804` (twice): `("Bone_weapon_01", "Bip01 R Hand")`;
  - Fetzer `359` with `1800`: `("Bone_weapon_01", "Bip01 R Hand")`;
  - in the same frame, creature `349` with non-`_OGRE` `3134`: `("Bone_weapon_01", "Bone_weapon_01")`.

The claims it bears: docs/re/equipment.md, "The right hand's bone".
