//! The installation's heroes of the Underworld campaign, `heroes.ron`'s `saved` (the Dwarf of
//! `hero06.pax` and the Daemon of `hero07.pax`, docs/02 §9; docs/decisions/interface.md, "The
//! installation's Underworld heroes"), made characters of the heroes' folder (#4193) as the
//! original's loader puts a hero's file over the hero made for its class (`0x6058A0`;
//! docs/re/underworld.md, "What the hero's file carries"; #2362): its level and
//! experience, the attribute points spent on each attribute and those left, its skills with their
//! bases, the skill points and the skills left to learn, and its gold, of its creature section
//! (docs/02 §9, "The creature"); its items in place of its template's: those its equipment's slots
//! hold worn in them, those of its backpack at their cells and its weapon sets, the set in its
//! hands selected, each of its record's values with the items in its sockets; its bar's art slots
//! and the slot its file selects (#2370); its combat arts its file's; the difficulties its summary
//! tells it won; and its kills, resurrections, survival counter, time played and runes given of its
//! statistics' section (docs/02 §9, "The statistics"). `exports` writes them into the folder as it
//! makes it, and a game started with one puts its character on its hero as any of the folder's
//! (`saves::Chosen`), its health full once its items' values are in it.

use std::path::Path;

use anyhow::{Context, Result, anyhow};
use bevy::log::warn;
use opensacred_data::heroes::{HeroEntry, Heroes, SavedHero, Socketed, Worn};
use opensacred_data::tables::Balance;
use opensacred_rules::drops::{Dropped, Kind};

use crate::drops::Tables;
use crate::game::Class;
use crate::pickup::Pack;
use crate::saves::{Character, HANDS};
use crate::sets::{SETS, WeaponSets};

/// The installation's heroes of `shared`'s assets (`heroes.ron`'s `saved`), each its slot's
/// character, its items made by `tables`; none where the index lacks them, and one that cannot be
/// made left out, its error in the log.
pub fn characters(shared: &crate::sectors::Shared, tables: &Tables) -> Vec<(u8, Character)> {
    let path = shared
        .assets
        .join("heroes")
        .join(opensacred_data::heroes::INDEX);
    let index = crate::files::read_to_string(&path)
        .map_err(|e| anyhow!("reading {}: {e}", path.display()))
        .and_then(|text| {
            ron::from_str::<Heroes>(&text).map_err(|e| anyhow!("parsing {}: {e}", path.display()))
        });
    let saved = match index {
        Ok(index) => index.saved,
        Err(e) => {
            warn!("shipped_heroes: none: {e:#}");
            return Vec::new();
        }
    };
    let balance = shared.tables.balance().ok();
    saved
        .iter()
        .filter_map(|hero| {
            let made = crate::game::record(&shared.tables, hero.hero.class).and_then(|record| {
                character(
                    hero,
                    opensacred_rules::fight::Base::of(&record),
                    (&shared.assets, balance),
                    Some(tables),
                )
            });
            match made {
                Ok(character) => Some((hero.slot, character)),
                Err(e) => {
                    warn!("shipped_heroes: the slot {}: {e:#}", hero.slot);
                    None
                }
            }
        })
        .collect()
}

