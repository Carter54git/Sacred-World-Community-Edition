//! Tests on the GOG installation files: every section of the hero templates, and what the reader
//! decodes of them and of the two heroes that the installation ships in `save/` (the items, the
//! summaries, the stats, the weapon sets and the art slots), against the rows of the Python
//! prototype `tools/analysis/formats/amh_dump.py`. CI does not have the game files, so the tests
//! are ignored by default.

use std::ffi::OsStr;
use std::fs;

use super::*;
use crate::testing::{game_file, run_python, scratch_dir};

#[test]
#[ignore = "needs the game files in OriginalGame/ and Python"]
fn every_section_matches_amh_dump_py() {
    let out = scratch_dir("amh");
    let rows = out.join("rows.tsv");
    let game = opensacred_locate::original();
    run_python(
        "tools/analysis/formats/amh_dump.py",
        &[
            OsStr::new("--game-dir"),
            game.as_os_str(),
            OsStr::new("--rows"),
            rows.as_os_str(),
        ],
    );
    let mut ours = Vec::new();
    for path in (0..8).map(|i| format!("Templates/Hero{i:02}.ptx")) {
        let amh = Amh::parse(&game_file(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let summary = amh.summary().unwrap();
        assert!((1..=9).contains(&summary.class), "{path}");
        assert!(summary.name.is_empty(), "{path}");
        for s in &amh.sections {
            ours.push(format!(
                "{path}\t{}\t{}\t{}\t{}\t{}\t{:08x}",
                s.slot,
                s.tag,
                s.size,
                u8::from(s.compressed),
                s.data.len(),
                crc32fast::hash(&s.data)
            ));
        }
    }
    let theirs = fs::read_to_string(&rows).unwrap();
    assert_eq!(ours, theirs.lines().skip(1).collect::<Vec<_>>());
    fs::remove_dir_all(out).unwrap();
}

#[test]
#[ignore = "needs the game files in OriginalGame/ and Python"]
fn every_item_matches_amh_dump_py() {
    let out = scratch_dir("amh-items");
    let rows = out.join("items.tsv");
    let game = opensacred_locate::original();
    run_python(
        "tools/analysis/formats/amh_dump.py",
        &[
            OsStr::new("--game-dir"),
            game.as_os_str(),
            OsStr::new("--items"),
            rows.as_os_str(),
            OsStr::new("--saves"),
        ],
    );
    let mut ours = Vec::new();
    // The templates, and the two heroes that the installation ships in `save/`, whose blocks hold
    // their socketed items' records (docs/02 §9).
    let paths = (0..8)
        .map(|i| format!("Templates/Hero{i:02}.ptx"))
        .chain(["save/hero06.pax".to_owned(), "save/hero07.pax".to_owned()]);
    for path in paths {
        let amh = Amh::parse(&game_file(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let packed = amh.backpack().unwrap();
        for item in amh.items().unwrap() {
            ours.push(format!(
                "{path}\t{}\t{}\t{}\t{:08x}\t{:08x}",
                item.id,
                item.item,
                u8::from(packed.iter().any(|packed| packed.id == item.id)),
                crc32fast::hash(&item.record),
                item.name
            ));
        }
    }
    let theirs = fs::read_to_string(&rows).unwrap();
    assert_eq!(ours, theirs.lines().skip(1).collect::<Vec<_>>());
    // The templates wear 14 items, one to three each, and the two heroes 38 of their 110
    // (docs/02 §9).
    assert_eq!(ours.len(), 156);
    assert_eq!(ours.iter().filter(|row| row.contains("\t0\t")).count(), 52);
    fs::remove_dir_all(out).unwrap();
}

#[test]
#[ignore = "needs the game files in OriginalGame/ and Python"]
fn every_combat_art_matches_amh_dump_py() {
    let out = scratch_dir("amh-arts");
    let rows = out.join("arts.tsv");
    let game = opensacred_locate::original();
    run_python(
        "tools/analysis/formats/amh_dump.py",
        &[
            OsStr::new("--game-dir"),
            game.as_os_str(),
            OsStr::new("--arts"),
            rows.as_os_str(),
        ],
    );
    let mut ours = Vec::new();
    for path in (0..8).map(|i| format!("Templates/Hero{i:02}.ptx")) {
        let amh = Amh::parse(&game_file(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        for (k, art) in amh.arts().unwrap().iter().enumerate() {
            ours.push(format!(
                "{path}\t{k}\t{}\t{}\t{}\t{}\t{}\t{:08x}\t{:08x}\t{:08x}",
                art.table,
                art.id,
                art.level,
                art.bonus,
                art.flags,
                art.time.to_bits(),
                art.factor.to_bits(),
                art.remaining.to_bits()
            ));
        }
    }
    let theirs = fs::read_to_string(&rows).unwrap();
    assert_eq!(ours, theirs.lines().skip(1).collect::<Vec<_>>());
    // Two arts in each template but the Daemon's three and the Vampiress's four.
    assert_eq!(ours.len(), 19);
    // The Seraphim's: 1071 of the second table and 18 of the first, at level 1 with their
    // records' times, the second taught by a rune (docs/re/arts.md).
    let amh = Amh::parse(&game_file("Templates/Hero01.ptx")).unwrap();
    let arts: Vec<_> = amh
        .arts()
        .unwrap()
        .iter()
        .map(|a| (a.table, a.id, a.level, a.flags, a.time))
        .collect();
    assert_eq!(arts, [(2, 1071, 1, 0, 15.0), (1, 18, 1, 1, 24.0)]);
    fs::remove_dir_all(out).unwrap();
}

#[test]
#[ignore = "needs the game files in OriginalGame/ and Python"]
fn every_backpack_matches_amh_dump_py() {
    let out = scratch_dir("amh-backpack");
    let rows = out.join("backpack.tsv");
    let game = opensacred_locate::original();
    run_python(
        "tools/analysis/formats/amh_dump.py",
        &[
            OsStr::new("--game-dir"),
            game.as_os_str(),
            OsStr::new("--backpack"),
            rows.as_os_str(),
        ],
    );
    let mut ours = Vec::new();
    for path in (0..8).map(|i| format!("Templates/Hero{i:02}.ptx")) {
        let amh = Amh::parse(&game_file(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        for packed in amh.backpack().unwrap() {
            ours.push(format!(
                "{path}\t{}\t{}\t{}\t{}\t{}\t{}",
                packed.id, packed.at.0, packed.at.1, packed.size.0, packed.size.1, packed.item
            ));
        }
    }
    let theirs = fs::read_to_string(&rows).unwrap();
    assert_eq!(ours, theirs.lines().skip(1).collect::<Vec<_>>());
    // Each template's four: three healing potions down the first column and the large torch of
    // 1 × 2 below them (docs/02 §9).
    let amh = Amh::parse(&game_file("Templates/Hero01.ptx")).unwrap();
    let packed: Vec<_> = amh
        .backpack()
        .unwrap()
        .iter()
        .map(|p| (p.at, p.size, p.item))
        .collect();
    assert_eq!(
        packed,
        [
            ((0, 0), (1, 1), 5171),
            ((0, 1), (1, 1), 5171),
            ((0, 2), (1, 1), 5171),
            ((0, 3), (1, 2), 5633)
        ]
    );
    fs::remove_dir_all(out).unwrap();
}

#[test]
#[ignore = "needs the game files in OriginalGame/ and Python"]
fn every_summary_matches_amh_dump_py() {
    let out = scratch_dir("amh-summaries");
    let rows = out.join("summaries.tsv");
    let game = opensacred_locate::original();
    run_python(
        "tools/analysis/formats/amh_dump.py",
        &[
            OsStr::new("--game-dir"),
            game.as_os_str(),
            OsStr::new("--summaries"),
            rows.as_os_str(),
            OsStr::new("--saves"),
        ],
    );
    let paths = (0..8)
        .map(|i| format!("Templates/Hero{i:02}.ptx"))
        .chain(["save/hero06.pax".to_owned(), "save/hero07.pax".to_owned()]);
    let mut ours = Vec::new();
    for path in paths {
        let amh = Amh::parse(&game_file(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let summary = amh.summary().unwrap();
        let equipment: Vec<String> = summary
            .equipment
            .iter()
            .enumerate()
            .filter(|&(_, &item)| item != 0)
            .map(|(slot, item)| format!("{slot}:{item}"))
            .collect();
        let won: String = summary
            .won
            .iter()
            .map(|&won| if won { '1' } else { '0' })
            .collect();
        ours.push(format!(
            "{path}\t{}\t{}\t{}\t{won}",
            summary.level,
            summary.class,
            equipment.join(",")
        ));
    }
    let theirs = fs::read_to_string(&rows).unwrap();
    assert_eq!(ours, theirs.lines().skip(1).collect::<Vec<_>>());
    // A template's summary names its weapon alone, the saved Dwarf's 15 items and the Daemon's
    // 14, and no file a difficulty won (docs/02 §9).
    let counts: Vec<usize> = ours
        .iter()
        .map(|row| row.split('\t').nth(3).unwrap().split(',').count())
        .collect();
    assert_eq!(counts, [1, 1, 1, 1, 1, 1, 1, 2, 15, 14]);
    assert!(ours.iter().all(|row| row.ends_with("\t000000")));
    fs::remove_dir_all(out).unwrap();
}

#[test]
#[ignore = "needs the game files in OriginalGame/ and Python"]
fn every_creatures_stats_match_amh_dump_py() {
    let out = scratch_dir("amh-stats");
    let rows = out.join("stats.tsv");
    let game = opensacred_locate::original();
    run_python(
        "tools/analysis/formats/amh_dump.py",
        &[
            OsStr::new("--game-dir"),
            game.as_os_str(),
            OsStr::new("--stats"),
            rows.as_os_str(),
            OsStr::new("--saves"),
        ],
    );
    let paths = (0..8)
        .map(|i| format!("Templates/Hero{i:02}.ptx"))
        .chain(["save/hero06.pax".to_owned(), "save/hero07.pax".to_owned()]);
    let joined = |values: &[String]| values.join(",");
    let mut ours = Vec::new();
    for path in paths {
        let amh = Amh::parse(&game_file(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let s = amh.stats().unwrap();
        let skills: Vec<String> = (0..8)
            .filter(|&k| s.skills[k] != 0)
            .map(|k| format!("{k}:{}:{}:{}", s.skills[k], s.bases[k], s.bonuses[k]))
            .collect();
        let equipment: Vec<String> = amh
            .equipment()
            .unwrap()
            .iter()
            .enumerate()
            .filter(|&(_, &id)| id != 0)
            .map(|(slot, id)| format!("{slot}:{id}"))
            .collect();
        ours.push(format!(
            "{path}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            s.class,
            s.level,
            s.experience,
            s.gold,
            joined(&s.attributes.map(|v| v.to_string())),
            joined(&s.base.map(|v| v.to_string())),
            joined(&s.spent.map(|v| v.to_string())),
            s.attribute_points,
            skills.join(","),
            s.skill_points,
            s.to_learn,
            equipment.join(",")
        ));
    }
    let theirs = fs::read_to_string(&rows).unwrap();
    assert_eq!(ours, theirs.lines().skip(1).collect::<Vec<_>>());
    fs::remove_dir_all(out).unwrap();
}

#[test]
#[ignore = "needs the game files in OriginalGame/ and Python"]
fn every_weapon_set_and_socketed_record_matches_amh_dump_py() {
    let out = scratch_dir("amh-sets");
    let (sets, sockets) = (out.join("sets.tsv"), out.join("sockets.tsv"));
    let game = opensacred_locate::original();
    run_python(
        "tools/analysis/formats/amh_dump.py",
        &[
            OsStr::new("--game-dir"),
            game.as_os_str(),
            OsStr::new("--sets"),
            sets.as_os_str(),
            OsStr::new("--sockets"),
            sockets.as_os_str(),
            OsStr::new("--saves"),
        ],
    );
    let paths = (0..8)
        .map(|i| format!("Templates/Hero{i:02}.ptx"))
        .chain(["save/hero06.pax".to_owned(), "save/hero07.pax".to_owned()]);
    let (mut our_sets, mut our_sockets) = (Vec::new(), Vec::new());
    for path in paths {
        let amh = Amh::parse(&game_file(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        for (set, halves) in amh.sets().unwrap().iter().enumerate() {
            for (half, &id) in halves.iter().enumerate() {
                if id != 0 {
                    our_sets.push(format!("{path}\t{set}\t{half}\t{id}"));
                }
            }
        }
        for item in amh.items().unwrap() {
            for (k, record) in item.socketed.iter().enumerate() {
                let kind = u32::from_le_bytes(record[..4].try_into().unwrap());
                our_sockets.push(format!(
                    "{path}\t{}\t{k}\t{kind}\t{:08x}",
                    item.id,
                    crc32fast::hash(record)
                ));
            }
        }
    }
    let rows = |path: &std::path::Path| {
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .skip(1)
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(our_sets, rows(&sets));
    assert_eq!(our_sockets, rows(&sockets));
    // A template's first set holds its weapon, the saves' five sets 6 and 7 halves; the
    // Dwarf's two socketed items hold one record each (docs/02 §9).
    assert_eq!((our_sets.len(), our_sockets.len()), (22, 2));
    fs::remove_dir_all(out).unwrap();
}

#[test]
#[ignore = "needs the game files in OriginalGame/ and Python"]
fn every_art_slot_matches_amh_dump_py() {
    let out = scratch_dir("amh-art-slots");
    let rows = out.join("art-slots.tsv");
    let game = opensacred_locate::original();
    run_python(
        "tools/analysis/formats/amh_dump.py",
        &[
            OsStr::new("--game-dir"),
            game.as_os_str(),
            OsStr::new("--art-slots"),
            rows.as_os_str(),
            OsStr::new("--saves"),
        ],
    );
    let paths = (0..8)
        .map(|i| format!("Templates/Hero{i:02}.ptx"))
        .chain(["save/hero06.pax".to_owned(), "save/hero07.pax".to_owned()]);
    let mut ours = Vec::new();
    for path in paths {
        let amh = Amh::parse(&game_file(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let (slots, selected) = amh.art_slots().unwrap();
        let bank = |b: usize| {
            slots
                .iter()
                .enumerate()
                .filter(|(_, banks)| banks[b].0 != 0)
                .map(|(s, banks)| format!("{s}:{}:{}", banks[b].0, banks[b].1))
                .collect::<Vec<_>>()
                .join(",")
        };
        ours.push(format!(
            "{path}\t{}\t{}\t{},{}",
            bank(0),
            bank(1),
            selected[0],
            selected[1]
        ));
    }
    let theirs = fs::read_to_string(&rows).unwrap();
    assert_eq!(ours, theirs.lines().skip(1).collect::<Vec<_>>());
    // The Dwarf's four weapon arts, his fourth set and his second slot selected (docs/02 §9).
    assert!(ours[8].ends_with("\t3,1"), "{}", ours[8]);
    fs::remove_dir_all(out).unwrap();
}

#[test]
#[ignore = "needs the game files in OriginalGame/"]
fn every_explored_section_decodes_shipped_heroes_and_templates() {
    let dwarf = Amh::parse(&game_file("save/hero06.pax"))
        .unwrap()
        .explored()
        .unwrap();
    let dwarf_ids: Vec<u32> = dwarf.iter().map(|&(id, _)| id).collect();
    let dwarf_nonzero: usize = dwarf
        .iter()
        .flat_map(|(_, bits)| bits.iter())
        .filter(|&&b| b != 0)
        .count();
    assert_eq!(dwarf_ids, [2582, 2656, 2852, 3180, 3255]);
    assert_eq!(dwarf_nonzero, 205);

    let daemon = Amh::parse(&game_file("save/hero07.pax"))
        .unwrap()
        .explored()
        .unwrap();
    let daemon_ids: Vec<u32> = daemon.iter().map(|&(id, _)| id).collect();
    let daemon_nonzero: usize = daemon
        .iter()
        .flat_map(|(_, bits)| bits.iter())
        .filter(|&&b| b != 0)
        .count();
    assert_eq!(daemon_ids, [1594, 1665, 2582, 2656, 3180, 3181, 3255, 3256]);
    assert_eq!(daemon_nonzero, 217);

    for i in 0..8 {
        let path = format!("Templates/Hero{i:02}.ptx");
        let sectors = Amh::parse(&game_file(&path)).unwrap().explored().unwrap();
        let nonzero: usize = sectors
            .iter()
            .flat_map(|(_, bits)| bits.iter())
            .filter(|&&b| b != 0)
            .count();
        assert!(
            (1..=3).contains(&sectors.len()),
            "{path}: {}",
            sectors.len()
        );
        assert!((30..=35).contains(&nonzero), "{path}: {nonzero}");
    }
}
