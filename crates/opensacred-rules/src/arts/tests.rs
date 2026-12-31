use std::sync::LazyLock;

use opensacred_data::tables::{Spell, WeaponArt};

use super::*;
use crate::spawning::Rng;

/// The original's curves of the skills that shorten the times.
static ORIGINAL: LazyLock<Shortening> = LazyLock::new(Shortening::default);

/// A creature of type `kind` without a skill that shortens a time.
fn context(kind: u32, tables: &Tables) -> Context<'_> {
    Context {
        tables,
        kind,
        skills: &[],
        shortening: &ORIGINAL,
    }
}

const SERAPHIM: u32 = 1;
const GLADIATOR: u32 = 2;
const WOOD_ELF: u32 = 5;
const VAMPIRESS_BY_DAY: u32 = 6;
const VAMPIRESS_BY_NIGHT: u32 = 7;
const DAEMON: u32 = 9;

fn spell(id: u16, regeneration: [u16; 2], classes: u32) -> Spell {
    Spell {
        id,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 1,
        regeneration,
        effects: [[0; 2]; 13],
        values: [[0; 2]; 3],
        caps: [0; 3],
        element: 0,
        classes,
        flags: 0,
    }
}

fn weapon_art(id: u16, regeneration: [f32; 2], classes: u32) -> WeaponArt {
    WeaponArt {
        id,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        value_3c: 0,
        regeneration,
        distance: 130,
        launch: 1,
        factor: [0.75, 0.05],
        value_58: [0.0; 2],
        value_60: [0; 2],
        value_68: [0; 2],
        classes,
        flags: 1,
    }
}

/// Records as GOG 2.28's: the Seraphim's 18 and 1071, the Gladiator's 1057 and 1059, the Wood
/// Elf's 1061, the Vampiress's 1074 and 1039, the Daemon's 1092 and 1097, and the generic 1002.
fn tables() -> Tables {
    Tables {
        spells: vec![spell(18, [15, 9], 1)],
        weapon_arts: vec![
            weapon_art(1002, [10.0, 6.0], 0),
            weapon_art(1057, [5.0, 3.0], 2),
            weapon_art(1059, [10.0, 5.0], 2),
            weapon_art(1061, [5.0, 3.0], 0x10),
            weapon_art(1071, [10.0, 5.0], 1),
            weapon_art(1074, [5.0, 3.0], 0x20),
            weapon_art(1039, [5.0, 3.0], 0x20),
            weapon_art(1092, [8.0, 4.0], 0x0080_0000),
            weapon_art(1097, [20.0, 12.0], 0x0080_0000),
            weapon_art(2000, [20.0, -1.0], 0),
        ],
    }
}

fn entry(table: Table, art: u16, level: u8, bonus: u8) -> Entry {
    Entry {
        table,
        art,
        level,
        bonus,
        flags: 0,
        time: 0.0,
        factor: 0.0,
        remaining: 0.0,
    }
}

fn arts(entries: &[Entry]) -> Arts {
    let mut arts = Arts {
        entries: entries.to_vec(),
    };
    arts.times(&tables());
    arts
}

fn levels(arts: &Arts) -> Vec<(u16, u8)> {
    arts.entries.iter().map(|e| (e.art, e.level)).collect()
}

#[test]
fn a_time_is_the_records_with_half_of_what_the_bonus_adds() {
    let arts = arts(&[
        entry(Table::WeaponArts, 1071, 1, 2),
        entry(Table::Spells, 18, 2, 0),
        // A record whose time falls with the level: the bonus takes nothing off.
        entry(Table::WeaponArts, 2000, 2, 3),
        // An art of neither table keeps its time.
        Entry {
            time: 7.0,
            ..entry(Table::WeaponArts, 3000, 1, 0)
        },
    ]);
    let times: Vec<_> = arts.entries.iter().map(|e| (e.time, e.factor)).collect();
    // 1071: 15 at level 1, 25 at level 3, so 15 + (25 − 15)/2; 18: 15 + 9·2.
    assert_eq!(times, [(20.0, 1.0), (33.0, 1.0), (18.0, 1.0), (7.0, 1.0)]);
}

#[test]
fn a_creature_that_is_no_players_makes_an_art_it_lacks_at_a_fifth_of_its_level() {
    let arts = arts(&[entry(Table::WeaponArts, 1059, 3, 1)]);
    let goblin = Creature {
        kind: 42,
        level: 12,
        player: false,
    };
    let hero = Creature {
        kind: GLADIATOR,
        level: 12,
        player: true,
    };
    assert_eq!(arts.level_in_play(1059, hero), Some(4));
    assert_eq!(arts.level_in_play(1057, goblin), Some(3));
    assert_eq!(arts.level_in_play(1057, hero), None);
}

#[test]
fn the_items_bonuses_raise_the_arts_they_name_by_their_generic_ones() {
    // The Seraphim's 1071 and her spell 18; the old bonuses cleared.
    let mut held = Arts {
        entries: vec![
            entry(Table::Spells, 18, 1, 4),
            entry(Table::WeaponArts, 1071, 1, 3),
        ],
    };
    // Another class's `Attacke` (1059) finds hers through the generic 1002; an art not held and
    // a bonus that passes 255 count for nothing.
    held.set_bonuses(
        &[
            ArtBonus::Single(1059, 2),
            ArtBonus::Single(18, 1),
            ArtBonus::Single(1057, 5),
            ArtBonus::Single(18, 255),
        ],
        SERAPHIM,
    );
    let bonuses: Vec<_> = held.entries.iter().map(|e| (e.art, e.bonus)).collect();
    assert_eq!(bonuses, [(18, 1), (1071, 2)]);
    assert_eq!(held.entries[1].in_play(), 3);
    assert_eq!(
        (generic(1071), generic(1094), generic(18)),
        (1002, 1001, 18)
    );
}

#[test]
fn the_items_bonus_of_every_weapon_art_leaves_the_spells_and_1019() {
    // The Dwarf's 1080 and 1085, a spell and the Seraphim's 1019 (`0x57A9E3`, #2370); the sets'
    // bonus of every art after it.
    let mut held = Arts {
        entries: vec![
            entry(Table::WeaponArts, 1080, 1, 3),
            entry(Table::Spells, 55, 3, 4),
            entry(Table::WeaponArts, 1019, 1, 3),
            entry(Table::WeaponArts, 1085, 5, 3),
        ],
    };
    held.set_bonuses(
        &[ArtBonus::Single(1080, 1), ArtBonus::WeaponArts(1)],
        crate::horses::DWARF,
    );
    let bonuses: Vec<_> = held.entries.iter().map(|e| (e.art, e.bonus)).collect();
    assert_eq!(bonuses, [(1080, 2), (55, 0), (1019, 0), (1085, 1)]);
    // Per-slot concentration lets earlier slots stick before an overflowing one (`0x57A9E3`).
    held.set_bonuses(
        &[ArtBonus::WeaponArts(200), ArtBonus::WeaponArts(100)],
        crate::horses::DWARF,
    );
    let bonuses: Vec<_> = held.entries.iter().map(|e| (e.art, e.bonus)).collect();
    assert_eq!(bonuses, [(1080, 200), (55, 0), (1019, 0), (1085, 200)]);
    held.set_bonuses(&[ArtBonus::All(2)], crate::horses::DWARF);
    assert!(held.entries.iter().all(|e| e.bonus == 2));
}

#[test]
fn an_items_art_bonus_raises_the_linked_form_too() {
    // The Vampiress's day and night `Rundum`, 1073 and 1038, at 1: an item's +2 to 1073 raises
    // both (`0x581F80(index, v, 0, 0)` at `0x57AC6E`), and so from the night's side.
    let pair = || Arts {
        entries: vec![
            entry(Table::WeaponArts, 1073, 1, 3),
            entry(Table::WeaponArts, 1038, 1, 3),
        ],
    };
    for (art, kind) in [(1073, VAMPIRESS_BY_DAY), (1038, VAMPIRESS_BY_NIGHT)] {
        let mut held = pair();
        held.set_bonuses(&[ArtBonus::Single(art, 2)], kind);
        let in_play: Vec<_> = held.entries.iter().map(|e| (e.art, e.in_play())).collect();
        assert_eq!(in_play, [(1073, 3), (1038, 3)], "{art}");
    }
    // The Daemon's 1091 raises its other form 1094 by its counterpart, and 1092 its 1097.
    let mut daemon = Arts {
        entries: vec![
            entry(Table::WeaponArts, 1091, 1, 3),
            entry(Table::WeaponArts, 1094, 2, 3),
            entry(Table::WeaponArts, 1092, 1, 3),
            entry(Table::WeaponArts, 1097, 1, 3),
        ],
    };
    daemon.set_bonuses(
        &[ArtBonus::Single(1091, 1), ArtBonus::Single(1092, 3)],
        DAEMON,
    );
    let bonuses: Vec<_> = daemon.entries.iter().map(|e| (e.art, e.bonus)).collect();
    assert_eq!(bonuses, [(1091, 1), (1094, 1), (1092, 3), (1097, 3)]);
    // Item 845 leaves linked forms (+1), while a set's all-arts loop passes `skip_linked = 0`
    // (`0x574560`, `0x576481`, `0x576E49`), raising each mutually linked pair twice (+2 + 2 = +4).
    daemon.set_bonuses(&[ArtBonus::WeaponArts(1), ArtBonus::All(2)], DAEMON);
    assert!(daemon.entries.iter().all(|e| e.bonus == 5));
    // A bonus refused at 255 raises no linked form.
    let mut held = pair();
    held.set_bonuses(
        &[ArtBonus::Single(1073, 255), ArtBonus::Single(1073, 1)],
        VAMPIRESS_BY_DAY,
    );
    let bonuses: Vec<_> = held.entries.iter().map(|e| (e.art, e.bonus)).collect();
    assert_eq!(bonuses, [(1073, 255), (1038, 255)]);
}

#[test]
fn sets_all_arts_raises_vampiress_paired_arts_twice_and_solo_once() {
    use crate::drops::Difficulty;
    use crate::set_bonuses::{Worn, stats};

    let vampiress = || Arts {
        entries: vec![
            entry(Table::WeaponArts, 1024, 1, 3),
            entry(Table::WeaponArts, 1025, 1, 3),
            entry(Table::WeaponArts, 1030, 1, 3),
        ],
    };
    let set_42 = Worn::of((1..=4).map(|id| (id, 42)));
    for (difficulty, solo, paired) in [(Difficulty::Bronze, 3, 6), (Difficulty::Silver, 4, 8)] {
        let mut held = vampiress();
        let set_stats = stats(&set_42, difficulty, true);
        held.set_bonuses(&set_stats.art_bonuses, VAMPIRESS_BY_NIGHT);
        let bonuses: Vec<_> = held.entries.iter().map(|e| (e.art, e.bonus)).collect();
        assert_eq!(
            bonuses,
            [(1024, paired), (1025, paired), (1030, solo)],
            "{difficulty:?}"
        );
    }
    // Overflow on a linked partner during `All` refuses only that step without cascading back.
    let mut near = vampiress();
    near.set_bonuses(
        &[
            ArtBonus::Single(1024, 250),
            ArtBonus::WeaponArts(4),
            ArtBonus::All(2),
        ],
        VAMPIRESS_BY_NIGHT,
    );
    // 1024: 254 (250 + 4), 1025: 254 (250 + 4), 1030: 4 -> `All(2)` overflows both 1024 & 1025
    // (254 + 2 = 256) so both stay at 254 while solo 1030 reaches 6.
    let bonuses: Vec<_> = near.entries.iter().map(|e| (e.art, e.bonus)).collect();
    assert_eq!(bonuses, [(1024, 254), (1025, 254), (1030, 6)]);
}

#[test]
fn item_concentration_845_runs_before_sets_and_sets_check_255_separately() {
    use crate::drops::Difficulty;
    use crate::fight::{Base, Bonus, CONCENTRATION, Holds, ItemValues, art_bonuses};
    use crate::set_bonuses::{Worn, stats};

    let base = Base {
        id: 1,
        ..Base::default()
    };
    // Item single-art +250, item 845 +3 (total 253), then set 42@4 by night on Silver (+4):
    // item 845 succeeds first (253) and the set's +4 is refused at 255.
    let mut item = ItemValues::default();
    item.bonuses[0] = Bonus {
        condition: 0,
        effect: 1030,
        value: 250,
    };
    item.bonuses[1] = Bonus {
        condition: 0,
        effect: CONCENTRATION,
        value: 3,
    };
    let holds = Holds {
        items: vec![item],
        sets: stats(
            &Worn::of((1..=4).map(|id| (id, 42))),
            Difficulty::Silver,
            true,
        ),
        ..Holds::default()
    };
    let mut held = Arts {
        entries: vec![entry(Table::WeaponArts, 1030, 1, 3)],
    };
    held.set_bonuses(&art_bonuses(&base, 1, &holds), VAMPIRESS_BY_NIGHT);
    assert_eq!(held.entries[0].bonus, 253);

    // Two sets adding +2 (set 19@5) and +3 (set 42@4 by night) on Bronze onto 252:
    // the first set succeeds (254) and the second (+3) is refused instead of pre-summing +5.
    let mut base_item = ItemValues::default();
    base_item.bonuses[0] = Bonus {
        condition: 0,
        effect: 1030,
        value: 252,
    };
    let two_sets = Holds {
        items: vec![base_item],
        sets: stats(
            &Worn::of((1..=5).map(|i| (i, 19)).chain((6..=9).map(|i| (i, 42)))),
            Difficulty::Bronze,
            true,
        ),
        ..Holds::default()
    };
    held.set_bonuses(&art_bonuses(&base, 1, &two_sets), VAMPIRESS_BY_NIGHT);
    assert_eq!(held.entries[0].bonus, 254);
}

#[test]
fn the_generic_rundum_and_hardhit_are_the_classs_own() {
    let gladiator = Creature {
        kind: GLADIATOR,
        level: 1,
        player: true,
    };
    let wood_elf = Creature {
        kind: WOOD_ELF,
        ..gladiator
    };
    let held = arts(&[
        entry(Table::WeaponArts, 1057, 3, 0),
        entry(Table::WeaponArts, 1061, 2, 0),
    ]);
    assert_eq!(held.level_in_play(1061, gladiator), Some(3));
    assert_eq!(held.level_in_play(1061, wood_elf), Some(2));
    assert_eq!(own(1062, 9), 1091);
    assert_eq!(own(1061, 3), 1061);
    // `0x581D40` finds the class's own for the generic `Attacke`.
    let seraphim = arts(&[
        entry(Table::Spells, 18, 1, 0),
        entry(Table::WeaponArts, 1071, 1, 0),
    ]);
    assert_eq!(seraphim.index(1002), Some(1));
    assert_eq!(seraphim.index(1059), None);
}

#[test]
fn a_rune_teaches_its_art_at_level_1_and_raises_it_after() {
    let tables = tables();
    let mut arts = arts(&[entry(Table::WeaponArts, 1071, 1, 0)]);
    assert_eq!(arts.read_rune(18, &context(SERAPHIM, &tables)), Ok(()));
    // Added at level 0 with the time 15, it rises to level 1 and 24: the 9 s it grew are still
    // to run.
    let taught = *arts.get(18).unwrap();
    assert_eq!(
        (taught.table, taught.level, taught.flags),
        (Table::Spells, 1, TAUGHT)
    );
    assert_eq!((taught.time, taught.remaining), (24.0, 9.0));
    assert_eq!(arts.read_rune(18, &context(SERAPHIM, &tables)), Ok(()));
    let raised = arts.get(18).unwrap();
    assert_eq!(
        (raised.level, raised.time, raised.remaining),
        (2, 33.0, 18.0)
    );
    assert_eq!(arts.read_rune(1071, &context(SERAPHIM, &tables)), Ok(()));
    assert_eq!(levels(&arts), [(1071, 2), (18, 2)]);
    assert_eq!(arts.levels(), 4);
}

#[test]
fn a_rune_of_another_class_or_of_no_art_is_refused() {
    let tables = tables();
    let mut arts = arts(&[entry(Table::WeaponArts, 1071, 1, 0)]);
    let before = arts.clone();
    assert_eq!(
        arts.read_rune(1059, &context(SERAPHIM, &tables)),
        Err(Refusal::NotForClass)
    );
    assert_eq!(
        arts.read_rune(0, &context(SERAPHIM, &tables)),
        Err(Refusal::NoArt)
    );
    // The generic `Attacke` is of no class; 1011 has no record; 1057 is the Gladiator's.
    assert_eq!(
        arts.read_rune(1002, &context(SERAPHIM, &tables)),
        Err(Refusal::NotForClass)
    );
    assert_eq!(
        arts.read_rune(1011, &context(SERAPHIM, &tables)),
        Err(Refusal::NotForClass)
    );
    assert_eq!(
        arts.read_rune(1057, &context(SERAPHIM, &tables)),
        Err(Refusal::NotForClass)
    );
    assert_eq!(arts, before);
}

#[test]
fn a_level_stops_at_255() {
    let tables = tables();
    let mut arts = arts(&[entry(Table::WeaponArts, 1071, 255, 0)]);
    assert_eq!(
        arts.read_rune(1071, &context(SERAPHIM, &tables)),
        Err(Refusal::Highest)
    );
    assert_eq!(arts.entries[0].level, 255);
    // A bonus rises apart from the level, unmarked and with the time as it was.
    assert!(arts.raise(0, 4, false, true, &context(SERAPHIM, &tables)));
    let entry = arts.entries[0];
    assert_eq!((entry.level, entry.bonus, entry.flags), (255, 4, 0));
}

#[test]
fn the_vampiresss_runes_teach_both_her_forms() {
    let tables = tables();
    let mut arts = Arts::default();
    assert_eq!(
        arts.read_rune(1074, &context(VAMPIRESS_BY_DAY, &tables)),
        Ok(())
    );
    assert_eq!(levels(&arts), [(1074, 1), (1039, 1)]);
    assert!(arts.entries.iter().all(Entry::taught));
    assert_eq!(
        arts.read_rune(1074, &context(VAMPIRESS_BY_DAY, &tables)),
        Ok(())
    );
    assert_eq!(levels(&arts), [(1074, 2), (1039, 2)]);
    assert_eq!(counterpart(1039, VAMPIRESS_BY_DAY), 1074);
    assert_eq!(counterpart(1074, 7), 1039);
}

#[test]
fn the_daemons_runes_teach_her_pairs() {
    let tables = tables();
    let mut arts = Arts::default();
    assert_eq!(arts.read_rune(1092, &context(DAEMON, &tables)), Ok(()));
    assert_eq!(levels(&arts), [(1092, 1), (1097, 1)]);
    let times: Vec<_> = arts.entries.iter().map(|e| e.time).collect();
    assert_eq!(times, [12.0, 32.0]);
    assert_eq!(counterpart(1101, DAEMON), 1099);
}

#[test]
fn a_new_game_keeps_the_arts_that_no_rune_taught() {
    let template = [
        HeroArt {
            table: 2,
            id: 1059,
            level: 1,
            bonus: 0,
            flags: 0,
            time: 13.392_858,
            factor: 1.0,
            remaining: 0.0,
        },
        HeroArt {
            table: 2,
            id: 1057,
            level: 1,
            bonus: 0,
            flags: 1,
            time: 7.142_857,
            factor: 1.0,
            remaining: 0.0,
        },
    ];
    let arts = Arts::new_game(&template, &context(GLADIATOR, &tables()));
    assert_eq!(levels(&arts), [(1059, 1)]);
    // The time of the record, before any skill shortens it (#507).
    assert_eq!(arts.entries[0].time, 15.0);
    assert_eq!(arts.entries[0].slot(), 0);

    // A saved hero file (`0x585260`) keeps TAUGHT (bit 0) entries too and recomputes their times.
    let hero_arts = Arts::of_hero(&template, &context(GLADIATOR, &tables()));
    assert_eq!(levels(&hero_arts), [(1059, 1), (1057, 1)]);
    assert_eq!(hero_arts.entries[0].time, 15.0);
    assert_ne!(hero_arts.entries[1].time, 7.142_857);
}

#[test]
fn a_key_bound_leaves_every_other_art_and_clears_the_mark_of_new() {
    let mut held = arts(&[
        entry(Table::Spells, 1071, 1, 0),
        entry(Table::Spells, 1070, 1, 0),
        entry(Table::Spells, 1017, 1, 0),
    ]);
    // 1071 taught by a rune, 1070 on F2 and taught, 1017 on F3.
    held.entries[0].flags = TAUGHT;
    held.entries[1].flags = (2 << 8) | TAUGHT;
    held.entries[2].flags = 3 << 8;
    held.bind(1071, 2);
    let words: Vec<u16> = held.entries.iter().map(|e| e.flags).collect();
    // 1071 takes F2 and loses its mark; 1070 keeps its mark alone; 1017 keeps F3.
    assert_eq!(words, [2 << 8, TAUGHT, 3 << 8]);
    assert_eq!(held.get(1071).map(Entry::slot), Some(2));
    // Bound again to its own key, the art keeps it.
    held.bind(1071, 2);
    assert_eq!(held.get(1071).map(Entry::slot), Some(2));
    // Taken off, it holds no key, and the others keep theirs (#1743).
    held.unbind(1071);
    assert_eq!(held.get(1071).map(Entry::slot), Some(0));
    assert_eq!(held.get(1017).map(Entry::slot), Some(3));
}

/// The two tables of `OriginalGame/Sacred.exe`, as `opensacred-convert tables` writes them but
/// for the texts.
fn game_tables() -> Tables {
    let exe = game_file("Sacred.exe");
    let spells = opensacred_formats::arts::spells(&exe).unwrap();
    let weapon_arts = opensacred_formats::arts::weapon_arts(&exe).unwrap();
    Tables {
        spells: spells
            .iter()
            .map(|s| Spell {
                regeneration: s.regeneration,
                values: s.values,
                caps: s.caps,
                ..spell(s.head.id, s.regeneration, s.classes)
            })
            .collect(),
        weapon_arts: weapon_arts
            .iter()
            .map(|a| WeaponArt {
                factor: a.factor,
                ..weapon_art(a.head.id, a.regeneration, a.classes)
            })
            .collect(),
    }
}

