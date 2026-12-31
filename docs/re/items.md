# The items' values

How `Sacred.exe` 2.28 makes an item's values, and so the damage of a creature that holds a weapon.
Status: **confirmed** by code unless marked otherwise.
The difficulty is the int `0x182EE44`, 0 bronze to 4 niobium; "truncated" is the runtime's `_ftol`, toward zero.
`R(a, b)` is the game's roll of a whole number between `a` and `b` (`0x443B20` and the same code inline): a negative least becomes 0, a negative most 1, the two swapped when reversed.
Bounds equal after those fixes take no roll: `0x443B20` tests them before the swap (`0x443B39`) and returns the bound without calling `rand()`, which it calls only past that test (`0x443B4A`); the item maker's inline copies for `A` and `D` test them alike (`0x5D53C5`, `0x5D5434`).
Else it is `low + rand() % (high − low + 1)`, the division signed (**confirmed** by code and by the oracle's vectors).
`rand()` is the C library's, linked into `Sacred.exe` at `0x849B40`: the LCG of docs/01 §7 on the state at `+0x14` of the thread's data of the runtime (`0x84EC63`), 0 to 32,767 (**confirmed** by code).
`srand` (`0x849B33`) sets that state, and the game seeds it with `time()` (`0x84B68D`) as it starts (`initApp`, `0x815FC7`) and as the engine is made (`cEngine`'s constructor, `0x60ACA9`), so that every run rolls otherwise (**confirmed** by code).
  It seeds it with the time again in a quest's reward (`0x4AC984`), the scripts' drop of a creature's type (`0x4B073D`), `CreateObj` (`0x486401`), at the end of `FillChest` (`0x4A1440`) and at `0x60AB66`, `0x756A69` and `0x812D64`.
  It seeds it with a value of its own only where a roll is to repeat: `FillChest` by the hero and the container (`0x4A0705`, docs/re/containers.md), a creature's line of chatter by the creature's id `+0x0C` (`0x549A84`), and `0x425EC0`'s fallback weapon sound profile (`0x425F64`, `0x426128`: `srand(type)`, then re-seeded from `0xAAB5E8`; docs/re/sound.md, "The weapons").
The damage kinds 0–3 are physical, fire, magic and poison, as in docs/re/fight.md.
Implemented in `opensacred-convert` (`boss_drops`, `item_names`, `tables`), `opensacred-data` (`heroes`, `tables`), `opensacred-formats` (`amh`, `bin_tables`), `opensacred-game` (`ai`, `bar`, `command`, `daynight`, `drops`, `fight`, `glitter`, `held`, `hero`, `labels`, `lens_creatures`, `motions`, `npcs`, `npcs/arms`, `npcs/dying`, `npcs/entities`, `npcs/objects`, `npcs/records`, `pickup`, `scripts`, `seed`, `signposts`), `opensacred-oracle` (`rolls`) and `opensacred-rules` (`arts`, `drops`, `drops/names`, `drops/quality`, `drops/sockets`, `drops/tables`, `equipment`, `fight`, `fight/items`, `fight/magic`, `fight/skills`, `fight/templates`, `fight/tests/items_high`, `fight/tests/scaling`, `fight/tests/templates`, `inventory/pack`, `particles/glitter`, `quests`, `spells/dwarf`, `trade/worth`) (generated from the code's citations of this note).

## The template (`wpmod.bin`)

A template is the file's 53 words and its `k` entries of six words (docs/02 §6.3, `wpmod.bin`).
The lookup `0x42CA70` first replaces a type in `2001..=2998` or `6501..=7998` with its parent (`Weapon.pak +0x24`, through the items table's `+0x18`, failing if that parent lies in `2000–2999` or `6500–7999`) and then takes the first template, in the file's order, whose words 0–4 (word 5 of them counting) hold it (**confirmed** by code).
The item maker `0x5D5080` instead follows the type's parent (`Weapon.pak +0x24`) while the type lies within 2000–2999 or 6500–7999, at most six times.
The words:

- 6, the scale `S` of the damage and the resistances, per cent of the level's factor `f`; 7, the spread `w` in per cent that splits a damage into a least and a most;
- 8–10, 11–13, 14–16, 17–19: each damage kind's chance in per cent, least and most; 20–31 the four resistances' likewise;
- 32–34 and 35–37: the chance, least and most of `A` and of `D`;
- 38, a byte for the item's flags (bits 8–15 of `+0x04`), 29 meaning "make nothing"; 39, the item's least level;
- 41–49, three triples of a chance, a level's divisor and a word not read, and 50–52 their ids: an id 10–17 gives the item a hero class's bit, an id above 100 writes `id − 100` and the level over the divisor to `+0x1A` and `+0x1B` (the skill that wearing the item needs and its level, "The item maker" below);
- 40 is not read by the maker; the drops' choice of a type (`0x5C7FA0`, "Drops" below) takes a type only when its template's word 40 is at most the drop's quality.

The entries are the magic bonuses (below).

## The item maker `0x5D5080`

It takes the level, a key of the quality, the type and the item's 130-byte record (the item's `+0x118`, docs/re/fight.md).

1. The level is held at or below `216/MinLevelFactor`, 270.
2. Without a template, for the items table's byte `+0x2E` of `0x10` or `0x1C` (the books and scrolls, and the combat arts' runes, docs/02 §6.1), or a word 38 of 29, it leaves the record as it is.
3. Else it clears the record and writes the type and the flags, keeping the record's class bits (`+0x04` bits 0–5, 22 and 23) but for a weapon, a shield or a ring (the categories 5, 13 and 8, `0x427A40`, `0x427CD0`, `0x4284C0`).
4. The level's factor `f = SpawnWeaponMin + (SpawnWeaponMax − SpawnWeaponMin)·level/100`, 25 + 2.5 a level.
5. A level below word 39 times `MinLevelFactor` is raised to word 39 over it, for the record's level `+0x19` and the bonuses; `f` keeps the level given.
6. The damage and the resistances by `f` (below).
7. `A` (`+0x2C`) with its chance `⌊R(least, most)·f/100⌋`, else 0; `D` (`+0x2E`) likewise: they grow with `f`, not with `S`.
8. The triples, one magic bonus, the class bits, the level, a quality pass, and the price.

The triples, flags and last argument (**confirmed** by code):

- The triples: each of the three whose chance (word `41 + 3i`) is below 101 and whose id (word `50 + i`) is not 0 holds by a roll `rand() % 100` below its chance, drawn only then; its value is the level over its divisor (word `42 + 3i`, 5 where 0), truncated, and the word `43 + 3i` is not read.
  An id of 10 to 17 sets a class's bit of `+0x04`: 10 the Gladiator's `2`, 11 the Seraphim's `1`, 12 the Wood Elf's `0x10`, 13 the Dark Elf's `8`, 14 the Mage's `4`, 15 the Vampiress's `0x20`, 16 the Dwarf's `0x400000`, 17 the Daemon's `0x800000`.
  An id above 100 writes `id − 100` to `+0x1A` and the value to `+0x1B`, the skill that wearing the item needs and its level (the record's `+0x9A` and `+0x9B` in `Weapon.pak`).
  Of the 572 templates on file, 118 restrict their items to a class by a triple of the chance 100, and 22 ask a skill (the ids 102 to 125, the divisors 3 to 10).
- The flags take the template's word 38 at bits 8 to 15, the record's class bits for an item other than a weapon, a shield or a ring, and the triples' bits.
  When none are set, `0x440560` names the classes by the root type's name from `0x43CED0` (`0x8EC328`, falling back to `items.pak +0x37` only if absent and containing `.GRN` or `.grn`, else `Bad_Item`; docs/02 §6.9, **confirmed**).
  An `_ARMOR` (other than `HORSE` or `_N0`) takes the first of 30 fragments in order: `_DELF_`, `_delve_`, `_DELVE_`, `_DARKELVE_`, `_DARKELF_` and `_ELVE_MAGE_` (Dark Elf), `_SORCESS_`, `_ELVE_`, `_elve_`, `_ELFE_` and `_WELF_` (Wood Elf), `_MAGE_`, `_mage_` and `_MAGICIAN_` (Mage), `_VMPD_`, `_VLADY_`, `_VLady_`, `_vlad_` and `_VLADYD_` (Vampiress).
  The remaining `_ARMOR` fragments are `_SERA_`, `_Sera_`, `_AMAZONE_` and `_AMAZON_` (Seraphim), `_GLAD_`, `_Glad_`, `_WARRIOR_` and `_JASON_` (Gladiator), `_DAEMONIA` and `_DAEM` (Daemon), and `_DWARF` (Dwarf).
  An `_OBJECT_AM` or `_OBJECT_BROSCHE` takes the first of `_DARKELVE`, `_GLAD`, `_ELVE`, `_MAGI`, `_MaGI`, `_VLADY`, `_SERA`, `_DAEMONIA`, `_DAEM` and `_DWARF`, and any other name gives none.
  `0x440560` names none for the types 140 to 146, 1300 to 1319, 3105 to 3143, 3149 to 3159, 3165 to 3188 and 3545 to 3549, nor for a root of 4067 to 4072 (except with bit `0x40` of the flags, which a made item never has); if still none, every class is set.
  The flags then take `0x10000000` and the difficulty's `0x11` to `0x15` at their top byte.
- A non-zero ninth argument sums the four most damages (`+0x24` to `+0x2A`), zeroes all four, and writes the sum into one kind's most damage (2 fire, 3 magic, 4 poison, else physical), leaving the four least damages (`+0x1C` to `+0x22`) and the resistances (`+0x32` to `+0x38`) untouched (`0x5D5345`–`0x5D538E`, **confirmed**).
  Only two call sites pass a non-zero value, both making a minimummy's thrown dagger 1712 in slot 13: `0x4D9444` (`R(1, 4)` in `0x4D4E50`, docs/re/ai.md) and `0x4FEEC8` (`rand() % 4 + 1` in the volley runner `0x4FE870`).

## The damage (`0x5D0280`, `0x5CFCC0`)

Without a chance for any kind the item has no damage.
The budget is `p = max(S·f/100 + 0.5, 1)`, in single precision.
The difficulty's term `d` is 0 on bronze, then 0.34, 0.67, 1.0 and 1.34.
Before calling `0x5CFCC0`, `0x5D0280` raises each kind's `most` to `least + 1` wherever `most <= least`, so equal bounds still draw `R(least, least + 1)` rather than taking no roll (**confirmed**).
In order, each kind by its own chance:

- fire `a1 = ⌊max(R·p/100, 1)⌋`;
- magic `a2 = ⌊max((1 + d)·R·p/100, 1)⌋`;
- poison likewise, unless both fire and magic were taken;
- each element adds `⌊a·d⌋` to a sum `s`;
- physical last: `⌊p⌋` when no element was taken, else `⌊max(R·p/100 − s, 0)⌋`.

The four are then normalised to the budget: each `n = ⌊a·p/T⌋` of their total `T`, and the remainder `⌊p − Σn + 0.5⌋` goes to the first kind that has any, so the sum is always `⌊p + 0.5⌋`.
The rolls give only the shares, and the difficulty moves the share toward magic and poison.
Each kind is split by `q = w/100`: the least `⌊max(n − n·q, 1)⌋`, the most `⌊(1 + q)·n⌋`.
A weapon of physical damage alone has `m = ⌊p + 0.5⌋`, the least `⌊max(m(1 − w/100), 1)⌋` and the most `⌊m(1 + w/100)⌋`.
The constant 0.01 is a single-precision float a little below it, so at an exact edge the result depends on the precision of the x87 unit (`n` 10 with `w` 10 gives a most of 10 at 53 bits, 11 at 24; **hypothesis**: the scripts run at 53 bits).

The resistances (`0x5D0600`, `0x5D0030`) take the same budget, `most <= least` clamp (`most = least + 1`), chances and normalisation, without the difficulty's term and without a least and a most (**confirmed**).

## The magic bonus (`0x5D4CE0`)

Status: **confirmed** by code unless marked.

- **Its entries.** A template's entry is six words: the chance (word 0's low half) and the condition word (its high half), the effect (word 1, its high half the attribute that scales the value at the fight), the least and the most (word 2's halves, signed), a list (word 3) and two divisors (words 4 and 5, taken as 20 and 10 where 0).
  The 572 templates on file hold 1,010 entries; 140 draw their effect from a list.
- **Its call.** The maker calls it once for an item it makes anew, after `A`, `D` and the triples, for the first bonus slot whose condition and effect are both 0 (the slot 0 of a new record; else the slot 7), with the item's level and the game's difficulty.
- **The entry.** The entries are tried in order, each with its own roll `R(0, 99)`; the first whose chance is above its roll gives the bonus, and none gives none.
  The slot takes the condition word and the effect; an entry of a list takes one of the list's elements instead, at `rand() % count` (no roll for a list of one), and for an item usable by every class at that moment (the kept record's class bits and the triples', the bits `0xC0003F` all set) the condition's bits 8 to 15 take the hero type whose spell or art it is (`0x52DBA0`: the Seraphim's 1 to the Daemon's 9, the Vampiress's 6 and 7 by her forms; 0 for a skill), which the fight's test of the condition reads ("The bonus slots in the values").
- **The lists** (`0x5E2310`, `0x5E3800`): 34 static lists built once, in the order of their code, which the draw reads: 1 to 13 the skills as the effects `599 + skill` (1 every skill 1 to 28, 2 to 5 and 6 to 13 groups and the classes' own), 14 to 34 the spells and the combat arts as they are, by their heroes (17 the Seraphim's with 1019, 19 the Wood Elf's, 25 the Mage's and 26 to 30 its groups, 14 the lists 19, 17 and 25 joined, 21 and 22 the Dark Elf's, 23 and 24 the Vampiress's, 31 and 32 the Dwarf's, 33 and 34 the Daemon's, 15, 16, 18 and 20 groups of the arts 1000 to 1069); any other list is empty, and an entry of an empty list keeps the effect 0.
- **The value.** `R(least, most)` (equal ends taken as they are, else a negative least 0 and a negative most 1, `rand() % (high − low + 1) + low` where they still differ) times the difficulty's factor 1.0, 1.34, 1.67, 2.0 or 2.34 is stored as a float.
  The record of the slot's effect is fetched next (`0x5E22B0` at `0x5D4EFA`: the balance image's six floats from `+0x9DC`, the effects 800 to 869 each their own, below 200, above 999, 600 to 799 and the rest one each, docs/02 §6.3).
  An entry of a least or a most of 0 and both divisors 0 overwrites the slot's effect with 820 (high half 0) and the float `v` with 1.0 (`0x5D4F02`–`0x5D4F28`, none on file), without returning early or re-fetching the effect's record (**confirmed**).
  Using the fetched record, an effect with a high half is held at most at the record's first float times the factor (`0x5D4F30`); one without, where the record's third float is below `2⁻²³` (`0x890C9C`), at most at its fourth float times the factor, and else becomes `(level + 9)·factor·v·0.01` (the float 0.01); at least 1, truncated.
  Then, by the entry's own effect (`0x5D4D38`, 0 for a list's): a skill's (600 to 798) takes `⌊(level + 9)/d₂⌋` and one up to 200 (a spell's, or a list's) `⌊(level + 9)/d₁⌋`, at least 1, in place of it (`0x5D4FE6`–`0x5D5058`); so a list's skill or art comes at a twentieth of the level and nine more.

At the fight (`0x568C40`) the effect's byte 2 scales the value by one of the six attributes over 100; the effects `0x321`…`0x324` add it to a kind's least and most, `0x325`…`0x328` to its multiplier, in the attack record for a bonus word with a condition, and in the recomputation `0x5796A0` for one without ("The bonus slots in the values" below).
The quality pass `0x5D2E40` keeps the slot 0 and clears the others (all of them for a ring or an amulet) when its map gives 0 (the fills' key 0), and rolls the sockets (below); it leaves the damage, `A` and `D` alone.

## The quality pass (`0x5D2E40`)

Status: **confirmed** by code unless marked; the effects' records are the balance image's six floats `r₀`…`r₅` per effect (docs/02 §6.3).

- **Its value.** The maker passes the map value `q` of its key: the third table of the tail of `Balance.bin` (`0xAD57C8`), the keys 0–7 kept and 8 to 15 giving 9, 11, 13, 15, 18, 21, 25 and 25.
  A book is left alone.
- **The fresh record's quality** (`0x42BF40`, called just before the pass, **confirmed**): each bonus slot of an effect is counted, with slot 0 counted only for a ring, an amulet or an effect in 840 to 870 (`0x42BFBF`–`0x42BFD1`).
  Its factor `φ` is `RareDurch` for a hero type's condition, times `RareHeroReiter` for class 1 or `RareGegen` (0.6) for another opponent's, times `r₅` for a ring or an amulet, times the difficulty's factor from `+0x04` bits 24–27 (1.0 on a fresh record).
  Its value is held at its record's cap (`r₀`, `r₃` or `(ℓ + 9)·r₂` by the record's branch) and weighed as `max(v·φ/step + 0.5, 1.0)` for `step` of `r₁`, `r₄` or `(ℓ + 9)·r₄` where `step > 0.01`, accumulated as a float without per-slot truncation (`0x42C125`–`0x42C142`, `0x42C24F`–`0x42C270`).
  The quality is one less than the index of the first map value that their sum reaches, at least 0, else 14.
  No shipped template rolls an effect in 840 to 870 (0 of 1,010 entries in `wpmod.bin`), so on the shipped files slot 0 counts only for a ring or an amulet and any other fresh item starts at `v₀ = map[quality] = 0`.
- **The sockets** (below): each adds `RareSlotBronze`, `RareSlotSilber` or `RareSlotGold` (0.1 each) by its kind to the factor `m`, from 1; `Q = m·v₀`.
- **`q` of 0** clears the bonus slots but the first (all of them for a ring or an amulet).
- **The share.** `Q` below `q`: the difference `s = ⌊q − Q⌋` is shared out; an empty first slot becomes the effect 820 of the value 1.
  For an item but a ring, an amulet or the horse's gear (the bridles, the bits 3197–3204 and 3245–3259), by rounds while what is left is above 0: each slot of the list draws `rand() % 100` and takes a step where it is below 50 or the list holds four, each step costing `m`; where none took one, a new slot (the next from 1) of one step joins the list; so the slots 1 to 4 at most.
  A ring, an amulet or the horse's gear: one slot of `s` steps, no roll.
- **The kinds** (`0x5D2D70`: 0 the damages 801–804 and the unnamed, 1 the multipliers 805–808, 2 `A` and `D` 809–810, 3 the speeds 811–812, 4 813–814, 5 the attributes 815–820, 6 the spells and arts, up to 200 and 1000–1200, the empty slot among them, 7 the skills 600–798, 8 the special effects 840–869): the horse's gear's `rand() % 4` other than the first slot's kind; a ring's or an amulet's the kind 8 by `rand() % 100` below 50; else each slot's in turn, the first of an item that is no ring or amulet the kind 8 by `rand() % 1000` below `20·q` (`q·1000/(2·map[14])`), the others `rand() % 8` until neither the first slot's kind nor one drawn; sorted ascending.
- **The slots' effects** (`0x5D1750`, the condition cleared first, the value left, **confirmed**):
  - Kinds 0 and 1 (damages and multipliers): one of each kind of damage or resistance the item has, drawn and erased by `rand() % n` and the element then at that index read (its successor, a quirk), every candidate tried and the last that buys its unit kept, the condition `0x8000` where the item resists.
    For kind 0, the attribute is `rand() % 6 + 1`, with 5 redrawn as `rand() % 5 + 1` (5 mapped to 6) whenever `(flags & 0x2A) != 0` (Gladiator, Dark Elf or Vampiress, with no Dwarf bit and no all-class exclusion, so all-class items `0xC0003F` also redraw 5; `0x5D19B1`–`0x5D19DA`).
  - Kinds 2 and 3: `809 + rand() % 2` (`A` or `D`), `811 + rand() % 2` (speeds).
  - Kind 4 (`0x5D1D7A`–`0x5D1E8B`): 814 when `((flags & 0x40002A) != 0 && (flags & 0xC0003F) != 0xC0003F) || family == 6` (restricted Gladiator, Dark Elf, Vampiress or Dwarf item, or family 6); else 813 when `(flags & 0x04) != 0 && (flags & 0xC0003F) != 0xC0003F` (restricted Mage item); else `813 + (rand() & 1)`.
  - Kind 5 (`0x5D1E90`–`0x5D1F08`): `815 + rand() % 6`, replaced by `815 + rand() % 4` when `rand() % 5 < 4` else 820 whenever `(effect == 819 && (flags & 0x40002A) != 0 && (flags & 0xC0003F) != 0xC0003F) || family == 6` (with `family == 6` outside `effect == 819`, a precedence quirk that rerolls every kind-5 attribute on family 6).
  - Kind 6: a spell or art of the magic bonus's lists by the item's class (an item of every class 14 or 15, a ranged one asking skill 7 taking 17 to 20; the Gladiator's 16, the Wood Elf's 19 or 20, the Dark Elf's 22 or 21, the Mage's 25, the Vampiress's 23 or 24, the Seraphim's 17 or 18; none for the Dwarf's or the Daemon's), its hero type in the condition for an item of every class.
  - Kind 7: a skill of a class's list drawn among the item's classes, a weapon's held to its family's effects, a shield's without 605.
  - Kind 8 (`0x5D2AD5`–`0x5D2BC5`): a special effect from its family's ranges (`lo > 839`, `hi == -1 || hi < 870`, `lo <= hi`, passing over single effects where `hi == -1`, a quirk), skipping 858 and 860–863, taking the first that buys its unit.
    It filters against the low byte of `+0x04` with no all-class exclusion and no Dwarf bit: 844 iff `(flags & 0x2A) == 0`, 845 iff `(flags & 0x04) == 0`, 850 iff `(flags & 0x20) != 0`, and 851 iff `(flags & 0x20) == 0`.
- A unit is bought (`0x5D1660`) where the steps reach `g/r₁` for an attribute's scaled effect, `g/r₄`, or `1/((ℓ + 9)·r₄·g)` by the level, `g` the record's `r₅` for a ring or an amulet, else 1; always where that float is 0.01 or less.
- **The values and their worth** (`0x5D1370`, **confirmed**): the slot's value is grown by `max(min(cap/φ, step·n/φ) + 0.5, 1.0)` truncated, choosing its branch by the record's floats rather than the effect's attribute byte (`0x5D1441`–`0x5D162C`, a quirk).
  The branch is `r₀` and `r₁` wherever `r₁ > 0.01` (`0x890C08`, which catches unscaled 809, 810 and 815–820 as well as 801–804); else 0 is returned wherever `r₄ <= 0.01` (844, 845, 849); else `r₃` and `r₄` where `r₂ < 10⁻⁵` (`0x890C04`); else the level's `(ℓ + 9)·r₂` and `(ℓ + 9)·r₄` (clamping `v` to `⌊(ℓ + 9)·r₂/φ⌋` first).
  `φ` here includes the difficulty's factor 1/1.33, 1/1.66, 1/2 or 1/2.33, the worth in steps is `⌊v·φ/step + 0.5⌋`, and a final value of 0 becomes 1.
  Each slot that takes, its value first set to 0, adds its worth times `m` and a half to `Q`, the slots taken in order while `Q` stays below `q`, a slot that fails moving the later ones down a slot.
- **The rest** `⌊q − Q⌋`, above 0: it raises the slot of the kind 1 (its whole worth added again, a quirk); else, the first slot of the kind 1, the slot 0's worth of the rest over `m` where the second slot is of the kind 0, else a bonus of the kind 0 slipped in at the second slot (the slots 2 to 5 moved down, the old sixth lost) and the slot 0's worth added; the first slot of another kind, a bonus of the kind 1 slipped in so and its worth added.
- **The quality** `⌊min(Q, 14)⌋` in the bits 16–19, which the namer's bands and the worth's factor `1 + q/8` (`1 + q/2` for a ring or an amulet) read.

## The sockets

The quality pass (`0x5D2E40`, which the maker calls at `0x5D567E` after the magic bonus and before the name, unless its caller's sixth argument keeps the record, which skips the record's clearing, the magic bonus and the name too) rolls them first (**confirmed** by code):

1. A book (category 16, `0x428490`) leaves the pass at once, with no roll.
2. `rand() % 1000` is taken against `SlotFeasibility` (250), raised by `SlotProbBonusMerchant` (0) while a merchant's page is made (docs/re/trade.md); a ring or an amulet (categories 8 and 20, `0x428540`) takes the roll and no socket.
3. Where it falls below, the family's list gives the most sockets `n`: the third word of its first record.
   The list is the item maker's lookup by the low byte of the template's word 38 (`0x440470`): the items database's own map (`+0x5632DC`) first, which the text compiler (`0x42CD50`) fills from `scripts\waffenmod.txt` and which stays empty as the file is not shipped, then the global map `0xAD57B0`, the first table of the tail of `Balance.bin` (docs/02 §6.3); a family in neither has an empty list and no socket.
4. With `n` above 0 the item has one socket, and one more for each of at most `n − 1` rolls of `rand() % 1000` below `SlotFeasibility2` (333), the first that fails ending them.
5. Each socket's kind, at `+0x0C` onward, is `t + ⌊(rand() % 251)/100⌋` held to 1 to 3, `t` 0 on bronze, 1 on silver and 2 from gold on (the difficulty `0x182EE44`); each raises the pass's factor of the quality by `RareSlotBronze`, `RareSlotSilber` or `RareSlotGold` (0.1 each).

The most sockets by the family, 0 to 32: 3, 2, 3, 3, 4, 3, 4, 3, 3, 4, 3, 3, 3, 4, 0, 0, 3, 2, 2, 2, 2, 4, 3, 4, 4, 0, 1, 1, 4, 0, 2, 3, 3.
**Seen**: docs/re/evidence/items.md, "Socket rolls in 360 boss drops".

## The bonus slots in the values (`0x5796A0`)

The stats' recomputation (docs/re/fight.md, "An NPC's attack, defence and damage") walks the equipment slots −1 to 18 (−1 the ridden mount's slot 0, `0x552660`; 0 to 18 through `0x556F50`; docs/re/sets.md §1), each item's own record and those of its sockets.
It passes over an item whose `items.pak` record has bit 25 of its first word, bit 1 of its byte `+0x03` (`0x426550`): the seven of `items.pak` with it are cosmetic models, the heroes' hair, the Dwarf's goggles, the Mage's cowl and the Gladiator's belt among them, so the belt's `D` 5, its resistances and its attributes count for nothing (in a new game the Gladiator's `D` is 22.6 and his attributes are his type's).
Each item's loop takes its own record (the index −1) and then each of its sockets' of a kind other than 0 (`0x5BE9E0`), in order (`0x579DFF` to `0x57AD37`); a socket's record skips the damage, the resistances, `A` and `D` (`0x57A19C`, which its filling added to the item's record already, docs/re/blacksmith.md) and counts its bonus slots as below (**confirmed** by code).
The attack record (`0x568D70`) takes the bonus slots of the conditions on an opponent's class over the same records ("The slots against a class of opponents (`0x568D70`)" below).
As it meets a slot against the class 5, the undead, that its holder's type may use, it marks an opponent of that side (its `+0x2B7` bit `0x80`, at `0x569095`), whatever the slot's effect, and the mark halves the chance that the undead rises again (**confirmed** and **seen**; docs/re/fight.md, "The undead that rise again").
A third reader, `0x56ACD0`, gives the damages of one item alone, that which the Gladiator's 1013 hurls: its own record's ends and its own slots of 801 to 808, by the stats' stored attributes (docs/re/arts.md, "The art lines by id", the damages of a hurled item).
After an item's damage, resistances, `A` and `D`, each bonus slot counts whose condition's low byte is 0 or 13 (not an opponent's class) and whose condition passes `0x568B30` (bits 8 to 11 of 0 or 7, else the holder's type with 6 for types 6 and 7).
The switch in `0x568B30` has cases for 1 to 6 alone, so 8 to 15 admit every holder, including the Dwarf's 8 and the Daemon's 9 that the magic bonus writes (**confirmed** by code).
Its value is multiplied, by the effect's byte 2, by one of the attributes over 100 (`0x568C40`: 1 `a0`, 2 `a2`, 3 `a1`, 4 `a3`, 5 `a4`, 6 `a5`; the product whole, then times 0.01; the attributes before the items' bonuses), else taken as it is:

