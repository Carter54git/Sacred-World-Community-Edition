# Equipping a creature: the hands and the sockets

Recovered from the GOG `Sacred.exe` 2.28 with Ghidra 12.1.4 on 2026-10-18.
The item categories and the weapon kinds are in [docs/02 §6.1](../02-data-formats.md#61-itemspak-itm-v5-the-object-template-database) and [§6.2](../02-data-formats.md#62-creaturepak-cif-and-weaponpak-wpn); the `CreateNPC` record is in [§7.3](../02-data-formats.md#73-the-opcode-space-141-and-113).
Status: **confirmed** on the code unless marked otherwise.
Implemented in `opensacred-convert` (`tables`), `opensacred-data` (`heroes`, `tables`), `opensacred-game` (`choice`, `equipment`, `game`, `npcs`, `npcs/equipping`, `npcs/holding`), `opensacred-oracle` (`items`) and `opensacred-rules` (`equipment`) (generated from the code's citations of this note).

## The slots

A creature has 19 equipment slots, a word each from `+0x1A4` (slot 12 at `+0x1D4`, slot 13 at `+0x1D8`).
`0x401A70` sorts them in two: slots 0–7 and 14–16 are worn (merged into the creature's skeleton), slots 8–13, 17 and 18 are attached to one of its bones.
Slot 12 is the left hand, slot 13 the right; by the bones below, slots 8–11 are the rings' fingers, 17 the back and 18 a horse.

## The hand an item goes in

`0x54ACC0` picks an item's slot from its category (`items.pak +0x2E`) and, for a weapon, its kind (`+0x1E` of its `Weapon.pak` record):

- a shield (category 13) goes in the left hand;
- a weapon (category 5) of kind 7 (the bows) or 12 (the crossbows) goes in the left hand; any other weapon, and one without a `Weapon.pak` record, in the right;
  **Seen**: the driver's `wear` of the long bow 1733 put it into the slot 12, the left hand, and the kite shield 1200 after it into the same slot, in the bow's place (docs/re/evidence/movement.md, "The Mage's long bow and kite shield by their slots").
- the other categories go to the other slots (rings, amulets, armour), or none.

`0x54B130` equips an item into that slot when it is empty.
When the slot is the right hand and it is taken, a weapon goes in the left hand if that is empty (a second blade).
Otherwise the item is not equipped: a left-hand item whose hand is taken does not move to the right.
Read again 2026-11-28 for #3964 (**confirmed** by code): `0x54ACC0` names the kinds 2 and 3 apart and gives them the right hand, as every weapon kind but 7 and 12, so that an NPC equipped by `0x54B130` holds a great axe or a hammer of the kind 3 in its right hand; the types 5632 and 5633 (`0x1600`, `0x1601`) and every item that `0x427CD0` admits take the left.

**A hero's weapon sets** put their items in the hands by their halves, not by `0x54ACC0` (read 2026-11-28 for #3964, **confirmed** by code and **seen**):
- the set's change (`0x6E1690`, the taskbar's) takes both hands off (`0x556A30` of 12 and 13), then equips the set's half 0 into the left hand (`sdk_EQUIP(12)`) and its half 1 into the right (`sdk_EQUIP(13)`; into the left where the right still holds an item, `+0x1D8`);
- the sets' rule puts a weapon of the hands 1, the kinds 3, 7 and 12, into the half 0 (docs/re/inventory.md §5), so a hero holds a great axe or a hammer of the kind 3 in the left hand, as a bow, where an NPC's goes in the right.
- **Seen**: the shipped Dwarf's `save/hero06.pax` holds in its set 0 the heavy hammer 1848 in the half 0 alone (in its set 1 the items 3014 and 7692, in its set 2 the musket 1853 in the half 1, in its set 3 the shield 3096 and the pistol 1856, which the load chose; `tools/analysis/formats/amh_dump.py --saves --sets`), and the key 1 choosing that set equipped the hammer into the slot 12, the slot 13 left empty.

The `CreateNPC` handler (`0x482510`) keeps the record's `0x02` operands after the first, the creature, in their order, and once the creature is made equips each of them so (`0x54B130`).
The start script's soldiers carry a sword and a kite shield, or a crossbow; its dark elves two blades.

## The bones

`0x555300` attaches an item of a bone slot by two bones: the item's socket and the creature's bone that takes it.

- **The item's socket**: `Bone_weapon_02` in the left hand, `Bone_weapon_01` in the right and in the other slots, `Bone_spine` on the back (slot 17), `Bip01` on a horse (slot 18).
  The names come from a table of 32-byte strings at `0x8E7200` (`0x401000`).
- **The creature's bone** (`0x401AE0`, by the slot and the item's category):
  - in a hand, the hand, `Bip01 L Hand` or `Bip01 R Hand`, for the categories 5 (the weapons) and 7 (the objects 5100 to 5112), the forearm, `Bip01 L Forearm` or `Bip01 R Forearm`, for a shield (13), and none for another category;
  - `0x44C670` tries the spelling `Bip01 L ForeArm` when the first is missing;
  - a ring's (category 8) is `Bip01 L Finger31` or `Bip01 R Finger31`; an amulet's (category 20) `Bip01 Neck`; the back's (category 25, the Seraphim's wings) `Bip01 Spine2`; a horse's `horse_bone`, whatever its category.