pub(crate) fn game_file(path: &str) -> Vec<u8> {
    let file = opensacred_locate::original().join(path);
    std::fs::read(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

/// The records of the heroes' types of `OriginalGame/PAK/Creature.pak`, by type.
pub(crate) fn game_heroes() -> Vec<opensacred_data::tables::Creature> {
    let creatures = opensacred_formats::tables::creatures(&game_file("PAK/Creature.pak")).unwrap();
    creatures
        .iter()
        .filter(|c| (1..=9).contains(&c.id))
        .map(|c| opensacred_data::tables::Creature {
            id: c.id,
            class: c.class,
            flags: c.flags,
            experience: c.experience,
            base: c.base,
            skills: c.skills,
            skills_extra: c.skills_extra,
            speed: c.speed,
            bonus: c.bonus,
            bonus_value: c.bonus_value,
            bonus_class: c.bonus_class,
            damping: c.damping,
        })
        .collect()
}

/// The skills of the heroes' types of `OriginalGame/PAK/Creature.pak`, at level 1, by type.
fn game_skills() -> Vec<(u32, Vec<(u8, u32)>)> {
    game_heroes()
        .iter()
        .map(|record| {
            let base = crate::fight::Base::of(record);
            (record.id, crate::fight::skills(&base, 1, true))
        })
        .collect()
}

/// Each class's hero at level 1 holds its template's arts not marked new to the spells page
/// (#506), with the times its template holds: the records' times shortened by its skills, as the original's
/// recomputation left them (the Seraphim's 1071 15.0 s; the Gladiator's 1059 15/1.12 by his skill
/// 25, #507); every entry of the templates, taught or not, recomputes to its time.
#[test]
#[ignore = "needs the game files in OriginalGame/"]
fn each_heros_new_game_holds_its_templates_arts() {
    let tables = game_tables();
    let skills = game_skills();
    let mut heroes = Vec::new();
    for path in (0..8).map(|i| format!("Templates/Hero{i:02}.ptx")) {
        let amh = opensacred_formats::amh::Amh::parse(&game_file(&path)).unwrap();
        let class = amh.summary().unwrap().class;
        let template: Vec<HeroArt> = amh
            .arts()
            .unwrap()
            .iter()
            .map(|a| HeroArt {
                table: a.table,
                id: a.id,
                level: a.level,
                bonus: a.bonus,
                flags: a.flags,
                time: a.time,
                factor: a.factor,
                remaining: a.remaining,
            })
            .collect();
        let context = Context {
            skills: &skills.iter().find(|(id, _)| *id == class).unwrap().1,
            ..context(class, &tables)
        };
        let mut all = Arts {
            entries: template.iter().filter_map(Entry::of_template).collect(),
        };
        all.recompute(&context);
        for (entry, held) in all.entries.iter().zip(&template) {
            assert_eq!(
                entry.time.to_bits(),
                held.time.to_bits(),
                "{path} {}",
                held.id
            );
        }
        let arts = Arts::new_game(&template, &context);
        for entry in &arts.entries {
            assert_eq!((entry.level, entry.factor, entry.remaining), (1, 1.0, 0.0));
        }
        let mut arts: Vec<(u16, f32)> = arts.entries.iter().map(|e| (e.art, e.time)).collect();
        arts.sort_by_key(|&(art, _)| art);
        heroes.push((class, arts));
    }
    heroes.sort_by_key(|&(class, _)| class);
    assert_eq!(
        heroes,
        [
            (1, vec![(1071, 15.0)]),
            (2, vec![(1059, 13.392_858)]),
            (3, vec![(5, 5.0)]),
            (4, vec![(1066, 7.142_857)]),
            (5, vec![(1062, 8.0)]),
            (6, vec![(1022, 30.0), (1023, 2.678_571_5)]),
            (8, vec![(1080, 15.0)]),
            (9, vec![(1092, 12.0), (1097, 32.0)]),
        ]
    );
}

/// The Gladiator's two skills at level 1 (2 and 25, `Creature.pak`), the second shortening his
/// weapon arts by its curve's 12 per cent.
const GLADIATORS_SKILLS: [(u8, u32); 2] = [(2, 1), (25, 1)];

#[test]
fn a_skill_shortens_the_times_of_its_arts() {
    let tables = tables();
    let gladiator = Context {
        skills: &GLADIATORS_SKILLS,
        ..context(GLADIATOR, &tables)
    };
    let mut arts = Arts {
        entries: vec![
            Entry {
                remaining: 14.0,
                ..entry(Table::WeaponArts, 1059, 1, 0)
            },
            entry(Table::Spells, 18, 1, 0),
        ],
    };
    arts.recompute(&gladiator);
    // 15/1.12, what is still to run held to it; the spell 18 is no art of the skill 25's.
    let shortened = arts.entries[0];
    assert_eq!(
        (shortened.time, shortened.remaining),
        (13.392_858, 13.392_858)
    );
    assert_eq!(arts.entries[1].time, 24.0);
    // A time is held at 1 s at least.
    let mut short = Arts {
        entries: vec![Entry {
            time: 1.05,
            ..entry(Table::WeaponArts, 3000, 1, 0)
        }],
    };
    short.shorten(&[(25, 1)], &ORIGINAL);
    assert_eq!(short.entries[0].time, 1.05);
    short.entries[0].art = 1059;
    short.shorten(&[(25, 1)], &ORIGINAL);
    assert_eq!(short.entries[0].time, 1.0);
}

/// The Gladiator learns 1057 as runes teach it, as the original showed it with its driver (#507):
/// 7.1 s at level 1 and 9.8 s at level 2, the growth 7.143 → 9.821 still to run.
#[test]
fn the_gladiators_rune_grows_a_shortened_time() {
    let tables = tables();
    let gladiator = Context {
        skills: &GLADIATORS_SKILLS,
        ..context(GLADIATOR, &tables)
    };
    let mut arts = Arts::default();
    assert!(arts.teach(Table::WeaponArts, 1057, 1, &gladiator));
    let learnt = *arts.get(1057).unwrap();
    assert_eq!((learnt.time, learnt.remaining), (7.142_857, 2.678_571_2));
    arts.entries[0].remaining = 0.0;
    assert!(arts.teach(Table::WeaponArts, 1057, 1, &gladiator));
    let raised = arts.get(1057).unwrap();
    assert_eq!((raised.level, raised.time), (2, 9.821_428));
    assert!(
        (raised.remaining - 2.678_571).abs() < 1e-5,
        "{}",
        raised.remaining
    );
}

#[test]
fn a_use_starts_every_art_of_its_kind_each_held_to_its_time() {
    let mut arts = arts(&[
        entry(Table::WeaponArts, 1071, 1, 0),
        entry(Table::WeaponArts, 1057, 1, 0),
        entry(Table::Spells, 18, 1, 0),
    ]);
    assert!(arts.ready(1071));
    let time = arts.time_of(1071, &tables());
    arts.start(time, Table::WeaponArts, None);
    let remaining: Vec<f32> = arts.entries.iter().map(|e| e.remaining).collect();
    // 1071's 15 s, 1057's own 8 s; the spell of the other kind stays ready.
    assert_eq!(remaining, [15.0, 8.0, 0.0]);
    assert!(!arts.ready(1071) && arts.ready(18) && arts.ready(1002));
    // An art the creature lacks adds its record's time at level 0.
    assert_eq!(arts.time_of(1059, &tables()), 10.0);
}

#[test]
fn the_traps_and_the_bites_start_their_own() {
    let mut arts = Arts {
        entries: [1047, 1067, 1030]
            .map(|art| Entry {
                time: 20.0,
                ..entry(Table::WeaponArts, art, 1, 0)
            })
            .to_vec(),
    };
    // A trap's use starts the traps, and an art of the other group, not the Attacke.
    arts.start(10.0, Table::WeaponArts, Some(1047));
    let remaining = |arts: &Arts| arts.entries.iter().map(|e| e.remaining).collect::<Vec<_>>();
    assert_eq!(remaining(&arts), [10.0, 0.0, 10.0]);
    // The Attacke's use starts the arts of no group alone.
    arts.start(5.0, Table::WeaponArts, Some(1067));
    assert_eq!(remaining(&arts), [10.0, 5.0, 10.0]);
    // Without a group, every art of the kind.
    arts.start(5.0, Table::WeaponArts, None);
    assert_eq!(remaining(&arts), [15.0, 10.0, 15.0]);
}

#[test]
fn the_regeneration_runs_each_kind_at_its_speed() {
    let mut arts = arts(&[
        entry(Table::WeaponArts, 1071, 1, 0),
        entry(Table::Spells, 18, 1, 0),
        entry(Table::WeaponArts, 1085, 1, 0),
    ]);
    for entry in &mut arts.entries {
        entry.time = 30.0;
        entry.remaining = 10.0;
    }
    // 1085 starts as a spell but runs at the weapon arts' speed.
    assert_eq!(arts.entries[2].kind(), Table::Spells);
    let speeds = Speeds {
        spells: 0.5,
        weapon_arts: 1.25,
    };
    arts.regenerate(4.0, speeds);
    let remaining: Vec<f32> = arts.entries.iter().map(|e| e.remaining).collect();
    assert_eq!(remaining, [5.0, 8.0, 5.0]);
    arts.regenerate(10.0, speeds);
    assert_eq!(arts.entries[0].remaining, 0.0);
    assert!(arts.ready(1071));
    assert!(arts.ready(1085));
    assert!(!arts.ready(18));
}

#[test]
fn the_speeds_follow_the_items_and_the_regeneration_attributes() {
    let speeds = Speeds::of([1.1, 1.0], 20.0, 50.0, SERAPHIM);
    assert_eq!(
        speeds,
        Speeds {
            spells: 1.32,
            weapon_arts: 1.5
        }
    );
    // The Dwarf's spells at the weapon arts' speed.
    assert_eq!(Speeds::of([1.1, 1.0], 20.0, 50.0, 8).spells, 1.5);
    // None below 0.
    assert_eq!(Speeds::of([-2.0, 1.0], 0.0, 0.0, 1).spells, 0.0);
    assert_eq!(Speeds::default().spells, 1.0);
}

#[test]
fn the_classes_own_arts_strike_by_their_style() {
    assert_eq!(style(1071), Some(Style::Attacke));
    assert_eq!(style(1059), Some(Style::Attacke));
    assert_eq!(style(1057), Some(Style::Rundum));
    assert_eq!(style(1069), Some(Style::Rundum));
    assert_eq!(style(1058), Some(Style::Hardhit));
    assert_eq!(style(1070), Some(Style::Hardhit));
    assert_eq!(style(1013), Some(Style::Throw));
    assert_eq!(style(6), None);
}

#[test]
fn for_class_resolves_generic_arts_and_omits_inapplicable_classes() {
    let expected: [(u32, [Option<u16>; 4]); 10] = [
        (0, [None, None, None, None]),
        (1, [Some(1069), Some(1070), Some(1071), Some(1072)]),
        (2, [Some(1057), Some(1058), Some(1059), Some(1060)]),
        (3, [None, None, None, None]),
        (4, [Some(1065), Some(1066), Some(1067), Some(1068)]),
        (5, [Some(1061), Some(1062), Some(1063), None]),
        (6, [Some(1073), Some(1074), Some(1075), Some(1076)]),
        (7, [Some(1038), Some(1039), Some(1040), Some(1041)]),
        (8, [Some(1078), Some(1079), Some(1080), None]),
        (9, [None, Some(1091), Some(1092), None]),
    ];
    for (kind, wants) in expected {
        for (gen_id, want) in [1000, 1001, 1002, 1009].into_iter().zip(wants) {
            assert_eq!(for_class(gen_id, kind), want, "art {gen_id}, kind {kind}");
            if let Some(own) = want {
                assert_eq!(generic(own), gen_id);
            }
        }
        // Non-generic spells and weapon arts stay unchanged for every kind.
        assert_eq!(for_class(5, kind), Some(5));
        assert_eq!(for_class(1078, kind), Some(1078));
    }
}

#[test]
fn an_arts_factor_rises_by_its_level_and_halves_with_two_weapons() {
    let tables = tables();
    let attacke = tables.weapon_arts.iter().find(|a| a.id == 1071).unwrap();
    // The Seraphim's `Attacke`: 0.75 + 0.05·L, 0.8 at level 1 and 0.9 at level 3.
    assert_eq!(factor(attacke, 1), 0.8);
    assert_eq!(factor(attacke, 3), 0.9);
    assert_eq!(held_factor(0.8, false), 0.8);
    assert_eq!(held_factor(0.8, true), 0.4);
    assert_eq!(held_factor(0.0, true), 0.5);
    // Each strike's: halved with two weapons, the Gladiator's jump's landing too, his hurled
    // item's whole; the Seraphim's art of the id 1013 halved as any.
    assert_eq!(strike_factor(1, attacke, 1, true), 0.4);
    let jump = WeaponArt {
        factor: [190.0, 10.0],
        value_58: [1.8, 0.2],
        ..weapon_art(1003, [9.0, 6.0], 2)
    };
    assert!((strike_factor(2, &jump, 1, false) - 2.0).abs() < 1e-6);
    assert!((strike_factor(2, &jump, 1, true) - 1.0).abs() < 1e-6);
    assert_eq!(strike_factor(1, &jump, 1, true), 100.0);
    let hurled = WeaponArt {
        factor: [2.75, 0.25],
        ..weapon_art(1013, [9.0, 6.0], 2)
    };
    assert_eq!(strike_factor(2, &hurled, 1, true), 3.0);
    assert_eq!(strike_factor(2, &hurled, 1, false), 3.0);
    assert_eq!(strike_factor(1, &hurled, 1, true), 1.5);
}

fn candidate(id: u32, distance: u32, hostile: bool) -> Candidate {
    Candidate {
        id,
        distance,
        reach: 130,
        hostile,
        alive: hostile,
    }
}

#[test]
fn an_attacke_strikes_its_target_or_the_next_within_its_reach() {
    let others = [
        candidate(7, 100, false),
        candidate(8, 180, true),
        candidate(9, 120, true),
    ];
    // Its target within the reach and 45.
    assert_eq!(
        attacke_target(Some(candidate(5, 175, true)), &others),
        Some(5)
    );
    // Gone beyond them, or dead: the first hostile creature within them, in the list's order.
    assert_eq!(
        attacke_target(Some(candidate(5, 176, true)), &others),
        Some(9)
    );
    assert_eq!(
        attacke_target(Some(candidate(5, 10, false)), &others),
        Some(9)
    );
    assert_eq!(attacke_target(None, &others[..2]), None);
    // Its target kept while it lives, its hostility not asked; another taken only if hostile.
    let peaceful = Candidate {
        alive: true,
        ..candidate(5, 10, false)
    };
    assert_eq!(attacke_target(Some(peaceful), &others), Some(5));
    let living = Candidate {
        alive: true,
        ..candidate(7, 100, false)
    };
    assert_eq!(attacke_target(None, &[living, others[2]]), Some(9));
    // Never the target itself again from the list.
    assert_eq!(
        attacke_target(Some(candidate(9, 176, true)), &others[1..]),
        None
    );
}

#[test]
fn an_attacke_with_its_target_gone_ends_strikes_nothing_or_plays_on_by_its_kind() {
    assert_eq!(attacke_target_gone(GLADIATOR), TargetGone::Ends);
    assert_eq!(attacke_target_gone(9), TargetGone::Ends);
    assert_eq!(attacke_target_gone(8), TargetGone::Points);
    for kind in [SERAPHIM, 3, 4, 5, 6, 7] {
        assert_eq!(attacke_target_gone(kind), TargetGone::PlaysOn);
    }
}

#[test]
fn a_rundum_strikes_the_nearest_within_its_radius_but_its_last() {
    let tables = tables();
    let mut rundum = weapon_art(1057, [5.0, 3.0], 2);
    rundum.value_60 = [160, 20];
    // 160 + 20·L per cent of the reach: 180 % of 130 at level 1.
    let radius = rundum_radius(&rundum, 1, 130);
    assert!((radius - 234.0).abs() < 1e-4, "{radius}");
    let candidates = [
        candidate(4, 240, true),
        candidate(5, 200, true),
        candidate(6, 90, false),
    ];
    let radius = |reach| rundum_radius(&rundum, 1, reach);
    // The nearest is 6, which may not be struck: none.
    assert_eq!(rundum_target(&candidates, radius, None), None);
    assert_eq!(rundum_target(&candidates[..2], radius, None), Some(5));
    // Not the one it struck last.
    assert_eq!(rundum_target(&candidates[..2], radius, Some(5)), None);
    // The radius by each one's reach with the striker: 4 at 240 within 180 % of 135.
    let far = Candidate {
        reach: 135,
        ..candidate(4, 240, true)
    };
    assert_eq!(rundum_target(&[far], radius, None), Some(4));
    assert!(tables.weapon_arts.iter().any(|a| a.id == 1057));
}

#[test]
fn a_kick_strikes_at_its_classs_point_and_may_knock_its_target_back() {
    assert_eq!(style(1060), Some(Style::Kick));
    assert_eq!(style(1072), Some(Style::Kick));
    assert_eq!(style(1068), Some(Style::Kick));
    // The Gladiator's 148 and the Seraphim's 81, at the rate 1.0 whatever the attack speed.
    let fixed = |kind| match action(kind, Style::Kick, 1) {
        Some(ArtAction {
            clip: ArtClip::Slot(slot),
            rate,
            fixed: true,
            ..
        }) => Some((slot, rate)),
        _ => None,
    };
    assert_eq!(fixed(2), Some((148, 1.0)));
    assert_eq!(fixed(1), Some((81, 1.0)));
    assert_eq!(kick_point(2, 1), Some(0.6));
    assert_eq!(kick_point(2, 3), Some(0.55));
    assert_eq!(kick_point(2, 2), Some(0.55));
    assert!(kick_point(1, 2).is_some_and(|point| (point - 0.4).abs() < 1e-6));
    // The other classes' (#3121): the Dark Elf's 144 at 0.35, the Vampiress's 151 at 0.55, the
    // Wood Elf's and the generic 146, 147 with a weapon of the classes 2 and 3, striking nothing.
    assert_eq!(fixed(4), Some((144, 1.0)));
    assert_eq!(fixed(6), Some((151, 1.0)));
    assert_eq!(fixed(7), Some((151, 1.0)));
    assert_eq!(fixed(5), Some((146, 1.0)));
    assert_eq!(fixed(3), Some((146, 1.0)));
    assert!(matches!(
        action(5, Style::Kick, 3),
        Some(ArtAction {
            clip: ArtClip::Slot(147),
            ..
        })
    ));
    assert!(matches!(
        action(3, Style::Kick, 2),
        Some(ArtAction {
            clip: ArtClip::Slot(147),
            ..
        })
    ));
    assert_eq!(fixed(8), None);
    assert!(kick_point(4, 3).is_some_and(|point| (point - 0.35).abs() < 1e-6));
    assert_eq!(kick_point(6, 1), Some(0.55));
    assert_eq!(kick_point(7, 2), Some(0.55));
    assert_eq!(kick_point(5, 1), None);
    assert_eq!(kick_point(3, 2), None);
    for kick in [1064, 1076, 1041] {
        assert_eq!(style(kick), Some(Style::Kick), "{kick}");
    }
    // The Gladiator's 1060 at level 1 on a goblin warrior of level 1: 500 %, always; on one of
    // level 10, 50 %; a boss and a big one less; a dragon (52) never.
    assert_eq!(knockback_chance(1, (76, 1), false, false), 500.0);
    assert_eq!(knockback_chance(1, (76, 10), false, false), 50.0);
    assert!((knockback_chance(1, (76, 10), true, false) - 38.461_54).abs() < 1e-3);
    assert!((knockback_chance(1, (76, 10), false, true) - 41.666_67).abs() < 1e-3);
    assert_eq!(knockback_chance(1, (52, 1), false, false), 0.0);
    // 1,000 back, as the original's goblin took (#650), or less against a stronger target.
    let mut kick = weapon_art(1060, [5.0, 3.0], 2);
    kick.value_60 = [1000, 0];
    assert_eq!(knockback(&kick, 1, 1), Some(1000));
    assert_eq!(knockback(&kick, 1, 10), Some(500));
    assert_eq!(knockback(&kick, 1, 600), None);
}

#[test]
fn the_other_classes_arts_play_their_executors_clips() {
    let slot = |kind, style, class| match action(kind, style, class) {
        Some(ArtAction {
            clip: ArtClip::Slot(slot),
            fixed,
            fallback,
            ..
        }) => Some((slot, fixed, fallback)),
        Some(_) => Some((0, false, None)),
        None => None,
    };
    // The Dark Elf's: his starting 1066 with his blades (class 8), bare-handed and with a sword.
    assert_eq!(slot(4, Style::Hardhit, 8), Some((207, false, None)));
    assert_eq!(slot(4, Style::Hardhit, 0), Some((145, false, None)));
    assert_eq!(slot(4, Style::Hardhit, 3), Some((0, false, None)));
    assert_eq!(slot(4, Style::Rundum, 4), Some((223, false, None)));
    // The Wood Elf's, with a dagger (5) and a staff (4).
    assert_eq!(slot(5, Style::Attacke, 5), Some((215, false, None)));
    assert_eq!(slot(5, Style::Hardhit, 4), Some((205, false, None)));
    // The Vampiress's claws by night, a two-handed weapon by day.
    assert_eq!(slot(7, Style::Rundum, 2), Some((219, false, None)));
    assert_eq!(slot(6, Style::Rundum, 2), Some((221, false, None)));
    assert_eq!(slot(6, Style::Hardhit, 2), Some((0, false, None)));
    // The Dwarf's at 1.0, falling back to 211, 202 and 220; with a gun 248, 247 and 148, with
    // two weapons 216 and 207.
    assert_eq!(slot(8, Style::Attacke, 14), Some((248, true, Some(211))));
    assert_eq!(slot(8, Style::Attacke, 8), Some((216, true, Some(211))));
    assert_eq!(slot(8, Style::Hardhit, 13), Some((247, true, Some(202))));
    assert_eq!(
        slot(8, Style::Hardhit, MUSKET),
        Some((148, true, Some(202)))
    );
    assert_eq!(slot(8, Style::Hardhit, 8), Some((207, true, Some(202))));
    assert_eq!(slot(8, Style::Rundum, 3), Some((222, true, Some(220))));
    assert_eq!(slot(8, Style::Rundum, MUSKET), Some((248, true, Some(220))));
    assert_eq!(slot(8, Style::Rundum, PISTOL), Some((248, true, Some(220))));
    // The Daemon's `Attacke` at 1.0, and neither a `Rundum` nor a `Hardhit`: her 1091 is a
    // charge, a style of its own.
    assert_eq!(slot(9, Style::Attacke, 1), Some((211, true, None)));
    assert_eq!(slot(9, Style::Rundum, 1), None);
    assert_eq!(slot(9, Style::Hardhit, 1), None);
    // The Mage's executor has the generic `Attacke` at 1.0 and no `Rundum`; the bows shoot.
    assert_eq!(slot(3, Style::Attacke, 1), Some((211, true, None)));
    assert_eq!(slot(3, Style::Rundum, 1), None);
    assert_eq!(slot(5, Style::Attacke, 7), None);
}

#[test]
fn a_rundum_looks_from_its_classs_part_of_its_clip() {
    // The Gladiator's from 0.3 of its clip to its end: the original's 1057 struck first at
    // +766 ms of about 1.85 s (#644).
    assert!(!rundum_looks(GLADIATOR_RUNDUM, 0.0));
    assert!(!rundum_looks(GLADIATOR_RUNDUM, 0.29));
    assert!(rundum_looks(GLADIATOR_RUNDUM, 0.31));
    assert!(rundum_looks(GLADIATOR_RUNDUM, 0.99));
    // The Dwarf's without a gun from 0.4 of it (#4083).
    assert!(!rundum_looks(DWARF_RUNDUM, 0.39));
    assert!(rundum_looks(DWARF_RUNDUM, 0.41));
    // Not at the very point: what is left must be less than its share (`0x515536`).
    assert!(!rundum_looks(DWARF_RUNDUM, 1.0 - DWARF_RUNDUM_STARTS));
    // The Seraphim's throughout: her 1069 struck at +215 and +1249 ms of about 1.45 s.
    assert!(rundum_looks(1069, 0.0));
    assert!(rundum_looks(1069, 0.86));
    // The Dark Elf's and the Wood Elf's alike.
    assert!(rundum_looks(1065, 0.1));
    assert!(rundum_looks(1061, 0.95));
}

#[test]
fn an_arts_action_plays_its_classs_clip_for_what_it_holds() {
    let slot = |kind, style, class| match action(kind, style, class) {
        Some(ArtAction {
            clip: ArtClip::Slot(slot),
            rate,
            fixed: false,
            ..
        }) => Some((slot, rate)),
        _ => None,
    };
    // The Seraphim's `Attacke` with her blade (class 1): the slot 211 at 0.73 of her speed.
    assert_eq!(slot(1, Style::Attacke, 1), Some((211, 0.73)));
    assert_eq!(slot(1, Style::Attacke, 2), Some((212, 1.0)));
    assert_eq!(slot(1, Style::Rundum, 1), Some((153, 1.0)));
    assert_eq!(
        action(1, Style::Hardhit, 1).map(|a| a.clip),
        Some(ArtClip::Attack)
    );
    // The Gladiator's by the class of what he holds.
    assert_eq!(slot(2, Style::Attacke, 1), Some((211, 1.0)));
    assert_eq!(slot(2, Style::Attacke, 0), Some((210, 1.0)));
    assert_eq!(slot(2, Style::Rundum, 1), Some((220, 1.0)));
    assert_eq!(slot(2, Style::Rundum, 3), Some((222, 1.0)));
    assert_eq!(slot(2, Style::Hardhit, 1), Some((202, 1.0)));
    assert_eq!(slot(2, Style::Hardhit, 8), Some((207, 1.0)));
    // With a bow the arts are shots.
    assert_eq!(action(1, Style::Attacke, 7), None);
    assert_eq!(action(3, Style::Attacke, 7), None);
}

#[test]
fn the_generic_hardhit_and_attacke_play_their_executors_clips_at_the_rate_1() {
    // The specials order them as themselves (#4601): `0x50CD10` makes them its own.
    assert_eq!(style(1001), Some(Style::Hardhit));
    assert_eq!(style(1002), Some(Style::Attacke));
    assert_eq!(style(1000), None);
    // 1002 by the class held, 0 210, 4 214, 5 215, else 211, at the blend 0.25.
    for (class, slot) in [
        (0, 210),
        (1, 211),
        (2, 211),
        (3, 211),
        (4, 214),
        (5, 215),
        (8, 211),
    ] {
        let attacke = action(3, Style::Attacke, class).unwrap();
        assert_eq!(attacke.clip, ArtClip::Slot(slot), "{class}");
        assert!(attacke.fixed && !attacke.cast, "{class}");
        assert_eq!((attacke.rate, attacke.blend), (1.0, 0.25), "{class}");
    }
    // 1001 the action 4's clip, whatever the class, at the blend 0.5.
    for class in [0, 1, 2, 4, 5, 8] {
        let hardhit = action(3, Style::Hardhit, class).unwrap();
        assert_eq!(hardhit.clip, ArtClip::Attack, "{class}");
        assert!(hardhit.fixed, "{class}");
        assert_eq!((hardhit.rate, hardhit.blend), (1.0, CLIP_BLEND), "{class}");
    }
    assert_eq!(action(3, Style::Rundum, 1), None);
}

#[test]
fn an_arts_clip_strikes_at_its_hit_points() {
    // `SERA_SPECIAL_MULTI_1H`'s seven, and `GLAD_SPECIAL_MULTI_1H`'s four.
    let seraphim = [
        0.136_963, 0.228_119, 0.315_969, 0.453_803, 0.577_059, 0.725_921, 0.746_75, 0.0,
    ];
    assert_eq!(hit_points(&seraphim).len(), 7);
    let gladiator = [
        0.151_934, 0.363_931, 0.550_761, 0.702_088, 0.0, 0.0, 0.0, 0.0,
    ];
    assert_eq!(
        hit_points(&gladiator),
        [0.151_934, 0.363_931, 0.550_761, 0.702_088]
    );
    assert_eq!(hardhit_point(&gladiator), 0.151_934);
    assert_eq!(hardhit_point(&[]), 0.5);
    assert_eq!(hardhit_point(&[1.5]), 0.5);
    assert!(!due(0.5, 0.5) && due(0.5, 0.51));
    // 100 to 250 the reach, within 10 (`0x4FD0F0`: 99 < d < 251); 0 where it stands; the jumps
    // not here.
    assert_eq!(made_from(100, 130.0), Some((130.0, 10.0)));
    assert_eq!(made_from(251, 130.0), None);
    assert_eq!(made_from(130, 130.0), Some((130.0, 10.0)));
    assert_eq!(made_from(0, 130.0).map(|(at, _)| at), Some(0.0));
    assert_eq!(made_from(-290, 130.0), None);
}

#[test]
fn the_order_makes_an_art_within_its_distance_walks_to_a_far_target_and_steps_back() {
    // 1010's 80 within 10: from 70 to 90 at once, beyond it the walk, short of it the step back.
    assert_eq!(at_order(80.0, 10.0, 80.0), Reach::Make);
    assert_eq!(at_order(80.0, 10.0, 90.0), Reach::Make);
    assert_eq!(at_order(80.0, 10.0, 70.0), Reach::Make);
    assert_eq!(at_order(80.0, 10.0, 90.5), Reach::Approach);
    assert_eq!(at_order(80.0, 10.0, 69.5), Reach::StepBack);
    // A rider within 120; an art of no distance at any.
    assert_eq!(at_order(130.0, RIDER_WITHIN, 20.0), Reach::Make);
    assert_eq!(at_order(0.0, f32::INFINITY, 900.0), Reach::Make);
    // On the way, 35 short of it to 30 beyond it at a tick.
    assert_eq!(on_the_way(80.0, 110.0), Reach::Make);
    assert_eq!(on_the_way(80.0, 110.5), Reach::Approach);
    assert_eq!(on_the_way(80.0, 45.0), Reach::Make);
    assert_eq!(on_the_way(80.0, 44.5), Reach::StepBack);
}

#[test]
fn the_step_back_tries_its_line_then_turns_by_radians() {
    let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01;
    let points = step_back_points([0.0, 0.0], [100.0, 0.0], 80.0);
    assert_eq!(points.len(), 16);
    // 80 from the target on its line through the maker.
    assert!(near(points[0], [20.0, 0.0]), "{:?}", points[0]);
    // Turned by 22.5 radians, 209.15°: the offset (−80, 0) at 29.15°.
    let a = 209.15_f32.to_radians();
    assert!(
        near(points[1], [100.0 - 80.0 * a.cos(), -80.0 * a.sin()]),
        "{:?}",
        points[1]
    );
    // Every point 80 from the target.
    for point in &points {
        let d = (point[0] - 100.0).hypot(point[1]);
        assert!((d - 80.0).abs() < 0.01, "{point:?}");
    }
    // Again: the line, then +45, −90, +135… radians: 58.3°, 243.4°.
    let again = step_back_again([0.0, 0.0], [100.0, 0.0], 80.0);
    assert_eq!(again.len(), 8);
    assert!(near(again[0], points[0]));
    for (point, degrees) in again[1..3].iter().zip([58.31_f32, 243.38]) {
        let a = (180.0 + degrees).to_radians();
        assert!(
            near(*point, [100.0 + 80.0 * a.cos(), 80.0 * a.sin()]),
            "{point:?}"
        );
    }
    // A maker on its target's place steps back to the target's place.
    assert!(near(
        step_back_points([5.0, 5.0], [5.0, 5.0], 80.0)[3],
        [5.0, 5.0]
    ));
    // Off the axes: the maker at (0, 0), the target at (30, 40), its offset (−48, −64) at
    // −126.87°, then turned by 209.15° to 82.28°, and by 58.31° again to −68.56°.
    let points = step_back_points([0.0, 0.0], [30.0, 40.0], 80.0);
    assert!(near(points[0], [-18.0, -24.0]), "{:?}", points[0]);
    let at = |degrees: f32| {
        let a = degrees.to_radians();
        [30.0 + 80.0 * a.cos(), 40.0 + 80.0 * a.sin()]
    };
    assert!(near(points[1], at(82.28)), "{:?}", points[1]);
    let again = step_back_again([0.0, 0.0], [30.0, 40.0], 80.0);
    assert!(near(again[1], at(-68.56)), "{:?}", again[1]);
}

#[test]
fn the_dark_elfs_boons_give_him_their_effects() {
    // GOG 2.28's 1047 and 1048: `[+0x50]` 0.3 + 0.2·L, `[+0x58]` 0.2 + 0.05·L, `[+0x60]` 29 + L.
    let record = |id| WeaponArt {
        factor: [0.3, 0.2],
        value_58: [0.2, 0.05],
        value_60: [29, 1],
        launch: 5,
        distance: 0,
        ..weapon_art(id, [0.0; 2], 8)
    };
    assert_eq!(style(1047), Some(Style::Boon));
    assert_eq!(style(1048), Some(Style::Boon));
    assert_eq!(
        action(4, Style::Boon, 1).map(|a| (a.clip, a.fixed)),
        Some((ArtClip::Slot(180), true))
    );
    let testosterone = boon(&record(1047), 3, 1.0).unwrap();
    assert_eq!(testosterone.point, 0.7);
    let [(attack, seconds), (poison, _)] = testosterone.effects.as_slice() else {
        panic!("two effects");
    };
    assert_eq!((attack.id, attack.art, *seconds), (1, 1047, 32.0));
    assert!((attack.value - 0.9).abs() < 1e-6 && (poison.value - 0.35).abs() < 1e-6);
    assert_eq!(poison.id, 6);
    let adrenaline = boon(&record(1048), 1, 1.0).unwrap();
    assert_eq!(adrenaline.point, 0.8);
    assert_eq!(
        adrenaline
            .effects
            .iter()
            .map(|(e, s)| (e.id, *s))
            .collect::<Vec<_>>(),
        [(2, 30.0), (12, 30.0)]
    );
    assert!(boon(&record(1071), 1, 1.0).is_none());
}

#[test]
fn the_changeling_changes_the_vampiress_for_the_night_forms_time() {
    assert_eq!(style(1022), Some(Style::Changeling));
    assert_eq!(style(1023), Some(Style::Changeling));
    for kind in [VAMPIRESS_BY_DAY, VAMPIRESS_BY_NIGHT] {
        assert_eq!(
            action(kind, Style::Changeling, 1).map(|a| (a.clip, a.rate, a.fixed)),
            Some((ArtClip::Slot(144), CHANGELING_RATE, true))
        );
    }
    // 1022's record: `[+0x50]` 24 + 6·L seconds, doubled but by day (seen: 30 s at 08:04).
    let changeling = WeaponArt {
        factor: [24.0, 6.0],
        launch: 0,
        ..weapon_art(1022, [30.0, 0.0], 32)
    };
    assert_eq!(changeling_seconds(&changeling, 1, true, 1.0), 30.0);
    assert_eq!(changeling_seconds(&changeling, 1, false, 1.0), 60.0);
    assert_eq!(changeling_seconds(&changeling, 10, true, 1.0), 84.0);
    // Set 42 at 6 pieces on silver: 1.4·1.34 times as long, by night too (#3136).
    let times = crate::set_bonuses::night_times(1.34);
    assert!((changeling_seconds(&changeling, 1, false, times) - 60.0 * 1.876).abs() < 1e-3);
    // Her day arts by day, her night arts by night (1025, 1027, 1029 to 1041), the others in
    // either, 1023 too (#4222).
    assert!(in_form(1022, VAMPIRESS_BY_DAY));
    assert!(!in_form(1022, VAMPIRESS_BY_NIGHT));
    assert!(in_form(1023, VAMPIRESS_BY_NIGHT));
    assert!(in_form(1023, VAMPIRESS_BY_DAY));
    assert!(in_form(1038, VAMPIRESS_BY_NIGHT));
    assert!(!in_form(1073, VAMPIRESS_BY_NIGHT));
    assert!(!in_form(1030, VAMPIRESS_BY_DAY));
    assert!(in_form(1030, VAMPIRESS_BY_NIGHT));
    assert!(in_form(1043, 4));
    assert!(in_form(1030, 4));
    let night: Vec<u16> = (1000..1100).filter(|&art| night_art(art)).collect();
    let mut want = vec![1025, 1027];
    want.extend(1029..=1041);
    assert_eq!(night, want);
    let day: Vec<u16> = (1000..1100).filter(|&art| day_art(art)).collect();
    assert_eq!(day, [1022, 1024, 1026, 1028, 1073, 1074, 1075, 1076]);
    for art in 1000..1100 {
        assert_eq!(in_form(art, VAMPIRESS_BY_DAY), !night_art(art));
        assert_eq!(in_form(art, VAMPIRESS_BY_NIGHT), !day_art(art));
    }
}

#[test]
fn the_night_form_marks_every_four_seconds_and_the_sun_burns_a_twentieth_at_the_skill_of_her_level()
{
    // 150 gathered each 0.3 s: the fourteenth step reaches 2,000 and marks, keeping the rest.
    let mut gathered = 0;
    let mut marks = Vec::new();
    for step in 1..=14 {
        let (next, marked) = sun_tick(gathered, 0.3);
        gathered = next;
        if marked {
            marks.push(step);
        }
    }
    assert_eq!((gathered, marks), (100, vec![14]));
    assert_eq!(sun_tick(1_875, 0.25), (0, true));
    assert_eq!(sun_tick(1_999, 0.0), (1_999, false));
    // Each step's gathering whole, the fraction lost: 1.95 gathers 1.
    assert_eq!(sun_tick(0, 0.0039), (1, false));
    // Seen: 1022 and the skill 20 at 1, `f` 0.5, her health of 133 burnt by 6.
    assert_eq!(sunburn(133, 1, 1), Some(6));
    // A higher skill shrinks it as `f²`: 0.25 of 400 takes ⌊80/16⌋.
    assert_eq!(sunburn(400, 1, 3), Some(5));
    // No skill: `f` 0.9999, 19 of 100.
    assert_eq!(sunburn(100, 4, 0), Some(19));
    // At least 1, at most all but 1: never her death.
    assert_eq!(sunburn(3, 1, 1), Some(1));
    assert_eq!(sunburn(1, 1, 1), Some(0));
    // None of no health, of no level of 1022, or at `f` 0.03 and below: the skill 32 times her
    // level burns, 33 times not.
    assert_eq!(sunburn(0, 1, 1), None);
    assert_eq!(sunburn(100, 0, 0), None);
    assert_eq!(sunburn(100, 0, 5), None);
    assert_eq!(sunburn(1_000, 2, 64), Some(1));
    assert_eq!(sunburn(1_000, 2, 66), None);
    assert_eq!(SUN_SKILL, 20);
}

#[test]
fn the_backbreaker_takes_up_the_small_of_five_classes_alone() {
    // A goblin warrior (the class 8) and an undead (5), a hireling (7), an elf (12), the class 14.
    for class in [5, 7, 8, 12, 14] {
        assert!(backbreaker_takes(76, class, false));
    }
    // A demon (9), an animal (6), a monster (2), none.
    for class in [2, 6, 9, 0] {
        assert!(!backbreaker_takes(76, class, false));
    }
    // A big type, and one taller than 260 (280), none; one of 230, taken.
    assert!(!backbreaker_takes(76, 8, true));
    assert!(!backbreaker_takes(52, 8, false));
    assert!(backbreaker_takes(49, 8, false));
}

#[test]
fn the_backbreaker_holds_its_target_and_lets_it_go_at_its_point() {
    assert_eq!(style(1010), Some(Style::Backbreaker));
    // The slot 202 whatever he holds.
    for class in [0, 1, 2, 3, 8] {
        assert_eq!(
            action(2, Style::Backbreaker, class).map(|a| (a.clip, a.rate, a.fixed)),
            Some((ArtClip::Slot(202), 1.0, true))
        );
    }
    assert_eq!(backbreaker_lets_go(1), 0.5);
    assert_eq!(backbreaker_lets_go(3), 0.7);
    // `2·L' + 3 − M` from 5 to 10.
    assert_eq!(backbreaker_hold(1, 1), 5.0);
    assert_eq!(backbreaker_hold(5, 4), 9.0);
    assert_eq!(backbreaker_hold(20, 1), 10.0);
    assert!((backbreaker_factor(3) - 1.3).abs() < 1e-6);
    // `100·L/M`: always on one of its level or below, a boss's times 0.769.
    assert!(backbreaker_holds(1, 1, false, 99));
    // A roll equal to `100·L/M` keeps it held, only one above lets it go (#3625).
    assert!(backbreaker_holds(1, 4, false, 25));
    assert!(!backbreaker_holds(1, 4, false, 26));
    assert!(backbreaker_holds(1, 4, false, 24));
    assert!(!backbreaker_holds(1, 1, true, 77));
    assert_eq!(made_from(80, 70.0), Some((80.0, 10.0)));
}

#[test]
fn the_right_button_makes_the_art_of_the_form() {
    // The Vampiress's of her form.
    assert_eq!(right_button(1023, VAMPIRESS_BY_DAY, |_| false), 1022);
    assert_eq!(right_button(1022, VAMPIRESS_BY_NIGHT, |_| false), 1023);
    assert_eq!(right_button(1030, VAMPIRESS_BY_DAY, |_| false), 1030);
    // The Daemon's second while her first's effect holds, else the first.
    assert_eq!(right_button(1091, 9, |_| false), 1094);
    assert_eq!(right_button(1094, 9, |_| false), 1094);
    assert_eq!(right_button(1094, 9, |key| key == 1094), 1091);
    assert_eq!(right_button(1091, 9, |key| key == 1094), 1091);
    assert_eq!(right_button(1092, 9, |key| key == 1097), 1092);
    assert_eq!(right_button(1092, 9, |_| false), 1097);
    assert_eq!(right_button(1012, 2, |_| true), 1012);
}

#[test]
fn the_vampiresss_bloodlust_raises_her_strikes_by_night() {
    // From none her first strike takes it to 11, which adds 11/65 of a strike's damage.
    assert!((bloodlust_rises(0.0) - 11.0).abs() < 1e-4);
    assert_eq!(bloodlust_damage(30, 11.0), 35);
    // It grows to its most: from 90, 110; above 90 it stays.
    assert!((bloodlust_rises(90.0) - 110.0).abs() < 1e-3);
    assert_eq!(bloodlust_rises(100.0), 100.0);
    assert_eq!(bloodlust_damage(30, 110.0), 80);
    assert_eq!(bloodlust_damage(30, 0.0), 30);
    assert!((frenzy_falls(11.0, BLOODLUST_FALLS, 1.0, false) - 6.0).abs() < 1e-5);
}

#[test]
fn the_dwarfs_frenzy_quickens_his_attack() {
    assert_eq!(style(1082), Some(Style::Frenzy));
    assert_eq!(
        action(8, Style::Frenzy, 0).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(157), 1.0, true))
    );
    let record = WeaponArt {
        factor: [39.0, 1.0],
        value_58: [28.0, 2.0],
        value_60: [5, 27],
        value_68: [3, 0],
        ..weapon_art(1082, [20.0, 12.0], 0)
    };
    // Seen at level 4: the effect 47 of the whole value 36 and the value 5 for 43 s; its list
    // word, the berserk's per cent, 27 + 3·4.
    let boon = boon(&record, 4, 1.0).expect("1082 is a boon");
    assert_eq!(boon.point, 0.1);
    let (effect, seconds) = boon.effects[0];
    assert_eq!(
        (
            effect.id,
            effect.whole,
            effect.value,
            effect.art,
            effect.level
        ),
        (FRENZY, 36, 5.0, 1082, 39)
    );
    assert_eq!(berserk(&record, 1), 30);
    assert_eq!(seconds, 43.0);
    // Seen: 12 after his first strike; 10.18 rose to about 18.05 at the next.
    assert!((frenzy_rises(0.0, 36) - 12.0).abs() < 1e-5);
    assert!((frenzy_rises(10.18, 36) - 18.79).abs() < 0.01);
    assert_eq!(frenzy_rises(40.0, 36), 36.0);
    // 1 a second while he fights, 5 once he does not, and 0 at the least.
    assert!((frenzy_falls(20.0, 5.0, 0.5, true) - 19.5).abs() < 1e-5);
    assert!((frenzy_falls(20.0, 5.0, 0.5, false) - 17.5).abs() < 1e-5);
    assert_eq!(frenzy_falls(1.0, 5.0, 0.5, false), 0.0);
    assert_eq!(quickened(140.0, 25.7, None), 165.0);
    assert_eq!(quickened(210.0, 25.7, None), 220.0);
    // Kampfdaemonbremse (`Balance.bin +0x1270`, `0x584FE0`): applies only to the Daemon (type 9)
    // while an effect keyed by 1097 (`0x449`) holds, multiplying the truncated speed before the
    // 220 cap.
    assert_eq!(daemon_brake(9, true, 0.5), Some(0.5));
    assert_eq!(daemon_brake(9, false, 0.5), None);
    assert_eq!(daemon_brake(8, true, 0.5), None);
    assert_eq!(daemon_brake(10, true, 0.5), None);
    assert_eq!(quickened(260.0, 0.0, daemon_brake(9, true, 0.5)), 130.0);
    assert_eq!(quickened(260.0, 0.0, daemon_brake(9, false, 0.5)), 220.0);
    assert_eq!(quickened(140.5, 0.0, Some(0.5)), 70.0);
    assert_eq!(quickened(150.0, 0.0, Some(2.0)), 220.0);
    // `Balance.bin` key `Kampfdaemonbremse` flows into `fight::Rules::daemon_brake`.
    assert_eq!(crate::fight::Rules::default().daemon_brake(), 1.0);
    let balance = opensacred_data::tables::Balance {
        variables: vec![opensacred_data::tables::BalanceVariable {
            name: "Kampfdaemonbremse".to_owned(),
            offset: 0,
            value: opensacred_data::tables::BalanceValue::F32(0.5),
        }],
        ..opensacred_data::tables::Balance::default()
    };
    assert_eq!(crate::fight::Rules::of(Some(&balance)).daemon_brake(), 0.5);
}

