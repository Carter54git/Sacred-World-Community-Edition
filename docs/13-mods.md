# Mods

## Summary

* This is the design that PLAN.md ADR-14 decides; §10 tells what of it is still to build, by milestone.
* The base game follows the original (PLAN.md §1.1): a departure that is a matter of taste is a mod, which the player turns on.
* A mod is a folder with a manifest and up to three layers: assets laid over the game's by path, patches of the tables by record and key, and Luau run in the scripts' sandbox (§1, §2).
* The rules stay Rust under their tests (PLAN.md ADR-04): a mod changes the data they take, and a value or a count that a mod needs becomes data whose default is the original's (§2.3).
* A mod that changes the play is bound to a game when the game is made: its save and its hero name it, and a host and its clients compare it (§3, §4, §5).
* A mod carries nothing of the game: it patches the player's own converted assets (§6; docs/08 §3).
* The release ships mods of the project's own, off until the player turns them on; the hero's fifteen skill slots are the first (§9).

## 1. What a mod is

### 1.1 The manifest

A mod's root holds `mod.ron`, its manifest:

| Field | Holds | Rule |
|---|---|---|
| `id` | the mod's name for the game, the saves and other mods | lower-case ASCII letters, digits and hyphens, at most 64; the name of its folder or ZIP |
| `name`, `description`, `authors` | what the Mods menu shows | the mod's own words |
| `version` | three numbers, as `1.2.0` | raised with every change of the mod's files; a newer version keeps the saves made under an older one loading (§4) |
| `api` | the number of the mods' API that it was made for (§7) | the game refuses a number that it does not hold |
| `game` | the oldest version of the game that it runs on; optional | for a mod that needs a table or a field newer than its API's first game |
| `requires` | other mods by id, each with its oldest version | each must be on, and is loaded before it |
| `conflicts` | other mods by id | none may be on with it |
| `after` | other mods by id | loaded before it where both are on |

```ron
(
    id: "fifteen-skills",
    name: "Fifteen skills",
    description: "A hero learns every skill of its class.",
    authors: ["OpenSacred"],
    version: "1.0.0",
    api: 1,
)
```

The mods that are on load in one order: each after what it requires and what its `after` names, and by id where those leave the order open.
The order is a function of the set alone, so that two machines with the same mods on hold the same order (§5).
A later mod's layers lie over an earlier one's.

### 1.2 On disk

| In the mod | Holds |
|---|---|
| `mod.ron` | the manifest |
| `assets/` | the asset layer (§2.1): files at the paths of the game's assets, loose or in archives as the game's own |
| `patches/` | the data layer (§2.2): a RON file at the path of each table that it patches, and the Fluent files of its texts |
| `scripts/` | its Luau, as sources (§2.3) |

A mod is a folder.
A mod handed on is a ZIP of that folder, named by its id, which the game reads in place (`opensacred_data::archive`).
A mod too large for one archive stays a folder, whose `assets/` holds several.

### 1.3 Where mods live

| Mods | Place | Written by |
|---|---|---|
| the release's own | `mods/` beside the game's program in the player's archive; in a checkout `mods/` at the repository's root, where their sources are kept | the release, each update replacing them whole |
| the player's | `mods/` in the user's data directory, beside the converted assets: `%LOCALAPPDATA%\OpenSacred\mods` on Windows | the player, and an HD pack's build (§2.1) |

- Nothing of a mod lies in the converted assets' directory: each conversion puts that directory in place whole (docs/02 §12.2).
- An id found in both places is the player's.
- The mods that are on are the list `enabled` of the section `[mods]` of the settings' file (docs/10 §3); an option of the command line turns a mod on for one run.
- The set is read once, as the program starts.
  The Mods menu changes the list and starts the game again.

## 2. The layers

### 2.1 Assets by path

- A mod's `assets/` is one more layer of the game's reader of its files (`crates/opensacred-game/src/files.rs`): a path takes the loose files first, then the mods' layers, the last loaded first, then the base archives.
- The layer takes the files of pictures, models, sounds, music and movies, in the formats that the game reads (PLAN.md ADR-05): the game reads no master.
- It refuses the files of data: a table, a text, a script or its bytecode, a hero, a sector (§6).
  Those change through the other layers, or not at all.