- `0x555300` puts the creature's own `Bone_weapon_02` or `Bone_weapon_01` in the hand's place for some items: in the left hand for any weapon (below), in the right by the item's category, its type and the creature's type ("The right hand's bone" below).
- A left-hand item that is not a ranged weapon and whose model lacks `Bone_weapon_02` goes to the right hand when that is empty ("The move into the right hand" below).
- Of the heroes' skeletons, the Gladiator's, the Wood Elf's, the Dwarf's and the Daemon's have both sockets, the Seraphim's `Bone_weapon_01` alone, and the Battle Mage's, the Dark Elf's and the Vampiress's neither (**confirmed** on the data: docs/re/evidence/equipment.md, "The weapons whose model lacks the left hand's socket").
- The dwarf (creature 8) holds its left-hand item by its own `Shildbone` when its skeleton has one.
- `0x555300` by the slot (**confirmed** by code):
  - the right hand (13, `0x55571A`): the item's socket `Bone_weapon_01`, and the creature's bone of "The right hand's bone" below;
  - the left hand (12): the dwarf's `Shildbone` first, where his skeleton has it; the item's socket `Bone_weapon_02`; then an item whose model lacks that socket goes into an empty right hand, and its attach on as the right hand's ("The move into the right hand" below);
  - for a weapon in the left hand, the creature's own `Bone_weapon_02` where its skeleton has one, taking the place of the dwarf's `Shildbone`, which so holds his shields alone.
- `0x44C670` looks both names up through `GrannyGetBoneIndexFromName` (`0x403600`, `0x1002C450` of `granny.dll`) and tests neither answer, but for the forearm's second spelling: the skeleton's search (`0x10007CF0`) writes 0 into the index before it looks and leaves it so where no bone has the name, so that a missing name gives the bone 0, the skeleton's `__Root` (docs/02 §4.2), and the attach goes on with it.
  Granny's compare is asked with the flag 1 (`0x10022910`, `0x1003EF60`; **hypothesis**: case aside).
  So an item whose model lacks its hand's socket is held by its root on the creature's bone, and a creature that lacks the bone holds the item at its own root; the attach fails only for a bone past the skeleton's count (`0x100322B4`, its error 7), and then `0x555300` makes the item's model anew (`0x44D7B0`) and joins nothing.
- **Seen** 2026-11-28 for #3964 under the driver of #448 (the shipped Dwarf at the Underworld's start; probes of `0x555300`, of `0x44C670`, of Granny's attach at `0x44C93E` with the two bones' indices and its mask, and of its answer at `0x44C944`):
  - the key 1 chose the set 0: the hammer 1848 into the slot 12, joined by its `Bone_weapon_02` (its bone 7) onto the Dwarf's own `Bone_weapon_02` (his bone 107), the mask `0x3F`, the attach answering 0; in the frames the golden hammer lies across his body, its head before his legs, its haft rising to his hands at his right side;
  - a second hammer put into the slot 13 by the driver's `wear 1848 --slot 13`: the `Bone_weapon_01` that its model lacks came as its bone 0, joined onto his `Bone_weapon_01` (his bone 109), the attach answering 0; in the frames it hung by its head from his right hand, its haft reaching down to the ground before him;
  - the rings of the slots 8 and 9 joined by their `Bone_weapon_01` (their bone 2) onto his `Bip01 L Finger31` and `Bip01 R Finger31` (24 and 50).
- So the seven weapon models among the converted ones that lack `Bone_weapon_01`, `axe_bright`, `axe_dark`, `axe_heavy`, `greataxe`, `greataxe_1blade`, `hammer_eckig` and `hammer_heavy`, are all of the kind 3 (the types 1821 to 1832, 1843 to 1845, 1847 and 1848, by `tables/items.ron` and `tables/weapons.ron`), and have `Bone_weapon_02`: a hero's set holds them in the left hand by it, and an NPC that `0x54B130` equips holds them in the right by their roots.
  The weapon 3113 (`serashield03`, the category 5, the kind 0) lacks `Bone_weapon_01` too and goes in the right hand, by its root.