#[test]
fn the_special_arrows_are_shots() {
    assert_eq!(style(1004), Some(Style::Arrow));
    assert_eq!(style(1007), Some(Style::Arrow));
    let dumdum = WeaponArt {
        factor: [2.35, 0.35],
        ..weapon_art(1004, [7.0, 5.5], 0)
    };
    assert!((factor(&dumdum, 1) - 2.7).abs() < 1e-5);
    let club = WeaponArt {
        value_60: [15, 0],
        ..weapon_art(1007, [7.0, 4.2], 0)
    };
    assert_eq!(club_knockback(&club, 1), 15);
    assert_eq!(club_knockback(&club, 9), 15);
    assert_eq!(style(1008), Some(Style::Arrow));
    let blade = WeaponArt {
        factor: [5.66, 0.35],
        value_58: [0.7, 0.05],
        ..weapon_art(1008, [10.0, 6.0], 0)
    };
    let (seconds, factor) = blades(&blade, 2);
    assert!((seconds - 6.36).abs() < 1e-5 && (factor - 0.8).abs() < 1e-6);
}

#[test]
fn the_deaths_kiss_curses_attack_and_defence() {
    assert_eq!(style(1033), Some(Style::Kiss));
    assert_eq!(
        action(VAMPIRESS_BY_NIGHT, Style::Kiss, 0).map(|a| (a.clip, a.rate)),
        Some((ArtClip::Slot(148), 1.0))
    );
    let kiss = WeaponArt {
        factor: [1.0, 0.1],
        ..weapon_art(1033, [12.0, 8.0], 32)
    };
    assert!((curse(&kiss, 1) + 0.909_09).abs() < 1e-4);
    assert!((curse(&kiss, 9) + 0.526_31).abs() < 1e-4);
}