- An HD pack is a mod of this layer alone.
  Its textures are made from the player's own on the player's machine and built by stage B into a folder among the player's mods (docs/05 §5); it is never handed on (docs/08 §3).
- The mods' layers take the place of the assets' directory `overlays/`.

### 2.2 Data: patches by record and key

A patch is a RON file under `patches/` at its table's path: `patches/tables/creatures.ron` patches `tables/creatures.ron`.
It has the table's own shape with what it leaves alone left out: a record is named by its key and holds only the fields that it changes.

| In the patch | Does |
|---|---|
| a record whose key the table holds | each field named takes the patch's value, and the others stay |
| a record whose key the table lacks | is added, and must be whole |
| a field that is itself a record | is merged the same way, field by field |
| a field that is a list of keyed records | is merged by key |
| any other list, a tuple or a plain value | is replaced whole |

Each keyed table names its key: a single field such as `id`, `slot`, `group`, `creature`, `class`, `kind`, or `name`, or a composite key where two fields together identify a row.
A patch adds and changes; it takes no record out, which other records may name.

| Table (`opensacred_data::tables`) | Key |
|---|---|
| `tables/creatures.ron` (`Creature`), `tables/weapons.ron` (`Weapon`), `tables/motions.ron` (`Motion`), `tables/weapon_modifiers.ron` (`WeaponModifier`), `tables/weapon_groups.ron` (`WeaponGroup`), `tables/ui_images.ron` (`UiImage`) | `id` |
| `tables/arts.ron` (`Arts`: `spells`, `weapon_arts`) | `id` |
| `tables/items.ron` (`Item`), `tables/item_sets.ron` (`ItemSet`) | `slot` |
| `tables/boss_drops.ron` (`BossDrop`), `tables/voices.ron` (`Voices`: `voices`), `tables/idle_noises.ron` (`IdleNoises`: `hostile`, `peaceful`), `tables/portraits.ron` (`Portraits`: `creatures`, `column`) | `creature` |
| `tables/armour_switches.ron` (`ArmourSwitch`) | `group` |
| `tables/figures.ron` (`Figure`) | `class` |
| `tables/type_names.ron` (`TypeName`) | `kind` |
| `tables/balance.ron` (`Balance`) | `variables` by `name`, `horse_prices` by `class`, `effect_norms` by `slot`, `effect_chances` by `effect`, `regions` by `index`, and `item_families`, `quality_weights`, `quality_passes`, `horse_data`, `item_lists` by `key` |
| `tables/stairs.ron` (`Stair`) | `(cell, floor)` |
| `tables/mercenaries.ron` (`Mercenary`) | `(x, y)` |
| `tables/runes.ron`, `tables/weather_rolls.ron` | plain lists (replaced whole) |

```ron
// patches/tables/balance.ron: one variable of the balance, by its name
(
    variables: [
        (name: "skilllearn1", value: I32(5)),
    ],
)
```

- **Two mods and one table.**
  The patches merge in the load order, field by field.
  Where two set one field of one record, the later wins, and the game names the overlap in its log and in the Mods menu.
  A mod that cannot live with another says so in `conflicts`.
- **A patch that does not fit.**
  A patch that names a table, a record to change or a field that is not there fails its mod whole, and so does one whose result does not read as the table's type or fails the table's check.
  The game starts without that mod and names the file, the record and the field; no mod is half applied.
- **In memory.**
  The patches are applied as the game reads its tables, so that they hold after every conversion; nothing is written into the converted assets.
- **Texts.**
  A mod's Fluent files under `patches/text/`, at the texts' paths, give messages by their ids: one whose id the game holds replaces it, another is added.
- **The rules' own tables.**
  What the original keeps in its code and not in its files, a count, a limit or a rule's choice, the rules hold as named constants (AGENTS.md, "Documentation").
  Where a mod needs one, it becomes a field of a table of the rules' own, under `rules/`: a typed record whose every field defaults to the original's value, or to the game's own where a row of `docs/decisions/` departs from it.
  Such a table has no file among the converted assets, the base game reads its defaults, and a mod patches it as any table.
  Each field has its range, which the load checks; the rules' property tests run over the range, and the oracle's vectors pin the defaults (docs/03 §3.4).