- 801 to 804: added to the kind's least and most damage, or with the condition's bit 15 to its resistance (the condition's bits 13 and 14 cleared for them);
- 805 to 808: a hundredth of it to the kind's damage multiplier (the stats' `+0x96`…), or with the condition's bit 13, 14 or 15 to the multipliers at `+0xB6`, `+0xA6` or `+0xD6` (docs/re/fight.md, "An NPC's attack, defence and damage");
- 809 and 810: a hundredth to the multipliers of `A` and `D` (`+0xE6`, `+0xEA`); 813 and 814 to those at `+0xEE` and `+0xF2`;
- 811 and 812: to the stats' `+0x3C`, the attack speed (`0x57A8A8`), and `+0x40`, the pace (`0x57A8C6`), which scales the walk and the run and their clips (docs/re/movement.md, "The speed"), each added and truncated per bonus slot (**confirmed**);
- 815 to 820: to the attributes `a0`, `a2`, `a1`, `a3`, `a4` and `a5`, after every item, held at 0 and above, before the attributes' parts of `A`, `D` and the resistances;
- the others are not traced here: the default case hands the effects below 200 and from 1000 to the effect list, and 600 to 798 to a skill slot, and 840 and more have cases of their own.

**Seen**: docs/re/evidence/items.md, "Starting weapons' bonus slots in new games".

## The slots against a class of opponents (`0x568D70`)

Status: **confirmed** by code (`0x568D70` up to its jump table at `0x56A6D4`) unless marked; **seen**: docs/re/evidence/items.md, "Opponent-class bonuses and the purple potion in combat".

- **The record.** `0x568D70(slot, record, opponent)`, on a creature's stats, fills a record of 22 floats: each kind's rolled damage (`+0x00` to `+0x0C`, the physical, the fire, the magic, the poison), each kind's resistance (`+0x10` to `+0x1C`), copies of the three arrays of damage multipliers (`+0x20` the stats' `+0x96`, `+0x30` their `+0xA6`, `+0x40` their `+0xB6`), `A` (`+0x50`) and `D` (`+0x54`).
  It starts from the values of the stats as the recomputation left them, before their multipliers: the ends `+0x76` and `+0x86`, the resistances `+0x66` and their factors `+0xD6`, the three arrays, `A` `+0x5A` and `D` `+0x5E` and their multipliers `+0xE6` and `+0xEA`.
  The strike's resolution makes two, each with the slot −1, every equipment slot (docs/re/fight.md, "A strike's resolution"): the struck one's against its attacker (`0x56B6CC`), of which it reads the four resistances and `D`, and the attacker's against the struck one (`0x56B965`), of a blow of no fixed damages alone, of which it reads the four damages and `A`.
  Nothing reads the three copies, the attacker's resistances and `D` or the struck one's damages and `A` (a scan of the resolution's stack offsets, `0x56B130`–`0x570ED0`).
  Its one other caller, `0x4CC900` (`0x4CD4FB`, `0x4CD51A`), which nothing calls, writes text (`%3.3d`, `ARIAL`; **hypothesis**: a developer's view of the hit values).
- **Which slots.** With no opponent it reads no slot; with one, over the equipment slots 0 to 18 (`0x556F50`, which answers no item for the cosmetic models, "The bonus effects that the code reads" below), each item's own record (`0x5BEB30(−1)`) and then each socket's of a kind other than 0 (`0x5BE9E0`) whose record is there and whose first word is not 0, the records that the recomputation reads, and each of their eight slots.
  A slot whose condition's low byte `c` is 0 or 13 is passed by (the recomputation's); any other counts where one of these holds of the opponent, else not:
  - `c` is its side (`+0x1F0`, a whole word against the byte), docs/re/fight.md, "Sides": a creature's side is its type's `Creature.pak` class unless its making put it on the side 2, 3, 7 or 14, the hero's 1;
  - `c` is `0x80` and it holds a ranged weapon in a hand (`0x54A2A0`: the kinds 7, 12, 13 and 14) or its mark's low 12 bits (`+0x25F`) are 8, the magicians;
  - `c` is `0x81` and a creature sits at its `+0x1EC`: it rides, or it is a horse ridden;
  - any other byte from `0x80` up counts against none.
  And the slot's condition must pass `0x568B30` for the holder's type (its creature's `+0x10`), as in the recomputation (above).
  A slot of `c` 5 that counts marks the opponent (`+0x2B7` bit `0x80`, `0x569095`) before its effect is weighed, whatever the effect (docs/re/fight.md, "The undead that rise again").
- **The value.** `0x568C40` on the holder's own stats (`0x5690A4`): by the effect's byte 2, 1 to 6, the value times the stats' word `a0`, `a2`, `a1`, `a3`, `a4` or `a5` (`+0x10`, `+0x14`, `+0x12`, `+0x16`, `+0x18`, `+0x1A`), the product whole, times 0.01; else the value itself.
  The words are the attributes as the latest recomputation stored them, with the points spent and the items' 815 to 820, where the recomputation's own slots take the attributes before the items' (as the hurled item's twin, docs/re/arts.md, "The art lines by id").
- **The effects** (the effect's low 16 bits, a switch over 801 to 810, `0x56A6D4`; every other effect is passed by):
  - 801 to 804: without the condition's bit 15, the value is added to the kind's least and to its most; with it, to the kind's resistance;
  - 805 to 808: the value times the float 0.01 (`0x890CB0`) is added, and stored as a float, to the kind's entry of the first array of the condition's bits 15, 14 and 13 that it holds: 15 the resistance's factor (`+0xD6`), 14 the second damage multipliers (`+0xA6`), 13 the spells' (`+0xB6`), none the first damage multipliers (`+0x96`);
  - 809 and 810: the value times that 0.01 to `A`'s multiplier and to `D`'s.
  Each slot adds to what the slots before it left, in the order of the equipment's slots, of an item's records and of a record's slots.
- **`Creature.pak`'s bonuses.** Then, of the holder's type's record (`0x43AD80` of the stats' `+0x08`; an error logged and nothing more without one or without an opponent), each of its six bonuses whose word is not 0 and whose class (`+0x3C + i`) is the opponent's type's `Creature.pak` class (`0x43ADC0`: its record's `+0x04`; 1 for the types 2, 8 and 9 of no record, else 0): the kind 0 adds the value over 100 to the damage multiplier (the targets 1 to 4, `+0x96`) or to the resistance's factor (5 to 8), and with the targets 9 to 16 takes it off them; the kinds 8 to 14 add the value times an attribute or the level over 10,000 to them without a ranged weapon in the holder's hand, the kinds 16 to 22 to the damage multipliers alone with one, and the kind 15 the value over 100 to all four damage multipliers with one.
  The kinds 1 to 7 add theirs to the record's damages (the targets 1 to 4, unarmed) and resistances (5 to 8), which the roll and the record's last copies overwrite after: they do nothing.
  Every bonus on file is of the class 0 and of the kinds 1, 2 and 5 (in `Creature.pak`, 474 records), so this part changes nothing in play: it meets them only against an opponent of the class 0, where they come to nothing.
- **The purple potion.** Then, where the holder's creature has `+0xB0` bit `0x80000` (the effect 33 of the whole value 4, the purple potion's, docs/re/inventory.md §7) and the opponent's type is of the class 5 (`0x426A80`, the undead), the value (`+0x14`) of each effect 33 of the whole value 4 in the holder's list is added to the four damage multipliers (`+0x96`) and to the four resistances' factors (`0x569A29`–`0x569B1B`).
  And where the opponent has the bit and the holder's type is of the class 5, the holder's eight are divided by the value of each such effect in the opponent's list (`0x569B1B`–`0x569D72`, `FDIV`).
  With the potion's value 0.8 its bearer's strikes at an undead take 0.8 more of each damage multiplier and its resistances to an undead's strikes 0.8 more of their factors, while an undead's strikes at the bearer take its damage multipliers over 0.8, a quarter more, and its resistances to the bearer's strikes a quarter more (**seen**: docs/re/evidence/items.md, "Opponent-class bonuses and the purple potion in combat"; **hypothesis**: the division is a defect, a lowering meant).
- **The end.** Each entry of the arrays, each end and resistance, `A`, `D` and their multipliers held at 0 and above; each kind's least and most times the sum of its two damage multipliers (the copies of `+0x96` and `+0xA6`) where that sum is not 1; each resistance times its factor where that is not 1.0; `A` and `D` times their multipliers, truncated, where those are not 1 (docs/re/fight.md, "An NPC's attack, defence and damage"); then the roll of each kind's damage between its ends.
- **So**, for a blow of no fixed damages (a weapon's strike, a shot, an art's strike, and a hurl, whose damages its twin `0x56ACD0` puts in the record's place while its `A` stays the record's, docs/re/arts.md, "The art lines by id"), an attacker's slots against the struck one's class add their 801 to 804 to the damage's ends before the multipliers, their 805 to 808 of no bit or of the bit 14 to the multipliers that scale those ends with the attacker's own, and their 809 to `A`; the struck one's slots against its attacker's class add their 801 to 804 of the bit 15 to its resistances before their factors, their 805 to 808 of the bit 15 to those factors, and their 810 to `D`'s multiplier.
  The 805 to 808 of the bit 13, the attacker's resistances and `D` and the struck one's damages and `A` count in no strike; nor do the slots against a class of 811 to 820 and of the spells, arts and skills (the recomputation takes no slot of a class); those of 840 to 869 are the getter's (`0x570ED0`, docs/re/fight.md, "The rare effects").
  A spell's object and the other blows of fixed damages make no attacker's record, so their attackers' slots against a class count in none of them; their struck ones' do, as every blow's but a poison's own strike, whose struck one's record the resolution fills with zeros (docs/re/fight.md, "The poison").
- **On file** (`Weapon.pak` and `wpmod.bin`): 637 of the 7,095 bonus slots of `Weapon.pak`'s 4,883 records, in 580 records, name a class of opponents, every one of them with the bits 8 to 11 at 0, for a holder of any type: 230 the class 5, 183 `0x80`, 52 the class 10, 47 `0x81`, 42 the class 9, 24 the class 8, 21 the class 2, 15 the class 7, 12 the class 12, 6 the class 11 and 5 the class 1.
  By their effects: 300 of 801, 43 of 802, 34 of 803, 24 of 804, 36 of 805 to 808, 28 of 809 and 146 of 810 (136 of them `0x80`'s, `D` against the ranged); 3 of 811, 1 of 812, 2 of 816 and one each of 4 and 1002, which count nowhere; and 18 of 840 to 869 (12 of them 859), the getter's.
  76 entries of the magic bonus's templates roll a slot of a class: 801 to 804 against the classes 2, 5, 7 to 12 and `0x81`, and 31 of 810 against `0x80`; the quality pass clears the condition of the slots it adds (above).
- **Seen**: docs/re/evidence/items.md, "Opponent-class bonuses and the purple potion in combat".

## The level an item asks (`0x5D3AB0`)

Status: **confirmed** by code unless marked otherwise.
The byte `+0x19` of an item's record is the item's own level, and the byte `+0x14` the level it asks of its holder, worked out from it; neither comes from the file as it is.
The use's test (`0x5BEB30`) takes `+0x14` as the level asked and the tooltip shows `+0x19` as the item's level (docs/re/inventory.md, "Who may use an item", **confirmed**): a dagger of the level 30 asked 22 of the Daemon, red in the grid to her level 21.
As the client loads the item types (`0x425AEB`, which logs `makeSpawnInfo`, gated by the byte `0x949909`, 1 in the image with no store to it; `0x42C370` from `0x433E72` makes the same pass), it clears bit 31 of each record's `+0x04` and calls `0x5D3AB0(record, 0, 0)`, which, the bit clear, works both out anew from the record's values and sets the bit:

- the damage's worth `D`, the mean of the four kinds' least and most summed (`+0x1C` to `+0x2A`), or their most summed where every least is 0 (`0x5D40C8`);
- `T = max(D + Σ resistances (+0x32 to +0x38), 1)`, and with a template (`0x42CA70`, after the chain of parents) `T = 100·T/S`, `S` its word 6;
- `x = max(T − SpawnWeaponMin, 1)·100/(SpawnWeaponMax − SpawnWeaponMin)` (25 and 275), and the level `⌊x + 0.5⌋`, at most 255 (`0x890908`), 0 becoming 1 (`0x5D47E2` to `0x5D4815`);
- with sockets, at least the highest of its sockets' items' levels (a call of itself at `0x5D409A`);
- then `+0x14 = ⌊max((level + 9)·MinLevelFactor − 8.5, 1)⌋` (0.8 at `0xAD55AC`, 8.5 at `0x890CA0`, `0x5D4973` to `0x5D49AB`), and it answers the item's worth (below), which the loader writes to the record's price (`+0x88` of the `Weapon.pak` record, `0x425B3B`) and the item maker to the made item's (`+0x08`, `0x5D5702`).

The pass reaches every type but three kinds, which return their worth before it and keep their file's `+0x14` and `+0x19` (**confirmed** by code): a potion (its resolved type's `items.pak +0x2E` 9, `0x428110`), the gold piles 5132 to 5135, and a book (`+0x2E` 16, `0x428490`).
It clears the attributes asked, `+0x15` to `+0x18` (none on file asks one), a rune's level and level asked are 1 (category 28, as its values give them on file), and the types 1820 and 3268 lose the skill they ask, `+0x1A` (neither asks one on file).
So every item of no values of its own, a script's or a merchant's fixed one as much as a set's piece or a unique, takes the level of its template's scale.
Created directly (`sdk_OBJ_CREATE`, no item maker), the sword 1764 takes level 29 asking 21, the staff 1777 takes 30 asking 22, and the shield 1202 takes 10 asking 6 with its pace's slowing of 14.46 %, where their files hold 9 and 5, 62 and 48, and 1 and 1 (docs/02-data-formats.md, §6.2).

**The levels every reader sees.**
The pass writes into the client's one array of the `Weapon.pak` records, the items table's `+0x563004`, a record every `0x102` bytes with the item's record at its `+0x80` (`0x425B04`–`0x425B50`).
The lookup of a type's record `0x434030` indexes that same array by the items table's `+0x18` (`0x434052`–`0x434063`), and a made object's record is a copy of its type's.
So once the types are loaded no code sees the file's `+0x94` and `+0x99` (the item's `+0x14` and `+0x19`) but those of a potion, a book or a gold pile: every test of a type's levels takes the levels worked out at its template's scale.
Among them the drops' type choice (`0x5C7FA0`, its record through `0x434030` at `0x5C81DA`, "A pass: what it makes"), the key 0's least level of a unique (`0x55B643`–`0x55B680`) and the key 1's least and own levels of a set's piece (`0x559BF0`), and the raise of a unique or a set's piece, which starts from its object's `+0x19` ("A pass: making the item").
**Seen**: the unique dagger 1712, whose file holds the levels 6 and 10, entered the raise with its object's `+0x19` 30 (docs/re/evidence/items.md, "The sword 1712 raised by a forced drop").

