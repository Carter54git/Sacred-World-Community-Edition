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