### 2.3 Logic: what stays Rust

The rules are `opensacred-rules`: Rust without the engine, compared with the oracle's vectors and held by the mutants (PLAN.md ADR-04; docs/03 §3.4).
No mod replaces their code, and none of it moves into scripts or into tables wholesale: the vectors and the mutants pin Rust lines, and Luau has neither.

What a mod needs of a rule is met by the first of these rungs that serves, each costing more than the one before:

| Rung | The need | Becomes | Costs |
|---|---|---|---|
| 1 | another value | a field of a table, the converter's or the rules' own | a name to keep (§7) |
| 2 | another count, a longer list | data of any length: a list for a fixed array, a window that scrolls | the code and the saved structures that held the count fixed |
| 3 | another way where the original has one | a field that names the way, each way Rust under its tests | a way to keep |
| 4 | data too regular to write by hand | a Luau script run once as the mods load, which changes the tables before the game reads them | the tables carried into Luau and back |
| 5 | behaviour in play that no table tells: a quest, a trigger | Luau on the scripts' API (PLAN.md ADR-13) | that API made public; the scripts' state in the saves |
| 6 | a formula of its own, called in play | a hook: a Luau function at a named point of a rule | a contract a point; a call out of systems that run in parallel into a Lua state of one thread; a result that no vector vouches for |

- The rungs 1 to 3 are data, and the mods of §10 need no more.
- The rung 4 comes when a mod needs it, and the rung 5 after version 1.0 with a design of its own.
- No hook is planned: a rule's result that a mod must change is first asked of the rungs 1 to 3.
- A mod's Luau is taken as source and compiled by the game, and runs in the sandbox of `opensacred-scripts`, each call bounded (§6).

## 3. Presentation mods and rule mods

| Kind | Holds | Is |
|---|---|---|
| a presentation mod | an asset layer and texts alone | the player's taste on the player's machine: on in every game, named by no save, each player's own in a network game |
| a rule mod | a patch of a table, or a script | part of a game: bound to it when it is made (§4) |

- The game tells the kind by what the mod holds, not by what its manifest says.
- One set of mods is active while the program runs (§1.3).
- A new game is made under the rule mods that are on.
  The choice of the hero names them under the difficulty, with the way to the Mods menu, so that the player sees what the hero is made with before the game starts.
- A rule mod is on or off for the whole game that is made, as the difficulty is: no hero carries rules apart from its game's set.
- A save's game runs under the save's own rule mods (§4), so that two heroes made under different mods each keep theirs.

## 4. Saves and heroes

- A save's header holds the rule mods of its game in their load order: each one's id, its version and the hash of its files.
  The saves' list reads the header alone, and so marks a save made under other mods than the active ones.
- A hero's character holds every rule mod that it was played under, which its export carries.
- Both lists default to empty: a save or a hero written before them was made under no mod, which the empty list tells truly (PLAN.md ADR-08).
- A mod's newer version loads the saves of its older ones; a change of a mod that older saves cannot follow takes a new id.
  So a load compares ids and versions, and needs no rule of a mod's own.
- The hash serves a report of a problem and §5; a load does not compare it.

| The save's rule mods against the active ones | The load |
|---|---|
| the same ids, each active version the save's or newer | loads |
| a mod of the save is found but off, or an active one is not the save's | the game names what differs and offers: start again under the save's mods and load; load under the active ones; go back |
| a mod of the save is not found, or found older than the save's | the game names it and offers: load under the active ones; go back |

- A game loaded under other mods than its own plays by the active ones, and its next save names those.
- The rules take a hero as it reads: what it holds beyond what the active rules would have given it stays, and is not cut.
- What such a save names that the active tables lack, a record a mod had added, is refused with its part named, as any part that does not read (PLAN.md ADR-08).
- A hero of the heroes' folder is asked about in the same way before a game starts with it.

## 5. Multiplayer

The network game is M9's (PLAN.md ADR-09); this is what it takes from the mods.