The item maker writes the level it makes an item at into the item (`0x5D55FE`), but no flags it gives carry bit 31, so that its call of `0x5D3AB0` (`0x5D56FA`) replaces it by the estimate from the damage and the resistances it made; the level it was made at reaches only the bonuses and the quality pass (`0x42BF40` at `0x5D5601`), which run before (**hypothesis**: so a ring without damage or resistances asks the level 1, as 7511 below).
The sockets' code (`0x5C0430`) takes the level back from `+0x14` the other way, `⌊(+0x14 + 9)/0.8 − 8.5⌋`.
For example the Seraphim's staff 3809 of 1018 (35 to 42 physical and 8 to 15 magic, its template's scale 113) is worth 50, `100·50/113` 44.25, `(44.25 − 25)·100/250` 7.7, the level 8, and `+0x14` `⌊17·0.8 − 8.5⌋` 5, where the file has 10 and 6, which follow the same rule for `+0x14`.

## The worth of an item (`0x5D3AB0`)

Status: **confirmed** by code and on the files (for 4,700 of the 4,708 `Weapon.pak` records of bit 31 the worth below is the file's price).
The trade's price of an item is its record's `+0x08` plus its sockets' items' (`0x5BEC70`), which `0x43C350` turns into what it costs and fetches (docs/re/inventory.md, §9 "The price"); the worth is what `0x5D3AB0` writes there, in the balance's `Price…` keys (docs/02-data-formats.md, the balance's image):

1. A potion (category 9) is worth its record's price; a book (category 16) its record's price, else its type's record's, else 600 (`0x5D3D36`); the gold piles 5132 to 5135 their record's price (`+0x08`, the files' 600 for all four), or where it is 0 a roll: `rand() % 47 + 8`, `% 437 + 98`, `% 4465 + 986` and `% 44325 + 9430` for the four (`0x5D3BDF`–`0x5D3CCA`, **confirmed** by code), which the files never leave so.
   So a `CreateObj`'s pile, of its record, is worth 600, its amount as the pick-up adds it to the purse (**seen**: docs/re/evidence/items.md, "A CreateObj gold pile 5135 worth 600").
2. With the item's object given, each socket's item takes its least and most damage and its resistances, each times its socket's factor `1 + (k + t)/100` of the socket's kind and its record's tier (`+0x81`) as the filling added them (docs/re/blacksmith.md), off the plain sums of the level's estimate, each held at 0 (`0x5D3E20` to `0x5D4083`); each socket's record is worked out anew, its mark cleared (a call of itself at `0x5D409A`), and the item's level is at least the highest of their levels (**confirmed** by code).
   The worth below takes the record's values as they are, its sockets' shares in them (`0x5D40F0`).
3. The damage `d`: half the sum of each kind's least and most (`+0x1C`…`+0x2A`) times its weight (`PriceDPh`, `PriceDFe`, `PriceDMa`, `PriceDGi`: 1, 2, 2 and 1.7, physical, fire, magic and poison); where above 0, the worth `⌊c2·d² + c1·d + c0⌋` by the row `PriceDmg:` (300, 10, 0.4), the polynomial stored as a single float first.
4. The resistances `r`: each (`+0x32`…`+0x38`) times its weight (`PriceRPh`, `PriceRFe`, `PriceRMa`, `PriceRGi`: 2, 1, 2 and 1.5); where above 0, the worth `⌊worth + (c2·r² + c1·r + c0)⌋` by the row `PriceRes:` (450, 21, 0.9), the polynomial a single float.
5. `A` (`+0x2C`) and `D` (`+0x2E`) where not 0, each `⌊c2·x² + c1·x + worth + c0⌋` by its three of the row `PriceAwVw:` (`A` 0, 3, 0.4; `D` 0, 4, 0.4).
6. Each of the eight bonuses (`+0x4A`, its value at `+0x6A`) by its effect: its value times the row `PriceBoni:`'s 100 for an effect below 200, 90 above 999, 40 for 600 to 798, 20 for 815 to 819 and 7 for the others; the effects 840 to 867 by their keys (`840_Glckskind` … `867_Tollwut`), some times the value (840, 844 to 845, 847 to 849, 852 and 866), the others fixed, 858 and 860 to 863 nothing, and each of them sets the factor below back to 1.
   Where the effect has no attribute (its high word 0) and its record's fourth float (`0x5E22B0`, the balance's image from `+0x9DC`) is at most `2⁻²³` (`0x890C9C`, `0x5D451B`–`0x5D4535`, **confirmed**), the bonus's worth, at least 0, is added.
   Otherwise `⌊min(v·f/r₄, r₃)⌋` adds a tenth to a factor from 1, a single float, with `r₃` and `r₄` its record's fourth and fifth floats and `f` its sixth for a ring or an amulet (else 1) times 1/1.33, 1/1.66, 1/2 or 1/2.33 for the record's difficulty (`+0x04` bits 24 to 27 of 2 to 5).
7. The worth, at least the last polynomial's single float, times that factor where it is above 1; times `1 + q/8` of its quality `q` (`+0x04` bits 16 to 19), `1 + q/2` for a ring or an amulet; times one plus `RareSlotBronze`, `RareSlotSilber` or `RareSlotGold` (0.1 each) for each socket of the kinds 1, 2 and 3 (`+0x0C`…`+0x13`); each step cut.
8. A rune (category 28) a fiftieth of it, its levels set to 1; a worth of 0 its record's price; then times `PricePromille` (1.0).