#[test]
fn the_domination_holds_its_target_by_its_level() {
    assert_eq!(style(1024), Some(Style::Dominate));
    assert_eq!(style(1025), Some(Style::Dominate));
    assert_eq!(
        action(VAMPIRESS_BY_DAY, Style::Dominate, 1).map(|a| (a.clip, a.rate)),
        Some((ArtClip::Slot(149), 1.0))
    );
    let day = WeaponArt {
        factor: [17.0, 3.0],
        ..weapon_art(1024, [20.0, 12.0], 32)
    };
    assert_eq!(domination_seconds(&day, 1, 1), 20.0);
    assert_eq!(domination_seconds(&day, 1, 5), 20.0);
    // Above 5L, times 5L/M.
    assert_eq!(domination_seconds(&day, 1, 10), 10.0);
}

#[test]
fn the_bats_come_of_their_type_by_her_level_and_the_sectors() {
    assert_eq!([1035, 1036, 1037].map(style), [Some(Style::Bats); 3]);
    assert_eq!(
        action(VAMPIRESS_BY_NIGHT, Style::Bats, 1).map(|a| (a.clip, a.rate)),
        Some((ArtClip::Slot(145), 1.0))
    );
    assert_eq!([1035, 1036, 1037].map(bat), [594, 595, 596]);
    // All three by the floats compiled in, whatever their records' factors, 1035's `5·L` too
    // (#4101, #5449); the level 0 keeps one.
    assert_eq!(
        [0, 1, 3, 4, 7, 8, 21, 22, 100].map(bats_most),
        [1, 1, 1, 2, 2, 3, 3, 4, 4]
    );
    // Seen: bats of the level 37 at 64,41 for her of level 1 with the art at 1 and of level 30
    // with it at 10; and a bat of level 2 at her level 1 at 3274,2530 (#4101).
    assert_eq!(bat_level(1, 37), 37);
    assert_eq!(bat_level(30, 37), 37);
    assert_eq!(bat_level(1, 2), 2);
    assert_eq!(bat_level(12, 3), 12);
    assert_eq!(bat_level(0, 0), 1);
    assert_eq!(hire_middle(0, 0), 1);
    assert_eq!(hire_middle(0, 1), 1);
    assert_eq!(hire_middle(2, 2), 1);
    assert_eq!(hire_middle(0, 2), 1);
    assert_eq!(hire_middle(1, 3), 2);
    assert_eq!(hire_middle(3, 5), 4);
    assert_eq!(hire_middle(10, 20), 15);
    assert_eq!(bat_level(1, hire_middle(2, 2)), 1);
    assert_eq!([594, 595, 596].map(bat_mark), [0x100, 0x80, 0x200]);
}

#[test]
fn the_blood_bat_feeds_her_half_its_strike_and_the_guarding_bats_take_her_damage() {
    // Seen: its strike of 175 fed her 87 (#4103).
    assert_eq!([feed(0), feed(1), feed(2), feed(175)], [0, 0, 1, 87]);
    // Seen: a strike of 5 at her taken from the bat's 1,176, her health given it back.
    let mut bats = [1_176];
    assert_eq!(guard(5, &mut bats), (1, 5));
    assert_eq!(bats, [1_171]);
    // A strike as great as the bat's health is lifted by its health, which it keeps.
    let mut bats = [10];
    assert_eq!(guard(10, &mut bats), (1, 10));
    assert_eq!(bats, [10]);
    // A second bat takes the rest, and the taken is the rest alone (`0x54E618`).
    let mut bats = [10, 100];
    assert_eq!(guard(30, &mut bats), (2, 20));
    assert_eq!(bats, [10, 80]);
    let mut bats = [10, 5];
    assert_eq!(guard(30, &mut bats), (2, 15));
    assert_eq!(bats, [10, 5]);
}

#[test]
fn the_traps_are_thrown_of_their_spells_records() {
    assert_eq!(
        [1049, 1050, 1051, 1052, 1053].map(style),
        [Some(Style::Trap); 5]
    );
    assert_eq!(
        action(4, Style::Trap, 1).map(|a| (a.clip, a.rate, a.fallback)),
        Some((ArtClip::Slot(109), 1.0, Some(84)))
    );
    assert_eq!(
        [1049, 1050, 1051, 1052, 1053].map(trap_spell),
        [45, 6, 48, 12, 46]
    );
    // The ball's arc: 0 at its ends, 60 at its middle.
    assert_eq!(
        [ball_rise(0.0), ball_rise(0.5), ball_rise(1.0)],
        [0.0, 60.0, 0.0]
    );
    assert_eq!(confusion_seconds(1, 1), 3.0);
    assert_eq!(confusion_seconds(1, 10), 1.5);
    assert!(fog_takes(1, 8, false) && !fog_takes(1, 9, false) && !fog_takes(5, 1, true));
}

#[test]
fn every_bleeding_strikes_as_an_effects_tick_but_the_kisss() {
    // docs/re/fight.md, "The rare effects": the second word 17 unless the entry's key is 1033.
    assert!(!bleed_ticks(KISS));
    assert!(bleed_ticks(0) && bleed_ticks(1032));
}

#[test]
fn the_arts_skills_of_the_flag_1_raise_their_own_arts_casts_rate() {
    // docs/re/arts.md, "The regeneration": the skills 1, 15 to 19, 26, 28 and 29.
    assert!(raises_casts(1, 13) && raises_casts(19, 42) && raises_casts(29, 55));
    assert!(raises_casts(26, 1047) && raises_casts(28, 1033));
    assert!(!raises_casts(20, 1023) && !raises_casts(27, 1047) && !raises_casts(31, 55));
    assert!(!raises_casts(1, 1000) && !raises_casts(15, 13));
}

#[test]
fn the_kiss_sends_a_skull_whose_curse_bleeds_its_value_about_once_a_second() {
    let kiss = WeaponArt {
        factor: [1.0, 0.1],
        value_58: [8.0, 0.5],
        ..weapon_art(1033, [12.0, 8.0], 32)
    };
    assert_eq!(skull_life(&kiss, 1), 8.5);
    // Seen: the effect 23 of 11 at the level 1 and 19 at 9.
    assert!((bleed_value(&kiss, 1) - 11.0).abs() < 1e-4);
    assert!((bleed_value(&kiss, 9) - 19.0).abs() < 1e-4);
    // At 60 frames a second the first strike comes after about 1 s, of v − 1 or v.
    let (mut whole, mut struck) = (0, Vec::new());
    for frame in 1..=180 {
        let (next, strike) = bleed(whole, 19.0, 1.0 / 60.0);
        whole = next;
        if let Some(damage) = strike {
            struck.push((frame, damage));
        }
    }
    assert_eq!(struck.first().map(|&(frame, _)| frame), Some(61));
    assert!(
        struck
            .iter()
            .all(|&(_, damage)| (18..=19).contains(&damage))
    );
    assert_eq!(struck.len(), 3);
}

#[test]
fn the_master_bite_turns_a_weak_creature_over_for_its_seconds() {
    assert_eq!(style(1031), Some(Style::MasterBite));
    assert_eq!(
        action(VAMPIRESS_BY_NIGHT, Style::MasterBite, 1).map(|a| (a.clip, a.rate)),
        Some((ArtClip::Slot(154), 1.0))
    );
    let bite = WeaponArt {
        value_58: [12.0, 3.0],
        ..weapon_art(1031, [20.0, 12.0], 64)
    };
    // Seen: 15 s at level 1.
    assert_eq!(master_bite_seconds(&bite, 1), 15.0);
    // Below 0.4·l + 5·L: 5.4 for her level 1 at the bite's 1.
    assert!(master_bites(false, 5, false, 1, 1));
    assert!(!master_bites(false, 6, false, 1, 1));
    assert!(!master_bites(false, 5, true, 1, 1));
    assert!(!master_bites(true, 1, false, 1, 1));
    // Below the bound alone: 0.4·5 + 5·1 = 7 refuses 7; at the level 2 it is 12.
    assert!(!master_bites(false, 7, false, 5, 1));
    assert!(master_bites(false, 11, false, 5, 2));
}

#[test]
fn the_awakening_raises_a_dead_creature_for_twice_its_factor() {
    assert_eq!(style(1034), Some(Style::Raise));
    assert_eq!(
        action(VAMPIRESS_BY_NIGHT, Style::Raise, 1).map(|a| (a.clip, a.rate)),
        Some((ArtClip::Slot(150), 1.0))
    );
    assert_eq!(action(VAMPIRESS_BY_DAY, Style::Raise, 1), None);
    let awakening = WeaponArt {
        factor: [27.0, 3.0],
        ..weapon_art(1034, [20.0, 12.0], 64)
    };
    // 60 s at level 1.
    assert_eq!(raised_seconds(&awakening, 1), 60.0);
    assert_eq!(raised_level(1, 1), 3);
    assert_eq!(raised_level(10, 2), 10);
    assert!(raises(2, 76, false, false));
    assert!(!raises(2, 76, true, false));
    assert!(!raises(2, 76, false, true));
    assert!(!raises(10, 76, false, false));
    assert!(!raises(2, 55, false, false));
}

#[test]
fn the_spider_arrow_makes_spiders_by_its_values_at_most_of_the_heros_level() {
    assert_eq!(style(1006), Some(Style::Arrow));
    let arrow = WeaponArt {
        value_60: [10, 130],
        value_68: [50, 20],
        ..weapon_art(1006, [20.0, 12.0], 32)
    };
    // 2 at level 1, 4 at 5, 5 at 10 and still at 28, 6 from 29.
    assert_eq!(
        [1, 5, 10, 28, 29].map(|l| spiders(&arrow, l, 999).0),
        [2, 4, 5, 5, 6]
    );
    assert_eq!(spiders(&arrow, 1, 99).1, 5);
    assert_eq!(spiders(&arrow, 4, 7).1, 7);
    assert_eq!(
        spiders_word(crate::ways::constructed(SPIDER, 0)),
        0x100_4000
    );
    assert_eq!(spiders_word(SPIDERS_FLAGS), SPIDERS_FLAGS);
}

#[test]
fn the_call_of_the_wolf_summons_near_its_point_a_wolf_of_her_level() {
    assert_eq!(style(1026), Some(Style::Summon));
    assert_eq!(style(1027), Some(Style::Summon));
    assert_eq!(
        action(VAMPIRESS_BY_DAY, Style::Summon, 1).map(|a| (a.clip, a.rate)),
        Some((ArtClip::Slot(147), 1.0))
    );
    // ⌊0.4·l + ⌊k·L⌋⌋: 2.5 by day, 3.0 by night.
    assert_eq!(wolf_level(1, 1, false), 2);
    assert_eq!(wolf_level(1, 1, true), 3);
    assert_eq!(wolf_level(10, 3, false), 11);
    assert_eq!(wolf_level(10, 3, true), 13);
    // The first radius that a way reaches, its point within r/2 of the call's along each axis.
    let mut rng = Rng::of(51, 39, 0);
    let mut radii = Vec::new();
    let at = summoning_point([1000.0, 1000.0], &mut rng, |[x, y]| {
        radii.push(((x - 1000.0).abs(), (y - 1000.0).abs()));
        radii.len() == 3
    });
    let [x, y] = at.expect("the third radius is reached");
    assert!((x - 1000.0).abs() <= 30.0 && (y - 1000.0).abs() <= 30.0);
    assert!(radii[0].0 <= 10.0 && radii[0].1 <= 10.0);
    assert_eq!(summoning_point([0.0, 0.0], &mut rng, |_| false), None);
}

#[test]
fn the_blood_bite_drains_its_factor_from_its_target() {
    assert_eq!(style(1030), Some(Style::Bite));
    assert_eq!(
        action(VAMPIRESS_BY_NIGHT, Style::Bite, 0).map(|a| (a.clip, a.rate)),
        Some((ArtClip::Slot(144), 1.0))
    );
    assert_eq!(action(VAMPIRESS_BY_DAY, Style::Bite, 0), None);
    let bite = WeaponArt {
        factor: [10.0, 20.0],
        ..weapon_art(1030, [9.0, 6.0], 32)
    };
    assert_eq!(bite_drain(&bite, 1), 30);
    assert_eq!(bite_drain(&bite, 5), 110);
}

#[test]
fn the_claw_jump_strikes_and_holds_the_creatures_about_her_landing() {
    assert_eq!(style(1032), Some(Style::Jump));
    assert_eq!(
        action(VAMPIRESS_BY_NIGHT, Style::Jump, 0).map(|a| a.clip),
        Some(ArtClip::Slot(153))
    );
    assert_eq!(jump_points(VAMPIRESS_BY_NIGHT), [0.8, 0.35]);
    let claw = WeaponArt {
        factor: [190.0, 10.0],
        value_58: [5.0, 10.0],
        ..weapon_art(1032, [9.0, 6.0], 32)
    };
    assert_eq!(claw_quake(&claw, 1), (200.0, 15.0));
    assert_eq!(claw_quake(&claw, 3), (220.0, 35.0));
}

#[test]
fn the_dash_leaves_her_figure_every_thirty_steps_behind_her() {
    let anywhere = |_: [f32; 2]| true;
    // Seen 2026-12-04 (#4126): a line of an extent of 76 run whole, the figures at the points
    // after 1, 31 and 61 steps, none at her landing on the goblin's place.
    let seen = dash(
        [221_826.0, 142_616.0],
        [221_750.0, 142_692.0],
        425,
        anywhere,
    );
    assert_eq!(
        seen.figures,
        [
            [221_825.0, 142_617.0],
            [221_795.0, 142_647.0],
            [221_765.0, 142_677.0]
        ]
    );
    assert_eq!(seen.end, [221_750.0, 142_692.0]);
    // Seen: a dash ended by its reach at its 450th count along the screen's horizontal left 15
    // figures, the counts 0 to 420, none at her landing.
    let ended = dash([0.0, 0.0], [600.0, -600.0], 425, anywhere);
    assert_eq!(ended.figures.len(), 15);
    assert_eq!(ended.figures[1], [31.0, -31.0]);
    assert_eq!(ended.figures[14], [421.0, -421.0]);
    assert_eq!(ended.end, [451.0, -451.0]);
    // Along the longer axis, the other following by Bresenham's error (halves up where the first
    // axis is longer, down where the second is).
    assert_eq!(
        dash([10.0, 20.0], [100.0, 50.0], 425, anywhere).figures,
        [[11.0, 20.0], [41.0, 30.0], [71.0, 40.0]]
    );
    assert_eq!(
        dash([0.0, 0.0], [60.0, 1.0], 425, anywhere).figures,
        [[1.0, 0.0], [31.0, 1.0]]
    );
    assert_eq!(
        dash([0.0, 0.0], [1.0, 60.0], 425, anywhere).figures,
        [[0.0, 1.0], [1.0, 31.0]]
    );
    // Exact half at step 31 of 62: rounds up when the first axis is longer, down when the second is.
    assert_eq!(
        dash([0.0, 0.0], [62.0, 1.0], 425, anywhere).figures,
        [[1.0, 0.0], [31.0, 1.0], [61.0, 1.0]]
    );
    assert_eq!(
        dash([0.0, 0.0], [1.0, 62.0], 425, anywhere).figures,
        [[0.0, 1.0], [0.0, 31.0], [1.0, 61.0]]
    );
    assert_eq!(
        dash([0.0, 0.0], [62.0, -1.0], 425, anywhere).figures,
        [[1.0, 0.0], [31.0, -1.0], [61.0, -1.0]]
    );
    // A line of an extent of one more than a multiple of 30 has a figure at her landing; none
    // for a dash of no step.
    let whole = dash([0.0, 0.0], [0.0, -61.0], 425, anywhere);
    assert_eq!(whole.figures, [[0.0, -1.0], [0.0, -31.0], [0.0, -61.0]]);
    assert_eq!(whole.end, [0.0, -61.0]);
    assert_eq!(
        dash([5.0, 5.0], [5.0, 5.0], 0, anywhere),
        Dash {
            end: [5.0, 5.0],
            figures: Vec::new()
        }
    );
    assert_eq!(DASH_SPARKS, 0xFF84_2222);
}

#[test]
fn the_dash_puts_the_vampiress_at_its_point_within_its_reach() {
    assert_eq!(style(1028), Some(Style::Dash));
    assert_eq!(style(1029), Some(Style::Dash));
    assert_eq!(
        action(VAMPIRESS_BY_DAY, Style::Dash, 1).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(144), DASH_RATE, true))
    );
    let day = WeaponArt {
        value_60: [400, 25],
        launch: 0,
        distance: 0,
        ..weapon_art(1028, [4.0, 3.0], 32)
    };
    let night = WeaponArt {
        value_60: [500, 50],
        ..day.clone()
    };
    assert_eq!(dash_reach(&day, 1), 425);
    assert_eq!(dash_reach(&night, 2), 600);
    // Along the longer axis to the first thirtieth count beyond the reach where she may stand,
    // on its point a step on: seen, the screen's horizontal of the level 1 ends 451 off along each
    // axis.
    let anywhere = |_: [f32; 2]| true;
    let end =
        |from, to, reach, stands: &dyn Fn([f32; 2]) -> bool| dash(from, to, reach, stands).end;
    assert_eq!(
        end([0.0, 0.0], [600.0, -600.0], 425, &anywhere),
        [451.0, -451.0]
    );
    assert_eq!(
        end([10.0, 20.0], [610.0, 320.0], 425, &anywhere),
        [461.0, 246.0]
    );
    // At the reach itself, not beyond it, the line goes on.
    assert_eq!(end([0.0, 0.0], [0.0, 900.0], 450, &anywhere), [0.0, 481.0]);
    // Within the reach, at the action's point; and there where no step beyond it may be stood on.
    assert_eq!(
        end([0.0, 0.0], [300.0, 100.0], 425, &anywhere),
        [300.0, 100.0]
    );
    let short_of = |x: f32| move |at: [f32; 2]| at[0] < x;
    assert_eq!(
        end([0.0, 0.0], [900.0, 0.0], 425, &short_of(450.0)),
        [900.0, 0.0]
    );
    assert_eq!(
        end([0.0, 0.0], [900.0, 0.0], 425, &|at| at[0] >= 500.0),
        [511.0, 0.0]
    );
    // The last count short of the line's extent is the last tried, the point itself its end; a
    // count that may not be stood on beyond the reach has its figure.
    let tried = dash([0.0, 0.0], [480.0, 0.0], 425, |at| at[0] != 451.0);
    assert_eq!(tried.end, [480.0, 0.0]);
    assert_eq!(tried.figures.last(), Some(&[451.0, 0.0]));
    assert_eq!(
        end([0.0, 0.0], [480.5, 0.0], 425, &|at| at[0] != 451.0),
        [480.5, 0.0]
    );
    assert_eq!(end([5.0, 5.0], [5.0, 5.0], 0, &anywhere), [5.0, 5.0]);
    assert!(in_form(1028, VAMPIRESS_BY_DAY) && !in_form(1028, VAMPIRESS_BY_NIGHT));
}

#[test]
fn the_panther_leaps_to_its_point_within_its_reach() {
    assert_eq!(style(1043), Some(Style::Panther));
    assert_eq!(
        action(4, Style::Panther, 1).map(|a| (a.clip, a.fixed)),
        Some((ArtClip::Slot(182), true))
    );
    // 1043's record: `[+0x50]` 400 + 50·L.
    let panther = WeaponArt {
        factor: [400.0, 50.0],
        launch: 3,
        distance: 0,
        ..weapon_art(1043, [4.0, 2.0], 8)
    };
    assert_eq!(panther_reach(&panther, 1), 450);
    assert_eq!(panther_reach(&panther, 3), 550);
    // The rate by the reach: 6 − 4.545 at 450, 1 beyond 500.
    assert!((panther_rate(450) - 1.4545).abs() < 1e-3);
    assert_eq!(panther_rate(550), 1.0);
    assert_eq!(panther_rate(5), 5.0);
    // Within the reach the point itself; beyond it, brought to the reach; far, to the reach.
    assert_eq!(
        panther_point([0.0, 0.0], [300.0, 0.0], 450, false),
        [300.0, 0.0]
    );
    assert_eq!(
        panther_point([0.0, 0.0], [900.0, 0.0], 450, false),
        [450.0, 0.0]
    );
    assert_eq!(
        panther_point([0.0, 0.0], [300.0, 0.0], 450, true),
        [450.0, 0.0]
    );
    assert_eq!(
        panther_point([10.0, 10.0], [10.0, 10.0], 450, false),
        [10.0, 10.0]
    );
}

#[test]
fn the_multi_shot_gives_its_arrows_by_the_level() {
    assert_eq!(style(1005), Some(Style::Volley));
    // 1005's record: `[+0x50]` 50 + 144·L, `[+0x58]` 77 + 20·L, `[+0x60]` 20.
    let multi = WeaponArt {
        factor: [50.0, 144.0],
        value_58: [77.0, 20.0],
        value_60: [20, 0],
        launch: 0,
        distance: 0,
        ..weapon_art(1005, [20.0, 12.0], 0x10)
    };
    let arrows = |level| volley(&multi, level).0.whole;
    assert_eq!((arrows(1), arrows(10), arrows(18)), (2, 5, 6));
    let (effect, seconds) = volley(&multi, 1);
    assert_eq!((effect.id, effect.art, seconds), (0x15, 1005, 20.0));
}