- A host's game is made under its rule mods, as any game is.
- A client joins where it runs the host's version of the game and holds each of the host's rule mods with the same hash; else the join is refused, what differs named.
- A hero joins where every rule mod that it was played under is one of the host's.
- Presentation mods are each player's own, and are not compared.

## 6. What a mod may hold

The legal ground is docs/08 §3: every player converts their own copy, and nothing of the game or made from it is handed on.

| A mod carries | A mod never carries |
|---|---|
| its author's own values, named by the tables' paths, the records' keys and the fields' names | a table, a text, a script or a sector of the converted assets, whole or changed |
| its author's own words, scripts, pictures, models and sounds | a picture, a model or a sound of the game, converted, changed or upscaled |
| for an HD pack, nothing to hand on: it is built on the player's machine | the game's files in any form |

What the loader refuses, so that the common way of making a mod never copies the game's data:

- a file of data in the asset layer: a table, a text, a script, a hero or a sector changes by a patch or not at all;
- Luau bytecode, anywhere in a mod: the virtual machine trusts its bytecode to be its own compiler's (Luau's sandbox guide, in the sources below), so the game compiles a mod's sources itself;
- a path that leaves the mod: an absolute one, one through `..`, a link;
- a program or a library: the game loads no native code of a mod;
- a manifest that does not read, an id that is not its folder's, an `api` that the game does not hold, a requirement that is not met, a conflict that is on.

What the loader cannot know, and the project's rules hold instead:

- whose a picture, a model or a sound in an asset layer is: that is its author's to answer for;
- the release's own mods hold the project's own work alone (AGENTS.md, "Prohibitions");
- the project hosts no mods of others, and an attachment of an issue or a discussion follows the same rules as the rest (docs/08 §3).

A mod is trusted no further than its sandbox: its data is checked as it is read, and its Luau has no file, no network, no clock and no random number but the game's own, and is bounded in its work.

## 7. The mods' API

- The API is what a mod names: the manifest's fields, the mod's layout, the tables' paths, keys and fields, the rules' own tables, and the scripts' API where a mod's scripts come.
- Its reference is generated from the code and held by a test, as `docs/12-game-reference.md` is.
- Its number starts at 1 with the first release that loads mods; before it nothing is promised.
- A table, a field or a parameter added, with a default, keeps the number.
- A name changed is carried by the loader's table of older names where that can be done.
  Where it cannot, or a meaning changes, the number is raised, and a mod of an older number is refused with the reason.
- A field that a table keeps as a span named by its offset, its meaning not read yet, is outside the promise: the reference marks it, and its name changes as it is read.

## 8. Modifiability in the audits

A subsystem's audit and the architect's review of the whole architecture weigh how far a mod's data reaches the play (AGENTS.md, "Work order").
They ask whether a change of the data that the code already reads reaches the behaviour, not what else could be data one day.

A reviewer lists places of three kinds:

| Kind | Is |
|---|---|
| `around-the-layers` | a file of the assets read otherwise than through the layers, or a table otherwise than through the tables' loader, where no mod's layer or patch reaches it |
| `shadowed-data` | a value that a table gives held again as a constant, a literal or a text typed apart, which a change of the table does not reach |
| `fixed-count` | a count that a table gives or bounds held as an array's length, a loop's bound or a window's rows, in a saved structure above all |

The architect's review asks of the whole:

1. Does every read of an asset and of a table pass one door, where a mod's layer and patch can stand?
2. Is every table's record named by a key that can be promised (§7)?
3. Do the rules take their data as arguments made when a game starts, so that a game can run under a set of its own?
4. Do the saved structures hold lists and ids where a mod's data can outgrow a fixed array or a closed set?

A finding becomes an issue only on one of three grounds:

- a mod of §10 needs it;
- it is a defect by another rule of `AGENTS.md`: one fact in two places, a text's number typed apart from the code that applies it, a rule decided in `opensacred-game`;
- mending it later would break what is public by then: a save's layout, the mods' API.

Else it is counted in the audit's pull request and dropped.
Nothing becomes data, a list or a hook because a mod might one day want it.
A constant of the original that no table gives, the shape of a formula and an effect written in code (PLAN.md §6.2) are no findings.

## 9. The fifteen skill slots