/// The character of the installation's hero `saved`: its values over its class's `base` (its
/// record's of `Creature.pak`), its combat arts its file's, their times by the arts' tables of
/// `assets` and the balance and by its skills (which the game's values make anew with its items'
/// bonuses as the hero stands, `arts`), its items made by `tables`, its seconds played
/// (docs/decisions/interface.md, "The installation's heroes' seconds played"), and its wins those
/// its summary tells.
pub fn character(
    saved: &SavedHero,
    mut base: opensacred_rules::fight::Base,
    (assets, balance): (&Path, Option<&Balance>),
    tables: Option<&Tables>,
) -> Result<Character> {
    let hero = Shipped(&saved.hero);
    let kind = saved.hero.class;
    let class = Class::of_creature(kind).with_context(|| format!("no hero's class {kind}"))?;
    hero.base(&mut base);
    let experience = hero.experience();
    let skills = crate::fight::hero_skills(&base, experience.level, &Default::default());
    let arts = crate::arts::HeroArts::of_hero(assets, kind, &saved.hero.arts, skills, balance).arts;
    let mut pack = Pack::default();
    hero.pack(&mut pack, tables);
    let mut wins = crate::statistics::Wins::default();
    for (count, &won) in wins.0.iter_mut().zip(&saved.won) {
        *count = u8::from(won);
    }
    let statistics = saved.statistics;
    #[expect(
        clippy::cast_precision_loss,
        reason = "a counter's whole seconds, far below the 2^24 that a float keeps whole"
    )]
    let survival = statistics.survival as f32;
    Ok(Character {
        version: crate::saves::VERSION,
        name: saved.name.clone(),
        class,
        experience,
        base,
        arts,
        slots: hero.art_slots(),
        selected: None,
        combos: Default::default(),
        pack: pack.kept(),
        sets: hero.sets(tables),
        tally: crate::statistics::Tally {
            kills: statistics.kills,
            rises: statistics.rises,
            played: f64::from(statistics.played),
        },
        kills: Default::default(),
        history: Default::default(),
        wins,
        runes_given: statistics.runes_given,
        quests: Default::default(),
        survival,
        // The installation's heroes' sections `0xCE` hold no quest bit (docs/re/saves.md, "The
        // hero's quest bits").
        quest_bits: Default::default(),
        // All shipped `.pax` files hold 0 at `0xC7` byte 943 (`+0x578`; docs/02 §9).
        portals: 0,
    })
}

/// An installation's hero, its entry of `heroes.ron`.
struct Shipped<'a>(&'a HeroEntry);