#[test]
fn the_daemons_forms_replace_each_other() {
    assert_eq!(style(1097), Some(Style::Form));
    assert_eq!(style(1100), Some(Style::Form));
    assert_eq!(
        action(9, Style::Form, 0).map(|a| (a.clip, a.fixed)),
        Some((ArtClip::Slot(160), true))
    );
    let record = |id, value_60, value_68| WeaponArt {
        factor: [44.0, 1.0],
        value_58: [10.0, 20.0],
        value_60,
        value_68,
        launch: 2,
        distance: 0,
        ..weapon_art(id, [30.0, 12.0], 0x80_0000)
    };
    let fierce = form(&record(1097, [15, 5], [15, 5]), 1).unwrap();
    let ids: Vec<(u32, u32, f32)> = fierce
        .effects
        .iter()
        .map(|(e, s)| (e.id, e.art, *s))
        .collect();
    assert_eq!(
        ids,
        [
            (3, DAEMON_FORM, 45.0),
            (1, DAEMON_FORM, 45.0),
            (7, 1097, 45.0),
            (60, DAEMON_FORM, 45.0)
        ]
    );
    assert!((fierce.effects[0].0.value - 0.2).abs() < 1e-6);
    assert_eq!(fierce.replaces, [1094, 1097, 1098, 1099, 1100, DAEMON_FORM]);
    // Taken off as it starts too (`0x51C5F0`).
    assert_eq!(fierce.clears, fierce.replaces);
    let fire = form(&record(1098, [0, 0], [0, 871]), 1).unwrap();
    let (aura, resistance) = (fire.effects[0].0, fire.effects[1].0);
    // The effect 53 keyed by `0x4321`, the resistance by the form, its whole value its level.
    assert_eq!(
        (aura.id, aura.whole, aura.level, aura.art),
        (53, 1, 0x100, DAEMON_FORM)
    );
    assert_eq!(
        (resistance.id, resistance.art, resistance.whole),
        (8, 1098, 1)
    );
    assert!((aura.value - 0.871).abs() < 1e-6 && (resistance.value - 30.0).abs() < 1e-6);
    // The effect 53's whole value is the form's level, the power of its value (#4096).
    let tenth = form(&record(1098, [0, 0], [0, 871]), 10).unwrap();
    assert_eq!(tenth.effects[0].0.whole, 10);
    assert_eq!(tenth.effects[1].0.whole, 10);
    assert_eq!(fierce.effects[2].0.whole, 0);
    assert_eq!(
        form(&record(1099, [0, 0], [0, 871]), 1).unwrap().effects[1]
            .0
            .id,
        10
    );
    assert_eq!(
        form(&record(1100, [0, 0], [0, 871]), 1).unwrap().effects[1]
            .0
            .id,
        9
    );
    assert_eq!(
        form(&record(1097, [15, 5], [15, 5]), 200).unwrap().effects[0].1,
        180.0
    );
}

#[test]
fn the_daemons_boon_takes_his_forms_off_and_quickens_him() {
    assert_eq!(style(1094), Some(Style::Boon));
    assert_eq!(
        action(9, Style::Boon, 0).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(150), 1.0, true))
    );
    // 1094's record: `[+0x50]` 29 + L, `[+0x58]` 0.1 + 0.05·L, `[+0x60]` 108 + 2·L.
    let fury = WeaponArt {
        factor: [29.0, 1.0],
        value_58: [0.1, 0.05],
        value_60: [108, 2],
        launch: 5,
        distance: 0,
        ..weapon_art(1094, [20.0, 12.0], 0x80_0000)
    };
    let given = boon(&fury, 1, 1.0).unwrap();
    // At 0.7 of its clip, which its form's stance then cuts.
    assert_eq!((given.point, given.ends), (0.7, true));
    let effects: Vec<(u32, u32, f32)> = given
        .effects
        .iter()
        .map(|(e, s)| (e.id, e.art, *s))
        .collect();
    assert_eq!(
        effects,
        [
            (50, 1094, 30.0),
            (2, DAEMON_FORM, 30.0),
            (52, DAEMON_FORM, 30.0)
        ]
    );
    assert!((given.effects[1].0.value - 0.15).abs() < 1e-6);
    assert!((given.effects[2].0.value - 1.1).abs() < 1e-6);
    assert_eq!(given.clears, [1094, 1097, 1098, 1099, 1100, DAEMON_FORM]);
    assert_eq!(given.starts.len(), 1);
    // At most 180 s.
    assert_eq!(boon(&fury, 200, 1.0).unwrap().effects[0].1, 180.0);
    // Set 59 at 6 pieces: its time, held at 180, then `1 + 0.4·D` as long (#3136).
    let flight = crate::set_bonuses::flight_times(2.34);
    let longer = boon(&fury, 200, flight).unwrap();
    assert!((longer.effects[0].1 - 180.0 * 1.936).abs() < 1e-3);
    assert!(
        longer
            .effects
            .iter()
            .all(|(_, seconds)| (*seconds - 348.48).abs() < 1e-3)
    );
    assert_eq!(boon(&fury, 1, flight).unwrap().starts[0].1, 10.0);
}

#[test]
fn the_arrowproof_gives_its_maker_the_deflection() {
    assert_eq!(style(1045), Some(Style::Ward));
    assert_eq!(
        action(4, Style::Ward, 1).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(146), 1.0, true))
    );
    // 1045's record: `[+0x50]` 44 + L, `[+0x58]` 1 + 0.05·L.
    let proof = WeaponArt {
        factor: [44.0, 1.0],
        value_58: [1.0, 0.05],
        launch: 2,
        distance: 0,
        ..weapon_art(1045, [30.0, 12.0], 8)
    };
    let given = ward(&proof, 3).unwrap();
    assert_eq!(given.point, 0.8);
    let (effect, seconds) = given.effects[0];
    assert_eq!(
        (effect.id, effect.art, effect.level, seconds),
        (0x19, 1045, 3, 47.0)
    );
    // The spellproof the same, its effect the spells' deflection, of its own clip.
    assert_eq!(style(1046), Some(Style::WardSpells));
    assert_eq!(
        action(4, Style::WardSpells, 1).map(|a| (a.clip, a.rate)),
        Some((ArtClip::Slot(147), 1.0))
    );
    let spellproof = WeaponArt {
        id: 1046,
        ..proof.clone()
    };
    let (effect, seconds) = ward(&spellproof, 3).unwrap().effects[0];
    assert_eq!((effect.id, effect.art, seconds), (0x1A, 1046, 47.0));
    assert!((effect.value - 1.15).abs() < 1e-6);
    assert!(ward(&weapon_art(1047, [0.0; 2], 8), 1).is_none());
}

#[test]
fn the_viper_stuns_its_target_and_the_hostiles_about_it() {
    assert_eq!(style(1042), Some(Style::Viper));
    assert_eq!(
        action(4, Style::Viper, 1).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(148), 1.0, true))
    );
    // 1042's record: `[+0x50]` 148 + 2·L, `[+0x58]` 19.5 + 0.5·L.
    let viper_art = WeaponArt {
        factor: [148.0, 2.0],
        value_58: [19.5, 0.5],
        ..weapon_art(1042, [20.0, 12.0], 8)
    };
    assert_eq!(viper(&viper_art, 1), (150.0, 20.0));
    assert_eq!(viper(&viper_art, 10), (168.0, 24.5));
    assert_eq!(VIPER_LEFT, 0.2);
}

#[test]
fn the_roar_knocks_back_and_holds_the_hostiles_about_its_maker() {
    assert_eq!(style(1014), Some(Style::Roar));
    assert_eq!(
        action(2, Style::Roar, 1).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(149), 1.0, true))
    );
    // 1014's record: `[+0x50]` 150 + 10·L, `[+0x58]` 3 + 0.35·L, `[+0x60]` 50 + 3·L,
    // `[+0x68]` 20 and 18.
    let roar = WeaponArt {
        factor: [150.0, 10.0],
        value_58: [3.0, 0.35],
        value_60: [50, 3],
        value_68: [20, 18],
        launch: 2,
        distance: 0,
        ..weapon_art(1014, [10.0, 6.0], 2)
    };
    assert_eq!(roar_radius(&roar, 1), 160);
    assert_eq!(roar_radius(&roar, 10), 250);
    assert_eq!(roar_knockback(&roar, 1), 56);
    assert_eq!(roar_knockback(&roar, 10), 92);
    assert!((roar_hold(&roar, 1) - 3.35).abs() < 1e-6);
    assert!((roar_hold(&roar, 10) - 6.5).abs() < 1e-6);
    // At least 10.
    let weak = WeaponArt {
        value_60: [0, 0],
        value_68: [0, 20],
        ..roar
    };
    assert_eq!(roar_knockback(&weak, 1), 10);
}

#[test]
fn a_right_button_press_walks_while_its_art_is_not_ready_and_stops_where_it_is_refused() {
    // docs/re/arts.md, "The right button" (#5364): readiness first, the launch test after.
    let unasked = || -> bool { panic!("the launch test is asked of a ready art alone") };
    assert_eq!(click(false, false, unasked), Click::Walks);
    assert_eq!(click(false, true, unasked), Click::Nothing);
    assert_eq!(click(true, false, || false), Click::Stops);
    assert_eq!(click(true, true, || false), Click::Stops);
    assert_eq!(click(true, false, || true), Click::Makes);
    assert_eq!(click(true, true, || true), Click::Makes);
}

#[test]
fn an_arts_first_run_tests_its_way_for_the_launch_type_1_made_from_a_distance() {
    // docs/re/arts.md, "The maker's turn" (#5363): the classes' 130, 1010's 80.
    assert!(first_run_tests_way(1, 130));
    assert!(first_run_tests_way(1, 80));
    // Made where it stands, a jump's, or of another launch type: none.
    assert!(!first_run_tests_way(1, 0));
    assert!(!first_run_tests_way(1, -290));
    assert!(!first_run_tests_way(2, 130));
    assert!(!first_run_tests_way(0, 130));
}

#[test]
fn the_jump_flies_to_its_target_and_strikes_as_it_lands() {
    assert_eq!(style(1017), Some(Style::Jump));
    assert_eq!(
        action(1, Style::Jump, 1).map(|a| (a.clip, a.fixed)),
        Some((ArtClip::Slot(147), true))
    );
    // Made where she stands, whatever the record's distance of −330.
    assert_eq!(order_distance(1017, -330), 0);
    assert_eq!(order_distance(1003, -290), 0);
    assert_eq!(order_distance(1071, 130), 130);
    // The rate by the distance.
    assert_eq!(jump_rate(5), 5.0);
    assert_eq!(jump_rate(98), 5.0);
    assert_eq!(jump_rate(99), 4.0);
    assert_eq!(jump_rate(250), 3.0);
    assert_eq!(jump_rate(494), 1.0);
    assert_eq!(jump_rate(497), 1.0);
    assert_eq!(jump_rate(800), 1.0);
    // Short of the target by half the reach of 75, 37.
    let [x, y] = jump_landing([0.0, 0.0], [300.0, 400.0], Some(75));
    assert!((x - 277.8).abs() < 1e-3 && (y - 370.4).abs() < 1e-3);
    assert_eq!(
        jump_landing([0.0, 0.0], [300.0, 400.0], None),
        [300.0, 400.0]
    );
    // The arc: on the ground at both ends, 1/12 of the length at its middle.
    assert_eq!(jump_height(240.0, 0.0), 0.0);
    assert_eq!(jump_height(240.0, 0.5), 20.0);
    assert_eq!(jump_height(240.0, 1.0), 0.0);
    // The Seraphim's points and the Gladiator's.
    assert_eq!(jump_points(1), [0.75, 0.4]);
    assert_eq!(jump_points(2), [0.8, 0.6]);
}

#[test]
fn a_flight_tests_six_parts_of_its_way_and_a_heros_but_the_daemons_stops_at_a_wall() {
    let near = |a: &[f32], b: &[f32]| {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5)
    };
    let parts = |t: f32| flight_samples(t).collect::<Vec<_>>();
    // From t/15 by t/5, the last beyond t.
    assert!(near(&parts(0.75), &[0.05, 0.2, 0.35, 0.5, 0.65, 0.8]));
    assert!(near(&parts(0.3), &[0.02, 0.08, 0.14, 0.2, 0.26, 0.32]));
    // At its start none.
    assert!(parts(0.0).is_empty());
    // The heroes' types 1 to 8 stop, the Daemon's 9 and the creatures' go over.
    assert!(flight_stops(1) && flight_stops(8));
    assert!(!flight_stops(9) && !flight_stops(76));
}

#[test]
fn the_gladiators_jump_strikes_about_him_and_stuns() {
    assert_eq!(style(1003), Some(Style::Jump));
    assert_eq!(
        action(2, Style::Jump, 1).map(|a| (a.clip, a.fixed)),
        Some((ArtClip::Slot(144), true))
    );
    // 1003's record: `[+0x50]` 190 + 10·L, `[+0x58]` 1.8 + 0.2·L.
    let jump = WeaponArt {
        factor: [190.0, 10.0],
        value_58: [1.8, 0.2],
        distance: -290,
        ..weapon_art(1003, [9.0, 6.0], 2)
    };
    let (radius, factor) = jump_quake(&jump, 1);
    assert_eq!(radius, 200.0);
    assert!((factor - 2.0).abs() < 1e-6);
    assert_eq!(jump_stun(1), 4.0);
    assert_eq!(jump_stun(20), 23.0);
}

#[test]
fn the_whirling_blow_strikes_as_her_rundum_and_knocks_back() {
    assert_eq!(style(1020), Some(Style::Whirl));
    assert_eq!(
        action(1, Style::Whirl, 1).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(149), 1.0, true))
    );
    assert_eq!(action(1, Style::Whirl, 7), None);
    // `[+0x58]` 170 + 5·L.
    let whirl = WeaponArt {
        value_58: [170.0, 5.0],
        ..weapon_art(1020, [20.0, 12.0], 1)
    };
    assert_eq!(whirl_knockback(&whirl, 1), 175);
    assert_eq!(whirl_knockback(&whirl, 10), 220);
}

#[test]
fn the_hurled_blades_strike_what_the_blade_touches() {
    assert_eq!(style(1054), Some(Style::Blades));
    assert_eq!(
        action(1, Style::Blades, 1).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(148), 1.6, true))
    );
    // A goblin warrior's 25 and a blade's 50 (`items.pak +0x14` of 0).
    assert!(blade_touches(74.0, 25.0, 50.0));
    assert!(!blade_touches(75.0, 25.0, 50.0));
}

#[test]
fn the_hand_of_god_strikes_its_target_and_the_hostiles_within_the_reach() {
    assert_eq!(style(1012), Some(Style::Smite));
    assert_eq!(
        action(2, Style::Smite, 1).map(|a| (a.clip, a.fixed)),
        Some((ArtClip::Slot(146), true))
    );
    let creature = |id, distance| Candidate {
        id,
        distance,
        reach: 130,
        hostile: true,
        alive: true,
    };
    let others = [
        creature(0, 120),
        creature(1, 140),
        creature(2, 129),
        creature(3, 130),
    ];
    // Its target wherever it stands, the others strictly within the reach.
    assert_eq!(smitten(Some(1), &others, 130), [1, 0, 2]);
    assert_eq!(smitten(None, &others, 130), [0, 2]);
}

#[test]
fn the_seraphims_bfg_gives_her_its_effect_halfway_through_its_clip() {
    // GOG 2.28's 1018: `[+0x58]` 29.5 + 0.5·L, of the launch type 5.
    assert_eq!(style(1018), Some(Style::Boon));
    let bfg = WeaponArt {
        value_58: [29.5, 0.5],
        launch: 5,
        distance: 0,
        ..weapon_art(1018, [0.0; 2], 1)
    };
    // Seen at the level 1: the effect 16 of the whole value 1 for 30 s, keyed by 1018.
    let given = boon(&bfg, 1, 1.0).unwrap();
    assert_eq!(given.point, 0.5);
    assert_eq!(
        given
            .effects
            .iter()
            .map(|(e, s)| (e.id, e.whole, e.art, *s))
            .collect::<Vec<_>>(),
        [(BFG, 1, 1018, 30.0)]
    );
    assert_eq!(boon(&bfg, 7, 1.0).unwrap().effects[0].0.whole, 7);
    assert_eq!(boon(&bfg, 7, 1.0).unwrap().effects[0].1, 33.0);
    assert_eq!(
        action(1, Style::Boon, 1).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(149), 1.0, true))
    );
    // Refused while its effect or 1019's holds.
    assert_eq!(refused_while(1018), [1018, 1019]);
}

#[test]
fn the_seraphims_energy_bolts_give_her_their_effect_at_their_own_clip() {
    // GOG 2.28's 1019: `[+0x58]` 29.5 + 0.5·L, of the launch type 5.
    assert_eq!(style(1019), Some(Style::Bolts));
    let bolts = WeaponArt {
        value_58: [29.5, 0.5],
        launch: 5,
        distance: 0,
        ..weapon_art(1019, [0.0; 2], 1)
    };
    // Seen at the level 1: the effect 17 of the whole value 1 for 30 s, below 0.35 of its clip.
    let given = boon(&bolts, 1, 1.0).unwrap();
    assert_eq!(given.point, 0.65);
    // Its clip plays on to its end (`0x503B52`, #4065).
    assert!(!given.ends);
    assert_eq!(
        given
            .effects
            .iter()
            .map(|(e, s)| (e.id, e.whole, e.art, *s))
            .collect::<Vec<_>>(),
        [(RAILGUN, 1, 1019, 30.0)]
    );
    assert_eq!(
        action(1, Style::Bolts, 1).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(152), 1.0, true))
    );
    assert_eq!(refused_while(1019), [1018, 1019]);
}

#[test]
fn the_gladiators_glance_gives_a_whole_value_by_his_skill_and_strength() {
    // GOG 2.28's 1016: `[+0x50]` 3 + 7·L, `[+0x58]` 39.5 + 0.5·L, of the launch type 2.
    assert_eq!(style(1016), Some(Style::Glance));
    assert_eq!(
        action(2, Style::Glance, 1).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(150), 1.0, true))
    );
    let glance_art = WeaponArt {
        factor: [3.0, 7.0],
        value_58: [39.5, 0.5],
        launch: 2,
        distance: 0,
        ..weapon_art(1016, [0.0; 2], 2)
    };
    // Seen: a Gladiator of `a0` 33 and the skill 2 at 1, 1 + 0.12 + 33/200, gave 12 at the
    // level 1 for 40 s and 39 at the level 4 for 41.5 s.
    let factor = crate::fight::Rules::default().glance_factor(&[(1, 1), (2, 1)], 33.0);
    assert!((factor - 1.285).abs() < 1e-6, "{factor}");
    let given = |level| {
        glance(&glance_art, level, factor).map(|boon| {
            let (effect, seconds) = boon.effects[0];
            (boon.point, effect.id, effect.whole, effect.art, seconds)
        })
    };
    assert_eq!(given(1), Some((0.7, GLANCE, 12, 1016, 40.0)));
    assert_eq!(given(4), Some((0.7, GLANCE, 39, 1016, 41.5)));
    assert_eq!(glance(&weapon_art(1015, [0.0; 2], 2), 1, factor), None);
    // A new effect's count, 1,000, strikes at its second frame and then every 63 frames of
    // 16.67 ms (seen: 0.21 s after the effect, then every 1.07 to 1.12 s).
    let mut count = GLANCE_EVERY;
    let frame = 1.0 / 60.0;
    assert!(!glance_due(&mut count, frame, true));
    assert_eq!(count, 1016);
    assert!(glance_due(&mut count, frame, true));
    let next = (1..200).find(|_| glance_due(&mut count, frame, true));
    assert_eq!(next, Some(63));
    // Without hostiles it counts on and strikes at the first that comes.
    for _ in 0..200 {
        assert!(!glance_due(&mut count, frame, false));
    }
    assert!(glance_due(&mut count, frame, true));
    assert_eq!(glance_reach(1), 210.0);
}

#[test]
fn the_daemons_charge_flies_to_its_target_and_blasts_about_him() {
    // GOG 2.28's 1091: `[+0x50]` 1.35 + 0.15·L, `[+0x58]` 150 + 2·L, `[+0x60]` 400 and 20.
    assert_eq!(style(1091), Some(Style::Charge));
    assert_eq!(
        action(9, Style::Charge, 1).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(148), 1.0, true))
    );
    // Seen: 0.096 s and 13.4 for a goblin 134 off.
    let (time, peak) = charge_flight(134.0);
    assert!(
        (time - 0.0957).abs() < 1e-4 && (peak - 13.4).abs() < 1e-4,
        "{time} {peak}"
    );
    assert!((arc(13.4, 0.5) - 13.4).abs() < 1e-6 && arc(13.4, 1.0) == 0.0);
    assert!((jump_height(120.0, 0.5) - 10.0).abs() < 1e-6);
    let charge = WeaponArt {
        factor: [1.35, 0.15],
        value_58: [150.0, 2.0],
        value_60: [400, 20],
        distance: 0,
        ..weapon_art(1091, [0.0; 2], 9)
    };
    let blast = Blast::of(&charge, 1);
    assert_eq!((blast.most, blast.strength), (152.0, 20.0));
    assert!((blast.factor - 1.5).abs() < 1e-6);
    // Held at 400 from the level 126.
    assert_eq!(Blast::of(&charge, 200).most, 400.0);
    // Its radius grows to 0.75·R, taken whole, then falls by quarters.
    assert_eq!(blast.radius(0.0, 0.0), 0.0);
    assert_eq!(blast.radius(0.5, 0.0), 76.0);
    assert_eq!(blast.radius(0.8, 113.0), 84.0);
    assert_eq!(blast.radius(0.9, 1.0), 0.0);
    // Its strikes by the Daemon's distance: whole beside her, half at R/2, none beyond R; the
    // factor's half from the level 5.
    assert_eq!(blast.share(0), Some(1.0));
    assert_eq!(blast.share(76), Some(0.5));
    assert_eq!(blast.share(152), Some(0.0));
    assert_eq!(blast.share(153), None);
    let strong = Blast::of(&charge, 9);
    assert!((strong.share(0).unwrap() - 1.35).abs() < 1e-6);
}

#[test]
fn the_dwarfs_war_frenzy_strikes_about_its_target_with_a_two_handed_weapon() {
    // GOG 2.28's 1084: `[+0x50]` 1.35 + 0.15·L, `[+0x58]` 26,000 and 0.6.
    assert_eq!(style(1084), Some(Style::Sweep));
    for class in [2, 3] {
        assert_eq!(
            action(8, Style::Sweep, class).map(|a| (a.clip, a.rate, a.fixed)),
            Some((ArtClip::Slot(144), 1.0, true))
        );
    }
    assert_eq!(action(8, Style::Sweep, 1), None);
    assert_eq!(action(8, Style::Sweep, 0), None);
    let sweep = WeaponArt {
        factor: [1.35, 0.15],
        value_58: [26_000.0, 0.6],
        distance: 130,
        ..weapon_art(1084, [0.0; 2], 0x40_0000)
    };
    assert!(sweep_reaches(&sweep, [161.0, 0.0]));
    assert!(sweep_reaches(&sweep, [100.0, 126.9]));
    assert!(!sweep_reaches(&sweep, [162.0, 0.0]));
    assert!(!sweep_reaches(&sweep, [115.0, 115.0]));
    assert!((sweep_factor(&sweep, 1) - 0.9).abs() < 1e-6);
    assert!((factor(&sweep, 1) - 1.5).abs() < 1e-6);
}