- `opensacred-game` follows it since #3964: a weapon set's items go in their halves' hands, the half 0 the left and the half 1 the right (`arsenal::Maker::arms`, `npcs::in_halves`), a template's items by their kinds as an NPC's (`npcs::hands`); and the join takes the model's root, `__Root`, for an item's socket or a holder's bone that is missing (`npcs::equip`), where it dropped the item before.
  A left hand's weapon whose model lacks `Bone_weapon_02` goes into an empty right hand, a chosen set's halves swapped (`sets::arm`, `npcs::equip`; docs/decisions/items.md, "Left hand's weapon moved without the kind's write").
  So the shipped Dwarf's set 0 holds the heavy hammer 1848 in his left hand by its `Bone_weapon_02` (**seen** 2026-11-28), and an NPC's great axe or hammer hangs by its root from its right hand.

`0x44C670` then looks both bones up by name and calls Granny's `AttachSequence` with the item's socket, the creature's bone, a mask of `0x3F` (0 for a horse) and `0x1FF`.

**Hypothesis**: the mask `0x3F` attaches the socket's position and orientation, not its scale.
The dark elves' blades (`weapon_Dunkelelf_*.grn`) have sockets of scale 0.23 and meshes as long as a sword's; attached with the scale, they stood four times too long.
The scales of the nodes above a socket still place it: eleven items' sockets lie under a scaled node (docs/02 §4.2), and the daggers placed without that scale were held a hand's width off their grip, where the original's are in the fist (#814).

### The right hand's bone

`0x555300` joins an item of the slot 13 (`0x55571A`) by its socket `Bone_weapon_01`, which it does not look for in the item's model, onto a creature's bone that it chooses in three steps, the last that holds naming it (**confirmed** by code):

1. `0x401AE0`'s bone, by the category (`+0x2E`) of the item's type's entry in the items table (`0x425EA0`): `Bip01 R Hand` for the categories 5 and 7, `Bip01 R Forearm` for 13, none for any other.
2. For the category 5 alone, the creature's own `Bone_weapon_01`, where its skeleton has one (`0x403600` on the creature's model, its `+0x40` and `+0x44`, answering 0 where Granny finds the name) and the name that `0x43CED0` gives the item's type (at `0x555843`; docs/02 §6.9) does not hold `_OGRE`.
3. For the item types 3651, 3652, 3655, 3656 and 3657 (`0xE43`, `0xE44`, `0xE47` to `0xE49`, tested from `0x555868`), the creature's `Bone_weapon_01` whether its skeleton has one or not, unless the creature's type (`+0x10`) is 207 (`0xCF`).

- The name's test is the C library's `strstr` (`0x84A760`), so that the case counts.
- `0x44C670` then joins the two ("The bones" above), and answers no at once where it is given no creature's bone: an item of the slot 13 of a category other than 5, 7 and 13, and not of the five types, is joined to nothing, and `0x555300` makes its model anew (`0x44D7B0`).
- A name that the creature's skeleton lacks gives its bone 0 ("The bones" above), so that step 3 holds one of the five types at the root of a creature without `Bone_weapon_01`.
- An item moved into the slot 13 from the slot 12 takes steps 2 and 3 alone, its step 1 the left hand's bone, the Dwarf's `Shildbone` where he has one ("The move into the right hand" below).
- In play the slot 13 holds a weapon alone, so that step 1 gives `Bip01 R Hand` and steps 2 and 3 alone change it:
  - `0x54ACC0` gives it the category 5 alone ("The hand an item goes in" above), and the equipment window's slot 13 takes the category 5 alone (`0x43EFC0`);
  - a weapon set's half 1 takes no shield (docs/re/inventory.md §5), a follower takes a shield into the left hand (docs/re/ai.md, "A hireling's hands"), and no shield moves from the slot 12 ("The move into the right hand" below).

What the data make of the two exceptions (**confirmed** on the data: docs/re/evidence/equipment.md, "The right hand's exceptions in the data"):