impl Shipped<'_> {
    /// The item of the object `id` that the hero wears or holds.
    fn worn(&self, id: u32) -> Option<&Worn> {
        self.0.worn.iter().find(|worn| worn.id == id)
    }

    /// Its weapon sets, each half's item of the object its file names, and the selected one the
    /// set whose halves its hands' slots hold (`0x6058A0` puts the hands' items in the slots 12
    /// and 13), else the first.
    fn sets(&self, tables: Option<&Tables>) -> WeaponSets {
        let mut sets = WeaponSets::default();
        for (set, halves) in self.0.sets.iter().enumerate().take(SETS) {
            for (half, &id) in halves.iter().enumerate() {
                sets.halves[set][half] = self.worn(id).map(|worn| {
                    dropped(tables, (worn.item, &worn.words, worn.name), &worn.socketed)
                });
            }
        }
        let hands = HANDS.map(|slot| {
            self.0
                .equipment
                .iter()
                .find(|&&(at, _)| at == slot)
                .map_or(0, |&(_, id)| id)
        });
        // The set its file names selected where its hands' slots hold its halves, else the first
        // whose halves they hold.
        sets.selected = Some(usize::from(self.0.selected[0]))
            .filter(|&set| {
                set < SETS && self.0.sets.get(set).is_some_and(|&halves| halves == hands)
            })
            .or_else(|| {
                self.0
                    .sets
                    .iter()
                    .position(|&halves| halves == hands && hands != [0, 0])
            })
            .unwrap_or(0);
        sets
    }

    /// Its bar's art slots, each slot's art of its two banks, the day's and the Vampiress's
    /// night's (a combo's as the combos' arts, `0x200` and its index, `combos`), and the slot its
    /// file selects (#2370, #2928).
    fn art_slots(&self) -> crate::art_slots::ArtSlots {
        let bank = |records: &[(u32, u32)]| {
            let mut arts = [None; crate::art_slots::SLOTS];
            for (slot, &(kind, id)) in arts.iter_mut().zip(records) {
                *slot = match kind {
                    2 | 3 => u16::try_from(id).ok(),
                    4 => u16::try_from(id)
                        .ok()
                        .map(|index| opensacred_rules::combos::FIRST + index),
                    _ => None,
                };
            }
            arts
        };
        crate::art_slots::ArtSlots::carried(
            bank(&self.0.art_slots),
            bank(&self.0.night_art_slots),
            usize::from(self.0.selected[1]),
        )
    }

    /// Puts its items into the empty pack `pack`: its backpack's at their cells and those its
    /// equipment's slots hold but the hands' worn, its gold its own.
    fn pack(&self, pack: &mut Pack, tables: Option<&Tables>) {
        pack.gold = self.0.stats.gold;
        for carried in &self.0.backpack {
            let item = dropped(
                tables,
                (carried.item, &carried.words, carried.name),
                &carried.socketed,
            );
            if !pack.put(item, carried.at, carried.size) {
                warn!(
                    "shipped_heroes: the item {} does not fit at {:?}",
                    carried.item, carried.at
                );
            }
        }
        for &(slot, id) in &self.0.equipment {
            if HANDS.contains(&slot) {
                continue;
            }
            let Some(worn) = self.worn(id) else {
                warn!("shipped_heroes: no item {id} for the slot {slot}");
                continue;
            };
            let item = dropped(tables, (worn.item, &worn.words, worn.name), &worn.socketed);
            if !pack.wear_picked(item, slot) {
                warn!(
                    "shipped_heroes: the slot {slot} does not take the item {}",
                    worn.item
                );
            }
        }
    }

    /// Its experience: its points at its level, the points and skills its file leaves it, and
    /// the slots that hold its skills.
    fn experience(&self) -> opensacred_rules::fight::Experience {
        let s = &self.0.stats;
        let held = s.skills.iter().filter(|&&skill| skill != 0).count();
        opensacred_rules::fight::Experience::carried(
            (u64::from(s.experience), self.0.level),
            (
                u32::from(s.attribute_points),
                u32::from(s.skill_points),
                u32::from(s.to_learn),
            ),
            u32::try_from(held).unwrap_or(0),
        )
    }

    /// Its class's values `base` with its own skills and their bases in its first slots, the
    /// others empty, and the attribute points it spent.
    fn base(&self, base: &mut opensacred_rules::fight::Base) {
        let stats = &self.0.stats;
        base.skills = [0; opensacred_rules::fight::SLOTS];
        base.skills[..stats.skills.len()].copy_from_slice(&stats.skills);
        base.levels = [0; opensacred_rules::fight::SLOTS];
        base.levels[..stats.bases.len()].copy_from_slice(&stats.bases);
        base.extras = stats.spent;
    }
}