#[test]
fn the_soulcatcher_gives_its_effect_for_its_spells_time_and_its_souls_heal() {
    // GOG 2.28's spell 47: the value 0 39 + L at most 90, the value 1 10 + 30·L.
    assert_eq!(style(1044), Some(Style::Boon));
    assert_eq!(refused_while(1044), [1044]);
    // The Wood Elf's 1005 and the Gladiator's 1015 and 1016 too, and a spell by its own key
    // (#3237).
    assert_eq!(refused_while(1005), [1005]);
    assert_eq!(refused_while(1015), [1015]);
    assert_eq!(refused_while(1016), [1016]);
    assert_eq!(refused_while(41), [41]);
    // A spell's lock reads its target's effects, but of the launch types 0 and 5; a weapon
    // art's its maker's (`0x51DA76`).
    for launch in 1..=4 {
        assert!(locked_on_target(25, launch), "{launch}");
        assert!(!locked_on_target(1044, launch), "{launch}");
    }
    assert!(!locked_on_target(25, 0) && !locked_on_target(25, 5));
    assert!(locked_on_target(999, 1) && !locked_on_target(1000, 1));
    assert!(refused_while(1017).is_empty());
    let mut catcher = spell(47, [0, 0], 0);
    catcher.values = [[39, 1], [10, 30], [0, 0]];
    catcher.caps = [90, 0, 0];
    let given = soulcatcher(&catcher, 1, 60.0);
    assert_eq!((given.point, given.ends), (0.0, false));
    assert_eq!(
        given
            .effects
            .iter()
            .map(|(e, s)| (e.id, e.art, *s))
            .collect::<Vec<_>>(),
        [
            (crate::spells::BORNE, 1044, 40.0),
            (crate::spells::LASTS, 1044, 48.0)
        ]
    );
    assert_eq!(soulcatcher(&catcher, 70, 60.0).effects[0].1, 90.0);
    assert_eq!(soulcatcher(&catcher, 1, 10.0).effects[1].1, 8.0);
    assert_eq!(soul_heals(&catcher, 1), 40);
    assert_eq!(soul_heals(&catcher, 3), 100);
    assert_eq!(
        (soul_speed(0.05), soul_speed(1.0), soul_speed(2.55)),
        (0.0, 10.0, 25.0)
    );
}

#[test]
fn the_daemons_ring_burns_and_his_emperor_fans_out() {
    // GOG 2.28's 1101: `[+0x50]` 10 + 10·L, `[+0x60]` 93 + 122·L, `[+0x68]` 50 + 20·L; 1103:
    // `[+0x58]` 10 + 10·L, `[+0x60]` 176 + 160·L, `[+0x68]` 311 + 25·L.
    assert_eq!(
        (style(1101), style(1103)),
        (Some(Style::Ring), Some(Style::Fan))
    );
    assert_eq!(
        action(9, Style::Ring, 1).map(|a| a.clip),
        Some(ArtClip::Slot(155))
    );
    assert_eq!(
        action(9, Style::Fan, 1).map(|a| a.clip),
        Some(ArtClip::Slot(144))
    );
    let ring = WeaponArt {
        factor: [10.0, 10.0],
        value_60: [93, 122],
        value_68: [50, 20],
        ..weapon_art(1101, [0.0; 2], 0x80_0000)
    };
    assert_eq!(daemon_ratio(&ring, 1), 3);
    assert_eq!(daemon_ratio(&ring, 10), 5);
    assert_eq!(ring_poison(&ring, 1, 1.0), 20.0);
    assert_eq!(ring_poison(&ring, 1, 1.37), 27.0);
    let emperor = WeaponArt {
        value_58: [10.0, 10.0],
        value_60: [176, 160],
        value_68: [311, 25],
        ..weapon_art(1103, [0.0; 2], 0x80_0000)
    };
    assert_eq!(
        [1, 4, 5, 10].map(|l| daemon_ratio(&emperor, l)),
        [1, 1, 2, 3]
    );
    assert_eq!(fan_magic(&emperor, 1, 1.0), 20.0);
    // Three bolts at 100: 75/100 radians over them, the middle along the aim.
    let bolts = fan([100.0, 0.0, 0.0], 1);
    assert_eq!(bolts.len(), 3);
    assert!((bolts[1][0] - 1.0).abs() < 1e-6 && bolts[1][1].abs() < 1e-6);
    assert!((bolts[2][1].atan2(bolts[2][0]) - 0.375).abs() < 1e-5);
    assert!((bolts[0][1].atan2(bolts[0][0]) + 0.375).abs() < 1e-5);
    // Its height counts in `d` (#4718): 60 along the ground and 80 up is 100, 75/100 radians
    // over the three about the line on the ground.
    let raised = fan([0.0, 60.0, 80.0], 1);
    let turn = |bolt: [f32; 2]| bolt[1].atan2(bolt[0]) - std::f32::consts::FRAC_PI_2;
    assert!(turn(raised[1]).abs() < 1e-6);
    assert!((turn(raised[2]) - 0.375).abs() < 1e-5 && (turn(raised[0]) + 0.375).abs() < 1e-5);
    // Held to 50 to 300 with it: 290 along and 100 up is 300 and more.
    let far = fan([290.0, 0.0, 100.0], 1);
    assert!((far[2][1].atan2(far[2][0]) - 0.125).abs() < 1e-5);
    // The burn: a blow at once, then one a second for its seconds.
    let mut burn = Burn::new(20.0, 3, 3.0);
    let mut blows = 0;
    while !burn.over() {
        if burn.step(1.0 / 60.0) {
            blows += 1;
        }
    }
    assert_eq!(blows, 3);
    assert_eq!(burn.damages(), [0.0, 0.0, 0.0, 20.0]);
}

#[test]
fn the_dwarfs_guns_want_a_cannon_worn() {
    assert!([1085, 1086, 1087].into_iter().all(wants_cannon));
    assert!(!wants_cannon(1084) && !wants_cannon(1080) && !wants_cannon(55));
    assert_eq!(CANNON_SLOT, 14);
}

#[test]
fn the_dwarfs_hurl_and_sweep_want_a_two_handed_weapon() {
    // docs/re/arts.md, "The Dwarf's": the flag 4 of 1083's and 1084's records.
    for class in [2, 3] {
        assert!(!refused_one_handed(TWO_HANDED_ONLY, class));
    }
    for class in [0, 1, 4, crate::fight::TWO_WEAPONS_CLASS] {
        assert!(refused_one_handed(TWO_HANDED_ONLY | 1, class));
    }
    // An art without the flag is made with anything.
    assert!(!refused_one_handed(3, 0));
}

#[test]
fn the_dwarfs_guns_burn_shell_and_shoot() {
    // GOG 2.28's 1085: `[+0x58]` 12 + 12·L, `[+0x60]` 93 + 122·L, `[+0x68]` 50 + 20·L; 1086:
    // 9 + 13.5·L both; 1087: `[+0x50]` 18 + 27·L.
    assert_eq!(
        [1085, 1086, 1087].map(style),
        [
            Some(Style::Flamer),
            Some(Style::Mortar),
            Some(Style::Cannon)
        ]
    );
    assert_eq!(
        [Style::Flamer, Style::Mortar, Style::Cannon]
            .map(|s| action(8, s, 1).map(|a| (a.clip, a.rate, a.fixed, a.cast))),
        [
            Some((ArtClip::Slot(147), 1.0, true, true)),
            Some((ArtClip::Slot(145), 1.0, true, true)),
            Some((ArtClip::Slot(146), 1.0, true, true))
        ]
    );
    // At the casts' rate, the stats' `+0x3E` times 0.01: 1.2 at the start, 1.5 at 150.
    assert!((cast_rate(120.0) - 1.2).abs() < 1e-6 && (cast_rate(150.0) - 1.5).abs() < 1e-6);
    // The spells at it too; his other arts and the kicks not.
    assert!(action(3, Style::Cast(155), 4).is_some_and(|a| a.cast));
    assert!(action(8, Style::Sweep, 2).is_some_and(|a| a.fixed && !a.cast));
    assert!(action(2, Style::Kick, 1).is_some_and(|a| !a.cast));
    // `⌊⌊24·1.3⌋·1.2⌋`: 31 then 37.
    assert_eq!(gun_damage([12.0, 12.0], 1, 1.3, 1.2), 37.0);
    let flamer = WeaponArt {
        value_58: [12.0, 12.0],
        value_60: [93, 122],
        value_68: [50, 20],
        ..weapon_art(1085, [0.0; 2], 0x40_0000)
    };
    assert_eq!(
        (flame_seconds(&flamer, 1), flame_seconds(&flamer, 10)),
        (3, 5)
    );
    // The shell at least 200 off, along the line or, too near, along his facing.
    assert_eq!(
        mortar_point([0.0, 0.0], [300.0, 0.0], [0.0, 1.0]),
        [300.0, 0.0]
    );
    assert_eq!(
        mortar_point([0.0, 0.0], [100.0, 0.0], [0.0, 1.0]),
        [200.0, 0.0]
    );
    assert_eq!(
        mortar_point([0.0, 0.0], [5.0, 0.0], [0.0, 1.0]),
        [0.0, 200.0]
    );
    // The cannon's shot later the farther: 0.48 left at 100, 0.30 at 1,000.
    assert!((cannon_left(50.0) - 0.48).abs() < 1e-6 && (cannon_left(2000.0) - 0.3).abs() < 1e-6);
    let cannon = WeaponArt {
        factor: [18.0, 27.0],
        ..weapon_art(1087, [0.0; 2], 0x40_0000)
    };
    // 45 by the fire multiplier 1.5, on the target; a tenth, at least 1 each, on another.
    assert_eq!(
        cannon_damages(&cannon, 1, [1.2, 1.5, 1.0, 1.0], 1.0, true),
        [67.0, 0.0, 0.0, 0.0]
    );
    assert_eq!(
        cannon_damages(&cannon, 1, [1.2, 1.5, 1.0, 1.0], 1.0, false),
        [6.0, 1.0, 0.0, 0.0]
    );
}

#[test]
fn the_dwarfs_momentum_throws_holds_and_strikes_its_target() {
    // GOG 2.28's 1083: `[+0x50]` 400 and 0.3, `[+0x58]` 0.9 + 0.1·L.
    assert_eq!(style(1083), Some(Style::Hurl));
    assert_eq!(
        action(8, Style::Hurl, 3).map(|a| (a.clip, a.rate, a.fixed)),
        Some((ArtClip::Slot(201), 1.0, true))
    );
    assert_eq!(action(8, Style::Hurl, 1), None);
    let hurl = WeaponArt {
        factor: [400.0, 0.3],
        value_58: [0.9, 0.1],
        distance: 130,
        ..weapon_art(1083, [0.0; 2], 0x40_0000)
    };
    // At the level 1 on a creature of level 1, 35·400; of level 4, a quarter; big, 35·120.
    assert_eq!(hurl_speed(&hurl, 1, (76, 1), false), 14_000.0);
    assert_eq!(hurl_speed(&hurl, 1, (76, 4), false), 3_500.0);
    assert!((hurl_speed(&hurl, 1, (76, 1), true) - 4_200.0).abs() < 0.01);
    assert_eq!(hurl_speed(&hurl, 1, (52, 1), false), 0.0);
    assert_eq!((hurl_hold(1, 1), hurl_hold(4, 2)), (4.0, 9.0));
    assert_eq!(hurl_hold(1, 10), 2.0);
    assert!((hurl_factor(&hurl, 1) - 1.0).abs() < 1e-6);
    // The flight: about 0.55 s in the air and some 750 on the ground at the full strength.
    let mut flight = Flight::new([14_000.0, 0.0], THROW_RISE);
    let (mut time, mut gone) = (0.0, 0.0);
    while !flight.landed() {
        gone += flight.step(1.0 / 60.0)[0];
        time += 1.0 / 60.0;
    }
    assert!((0.53..0.6).contains(&time), "{time}");
    assert!((700.0..800.0).contains(&gone), "{gone}");
    // A creature knocked over flies along the flyer's heading and the line to it.
    let bowl = bowled([10_000.0, 0.0], [0.0, 1.0]);
    let speed = bowl.speed();
    assert!((speed - 9_000.0).abs() < 0.5, "{speed}");
    assert!((bowl.velocity[0] - bowl.velocity[1]).abs() < 0.5);
    assert!((bowl.rise - 9_000.0 * 90.0 / 3_500.0).abs() < 0.01);
}

#[test]
fn the_daemons_breath_plays_its_clip() {
    assert_eq!(style(1102), Some(Style::Breath));
    assert_eq!(
        action(9, Style::Breath, 1).map(|a| a.clip),
        Some(ArtClip::Slot(157))
    );
}

#[test]
fn a_shot_looses_its_second_railgun_bolt_once_its_second_fraction_is_left() {
    // A slot of no second fraction: past six tenths of the loop, as a stance's was seen.
    assert!(!second_bolt_due(0.0, 0.0) && !second_bolt_due(0.5982, 0.0));
    assert!(second_bolt_due(0.6, 0.0) && second_bolt_due(0.6056, 0.0));
    assert!(second_bolt_due(0.99, -1.0) && !second_bolt_due(0.59, -1.0));
    // A second fraction `b` of 0.3: once 0.3 of the loop is left (#4398).
    assert!(!second_bolt_due(0.69, 0.3) && second_bolt_due(0.7, 0.3));
    assert!(second_bolt_due(0.5, 0.5) && !second_bolt_due(0.49, 0.5));
}

#[test]
fn her_shots_are_bolts_while_their_effects_hold() {
    // The railgun's at any distance, the BFG's beyond 200 or in the air; strikes otherwise.
    assert_eq!(Bolt::of(false, true, Some(50.0)), Some(Bolt::Railgun));
    assert_eq!(Bolt::of(false, true, None), Some(Bolt::Railgun));
    assert_eq!(Bolt::of(true, false, Some(250.0)), Some(Bolt::Bfg));
    assert_eq!(Bolt::of(true, false, None), Some(Bolt::Bfg));
    assert_eq!(Bolt::of(true, false, Some(200.0)), None);
    assert_eq!(Bolt::of(false, false, Some(500.0)), None);
    // With both, a shot at any distance by the BFG's clip, its bolts the railgun's (#5373).
    assert_eq!(Bolt::of(true, true, Some(50.0)), Some(Bolt::Bfg));
    assert_eq!(Bolt::of(true, true, Some(300.0)), Some(Bolt::Bfg));
    assert_eq!(Bolt::fired(true, true, true), Some(Bolt::Railgun));
    assert_eq!(Bolt::fired(false, true, false), Some(Bolt::Railgun));
    // The BFG's bolt only from its staff in the right hand; without either, none.
    assert_eq!(Bolt::fired(true, false, true), Some(Bolt::Bfg));
    assert_eq!(Bolt::fired(true, false, false), None);
    assert_eq!(Bolt::fired(false, false, true), None);
    // The railgun's damages by the spells' multipliers, the BFG's by the weapons'.
    assert!(Bolt::Railgun.spells());
    assert!(!Bolt::Bfg.spells());
    assert_eq!(
        (
            Bolt::Railgun.count(),
            Bolt::Railgun.flight(),
            Bolt::Railgun.rate(1.4)
        ),
        (2, (400.0, 2.0), 1.0)
    );
    assert_eq!(
        (Bolt::Bfg.count(), Bolt::Bfg.flight(), Bolt::Bfg.rate(1.0)),
        (1, (200.0, 3.0), 1.5)
    );
    // Seen: the ice druid of the attack speed 140 plays its BFG's shot at 2.1.
    assert!((Bolt::Bfg.rate(1.4) - 2.1).abs() < 1e-6);
    assert!(Bolt::Railgun.goes() && !Bolt::Bfg.goes());
    assert_eq!((Bolt::Railgun.slot(), Bolt::Bfg.slot()), (164, 145));
    // A shot of no clip ends at the tick after the railgun's second bolt, at the second after
    // the BFG's (#3572).
    assert_eq!((Bolt::Railgun.ends_after(), Bolt::Bfg.ends_after()), (1, 2));
    // The first table's 51 and 8 of GOG 2.28: 5 + 3·L physical and 6 + 4·L magic, 30 + 20·L
    // physical.
    let mut railgun = spell(51, [0, 0], 0);
    railgun.effects[0] = [5, 3];
    railgun.effects[2] = [6, 4];
    let mut bfg = spell(8, [0, 0], 0);
    bfg.effects[0] = [30, 20];
    // The Seraphim's multipliers at the level 1, about 1.42, truncate 8 and 10 to 11 and 14.
    let multipliers = [1.418_7, 1.0, 1.418_7, 1.0];
    assert_eq!(
        bolt_damages(&railgun, 1, multipliers),
        [11.0, 0.0, 14.0, 0.0]
    );
    assert_eq!(bolt_damages(&bfg, 3, multipliers), [127.0, 0.0, 0.0, 0.0]);
    assert_eq!(
        bolt_damages(&bfg, 3_000, [100.0; 4]),
        [65_534.0, 0.0, 0.0, 0.0]
    );
    // A creature's spell factor in the product truncated once (`0x56A800`, `0x5ABF21`): 25 at
    // 0.597 is 14, not 14.93; 7 times 1.5 at 0.597 is 6, where 10.5 truncated first would give 5.
    let mut bolt = spell(51, [0, 0], 0);
    bolt.effects[0] = [25, 0];
    bolt.effects[1] = [7, 0];
    assert_eq!(
        bolt_damages_by(&bolt, 1, [1.0, 1.5, 1.0, 1.0], 0.597),
        [14.0, 6.0, 0.0, 0.0]
    );
    assert_eq!((Bolt::Railgun.art(), Bolt::Bfg.art()), (1019, 1018));
    // 801 takes the art 1019's level in play (1 if missing), ignoring the effect's whole value;
    // 875 takes the effect 16's whole value when >= 2, else the art 1018's level in play (#5374).
    assert_eq!(Bolt::Railgun.level(Some(9), Some(4)), 4);
    assert_eq!(Bolt::Railgun.level(Some(9), None), 1);
    assert_eq!(Bolt::Bfg.level(Some(1), Some(3)), 3);
    assert_eq!(Bolt::Bfg.level(Some(0), Some(3)), 3);
    assert_eq!(Bolt::Bfg.level(None, Some(3)), 3);
    assert_eq!(Bolt::Bfg.level(Some(1), None), 1);
    assert_eq!(Bolt::Bfg.level(Some(2), Some(3)), 2);
    assert_eq!(Bolt::Bfg.level(Some(5), Some(3)), 5);
    assert_eq!(
        bolt_damages_by(&bfg, 3_000, [100.0; 4], 0.6),
        [65_534.0, 0.0, 0.0, 0.0]
    );
}

#[test]
fn the_dwarfs_war_cry_is_a_boon_and_the_boons_wait_for_their_effects() {
    // The Gladiator's 1015, of the launch type 2: `[+0x50]` 0.5 + 0.2·L, `[+0x58]` 39.5 + 0.5·L.
    assert_eq!(style(1015), Some(Style::Boon));
    let heroism = WeaponArt {
        factor: [0.5, 0.2],
        value_58: [39.5, 0.5],
        launch: 2,
        distance: 0,
        ..weapon_art(1015, [0.0; 2], 2)
    };
    let given = boon(&heroism, 1, 1.0).unwrap();
    assert_eq!(given.point, 0.7);
    assert_eq!(
        given
            .effects
            .iter()
            .map(|(e, s)| (e.id, e.art, *s))
            .collect::<Vec<_>>(),
        [(1, 1015, 40.0), (2, 1015, 40.0)]
    );
    assert!((given.effects[1].0.value - 0.7).abs() < 1e-6);
    assert_eq!(
        action(2, Style::Boon, 1).map(|a| a.clip),
        Some(ArtClip::Slot(151))
    );
    // GOG 2.28's 1089: `[+0x50]` and `[+0x58]` 0.4 + 0.1·L, `[+0x60]` 2950 + 50·L hundredths.
    let war_cry = WeaponArt {
        factor: [0.4, 0.1],
        value_58: [0.4, 0.1],
        value_60: [2950, 50],
        launch: 5,
        distance: 0,
        ..weapon_art(1089, [0.0; 2], 0x40_0000)
    };
    let given = boon(&war_cry, 1, 1.0).unwrap();
    assert_eq!(given.point, 0.8);
    assert_eq!(
        given
            .effects
            .iter()
            .map(|(e, s)| (e.id, *s))
            .collect::<Vec<_>>(),
        [(1, 30.0), (2, 30.0)]
    );
    assert_eq!(
        action(8, Style::Boon, 1).map(|a| a.clip),
        Some(ArtClip::Slot(154))
    );
    assert_eq!(style(1089), Some(Style::Boon));
    assert_eq!(refused_while(1089), [1089]);
    assert_eq!(refused_while(1019), [1018, 1019]);
    assert!(refused_while(1071).is_empty());
}

#[test]
fn the_daemon_in_his_form_wades_where_a_corner_is_low() {
    // The cells an arrow flies over, the low nibble 2, with a corner below 2, signed.
    assert!(wades(0x92, [0, 5, 5, 5]));
    assert!(wades(0x02, [-10, 3, 3, 3]));
    assert!(!wades(0x92, [2, 2, 2, 2]));
    // Not a building's mass, the low nibble 1.
    assert!(!wades(0x91, [0; 4]));
}

#[test]
fn the_form_counts_its_last_seconds_down() {
    // A whole second crossed below 5.5 s shows the seconds rounded.
    assert_eq!(countdown(5.1, 4.9, false), Some((5, 0xFFF4_CB00)));
    assert_eq!(countdown(2.05, 1.95, true), Some((2, 0xFFF2_FF00)));
    assert_eq!(countdown(1.02, 0.98, false), Some((1, 0xFFFF_0000)));
    // None between the whole seconds, nor above 5.5 s.
    assert_eq!(countdown(4.5, 4.4, false), None);
    assert_eq!(countdown(5.6, 5.4, false), None);
    assert_eq!(countdown(6.05, 5.95, false), None);
    // Orange toward red as the seconds go: its red `0xF2 + ⌊13/s⌋`, its green `0xFF − ⌊255/s⌋`.
    assert_eq!(countdown_colour(5.0, false), 0xFFF4_CC00);
    assert_eq!(countdown_colour(2.0, false), 0xFFF8_8000);
    assert_eq!(countdown_colour(1.0, false), 0xFFFF_0000);
    assert_eq!(countdown_colour(5.0, true), 0xFFF2_FF00);
}