So the sword 7901 (21 to 23 physical, `A` 5, `D` 2, the effects 811 of 14 and 812 of 2, whose records' fourth and fifth floats are 25 and 2.5) is worth `d` 22, `⌊713.6⌋` 713, with `A` 738, with `D` 747, its 811 raising the factor by `⌊14/2.5⌋/10` to 1.5: 1120, the file's price, by which the original sells it.
The 8 records whose prices are not their worths (1799, 2006, 2302, 3122, 3851, 4065, 7579 and 7741, each with an effect 856 or 866) are worth 5 to 7 % less; the client works their prices out anew as it loads the types, so it trades them by the worths (**hypothesis**: the files' prices of an earlier balance).

## The made item's name (`0x5C3130`)

Status: **confirmed** by code unless marked otherwise.
An object's name is the text of its key `+0x3C` (`0x44A250`, the hand's name beside the cursor and the label on Alt alike), which its constructor sets to its type's key, the `items.pak` record's `+0x20` (`0x428830`, at `0x449883`), and the setter `0x44A1B0` replaces.
The item maker calls `0x5C3130` on the object last, after the quality pass, where it makes the item anew and has an object (`0x5D5697`); an item it leaves as it is, without a template or of the word 38 29, keeps its type's name.
A key the namer composes is resolved by its name (`sdk_QB_RESOLVE`), 0 where `global.res` has no such name.

1. Its type is taken through its parents while it lies within 2000–2999 or 6500–7999, at most six times; a type of the chain without a parent leaves the name as it is.
2. It takes its family's generic name, `EWT_` and the word of its record's byte `+0x05` (`0x43B030`, the table of 33 at `0x949930`, the byte 33 and above the first's): `Schwert`, `Dolch`, `Degen`, `Saebel`, `2HSchwert`, `Axt`, `2HAxt`, `Schild`, `Bogen`, `Armbrust`, `Klingenwaffe`, `Kettenwaffe`, `Peitsche`, `Ruestung`, `Ring`, `Amulett`, `Helm`, `Armschiene`, `Beinschiene`, `Guertel`, `Schulter`, `Speer`, `Keule`, `Stab`, `Magierstab`, `Zaumzeug`, `Schuhe`, `Handschuhe`, `Fluegel`, `Item`, `Pistole`, `Muskete`, `Rucksack`; the maker writes its template's word 38 to that byte.
3. Its template found (`0x42CA70`, else the generic name stays), it composes `Gen_`, the band of its quality (`+0x04` bits 16–19: `st_` below 5, `kl_` below 9, `mi_` below 13, else `gr_`), the word of its element and the word of its class.
4. The element (`0x5C2BF0`): of its most damages (`+0x24` to `+0x2A`), then of its resistances (`+0x32` to `+0x38`), the fire, the magic or the poison where it alone is the highest of the three and not 0, `0x400`, `0x800` or `0x1000` plus its share of the four in per cent; else the first of its bonuses of the effects 802 to 804 or 806 to 808, the same bits by the kind plus twice its value.
   With no such bonus it returns what its x87 stack holds (**hypothesis**: taken as 0).
   The word is `fe_` for the fire of 51 per cent or more (the low 9 bits), else `ma_` for the magic of 41, else `gi_` for the poison of 31, else `ph_`.
5. The class is the template's word 38; at −1, of the type's weapon kind (`Weapon.pak +0x1E`): 1 and 2 a sword (0) or an axe (5) by the substrings `SCHWERT`, `SWORD`, `AXT` and `AXE` of its type's name (`0x5C3080`, `0x43CED0`: `0x8EC328`, falling back to its `items.pak` model name; docs/02 §6.9), the two-handed ones (4 and 6) for the kind 2; 3 the class 6, 4 23, 5 1, 7 8, 9 11, 10 10, 11 12, 12 9, 13 30, 14 31; another kind, or a class of 33 or more, puts no word in.
   The class's word is the family's (the jump table at `0x5C4194`), the class 4's the one-handed `Schwert` for a weapon of the kind 1, and the class 32's `Kanone`.
   The gloves (27) of the weapons' category (5) and the mage's staffs (24) take their root type's own key (`0x428830(root)`, written at `0x5C39F2` and `0x5C3C5D`, **confirmed**) instead where its text is not empty, of a root type not of a set (`Weapon.pak +0x23`) and of a quality below 4.
   Another mage's staff takes a key of a number, else `EWT_MAGIERSTAB` ("The mage's staff's number" below).
6. The count `n` of its bonuses, at most 5, over the eight slots: an effect of the kind 0 or 1 of `0x5D2D70` (801 to 808, and every effect outside the other kinds' ranges: 809 to 820, below 201, 1000 to 1200, 600 to 798 and 840 to 869) weighs `max(0.04·p + 0.5, 1)`, the count truncated after each, with `p = ⌊v·f·100/r + 0.5⌋` of its value `v` by its effect's record in the balance's image (`0x5E22B0`: 24 bytes from `+0x9DC` for 800 to 869, then the records of the effects below 200, above 999, of 600 to 799 and of the rest): `r` the record's first float where the bonus scales by an attribute (byte 2 of its effect), else its fourth where its third is below 0.00001, else `p` 0; `f` the record's sixth float for a ring or an amulet (the categories 8 and 20, `0x428540`), else 1; and `p` an eighth (`shr 3`) for a bonus of an opponent's class (its condition's low byte not 0 or 1).
   The effects 840 to 869 count one each.
   The difficulty's factor of the weight is never taken: the code compares the quality bits (`& 0xF0000`) with the difficulty's (`0x2000000` to `0x5000000`).
7. With `n` above 0 it takes the composed name with the highest digit from `n` down that resolves; with `n` 0, the digit 1 where `rand()` is odd and that resolves; else the composed name without a digit where it resolves; else the generic name stays.

`global.res` holds the generic names but those of the pistol, the musket and the backpack, and 496 composed ones, most with each digit 1 to 5 and without one, the rapier's, the chain weapons' and the whips' without digits.
**Seen**: docs/re/evidence/items.md, "Made item names of gloves 1221 and 40 boss drops".
The quality pass (`0x5D2E40`) uses `map[maker_key]` as the target `q` and writes the quality bits last from `m·map[estimate(fresh)]` plus the added bonuses' worth, at most 14 ("The quality pass (`0x5D2E40`)").
A hero's file keeps the key of each item's name (docs/02 §9), which the original shows as it is.
The band of a carried item's key is not that of the quality its record holds: of the Dwarf's 14 made items of `hero06.pax`, their names composed again from their records by the steps above, 13 take the band of another quality, 12 the band above (as `Gen_gr_fe_Ring2` of a ring of the quality 12) and one the band below, so a name is composed once, as the item is made, and its record's quality changes after it (**hypothesis**; what changes it is not read).

**The mage's staff's number** (**confirmed** by code and by the data; **seen** for band 0: docs/re/evidence/items.md, "Mage's staffs named by number at levels 1 and 25").

- The type of step 5's test is the root of step 1 again (`0x5C91D0`), and its quality is its `Weapon.pak` record's own (`+0x84` bits 16–19, `0x5C3867`–`0x5C38FD`), not the made item's.
  Of the five roots of the made mage's staffs, 1876 alone, of the quality 3, takes its root type's key (1876's, for derived types such as 2662 too); 1715 and 1850 (the quality 15), 1877 (4) and 1878 (10) take the number, whatever the made staff's own quality.
- The namer writes `rand() % 40 + 2650` in decimal into its buffer (`0x5C3937`–`0x5C3955`) and hands it to `0x5C2E50` with the item's values (`0x5BEB30(−1)`), which writes over it at once: the roll is spent and its number never used (it would stay only where the values or the buffer were missing, which the namer never passes).
- `0x5C2E50` counts the effects of the eight bonus slots (the low word of each slot from `+0x4A`) in five groups, each the Mage's four spells of one element (the spells' table's element field) and one skill's effect (the effects 600 to 798 are the skills', "The magic bonus" above), a slot by its effect alone, whatever its condition and its value:
  - the element 1, the spells 4, 27, 34 and 35 and the effect 615, the offset 0;
  - the element 3, the spells 2, 16, 25 and 26 and the effect 616, the offset 4;
  - the element 2, the spells 1, 28, 29 and 33 and the effect 617, the offset 8;
  - the element 4, the spells 5, 11, 23 and 24 and the effect 614, the offset 12;
  - the element 5, the spells 7, 30, 31 and 32 and the effect 618, the offset 16.
- The group whose count `c` is above each of the four others' gives the number `2650 + 20·⌊q/4⌋ + offset + min(max(c − 2, 0), 3)`, `q` the made item's quality (`+0x04` bits 16–19, of which the code reads the bits 18 and 19); with no such group (no slot of the 25 effects, or two groups of the most) the key is `EWT_MAGIERSTAB`.
- The number in decimal is a key's name, resolved by its hash (`sdk_QB_RESOLVE`), so the key of the name of the `Weapon.pak` record of that number (docs/02 §6.2); where its text is missing or empty, `EWT_MAGIERSTAB`'s (`0x5C3972`–`0x5C39B0`).
  The setter `0x44A1B0` takes it and the namer ends there (`0x5C39CE`): the steps 6 and 7 are not taken for a staff.
- The types 2650 to 2729 are 80 staffs of `Weapon.pak`, four bands of 20 by `⌊q/4⌋` (0 to 3), each of five fours by their parents in the order 1715, 1877, 1878, 1876 and 1850, and every one of the 80 has its name's text in `global.res`.
  So a staff takes the name of a staff of its band and of the family of its leading element, whatever its own root, the four of a family by the leading count.
- **Seen**: docs/re/evidence/items.md, "Mage's staffs named by number at levels 1 and 25".
  The types 1715 and 2014, both of quality 15 in their records, never reach the staff's branch and keep their type's own name (**hypothesis**: left unchanged by the maker because of their quality-15 records).

## A creature's items

A fill (`FillSector`, `0x47C610`) makes all its creatures' items at one level: the hero's raised to the sector's lowest when below it, not held at the highest, and jittered as the creatures' (docs/re/spawning.md, "`FillSector`").
That level is raised by a tenth of a curve of the survival counter's minutes (`0x424650` at `0x47D277`; docs/re/questbook.md, "The statistics' book") through `0x552230`, which is the level itself on bronze, at most 300, and every item of its `MakeGroup` rule is made at it with the quality key 0.
`CreateNPC` makes a record's items at the creature's level with a key at random of 0–3.
**Confirmed** by code: it calls the maker for each of the record's weapons (the category 5, `0x427A40`; `0x484DEE`) with the item's own record (`0x5BEB30` with −1) and the sixth argument 0, so that an item whose type has a template has its record cleared and made anew, the slots of its `Weapon.pak` record lost.
It does so for a creature that is no hero (its id above 16), unless the record's tag `0x7B` sets the flag (`0x482A8C`) that `0x484D1F` tests, which none of the Seraphim tree's `CreateNPC` records carries.
The items that `MakeGroup`'s rules give a `CreateNPC` of the operand `54` it makes again otherwise, the first of them alone (`0x4849EA`, `0x484AED`, `0x484BF0`; docs/re/spawning.md, "`MakeGroup`").
A fixed item keeps its record when the maker stops (**hypothesis**: the copy of `Weapon.pak +0x80…+0x101`, whose words fit the record's layout).

## Example: a goblin's dagger

The goblin warriors of 51,39 hold nothing, and fight with `Creature.pak`'s bonuses; the armed goblins are the fills' of the rule `MakeGroup 02:76 87:(71,100)…`, whose pool 71 holds daggers and a short bow.
The dagger 1712 (`DAGGER.GRN`, template 29: `S` 50, `w` 10, physical always, fire and magic 8 % each, `A` 20 to 80 always) at level 1 on bronze: `f` 27.5, `p` 14.25; with physical damage alone (84.6 %) 12 to 15, else 9 to 10 with an element of 3 to 4; `A` 5 to 21, `D` 0; and a bonus of effect 801 of 28 to 40, which adds 6 to 9 physical by its attribute.
At the levels 4 and 5 of the goblins' sectors it gives 16 to 19 and 17 to 20.

## Example: a base musket

The base muskets 1849, 1853 and 1854 (the weapon kind 14; docs/re/arts.md, "The Dwarf's") hold no damage, no `A`, no `D` and the price 0 in their `Weapon.pak` records, and the family 31 (docs/02 §6.2).
So the loader's pass leaves each type's record the worth 0, which keeps its price 0, and the level 1 ("The level an item asks").
An object of a type's record, made without the item maker (`sdk_OBJ_CREATE`), has none of the maker's values, and its shot strikes for the attack record's 15 physical (docs/re/fight.md, "A gun's shot").
**seen**: a Dwarf of the level 1 with such a musket 1853 had each kind's least and most 0 (docs/re/evidence/fight.md, "The guns' fall-off: the Dwarf's musket and pistol near and far").

Their templates (**confirmed** on `wpmod.bin`, "The template"):

| Type | `S` | `w` | The kinds' chances in per cent | `A`'s chance, least and most | `D` | Word 38 | Word 40 | The triple |
|---|---|---|---|---|---|---|---|---|
| 1849 | 75 | 8 | the physical 100, the fire 16 | 50, 20, 40 | none | 31 | 8 | the Dwarf's class (16), the chance 100 |
| 1853 | 70 | 8 | the same | 40, 20, 40 | none | 31 | 0 | the same |
| 1854 | 64 | 8 | the same | 20, 20, 40 | none | 31 | 0 | the same |

- Their entries give each made musket one bonus ("The magic bonus"): the 810 in one case of ten, else the skill 7's 606 in one of two, else an 801 of the condition word 7 and the attribute 2, of 12 to 24 for 1849, 10 to 20 for 1853 and 9 to 18 for 1854.
- So a musket that the item maker makes at the level `L` takes `f = 25 + 2.5·L` and `p = max(S·f/100 + 0.5, 1)`; with the physical alone, in 84 cases of 100, its least is `⌊0.92·m⌋` and its most `⌊1.08·m⌋` of `m = ⌊p + 0.5⌋` ("The damage").
- For 1853 at the level 1: `f` 27.5, `p` 19.75, `m` 20, the physical 18 to 21, else the physical 14 to 17 and the fire 3 to 4; `A` 5 to 10 in 40 cases of 100, else 0; the level and the level asked 1; the family 31 and the Dwarf's class bit.
  **seen**: six muskets 1853 made at the level 1 had the physical 18 to 21 five times and 14 to 17 with the fire 3 to 4 once, `A` 0, 6 or 10, the levels 1 and the worths 647 to 832, 647 for the physical 18 to 21 and `A` 0 as "The worth of an item" gives it (docs/re/evidence/items.md, "Six muskets 1853 made at the level 1").
- The installation's Dwarf's musket (`hero06.pax`, of the type 1853) is the maker's at the level 27 (**confirmed** on the file by the arithmetic above): `p` 65.25, the physical 49 and the fire 16 of the 65, so 45 to 52 and 14 to 17, `A` 35, the level 27, the level asked 20 and the worth 22,139.

## Drops

What a killed creature drops (the creature's events' handler, `0x533BA8`–`0x534763`) and how the drops lie in the world.
Status: **confirmed** by code unless marked otherwise.
The balance's values are named by their keys in `bin/Balance.bin` (whose tail's tables are in docs/02 §6.3).
`L` is the dead creature's level (`+0x3FE`), `E` that level brought back to the bronze scale (`0x5522D0`, docs/re/fight.md), `H` the local hero's level; "the weighing" is the experience factor `0x551530` of `E` against `H`, 0.04 to 1 (docs/re/fight.md, "The hero's levels"), and a creature is "too weak" when `(E + 9)/(H + 9)` is below `ObereEXPVoll` (1.1) and its weighing at the floor 0.04.

### Who drops

A creature drops in its events' handler as it dies (`0x533BA8`), where it takes the AI's state 9, before the kill's experience is given: the drops leave its position at once, not when its dying clip ends.
A player's hero (class 1, `0x426650`, with an id up to 16) takes another path and drops nothing there.
A creature drops nothing when:

- it is a player's companion (`+0x251` 1 to 16);
- the local hero is dead, dying or at health 0, or not hostile to it (`0x549000`): a creature that is not the hero's enemy drops nothing;
- its `+0x1F0` is 7, or its type is 71 or 75 (`small_spider.grn`, `med_spider.grn`; **hypothesis**: the spiders that a giant spider brings);
- it is of class 5 (`0x426A80`) with a most health (`+0x4D4`) other than 0, an undead that rises again (docs/re/fight.md, "The undead that rise again");
- there is no killer, or the killer is no player (an id above 16) and is not in the local hero's list at `+0x39C` (`0x4FC900`: the hero's followers, hired or summoned, docs/re/ai.md, "Followers").
  **Seen**: docs/re/evidence/items.md, "A hired follower's kills calling the drop".

A killer of type 71 with `+0x1F0` 7, or of `+0x1F4` bit `0x40000`, counts as the local hero.

### How many drops, and the bonus

The death calls the drop `0x559BF0` `N` times, each with a bonus `B` and a value `s`:

- `N` is `WurfAnzahl` (1) and `B` 0.
- A creature with a champion's levelling (`+0xB0` bit `0x400`, docs/re/fight.md, "Bosses and champions"; a champion, and a fill's 343 or 212 without the mark) has `B` = `ITBonusChamp` (35) and, unless too weak, `N` + `R(1, ITThrowCountBonusChamp)` (3).
- A boss (`+0x1F4` bit `0x80000`) adds `ITBonusBoss` (50) to `B` and, unless too weak, `R(1, ITThrowCountBonusBoss)` (4) to `N`; then a switch over its type (`0x533E2E`, its jump tables at `0x536EBC` and `0x536F48`) gives some twenty types more drops or particular items (below).
- For a player's kill, `B` becomes `⌊B + LongivityFactor·v(t)⌋` (`LongivityFactor` 0.5), `v(t) = 100·(1 − 1/(1 + (t − 1)/120))` for `t` at least 1, else 0.
  `t` is the statistics' survival counter `+0x570C` over 1,000 and over 60 (`0x425290`, `0x424650` at `0x5345B6`): the whole minutes that the hero has stood in its fight stance since its last death, which a save's header keeps in whole seconds (**confirmed** by code and **seen**; docs/re/questbook.md, "The statistics' book").
  Then `B` becomes `⌊B + √(100·(ℓ − 100))⌋`, `ℓ` the hero's luck of `0x564A60`: 100 plus the value of its effect 840, raised when some of its counts at `+0x4F8` are high (the worn pieces of the sets 3, 9, 21 and 53, docs/re/sets.md §4, M2).
  So the time in the fight stance adds up to 50 to the bonus and a luck of 25 adds 50.
- `s` is 0, but for a killer with the effect 42 in its list of effects (`+0x11A`, `0x5539D0`) the value 1 of the combat art record 55 (`0x4D2310`, a table compiled in at `0x952A38`) at that effect's level (`0x4D26B0`), the Dwarf's greed (docs/re/arts.md, "The Dwarf's spells").
- `DropAll` is 0 on file: in `R(0, 1000)` below it the creature would throw up to three of the items it holds (`0x4E9900`, which throws one from the slots 13, 12, 1 or 0); so a creature's own weapons, shield and armour never drop.

The boss switch is a table of cases compiled into the client (**confirmed** by code; docs/02 §6.11): the types 52 to 137 by the index bytes at `0x536EF0` and 13 addresses at `0x536EBC` (the index 12 the default), 144 compared alone, 145 to 354 by `0x536F68` and 8 addresses at `0x536F48` (the index 7 the default).
A case adds its key to `B` before it rolls its calls more, and its treasure comes after the roll; the types named by their models:

- 52 (`DRAGON.GRN`), 144 (`WOODGOD.GRN`) and 348 (`Killerkrabbe02.grn`): `ITBonus_DRAGON` (60), `R(2, 3)` calls more, a treasure of 500 ‰, the keys 12 to 14 and the jitter 2;
- 53 (`BIG_DEMON.GRN`): `ITBonus_BIG_DEMON` (75), `R(3, 4)`, a treasure of 750 ‰ (12 to 14, 10); 94 (the second big demon): `ITBonus_DRAGON`, not its own, `R(3, 4)`, a treasure of 250 ‰ (12 to 14, 2);
- the dragons 74, 88, 100, 101, 102 and 103: their own keys (`ITBonus_DRAGON_ICE`, `_UNDEAD`, `_ICE03`, `_LOROMIR`, `_SIRITHCAM`, `_SWAMP02`), `R(3, 4)`, a treasure of 500 ‰ (12 to 14, 2);
- 185 and 250–252 (`daemonenfuerst*.grn`): `ITBonus_DRAGON`, `R(2, 3)`, a treasure of 1,000 ‰ (12 to 14, 2);
- 55 (`GIGANT_SPIDER.GRN`): `ITBonus_GIANT_SPIDER` (35) alone; 336 and 338 (the hornets' and the snappers' queens): `ITBonus_MEDUSA` (50) and `R(2, 3)`; 247 and 354 (the slime worms' and the larvae's queens): the balance's word at `+0x1248`, which no key names (25 on file), and `R(1, 2)`;
- 136 (`Medusa.grn`, with `ITBonus_MEDUSA`) and 137 (`TROLL.GRN`, no key): the doll 3140 (`V_Doll.grn`) by a forced call where `R(0, 25)` is 0 and the object manager holds none (its scan by the objects' indices, stopping at the first of the type 3140; **hypothesis**: the manager holds the items carried as well as those lying), a call besides `N`;
- 145 (`WOODGOD_CHILD.GRN`): `N` back to `WurfAnzahl` (the boss's and a champion's rolls drawn already) and `ITBonusBoss` taken off `B`;
- 182 (`Anducar.grn`): `N` 0 and `R(1, 65)` of the sets: the sets 33 to 38 the item of the killer's hero type (a hero's, else `R(1, 9)`: 1 7921, 2 7920, 3 7924, 4 7923, 5 7922, 6 and 7 7925, 8 7926, 9 7927), any other its piece `R(0, count − 1)`, by a forced call;
- 183 (`Anducar_Demon.grn`): `N` 0; six treasures of 1,000 ‰, the keys `q` to `min(q + R(1, 2), 14)` (`q` 6, 9, 11, 12, 13, 14: `0x565D70(6, i, 4, 13)` rounded for `i` 1 to 6) and the jitter 25; then where `R(0, 99)` is below 33 a unique: the killer's class by `R(0, 1)`, a category of 22 (seven weapons, the ten armour's, three rings and two amulets) by `R(0, 21)`, a type of any quality with the level test, and of its family's types (`0x42CA70`'s template's word 38, the map of the uniques' drop) not 7911–7930, of the quality 15, no set piece and of a least level up to the killer's, one at `R(0, n − 1)` by a forced call.

All the switch's drops come before the ordinary calls, which every case runs on with its `B` and `N`; the boss's and a champion's rolls go before the case's.

After the calls, when the killer has the effect 868 (`0x570ED0`), the creature drops a healing potion (`0x43B1A0` of the row 5, below) when `R(0, 99)` is below `(1 − a/(b + v))·100 + 0.5`, held to `c`, `v` the effect's value and `a`, `b`, `c` the effect's parameters from the balance (`0x5F23A0`; 500, 502 and 25 on file, 100, 100 and 90 for an effect not listed; docs/02 §6.3).
The roll `0x443B20(0, 99)` is drawn whatever the value (**confirmed** by code, `0x5346BC`–`0x53475E`): the potion is `0x43B1A0(difficulty, 0, 5)`, whose row's rolls are drawn before the row 5 is taken, and it drops by a call of its type (`0x559BF0`) of no bonus and no greed.

### One call of the drop (`0x559BF0`)

It takes a type `T`, 0 for any, the bonus `B`, the value `s` and the killer.

1. With `T` 0, the scripts' drop of the creature's type (`0x4B06D0`): the first entry for its type in the list that `SetDrop` fills (below) gives its item when `rand() % 100 + 1` is at most the entry's chance; `T` is then that item.
2. Still 0, when the local hero has more than four at the entry 22 of its counts at `+0x4F8` (five pieces of set 22 worn, docs/re/sets.md, M7), `T` is a potion in one case of ten (`rand() % 10 + 1` at 10): 5137, 5138, 5144 or 5146 by a second `rand() % 10` of 0 to 3, else 5140 (`0x559CA9`).
3. A creature of class 1 (the heroes) with `T` 0 drops nothing.
4. The chance `P`, per mille, truncated at each step: `WurfWarsch` (350); in a network game for a player's kill, times `1 + n·MPThrowfactor` (0.25), `n` the other members of the killer's group within 1,500 of it (`0x422820`, `0x4228F0`; **hypothesis**: its party), at most 4; times `WurfBoss` (2.0) for a boss or a champion (`+0x2B8` bit `0x40`); times `(100 + v(s))/100`, `v(s) = 10 + 180·(1 − 1/(1 + (s − 1)/100))` for `s` at least 1, else 0 (`0x565D70`).
5. While `P` is above 0, a pass runs up to six tries (`0x559F47`–`0x559F4E`), then `P` falls by 1,000 (**confirmed**).
   With `T` 0, a try drops nothing for the pass unless `rand() % 1000 < P` (`0x559F70`–`0x559F81`); with `T` non-zero, the chance roll and the key, kind and type draws are skipped on every try, while the bonus compounding (`0x559F8B`) still runs each try.
   Before making the item, a type whose category is 0 (`0x426220`) or whose signed id is above `0x1FFF` (8191) is replaced by dagger 1712 (`0x6B0`) and made at once without retrying (`0x55A7F4`–`0x55A80A`, `0x55A960`).
   Otherwise, a type whose template (`0x42CA70`) has word 38 equal to −1 retries at `0x559F47` (`0x55A848`–`0x55A86A`), dropping nothing after six tries.
   A type whose record (`0x4340B0`) is missing or has flag `0x40` retries while the call-wide miss count is below 5 (`0x55A876`–`0x55A8AF`) and is made anyway once five misses have been spent.
   `T` is never cleared on a retry: a forced `T` failing word 38 −1 fails all six tries and drops nothing, while a forced `T` failing record/flag `0x40` spends five retries (compounding `B` each time) and is then made on the sixth try (or on try 1 of any subsequent pass in the same call).
   The potions, the gold piles and the types of the choice below have their records and no template of word 38 −1 on file, so only a forced `T` can trigger a retry on the shipped tables.
   So a call makes `⌊P/1000⌋` items and one more in `(P mod 1000)/1000` of the cases: an ordinary creature one item in 35 % of its deaths, a boss or champion one in 70 % at each of its calls, and with a forced `T` every pass makes it unless word 38 is −1.

The console's `droplog` (`0x614230`, bit `0x2000` of `0x182EE3C`) logs every drop to `LogDrop.txt`, and `0x4D1030` makes 50 drops of a creature into `DropTest.txt` (**hypothesis**: tools of the developers, which can check the rules in the original).

### A pass: the quality key

- For a creature with an id above 16, with `DropQuality` (40) above 0 and its `Creature.pak` experience by level `b` (`+0x0A`) not 0, `B` becomes `⌊B·√(40·b)/40⌋`, that is `B·√(b/40)`: at each pass, so that it compounds over a call's passes (a quirk).
- With `T` 0, a key `k` from 0 to 17: `u = R(1, 10000)`; the weights `w_k` of the keys, the second table of the tail of `Balance.bin` (docs/02 §6.3), add up in the order of the keys, each as `⌊w_k·m·g + 0.5⌋` (the key 16 without `m`), and `k` is the first key whose sum passes `u`, 17 when none does.
  `m = 1 + min(B, 700)/100`; `g = 10·((1 − ItemThrowFactor)·f + ItemThrowFactor)`, `f` the weighing, or 1 when `(E + 9)/(H + 9)` is at least 1.1 (`ItemThrowFactor` 0.15).
  On file the weights are 7, 9, 0, 3, 5, 6, 8, 10, 12, 13, 14, five times 15, 300 and 544: for a creature that weighs 1, without a bonus, the key 0 in 0.7 % of the passes, 1 in 0.9 %, 3 to 15 in 0.3 to 1.5 % each, 16 in 30 % and 17 in the rest; a weak creature, `g` down to 1.84, gives mostly 17.
- The type's quality `q` is `16 − k` for the keys 2 to 15, else 0.

### A pass: what it makes

With `T` 0, in order, `C` the creature's class (`0x43ADC0`):

1. In `DropSaft` (180) ‰ a potion (category 9) of `0x43B1A0`: of six rows of three potions (small, medium, large; `0x9499B4`), the row 5 (the healing potions 5171, 5145, 5140) in 601 cases of 1,000, else a row at random of 0 to 4 (the rows 0 and 1 are the same); the column by the difficulty: small on bronze, small or medium on silver, medium or large on gold, large above.
   The rows 0 and 1 hold 5169, 5143 and 5138, the row 2 5168, 5142 and 5137, the row 3 5170, 5144 and 5139, the row 4 5172, 5146 and 5141.
2. Else, unless `C` is 6 (the animals) or the creature made the last rune, a rune (category 28) drops when `rand() % 1000` is below `UpgradeDrop·r` (50), with `r` of `0x5598B0` (**confirmed** by code).
   It computes `x = H·RunenProLevel_*/(n/RuneInventoryFactor + a)` where `RunenProLevel_*` is the local hero class's key (1.2 to 2.2), `RuneInventoryFactor` is 3.0, and `a` is the sum of levels without bonuses of the combat arts in its 22-byte list at `+0x4AA` (docs/re/arts.md, "A creature's arts").
   `n` counts category-28 runes across both the hero's backpack (container `hero_id`) and its storage chest (container `0x11`, `0x5DEBC0` / `0x5DEC90`, **confirmed** by code).
   Then `r = x⁵` when `x` is above 1 or the creature is a boss or champion, else the weighing times `x⁴`, held within 0.01 and `RuneChanceFactorMax` (2.0), times `RunesPerBoss` (1.5) for a boss or champion.
   The rune is one of 123 types at `0x9565A0` (from 5375, `upgrade_*.grn`), a potion instead for the types 516, 592 and 593 or a rune of `items.pak +0x6A` 0.
   The roll is `(rand() % 1000)·30` against `0x5598B0`'s value with 30, which is `r·UpgradeDrop·30`, so a rune comes when the roll below 1,000 is below `r·UpgradeDrop`; the creature becomes the last to make a rune as the roll holds, before the type is drawn, so that a potion in its place counts too; the type is the table's entry `rand() % 123`, uniform.
   The class's key of `RunenProLevel_*` goes by the hero's type: 1 `_S`, 2 `_G`, 3 `_M`, 4 `_D`, 5 `_E`, 6 and 7 `_V`, 8 `_Z`, 9 `_T`; `H` is the hero's level, at least 1; with neither runes nor arts `x` is infinite and `r` the most; the weighing is `0x551530`'s of the levels (**hypothesis**: the dying creature's against the hero's, the code reading a register the decompiler leaves unnamed); a global at `0xAD3FF8` set to a constant on the first call makes `r` 0 while negative (not read further).
3. Else gold in `DropGold` (300) ‰, always for `C` 6, and for `C` 11 (the ghosts) in 600 ‰ of the rest.
4. Else, unless `C` is 11, a weapon (category 5) in `DropWaffe` (330) ‰.
5. Else, unless `C` is 11, armour in `DropRuestung` (880) ‰: one of eleven categories (6, 13, 17, 18, 19, 21, 22, 23, 24, 25 and 29, the bridles drawn once again).
6. Else, unless the same creature made the last jewel, a ring (in two cases of three) or an amulet (categories 8 and 20).
   The last is a global, the id (`+0x0C`) of the creature that made the last jewel (`0xAD4000`), which a jewel made sets and nothing clears.
7. Else, and wherever no type is found, the dagger 1712: so a creature makes one jewel at most until another creature makes one, and a later pass that comes to the jewel makes the dagger.
   The same holds over its deaths (**seen**: docs/re/evidence/items.md, "One jewel in 1,000 drops of one goblin warrior").
   The runes have their own such global (`0xAD3FFC`).

`DropSonst` (1000) is stored by the balance's parser and read by no code.
For potions, runes and gold `k` becomes at least 16.
The animals thus drop potions and gold only, the ghosts no weapon or armour.
For an ordinary creature the kinds share out, without the runes, as 18 % potions, 25 % gold, 19 % weapons, 34 % armour and 5 % jewels.

The type of a weapon, armour or jewel is `0x5C7FA0`'s (the client's `TypeManager::getRandomItem`), from the types of the category, at the level `L` with the quality `q`, any weapon kind, the local hero's class in one case of two (else any), and set pieces left out:

- the category's list, made once: the types below 8191 of the category that the items table lists (below), not of its flags `0x2000000` or `0x8000000` (`+0x00`), not 5120–5131, 5632 or 5633, a rune only with `items.pak +0x6A`, with a `Weapon.pak` record not of the flag `0x40` (its `+0x84`), and no template of the word 38 −1.
  The lookup `0x42CA70` takes a type's parent once for types within 2001–2998 and 6501–7998 and fails for a parent within those ranges;
- of the list, a type with a template whose word 39 is at most the level held at 28 plus a jitter (1, or above level 5 the product of two rolls of 1 to a third of the held level, at most 3, rolled for each type) and at most `L`, whose word 40 is at most `q`, and whose record's levels (`Weapon.pak +0x94` and `+0x99`) lie below the held level plus the jitter, that check left out for the categories 30 and 31 and, for a weapon or armour, in two cases of three, never for a jewel; the record's level `+0x99` must also be at least `⌊h/2 − 15⌋`, `h` the held level, at least 0, which is 0 at every held level, so there is no least level;
- of the types with class bits (`+0x84` bits 0–5, 22 and 23), only those of the class asked: the bit 1 of the Seraphim (type 1), 2 of the Gladiator, 4 of the Battle Mage, 8 of the Dark Elf, `0x10` of the Wood Elf, `0x20` of the Vampiress (6 and 7), `0x400000` of the Dwarf and `0x800000` of the Daemon, and none of a record of the flag `0x40`;
- not of the record's bit `0x100000`, no set piece (the record's `+0x23`, which the sets' loader writes), and no unique (the quality bits 16–19 of `+0x84` all set) of the word 38 29;
- then one at random: with a class asked, in one case of two among those of its bit or of none, which the filter left all of (their indices kept as bytes, a quirk past 256 types).
  Else, in one case of two, the first of up to three draws that the local hero can wear (`0x54ABE0`: the item's own test of the hero's type, its classes, the weapons' kinds and the classes' variants; docs/re/inventory.md, "Who may use an item"), or the third where none is.
  `0x54ABE0` also tests the record's least level `+0x94`, four attributes `+0x95`–`+0x98` (0 in every record of the lists on file), and a skill `+0x9A` at the level `+0x9B`.

Its arguments on the stack, the items table in `ECX` (**confirmed** by code; the general maker's and the drops' calls, docs/re/spawning.md, "`MakeGroup`"):

| Argument | What it does |
|---|---|
| The category | the list chosen from |
| The level `L`, 16 bits | held at 28 for the jitter, the first test of word 39 and the records' levels (`0x5C813B`–`0x5C815D`); whole for the second test of word 39, at most `L` (`0x5C8591`–`0x5C85A4`) |
| A word | read only by the log line of a choice that finds no type, beside the category, the held level and the kind; the drops pass 0, `MakeGroup`'s general maker 100, or its level below 3 |
| The kind | a weapon's kind (`+0x1E`), 15 for any |
| The class | the hero type asked, 0 for any |
| The flags | bit 2 leaves the records' levels untested; bit 1 leaves out a type whose record has any of its eight words from `+0xEA` set; the drops pass 2 in two cases of three, else 0 |
| A byte | not 0, set pieces are left out; every caller read passes 1 |
| The quality `q` | word 40 at most it, compared unsigned |

So the level held at 28 and the bound of word 39 are one argument, `L`.
A choice that finds no type answers none, having drawn only the jitters' rolls, none at a held level up to 5.

The items table (`0x4257A0`) holds an entry of 128 bytes for each type below 32,352: each slot's `items.pak` record, its `+0x18` the index of the type's `Weapon.pak` record (`0x434100`).
The loader of `Weapon.pak` also sets the category of the type 4053, `gladarmor01.grn`, to 6, where `items.pak` has 21.
Then, in `Weapon.pak`'s order, the type of each record with a parent (`+0x24`) takes its parent's entry as it stands, keeping its own `+0x18` and its own `+0x20`, or its id there where it had none.
So a derived type has its root's category, flags (`+0x00`), rune (`+0x6A`) and model, and its own record; a type whose parent has no entry takes an empty one.
On file 2,374 types are derived so, 997 of them within 2000–2999 and 1,377 within 6500–7999, each from a slot of `items.pak` by one parent but 7908, whose parent 7803 is derived from 1773.
By category they are 1,021 weapons, 449 armour of the category 6, 309 rings, 242 helmets, 128 shields and fewer of the other armour, and 33 amulets; 2,337 of them pass the list's flags.
The lookup `0x42CA70` finds a template for all but 15 of them, so that the pass never takes those 15:
- 2000, 2999, 6500 and 7999, on the ranges' bounds, which it takes as they are;
- 7908, whose parent is derived;
- 7968–7971 and 7974–7979, whose parents 1833 and 1834 have none.

In play, they make about a tenth of the drops, for example 2029 of the knife 1727, 2114 of the hand axe 1741, 6501 of 3853 and 7804 of 4071.

On file the Seraphim's wings (category 25) are all uniques of the word 38 29, so that the armour of that category is always the dagger; the Seraphim has no belts, leg plates or gloves of its bit, nor the Dwarf arm or leg pieces, which give the dagger when its class is asked.

### A pass: making the item

The object of the type is made at the creature's position (`sdk_CREATE`).
Gold takes its amount, `g = a + ⌊(L − 1)·(b − a)/100⌋`, `a` and `b` the two values of `GoldProLevel` (20 and 2,000, docs/02 §6.3), then `g − ⌊g/6⌋ + rand() % (⌊g/3⌋ + 1)`, at least 1, into its `+0x120` (its record's price, `0x5C7D10`), and `0x4AEBD0` is called (not traced; with the code `0x7E60` it makes and throws a gold pile, with the others it only rolls `rand()`, docs/re/character.md): 17 to 23 at level 1, 165 to 231 at level 10, with the creature's own level, which is higher on the higher difficulties.
Its model is one of four piles, 5132 to 5135 (`GoldCoins_01`, `_02`, `_05`, `_10.grn`), chosen before the amount and whatever it is: 5132, but in a case of 13 above level 4 5133, of those in a case of 7 above level 9 5134, and of those in a case of 4 above level 19 5135.
Gold, potions, runes and the categories 26 (the blacksmith's upgrades, slots 8000 on, docs/re/blacksmith.md), 30 and 31 are not made further.
Another item is switched to the local hero's class's variant of its type (`0x5C7370`, by `0x43CA20`, through the armour switch table of `bin/Rust.bin`, docs/re/inventory.md, "Who may use an item") and made at the levels `lo = ⌊(L − BaseOffLevel)/(1 + OffLevelProz/100)⌋`, the creature's level brought back to bronze (`L` itself on bronze), and `hi = ⌊1.05·lo + 0.5⌋`, by its key.
The switch gives no variant for a creature type below 32 (`0x43CA20` returns none where it finds one for such a type), so the local hero's type, 1 to 9, keeps the drop's type (**confirmed** by code).
The factor 1.05 is a single-precision float a little below it, so that `hi` is one less where `1.05·lo + 0.5` would be whole: 10 at `lo` 10, 31 at 30, 52 at 50.
By the key:

- 0, a unique (`0x55B598`–`0x55B952`, after the object is made and switched, **confirmed** by code): the template is looked up on the record's own type, no parent taken; without one nothing more is done and the item keeps the record it was made with.
  Else the types of its family (the template's word 38; the map at `0xAD4428` that `0x5D4AC0` builds of every `Weapon.pak` type that the lookup `0x42CA70` finds a template for, in the file's order), in their order, not 7911–7930 (reserved for the scripts' drops), of the quality 15, no set piece and of a least level (`Weapon.pak +0x94`) up to `H`, the list drawing no roll; none, and the fall-back follows without a roll; else a roll `rand() % 100` below 30 takes one: the made object is destroyed, one at `rand() % n` (no roll for one) is made in its place, not switched to the class's variant, and raised (below); else the fall-back: the maker's unused fourth argument (`rand() % 4` up to three times), `R(lo, hi)` at least 1 and the maker with the key 14.
- 1, a set piece (`0x55A8E7`–`0x55B2CB`, chosen before the object is made, after the type's choice, **confirmed** by code): a roll `rand() % 100` below 60 takes the sets whose first piece's record has the local hero's class's bit (every class's for another type), is no icon (5101–5106), has a template (by its parents, its word 38 not −1) and asks a least level up to `H`; an empty list goes to the key 2 (not to the other list); else the sets with any piece that has a template, with no class, level or icon test; the sets are those of `sets.bin` from its second record on.
  The set is drawn at `rand() % n` (no roll for one); of its pieces with a template, in their order, one that the hero does not wear is kept, and one it wears (its 19 slots' types that are set pieces) by a roll `rand() % 100` below 50, a roll each; the piece is drawn at `rand() % m` (no roll for one); none goes to the key 2.
  It is taken where its own level (`+0x99`) times `MinLevelFactor` (0.8) lies below `H`, that is `H > ⌊4ℓ/5⌋`, made in the type's place and only raised; else the key 2 with the type chosen before.
- 2 to 15: the maker (`0x5D5080`) at `R(lo, hi)`, at least 1, with the key `16 − k`.
- 16: the maker at `lo` with the key 0; 17: at `R(⌊lo/2⌋, lo)`, at least 1, with the key 0.

"At least 1" rolls twice: 1 where a first roll is below 1, else a second roll, which is not held (**hypothesis**: a macro's maximum that evaluates its roll twice); so a least of 0 can still give 0, as the key 17's `R(0, 1)` at level 1 does in one case of four.

A forced `T` that is a unique takes the key 0 and a set piece the key 1, both only raised; any other forced item keeps the key 16.
A unique or set piece of level `ℓ` is raised at every such drop (`0x55B7B9`, `0x55B997`, `0x55BBB1`) to `ℓ + n·d`, `d = ℓ/2` where that is 15 or more, else 15, `n = ⌊(max(lo, ℓ) − ℓ)/d + 0.5⌋`, by `0x5C29A0`, which for any category but 28 calls `0x5C2210` with the level and the difficulty (**confirmed** by code):

- `ℓ` is the made object's `+0x19` (`0x5BEB30` of the object, read at `0x55B7BB` and `0x55B99D`), its type's level as the load worked it out at its template's scale, not the file's `+0x99` ("The level an item asks", "The levels every reader sees"); `d` and `n` are worked on the x87 unit, `n` and the level each truncated by `_ftol`;
- the level held at the object's own `+0x19` at least (`0x5C225F`–`0x5C2266`), which is kept as `ℓ₀` for the bonuses below, and nothing done where the record's own type has no template (no parent taken);
- its flags take `0x20000000`; `V₀` is half the sum of the four kinds' least and most, the record's words summed as integers, and the four resistances (`0x5C2314`–`0x5C239A`);
- `f = SpawnWeaponMin + (SpawnWeaponMax − SpawnWeaponMin)·level·0.01`, the single float 0.01 a little below it, stored as a single float (`0x5C239C`–`0x5C23B8`): 25 + 2.5 a level;
- `r` is the budget `S·f·0.01` over `V₀`, `S` the template's scale (word 6), not stored before the division, so at the x87 unit's precision (`0x5C23CB`–`0x5C23D9`); 1 where `V₀` is not above `2⁻²³`;
- in order the four mosts (`+0x24` to `+0x2A`), the four leasts (`+0x1C` to `+0x22`), the four resistances (`+0x32` to `+0x38`), `A` (`+0x2C`) and `D` (`+0x2E`), each a signed word, become `⌊v·r + 0.5⌋` by `_ftol`, one ratio for all (`0x5C23E3`–`0x5C25B3`);
- where the new sum plus 0.5 falls short of the budget, now stored as a single float (`0x5C2632`), the shortfall rounded goes to the first kind's most that has any (the physical, fire, magic, poison) where the damage is not 0, else to the first resistance that has any; nothing is cut that passes it;
- `0x5D3AB0` then works out its own level anew from the new values (`+0x19`, at least 1);
- its difficulty's nibble is set with a factor `df` of 1.0, 1.33, 1.66, 2.0 or 2.33 (not the maker's 1.34, 1.67 and 2.34);
- each of its eight bonus slots, by its effect's record (`0x5E22B0`, `f₃` its third float and `f₅` its fifth): of no effect, of an attribute's scaling (`w & 0xFF0000`) or of `f₃` below `10⁻⁵`, `⌊v·df + 0.5⌋`; else, its steps `k = ⌊v/((ℓ₀ + 9)·f₅) + 0.5⌋` by its old level `ℓ₀`, `x = min((ℓ₁ + 9)·f₃, (ℓ₁ + 9)·k·f₅)·df` by its new `ℓ₁`, written as `⌊max(x, 1)⌋` where that is above the old value taken unsigned (a negative value never changes);
- its price anew (`0x5D5EA0`).
The key given to the maker passes through the third table of the tail of `Balance.bin` to the quality pass `0x5D2E40` (0 to 7 kept, then 9, 11, 13, 15, 18, 21, 25 and 25 for 8 to 15).
The maker's fourth argument, rolled 0 in three cases of four, else 1, 2 or 3, is not read by it.

**The dagger 1712 raised.**
The unique dagger 1712 holds on file the physical damage 23 to 35, the magic 16 to 25, `A` 50, no `D` and no resistance, and the levels 6 and 10; its own template's scale is 50.
The load works its levels out as 30 and 22 ("The level an item asks": `D` 49.5, `T = 100·49.5/50` 99, `x` 29.6).
In a forced drop (`0x559BF0`) of type 1712 with the hero as the dying creature, `lo` on bronze is the hero's level, and the raise keeps the level 30 up to the hero's level 37 (`n` 0) and takes 45 from 38 (`n` 1).
The values each step gives at two levels: `lo`, `ℓ`, the level raised to and the values before and after the raise **seen** at both, and the tooltip's level, level asked, damages and `A` at 14 (docs/re/evidence/items.md, "The sword 1712 raised by a forced drop"); `f`, the budget, `V₀`, `r` and the levels at 45 computed by the steps above:

| Step | Hero's level 14 | Hero's level 40 |
|---|---|---|
| `lo`; `ℓ`, the object's `+0x19` | 14; 30 | 40; 30 |
| `d`, `n`, the level raised to | 15, 0, 30 | 15, 1, 45 |
| `f`, the budget `S·f·0.01`, `V₀` | 100, 50, 49.5 | 137.5, 68.75, 49.5 |
| `r` | 1.0101 | 1.3889 |
| The physical least and most, the magic's | 23–35, 16–25 | 32–49, 22–35 |
| `A` | 51 | 69 |
| The level worked out anew, the level asked | 30, 22 | 45, 34 |

So the tooltip's attack of the dagger at the hero's level 14 is 51, the record's 50 times a ratio a little above 1.
The tooltip shows the object's `A` (`+0x2C`) as it is (docs/re/inventory.md §9), and the stats' recomputation adds the same word (docs/re/fight.md, "An NPC's attack, defence and damage").

### On the ground

A drop is a `cObject3D` (a `cItemBase`), drawn as its model by its type (`items.pak +0x70`, with the texture of `+0x08`, docs/02 §6.1), not a sprite.
The model has its own scale (docs/re/drawing.md, "The models' scale"): the gold piles are drawn at 0.33, a coin 4.9 units across against the Seraphim's 74 units of height, and the combat arts' `UPGRADE_*` runes at 0.5.
A death's drop leaves the creature's position at the height 0 (**confirmed** by code; **seen**: docs/re/evidence/items.md, "Drop flights starting at height 0 on low and high ground"): `0x559BF0` puts the new object at the creature's place (`0x44D7B0`, zeroing the float place `+0x7C`, `+0x80`, `+0x84`) and then asks for height 60 (`0x44D520(0, 60.0)`, `0x55C18D`–`0x55C19A`).
`0x44D520` returns at once while the object has no model yet (its `+0x14` bit 26, `0x4000000`, set by `0x44C330` at the first draw), so the 60 is never written, and `0x44DED0` (called at `0x55C268`) copies the zeroed `+0x7C`…`+0x84` into the flight's place `+0xCC`, `+0xD0`, `+0xD4`.
So the flight starts at the height 0 of the models' frame, a height in the world, not over the ground, which lies within 15 of 0 almost everywhere (the creatures' heights, docs/re/movement.md) and 28 a floor higher in a building; and its float place starts at the world's corner, which is why the test of the next cell fails at every frame (below).
A skeleton warrior's head thrown off (`0x550580`) loads its model first (the virtual `+0x28(1)` at `0x55093A`), so that its 60 is written and its flight starts 60 up at its bone's point; the hero's own drop (`0x611620`) starts 60 over the ground.
It flies (`0x44DED0`) with the velocity `(10·R(−75, 75), 10·R(−75, 75), 190)` and spins about each axis at `R(−6, 6)`.
Each frame (`0x44DFE0`, from the object's draw `0x44B230` at `0x44B2B6`, before the model's load at `0x44B2D8`; `dt` the frame's time of the timer object that `0x6413E0` answers, its `+0x0C`) its angles grow by the spin times `dt`, its `x` and `y` by a tenth of its velocity times `dt` and its height by its vertical velocity times `dt`; the velocity takes `−0.1·v` along `x` and `y` (the float at `0x890D4C`) and −290.81 along the height (`0xC39167AE`), times `dt`; and at the step's end `0x44D520(0, +0xD4)` (`0x44ED56`) puts the model at the object's world point at the flight's height, once the model is loaded.
So the flight runs only while the object is drawn (**hypothesis** for a drop off the screen in a sector of the 3 × 3, not seen); the world's time stood holds a drop in the air, where a click takes it (**seen**: docs/re/evidence/items.md, "Picking and labelling gold piles in mid-air"), so the timer is the world's, not the render thread's real time.
A drop in flight as its sector leaves the 3 × 3 is kept by the sector's exit, its `+0x14` holding none of the exit's marks (`0x4100000` below; docs/re/spawning.md, "The sectors' functions"), and stands in the air while the sector is idle.
**Seen** (docs/re/evidence/items.md, "A drop in flight as its sector left"): a gold pile 0.27 s into its flight took no step for the 8.3 s its sector stood idle, and its first step at the sector's return was a frame's from where it stood.
Where its next cell may not be walked on (`0x636890`) its `x` and `y` velocities turn back, a bounce; below the ground (`0x449950`) it lies on it with no velocity; it rests once each velocity is below 1 and it lies within 1 of the ground.
So on the ground at 0 the drop rises to `190²/(2 · 290.81)` = 62.07 at 0.653 s and is back at 0 at 1.307 s (computed); on ground higher than its first step, some 3 units at 60 frames a second, it lies on the ground at its first frame and never flies (**seen**: docs/re/evidence/items.md, "Drop flights starting at height 0 on low and high ground").
For a death's drop, the velocity along the ground turns back at every frame because the walkability test takes the flight's float offset `+0xCC`, `+0xD0` (a point near the world's corner, while the object's own world point `+0x1C`, `+0x20` stays) and fails at every frame.
The offset thus swings between its first step and 0, and the drop rises to about 64 and falls back within a unit of the body in about 1.3 to 1.6 s, resting at the angles its spin left it, except the types 5120 to 5135 (the gold piles among them) and 5375 to 5631 (the runes), which are held upright at every frame.
The treasure's items fly the same way twice as far, and the held items that `0x4E9900` throws leave the hand slower, at `(R(−100, 100), R(−100, 100), 150)`, spinning at `R(−15, 15)`.
A part thrown off (such as a skeleton warrior's head, 5100, `0x550580`) puts the object at its bone's point on the ground (`0x5FCCB0`, `0x44D520`) before its flight, so the walkability test (`0x44EC14`) passes and the part flies on and spreads (**seen**: docs/re/evidence/items.md, "Walkability checks on death drops and thrown skeleton heads").
A drop's landing plays no sound (docs/re/sound.md, "The profiles' groups against their callers").

At rest, an item lies until it is taken, wherever the hero goes: no timer takes it, and the sector's exit (`0x4954C0`, docs/re/spawning.md) destroys only objects with its marks, which a drop does not carry in a game of one player.
Of their writers, `0x5506D3` and `0x4E9C7B` set `+0x14` bit `0x10000000` only in a network game (`0x182EBEC`), and the others are `CreateObj`'s in an `Enter` (`0x485022`), the scripts' (`0x48877D`, `0x4A9EDE`), and `0x5FB695` by its caller's argument (**confirmed** by code except `0x5FB695`'s callers).
**Seen**: docs/re/evidence/items.md, "Dropped items persisting across sector exit and 25 minutes".

Holding Alt (`GetAsyncKeyState` of `VK_MENU`, the world view's flag `0x4000`) shows a label over each item in view (`0x627180`): its name, or for gold the amount and a word, laid out by a label layout so that labels do not overlap (`cLabelLayout`, up to 1,024), on a dark translucent panel (`0xCF303030`), in a colour that the item gives (its query 2, `0x5C13C0`; docs/re/interface.md, "The labels on Alt"), and the label under the cursor highlighted.
**Seen** in the original: items' labels under Alt take font 1's `tmHeight` of 20 pixels high (`0x651780`) and stack with at least 22 pixels between tops (`0, −22, +22, −46, +46` at one spot, left edges together; gold as amount and name; docs/re/evidence/interface.md, "Font glyph UV insets and overhead label height").

A creature takes an item off the ground as "Picking up" below tells (`cCreature::pickupItem`, `0x558080`).

### The glitter

- The objects' draw (`0x44B230`) calls the glitter, `sdk_GLOW` (`0x408B70`), for an object of `+0x14` bit `0x80000`, or for one whose type has the bit 19 of its `items.pak` record's first word (`0x428460`; the byte `+0x02` bit 3) that no creature holds or wears (the draw's holder none; **confirmed** by code).
  An item glitters through its flight too (**seen**).
  Bit 19 is set in `items.pak` for every type of the item categories (all of the weapons 5, the armour 6, the rings 8, the potions 9, the shields 13, the books 16, the helmets to the arms 17 to 24 and the cannons 33, all but 8 of the category 15, the gold and the other items, and all but one of the runes 28), and for none of the statics, the creatures, the containers, the doors and the effects.
  Every item lying on the ground thus glitters.
  Bit `0x80000` of `+0x14` is set on creatures alone, marking a talk under the dialogues' icon (**confirmed** by code; docs/re/netscript.md, "The icons over the creatures": `CreateNPC`, `SetNPCState`, `Dialog`, `SetGroupState`, the traders' tags and the scripts' hires, and the stables' horses at `0x5383E3` and `0x6BE5C8`).
  No creature reaches the glitter: the draw takes its creatures' branch for a type of the categories 2, 3 and `0x20` (`0x426610`), which draws the model and its auras with no glitter.
  So the items of the bit 19 glitter and no other object does.
- The glitter stands about the object's point and its offset (`+0xD8` to `+0xE0` plus `+0xE4` to `+0xEC`), halved into the models' space (`0x890670`, 0.5), and its time runs from the game's clock in milliseconds plus a hundred times the object's id, at 0.0005 a millisecond, so that no two objects glitter in step.
- It draws 3, 5 or 8 sparks by `DETAILLEVEL` 0, 1 or 2 (2 in the installation's `Settings.cfg`).
  Each spark `i` from 1 moves about the point by the sines of a table of sixteen numbers `a` (`0x8E808C`: 1.3452, 6.6458, 4.6646, 2.7472, 6.4337, 4.5351, 1.7371, 0.9962, 2.5993, 3.9645, 2.3992, 1.7379, 2.8925, 0.0085, 6.7786, 5.5555, taken by index modulo 16), each axis 5 times a sine `sin(t·a[p] + a[q])` times one more than a second `sin(t·a[r] + a[s])`, so within 10 of the point in the models' space: across, `(p, q, r, s)` is `(i − 6, i − 7, i − 5, i)`; along, `(i + 7, i − 8, i + 5, i + 1)`; up, `(i + 4, i + 6, i + 2, i + 3)`.
- Each spark is two camera-facing squares, added to the frame: `PARTICLE_SPARK04` 8 across, in a full hue of the value 250 at the fraction of `a[i + 4] − t` round the wheel (a turn in two seconds; `0x642420`: from blue through cyan, green, yellow, red and magenta), and over it `PARTICLE_SPARK07` of the grey `0xBBBBBB`, its half side 2 plus the first sine of its height, from 1 to 3.
  **Seen**: the sparks of several colours at once, white at their hearts, wandering about the items and fading as they shrink.

### The scripts' drops

`SetDrop` (record type 137, the walker's handler `0x4AFFF0`) sets for a creature type the drop of an item type with a chance in per cent, into a list of `{creature, item, chance}` at the quests' manager `+0x762C`: the two types in either order, a chance 0 removing the creature's entry and another replacing its chance (and its item, both types given).
The trees hold 1,204 such records (docs/02 §7.3): mostly quest items of category 15 and potions or bottles of category 9, at 50 to 100 %, and 602 of chance 0.
A creature of a listed type drops the item in that per cent of the calls of its drop, in place of the call's random drops.
Picking up an item counts it for the quests that collect it (`0x4AAAE0`: a list at `+0x7620`, whose creature types are read through the drops' list as their items), finishing the quest at its count.

### Other drops

- The treasure `0x5516B0` (a chance `p` per mille, a quality range, a jitter) drops eight gold piles (each a forced drop of 5133) and two rolls of an item, each in `p` ‰ (halved after an item, doubled after none, the quality range halved each roll, at least 1).
  Each item picks a category of a pool of 19 (weapons five of them, rings and amulets two each, the armour pieces, shields and wings one each) and a type by `0x5C7FA0` (the level test left out in two cases of three, the hero's class in one case of two, the quality at most `hi`).
  It is made at `L` plus `R(0, jitter)` with the maker's own key `R(lo, hi)`, and thrown with `10·R(−150, 150)` along `x` and `y`.
- A hit by a creature with the effect 856 (in the strike's resolution `0x56B130`, at `0x56F679`): in `rand() % 101` below its value (10 times the difficulty's factor more when its counts at `+0x4F8` hold more than four at the entry 30) the struck creature drops a gold pile (5132 in a case of two, else 5133 in a case of two, else 5134 or 5135) of the gold drop's amount at the creature's level, held at most at the strike's damage and at the creature's health before the hit (`0x549460`; docs/re/fight.md, "The rare effects").
- A quest's reward (`0x4AC940`) gives gold, experience and items by its flags, and after a count of finished quests at the hero's `+0x2CD` passes `R(1, 56)` a piece of a set not 33 to 38 through the drop (docs/re/netscript.md, "The rewards: `AddExp`, `AddGold` and `Gewinn`").

## Picking up

Status: **confirmed** by code unless marked otherwise.

### The click

- The world view's mouse handler `0x6172C0` takes a press of the left button and picks the object under the cursor with `0x626C50`.
  It looks among the rectangles the view drew this frame, entries of 28 bytes at the view's `+0x96B24`, and the pick gives up beyond 1,000 of them.
- Each object in a rectangle that holds the cursor answers its pick class, its virtual query 1:
  - an item (`cItemBase`, `0x5C70C0`, inherited by `cSpecial3D` for category 15) answers 2;
  - a living creature hostile to the local hero answers 0, any other creature 3 (`0x55D260`);
  - another 3D object answers 3 (`0x450930`).
- The classes are tried in the order 0, 1, 2, 3, or 2, 1, 0, 3 while Alt is held (the two tables at `0x95F934`).
  Within the first class that has a rectangle under the cursor, the rectangle whose centre lies nearest the cursor wins.
  So a hostile creature under the cursor wins over an item unless Alt is held, the key that also shows the items' labels.
- With Alt held and nothing picked, the last label's rectangle under the cursor is taken (`0x6270A0`; docs/re/cursor.md, docs/re/interface.md).
- With an object under the cursor, the handler sends the sound manager the event `(9, 0x5C)` with the object's type (`0x6770E0`, `0x67A7A0`), by which a hireling or a named companion clicked says one of its click lines (docs/re/sound.md, "The sources").
- When the cursor holds nothing (`0x655560`) and Shift is not held, an object that is not a creature (an item or signpost among them) gives the hero the event 7, with the object's id and the click's world point; with Shift held, a click on any non-creature object sends nothing.
- While the cursor holds an item, a click on the ground with nothing under the cursor calls `0x611E20` with the hero's position and the point, `cEngine::dropItem`, which drops the held item beside the hero (docs/re/inventory.md, §6).
- Holding the button (`0x60F130`, at every tick) repeats only a walk to the point under the cursor, at every tick once 0.4 s have elapsed (docs/re/movement.md), and sends no event 7.
- The event 7 takes the AI's state 1 (`0x53A170`) with the object as its target `+0x104` (docs/re/fight.md, "Doors in the way").
- An item still in flight is picked where it is drawn, as are the labels (`0x627180` walks the same rectangles), and nothing on the way asks after the flight (`+0x14` bit `0x100000`).
  **Seen**: docs/re/evidence/items.md, "Picking and labelling gold piles in mid-air".

### The walk

- In the state 1's sub-state 0, the target's category (`items.pak +0x2E`, `0x426220`) chooses the branch: every category but 2 and 3 (the creatures), 4 (the chests) and 10 (the doors) takes the items' branch.
- An item already out of the world (`+0x14` bit 1), or lying at a world point whose x or y is 0, ends the order (`0x54E6D0`, the idle).
- The signposts 4993 to 4999 (`0x43F6C0`, category 15 `cSpecial3D`) match in sub-state 0 (`0x53B340`–`0x53B48B`) before both the pickable-item test (`0x427920`) and the mounted-dismount check (`+0x200` bit 4, mask `0x04`, at `0x53B4A3`).
  The creature starts the walk action (`+0x150` 1, `+0x152` 0) to `(target.x + 25, target.y + 25)` with stop distance 50 (`+0x176`) on the target's floor `+0x24`, or under a building footprint (`0x635240`) on the active floor of the building's trigger (`0x6354D0`, `0x635E50`, `0x634150`, `0x416570`), and enters sub-state 8.
  In sub-state 8 (`0x53C6B2`–`0x53C80F`), if the target is missing (`0x5FE000` returns 0) it aborts to idle (`0x54E6D0`), and otherwise it waits until the walk finishes (`+0x150` 0 and `+0x241` 0).
  Once stopped it performs no distance check, no line-of-sight check, no facing turn and no pick-up clip, looks up the signpost's `"Take:"` binding (`0x4A71F0`), and calls the function after `"Take:"` (`0x46BF40`) with the hero as the script's object.
  Sub-state 8 never clears `+0xFC` or `+0xFE` itself, relying on the callback's `Popup` (`0x4A7760` → `0x54CBB0`) to switch the hero into talk state (`+0xFC` 10, `+0xFE` 5).
  **Seen**: docs/re/evidence/items.md, "Bounty board 4998 hover and click beside Richford".
- A type that cannot be picked up is only walked to.
  A type may be picked up (`0x427920`) of the categories 5 to 9, 13 to 25, 28, 29 or 33, its record's first word without bit 22; the table's eight types with bit 22 are the signposts and `windstrauch.grn`, all of the category 15 (in `items.pak`).
- For an item it may pick up, the creature walks (`+0x150` 1) to the item's world point plus 25 along both x and y (`+0x158`, `+0x15C`), stopping within 50 (`+0x176`), and takes the sub-state 3.
  It walks on the item's layer (`+0x24`, `0x53B5FB`–`0x53B600`), unless the item's cell lies under a building's footprint (`0x635240`, ground flag `+0x1E` bit `0x01`, at `0x53B57C`).
  Under a building, it resolves the building's static record (`0x6354D0`, `0x635E50`), its trigger at `+0x27` (`0x634150`), and the lowest set bit (0–15, 0 if none) of that trigger's state `+0x0A` (`0x416570`, `0x53B585`–`0x53B5DF`, **confirmed**), walking on the building's currently active floor (docs/re/movement.md, "Changing layers").
- While mounted (`+0x200` bit 4, mask `0x04`, tested at `0x53B4A3`, **confirmed** by code), `PICKUPANIM` (`0x81A690`) selects between dismounting to pick up and taking from horseback:
  - With `PICKUPANIM` on, `0x53B4BA`–`0x53B4F1` saves the item in `+0x138` with `+0x13C` 1234 and replaces `+0x104` with the mount (`+0x1EC`).
    On the next tick, state 1's mount check enters sub-state 5 to dismount where the horse stands, or drops to idle (`0x53B9AC`) if the horse is still moving (`+0x150` non-zero at `0x53ACE9`).
    At the dismount's end (`0x53DEC9`–`0x53DF05`), it swaps `+0x104` back to the item and `+0x138` to the mount, returning to sub-state 0 to walk on foot and pick up the item.
    At the pick-up clip's end (`0x53CF1D`–`0x53CF55`), it puts the mount back in `+0x104`, clears `+0x138` and `+0x13C`, and returns to state 1 sub-state 0 to remount.
  - With `PICKUPANIM` off, `0x53B4B8` skips dismounting: the horse walks to the item (`0x53B4F2`), sub-state 3 waits until the horse stops (`0x53C829`–`0x53C865`), and the hero takes the item from horseback without a pick-up clip.

### The take

- In the sub-state 3, once the creature stands (`+0x150` 0, `+0x241` 0), it takes the item if the item lies within its reach, else the order ends (the idle) without it:
  - the reach is 100 for an id up to 16 (the heroes) and 200 for a higher one;
  - the distance is the straight distance between the two world points, its integer square root rounded to the nearest (`0x53C8E5`–`0x53C915`), 32,000 beyond ±32,000 along an axis (`0x53C8C7`–`0x53C8E3`);
  - an item is within the reach where that whole distance is not above it (`0x53C91F`–`0x53C934`), so within 100 up to a squared distance of 10,100, about 100.5;
  - a hero also needs a straight line of walkable cells to the item (`0x4FCC80`).
  The walk stops at most 50 + 25·√2, about 85, from the item, so a walk that reaches its point ends within a hero's reach.
- A creature without `+0x200` bit 6 (**confirmed**: marks a player's hero, docs/re/motions.md, "The fight stance") takes the item at once, with no clip: it leaves the world (`0x5FC8B0`) for the slot its type gives (`0x54ACC0`, `sdk_EQUIP`; `0x53C990`–`0x53C99C`, `0x53CD39`–`0x53CD89`), without `0x558080` and so without a line over it.
- A hero turns to the item (`0x44DD90`) and orders the motion 172, which the motions' names call `MOTION_PICKUP`, with the sub-mode `+0x152` `0x65` and the target `+0x184` (`0x53CC74`), and `+0x221` 0.3 over the product of the attack speed (`0x584FE0`) and `+0x2C9` in hundredths (**hypothesis**: as for the strikes, docs/re/fight.md, the time before the clip's end at which a next clip starts).
  The standing action plays the ordered slot `+0x154` at the attack speed times `+0x2C9` (a player's hero's 1.0 always, an effect 15 on it included: docs/re/arts.md, "The spells' lock and their objects' tables") times 0.01, times 1.8 where the slot is 172 and 1.0 for any other (`0x544BCC`).
  **Seen**: docs/re/evidence/items.md, "The pick-up clip's blend, rate and take time".
  It plays it only while the setting `PICKUPANIM` holds (`0x81A690`, read from the configuration, on by default); else there is no clip.
- `cCreature::pickupItem` (`0x558080`, called at `0x53CEB0`) takes the item once half the clip has played, or at once without a clip or where the clip's times are not sane (longer than 10 s, or negative); an item of `+0x14` bit `0x10`, `0x1000` or 1 is not taken.
- The order ends (the AI's state 0) as the clip ends; a target kept at `+0x138`, with `+0x13C` 1234, then becomes the state 1's next target.
- In a network game (`0x182EBEC` set; **hypothesis** for the meaning) the hero checks for room before the clip, as below, and without room the item jumps (`0x5592B0`); the local player sends the network event `0x141` with the item, and at the clip's half the item only leaves the world, waiting for the server's answer.

### What becomes of the item (`0x558080`)

- It refuses an item that is gone, of `+0x14` bit `0x10`, or whose type has bit 22 (`0x43F650`) or is 0; else it clears the item's bit `0x20` of `+0x14` ("vanishing") and logs the pick-up; no code sets that bit on an item, `DelNPC` alone setting it on a creature in an art's action (docs/re/cursor.md, "The chooser's tests, in order (`0x611E70`)").
- An item object first takes the picking creature's type's variant of its type (`0x5C7370`, "switchItem", `0x43CA20`: the class's variant of the type, docs/re/inventory.md, "Who may use an item"), which is none for a hero, a type below 32 (above, and docs/re/equipment.md, "The item's model").
- The creatures of an id below 32 each have an inventory entry of `0x1180` bytes (`0x5DEBC0`, `0x5DEC90`; a log calls it `cInventoryEntry`), whose grid is `+0x115C` cells wide and `+0x115E` high.
- Every branch that takes the item for a hero runs a script named by the item where that name begins with `Take:`: the rest of the name is the function, called with the taker (`0x4A71F0`, `0x46BF40`).
- The branches, in this order:
  1. **A quest's item** (`0x4AAAE0` non-zero, unless `+0x14` bit `0x4000` is set) goes into the entry's list of the main quest's items (`0x5D8280`, pairs of a type and a key); a type the list holds already is only logged, and the item is destroyed either way (`sdk_DESTROY`), with the sound event `(9, 0x81)` and no line; a creature without an entry does not take it.
  2. Else the item takes `+0x14` bit `0x4000`, so that it counts once, and **the element stones** and **an item of `+0x14` bit `0x800`** (a quest's item, docs/re/netscript.md, "The log's quest items") go the same way into that list (`0x5590D3`), with a line before it (docs/re/ai.md, "The lines' senders").
     The element stones are the ten `Elementstein01.grn` types 6008 to 6017 (`0x428680`: the first word's bit 24 with `+0x61`, `+0x62` or `+0x1C` set).
  3. Every other item goes on to the branches below.
  4. **Gold**, the four piles 5132 to 5135 (`0x43AF50`, the table at `0x949920`): the pile's amount (the item's query 3) is added to the creature's gold (`0x57FD80`) and the pile is destroyed, with no room needed; then its line, the pile's amount over the picker (docs/re/ai.md, "The lines' senders").
     The gold is the word `+0x46` of the stats (the creature's `+0x3EE`), held below `0x7FFFFFFF`.
     The handler `0x57FD80` (a `__thiscall` on the stats with the amount, less than 0 too) first runs the integrity test `0x590730` for the local hero and, when it fails, kills the hero for good instead (its health 0, the action 6, the global `0x182EE50` set): a gold written into the word directly fails it at its next change (**seen**: the hero left at 1 gold, never rising).
  5. **Into a hand or a slot**, for a creature of a hero's type (`0x426650`) that can use the item (`0x54ABE0`) and whose `+0x200` lacks `0x600000`: a weapon (category 5) into the hand its type gives (`0x54ACC0`) where both hands (`+0x1D4`, `+0x1D8`) are empty; any other item into the first of the slots 0 to 18 that its class has (`0x43F3B0`), that holds nothing or a cosmetic model (`0x426550`; the slots at `+0x1A4`), and that it fits (`0x43EFC0`; the slots' categories in docs/re/equipment.md, the torches 5632 and 5633 only the slot 12); it is equipped there (`sdk_EQUIP`), with its line and then the sound event `(9, 5)` and the item's category.
     `0x54ACC0` gives the torches 5632 and 5633 the slot 12, the left hand, before any other test, whatever their kind (**confirmed** by code).
     The slots that a class has (`0x43F3B0`) name neither hand nor the horse's slot (12, 13, 18) for any class (**confirmed** by code), so a shield, or any item but a weapon, never goes into a hand by this branch and goes on to the next.
     **Seen**: the shields 1200 and 3096 taken up, the hands empty for the first and the inventory's page closed, went into no hand and left the ground, so into the grid.
     A weapon with a hand already holding an item goes on the same way (**seen**: the Gladiator's second sword, taken up with his sword in the right hand, into the grid).
     The hand's item goes into the selected weapon set's half: `sdk_EQUIP` (`0x555E00`) writes the creature's slot alone and sends it the event `0x107` with the slot.
     The set follows the hands through the bar's draw, not through that event (`0x55860A` calls `sdk_EQUIP`, then in the same frame `0x5D8730` runs from the sets' draw `0x6E29E0` at `0x6E308C` and `0x6E30F6`, with no other writer; **confirmed** and **seen**, docs/re/inventory.md §5), so it goes into the set selected as it is taken.
     **Seen**: a sword 1711 picked up into an empty set went into the slot 13 and showed in the set's slot of the bar, a bow 1732 picked up in an empty set 2 went into the slot 12, and each came back into its hand as its set was chosen again after the other.
  6. **Onto the cursor**, for the local player whose entry has `+0x1162` bit 3 (`0x5D9060`: the inventory's items' page shown, docs/re/inventory.md, "The entry") while the cursor holds nothing (`cMouse +0x68`, `0x655550`): the item goes onto the cursor (`0x655580`, drawn 32 pixels up and to the left), with its line and then the sound event `(9, 0x80)`.
  7. With bit `0x1000` of the global `0x182EE3C`, `0x557D60` uses or equips the item at once (a debugging flag, docs/re/arts.md, "The runes").
  8. **The category 14** goes into the entry's list of 256 types at `+0xD5C` (`0x5DB030`) after its line and is destroyed, with the sound event `(9, 0x82)`; a creature without an entry does not take it; no type of the table is of the category 14.
  9. **Into the inventory's grid**: the item's size in cells (`0x428D60`) is looked for in the grid (`0x5DABA0`), column by column from the left, each from the top, at the first place where it fits; the item clears `+0x14` bit `0x100000`, the scripts hear of it (`0x471790` with the code 2), and it leaves the world for that place (`0x5D9F00`), with the sound event `(9, 0x80)`.
     Then comes its line, where the object is still an item (`0x558FA3`–`0x558FC4`).
  10. **Without room**, or for a creature without an entry: the sound event `(8, 3)` with the item's type, the hero's `CANTCARRYMORE` line (docs/re/sound.md, "About items"), then `0x5592B0`, and no line over it.
- Neither `cCreature::pickupItem` (`0x558080`) nor the automatic pick-up (`0x4EC560`, which calls `0x558080` at `0x4ECF69` and `0x4ED095`) pushes item names to `UI_WND_TEXTLINES` (**confirmed** by code).
  Branches 2, 4, 5, 6, 8 and 9 send only a rising line over the picker (`cEvent_engine` kind 6), and branch 10 sends none.
  Only branch 1's `SetOnCollect` (`0x4AAAE0` at `0x4AAD3F`, `0x4AADB6` and `0x4AAFF4`) posts `cEvent_engine` kind `0xB` for the collect count or text `0x44EB` (17643), with no rising line.
- So a creature without an inventory entry (an id of 32 and above) takes gold, and an item into a hand or a slot where it is of the heroes' class and may use it; any other item goes the way of no room, but one of the category 14 or for the list, which stays where it lies.
- So in a game of one player the hero walks to the item and plays the clip even with the inventory full: the room is looked for only at the take (**seen**: docs/re/evidence/items.md, "A refused pick-up jumping four times in one clip").

### Without room (`0x5592B0`)

- The item stays in the world and jumps where it lies: it is put on the ground, then raised 40 to 70 above it (`rand()/32767·30 + 40`, cut to an integer), and flies by `0x44DED0` with a velocity of 0 along the ground and 100 upward, spinning at `R(−6, 6)` about each axis, with bit `0x8000000` at `+0xB0`; in a network game the network event `0x147` goes to the server too.
- **Seen**: a clicked pick-up refused for room calls `0x558080` (from `0x53CEB5`) and restarts `0x5592B0` roughly four times (about 0.1 s apart) during one pick-up clip until the clip ends (docs/re/evidence/items.md, "A refused pick-up jumping four times in one clip").
  **Hypothesis**: the standing action (`0x53CE84`–`0x53CEB5`) re-runs the take from the clip's half while the item stays in the world.

### The automatic pick-up (the AI's state 12)

- `cCreature::pickupItem` is also called from the AI's state 12 (`0x4EC560`, at `0x4ECF69` and `0x4ED095`) and from `0x536A3B`.
- `0x536A3B` is the creatures' event `0x20C` (`0x5311DB`–`0x5311E9`, its table at `0x536DE4`), which the network's packet `0x143` sends a creature with an item (`0x7DF0CB`): a creature with an inventory entry whose grid does not hold that item already (`0x5DA710`) takes it.
- Without a target, the state 12 searches square rings of cells about the creature, out to 19 cells, for the first item that may be picked up, passes the filter `0x4EC330`, and fits the inventory, is gold, or is of a type of the list at `0xAB45A0` (entries of 76 bytes, not read); the creature then walks to the item's point, stopping within 20.
  At the clip's half it takes every such item on the 3 × 3 cells about itself, and as the clip ends it searches again; finding nothing it goes idle.
  The clip plays for a creature of the heroes' class (`0x426650`) or in a network game; another, `PICKUPANIM` on and not riding, takes its target at once into the slot its type gives (`0x4ECC83`–`0x4ECCEF`, `sdk_EQUIP`), without `0x558080` and so without a line.
- The taskbar's Collect button is the hero's way into the state 12 (**confirmed** by code).
  Its command (`0x6E5BB7`, built with the bar) sends the local hero (`0x7D84A0`'s `+0x14`) the creature event `0x113`.
  The creature's receive (`0x52E590`, the seventh entry of `cCreature`'s table) takes the events `0x110` to `0x201` through the tables `0x536CF0` and `0x536CCC`, and sends `0x113` to `0x530C9F`: nothing in a network game (`0x182EBEC`), nor while the AI's state (`+0xFC`, read at `0x52E62B`) is 4, 6, 8, 10 or 11, or the action (`+0x150`) is 7.
  Else it lets the button up 150 ms later (below, "The Collect button"), and the hero takes the state 12 (`0x4EC560`), sub-state 0, with no target (`+0x104` 0).
  The sub-state 0 walks the rings of the radius 0 to 19 about the hero's cell, each ring by its rows from its least y to its greatest and in a row from the least x, on the hero's layer (its horse's while it rides), and takes the first object of a cell's chain that may be picked up (`0x427920`), passes the filter (`PICKUPAUTO`, 0 in the installation's `Settings.cfg`: every item) and fits the backpack (`0x5DABA0` with its size `0x428D60`), or is gold (`0x43AF50`), or of the list at `0xAB45A0`; the hero walks to its point, stopping within 20 (`+0x176`), then takes the sub-state 3; nothing found, it goes idle (`0x54E6D0(1, 0)`).
  On foot, sub-state 3 waits until standing and plays `MOTION_PICKUP` (action sub-mode `0x65`), taking every pickable, passing item on the 3 × 3 cells about the hero (`cCreature::pickupItem`, `0x558080`) once a clip (`+0x134`) at the clip's half or at once without `PICKUPANIM`.
  Finding nothing there it goes idle; otherwise, 0.2 s before the clip's end it returns to sub-state 0 and searches again.
  It takes them in one pass, each sending its line at once (docs/re/ai.md, "The lines' senders").
- **While mounted** (**confirmed** by code):
  - Without a target (`+0x104` 0, Collect button or key A), state 12 jumps straight to the ring search at `0x4EC87B` and never dismounts.
    In sub-state 3, a mounted creature (`+0x14` bit 2 and `+0x1EC` non-zero) waits for its mount to stop (`+0x150` 0, `0x4ECBFE`–`0x4ECC3E`) and skips `MOTION_PICKUP` (slot 172) at `0x4ECC71`–`0x4ECC77` regardless of `PICKUPANIM`.
    Because no pick-up clip is ordered, `0x4ECE69`–`0x4ECE78` falls straight into the 3 × 3 sweep from horseback, and `0x4ED02F`–`0x4ED03E` resets to sub-state 0 so it searches again on the next tick.
  - Only the targeted branch (`+0x104` non-zero, handed on from state 13 at `0x4EAB07`) reaches the dismount and remount path (`0x4EC71A`–`0x4EC745`, `0x4EDAB9`–`0x4EDAF5`, `0x4ED0C7`–`0x4ED103`), which dismounts unconditionally regardless of `PICKUPANIM` and remounts after the take.
- **The Collect button** (**confirmed** by code and **seen**; docs/re/evidence/items.md, "The Collect button's pressed image"):
  - A toggle as the bar's other buttons (docs/re/interface.md, "The buttons"): a press sets its flag `0x10`, which draws its image 135 in place of 134, and runs its first command, the hero's event `0x113`; a press with the flag set clears it and runs its second command, of which Collect has none (`0x6E5C87`–`0x6E5D29`).
  - The hero's receive of the event, where it does not refuse it (above), sends the interface's message `0x12` of the flag `0x10` to `UI_TB_COLLECT` (a `cEventUI2`, `0x553210`) through the kernel with the mode 1 and the delay 150 (`sdk_SACRED_KERNEL_RECV`, `0x8092F0`, called at `0x530D27`).
  - The delay is in milliseconds of the real clock: the kernel queues the message due at the frame's clock (`0xCD7A58`, the seconds of the performance counter, written by `0x641520`) plus the delay times 0.001 (`0x80949A`–`0x8094B0`).
  - The kernel's update (`0x809170`) hands each queued event whose due time the clock has passed to its first listener, the interface (`0x809253`–`0x80926F`), whose controls' receive takes the flag out (`0x731CE0`), the image 134 drawn again.
  - That update runs on the world's tick alone (`0x60F130`, every 0.1 to 0.133 s at 60 frames a second; docs/re/ai.md, "The world's tick"), and the mouse's press reaches the button among a tick's deliveries too (**seen**; docs/re/evidence/items.md, "The Collect button's pressed image").
  - So the image 135 shows from the frame after the press's tick to the first tick at least 150 ms after it, the second tick at 60 frames a second; **seen**: 199 to 266 ms from the press to the message (docs/re/evidence/items.md, "The Collect button's pressed image").
  - Where the hero refuses the event (a network game, the AI's state 4, 6, 8, 10 or 11, the action 7) no message goes, and the button stays down until its next press lets it up, which sends the hero nothing; the press after it sends the event again (**seen** in the AI's state 4: down 3.1 s, until the next press; docs/re/evidence/items.md, "The Collect button's pressed image").
  - The key A sends the hero the same event from the engine's receive (`0x618090`, at `0x618BA1`), the button untouched: its image does not change, and the hero's message 150 ms on lets up a button that a refused press left down (**seen**; docs/re/evidence/items.md, "The Collect button's pressed image").
- Neither sub-state asks whether an item still flies, nor does `0x558080`, which refuses only an item of `+0x14` bit `0x10`, a type of bit 22 or the type 0 (**confirmed** by code).
  The flight (`0x44DED0`) sets the item's `+0x14` bit `0x100000` and clears `0x800000` and `0x200`, and the backpack's branch of `0x558080` clears `0x100000` as it takes the item.
  So the collecting finds the items that a death, a chest or a stash has just thrown, the hero starting its pick-up while they are in the air, and takes those still in flight at the clip's half out of the air.
- The filter `0x4EC330` reads the setting `PICKUPAUTO` (`0x81A4E0`): the element stones, the items of `+0x14` bit `0x800` and the types of the list at `0xAB45A0` always pass; with 1, gold and the runes (category 28) pass, of the potions (category 9) only the bottles 3999 and 5058 and the large potions 5137 to 5141, and the other items by a bar of quality that rises with the creature's `+0x3FE` at 10, 25 and 35, read from the item's magic record (`0x5BEB30`: the bits 16 to 19 of its `+0x04`, its bytes `+0x0C` to `+0x0E`); with 2 only gold; with any other value everything.
  With 1 (**confirmed**), an item of a magic record passes below the level 10 with a quality above 6 or a first socket, below 25 above 9 or two sockets, below 35 above 11 or two of which one above bronze, else above 12 or three of which the first or the second above silver.
  The element stones are the types 6008 to 6017 (`0x428680`), and gold the piles 5132 to 5135 (`0x43AF50`, the list at `0x949920`).
- The state 12 (`+0xFC`) is taken at `0x548010` and at `0x4EAB07`: at `0x548010` an idle creature takes it without a target in one case of four, with `0x182EE3C` bit `0x1000` set and `0xAD3CE4` above 250; at `0x4EAB07` the state 13 hands its target on to it; the hero's own way into it is the Collect button's event, above.

## The bonus effects that the code reads

Status: **confirmed** by code unless marked otherwise.

- The recomputation's switch over 801 to 869 (`0x57A5AC`) sets the stats' `+0x2B7` bit `0x40` for twenty effects: 840 to 843, 846, 852 to 859, 861 to 863, 865 to 867 and 869; its default case (`0x57AC6E`) takes only the arts (below 200, from 1000) and the skills (600 to 798).
- The one getter of these effects, `0x570ED0(effect, opponent)`, sums an effect's values grown by their attribute (`0x568C40` on the holder's stats) over the slots 0 to 18 and their sockets, by the opponent's class, and answers 0 while the bit is clear.
  With an opponent its test of a slot's class is the attack record's, the side, `0x80` and `0x81` ("The slots against a class of opponents (`0x568D70`)" above), with no test of the slot's hero type (`0x568B30` is not asked), and with none every slot counts (**confirmed** by code); its 21 callers ask 840, 841, 842, 843, 846, 852, 853, 855, 856, 858, 859, 861, 862, 863, 865, 866, 867 and 868.
- 854 sets the bit and nothing reads it: its one writer (`0x5D07F0`) lies in code that nothing calls (`0x5C16B0`), and the seven fixed records that carry it (1786, 1793, 1878, 2010, 4093, 5564, 5620) show no line of it (`0x5C4450`).
- 821 to 839 and 870 to 998 are on no record and in no template, and 869 sets the bit with no reader.
- 868 (the alchemy, `UI_RARE_ALCHEMIE`) is read at a kill (`0x5346BE`) through the getter, but sets no bit itself, so it works only while the wearer wears one of the twenty; the records 7630, 7631, 7640 and 7776 carry it alone.
- 842 raises the strike's damage by `⌊⌊D·v·0.01⌋·Painkiller·0.01⌋` and takes as much from its wearer's own health, keeping at least 1 (`0x5706F8`–`0x5707F1`; docs/re/fight.md, "The rare effects", for its truncations).
- 845 (`845_Konzentration`) is a case of the switch (`0x57A9E3`, its byte table `0x57D5F4` at 44, **confirmed**): for each qualifying slot in turn, its value grown by its attribute and truncated (`0x57AA29`) is handed to `0x581F80(index, v, 0, 1)` on every entry of the stats' arts of the second table (`WeaponArts`) except 1019, leaving paired forms and spells untouched.
  `0x581F80` (`0x582011`–`0x582035`) masks `v` to unsigned 16-bit (`v & 0xFFFF`) and refuses the update whenever `bonus + (v & 0xFFFF) > 255`: any negative `v` is refused (never subtracting from earlier slots), and when multiple slots exceed 255 in total, earlier slots stick while each overflowing slot is refused.
  **Seen**: the shipped Dwarf's helmet of 845 at 1 gives each of his weapon arts +1, and 1080 +2 with its set's.
- 848 (`848_Agilitat`, `0x57AB3C`) adds a hundredth of its value to `A`'s multiplier (`+0xE6`) and to `D`'s (`+0xEA`), as 809 and 810 together add it; **seen**: the Dwarf's ring of 848 at 6 takes his `A` to 142.5 times 1.69 and his `D` to 169.6 times 1.06, the statistics window's 240 and 179.
- 857, the open wounds: the struck creature's own items, not the attacker's ("The chance of open wounds" below).
- 855 (`0x357`), whose line, the text 1150, speaks of flying opponents, is read once (`0x4E2618`), on the target of a swooping flyer's pass, where it sets the flyer down and may cage it (**confirmed** by code; docs/re/ai.md, "The flyers").
  In a game of one player the Vampiress's bats swoop at her foes and the flight lizards, the gargoyles and the harpies of the mark 2 at the hero (**confirmed** by code and **seen**; docs/re/ai.md, "The flyers"), so the hero's 855 sets those down and may cage them.
- 841 is the life leech, read at the end of the strike's resolution (`0x5708D3`–`0x570A80`): unless the hit is of the kind `0x11`, the attacker's value `v`, times 0.8, 0.7, 0.6 or 0.5 from silver to niobium, takes back `min(D, H)·v/100` of the strike's damage `D` against the defender's health `H`, times `Leechfactor/(d + 1300)` at the distance `d` (both 1300, `LeechWithDist` 1; 0 below 0.01), its health raised at most to its most (docs/re/fight.md, "The rare effects"); the sets' leech takes the same factors (`0x570146`–`0x570663`), in a block that never heals (docs/re/sets.md §4).
- The cosmetic default items (the hair, the cowl, the goggles, the Gladiator's belt 4054): the slot's getter `0x556F50` answers no item for a type that passes `0x426550`, so the equipment window shows the slot's own text and no tooltip; a fixed item derived from one inherits the flag (**hypothesis**: the belt 2151, derived from 4054, would count for nothing worn, its slot looking empty).

## Open

The words 43, 46 and 49; the object's creation and the copy of a fixed item; the thread that runs the scripts.
Of the drops: what the network events of a drop carry; what took the two items lying under the thieves' fight at the Seraphim's start ("On the ground"); whether any NPC wears 857 or 868, and whether 2151 or 3016 reach the player.
Of the picking up: the state 13 (`0x4EA890`), which hands its target to the state 12 at `0x4EAB07`; the list at `0xAB45A0`, the order of a cell's chain, and what the state 12 does where its walk cannot reach the item; who receives the packet `0x143`; `0x43F3B0`'s classes by type.
Also open in picking up: the item's `+0x14` bit `0x1000`, the creature's `+0x241`, and the network events `0x141`, `0x145` and `0x147` and the server's answer.

## Defects the community reports

The reports themselves are **community-reported** (the changelog of Sacred ReBorn, SacredWiki), checked against GOG 2.28's files and client; items are named by their records and sets by their numbers.

The item record, the item's `+0x118`, as far as these checks need it, **confirmed** by code (`0x5D5080`, `0x5BEB30`, `0x5D0600`, `0x568D70`, `0x42BF40`); a `Weapon.pak` record's `+0x80…+0x101` holds one in the same layout, and every fixed item's bonus slots fit it:

- `+0x00` the type; `+0x04` the flags: bits 0–5, 22 and 23 the hero classes, 8–15 the template's word 38, 16–19 the quality (15 on every unique, which `0x42BF40` keeps), 24–27 the difficulty plus one and bit 28, both written by the maker; `+0x08` the price;
- `+0x0C…+0x13` eight sockets; `+0x19` the level; `+0x1A`, `+0x1B` a skill and its level; `+0x1C…+0x23` each kind's least damage, `+0x24…+0x2B` its most; `+0x2C` `A`, `+0x2E` `D`; `+0x32…+0x39` the four resistances;
- eight bonus slots: a condition word from `+0x3A` (its low byte an opponent's class, bits 13–15 what the bonus adds to: the damage, the resistance or another multiplier), an effect from `+0x4A` (the low 16 bits the effect, byte 2 the attribute that scales it) and a value from `+0x6A`.

The reports:

- **Six sets whose last bonus doubles all damage**: **confirmed** by code, and not in the data.
  `bin/sets.bin` holds a set's pieces, the key of its name, its count and its number, and no bonus; the pieces' records hold their own bonuses, none of them on all damage.
  The set bonuses are compiled into the client: `0x5711F0` counts the worn pieces of each set by the number that the loader `0x42C3E0` writes to each piece's `Weapon.pak +0x23`, and `0x571710` applies them in a switch over the set's number.
  The last bonus of each of the six sets sets one bit of the stats' flags `+0x148` (the creature's `+0x4F0`): set 39's (at six pieces) `0x2`, 41's (six) `0x400`, 44's (five) `0x40`, 45's (five) `0x200`, 47's (five of its six) `0x100`, 49's (six) `0x80`; no other set sets these bits, and set 39's also starts a weather event in the recomputation `0x5796A0`.
  The strike's resolution `0x56B130` multiplies the whole damage of a strike by 1.0, 1.34, 1.67, 2.0 or 2.34 by the difficulty `0x182EE44` when the attacker's flags hold any bit of `0x7C2`, which are exactly these six: 2.0 on the fourth difficulty and 2.34 on the fifth, where the community reports up to 2.
  There is nothing to repair in the tables; the set's tooltip promises a share of a kind's damage instead (docs/re/sets.md).
- **Eleven rings that lose their level, and a twelfth always of level 1**: **not found in the data**.
  The records are 7694, 4930, 7983, 7463, 4915, 7290, 7472, 7497, 7320, 7357 and 7358 (a second record of that ring's name, 7397, is not of quality 15), and 7511, the twelfth.
  A ring carries no level of its own: all 400 ring records (those whose root by the parents is an item of category 8) hold 1 at `+0x14` and at `+0x19`, and the item maker writes the level it makes an item at to `+0x19`.
  The twelve are uniques of quality 15, as are 72 other rings; comparing their 258-byte records byte by byte, their bonus effects and conditions, their parents and the templates that the lookup `0x42CA70` finds for them (each finds one: by its parent for the ids within 6501–7998, by its own id for 4915 and 4930), finds nothing that the twelve share and the other unique rings lack.
  The template of 7511, 571, raises a level made below 26 to 26 (its word 39, 21, over `MinLevelFactor`, 0.8), so a 7511 of level 1 did not come from the maker but keeps the record as `Weapon.pak` holds it (**hypothesis**: a path that makes a fixed item without the maker, or the reload of a saved one).
  ReBorn's change to the table is not known; without it there is no repair to describe.
- **Potions of concentration whose amounts do not differ by size**: **not in the data**.
  The records 5172 (lesser), 5146 and 5141 (strong), like every potion's, hold only the type, the flags and the price (400, 800 and 1,200): no bonus slot and no amount; the balance has durations by size for two other kinds of potion (`BluePotion…Dur` and `BlackPotion…Dur`, rows of five values) and nothing for this one.
  The amounts are the client's: drinking one (`cPotion3D`, `0x5CAA60`) sends the drinker a creature event of the kind 10 with the value 25, 50 or 100 by the type, as the viper's antidotes send the kind 8 with the same three (**confirmed** by code).
  Why tests find no difference lies in the receiver of the event 10 (docs/re/inventory.md, §7; docs/re/arts.md, "A combo's run"): each size's cocktail of the balance fills every combo; there is nothing to repair in the tables.
- **The chance of open wounds that works only as a set bonus**: **not in the data**; the item's bonus and the set's are both well formed and show the same text, the resource 1151.
  On an item it is the effect 857 (`0x359`) in a bonus slot, whose line the bonus text `0x55E5E0` writes with that resource; 76 `Weapon.pak` records carry it (75 without a condition), the balance image has its record like any effect's, and no template rolls it, so only fixed items have it.
  A set's is compiled into `0x571710`: the sets 31 (at five pieces), 40 (two), 48 (four) and 60 (three) show it.
  The recomputation `0x5796A0` only marks a creature that wears the effect 857, with nineteen other effects, by bit `0x40` of its `+0x2B7`, and neither the attack record `0x568D70` nor the strike's resolution `0x56B130` names `0x359`.
  The creature's event handler `0x52E590`, on a strike it survives from the local player's hero (`0x534FAB`–`0x53514A`, **confirmed**), walks the **struck** creature's equipment slots 0 to 17 (skipping the horse slot 18 at `0x534FEE`) and each item's own record and sockets.
  It sums the raw signed 16-bit `+0x6A` values for `(effect & 0xFFFF) == 857` with no attribute scaling (`0x568C40`), no condition check (`+0x3A`) and no `+0x2B7` bit `0x40` check.
  On a roll below that sum it gives the struck creature itself the effect 23 for 10 s of the strike's damage over 10.
  The sets' chances right after it (from `0x535181`) read the attacker's counts.
  So the hero's 857 never wounds a foe in a game of one player, as the community reports; the item's line promises what never happens.
  A matter of the engine, not of the data.
- **The wood elf's plain body armours of one mesh**: **not a defect**, **confirmed** on the data.
  Items 3764–3771 name the models `elve_krotenhaut`, `elve_KurzHemd`, `elve_leather_01`–`03`, `elve_metal_01`, `elve_metal_02` and `elve_Tuch` (`items.pak +0x70` 157–163 and 188), and each its own texture at `items.pak +0x08`: the `texture.pak` records 6556, 6559, 6562, 6565, 6580, 6573, 6574 and 6569, eight different images named after the Amazons' armours.
  Eight more items of the same models (3511, 3513, 3532, 3539, 3541, 3598, 3602, 3606) name eight more textures (6576, 6578, 6560, 6582, 6570, 6558, 6564 and 6567), and most items of the `AMAZONE_*` models (3080–3088, 3514–3516, 3531, 3540) textures of the same family; the sixteen images differ in `texture.pak`.
  Her arm greaves, belts, boots and leg plates are told apart the same way: six items share each of the models `elve_s_arms`, `elve_s_belt`, `elve_s_boots` and `elve_s_legs`, with six textures.
  So her body armours share a mesh and differ by the item's texture (docs/re/equipment.md); **confirmed**: all eight worn on the Wood Elf in turn look distinct.