The case that the design is measured by: a hero that learns every skill of its class, where the original's learns a part of them (docs/re/character.md, "The skills").
It is a rule mod of the rungs 1 and 2 of §2.3, with no script.

What the original fixes, and where the rule mod's data stands in for it:

| The original's | Its place | In the rules' own table of the hero's skills |
|---|---|---|
| the skills that a new hero holds of its type's record | docs/re/character.md, "The skills" | the count held at the start, and the count to learn at the start |
| the levels that each open one more skill to learn | the balance's `skilllearn1` to `skilllearn6` (docs/re/fight.md, "The hero's levels") | a list of levels of any length, by default the balance's |
| the skill points of each level reached | docs/re/fight.md, "The hero's levels" | the share of the slots held and open, and its most |
| the count of the skills that the learning mode offers | docs/re/character.md, "Spending the points" | a count |
| the count of the slots | the stats' fixed slots (docs/re/fight.md, "An NPC's attack, defence and damage") | the count at the start and the levels' count together |

What the engine holds so that the mod is these values alone:

- the rules' own table of the hero, `rules/hero.ron` (`opensacred_rules::hero::Hero`), read by the tables' loader where the assets hold it, else the game's defaults, each field checked against its range as it is read;
- the hero's slots as many as its type's record names skills, its two and its class's list's sixteen (`opensacred_rules::fight::SLOTS`), more than any table can open, so that `opensacred_rules::fight::Base` keeps a fixed array;
- a save's slots (`saves::Character`) a tuple up to the last slot held, read at any count up to the most, an older save's eight still read (PLAN.md ADR-08);
- the statistics window's list of the skills and its learning mode's list drawn to any count of rows, scrolled where the rows pass the panel (docs/re/character.md, "The window"), with no change on the screen under the defaults;
- every text that tells a count or a level of these taken from the table (AGENTS.md, "Code conventions").

The hero file that the converter reads keeps the original's own count (`opensacred_data::heroes::HeroStats`): it mirrors the original's format.
The classes' lists of skills are `tables/creatures.ron`'s already, and the mod patches none of them.

| Mod | Its values |
|---|---|
| the fifteen skill slots | a slot opened at every fifth level from 5 to 65; the learning mode offering the class's whole list; the skill points' share and most the maintainer's choice |

Its patch, its whole data layer, by the fields of `opensacred_rules::hero::Skills`:

```ron
// patches/rules/hero.ron
(
    skills: (
        opens_at: Some([5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 65]),
        offered: 15,
    ),
)
```

## 10. The order of the work

The issues are the sub-issues of the mods' epic (#5635).
A row leaves this table with the pull request that does its work, which brings the sections above in line with what it built.

| Milestone | Work | After |
|---|---|---|
| M7 | the loader: the manifest, the places, the set and its order, the asset layers, the refusals of §6 | |
| M7 | the patches, and the rules' own tables through them (§2.2) | the loader |
| M7 | the saves' and the heroes' record of their mods, the load's question, the choice's line (§3, §4) | the patches |
| M7 | the menus' Mods entry | the loader |
| M7 | the release's own mods in its archive | the loader; the record before any rule mod ships |
| M7 | the fifteen skill slots, a mod (§9) | the patches, the record |
| M7 | the HD packs as mods (§2.1) | the loader; the upscaling (docs/05 §5) |
| M7 | the API's reference, generated (§7) | the patches |
| M9 | the host's and the clients' agreement (§5) | M9's design |

Version 1.0 waits for none of M7's rows.
M6's engine work (the hero's skill slots by data, the statistics window's lists of any length and modifiability in the audits) is done.

## Open questions

1. Whether a host hands its rule mods to a client that lacks them, or names them alone (M9).
2. Whether a change of the set that touches the rules' own tables alone may take effect as a game starts, without the program's new start; the binding of §3 holds either way.
3. The patch's form for the world and for the quests' script trees; neither is open to mods until it has one.
4. A mod's name and description in other languages than its author's.
5. How an HD pack's making is told, its recipe and its build (docs/05 §5).
6. Whether the Mods menu lets the player change the load order where §1.1 leaves it to the ids.

## Sources

* Luau's sandbox guide, on bytecode from another source than its compiler: https://luau.org/sandbox.