#[test]
fn the_form_ends_on_the_first_ring_that_holds_dry_ground() {
    struct First;
    impl crate::spawning::Dice for First {
        fn below(&mut self, _: u32) -> u32 {
            0
        }
    }
    let dry = |cells: &'static [(i32, i32)]| move |cell| cells.contains(&cell);
    assert_eq!(
        landing((10, 10), dry(&[(13, 10), (16, 10)]), &mut First),
        Some((13, 10))
    );
    // The ring's first cell at the roll 0, by rows.
    assert_eq!(
        landing((10, 10), dry(&[(11, 11), (9, 9)]), &mut First),
        Some((9, 9))
    );
    // Beyond 5 cells she drowns, a tenth of her health and 1 every 0.5 s.
    assert_eq!(landing((10, 10), dry(&[(16, 10)]), &mut First), None);
    assert_eq!(drowning(250), 26);
}

#[test]
fn the_forms_end_walks_each_ring_by_its_rows_and_rolls_among_the_dry_cells_it_gathers() {
    /// A dice that answers `roll` and keeps each bound it is asked for.
    struct Roll {
        roll: u32,
        asked: Vec<u32>,
    }
    impl crate::spawning::Dice for Roll {
        fn below(&mut self, n: u32) -> u32 {
            self.asked.push(n);
            self.roll
        }
    }
    let lands = |dry: &dyn Fn((i32, i32)) -> bool, roll| {
        let mut dice = Roll {
            roll,
            asked: Vec::new(),
        };
        let cell = landing((10, 10), dry, &mut dice);
        (cell, dice.asked)
    };
    // All dry, her own cell too: the first ring's 8 cells, rolled among, row by row; her own
    // cell is no ring's.
    let first: Vec<_> = (0..8).map(|roll| lands(&|_| true, roll)).collect();
    assert_eq!(
        first,
        [
            (9, 9),
            (10, 9),
            (11, 9),
            (9, 10),
            (11, 10),
            (9, 11),
            (10, 11),
            (11, 11)
        ]
        .map(|cell| (Some(cell), vec![8]))
    );
    // The second ring alone dry: the border of the 5 by 5 square, its first and last rows whole
    // and the rows between at their two ends alone.
    let second = |(x, y): (i32, i32)| (x - 10).abs().max((y - 10).abs()) == 2;
    let cells: Vec<_> = (0..16).map(|roll| lands(&second, roll)).collect();
    assert!(cells.iter().all(|(_, asked)| asked == &[16]));
    assert_eq!(
        cells.into_iter().map(|(cell, _)| cell).collect::<Vec<_>>(),
        [
            (8, 8),
            (9, 8),
            (10, 8),
            (11, 8),
            (12, 8),
            (8, 9),
            (12, 9),
            (8, 10),
            (12, 10),
            (8, 11),
            (12, 11),
            (8, 12),
            (9, 12),
            (10, 12),
            (11, 12),
            (12, 12),
        ]
        .map(Some)
    );
    // The last ring she looks at, and none beyond it; a ring that gathers none rolls nothing.
    let edge = 10 + LANDS_WITHIN;
    assert_eq!(
        lands(&|cell| cell == (10, edge), 0),
        (Some((10, edge)), vec![1])
    );
    assert_eq!(lands(&|cell| cell == (10, edge + 1), 0), (None, vec![]));
}

#[test]
fn the_gladiators_hurled_weapon_flies_beyond_its_target_on_an_arc() {
    assert_eq!(style(1013), Some(Style::Throw));
    // The slot 147 with a weapon in hand, none without (#755).
    assert!(action(2, Style::Throw, 2).is_some());
    assert!(action(2, Style::Throw, 0).is_none());
    // 300 to the target: the arc ends 200 beyond it, in 0.3 s, 80 high for a player.
    let (end, d) = throw_end([1000.0, 1000.0], [1000.0, 1300.0], true);
    assert_eq!((end, d), ([1000.0, 1500.0], 300.0));
    assert!((throw_time(d) - 0.3).abs() < 1e-6);
    assert_eq!(throw_height(true), 80.0);
    assert_eq!(throw_height(false), 55.0);
    // Another creature's flies 750 whatever its target's distance, and a target on the
    // thrower's place counts 1.
    let (far, _) = throw_end([0.0, 0.0], [10.0, 0.0], false);
    assert_eq!(far, [750.0, 0.0]);
    assert_eq!(throw_end([5.0, 5.0], [5.0, 5.0], true).1, 1.0);
    // Its height peaks halfway and is 0 at its ends.
    let (start, low) = throw_point([0.0, 0.0], [100.0, 0.0], 0.0, 80.0);
    let (middle, high) = throw_point([0.0, 0.0], [100.0, 0.0], 0.5, 80.0);
    assert_eq!((start, low), ([0.0, 0.0], 0.0));
    assert_eq!((middle, high), ([50.0, 0.0], 80.0));
}

#[test]
fn a_hurled_weapons_damages_are_raised_and_rolled_at_the_hundredth() {
    /// Dice that give their numbers in turn.
    struct Given(Vec<u32>);
    impl crate::spawning::Dice for Given {
        fn below(&mut self, n: u32) -> u32 {
            let next = self.0.remove(0);
            assert!(next < n.max(1), "{next} not below {n}");
            next
        }
    }
    // 10 to 14 physical times 1.5, 15 to 21, rolled 3.75 above the least; no fire, and 1 to 1
    // magic, 1.5, roll nothing.
    let damage = [[10.0, 14.0], [0.0, 0.0], [1.0, 1.0], [0.0, 0.0]];
    let made = thrown_damage(&damage, 1.5, &mut Given(vec![375]));
    assert_eq!(made, [18.75, 0.0, 1.5, 0.0]);
    // The ends' hundredths truncated after the factor: the 7900's 28.16 to 34.16 times 1.40 is
    // 39.424 to 47.824, rolled from 3942 to 4782 (#3372).
    let sword = [[28.16, 34.16], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0]];
    let least = thrown_damage(&sword, 1.4, &mut Given(vec![0]));
    let most = thrown_damage(&sword, 1.4, &mut Given(vec![840]));
    assert!((least[0] - 39.42).abs() < 1e-4 && (most[0] - 47.82).abs() < 1e-4);
}

#[test]
fn the_dark_elfs_rundum_knocks_back_200() {
    assert_eq!(rundum_knockback(1065), Some(RUNDUM_KNOCKBACK));
    for art in [1000, 1020, 1057, 1061, 1069, 1073, DWARF_RUNDUM] {
        assert_eq!(rundum_knockback(art), None, "{art}");
    }
}

#[test]
fn a_rundums_regeneration_starts_by_its_class() {
    // A fifth again per creature for the Seraphim's, the Wood Elf's, the Dark Elf's and the
    // Vampiress's; not the Gladiator's, the Dwarf's nor the unused 1000.
    assert!(
        [1020, 1038, 1061, 1065, 1069, 1073]
            .into_iter()
            .all(rundum_hops)
    );
    assert!(!rundum_hops(1000) && !rundum_hops(1057) && !rundum_hops(DWARF_RUNDUM));
    assert_eq!(RUNDUM_HOP, 0.2);
    // The first frame: none for the Gladiator's, the Dwarf's, and the Seraphim's 1020 and 1069;
    // the Dark Elf's own group; the others none (group 0).
    assert_eq!(rundum_starts(GLADIATOR_RUNDUM), None);
    assert_eq!(rundum_starts(DWARF_RUNDUM), None);
    assert_eq!(rundum_starts(1020), None);
    assert_eq!(rundum_starts(1069), None);
    // The Gladiator's below 0.7 of its clip left, as his bones first strike, the Dwarf's below
    // 0.6 (#4073, #3011); the Seraphim's 1020 and 1069 at their first sub-state-1 tick (#5372);
    // the others at their first frame.
    assert_eq!(rundum_starts_late(GLADIATOR_RUNDUM), Some(0.7));
    assert_eq!(rundum_starts_late(DWARF_RUNDUM), Some(DWARF_RUNDUM_STARTS));
    assert_eq!(rundum_starts_late(1020), None);
    assert_eq!(rundum_starts_late(1065), None);
    assert_eq!(rundum_starts_late(1069), None);
    assert_eq!(rundum_starts(1065), Some(Some(1065)));
    assert_eq!(rundum_starts(1073), Some(None));
}

#[test]
fn the_dwarfs_gun_arts_are_made_by_their_gun() {
    assert!([1078, 1079, 1080].into_iter().all(dwarf_gun_art));
    assert!(!dwarf_gun_art(1061) && !dwarf_gun_art(1085));
    // A musket where he stands, whatever lies between; a pistol only by a line of sight.
    assert_eq!(gun_order_distance(MUSKET, || false), Some(0));
    assert_eq!(gun_order_distance(PISTOL, || true), Some(0));
    assert_eq!(gun_order_distance(PISTOL, || false), None);
    // No other weapon, not even a crossbow's 12.
    assert_eq!(gun_order_distance(12, || true), None);
    assert_eq!(gun_order_distance(3, || true), None);
}

#[test]
fn the_dwarfs_executor_reads_a_musket_as_a_musket() {
    // The class without the flag gives a musket's 14 as 12; with a gun held it is a musket again.
    assert_eq!(executors_class(12, true), MUSKET);
    // A crossbow's 12 without a gun, and every other class, as it is.
    assert_eq!(executors_class(12, false), 12);
    assert_eq!(executors_class(PISTOL, true), PISTOL);
    assert_eq!(executors_class(8, true), 8);
    assert_eq!(executors_class(3, false), 3);
    // So his arts have their slots with a musket in hand, his guns' and his own three's.
    let slot = |style| match action(8, style, executors_class(12, true)).map(|a| a.clip) {
        Some(ArtClip::Slot(slot)) => Some(slot),
        _ => None,
    };
    assert_eq!(slot(Style::Flamer), Some(147));
    assert_eq!(slot(Style::Mortar), Some(145));
    assert_eq!(slot(Style::Cannon), Some(146));
    assert_eq!(slot(Style::Attacke), Some(248));
    assert_eq!(slot(Style::Hardhit), Some(148));
    assert_eq!(slot(Style::Rundum), Some(248));
    // As the crossbow's 12 none had one.
    assert_eq!(action(8, Style::Flamer, 12), None);
}

#[test]
fn the_dwarfs_gun_rundum_gathers_three_hostiles_in_sight() {
    let c = |id, distance, hostile| Candidate {
        id,
        distance,
        reach: 60,
        hostile,
        alive: hostile,
    };
    // Nearest first: the target itself, one dead or friendly, one hidden, one at 1,000 and
    // three more within it, of which the gathering takes the first three it sees.
    let list = [
        c(7, 50, true),
        c(1, 80, false),
        c(2, 100, true),
        c(3, 200, true),
        c(4, 999, true),
        c(5, 999, true),
        c(6, GUN_RUNDUM_WITHIN, true),
    ];
    let hidden = |c: &Candidate| c.id != 2;
    assert_eq!(gun_rundum_gathers(Some(7), &list, hidden), vec![3, 4, 5]);
    // The one at 1,000 is not nearer him than 1,000.
    assert_eq!(
        gun_rundum_gathers(Some(3), &list[3..], |_| true),
        vec![4, 5]
    );
    // Without a target the first in sight is gathered too.
    assert_eq!(gun_rundum_gathers(None, &list, |_| true), vec![7, 2, 3]);
    assert_eq!(
        gun_rundum_gathers(Some(7), &[], |_| true),
        Vec::<u32>::new()
    );
}

#[test]
fn the_dwarfs_gun_rundum_shoots_its_target_then_the_gathered() {
    let gathered = [4, 5];
    assert_eq!(gun_rundum_shot(0, Some(9), &gathered), Some(9));
    assert_eq!(gun_rundum_shot(1, Some(9), &gathered), Some(4));
    assert_eq!(gun_rundum_shot(2, Some(9), &gathered), Some(5));
    // A slot the gathering left unfilled, and the fifth shot, strike nothing.
    assert_eq!(gun_rundum_shot(3, Some(9), &gathered), None);
    assert_eq!(gun_rundum_shot(4, Some(9), &[1, 2, 3]), None);
    assert_eq!(gun_rundum_shot(0, None, &gathered), None);
}

#[test]
fn the_daemons_forms_are_his_own_alone() {
    assert!(forms(FORM) && forms(1097) && forms(1100));
    assert!(!forms(1095) && !forms(1096) && !forms(1101) && !forms(1015));
}

#[test]
fn the_backbreaker_throws_its_target_by_the_levels() {
    let record = WeaponArt {
        factor: [70.0, 6.0],
        value_58: [0.0, 1.0],
        ..weapon_art(1010, [0.0; 2], 2)
    };
    // As read: 75 at the art's level 1 on a goblin of 1, 129 at 10 on one of 1, 70 at least.
    assert_eq!(backbreaker_throw(&record, 1, 1, 1), 750.0);
    assert_eq!(backbreaker_throw(&record, 10, 1, 1), 1_290.0);
    assert_eq!(backbreaker_throw(&record, 1, 1, 30), 700.0);
    // The maker's level by its own factor.
    let by_maker = WeaponArt {
        value_58: [2.0, 1.0],
        ..record.clone()
    };
    assert_eq!(backbreaker_throw(&by_maker, 1, 5, 1), 850.0);
    // The target's level by its own factor.
    let by_target = WeaponArt {
        value_58: [0.0, 2.0],
        ..record.clone()
    };
    assert_eq!(backbreaker_throw(&by_target, 10, 1, 4), 1_220.0);
}

#[test]
fn the_arts_from_the_saddle_play_the_riders_clips_of_their_executors() {
    for art in [1014, 1015, 1016] {
        assert_eq!(saddle_clip(art), Some((169, SaddleRate::One)), "{art}");
    }
    for art in [1044, 1047, 1048, 1049, 1053] {
        assert_eq!(saddle_clip(art), Some((194, SaddleRate::Attack)), "{art}");
    }
    // The Vampiress's at her attack speed.
    for art in [1022, 1023, 1030, 1031] {
        assert_eq!(saddle_clip(art), Some((197, SaddleRate::Attack)), "{art}");
    }
    for art in [1026, 1027, 1034, 1035, 1036, 1037] {
        assert_eq!(saddle_clip(art), Some((199, SaddleRate::Attack)), "{art}");
    }
    for art in [1097, 1100] {
        assert_eq!(saddle_clip(art), Some((197, SaddleRate::One)), "{art}");
    }
    // The Dark Elf's 1042 and 1043, the arts that forbid horseback, the generic arts and the
    // spells keep their own.
    for art in [
        1042, 1043, 1013, 1017, 1024, 1025, 1028, 1029, 1032, 1033, 1096, 1101, 1001, 7,
    ] {
        assert_eq!(saddle_clip(art), None, "{art}");
    }
}

#[test]
fn a_knock_above_10_plays_its_creatures_hit_clip_at_three_times_the_rate() {
    assert!(knock_plays_hit_clip(10.5));
    assert!(knock_plays_hit_clip(1_000.0));
    assert!(!knock_plays_hit_clip(10.0));
    assert!(!knock_plays_hit_clip(0.0));
    assert_eq!((HIT_CLIP, HIT_CLIP_RATE, BOWLED_CLIP), (175, 3.0, 173));
}

#[test]
fn a_hit_clips_weight_rises_from_its_start_toward_1_over_10_seconds() {
    // Seen: a goblin's from 0.25 over its 0.483 s, the Seraphim's from 0.1 over 0.496 s (#3637).
    let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
    assert!(close(hit_clip_weight(HIT_CLIP_WEIGHT, 0.0), 0.25));
    assert!(close(
        hit_clip_weight(HIT_CLIP_WEIGHT, 0.483),
        0.25 + 0.75 * 0.0483
    ));
    assert!(close(
        hit_clip_weight(HEROES_HIT_CLIP_WEIGHT, 0.496),
        0.1 + 0.9 * 0.0496
    ));
    assert!(close(hit_clip_weight(0.25, 5.0), 0.625));
    assert!(close(hit_clip_weight(0.25, 10.0), 1.0));
    assert!(close(hit_clip_weight(0.25, 20.0), 1.0));
    assert!(close(hit_clip_weight(0.25, -1.0), 0.25));
    assert_eq!(
        (HIT_CLIP_WEIGHT, HEROES_HIT_CLIP_WEIGHT, HIT_CLIP_EASE),
        (0.25, 0.1, 10.0)
    );
}

#[test]
fn the_daemons_form_takes_its_own_slots_and_the_class_2_its_two() {
    for class in [0, 1, 3, 4, 10] {
        assert_eq!(
            formed_slots(class),
            FormedSlots {
                stand: 145,
                moving: 148,
                strike: 147,
            },
            "{class}"
        );
    }
    assert_eq!(
        formed_slots(2),
        FormedSlots {
            stand: 146,
            moving: 149,
            strike: 147,
        }
    );
}

#[test]
fn the_daemons_form_is_refused_in_a_town_and_his_forms_where_he_wades() {
    // 1094 on a town's cell alone, whatever else.
    assert!(refused_where(FORM, (true, true), false));
    assert!(!refused_where(FORM, (false, false), true));
    // A form while she wades where she may not walk alone.
    for form in [1097, 1100] {
        assert!(refused_where(form, (false, false), true));
        assert!(!refused_where(form, (false, true), true));
        assert!(!refused_where(form, (true, false), false));
    }
    // Another art nowhere, and the forms' neighbours are no forms.
    assert!(!refused_where(1096, (true, false), true));
    assert!(!refused_where(1101, (true, false), true));
}

#[test]
fn the_executors_that_turn_their_maker_to_the_point() {
    // The Seraphim's, the Gladiator's, the Dark Elf's and the Vampiress's, by day and by night,
    // for every art.
    for kind in [1, 2, 4, 6, 7] {
        for art in [1003, 1014, 1026, 1028, 1043, 1049, 1050, 1069] {
            assert!(turns_to_point(kind, art), "{kind} {art}");
        }
    }
    // The Dwarf's for his cannon's three alone.
    for art in [1085, 1086, 1087] {
        assert!(turns_to_point(8, art), "{art}");
    }
    for art in [1078, 1082, 1084, 1088, 1089] {
        assert!(!turns_to_point(8, art), "{art}");
    }
    // The Daemon's for 1091, 1094, her forms, 1102 and 1103, not for 1092 and 1101.
    for art in [1091, 1094, 1097, 1098, 1099, 1100, 1102, 1103] {
        assert!(turns_to_point(9, art), "{art}");
    }
    for art in [1090, 1092, 1093, 1095, 1096, 1101, 1104] {
        assert!(!turns_to_point(9, art), "{art}");
    }
    // The Mage's and the Wood Elf's never, nor a creature's.
    for kind in [0, 3, 5, 10] {
        assert!(!turns_to_point(kind, 1061), "{kind}");
        assert!(!turns_to_point(kind, 1005), "{kind}");
    }
}

#[test]
fn the_executors_that_turn_the_mount_from_the_saddle() {
    use crate::horses::MountTurn;
    // The four executors as a strike, with a target or not.
    for kind in [1, 2, 4, 6, 7] {
        for targeted in [false, true] {
            assert_eq!(
                mount_turn(kind, 1050, targeted),
                Some(MountTurn::Strike),
                "{kind}"
            );
        }
    }
    // The Wood Elf's with a target alone, as a shot, but her `Hardhit` as a strike.
    assert_eq!(mount_turn(5, 1004, true), Some(MountTurn::Shot));
    assert_eq!(mount_turn(5, 1004, false), None);
    assert_eq!(mount_turn(5, 1062, true), Some(MountTurn::Strike));
    // The Mage's and the Dwarf's `Hardhit` alone.
    assert_eq!(mount_turn(3, 1074, true), Some(MountTurn::Strike));
    assert_eq!(mount_turn(3, 1000, true), None);
    assert_eq!(mount_turn(8, 1079, true), Some(MountTurn::Strike));
    assert_eq!(mount_turn(8, 1085, true), None);
    // The Daemon's breath straight, her forms with a target as a strike.
    assert_eq!(mount_turn(9, 1102, false), Some(MountTurn::Straight));
    assert_eq!(mount_turn(9, 1097, true), Some(MountTurn::Strike));
    assert_eq!(mount_turn(9, 1100, false), None);
    assert_eq!(mount_turn(9, 1101, true), None);
}

#[test]
fn the_makers_bit_holds_by_the_art_and_its_acts() {
    // The jumps from their first run to their landing.
    for jump in [1003, 1017] {
        assert!(holds_bit(jump, 0) && holds_bit(jump, 1) && !holds_bit(jump, 2));
    }
    // Her change to the change, the backbreaker to its let-go, the Daemon's 1094 to its point.
    for art in [1022, 1023, 1010, 1094] {
        assert!(holds_bit(art, 0) && !holds_bit(art, 1));
    }
    // To their end, whatever they made.
    for art in [1018, 1019, 1091] {
        assert!(holds_bit(art, 0) && holds_bit(art, 1) && holds_bit(art, 2));
    }
    // The bite from its act, the flamethrower from its flames to their end.
    assert!(!holds_bit(1030, 0) && holds_bit(1030, 1) && holds_bit(1030, 2));
    assert!(!holds_bit(1085, 0) && holds_bit(1085, 1) && !holds_bit(1085, 2));
    // Any other art at any time, the Gladiator's throw, her claw jump and a `Rundum` among them.
    for art in [1013, 1015, 1020, 1032, 1057] {
        assert!(!holds_bit(art, 0) && !holds_bit(art, 1) && !holds_bit(art, 2));
    }
}

#[test]
fn an_arts_stance_blends_in_over_its_clips_end_and_the_art_ends_two_ticks_after() {
    // The Seraphim's 154 and the Gladiator's 140, as seen; a speed of nothing no blend of ever.
    assert!((stance_blend(1, Style::Hardhit, 154.0) - 0.065).abs() < 0.001);
    assert!((stance_blend(2, Style::Hardhit, 140.0) - 0.071).abs() < 0.001);
    assert!((stance_blend(2, Style::Attacke, 100.0) - 0.1).abs() < 1e-6);
    assert!((stance_blend(4, Style::Rundum, 0.0) - 10.0).abs() < 1e-6);
    // The Seraphim's and the Gladiator's jumps' stance comes whole, the Vampiress's not.
    assert!(stance_blend(1, Style::Jump, 154.0).abs() < 1e-6);
    assert!(stance_blend(2, Style::Jump, 140.0).abs() < 1e-6);
    assert!((stance_blend(7, Style::Jump, 100.0) - 0.1).abs() < 1e-6);
    // It starts once at most its blend is left of the clip.
    assert!(!stance_starts(0.08, 0.071));
    assert!(stance_starts(0.071, 0.071));
    assert!(stance_starts(0.0, 0.071));
    // The art ends at the second tick after, and a click is taken at the second after the act.
    for ends in [ends_after_stance, click_taken] {
        assert!(!ends(None) && !ends(Some(0)) && !ends(Some(1)));
        assert!(ends(Some(2)) && ends(Some(3)));
    }
}