- The weapons whose name holds `_OGRE` are the ogres' weapons 1800 to 1804 alone (docs/02 §6.9), of the kinds 1 (1800 to 1802) and 2 (1803 and 1804).
- No hero may use them and no drop makes them, their records' flag `0x40` (docs/re/inventory.md, "Who may use an item (`0x54ABE0`, `0x5BF810`)"; docs/re/items.md, "Drops"): only creatures of the scripts and the fills hold them.
- The types' own lists of `0x47F8E0` give them to the ogres 39 and 40, the trolls 49 and 51 and the Fetzers 202, 344 and 359 (docs/re/spawning.md, "`MakeGroup`"); the scripts' `CreateNPC`s to the orc champions 37 and 84, the minotaurs 41 and 43, the ogre 39 and the troll 51; quest 56's `EquipNPC` gives 1804 to Anducar's demon 183, after the `Morph` that makes him one.
- Of these, the Fetzers' skeletons (`Fetzer.grn`, `Fetzer01.grn`, `Fetzer02.grn`) alone have a `Bone_weapon_01`; the others hold any weapon by their `Bip01 R Hand` already.
- So the `_OGRE` test changes the bone of the Fetzers alone: the ogres' weapon that their own list makes of any first item, 1800, 1803 or 1804, hangs by its `Bone_weapon_01` from their `Bip01 R Hand`, not from their own `Bone_weapon_01`.
- A Fetzer's `Bone_weapon_01` is a child of its `Bip01 R Hand`, 12.5 units off it (11.06, 5.88 and −0.63 along the hand's axes) and turned 10° about the hand's X, where the hand stands 37.2 units along the forearm.
- The Fetzers' rules give a first item at 23 % (the pool 203; 471 rules of each of the three types in the Seraphim's tree), and the general maker may give one by their models' slots `0x54` and `0x59` (docs/re/spawning.md, "`MakeGroup`").
- The five types of step 3 are the princes' guards' weapons, the axes 3651 and 3652 and the swords 3655 to 3657, of the category 5 and the kind 1; 3653 and 3654 between them are the guards' shields (the category 13), which go in the left hand.
- None of the five names holds `_OGRE`, so step 2 gives them a creature's own `Bone_weapon_01` where it has one, and step 3 changes the bone only of a creature without it.
- Their holders: the guards 187, 205 to 208, 253 to 255 and 330 to 332 and the hell golem 204 by their own list, which makes any first item one of the five, and the hell golem warrior 350 by its rules' pool 203; no `CreateNPC` or `EquipNPC` names one, and their records' flag `0x40` keeps them from the heroes and the drops.
- Of the holders' skeletons, `Fuerstengarde_var1.grn` (207) alone lacks `Bone_weapon_01`: step 3 would hold its weapon at its root, and its exception leaves it on its `Bip01 R Hand` of step 1.
- So step 3 changes no bone in play: every other holder takes its own `Bone_weapon_01` by step 2 already.

### The move into the right hand

`0x555300` tests each item that it attaches in the slot 12 by a bone, whatever its category, after it looks for the Dwarf's `Shildbone` and before the creature's own `Bone_weapon_02`; a fist weapon, worn (`0x43EE30`), is not tested.
The test reads nothing of the creature, so that it holds for the hero, a follower and an NPC alike.