/// An item of the hero's file, as the game holds it (as `sets` makes its template's): of its
/// type's kind, its record's values at its template's scale, by which its own level is worked
/// out as the client works it out for every record it loads (`0x5D3AB0`), the key of the name
/// its object keeps (#2390), and the items in its sockets of theirs with their smiths' tiers
/// (#1661).
fn dropped(
    tables: Option<&Tables>,
    (item, words, name_key): (u32, &[u16], u32),
    socketed: &[Socketed],
) -> Dropped {
    let kind = tables
        .and_then(|tables| tables.catalogue().kind(item))
        .unwrap_or(Kind::Other);
    let mut values = opensacred_rules::fight::ItemValues::of_record(words);
    values.scale = tables.map_or(0, |tables| tables.template_scale(item));
    Dropped {
        kind,
        item,
        level: 0,
        key: 16,
        quality: 0,
        amount: 1,
        values: Some(values),
        named: None,
        socketed: socketed
            .iter()
            .map(|socket| {
                let inner = dropped(tables, (socket.item, &socket.words, 0), &[]);
                let values = tables.map_or_else(
                    || opensacred_rules::fight::ItemValues::of_record(&socket.words),
                    |tables| tables.values(&inner),
                );
                opensacred_rules::smith::Socketed {
                    item: inner,
                    values,
                    tier: socket.tier,
                }
            })
            .collect(),
        name_key,
        script: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An item worn of the object `id` and the type `item`, its record's words empty.
    fn worn(id: u32, item: u32) -> Worn {
        Worn {
            id,
            item,
            words: Vec::new(),
            socketed: Vec::new(),
            name: 0,
            half: None,
        }
    }

    #[test]
    fn the_hands_set_is_selected_and_the_hands_slots_are_not_worn() {
        let hero = HeroEntry {
            worn: vec![
                worn(69, 1848),
                worn(73, 3096),
                worn(74, 1856),
                worn(56, 7725),
            ],
            equipment: vec![(0, 56), (12, 73), (13, 74)],
            sets: vec![[69, 0], [0, 0], [0, 0], [73, 74], [0, 0]],
            ..HeroEntry::default()
        };
        let shipped = Shipped(&hero);
        let sets = shipped.sets(None);
        assert_eq!(sets.selected, 3);
        let items = |set: usize| sets.halves[set].clone().map(|half| half.map(|d| d.item));
        assert_eq!(
            (items(0), items(3)),
            ([Some(1848), None], [Some(3096), Some(1856)])
        );
        let mut pack = Pack::default();
        shipped.pack(&mut pack, None);
        let worn: Vec<_> = pack
            .worn
            .iter()
            .enumerate()
            .filter_map(|(slot, worn)| Some((slot, worn.as_ref()?.1.item)))
            .collect();
        assert_eq!(worn, [(0, 7725)]);
    }

    #[test]
    fn the_bars_slots_take_their_arts_and_the_selected_slot() {
        let hero = HeroEntry {
            art_slots: vec![(3, 1080), (2, 60), (4, 1), (0, 0), (0, 0)],
            night_art_slots: vec![(0, 0), (3, 1023), (0, 0), (0, 0), (2, 61)],
            selected: [3, 1],
            ..HeroEntry::default()
        };
        let mut slots = Shipped(&hero).art_slots();
        // A combo's slot holds its art, 0x200 and its index (`combos`).
        assert_eq!(slots.arts, [Some(1080), Some(60), Some(0x201), None, None]);
        assert_eq!((slots.selected, slots.selected_art()), (1, Some(60)));
        // The second bank is the Vampiress's night's (#2928).
        slots.turn(true);
        assert_eq!(slots.arts, [None, Some(1023), None, None, Some(61)]);
        assert_eq!((slots.selected, slots.selected_art()), (1, Some(1023)));
    }

    #[test]
    fn the_installations_dwarf_takes_his_files_values() {
        let hero = HeroEntry {
            level: 29,
            stats: opensacred_data::heroes::HeroStats {
                experience: 1_800_000,
                gold: 977_384,
                spent: [0, 0, 14, 14, 0, 0],
                attribute_points: 0,
                skills: [2, 10, 11, 5, 29, 0, 0, 0],
                bases: [23, 13, 10, 10, 13, 0, 0, 0],
                skill_points: 9,
                to_learn: 1,
            },
            ..HeroEntry::default()
        };
        let shipped = Shipped(&hero);
        let experience = shipped.experience();
        assert_eq!(
            (
                experience.points,
                experience.level,
                experience.skill_points,
                experience.to_learn()
            ),
            (1_800_000, 29, 9, 1)
        );
        let mut base = opensacred_rules::fight::Base::default();
        base.skills[8] = 3;
        shipped.base(&mut base);
        assert_eq!(base.skills[..8], hero.stats.skills);
        assert_eq!(base.levels[..8], hero.stats.bases);
        assert_eq!(base.skills[8..], [0; 10]);
        assert_eq!(base.levels[8..], [0; 10]);
        assert_eq!(base.extras, hero.stats.spent);
        let mut pack = Pack::default();
        shipped.pack(&mut pack, None);
        assert_eq!(pack.gold, 977_384);
    }

    #[test]
    fn a_character_is_made_of_an_installations_hero_with_its_values_items_and_arts() {
        let art = |id, flags| opensacred_data::heroes::HeroArt {
            table: 2,
            id,
            level: 4,
            bonus: 0,
            flags,
            time: 30.0,
            factor: 1.0,
            remaining: 0.0,
        };
        let saved = SavedHero {
            slot: 6,
            name: "Ulf".to_owned(),
            hero: HeroEntry {
                class: Class::Dwarf.creature(),
                level: 29,
                stats: opensacred_data::heroes::HeroStats {
                    experience: 1_800_000,
                    gold: 977_384,
                    skills: [2, 10, 11, 0, 0, 0, 0, 0],
                    bases: [23, 13, 10, 0, 0, 0, 0, 0],
                    skill_points: 9,
                    to_learn: 1,
                    ..Default::default()
                },
                worn: vec![worn(56, 7725), worn(73, 3096)],
                equipment: vec![(0, 56), (12, 73)],
                sets: vec![[73, 0], [0, 0], [0, 0], [0, 0], [0, 0]],
                backpack: vec![opensacred_data::heroes::Carried {
                    id: 80,
                    item: 1848,
                    at: (2, 1),
                    size: (1, 3),
                    words: Vec::new(),
                    socketed: Vec::new(),
                    name: 0,
                }],
                // A hero file keeps every art entry regardless of `TAUGHT` (bit 0) (`0x585260`).
                arts: vec![art(1080, 0), art(1081, 1)],
                art_slots: vec![(3, 1080), (0, 0), (0, 0), (0, 0), (0, 0)],
                ..HeroEntry::default()
            },
            equipment: Vec::new(),
            won: vec![true, false, false, false, false],
            statistics: opensacred_data::heroes::SavedStatistics {
                rises: 1,
                kills: 2,
                survival: 3,
                runes_given: 4,
                played: 2797,
            },
        };
        let character = character(
            &saved,
            opensacred_rules::fight::Base::default(),
            (Path::new("no assets"), None),
            None,
        )
        .unwrap();
        assert_eq!(
            (character.name.as_str(), character.class, character.level()),
            ("Ulf", Class::Dwarf, 29)
        );
        assert_eq!(
            (character.experience.points, character.experience.to_learn()),
            (1_800_000, 1)
        );
        assert_eq!(
            (&character.base.skills[..8], &character.base.levels[..8]),
            (&saved.hero.stats.skills[..], &saved.hero.stats.bases[..])
        );
        let arts: Vec<u16> = character.arts.entries.iter().map(|e| e.art).collect();
        assert_eq!(arts, [1080, 1081]);
        assert_eq!(
            (character.slots.arts[0], character.selected),
            (Some(1080), None)
        );
        let mut pack = Pack::default();
        pack.restore(character.pack.clone());
        assert_eq!(pack.gold, 977_384);
        let items: Vec<u32> = pack.items.iter().map(|(_, item)| item.item).collect();
        assert_eq!(items, [1848]);
        assert_eq!(character.pack.equipment(), [(0, 7725)]);
        // Its figure wears its hands' set too.
        assert_eq!(character.equipment(), [(0, 7725), (12, 3096)]);
        let in_hands = character.sets.halves[0][0].as_ref().map(|half| half.item);
        assert_eq!((character.sets.selected, in_hands), (0, Some(3096)));
        assert_eq!(character.wins.0, [1, 0, 0, 0, 0]);
        // Its statistics' section's counters.
        assert_eq!(
            character.tally,
            crate::statistics::Tally {
                kills: 2,
                rises: 1,
                played: 2797.0,
            }
        );
        assert_eq!((character.survival, character.runes_given), (3.0, 4));
    }
}