#[test]
fn an_arts_clip_blends_in_over_its_blend_over_its_rate_at_most_a_fifth_of_a_second() {
    // The Gladiator's 1003 at 0.15 and the rate 4, as seen; the slower ones held to 0.2 s.
    assert!((clip_blend(0.15, 4.0) - 0.0375).abs() < 1e-6);
    assert!((clip_blend(0.5, 5.0) - 0.1).abs() < 1e-6);
    assert!((clip_blend(0.5, 2.5) - 0.2).abs() < 1e-6);
    assert!((clip_blend(0.5, 1.54) - 0.2).abs() < 1e-6);
    assert!((clip_blend(0.15, 1.0) - 0.15).abs() < 1e-6);
    // Effect-15 time factor (`+0x2C9`) divides the blend together with rate (`0x593320`, #6767).
    assert!((clip_blend(0.2, 2.0 * 0.5) - 0.2).abs() < 1e-6);
    assert!((clip_blend(0.2, 2.0 * 0.8) - 0.125).abs() < 1e-6);
    // No rate blends over the longest.
    assert!((clip_blend(0.5, 0.0) - 0.2).abs() < 1e-6);
    // Most executors give 0.5; the jumps 0.15, the Wood Elf's three 0.25, the changeling 0.25,
    // the Daemon's forms and the spells' casts 0.2.
    let blend = |kind, style, class| action(kind, style, class).map(|a| a.blend);
    let near = |blend: Option<f32>, to: f32| blend.is_some_and(|b| (b - to).abs() < 1e-6);
    assert!(near(blend(2, Style::Smite, 1), 0.5));
    assert!(near(blend(1, Style::Hardhit, 1), 0.5));
    assert!(near(blend(5, Style::Kick, 1), 0.5));
    assert!(near(blend(7, Style::Jump, 0), 0.5));
    assert!(near(blend(1, Style::Jump, 1), 0.15));
    assert!(near(blend(2, Style::Jump, 1), 0.15));
    for style in [Style::Attacke, Style::Hardhit, Style::Rundum] {
        assert!(near(blend(5, style, 1), 0.25));
        assert!(near(blend(4, style, 1), 0.5));
    }
    assert!(near(blend(6, Style::Changeling, 0), 0.25));
    assert!(near(blend(9, Style::Form, 1), 0.2));
    assert!(near(blend(3, Style::Cast(118), 1), 0.2));
    // The riders' clips at 0.2, the Gladiator's 169 at 0.5.
    assert!((saddle_blend(169) - 0.5).abs() < 1e-6);
    for slot in [194, 197, 199] {
        assert!((saddle_blend(slot) - 0.2).abs() < 1e-6);
    }
    // The standing clip of an `Attacke` with no target left.
    for kind in [1, 2, 4, 8, 9] {
        assert!((attacke_end_blend(kind) - 0.5).abs() < 1e-6);
    }
    for kind in [3, 5, 6, 7] {
        assert!((attacke_end_blend(kind) - 0.15).abs() < 1e-6);
    }
}

#[test]
fn few_arts_end_at_their_act_the_rest_play_on_to_their_stance() {
    // An `Attacke` with no target left: the Dwarf's ends at the next tick, the others' at the
    // second, as its stance would.
    assert_eq!(attacke_end_counted(8), 1);
    for kind in [1, 2, 3, 4, 5, 6, 7, 9] {
        assert_eq!(attacke_end_counted(kind), 0);
    }
    assert!(!ends_after_stance(Some(attacke_end_counted(9) + 1)));
    assert!(ends_after_stance(Some(attacke_end_counted(8) + 1)));
    // The Dwarf's 1083 cuts its clip at 0.15 and ends; the others (including his Hardhit 1079)
    // play their clips on.
    assert_eq!(act_cut(DWARF_HARDHIT), None);
    assert_eq!(act_cut(1083), Some(0.15));
    assert_eq!(act_cut(1058), None);
    assert_eq!(act_cut(1084), None);
    assert_eq!(act_cut(DWARF_HARDHIT + 1), None);
}

#[test]
fn the_arts_that_end_at_their_act_end_a_tick_or_two_after_it() {
    // docs/re/arts.md, "Which arts end at their act" (#4710): the Dwarf's 1079, 1083 and 1084 at
    // the next tick, the Daemon's 1094 at the second; the others play on to their stance.
    for art in [1079, 1083, 1084] {
        assert_eq!(stance_at_act(art), Some(1), "{art}");
        assert!(!ends_after_stance(stance_at_act(art)));
        assert!(ends_after_stance(stance_at_act(art).map(|ticks| ticks + 1)));
    }
    assert_eq!(stance_at_act(1094), Some(0));
    for art in [1058, 1080, 1082, 1085, 1093, 1097] {
        assert_eq!(stance_at_act(art), None, "{art}");
    }
}

#[test]
fn the_launch_test_refuses_a_target_or_a_point_on_another_level_by_the_launch_type() {
    // On an enemy, a friend, a point and the dead: a target on another level is refused.
    for launch in 1..=4 {
        assert!(launch_refused(launch, Some(2), Some(None)), "{launch}");
        assert!(
            launch_refused(launch, None::<u8>, Some(Some(1))),
            "{launch}"
        );
        assert!(!launch_refused(launch, Some(2), Some(Some(2))), "{launch}");
        // The maker itself, or no target, passes.
        assert!(!launch_refused(launch, Some(2), None), "{launch}");
    }
    // On the maker and of no target: no level weighed.
    for launch in [0, 5] {
        assert!(!launch_refused(launch, Some(2), Some(None)), "{launch}");
    }
}

#[test]
fn ctrl_skips_the_launch_test_for_the_leaps_the_arrows_and_the_bow_arts() {
    // docs/re/arts.md, "An art in a strike" and "The order's distance".
    for art in [1003, 1017, 1032, 1004, 1006, 1007, 1008] {
        for (kind, class) in [(2, 0), (5, 7), (6, 1), (3, 12)] {
            assert!(launch_skipped(art, kind, class), "{art} {kind} {class}");
        }
    }
    // A type's bow arts with a bow or a crossbow alone.
    for (kind, arts) in [
        (1, 1069..=1071),
        (2, 1057..=1059),
        (4, 1065..=1067),
        (5, 1061..=1063),
        (6, 1073..=1075),
        (8, 1078..=1080),
        (9, 1092..=1092),
    ] {
        for art in arts {
            assert!(launch_skipped(art, kind, 7) && launch_skipped(art, kind, 12));
            assert!(!launch_skipped(art, kind, 1) && !launch_skipped(art, kind, MUSKET));
        }
    }
    // Another type's, or none of its type's, or another art: not skipped.
    assert!(!launch_skipped(1061, 1, 7) && !launch_skipped(1069, 5, 7));
    assert!(!launch_skipped(1061, 3, 7) && !launch_skipped(1061, 7, 12));
    assert!(!launch_skipped(1093, 9, 7) && !launch_skipped(1068, 1, 7));
    assert!(!launch_skipped(1056, 2, 7) && !launch_skipped(1060, 2, 7));
    assert!(!launch_skipped(1005, 5, 7) && !launch_skipped(1002, 2, 0));
}

#[test]
fn the_seraphims_hurls_and_whirl_are_refused_with_a_bow_or_a_crossbow_alone() {
    // docs/re/arts.md, "A refused art's later runs".
    for art in [1013, 1020, 1054] {
        assert!(refused_with_bow(1, art, 7) && refused_with_bow(1, art, 12));
        // A blade, a musket, or another's executor: made.
        assert!(!refused_with_bow(1, art, 1) && !refused_with_bow(1, art, MUSKET));
        assert!(!refused_with_bow(2, art, 7));
    }
    assert!(!refused_with_bow(1, 1069, 7) && !refused_with_bow(1, 1017, 12));
}

#[test]
fn an_arts_tooltip_tells_its_time_over_its_kinds_speed_and_its_next_levels_by_its_growth() {
    let tables = tables();
    let speeds = Speeds {
        spells: 2.0,
        weapon_arts: 0.5,
    };
    let none = |_: u16| None;
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    // Not held: its record's at 0, or at 1 where the next level shows; no next block.
    let (time, next) = told_times(&tables, (18, 18), ((0, 0), false), none, speeds);
    assert!(close(time, 7.5) && next.is_none());
    let (time, next) = told_times(&tables, (1059, 1059), ((0, 0), true), none, speeds);
    assert!(close(time, 30.0) && next.is_none());
    // Held: its entry's, the next level's grown by its record from 3 to 4.
    let (time, next) = told_times(&tables, (18, 18), ((3, 0), true), |_| Some(40.0), speeds);
    assert!(close(time, 20.0) && next.is_some_and(|next| close(next, 20.0 * 51.0 / 42.0)));
    // A class's own `Rundum` with a bow: 1061's time, its entry's where held, and no growth.
    let (time, next) = told_times(&tables, (1059, BOW_RUNDUM), ((5, 0), true), none, speeds);
    assert!(close(time, 10.0) && next.is_some_and(|next| close(next, 10.0)));
    let bow = |art: u16| (art == BOW_RUNDUM).then_some(7.0);
    let (time, _) = told_times(&tables, (1059, BOW_RUNDUM), ((5, 0), false), bow, speeds);
    assert!(close(time, 14.0));
    // A record's time of 0 at its level grows nothing; no speed tells a time all the same.
    let (time, next) = told_times(
        &tables,
        (2000, 2000),
        ((20, 0), true),
        |_| Some(4.0),
        speeds,
    );
    assert!(close(time, 8.0) && next.is_some_and(|next| close(next, 8.0)));
    let still = Speeds {
        spells: 0.0,
        weapon_arts: 0.0,
    };
    assert!(
        told_times(&tables, (18, 18), ((0, 0), false), none, still)
            .0
            .is_finite()
    );
    // The spells' speed for a spell and 1019 alone.
    assert!(close(f64::from(speeds.of_art(999)), 2.0));
    assert!(close(f64::from(speeds.of_art(1019)), 2.0));
    assert!(close(f64::from(speeds.of_art(1000)), 0.5));
    assert!(close(f64::from(speeds.of_art(1018)), 0.5));
}

#[test]
fn an_arts_tooltip_grows_by_half_the_bonus_and_keeps_decreasing_records() {
    let mut tables = tables();
    tables.weapon_arts.push(weapon_art(3001, [10.0, 5.0], 0));
    tables.weapon_arts.push(weapon_art(3002, [10.0, -2.0], 0));
    let speeds = Speeds {
        spells: 1.0,
        weapon_arts: 1.0,
    };
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    // 10 + 5L at base 1 with bonus 2: t(1,2) = 20, t(2,2) = 25, growth 1.25 (not 30/25 = 1.2).
    assert!(close(time_with_bonus(&tables, 3001, 1, 2).unwrap(), 20.0));
    assert!(close(time_with_bonus(&tables, 3001, 2, 2).unwrap(), 25.0));
    let (time, next) = told_times(
        &tables,
        (3001, 3001),
        ((1, 2), true),
        |_| Some(20.0),
        speeds,
    );
    assert!(close(time, 20.0) && next.is_some_and(|next| close(next, 25.0)));
    // Held through bonus alone (base 0, bonus 2): t(0,2) = 15, t(1,2) = 20.
    let (time, next) = told_times(
        &tables,
        (3001, 3001),
        ((0, 2), true),
        |_| Some(15.0),
        speeds,
    );
    assert!(close(time, 15.0) && next.is_some_and(|next| close(next, 20.0)));
    // Where a bonus does not add time (decreasing step), time_with_bonus keeps t(l) alone.
    assert!(close(time_with_bonus(&tables, 3002, 1, 2).unwrap(), 8.0));
    assert!(time_with_bonus(&tables, 9999, 1, 2).is_none());
}

#[test]
fn an_arts_tooltip_grows_no_time_from_one_of_the_least() {
    let mut tables = tables();
    let half = f32::EPSILON / 2.0;
    tables.weapon_arts.push(weapon_art(3000, [half, half], 0));
    let speeds = Speeds {
        spells: 1.0,
        weapon_arts: 0.5,
    };
    // Its time at 1 is the least the growth asks above: the next level's is its own.
    let (time, next) = told_times(&tables, (3000, 3000), ((1, 0), true), |_| Some(4.0), speeds);
    assert!((time - 8.0).abs() < 1e-9 && next.is_some_and(|next| (next - 8.0).abs() < 1e-9));
}

#[test]
fn shared_art_helpers_match_their_tables_and_bounds() {
    for (art, expected) in [
        (1018, Some(8)),
        (1019, Some(51)),
        (1044, Some(47)),
        (1049, Some(45)),
        (1050, Some(6)),
        (1051, Some(48)),
        (1052, Some(12)),
        (1053, Some(46)),
        (1048, None),
        (1054, None),
        (0, None),
    ] {
        assert_eq!(cast_spell(art), expected, "{art}");
    }
    assert_eq!(kick_ratio(1, 0), 1.0);
    assert!((kick_ratio(1, 10) - 0.5).abs() < 1e-12);
    assert!((kick_ratio(2, 10) - 1.0).abs() < 1e-12);
    assert!((kick_ratio(3, 10) - 1.0).abs() < 1e-12);
    assert_eq!(table_of(999), Table::Spells);
    assert_eq!(table_of(1000), Table::WeaponArts);
    for (art, expected) in [
        (18, Table::Spells),
        (999, Table::Spells),
        (1000, Table::WeaponArts),
        (1018, Table::WeaponArts),
        (1019, Table::Spells),
        (1084, Table::WeaponArts),
        (1085, Table::Spells),
        (1086, Table::Spells),
        (1087, Table::Spells),
        (1088, Table::WeaponArts),
    ] {
        assert_eq!(art_kind(art), expected, "{art}");
    }
    assert!(Aim::<()>::Ground.admitted());
    assert!(Aim::<()>::Toward.admitted());
    assert!(Aim::<()>::Itself.admitted());
    assert!(Aim::At(()).admitted());
    assert!(!Aim::<()>::WantsDead.admitted());
    assert!(!Aim::<()>::WantsFriend.admitted());
    assert!(!Aim::<()>::Nothing.admitted());
    assert_eq!(crate::fight::creature_spell_base(0), 1);
    assert_eq!(crate::fight::creature_spell_base(4), 1);
    assert_eq!(crate::fight::creature_spell_base(5), 2);
    assert_eq!(crate::fight::creature_spell_base(25), 6);
}

#[test]
fn the_cannon_turns_and_shoots_only_after_its_flash() {
    // docs/re/arts.md, "The Dwarf's", 1087 (`0x518E44`, `0x5173AA`, `0x517B64`, `0x5174E7`):
    // before the flash it only waits or flashes, never turning or shooting; turning and shooting
    // run only from a later run.
    let first = 0.43;
    let rate = 1.0;
    assert_eq!(cannon_run(0.9, first, rate, 100.0, false), CannonRun::Wait);
    // Exact flash threshold (1 - 0.43 + 0.05 = 0.62) still waits; strictly below flashes.
    assert_eq!(
        cannon_run(
            1.0 - first + CANNON_FLASH_LEAD * rate,
            first,
            rate,
            100.0,
            false
        ),
        CannonRun::Wait
    );
    // Rate scaling: at rate 2.0 the flash threshold rises by 0.05 (to 0.67).
    assert_eq!(cannon_run(0.65, first, 2.0, 100.0, false), CannonRun::Flash);
    assert_eq!(cannon_run(0.65, first, 1.0, 100.0, false), CannonRun::Wait);
    assert_eq!(
        cannon_run(0.55, first, rate, 100.0, false),
        CannonRun::Flash
    );
    assert_eq!(cannon_run(0.2, first, rate, 100.0, false), CannonRun::Flash);
    // Once flashed: turns while left >= cannon_left(d), shoots strictly below.
    assert_eq!(cannon_run(0.55, first, rate, 100.0, true), CannonRun::Turn);
    assert_eq!(
        cannon_run(cannon_left(100.0), first, rate, 100.0, true),
        CannonRun::Turn
    );
    assert_eq!(cannon_run(0.47, first, rate, 100.0, true), CannonRun::Shoot);
    assert_eq!(cannon_run(0.35, first, rate, 1000.0, true), CannonRun::Turn);
    // Without a first hit point (first <= 0), skips the flash gate.
    assert_eq!(cannon_run(0.55, 0.0, rate, 100.0, false), CannonRun::Turn);
    assert_eq!(cannon_run(0.47, 0.0, rate, 100.0, false), CannonRun::Shoot);
}

#[test]
fn window_level_factor_matches_strike_and_special_art_factors() {
    let mut art = weapon_art(1001, [4.0, 0.5], 1);
    art.factor = [1.2, 0.2];
    art.value_58 = [1.5, 0.5];

    // Regular weapon art: W50, halved when dual-wielding.
    assert!((window_level_factor(1001, 4, &art, false) - 2.0).abs() < 1e-6);
    assert!((window_level_factor(1001, 4, &art, true) - 1.0).abs() < 1e-6);

    // Gladiator jump 1003: landing factor W58, halved when dual-wielding.
    assert!((window_level_factor(1003, 4, &art, false) - 3.5).abs() < 1e-6);
    assert!((window_level_factor(1003, 4, &art, true) - 1.75).abs() < 1e-6);

    // Dwarf hurl 1083: hurl_factor (unhalved, two-handed).
    assert!((window_level_factor(1083, 4, &art, false) - 3.5).abs() < 1e-6);
    assert!((window_level_factor(1083, 4, &art, true) - 3.5).abs() < 1e-6);

    // Vampiress dominate 1024/1025: sqrt(L)/value_58[1] + value_58[0], guarding step == 0.
    assert!((window_level_factor(1024, 4, &art, false) - (2.0 / 0.5 + 1.5)).abs() < 1e-6);
    let mut zero_step = art.clone();
    zero_step.value_58 = [1.5, 0.0];
    assert!((window_level_factor(1025, 4, &zero_step, false) - 1.5).abs() < 1e-6);

    // Gladiator backbreaker 1010: backbreaker_factor (unhalved).
    assert!(
        (window_level_factor(1010, 4, &art, false) - f64::from(backbreaker_factor(4))).abs() < 1e-6
    );
    assert!(
        (window_level_factor(1010, 4, &art, true) - f64::from(backbreaker_factor(4))).abs() < 1e-6
    );

    // Other ids yield 0.0.
    assert_eq!(window_level_factor(1099, 4, &art, false), 0.0);
}

#[test]
fn class_art_applicability_helpers_match_tables_and_rules() {
    let make_spell = |id: u16, classes: u32, dmg: [u16; 2]| Spell {
        id,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 1,
        regeneration: [10, 2],
        effects: {
            let mut e = [[0, 0]; 13];
            e[1] = dmg;
            e
        },
        values: [[0, 0]; 3],
        caps: [0; 3],
        element: 0,
        classes,
        flags: 0,
    };
    let make_wa = |id: u16, classes: u32| WeaponArt {
        id,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        value_3c: 0,
        regeneration: [5.0, 1.0],
        distance: 0,
        launch: 1,
        factor: [1.0, 0.1],
        value_58: [0.0; 2],
        value_60: [0; 2],
        value_68: [0; 2],
        classes,
        flags: 0,
    };
    let tables = Tables {
        spells: vec![
            make_spell(5, class_mask(3), [10, 5]), // Mage fireball (dmg)
            make_spell(45, 0, [6, 9]),             // Dark Elf trap 1049 cast spell (dmg)
            make_spell(51, 0, [0, 5]),             // Seraphim 1019 cast spell (step dmg only)
            make_spell(8, 0, [10, 10]),            // Seraphim 1018 BFG cast spell (weapon mult)
            make_spell(55, class_mask(8), [0, 0]), // Dwarf taunt (no dmg)
            make_spell(56, class_mask(8), [8, 8]), // Dwarf mine (weapon mult, not spells)
            make_spell(60, class_mask(9), [5, 0]), // Daemon spell (base dmg only)
        ],
        weapon_arts: vec![
            make_wa(1018, class_mask(1)), // BFG alone shouldn't mark spell damage
            make_wa(1019, class_mask(1)), // Seraphim cast art (spell regen + spell dmg)
            make_wa(1057, class_mask(2)), // Gladiator weapon art
            make_wa(1049, class_mask(4)), // Dark Elf trap (casts 45 -> spell dmg, no spell regen)
            make_wa(1078, class_mask(8)), // Dwarf weapon art
        ],
    };

    // Spell regeneration: Seraphim (via 1019), Mage (spell 5), Daemon (spell 60); NOT Gladiator,
    // Dark Elf, Vampiress, Dwarf (kind == 8 copies weapon_arts), or non-hero (0).
    assert!(uses_spell_regeneration(1, &tables));
    assert!(!uses_spell_regeneration(2, &tables));
    assert!(uses_spell_regeneration(3, &tables));
    assert!(!uses_spell_regeneration(4, &tables));
    assert!(!uses_spell_regeneration(6, &tables));
    assert!(!uses_spell_regeneration(8, &tables));
    assert!(uses_spell_regeneration(9, &tables));
    assert!(!uses_spell_regeneration(0, &tables));

    // Spell damage: Seraphim (1019->51), Mage (5), Dark Elf (1049->45), Daemon (60); NOT
    // Gladiator, Vampiress, Dwarf (55 no dmg, 56 excluded), or non-hero (0).
    assert!(uses_spell_damage(1, &tables));
    assert!(!uses_spell_damage(2, &tables));
    assert!(uses_spell_damage(3, &tables));
    assert!(uses_spell_damage(4, &tables));
    assert!(!uses_spell_damage(6, &tables));
    assert!(!uses_spell_damage(8, &tables));
    assert!(uses_spell_damage(9, &tables));
    assert!(!uses_spell_damage(0, &tables));

    // BFG 1018 alone does not confer spell damage or spell regen.
    let bfg_only = Tables {
        spells: vec![make_spell(8, 0, [10, 10])],
        weapon_arts: vec![make_wa(1018, class_mask(1))],
    };
    assert!(!uses_spell_damage(1, &bfg_only));
    assert!(!uses_spell_regeneration(1, &bfg_only));

    // Cast-spell lookup matches the exact spell ID, not another damaging spell in the table.
    let zero_trap = Tables {
        spells: vec![
            make_spell(5, class_mask(3), [10, 5]),
            make_spell(45, 0, [0, 0]),
        ],
        weapon_arts: vec![make_wa(1049, class_mask(4))],
    };
    assert!(!uses_spell_damage(4, &zero_trap));

    // Weapon arts: Mage (3) and non-hero (0) false; Gladiator, Dark Elf, Dwarf, Seraphim true.
    assert!(uses_weapon_arts(1, &tables));
    assert!(uses_weapon_arts(2, &tables));
    assert!(!uses_weapon_arts(3, &tables));
    assert!(uses_weapon_arts(4, &tables));
    assert!(uses_weapon_arts(8, &tables));
    assert!(!uses_weapon_arts(0, &tables));

    // class_admits_art checks spell and weapon_art IDs and class masks.
    assert!(class_admits_art(5, 3, &tables));
    assert!(!class_admits_art(5, 2, &tables));
    assert!(!class_admits_art(999, 3, &tables));
    assert!(class_admits_art(1057, 2, &tables));
    assert!(!class_admits_art(1057, 3, &tables));
    assert!(!class_admits_art(1999, 2, &tables));
    assert!(!class_admits_art(45, 4, &tables));
    assert!(!class_admits_art(5, 0, &tables));
}