- The item moves where all of these hold, tested in this order:
  - its type is no ranged weapon (`0x427ED0`: the kinds 7, 12, 13 and 14) and no crossbow or musket (`0x427E80`: 12 and 14);
  - its model, loaded where it is not, has no bone `Bone_weapon_02` (`0x44CA30` at `0x5555D7`, which answers no where Granny's lookup fails);
  - its type has a `Weapon.pak` record (`0x434030` at `0x5555EA`);
  - the slot 12 holds an item and the slot 13 none (`0x5555F3` to `0x555603`).
- The move: the slot 13 takes the item and the slot 12 empties (`0x555605`, `0x55560B`), 1 is written into the kind (`+0x1E`) of the type's record (`0x555611`), and the attach goes on as the right hand's (`0x55571A`).
- So the item hangs by its `Bone_weapon_01`, a weapon on the creature's own `Bone_weapon_01` by "The right hand's bone" above, else on the bone that the left hand gave: `Bip01 L Hand`, the Dwarf's `Shildbone` where he has one, a shield's `Bip01 L Forearm`.
  A hero without `Bone_weapon_01`, the Battle Mage, the Dark Elf or the Vampiress, so holds the moved weapon in the slot 13 but at the left hand.
- The record written is the type's own (docs/02 §6.2), which every item of the type reads: `0x434030` answers the table's record itself, and the store is that answer's only use.
- The table is read once, at the program's start (`0x434100` from `0x4257A0`, which `initApp` alone calls), so the kind stays 1 through new games and loads until the program ends.
- No other code stores a record's kind (**confirmed**: docs/re/evidence/equipment.md, "The weapons whose model lacks the left hand's socket").
- The kind 1 is the one-handed class (docs/02 §6.2).
- **Hypothesis**: the store is meant, not a slip: the kind lives in the type's record alone, no item keeps one of its own, and 1 is the one-handed class, which `0x54ACC0` puts in the right hand and the grips' rule (`0x5CEC00`) in either, so that it makes the type a one-handed weapon once its model shows that the left hand cannot hold it by its socket.
  Its other effects on a type of another kind, below, read as not weighed.

The readers of the kind, and what the store changes for a type of the kinds that the move admits (0 to 6, 8 to 11; the data hold 0 to 6 and 10):

| Reader | What the kind decides | Changed by the store |
|---|---|---|
| `0x54ACC0` | an item's hand where `0x54B130` equips it: 7 and 12 the left, any other the right | nothing |
| `0x5CEC00` | a weapon's grip for the sets' rule and a follower's (docs/re/inventory.md §5): 1 the left for 3, 7 and 12, 3 either hand for 0, 1, 5, 6 and 10, 2 the right for the rest, the pistols (13) and the muskets (14) among them | the grip 2 of the kinds 2 and 4 becomes 3 |
| `0x5CECD0` | two hands, the kinds 2, 3, 4, 7 and 12: the sets' rule, a follower's, `EquipNPC` (`0x481D80`) and the weapon's line of two hands in its description (`0x5CF066`) | the kinds 2 and 4 lose it |
| `0x5CEBE0` | the class of what a creature holds (`0x546F80`: its clips and its arts' slots, docs/re/motions.md), and a follower's test of its kind's first attack's slot (`0x6D6B90`) | the class becomes a one-handed weapon's |
| `0x578ED0` | the skill of what is held: 6 for the kind 8, 24 (unarmed) for the kind 0 (docs/re/fight.md, "The attack speed") | 0 no longer names the skill 24 |
| `0x5BF810` | who may use: the Dwarf not the kinds 4, 7 and 12, the Daemon not 7, the kind 3 the Gladiator's and the Dwarf's alone (docs/re/inventory.md, "Who may use an item (`0x54ABE0`, `0x5BF810`)") | the Dwarf may use a type of the kind 4 |
| `0x47F8E0` at `0x4807F7` | the general maker's second item, only after a first of a kind other than 2, 3, 4, 7 and 12 (docs/re/spawning.md, "`MakeGroup`") | a type of the kind 2 or 4 takes a second item |
| `0x5C3080`, `0x5C3130` | the made item's name's class (docs/re/items.md, "The made item's name (`0x5C3130`)") | an item made of the type takes a sword's or an axe's |
| `0x43EFC0` | the equipment window's slot 12, which takes the kinds 7, 12, 13 and 14 (docs/re/inventory.md §4) | nothing |
| `0x6F3E90` at `0x6F4C55` | the motion of a figure of the choice of the hero, by its right hand's kind | the Battle Mage's figure's staff 1716 is one of the kind 4 below |
| `0x427E30`, `0x427E80`, `0x427ED0`, `0x428000`, and the tests at `0x427F9A` and `0x427FEA` | the ranged kinds 7, 12, 13 and 14 | nothing |
| `0x42A160`, `0x42B5C0` | listings of the types, which no code calls | nothing |

Which items of the data reach the move (**confirmed** on the data: docs/re/evidence/equipment.md, "The weapons whose model lacks the left hand's socket"):

- Every shield with a `Weapon.pak` record (170 types) and the torches 5632 and 5633 have `Bone_weapon_02`, so that no shield and no torch moves.
- Of the weapons, 186 types of 24 models lack it and are not ranged: 41 fist weapons of the kind 0, worn and never tested; 140 staves and polearms of the kind 4; the Medusa's weapon 1777 of the kind 0; and four of the kind 1, 1711 and 1846 (`DWARF_WARHAMMER.GRN`), 3175 and 7087 (`WOODGOD_WEAPON.GRN`).
  13 ranged weapons lack it too, 7 pistols and 6 muskets, which the test leaves in the left hand.
- 1777's record has the flag `0x40`: no hero may use it and no drop makes it (docs/re/inventory.md, "Who may use an item (`0x54ABE0`, `0x5BF810`)"; docs/re/items.md, "Drops").
- The hero holds one of them in the left hand only by a weapon set: the half 0 takes a one-handed weapon of the grip 3 beside another in the half 1, with the skill 6 (docs/re/inventory.md §5), so the four of the kind 1 alone; a staff's grip is 2, its hands two.
  The set's change equips the half 0 first, while the right hand is empty (`0x6E1690`), so such a weapon goes into the right hand and the half 1's into the left; the bar's draw then writes the hands back into the set, its two halves swapped (docs/re/inventory.md §5).
- A follower with the skill 6 takes a weapon of the grip 3 into the left hand only beside the right hand's item (docs/re/ai.md, "A hireling's hands"); the player's press with the cursor empty then takes the right hand's item first, which may leave one of the four in the left with the right empty, to move at its next attach.
- An NPC holds a weapon in the left hand only beside a right hand's (`0x54B130`): in the scripts, the skeleton warrior 32's `CreateNPC` of the axe 1722 (the kind 1) and the staff 1775 (11 records), and no `MakeGroup` rule's second item from a pool that holds one of these types; the general maker's pair of the kind 1 may be two of the four.
- So wherever the move happens in play, the type is of the kind 1 already and the store changes nothing; the staves and the polearms would change only on an NPC whose right hand empties while its left holds one (**hypothesis**: no path of the game empties it so and attaches the left again).

The move is tested at each attach of the slot 12:

| Caller | When |
|---|---|
| `sdk_EQUIP` (`0x5560F3`) | an item equipped into the slot 12, by the set's change (`0x6E1690`), `0x54B130` and a follower's press among others |
| `0x5559E0` | a creature's model loaded, every slot attached in the order 0 to 18, so the slot 12 before the slot 13 |
| `0x555C50` | a creature's slots' models made anew, in the same order: the hero's load (`0x606D01`) and the let-go of the Gladiator's hold among others (docs/re/arts.md, "The Gladiator's") |
| `0x6058A0` (`0x606E4B`) | the hero's load, slot by slot |
| `cCreature_render` (`0x59A2EB`) | a frame drawn, for a slot's item whose `+0x14` bit `0x1000` is clear, not attached |

## The item's model

Read 2026-10-26 (#1132) in the code, and checked in the original with the driver of #448: the model loader `0x412590` and the slot's attach `0x555300` traced through a new game of each class.

- An item is drawn with the model that its type's items-table entry names at `+0x37` (`0x426250`) and the texture of its `+0x08` (`0x4262B0`), loaded by `cObject3D::grnSequenceLoad` (`0x44C330`); the draw of an object (`0x44B230`) sets that texture again as the draw's texture override where none is set (**confirmed**).
- A fixed item's entry is its root's: the items table's loader (`0x4257A0`) copies each record's parent's entry of 128 bytes into the child's, in `Weapon.pak`'s order, keeping the child's `+0x18` and `+0x20` (**confirmed**).
  So the Daemon's 7908 draws `ORCHIDEE.GRN` (7908 → 7803 → 1773) with the texture 8578, a golden clawed hand in her right hand, and the Vampiress's 7906 the long `SWORD.GRN` with 8639, on her `Bip01 R Hand`, her skeleton having no `Bone_weapon_01` (**seen** in the traces of their new games).
  The claws' sockets stand a quarter turn about their blades off every other hand weapon's, so that she holds the blades fanned from the back of her hand to her palm, and at the gauntlet's back, so that its grip lies under her fingers; the converter turns them and moves them onto her hand's grip (docs/02 §4.2, #3926, #3929).
- The class's variant that `0x555300` asks of `0x43CA20` before it attaches an item is never one for a hero: the switch answers none for a creature type below 32 (docs/re/items.md), so `bin/Rust.bin`'s entries of the types 1 to 6 are not used for the heroes, and the types 8 and 9 have none (**confirmed**).
- The overlays `PAK\ITEMS%.2d.PAK` (`0x429190`, after the hand-made patches of `0x4293B0`) put each of their records of a category other than 0 into the slot that its own `+0x76` names, over a base entry with a logged warning, their `+0x08` and `+0x66` raised by an offset of their pak's textures; `Items03.pak` has one such record, 3999 (**confirmed**).

## Worn items and the classes' defaults

- The slots 0–7 and 14–16 (`0x401A70`), and the fist weapons 4067 to 4072 in a hand (`0x43EE30`), are worn: the item's model, with its own skinned meshes and its copy of the skeleton, is merged onto its wearer's skeleton by `GrannyWearSequence` (`0x44C980`) and drawn after the wearer with its type's texture (**confirmed**).
- The client hides none of the wearer's meshes for a worn item: no mesh's name is in the executable, and the draws draw the whole base model, then each slot's model (**confirmed**; whether `granny.dll`'s `WearSequence` hides any is not read, **hypothesis**: it does not).
- A hero's class has a default item in a slot (`0x426580`): the Seraphim 4007 in slot 0, the Gladiator 4054 in slot 2, the Battle Mage 3219 in slot 0, the Vampiress (type 6, not her night's 7) 4028 in slot 0 and the Dwarf 3018 in slot 0; the Wood Elf, the Dark Elf and the Daemon have none (**confirmed**).
  The unequip (`0x556A30`) makes the default anew in its slot whenever that slot empties, giving nothing back when the item taken off is the default itself, and the hero's loader (`0x6058A0`) fills every such empty slot after a load; so such a slot is never bare.
  These five are the templates' cosmetic items (`items.pak +0x03` bit 1).
- With nothing in a slot, a hero shows its base model's own meshes, the Daemon's one mesh holding her wings, horns and red armour.
  In a new game (**seen** in the traces): the Seraphim wears `SeraHair01.grn` (texture 7363), the Gladiator his white kilt and belt `Gladiator_belt.grn` (7204), the Battle Mage his hood `magician_cowl.grn` (7319), the Vampiress her white hair `vlady_d_hair.grn` (7372) and the Dwarf `dwarf_goggles.grn` (7178); the Daemon wears nothing but her model.
- The Underworld's sets (`daemonia_armor0N_*`, `dwarf_*_*`, `vlady_*`) are item types of their own models and class bits (`Weapon.pak +0x84`), worn by category in the slots 0–5, 15 and 16; no generic piece is remodelled for a hero's class.

## The choice of the hero's figures

The figures of the choice of the hero (docs/re/menus.md) do not wear their templates' items but a showcase of a table compiled into the client at `0x9E3248`, loaded by `cUI_NetGranny` (`0x6F3E90`; **confirmed** by code and by a trace of the screen).
The table has eight entries of `0x50` bytes in the screen's order (the Gladiator, the Seraphim, the Daemon, the Dwarf, the Wood Elf, the Battle Mage, the Dark Elf and the Vampiress; docs/02 §6.8): `+0x00` the class, `+0x04`…`+0x20` eight item types, `+0x24`…`+0x30` the figure's position and its turn in degrees, `+0x34`…`+0x3C` three floats not read, and `+0x40`…`+0x4C` the figure's window in the screen's pixels, in which the cursor lights it (**seen**).
The position is of a world of Z up, X to the screen's right and Y towards the camera; the turn turns the figure about Z, its model's front, its +X, facing the camera at 0 and turning to the screen's left as the turn grows (the orientation that `0x6F3E90` gives the figure; **confirmed** by the frames).
The figures' camera (`0x6F50B0`) has its eye 100 units from the origin, a little below it at a pitch of −0.0592 rad, looking at it with Z up, a horizontal angle of 69.7°, a vertical one of 0.75 of that, its near plane at 10 and its far one at 1000, over the whole screen; so the Gladiator's feet at (−100, −82.5, −59) stand at the pixel (101, 663) (**confirmed** by code and by the frames).
The code at `0x70C710` puts the eight types into the slots 13, 12, 1, none, 0, 4, 2 and 17, so the fourth (the boots) is never shown, and `0x6F4E60` fills an empty slot 0 or 2 with the class's default.
`0x6F3E90` loads the models without textures, wears the slots 0–7 and 14–16 and the fist weapons onto the figure, and attaches the slot 13 on the figure's own `Bone_weapon_01` where its skeleton has one, else `Bip01 R Hand`; the slot 12 on `Bip01 L Forearm` for a shield, else on `Bip01 L Hand`, by the item's `Bone_weapon_02`; and the slot 17 by the item's `Bone_spine` on `Bip01 Spine2`; the draw (`0x6F1B30`) gives each item its type's texture.
So the Seraphim's figure wears her `SeraWings01.grn` (4006, category 25) on her back, which no hero wears in a new game.

| Figure | Slot 13 | Slot 12 | Slots 1, 0, 4 and 2 | Slot 17 |
|---|---|---|---|---|
| Gladiator | 1726 `sword_2handed.GRN` | – | 4054 `Gladiator_belt.grn` in 1, and in 2 as the default | – |
| Seraphim | 4008 `SeraWindslicer.grn` | – | 4004 `SeraArmor01.grn`, 4007 `SeraHair01.grn`, 4001 `SeraGloves01.grn`, 4005 `SeraBelt01.grn` | 4006 `SeraWings01.grn` |
| Daemon | 1242 `daem_schwert01.grn` | 1246 `daem_shield01.grn` | 1220, 1222, 1221, 1219 (`Daemonia_Armor01_*`) | – |
| Dwarf | 1853 `muskette_2.grn` | – | 3009, 3012, 3011, 3008 (`Dwarf_leather_*`) | – |
| Wood Elf | – | 1743 `BOW_ELB.GRN` | – | – |
| Battle Mage | 1716 `STAFF_FIGHT.GRN` | – | 3219 `magician_cowl.grn` in 0 | – |
| Dark Elf | 1865 `weapon_Dunkelelf_04.grn` | 1862 `weapon_Dunkelelf_01.grn` | – | – |
| Vampiress | 1726 `sword_2handed.GRN` | – | 4028 `vlady_d_hair.grn` in 0 | – |

A figure plays its model's motion of the slot that the table of `0x956E40` gives (`0x6F4C58`; docs/re/motions.md): of the standing's row by the class of what it holds, the right hand's weapon's kind (`Weapon.pak +0x1E`), 8 for a weapon in each hand but a shield, else the left hand's; the Vampiress and the Dark Elf of the fight stance's row, from slot 14 (**confirmed** by code and by a trace of the screen: the Gladiator's slot 3, the Seraphim's and the Daemon's 2, the Dwarf's 13, the Wood Elf's 8, the Battle Mage's 5, the Dark Elf's 22 and the Vampiress's 16).
The motions turn the figures as they play: the Dwarf's turns him from the camera to the screen's right and back, the Wood Elf's swings her bow from across her body towards the camera (**seen**).

## In `opensacred-game`

`npcs` gives each NPC of the scripts the items of its record, and each of the fills those of its `MakeGroup` rule (docs/re/spawning.md), in the client's hands: the item's model goes onto the NPC's bone with the item's socket at that bone, by the socket's position and orientation from the model's root, and wears its item's texture (`items.pak +0x08`).
The position is by the whole chain of the model's nodes, their scales included, and the orientation by the product of their rotations, which is the rotation of the whole chain in every item (`npcs::Chain`, #814).
Since #2512 the bone is sought on the holder's own skeleton alone, breadth first from its root, never in the models of the items it holds or wears, whose sockets bear the same names (`npcs::own_bone`): the Vampiress's skeleton has no `Bone_weapon_01`, and a sword put into her set beside her shield went onto her shield's socket, in her left hand; **seen** 2026-11-10, the sword in her right hand and the shield on her left forearm.
The weapons' kinds come from `Weapon.pak` by the item's slot, which is the weapon record's id (**hypothesis**, docs/02 §6.2).
Since #2286 an NPC's items that go into no hand, and a fill's third item of its rule, are worn, as the armour switch makes them for its type: each piece's model on the NPC's skeleton (`npcs::Mount::Worn`), but a ring's, an amulet's and the back's (docs/re/spawning.md).
A fixed item, a record of `Weapon.pak` without an `items.pak` slot of its own (the heroes' templates' weapons, 7900 to 7909), takes its parent's slot (`Weapon.pak +0x24`, followed up to eight steps), its model, texture and category, as the client copies the parent's definition into the child; its kind stays its own (#488).
The hero holds the items of its template (docs/02 §9) that go in a hand, as an NPC's go, their models on its bones alike (#488): the Seraphim her weapon 7901, the model of its parent 1724, in her right hand, as the original's does from the start of a new game.
The hero wears its template's items that it does not hold and that go on no bone of its own, the classes' cosmetic items, since #1131 (`npcs::worn_gear`): each item's model goes under the hero, and its skinned meshes take the hero's bones of their joints' names as their joints (`npcs::bind_worn`), with its type's texture, so that the Seraphim's hair, the Gladiator's kilt and belt, the Battle Mage's hood, the Vampiress's hair and the Dwarf's goggles show and move with them.
Since #1307 the hero wears the items put on in the equipment window (`equipment::dress`, `hero::Hero::dress`): those of the slots 0 to 7 and 14 to 16 on its skeleton as its template's are, the amulets of 6 and 7 among them since #1334, the wings of the slot 17 on its back; each takes off its template's item worn in its slot, the first slot that takes that item's category, so that a helmet takes off the Seraphim's hair and a belt the Gladiator's, and the default comes back as the slot empties, as `0x556A30` makes it anew (**seen** 2026-10-28: the Seraphim's black helmet 3005, armour 3003 and wings 3111 worn in both games alike, her hair under the helmet in neither); the rings (the slots 8 to 11) are not drawn, the original's showing nothing of them either (**seen** 2026-10-28, #1334: the Seraphim's brooch 4776 on her chest in both games, and the rings 4876 in her slots 8 and 9, on `Bip01 L Finger31` and `Bip01 R Finger31` by `0x401AE0`, nothing on her hands at the closest zoom); the wings' glow of the original is drawn since #1309 (`model_effects`; docs/re/drawing.md, "The models' effects").
The choice of the hero's figures stand, wear and move as the original's since #1130: `opensacred-convert tables` writes the table of `0x9E3248` into `tables/figures.ron`, and `choice` stands each figure at its place and turn under the original's camera, in its items by their slots and its class's default (`npcs::figure_gear`; the Seraphim's wings on her back), playing the motion of its slot, and lights it while the cursor is in its window.
An item is attached four frames after its holder's scene is ready (`npcs::SETTLES`): Bevy's spawner may spawn a scene's instance anew within its first two frames, despawning the holder's bones with the items on them, and an item's scene whose spawn is still queued then panics on its despawned root; a new game started at once after the last one was ready did so in about a third of the runs once the hero held a weapon, and in none of 16 with the wait (#488).

## Open

- Whether an NPC's right hand ever empties while its left holds a staff or a polearm without `Bone_weapon_02`, and the left is attached again, so that the store changes a type's kind in play: no path is known, none read.
- The hero's weapon set of one of the four types of the kind 1 in its half 0, its hands and its bar's halves swapped at the set's change: read in the code, not seen.
- A Fetzer's ogres' weapon on its `Bip01 R Hand` rather than its own `Bone_weapon_01` ("The right hand's bone"): read in the code and the data, not seen.
