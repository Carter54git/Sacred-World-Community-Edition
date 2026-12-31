use std::collections::VecDeque;

use opensacred_data::tables::{Item, Weapon, WeaponModifier};

use super::*;
use crate::spawning::Rng;

/// A script of rolls: each roll takes the next value, which must lie below its bound.
struct Script(VecDeque<u32>);

impl Dice for Script {
    fn below(&mut self, n: u32) -> u32 {
        let value = self.0.pop_front().expect("a roll that the script lacks");
        assert!(value < n, "{value} scripted for a roll below {n}");
        value
    }
}

fn script(rolls: &[u32]) -> Script {
    Script(rolls.iter().copied().collect())
}

fn dead(class: u8, level: u32, rank: Rank) -> Dead {
    Dead {
        id: 0,
        creature: 76,
        is_player: false,
        class,
        level,
        worth: 0,
        rank,
    }
}

fn hero(level: u32) -> Hero {
    Hero {
        creature: 1,
        level,
        ..Hero::default()
    }
}

fn death(dead: Dead, hero_level: u32) -> Death {
    Death {
        dead,
        hero: hero(hero_level),
        ..Death::default()
    }
}

/// A record of the class bits and the other flags `flags`, of the levels `levels` and the
/// template's words 38 to 40 `limits`.
fn record(flags: u32, levels: [u8; 2], limits: [i64; 3]) -> Record {
    Record {
        flags,
        levels,
        skill: [0, 0],
        kind: 0,
        set: false,
        limits: Some(limits),
    }
}

/// A catalogue of types, their categories and records, every type listed.
fn catalogue(types: &[(u32, u8, Record)]) -> Catalogue {
    let mut lists: HashMap<u8, Vec<u32>> = HashMap::new();
    for &(item, category, _) in types {
        lists.entry(category).or_default().push(item);
    }
    Catalogue {
        categories: types.iter().map(|&(item, c, _)| (item, c)).collect(),
        records: types.iter().map(|&(item, _, r)| (item, r)).collect(),
        lists,
        slots: types.iter().map(|&(item, ..)| (item, item)).collect(),
        readable: HashSet::new(),
        runes: Vec::new(),
        models: HashMap::new(),
        sets: Vec::new(),
        uniques: HashMap::new(),
        owned: HashMap::new(),
        takers: HashMap::new(),
        element_stones: HashSet::new(),
    }
}

/// A slot of `items.pak` of a category, flags 2 (an item).
fn slot(slot: u32, category: u8) -> Item {
    Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: String::new(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    }
}

/// A record of `Weapon.pak` of a parent, of no flags.
fn weapon(id: u32, parent: u32) -> Weapon {
    Weapon {
        id,
        parent,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84: vec![0; 63],
    }
}

#[test]
fn set_22s_potion_comes_in_one_case_of_ten() {
    // `rand() % 10 + 1` at 10 makes one; its second roll names it.
    assert_eq!(set_potion(&mut script(&[8])), None);
    assert_eq!(set_potion(&mut script(&[9, 0])), Some(5137));
    assert_eq!(set_potion(&mut script(&[9, 3])), Some(5146));
    assert_eq!(set_potion(&mut script(&[9, 4])), Some(5140));
}

#[test]
fn a_derived_type_is_listed_with_its_roots_entry_and_shows_its_model() {
    // The knife 1727 and the hand axe 1741 of the weapons, the gladiator's armour 4053 of the
    // category 21 on file, and the derived types 2029 of 1727, 2114 of 1741, 2100 of 2029, 6600
    // of 4053 and 2500 of a parent without a slot (#596).
    let items = [slot(1727, 5), slot(1741, 5), slot(4053, 21)];
    let weapons = [
        weapon(1727, 0),
        weapon(1741, 0),
        weapon(2029, 1727),
        weapon(2100, 2029),
        weapon(2114, 1741),
        weapon(2500, 9999),
        weapon(4053, 0),
        weapon(6600, 4053),
    ];
    let mut words = vec![1727, 1741, 4053, 0, 0, 3];
    words.resize(53, 0);
    let templates = Templates::new(
        &[WeaponModifier {
            id: 0,
            words,
            entries: Vec::new(),
        }],
        &weapons,
    );
    let catalogue = Catalogue::new(&items, &weapons, &[], &templates);
    assert_eq!(catalogue.list(5), [1727, 1741, 2029, 2100, 2114]);
    // 4053 takes the category 6 at the loader, and its derived type with it.
    assert_eq!(catalogue.list(6), [4053, 6600]);
    assert!(catalogue.list(21).is_empty());
    assert_eq!(catalogue.kind(2029), Some(Kind::Weapon));
    assert_eq!(catalogue.kind(6600), Some(Kind::Armour));
    // A derived type shows its root's model, a derived type's derived one too.
    assert_eq!(
        [1727, 2029, 2100, 2114, 6600, 2500].map(|item| catalogue.slot(item)),
        [
            Some(1727),
            Some(1727),
            Some(1727),
            Some(1741),
            Some(4053),
            None
        ]
    );
    // The drops' lookup takes the parent once: 2029 finds 1727's template, 2100 none, so the
    // pass never takes it.
    assert!(catalogue.records[&2029].limits.is_some());
    assert!(catalogue.records[&2100].limits.is_none());
}

/// The unique dagger 1712's record as its file holds it: the physical damage 23 to 35, the magic
/// 16 to 25, `A` 50, the levels 6 and 10 (docs/re/items.md, "The dagger 1712 raised").
fn sword_1712() -> Weapon {
    let mut sword = weapon(DAGGER, 0);
    let words = &mut sword.words_84;
    words[1] = 0x000F;
    [words[12], words[16], words[14], words[18], words[20]] = [23, 35, 16, 25, 50];
    words[8] = 6;
    words[10] = 10 << 8;
    sword
}

/// A record of the type `id` whose file holds the levels `levels`, and of the resistance
/// `resistance`.
fn held_at(id: u32, levels: [u16; 2], resistance: u16) -> Weapon {
    let mut held = weapon(id, 0);
    held.words_84[8] = levels[0];
    held.words_84[10] = levels[1] << 8;
    held.words_84[23] = resistance;
    held
}

/// The sword 1712, the potion 5171, the book 4097, the gold pile 5132 and the rune 5400 as the
/// loader makes them, the sword of its template's scale 50.
fn loaded() -> (Catalogue, Templates) {
    let items = [
        slot(DAGGER, 5),
        slot(5171, 9),
        slot(4097, 16),
        slot(GOLD[0], 15),
        slot(5400, 28),
    ];
    let weapons = [
        sword_1712(),
        held_at(5171, [3, 4], 100),
        held_at(4097, [5, 7], 100),
        held_at(GOLD[0], [2, 9], 100),
        held_at(5400, [3, 4], 100),
    ];
    let templates = Templates::new(&[dagger_template()], &weapons);
    (Catalogue::new(&items, &weapons, &[], &templates), templates)
}

#[test]
fn the_catalogue_takes_each_types_levels_as_the_load_works_them_out() {
    let (catalogue, _) = loaded();
    let levels = |item: u32| catalogue.records[&item].levels;
    // The sword's worth 49.5 at the scale 50, 99, is of the level 30, which asks 22.
    assert_eq!(levels(DAGGER), [22, 30]);
    // A potion, a book and a gold pile keep their file's, a rune takes 1 and 1 whatever its
    // values.
    assert_eq!(
        [5171, 4097, GOLD[0], 5400].map(levels),
        [[3, 4], [5, 7], [2, 9], [1, 1]]
    );
}

#[test]
fn a_unique_is_raised_from_the_level_the_load_works_out() {
    let (catalogue, templates) = loaded();
    let throw = |level| {
        thrown(
            (&catalogue, &templates),
            (&Sockets::default(), Difficulty::Bronze),
            (DAGGER, level, 0, 1),
            &mut script(&[]),
        )
        .unwrap()
    };
    // At the hero's level 14 the dagger stays at 30, its values times 50 over 49.5; at 40 it
    // rises to 45, times 68.75 over 49.5 (docs/re/items.md, "The dagger 1712 raised").
    for (hero, level, damage, attack) in [
        (14, 30, [[23.0, 35.0], [16.0, 25.0]], 51.0),
        (40, 45, [[32.0, 49.0], [22.0, 35.0]], 69.0),
    ] {
        let made = throw(hero);
        let values = made.values.unwrap();
        assert_eq!(made.level, level, "{hero}");
        assert_eq!([values.damage[0], values.damage[2]], damage, "{hero}");
        assert!((values.attack - attack).abs() < f32::EPSILON, "{hero}");
    }
}

const ANY: u32 = CLASS_BITS;

/// The records of the potions, the gold piles and the dagger, as the game's, and no type listed:
/// every weapon, armour and jewel the dagger.
fn unlisted() -> Catalogue {
    let bare = Record {
        limits: None,
        ..record(0, [1, 1], [0, 0, 0])
    };
    let mut types: Vec<(u32, u8, Record)> = POTIONS
        .iter()
        .flatten()
        .map(|&potion| (potion, 9, bare))
        .chain(GOLD.map(|pile| (pile, 15, bare)))
        .collect();
    types.push((DAGGER, 5, record(ANY, [1, 1], [1, 0, 0])));
    Catalogue {
        lists: HashMap::new(),
        ..catalogue(&types)
    }
}

#[test]
fn a_calls_chance_is_350_and_700_for_a_boss_or_a_champion() {
    let rules = Rules::default();
    assert_eq!(rules.chance(Rank::Common, 0), 350);
    assert_eq!(rules.chance(Rank::Boss, 0), 700);
    assert_eq!(rules.chance(Rank::Champion, 0), 700);
    // A champion's levelling alone has no mark, which the factor takes (#621).
    assert_eq!(rules.chance(Rank::Levelled, 0), 350);
    // A treasure of 101 adds v = 10 + 180·(1 − 1/2) = 100 per cent.
    assert_eq!(rules.chance(Rank::Common, 101), 700);
}

#[test]
fn a_champion_and_a_boss_make_more_calls_with_a_bonus() {
    let rules = Rules::default();
    let of = |rank, level, hero_level| Death {
        kill: Kill {
            by_player: false,
            ..Kill::default()
        },
        ..death(dead(3, level, rank), hero_level)
    };
    let mut dice = script(&[2, 0]);
    let calls = |death: &Death, dice: &mut Script| rules.calls(death, dice);
    assert_eq!(
        calls(&of(Rank::Common, 5, 5), &mut dice),
        Calls { count: 1, bonus: 0 }
    );
    // R(1, 3) of 3 calls more, and R(1, 4) of 1.
    assert_eq!(
        calls(&of(Rank::Champion, 5, 5), &mut dice),
        Calls {
            count: 4,
            bonus: 35
        }
    );
    assert_eq!(
        calls(&of(Rank::Boss, 5, 5), &mut dice),
        Calls {
            count: 2,
            bonus: 50
        }
    );
    // A champion's levelling alone takes the champions' bonus and calls (#621): R(1, 3) of 2.
    let mut levelled_dice = script(&[1]);
    assert_eq!(
        calls(&of(Rank::Levelled, 5, 5), &mut levelled_dice),
        Calls {
            count: 3,
            bonus: 35
        }
    );
    // Too weak, of level 1 to a hero of 30: no more calls, the bonus kept.
    assert_eq!(
        calls(&of(Rank::Champion, 1, 30), &mut dice),
        Calls {
            count: 1,
            bonus: 35
        }
    );
    // A player's kill: 121 minutes add 0.5·50, a luck of 125 adds √2,500.
    let played = Death {
        kill: Kill {
            by_player: true,
            minutes: 121.0,
            luck: 125.0,
            treasure: 0,
            potions: false,
            alchemy: None,
            killer: None,
        },
        ..of(Rank::Common, 5, 5)
    };
    assert_eq!(
        calls(&played, &mut dice),
        Calls {
            count: 1,
            bonus: 75
        }
    );
    assert!(dice.0.is_empty());
}

#[test]
fn the_bonus_compounds_by_the_creatures_worth_at_each_pass() {
    let rules = Rules::default();
    // √(40·10)/40 = 0.5 a pass.
    assert_eq!(rules.compound(35, false, 10), 17);
    assert_eq!(rules.compound(17, false, 10), 8);
    // A worth of 40 keeps it; a player's or a worthless creature's stays.
    assert_eq!(rules.compound(35, false, 40), 35);
    assert_eq!(rules.compound(35, true, 10), 35);
    assert_eq!(rules.compound(35, false, 0), 35);
}

#[test]
fn the_keys_share_out_by_their_weights_at_g_10() {
    let rules = Rules::default();
    // A creature whose (E + 9)/(H + 9) is at least 1.1 weighs 1: g = 10.
    let g = rules.throw_factor(10, 1);
    assert!((g - 10.0).abs() < f32::EPSILON);
    let sums = rules.sums(0, g);
    let ends: Vec<u32> = sums.iter().map(|&(_, sum)| sum).collect();
    assert_eq!(
        ends,
        [
            70, 160, 160, 190, 240, 300, 380, 480, 600, 730, 870, 1020, 1170, 1320, 1470, 1620,
            4620, 10060
        ]
    );
    // In 10,000: the key 0 in 0.7 %, 1 in 0.9 %, 2 never, 16 in 30 % and 17 in 53.8 %.
    let share = |key: usize| sums[key].1.min(10_000) - key.checked_sub(1).map_or(0, |k| sums[k].1);
    assert_eq!([0, 1, 2, 16, 17].map(share), [70, 90, 0, 3000, 5380]);
    // u = R(1, 10000): 1 and 69 the key 0, 70 the key 1, 4,619 the key 16, 4,620 and 10,000
    // the key 17.
    let keys = [0, 68, 69, 4618, 4619, 9999].map(|roll| rules.key(0, g, &mut script(&[roll])));
    assert_eq!(keys, [0, 0, 1, 16, 17, 17]);
    // A bonus of 100 doubles each weight but the key 16's.
    let doubled = rules.sums(100, g);
    assert_eq!((doubled[0], doubled[16]), ((0, 140), (16, 2 * 1620 + 3000)));
    // A weak creature weighs 0.04: g = 10·(0.85·0.04 + 0.15) = 1.84, the key 17 in 91.5 %.
    let weak = rules.throw_factor(1, 30);
    assert!((weak - 1.84).abs() < 1e-6, "{weak}");
    assert_eq!(rules.sums(0, weak)[16], (16, 853));
}

#[test]
fn the_potions_size_follows_the_difficulty() {
    let take = |difficulty, rolls: &[u32]| potion(difficulty, &mut script(rolls));
    // The healing potions in 601 cases of 1,000: small on bronze, small or medium on silver,
    // medium or large on gold, large above.
    assert_eq!(take(Difficulty::Bronze, &[600]), 5171);
    assert_eq!(
        [0, 1].map(|c| take(Difficulty::Silver, &[0, c])),
        [5171, 5145]
    );
    assert_eq!(
        [0, 1].map(|c| take(Difficulty::Gold, &[0, c])),
        [5145, 5140]
    );
    assert_eq!(take(Difficulty::Platinum, &[0]), 5140);
    assert_eq!(take(Difficulty::Niobium, &[0]), 5140);
    // Else a row of 0 to 4.
    assert_eq!(take(Difficulty::Bronze, &[601, 2]), 5168);
    assert_eq!(take(Difficulty::Niobium, &[999, 4]), 5141);
    // The alchemy's potion is of the healing row whatever the rolls of the row draw (#1802).
    let healing =
        |difficulty, rolls: &[u32]| potion_of(0, Some(HEALING_ROW), difficulty, &mut script(rolls));
    assert_eq!(healing(Difficulty::Bronze, &[601, 2]), 5171);
    assert_eq!(healing(Difficulty::Niobium, &[999, 4]), 5140);
}

#[test]
fn gold_is_17_to_23_at_level_1_and_165_to_231_at_level_10() {
    let rules = Rules::default();
    let amount = |level, roll| rules.gold(level, &mut script(&[roll]));
    assert_eq!((amount(1, 0), amount(1, 6)), (17, 23));
    assert_eq!((amount(10, 0), amount(10, 66)), (165, 231));
    // The piles: 5132, but in a case of 13 above level 4 5133, of those in a case of 7 above
    // level 9 5134, and of those in a case of 4 above level 19 5135.
    let of = |level, rolls: &[u32]| pile(level, &mut script(rolls));
    assert_eq!(of(4, &[0]), 5132);
    assert_eq!(of(5, &[0, 0]), 5133);
    assert_eq!(of(10, &[0, 0, 0]), 5134);
    assert_eq!(of(20, &[0, 0, 0]), 5135);
    assert_eq!((of(20, &[1]), of(20, &[0, 1])), (5132, 5133));
}

#[test]
fn an_items_levels_lo_and_hi_on_bronze_and_silver() {
    let rules = Rules::default();
    let levels = |level, difficulty| rules.item_levels(level, difficulty);
    // On bronze the creature's own level, hi a twentieth more, rounded; 1.05 is a single
    // float a little below it, so that lo 10 keeps hi 10.
    assert_eq!(levels(1, Difficulty::Bronze), (1, 1));
    assert_eq!(levels(10, Difficulty::Bronze), (10, 10));
    assert_eq!(levels(11, Difficulty::Bronze), (11, 12));
    assert_eq!(levels(20, Difficulty::Bronze), (20, 21));
    // On silver (L − 1)/1.09.
    assert_eq!(levels(10, Difficulty::Silver), (8, 8));
    assert_eq!(levels(50, Difficulty::Silver), (44, 46));
    // The weighing's level on bronze's scale, rounded.
    assert_eq!(rules.bronze(10, Difficulty::Bronze), 10);
    assert_eq!(rules.bronze(50, Difficulty::Silver), 45);
    assert_eq!(rules.bronze(1, Difficulty::Silver), 1);
}

#[test]
fn the_kinds_come_in_their_order() {
    let rules = Rules::default();
    let templates = Templates::default();
    let kinds = |class, rolls: &[u32]| {
        let death = death(dead(class, 5, Rank::Common), 5);
        let catalogue = Catalogue::default();
        let mut dropping = Dropping {
            death: &death,
            rules: &rules,
            catalogue: &catalogue,
            templates: &templates,
            last: &mut LastJewel::default(),
        };
        let mut dice = script(rolls);
        let first = dropping.kind(0, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        (first, dropping.last.jewel.is_some())
    };
    // A potion in 180 ‰.
    assert_eq!(kinds(3, &[179, 0]).0, (Kind::Potion, Some(5171)));
    // Past the potion a rune's roll, which a hero of level 5 with no arts and no runes holds to
    // 100 ‰: 999 makes none; then gold in 300 ‰ of the rest, a pile by the level.
    assert_eq!(kinds(3, &[180, 999, 299, 1]).0, (Kind::Gold, Some(5132)));
    // A weapon in 330 ‰ of the rest: of the levels tested in one case of three, for the hero's
    // class in one of two; none of an empty catalogue.
    assert_eq!(
        kinds(3, &[180, 999, 300, 600, 329, 1, 1]).0,
        (Kind::Weapon, None)
    );
    // Armour in 880 ‰ of the rest, of eleven categories, the bridles drawn once again.
    assert_eq!(
        kinds(3, &[180, 999, 300, 600, 330, 879, 0, 10, 0, 0]).0,
        (Kind::Armour, None)
    );
    // Else a jewel, which the creature then has made.
    assert_eq!(
        kinds(3, &[180, 999, 300, 600, 330, 880, 1, 0]),
        ((Kind::Jewel, None), true)
    );
    // The animals roll no rune and always drop gold past a potion, the ghosts in 600 ‰ more and
    // no weapon or armour.
    assert_eq!(kinds(ANIMALS, &[180, 999, 1]).0, (Kind::Gold, Some(5132)));
    assert_eq!(
        kinds(GHOSTS, &[180, 999, 300, 599, 1]).0,
        (Kind::Gold, Some(5132))
    );
    assert_eq!(
        kinds(GHOSTS, &[180, 999, 300, 600, 0, 0, 2, 1]),
        ((Kind::Jewel, None), true)
    );
}

#[test]
fn a_creature_makes_one_jewel_and_then_the_dagger() {
    let rules = Rules::default();
    let templates = Templates::default();
    let death = death(dead(3, 5, Rank::Common), 5);
    let catalogue = Catalogue::default();
    let mut dropping = Dropping {
        death: &death,
        rules: &rules,
        catalogue: &catalogue,
        templates: &templates,
        // This creature made the last jewel and the last rune.
        last: &mut LastJewel {
            jewel: Some(0),
            rune: Some(0),
        },
    };
    let mut dice = script(&[180, 300, 600, 330, 880]);
    assert_eq!(dropping.kind(0, &mut dice), (Kind::Jewel, None));
    assert!(dice.0.is_empty());
}

#[test]
fn the_type_of_a_drop_is_of_its_level_class_and_quality() {
    let types = [
        (1000, 5, record(ANY, [1, 1], [1, 0, 0])),
        // The Seraphim's, the Gladiator's.
        (1001, 5, record(0x1, [1, 1], [1, 0, 0])),
        (1002, 5, record(0x2, [1, 1], [1, 0, 0])),
        // Of a least level 5, of a least quality 3.
        (1003, 5, record(ANY, [1, 1], [1, 5, 0])),
        (1004, 5, record(ANY, [1, 1], [1, 0, 3])),
        // A set piece, a unique of the word 38 29, a record of the level 6, a record of the
        // flag 0x100000.
        (
            1005,
            5,
            Record {
                set: true,
                ..record(ANY, [1, 1], [1, 0, 0])
            },
        ),
        (1006, 5, record(ANY | UNIQUE, [1, 1], [29, 0, 0])),
        (1007, 5, record(ANY, [6, 6], [1, 0, 0])),
        (1008, 5, record(ANY | EXCLUDED_TOO, [1, 1], [1, 0, 0])),
    ];
    let catalogue = catalogue(&types);
    let seraphim = hero(1);
    let wanted = |level, class, loose, quality| Wanted {
        category: 5,
        level,
        class,
        loose,
        quality,
        kind: None,
    };
    let choose = |wanted, rolls: &[u32]| {
        let mut dice = script(rolls);
        let item = catalogue.choose(wanted, &seraphim, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        item
    };
    // For the Seraphim at level 1 (no jitter), in one case of two among those of its bit: 1000
    // and 1001.
    assert_eq!(choose(wanted(1, 1, false, 0), &[1, 0]), Some(1000));
    assert_eq!(choose(wanted(1, 1, false, 0), &[1, 1]), Some(1001));
    // For any class, any of 1000, 1001 and 1002, or the first of three draws the hero wears.
    assert_eq!(choose(wanted(1, 0, false, 0), &[1, 0, 2]), Some(1002));
    assert_eq!(choose(wanted(1, 0, false, 0), &[0, 1, 2, 2, 0]), Some(1000));
    assert_eq!(choose(wanted(1, 0, false, 0), &[0, 1, 2, 2, 2]), Some(1002));
    // Untested levels take 1007; a quality of 3 takes 1004; level 5 takes 1003.
    assert_eq!(choose(wanted(1, 0, true, 0), &[1, 0, 3]), Some(1007));
    assert_eq!(choose(wanted(1, 0, false, 3), &[1, 0, 3]), Some(1004));
    assert_eq!(choose(wanted(5, 0, false, 0), &[1, 0, 3]), Some(1003));
    // No type of the category: none.
    assert_eq!(
        choose(
            Wanted {
                category: 8,
                ..wanted(1, 0, false, 0)
            },
            &[]
        ),
        None
    );
}

#[test]
fn at_createnpcs_items_level_0_no_type_of_the_level_1_is_chosen() {
    // The jitter 1 wants a record's levels below 1, and every weapon's and shield's, as the load
    // works them out, are 1 or more: `CreateNPC`'s general maker finds none (#4892).
    let catalogue = catalogue(&[
        (1000, 5, record(ANY, [1, 1], [1, 0, 0])),
        (1100, 13, record(ANY, [1, 1], [1, 0, 0])),
    ]);
    let wanted = |category, level| Wanted {
        category,
        level,
        class: 0,
        loose: false,
        quality: 14,
        kind: None,
    };
    let level = crate::spawning::CREATE_NPC_ITEMS_LEVEL;
    for category in [5, 13] {
        let mut dice = script(&[]);
        assert_eq!(
            catalogue.choose(wanted(category, level), &hero(20), &mut dice),
            None
        );
    }
    // At the level 1 the weapon fits.
    let mut dice = script(&[1, 0]);
    assert_eq!(
        catalogue.choose(wanted(5, 1), &hero(20), &mut dice),
        Some(1000)
    );
}

#[test]
fn above_level_5_the_jitter_lets_a_type_of_higher_levels_drop() {
    let catalogue = catalogue(&[(2000, 6, record(ANY, [7, 7], [1, 0, 0]))]);
    let wanted = Wanted {
        category: 6,
        level: 6,
        class: 0,
        loose: false,
        quality: 0,
        kind: None,
    };
    let choose = |rolls: &[u32]| catalogue.choose(wanted, &hero(6), &mut script(rolls));
    // A jitter of 1·1: the record's level 7 is not below 7.
    assert_eq!(choose(&[0, 0]), None);
    // Of 2·2: below 10.
    assert_eq!(choose(&[1, 1, 1, 0]), Some(2000));
}

#[test]
fn the_three_draws_take_what_the_hero_may_use_whole() {
    // A sword (1), a bow (7) and an ogres' axe (1800), every class's by their bits; the draws
    // pass on what the use's test refuses (`0x54ABE0`, #3091): the bow for the Dwarf and the
    // Daemon, the ogres' axe for every hero.
    let weapon = |kind| Record {
        kind,
        ..record(ANY, [1, 1], [1, 0, 0])
    };
    let catalogue = catalogue(&[
        (1000, 5, weapon(1)),
        (1001, 5, weapon(7)),
        (1800, 5, weapon(1)),
    ]);
    let wanted = Wanted {
        category: 5,
        level: 1,
        class: 0,
        loose: false,
        quality: 0,
        kind: None,
    };
    let choose = |creature, rolls: &[u32]| {
        let hero = Hero {
            creature,
            level: 1,
            ..Hero::default()
        };
        let mut dice = script(rolls);
        let item = catalogue.choose(wanted, &hero, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        item
    };
    // The way of the three draws: the bow first, then the sword.
    assert_eq!(choose(8, &[1, 1, 1, 0]), Some(1000));
    assert_eq!(choose(9, &[1, 1, 1, 0]), Some(1000));
    // The Seraphim takes the bow at once.
    assert_eq!(choose(1, &[1, 1, 1]), Some(1001));
    // The ogres' axe no hero takes: three draws of it, the last kept.
    assert_eq!(choose(1, &[1, 1, 2, 2, 2]), Some(1800));
    assert_eq!(choose(1, &[1, 1, 2, 2, 0]), Some(1000));
    // An armour of the Seraphim's and the Gladiator's bits whose group of the classes' variants
    // lists the Gladiator alone: refused to the Seraphim, passed to the Gladiator.
    let armour = Record {
        kind: 0,
        ..record(0b11, [1, 1], [1, 0, 0])
    };
    let armours = self::catalogue(&[(3000, 6, armour), (3001, 6, armour)]).with_takers(
        HashMap::from([(3000, crate::equipment::Takers::of(&[[2, 3002]]))]),
    );
    let wears = |creature, rolls: &[u32]| {
        let hero = Hero {
            creature,
            level: 1,
            ..Hero::default()
        };
        let wanted = Wanted {
            category: 6,
            ..wanted
        };
        let mut dice = script(rolls);
        let item = armours.choose(wanted, &hero, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        item
    };
    assert_eq!(wears(1, &[1, 1, 0, 1]), Some(3001));
    assert_eq!(wears(2, &[1, 1, 0]), Some(3000));
}

#[test]
fn a_kind_asked_takes_the_weapons_of_that_kind_alone() {
    let weapon = |kind| Record {
        kind,
        ..record(ANY, [1, 1], [1, 0, 0])
    };
    // A sword (1), a bow (7) and a crossbow (12); a creature's crossbow becomes a bow (#1217).
    let catalogue = catalogue(&[
        (1000, 5, weapon(1)),
        (1001, 5, weapon(7)),
        (1002, 5, weapon(12)),
    ]);
    let wanted = |kind| Wanted {
        category: 5,
        level: 1,
        class: 0,
        loose: false,
        quality: 14,
        kind,
    };
    let choose = |kind, rolls: &[u32]| {
        let mut dice = script(rolls);
        let item = catalogue.choose(wanted(kind), &hero(1), &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        item
    };
    assert_eq!(choose(Some(7), &[1, 0]), Some(1001));
    assert_eq!(choose(Some(1), &[1, 0]), Some(1000));
    assert_eq!(choose(Some(4), &[]), None);
    // None asks for any kind, as a drop does.
    assert_eq!(choose(None, &[1, 0, 2]), Some(1002));
}

#[test]
fn a_type_that_drops_nothing_is_drawn_again_and_a_missing_record_five_times() {
    let rules = Rules::default();
    let templates = Templates::default();
    let death = death(dead(3, 1, Rank::Common), 1);
    let pass = |catalogue: &Catalogue, rolls: Vec<u32>| {
        let mut dropping = Dropping {
            death: &death,
            rules: &rules,
            catalogue,
            templates: &templates,
            last: &mut LastJewel::default(),
        };
        let (mut bonus, mut misses) = (0, 0);
        let mut dice = Script(rolls.into());
        let drop = dropping.pass(350, &mut bonus, &mut misses, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        (drop, misses)
    };
    // A try: the chance, the key 17, a healing potion.
    let potion_try = [100, 9999, 0, 0];
    // A healing potion of the word 38 −1 is drawn again, and the next try fails its chance.
    let never = catalogue(&[(5171, 9, record(0, [1, 1], [-1, 0, 0]))]);
    let mut rolls = potion_try.to_vec();
    rolls.push(350);
    assert_eq!(pass(&never, rolls), (None, 0));
    // Without its record, five times, and then made as it is at the sixth try.
    let rolls = potion_try.repeat(6);
    let (drop, misses) = pass(&Catalogue::default(), rolls);
    assert_eq!(misses, 5);
    assert_eq!(
        drop,
        Some(Dropped {
            kind: Kind::Potion,
            item: 5171,
            level: 0,
            key: 17,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        })
    );
}

/// The template 29 of `wpmod.bin` for the dagger 1712 alone, of physical damage always and of no
/// element, `A` or `D`.
fn dagger_template() -> WeaponModifier {
    let mut words = vec![1712, 0, 0, 0, 0, 1, 50, 10, 100, 64, 77];
    words.resize(53, 0);
    WeaponModifier {
        id: 29,
        words,
        entries: Vec::new(),
    }
}

#[test]
fn a_death_drops_the_dagger_where_no_weapon_is_found_and_gold_by_its_level() {
    let rules = Rules::default();
    let templates = Templates::new(&[dagger_template()], &[]);
    // The dagger's record and the first pile's, which has no template, and no weapon listed.
    let pile = Record {
        limits: None,
        ..record(0, [1, 1], [0, 0, 0])
    };
    let catalogue = Catalogue {
        lists: HashMap::new(),
        ..catalogue(&[
            (DAGGER, 5, record(ANY, [1, 1], [1, 0, 0])),
            (GOLD[0], 15, pile),
            (5171, 9, pile),
        ])
    };
    let death = death(dead(3, 1, Rank::Common), 1);
    let take = |rolls: &[u32]| {
        let mut dice = script(rolls);
        let made = drops(
            &death,
            (&rules, &catalogue, &templates),
            &[],
            &mut LastJewel::default(),
            &mut dice,
        );
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        made
    };
    // The chance, the key 17, no potion, no rune, no gold, the ghosts' roll, a weapon of the
    // levels not tested and of any class, none found; the dagger at R(0, 1) twice, its damage's
    // six rolls, its sockets' (one passed, the second's failed, its kind's on bronze) and its
    // name's roll.
    let dagger = take(&[
        100, 9999, 180, 999, 300, 600, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 999, 100, 1,
    ]);
    assert_eq!(dagger.len(), 1);
    let drop = &dagger[0];
    assert_eq!(
        (drop.kind, drop.item, drop.level, drop.key, drop.quality),
        (Kind::Weapon, DAGGER, 1, 17, 0)
    );
    assert_eq!(drop.values.map(|v| v.damage[0]), Some([12.0, 15.0]));
    assert_eq!(
        drop.values.map(|v| v.sockets),
        Some([1, 0, 0, 0, 0, 0, 0, 0])
    );
    // Gold: the key 0 taken to 16, a pile of level 1 and its amount.
    let gold = take(&[100, 0, 180, 999, 299, 5, 3]);
    assert_eq!(
        gold,
        [Dropped {
            kind: Kind::Gold,
            item: 5132,
            level: 0,
            key: 16,
            quality: 0,
            amount: 20,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        }]
    );
    // A failed chance drops nothing.
    assert!(take(&[350]).is_empty());
    // The killer's alchemy after the calls (#1802): a chance of 100 makes the healing potion of
    // bronze, the small one, whatever the call made; at no chance its roll is drawn all the same.
    let alchemist = |params| Death {
        kill: Kill {
            alchemy: Some((10.0, params)),
            ..death.kill
        },
        ..death.clone()
    };
    let mut rng = Rng::of(51, 39, 3);
    let made = drops(
        &alchemist([0.0, 1.0, 100.0]),
        (&rules, &catalogue, &templates),
        &[],
        &mut LastJewel::default(),
        &mut rng,
    );
    assert!(made.iter().any(|drop| drop.item == 5171), "{made:?}");
    let mut dice = script(&[350, 99]);
    let made = drops(
        &alchemist([100.0, 100.0, 0.0]),
        (&rules, &catalogue, &templates),
        &[],
        &mut LastJewel::default(),
        &mut dice,
    );
    assert!(made.is_empty() && dice.0.is_empty());
    // A creature of the heroes' class drops nothing.
    let a_hero = Death {
        dead: dead(HEROES, 1, Rank::Common),
        ..death.clone()
    };
    assert!(
        drops(
            &a_hero,
            (&rules, &catalogue, &templates),
            &[],
            &mut LastJewel::default(),
            &mut script(&[])
        )
        .is_empty()
    );
}

#[test]
fn an_item_is_made_by_its_key_between_lo_and_hi() {
    let rules = Rules::default();
    let templates = Templates::default();
    let catalogue = catalogue(&[(DAGGER, 5, record(ANY, [1, 1], [1, 0, 0]))]);
    let death = death(dead(3, 20, Rank::Common), 20);
    let dropping = Dropping {
        death: &death,
        rules: &rules,
        catalogue: &catalogue,
        templates: &templates,
        last: &mut LastJewel::default(),
    };
    let made = |key, rolls: &[u32]| {
        let mut dice = script(rolls);
        let drop = dropping.make(Kind::Weapon, DAGGER, key, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        (drop.key, drop.quality, drop.level)
    };
    // lo 20, hi 21. The keys 2 to 15 with 16 − key at R(lo, hi), rolled twice.
    assert_eq!(made(2, &[0, 1]), (2, 14, 21));
    assert_eq!(made(15, &[1, 0]), (15, 1, 20));
    // 0 of a type without a template of its own keeps its record; 1 without a set to take, after
    // its roll of the class's sets, as 2.
    assert_eq!(made(0, &[]), (0, 0, 0));
    assert_eq!(made(1, &[0, 0, 1]), (2, 14, 21));
    // 16 at lo, 17 at R(10, 20).
    assert_eq!(made(16, &[]), (16, 0, 20));
    assert_eq!(made(17, &[0, 3]), (17, 0, 13));
}

#[test]
fn a_unique_and_a_set_piece_drop_raised_to_the_drops_level() {
    // The dagger and a unique of its family (the word 38 1), and a set of two pieces of the
    // Seraphim's class, all of templates of the scale 50.
    let template = |items: &[u32]| {
        let mut words = vec![0_u32; 53];
        words[..items.len()].copy_from_slice(items);
        words[5] = u32::try_from(items.len()).unwrap();
        words[6] = 50;
        words[38] = 1;
        WeaponModifier {
            id: 0,
            words,
            entries: Vec::new(),
        }
    };
    let templates = Templates::new(&[template(&[DAGGER, 7000, 7100, 7101])], &[]);
    let unique = Record {
        flags: UNIQUE | ANY,
        ..record(ANY, [1, 10], [1, 0, 0])
    };
    let piece = Record {
        set: true,
        ..record(1, [1, 5], [1, 0, 0])
    };
    let mut catalogue = catalogue(&[
        (DAGGER, 5, record(ANY, [1, 1], [1, 0, 0])),
        (7000, 5, unique),
        (7100, 5, piece),
        (7101, 5, piece),
    ]);
    let mut owned = crate::fight::ItemValues::default();
    owned.damage[0] = [10.0, 20.0];
    catalogue.uniques.insert(1, vec![7000]);
    catalogue.owned = [(7000, owned), (7100, owned), (7101, owned)].into();
    catalogue.sets = vec![vec![7100, 7101]];
    let (rules, death) = (Rules::default(), death(dead(3, 40, Rank::Common), 20));
    let dropping = Dropping {
        death: &death,
        rules: &rules,
        catalogue: &catalogue,
        templates: &templates,
        last: &mut LastJewel::default(),
    };
    let made = |key, rolls: &[u32]| {
        let mut dice = script(rolls);
        let drop = dropping.make(Kind::Weapon, DAGGER, key, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        drop
    };
    // lo 40: a roll below 30 takes the unique, of level 10 raised by two steps of 15 to 40,
    // its damage rescaled to the template's budget there, 62.5 over its own 15.
    let drop = made(0, &[29]);
    assert_eq!(
        (drop.item, drop.values.map(|v| v.damage[0])),
        (7000, Some([42.0, 83.0]))
    );
    // A roll of 30 leaves it to the maker with the key 14.
    let mut rolls = vec![0; 40];
    rolls[0] = 30;
    let fallback = dropping.make(Kind::Weapon, DAGGER, 0, &mut script(&rolls));
    assert_eq!((fallback.item, fallback.quality), (DAGGER, 14));
    // The class's sets by a roll below 60, its one set without a roll, its second piece by a
    // roll of 1 of 2, its own level 5 under the hero's 20: taken and raised.
    let drop = made(1, &[59, 1]);
    assert_eq!((drop.item, drop.key), (7101, 1));
    assert!(drop.values.is_some_and(|v| v.damage[0][1] > 20.0));
    assert_eq!(raise_level(10, 38), 40);
    assert_eq!(raise_level(40, 70), 80);
    assert_eq!(raise_level(40, 30), 40);
}

#[test]
fn a_boss_of_a_type_adds_its_calls_its_treasure_and_its_own_drops() {
    let case = |creature: u16, more, treasure, special| BossDrop {
        creature,
        bonus: None,
        more,
        treasure,
        special,
    };
    let rules = Rules::default().with_bosses(
        &[
            case(52, Some([2, 3]), Some([500, 12, 14, 2]), None),
            case(145, None, None, Some(BossSpecial::Undo)),
            case(182, None, None, Some(BossSpecial::Anducar)),
        ],
        None,
    );
    let boss = |creature| Death {
        dead: Dead {
            creature,
            ..dead(3, 30, Rank::Boss)
        },
        hero: hero(30),
        ..Death::default()
    };
    // The boss's R(1, 4), then its type's R(2, 3): 1 + 4 + 3 calls.
    assert_eq!(rules.calls(&boss(52), &mut script(&[3, 1])).count, 8);
    // The god's child takes the boss's calls back; Anducar makes none.
    assert_eq!(rules.calls(&boss(145), &mut script(&[3])).count, 1);
    assert_eq!(rules.calls(&boss(182), &mut script(&[3])).count, 0);
    // A treasure's eight gold piles, each a forced call, and its two rounds missed.
    let catalogue = catalogue(&[(TREASURE_GOLD, 15, record(0, [1, 1], [0, 0, 0]))]);
    let templates = Templates::default();
    let death = boss(52);
    let mut dropping = Dropping {
        death: &death,
        rules: &rules,
        catalogue: &catalogue,
        templates: &templates,
        last: &mut LastJewel::default(),
    };
    let mut rng = Rng::of(1, 2, 3);
    let made = dropping.treasure([0, 12, 14, 2], &mut rng);
    assert!(
        made.len() >= 8
            && made
                .iter()
                .all(|t| t.dropped.item == TREASURE_GOLD && !t.treasure)
    );
    // A round's item made by the maker's own key, its pass's key `16 − key`, of no script's
    // name; none of a type that the table does not hold.
    let unlisted = unlisted();
    let dropping = Dropping {
        catalogue: &unlisted,
        ..dropping
    };
    let item = dropping.keyed(DAGGER, (7, 3), &mut rng).unwrap();
    assert_eq!(
        (item.item, item.level, item.key, item.quality, item.script),
        (DAGGER, 7, 13, 3, None)
    );
    assert!(dropping.keyed(9_999, (7, 3), &mut rng).is_none());
}

#[test]
fn a_hero_rising_pays_a_share_of_its_gold_by_the_difficulty() {
    // Seen on bronze (#976): 18 kept 18, 500 became 475 and then 452.
    assert_eq!(Difficulty::Bronze.death_toll(18), 0);
    assert_eq!(Difficulty::Bronze.death_toll(500), 25);
    assert_eq!(Difficulty::Bronze.death_toll(475), 23);
    assert_eq!(Difficulty::Silver.death_toll(475), 47);
    assert_eq!(Difficulty::Gold.death_toll(475), 67);
    assert_eq!(Difficulty::Platinum.death_toll(475), 95);
    assert_eq!(Difficulty::Niobium.death_toll(475), 237);
}

#[test]
fn the_scripts_drops_of_a_type_each_make_their_item_in_their_share_of_the_deaths() {
    let rules = Rules::default();
    let (mut catalogue, templates) = (unlisted(), Templates::default());
    catalogue.categories.insert(6005, 14);
    catalogue.categories.insert(4931, 14);
    let death = death(dead(3, 5, Rank::Common), 5);
    let mut rng = Rng::of(51, 39, 0);
    // Quests 15015 and 10259 on one type (#930): each item at its own chance, both in some
    // deaths, the random drops only where neither comes.
    let scripted = [(6005, 75), (4931, 65)];
    let deaths = 20_000_u32;
    let (mut first, mut second, mut both, mut random) = (0_u32, 0_u32, 0_u32, 0_u32);
    for _ in 0..deaths {
        let made = drops(
            &death,
            (&rules, &catalogue, &templates),
            &scripted,
            &mut LastJewel::default(),
            &mut rng,
        );
        let has = |item| made.iter().any(|d| d.item == item && d.kind == Kind::Other);
        first += u32::from(has(6005));
        second += u32::from(has(4931));
        both += u32::from(has(6005) && has(4931));
        random += u32::from(!has(6005) && !has(4931) && !made.is_empty());
        assert!(
            made.iter()
                .filter(|d| d.kind == Kind::Other)
                .all(|d| d.amount == 1)
        );
    }
    let per_cent = |n: u32| f64::from(n) * 100.0 / f64::from(deaths);
    assert!((per_cent(first) - 75.0).abs() < 1.0, "{}", per_cent(first));
    assert!(
        (per_cent(second) - 65.0).abs() < 1.0,
        "{}",
        per_cent(second)
    );
    assert!((per_cent(both) - 48.75).abs() < 1.0, "{}", per_cent(both));
    // Neither in 8.75 % of the deaths, which drop at random in 35 % of theirs.
    assert!(
        (per_cent(random) - 3.06).abs() < 0.5,
        "{}",
        per_cent(random)
    );
}

#[test]
fn an_ordinary_creature_drops_in_35_per_cent_of_its_deaths_by_the_kinds_shares() {
    let rules = Rules::default();
    let (mut catalogue, templates) = (unlisted(), Templates::default());
    catalogue.categories.insert(6005, 14);
    catalogue.categories.insert(4931, 14);
    // A hero of many arts' levels, whose runes' chance is the least, 0.5 ‰: the kinds as they
    // share out without the runes.
    let death = Death {
        hero: Hero {
            arts: 1000,
            ..hero(5)
        },
        ..death(dead(3, 5, Rank::Common), 5)
    };
    let mut rng = Rng::of(51, 39, 0);
    let deaths = 100_000_u32;
    let mut with_item = 0_u32;
    let mut kinds: HashMap<Kind, u32> = HashMap::new();
    for _ in 0..deaths {
        let made = drops(
            &death,
            (&rules, &catalogue, &templates),
            &[],
            &mut LastJewel::default(),
            &mut rng,
        );
        assert!(made.len() <= 1);
        if let Some(drop) = made.first() {
            with_item += 1;
            *kinds.entry(drop.kind).or_default() += 1;
        }
    }
    let per_cent = |n: u32, of: u32| f64::from(n) * 100.0 / f64::from(of);
    let items = per_cent(with_item, deaths);
    assert!((items - 35.0).abs() < 0.5, "{items}");
    // 18 % potions, 82 % · 30 % gold, of the rest 33 % weapons, of theirs 88 % armour, and jewels.
    for (kind, share) in [
        (Kind::Potion, 18.0),
        (Kind::Gold, 24.6),
        (Kind::Weapon, 18.94),
        (Kind::Armour, 33.84),
        (Kind::Jewel, 4.62),
    ] {
        let got = per_cent(kinds.get(&kind).copied().unwrap_or(0), with_item);
        assert!((got - share).abs() < 0.8, "{kind:?} {got}");
    }
}

#[test]
fn a_creature_makes_one_jewel_over_its_deaths_until_another_makes_one() {
    // A ring and an amulet that any hero wears, beside the potions, the gold and the dagger.
    const RING: u32 = 3001;
    const AMULET: u32 = 3101;
    let rules = Rules::default();
    let templates = Templates::default();
    let mut catalogue = unlisted();
    for (item, category) in [(RING, 8), (AMULET, 20)] {
        catalogue.categories.insert(item, category);
        catalogue
            .records
            .insert(item, record(ANY, [1, 1], [0, 0, 0]));
        catalogue.lists.insert(category, vec![item]);
    }
    let of = |id| {
        death(
            Dead {
                id,
                ..dead(3, 5, Rank::Common)
            },
            5,
        )
    };
    let (goblin, other) = (of(7), of(8));
    let jewels = |made: &[Dropped]| {
        made.iter()
            .filter(|d| matches!(d.item, RING | AMULET))
            .count()
    };
    let mut rng = Rng::of(51, 39, 2);
    // The same creature dying 5,000 times, as the original's driver's `drop --id`: one jewel,
    // the dagger wherever a later pass comes to the jewel (#610).
    let mut last = LastJewel::default();
    let made: Vec<Dropped> = (0..5000)
        .flat_map(|_| {
            drops(
                &goblin,
                (&rules, &catalogue, &templates),
                &[],
                &mut last,
                &mut rng,
            )
        })
        .collect();
    assert_eq!(jewels(&made), 1);
    assert!(
        made.iter()
            .any(|d| d.kind == Kind::Jewel && d.item == DAGGER)
    );
    // Another creature's jewel lets the first make one again.
    while jewels(&drops(
        &other,
        (&rules, &catalogue, &templates),
        &[],
        &mut last,
        &mut rng,
    )) == 0
    {}
    let again = (0..5000)
        .map(|_| {
            jewels(&drops(
                &goblin,
                (&rules, &catalogue, &templates),
                &[],
                &mut last,
                &mut rng,
            ))
        })
        .sum::<usize>();
    assert_eq!(again, 1);
    // Creatures dying once each make theirs: about 1.6 in 100 deaths.
    let many: usize = (0..5000)
        .map(|_| {
            let made = drops(
                &goblin,
                (&rules, &catalogue, &templates),
                &[],
                &mut LastJewel::default(),
                &mut rng,
            );
            jewels(&made)
        })
        .sum();
    assert!((50..=110).contains(&many), "{many}");
}

#[test]
fn a_bosss_calls_each_drop_in_70_per_cent() {
    let rules = Rules::default();
    let (mut catalogue, templates) = (unlisted(), Templates::default());
    catalogue.categories.insert(6005, 14);
    catalogue.categories.insert(4931, 14);
    let death = death(dead(3, 5, Rank::Boss), 5);
    let mut rng = Rng::of(51, 39, 1);
    let deaths = 20_000_u32;
    let made: usize = (0..deaths)
        .map(|_| {
            drops(
                &death,
                (&rules, &catalogue, &templates),
                &[],
                &mut LastJewel::default(),
                &mut rng,
            )
            .len()
        })
        .sum();
    // 1 + R(1, 4) calls, 3.5 on average, each with an item in 70 %.
    let mean = f64::from(u32::try_from(made).unwrap()) / f64::from(deaths);
    assert!((mean - 2.45).abs() < 0.05, "{mean}");
}

/// A drop thrown from the origin at 750 along x, 0 along y and no spin, flown at 60 frames a
/// second until it rests or 5 s pass: where it rests, after how long.
fn flown(ground: impl Fn(f32, f32) -> f32) -> (Flight, f32) {
    let mut flight = Flight::thrown(0.0, 0.0, &mut script(&[150, 75, 6, 6, 6]));
    assert_eq!(flight.velocity, [750.0, 0.0, 190.0]);
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    while !flight.resting && t < 5.0 {
        flight.step(dt, &ground, |_, _| true);
        t += dt;
    }
    (flight, t)
}

#[test]
fn a_drop_rises_and_falls_in_place_after_about_1_3_s() {
    // From the height 0 at 190 a second, it peaks at about 63.7 at 60 frames a second at 0.65 s
    // and is back at 1.31 s, as the original's hooked flights (#4087).
    let (flight, t) = flown(|_, _| 0.0);
    assert!(flight.resting);
    assert!((1.29..1.35).contains(&t), "{t}");
    let mut peak = Flight::thrown(0.0, 0.0, &mut script(&[150, 75, 6, 6, 6]));
    assert_eq!(peak.at[2], 0.0);
    let mut highest = 0.0_f32;
    for _ in 0..60 {
        peak.step(1.0 / 60.0, |_, _| 0.0, |_, _| true);
        highest = highest.max(peak.at[2]);
    }
    assert!((63.5..63.8).contains(&highest), "{highest}");
    // Its velocity along the ground turning back at every frame (#478), it lands within a unit
    // of where it was thrown, as the original's do.
    let [x, y, z] = flight.at;
    assert!((0.0..1.3).contains(&x), "{x}");
    assert_eq!((y, z), (0.0, 0.0));
    assert_eq!(flight.angles, [0.0; 3]);
    // A frame takes it a tenth of the velocity on, and the next back.
    let mut first = Flight::thrown(0.0, 0.0, &mut script(&[150, 75, 6, 6, 6]));
    first.step(0.1, |_, _| 0.0, |_, _| true);
    assert!((first.at[0] - 7.5).abs() < 1e-4 && first.velocity[0] < 0.0);
    // The spin turns it as it flies.
    let mut spun = Flight::thrown(0.0, 0.0, &mut script(&[75, 75, 12, 0, 6]));
    spun.step(0.5, |_, _| 0.0, |_, _| true);
    assert_eq!(spun.angles, [3.0, -3.0, 0.0]);
}

#[test]
fn an_item_without_room_jumps_40_to_70_over_its_ground_and_lands_where_it_lay() {
    // Raised by `⌊rand()/32767·30⌋` over its ground of 12, 40 at the least roll, 70 at the most
    // alone, 54 halfway; straight up at 100, spinning by `R(−6, 6)`.
    let raised = |roll| Flight::jumped([3.0, 4.0, 12.0], &mut script(&[roll, 12, 0, 6])).at[2];
    assert_eq!(raised(0), 52.0);
    assert_eq!(raised(32_767), 82.0);
    assert_eq!(raised(32_766), 81.0);
    assert_eq!(raised(16_384), 67.0);
    let mut jump = Flight::jumped([3.0, 4.0, 12.0], &mut script(&[0, 12, 0, 6]));
    assert_eq!(jump.velocity, [0.0, 0.0, 100.0]);
    assert_eq!(jump.spin, [6.0, -6.0, 0.0]);
    // Flown at 60 frames a second, it lands where it lay, on its ground, after about a second.
    let dt = 1.0 / 60.0;
    let mut t = 0.0;
    while !jump.resting && t < 5.0 {
        jump.step(dt, |_, _| 12.0, |_, _| true);
        t += dt;
    }
    assert!(jump.resting);
    assert!((0.9..1.1).contains(&t), "{t}");
    assert_eq!(jump.at, [3.0, 4.0, 12.0]);
}

#[test]
fn a_rewards_item_lies_at_its_point_from_its_first_step() {
    // Made at rest with no flight (#2872): on the ground there at once, unturned, whatever the
    // frame's time.
    for dt in [1.0 / 60.0, 0.0] {
        let mut laid = Flight::laid([4.0, 5.0]);
        assert!(!laid.resting);
        laid.step(dt, |x, y| x + y, |_, _| true);
        assert!(laid.resting);
        assert_eq!(laid.at, [4.0, 5.0, 9.0]);
        assert_eq!(laid.angles, [0.0; 3]);
    }
}

#[test]
fn a_part_thrown_off_flies_faster_and_spins_more() {
    // The draws of `R(−100, 100)` twice and `R(−15, 15)` three times.
    let flung = Flight::flung(4.0, 5.0, &mut script(&[200, 0, 30, 15, 0]));
    assert_eq!(flung.at, [4.0, 5.0, THROWN_AT]);
    assert_eq!(flung.velocity, [1000.0, -1000.0, 150.0]);
    assert_eq!(flung.spin, [15.0, 0.0, -15.0]);
    // Its velocity does not turn back, so it lands some 2 cells off, where a drop lands within a
    // unit of where it left (seen, #1932).
    let mut flung = flung;
    let mut t = 0.0;
    while !flung.resting && t < 5.0 {
        flung.step(1.0 / 60.0, |_, _| 0.0, |_, _| true);
        t += 1.0 / 60.0;
    }
    let off = (flung.at[0] - 4.0).hypot(flung.at[1] - 5.0);
    assert!((150.0..200.0).contains(&off), "{off}");
}

#[test]
fn a_followers_given_item_is_thrown_from_its_feet_slower_than_a_drop() {
    // docs/re/ai.md, "A hireling's own items" (`0x5563D0`).
    let thrown = Flight::put_back(4.0, 5.0, &mut script(&[50, 0, 30, 15, 0]));
    assert_eq!(thrown.at, [4.0, 5.0, 0.0]);
    assert_eq!(thrown.velocity, [25.0, -25.0, PUT_BACK_RISES]);
    assert_eq!(thrown.spin, [15.0, 0.0, -15.0]);
    assert!(thrown.turns && !thrown.resting && thrown.arc.is_none());
    // It rises and falls in place, as a drop does, and sooner.
    let mut thrown = thrown;
    let mut t = 0.0;
    while !thrown.resting && t < 5.0 {
        thrown.step(1.0 / 60.0, |_, _| 0.0, |_, _| true);
        t += 1.0 / 60.0;
    }
    let off = (thrown.at[0] - 4.0).hypot(thrown.at[1] - 5.0);
    assert!(off < 2.0, "{off}");
    let (_, dropped) = flown(|_, _| 0.0);
    assert!(t < dropped, "{t} {dropped}");
}

#[test]
fn a_drop_lies_on_ground_higher_than_its_first_step_at_once() {
    // Its first step at 60 frames a second takes it to about 3.2: on ground of 2 it flies and
    // lands on it, on ground of 10 it lies there at once, as the original's (#4087).
    let (flight, t) = flown(|_, _| 2.0);
    assert!(flight.resting && (1.25..1.35).contains(&t), "{t}");
    assert!((flight.at[2] - 2.0).abs() < f32::EPSILON);
    let (flight, t) = flown(|_, _| 10.0);
    assert!(flight.resting && t < 0.02, "{t}");
    assert!((flight.at[2] - 10.0).abs() < f32::EPSILON);
}

#[test]
fn the_gold_and_the_runes_stay_upright_and_the_small_spiders_drop_nothing() {
    assert!(upright(5132) && upright(5135) && upright(5375) && upright(5631));
    assert!(!upright(5136) && !upright(DAGGER) && !upright(5171));
    assert!(never_drops(71, 2, false) && never_drops(75, 2, false) && !never_drops(76, 2, false));
}

#[test]
fn a_test_throws_a_sets_piece_as_its_record_holds_it() {
    let templates = Templates::new(&[dagger_template()], &[]);
    let piece = Record {
        set: true,
        ..record(ANY, [1, 1], [1, 0, 0])
    };
    let catalogue = catalogue(&[(4050, 24, piece)]);
    let mut dice = script(&[]);
    let made = thrown(
        (&catalogue, &templates),
        (&Sockets::default(), Difficulty::Bronze),
        (4050, 7, 10, 250),
        &mut dice,
    )
    .unwrap();
    // No maker's values, level, quality, name's roll nor sockets' rolls.
    assert_eq!(
        (made.kind, made.level, made.quality, made.values, made.named),
        (Kind::Armour, 0, 0, None, None)
    );
    assert!(catalogue.set_piece(4050) && !catalogue.set_piece(DAGGER));
}

#[test]
fn a_test_throws_a_unique_as_its_record_holds_it() {
    // A unique of the level 30 thrown at the hero's level 14, as the original's forced drop gives
    // the sword 1712 (seen, #1709).
    const UNIQUE_SWORD: u32 = 1749;
    let templates = Templates::new(&[dagger_template()], &[]);
    let unique = |flags: u32| record(ANY | flags, [30, 22], [1, 0, 0]);
    let listed = catalogue(&[
        (UNIQUE_SWORD, 5, unique(0x000F_0000)),
        (DAGGER, 5, record(ANY, [1, 1], [1, 0, 0])),
    ]);
    let mut dice = script(&[]);
    let made = thrown(
        (&listed, &templates),
        (&Sockets::default(), Difficulty::Bronze),
        (UNIQUE_SWORD, 14, 16, 250),
        &mut dice,
    )
    .unwrap();
    assert_eq!(
        (made.kind, made.level, made.quality, made.values, made.named),
        (Kind::Weapon, 0, 0, None, None)
    );
    // A record of some of the quality bits is no unique.
    let some = catalogue(&[(UNIQUE_SWORD, 5, unique(0x0007_0000))]);
    assert!(listed.unique(UNIQUE_SWORD) && !listed.unique(DAGGER));
    assert!(!some.unique(UNIQUE_SWORD));
}

#[test]
fn a_test_throws_an_item_of_its_kind_made_at_its_level() {
    let templates = Templates::new(&[dagger_template()], &[]);
    let bare = Record {
        limits: None,
        ..record(0, [1, 1], [0, 0, 0])
    };
    let catalogue = catalogue(&[
        (DAGGER, 5, record(ANY, [1, 1], [1, 0, 0])),
        (GOLD[2], 15, bare),
        (5171, 9, bare),
        (5400, 28, bare),
        (4097, 16, bare),
        (3015, 33, bare),
    ]);
    let throw = |item, key, rolls: &[u32]| {
        let mut dice = script(rolls);
        let made = thrown(
            (&catalogue, &templates),
            (&Sockets::default(), Difficulty::Bronze),
            (item, 7, key, 250),
            &mut dice,
        );
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        made
    };
    // The dagger at level 7, of the maker's key 6 for the pass's key 10, its damage's rolls, its
    // sockets' failed, the quality pass's (the value 6 shared out as five more steps of one slot
    // and its kind 8 by a roll below 120, which no list of the family gives) and its name's roll.
    let dagger = throw(DAGGER, 10, &[0, 0, 0, 0, 0, 0, 999, 0, 0, 0, 0, 0, 0, 1]).unwrap();
    assert_eq!(
        (dagger.kind, dagger.level, dagger.key, dagger.quality),
        (Kind::Weapon, 7, 10, 6)
    );
    assert_eq!(dagger.values.map(|v| v.sockets), Some([0; 8]));
    assert_eq!(dagger.named, Some(true));
    // Plain at the key 16; the key 1 taken as 2.
    assert_eq!(
        throw(DAGGER, 16, &[0, 0, 0, 0, 0, 0, 999, 0])
            .unwrap()
            .quality,
        0
    );
    let mut rolls = vec![0; 6];
    rolls.push(999);
    // The value 25 shared out: 24 more steps of one slot and its kind 8.
    rolls.extend([0; 25]);
    rolls.push(0);
    assert_eq!(throw(DAGGER, 1, &rolls).unwrap().quality, 14);
    // Gold of the amount asked, a potion as it is, a rune as it is (#1183).
    let gold = throw(GOLD[2], 16, &[]).unwrap();
    assert_eq!((gold.kind, gold.amount, gold.level), (Kind::Gold, 250, 0));
    let potion = throw(5171, 16, &[]).unwrap();
    assert_eq!((potion.kind, potion.values), (Kind::Potion, None));
    let rune = throw(5400, 16, &[]).unwrap();
    assert_eq!((rune.kind, rune.values), (Kind::Rune, None));
    // A Dwarf's cannon is armour, made as the dagger is (#2520): the start's chest's 3015.
    assert_eq!(catalogue.kind(3015), Some(Kind::Armour));
    // A book of no drop's kind as it is (#1358); a type the table does not hold, none.
    let book = throw(4097, 16, &[]).unwrap();
    assert_eq!(
        (book.kind, book.item, book.values),
        (Kind::Other, 4097, None)
    );
    assert_eq!(throw(9999, 16, &[]), None);
}

#[test]
fn a_scripts_item_is_made_at_its_level_of_a_key_of_ten_at_most() {
    const UNIQUE_SWORD: u32 = 1749;
    const OWN_UNIQUE: u32 = 1750;
    let rules = Rules::default();
    // A template of the word 40 15 for 1750: a unique by its template, whatever its record.
    let mut unique_template = dagger_template();
    unique_template.words[0] = OWN_UNIQUE;
    unique_template.words[40] = 15;
    let templates = Templates::new(&[dagger_template(), unique_template], &[]);
    let bare = Record {
        limits: None,
        ..record(0, [1, 1], [0, 0, 0])
    };
    let catalogue = catalogue(&[
        (DAGGER, 5, record(ANY, [1, 1], [1, 0, 0])),
        (
            UNIQUE_SWORD,
            5,
            record(ANY | 0x000F_0000, [30, 22], [1, 0, 0]),
        ),
        (OWN_UNIQUE, 5, record(ANY, [30, 22], [1, 0, 0])),
        (GOLD[2], 15, bare),
        (5171, 9, bare),
        (5400, 28, bare),
    ]);
    let make = |item, raised_only, rolls: &[u32]| {
        let mut dice = script(rolls);
        let made = scripted(
            (&catalogue, &templates),
            (&rules, Difficulty::Bronze),
            (item, 7, raised_only),
            &mut dice,
        );
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        made
    };
    // u = 801 draws the key 10, the maker's key 6; the maker's unused roll; then as a drop of
    // that key at the level 7 (`a_test_throws_an_item_of_its_kind_made_at_its_level`).
    let dagger = make(
        DAGGER,
        false,
        &[800, 3, 0, 0, 0, 0, 0, 0, 999, 0, 0, 0, 0, 0, 0, 1],
    )
    .unwrap();
    assert_eq!(
        (dagger.kind, dagger.level, dagger.key, dagger.quality),
        (Kind::Weapon, 7, 10, 6)
    );
    assert_eq!(dagger.named, Some(true));
    // u = 10,000 draws the key 17: the maker's key 0.
    let plain = make(DAGGER, false, &[9999, 0, 0, 0, 0, 0, 0, 0, 999, 0]).unwrap();
    assert_eq!((plain.level, plain.key, plain.quality), (7, 16, 0));
    // u = 161 draws the key 3, whose 13 is held at 10.
    let mut dice = script(&[160, 0]);
    dice.0.extend([0; 64]);
    let best = scripted(
        (&catalogue, &templates),
        (&rules, Difficulty::Bronze),
        (DAGGER, 7, false),
        &mut dice,
    )
    .unwrap();
    assert_eq!((best.key, best.quality), (6, 10));
    // A unique by its record or its template, and any item of `0x9E`, only raised: no roll.
    for (item, raised_only) in [(UNIQUE_SWORD, false), (OWN_UNIQUE, false), (DAGGER, true)] {
        let raised = make(item, raised_only, &[]).unwrap();
        assert_eq!((raised.quality, raised.named), (0, None), "{item}");
    }
    // Gold, a potion and a rune as they are; a type the table does not hold, none.
    for item in [GOLD[2], 5171, 5400, 9999] {
        assert_eq!(make(item, false, &[]), None, "{item}");
    }
}

#[test]
fn a_scripts_raised_item_and_derived_unique_are_raised_from_catalogue() {
    const OWN_UNIQUE: u32 = 1750;
    const DERIVED_UNIQUE: u32 = 2100;
    const DERIVED_PLAIN: u32 = 2101;
    let rules = Rules::default();
    let mut unique_template = dagger_template();
    unique_template.words[0] = OWN_UNIQUE;
    unique_template.words[40] = 15;
    let items = [slot(DAGGER, 5), slot(OWN_UNIQUE, 5)];
    let weapon_with_damage = |id, parent| {
        let mut w = weapon(id, parent);
        w.words_84[0] = u16::try_from(ANY & 0xFFFF).unwrap();
        w.words_84[1] = u16::try_from(ANY >> 16).unwrap();
        // Physical damage least/most (`words_84[12..=13]`): gives `ItemValues::of_record` real
        // stats to scale when raised.
        w.words_84[12] = 10;
        w.words_84[13] = 14;
        w
    };
    let weapons = [
        weapon_with_damage(DAGGER, 0),
        weapon_with_damage(OWN_UNIQUE, 0),
        weapon_with_damage(DERIVED_UNIQUE, OWN_UNIQUE),
        weapon_with_damage(DERIVED_PLAIN, DAGGER),
    ];
    let templates = Templates::new(&[dagger_template(), unique_template], &weapons);
    let catalogue = Catalogue::new(&items, &weapons, &[], &templates);
    assert!(!catalogue.unique(DAGGER));
    assert!(!catalogue.unique(OWN_UNIQUE));
    assert!(!catalogue.unique(DERIVED_UNIQUE));
    assert!(!catalogue.unique(DERIVED_PLAIN));
    assert_eq!(templates.word_40(DERIVED_UNIQUE), None);

    // Non-unique `0x9E` (`raised_only = true`) and non-unique with own template `word_40 == 15`
    // are raised from `Catalogue::owned` without rolling dice.
    for (item, raised_only) in [(DAGGER, true), (OWN_UNIQUE, false)] {
        let mut dice = script(&[]);
        let drop = scripted(
            (&catalogue, &templates),
            (&rules, Difficulty::Bronze),
            (item, 10, raised_only),
            &mut dice,
        )
        .unwrap();
        assert_eq!((drop.quality, drop.named), (0, None), "{item}");
        assert!(drop.values.is_some(), "{item} should have raised values");
        assert!(drop.level > 0, "{item} should have a raised level");
    }

    // Derived item in `2001..=2998` (`catalogue.unique == false`, no own template) whose parent
    // template has `word_40 == 15` (`0x42CA70` one-parent lookup via `Templates::looked_up`):
    // treated as unique (raised-only, no dice rolled; `0x5C2210` takes no parent so its record
    // stays unscaled).
    let mut dice = script(&[]);
    let derived_unique = scripted(
        (&catalogue, &templates),
        (&rules, Difficulty::Bronze),
        (DERIVED_UNIQUE, 10, false),
        &mut dice,
    )
    .unwrap();
    assert_eq!(
        (
            derived_unique.quality,
            derived_unique.named,
            derived_unique.values,
            derived_unique.level,
        ),
        (0, None, None, 0)
    );

    // Derived item whose parent template has `word_40 != 15` is NOT treated as unique: it goes
    // through the item maker and consumes its dice rolls.
    let mut dice = script(&[9999, 0, 0, 0, 0, 0, 0, 0, 999, 0]);
    let made = scripted(
        (&catalogue, &templates),
        (&rules, Difficulty::Bronze),
        (DERIVED_PLAIN, 7, false),
        &mut dice,
    )
    .unwrap();
    assert!(dice.0.is_empty(), "{:?} left", dice.0);
    assert_eq!((made.level, made.key, made.quality), (7, 16, 0));
    assert!(made.values.is_some());
}

#[test]
fn a_keyed_item_takes_the_makers_key_and_level_as_they_are() {
    let templates = Templates::new(&[dagger_template()], &[]);
    let bare = Record {
        limits: None,
        ..record(0, [1, 1], [0, 0, 0])
    };
    let catalogue = catalogue(&[(DAGGER, 5, record(ANY, [1, 1], [1, 0, 0])), (5171, 9, bare)]);
    // Its damage's rolls, two sockets of the dagger's three (the third's roll failed), their
    // kinds on bronze, the quality pass's (the value 3 at the sockets' factor 1.2: two steps
    // more and the kind 8), and its name's roll.
    let mut dice = script(&[0, 0, 0, 0, 0, 0, 0, 0, 999, 250, 0, 0, 0, 0, 1]);
    let dagger = keyed(
        (&catalogue, &templates),
        (&Sockets::default(), Difficulty::Bronze),
        (DAGGER, 4, 3),
        &mut dice,
    )
    .unwrap();
    assert!(dice.0.is_empty(), "{:?} left", dice.0);
    assert_eq!(
        (dagger.kind, dagger.level, dagger.key, dagger.quality),
        (Kind::Weapon, 4, 13, 3)
    );
    assert_eq!(
        dagger.values.map(|v| v.sockets),
        Some([2, 1, 0, 0, 0, 0, 0, 0])
    );
    // A potion as it is, of no level or quality; a type the table does not hold, none.
    let potion = keyed(
        (&catalogue, &templates),
        (&Sockets::default(), Difficulty::Bronze),
        (5171, 4, 3),
        &mut script(&[]),
    )
    .unwrap();
    assert_eq!(
        (potion.kind, potion.level, potion.quality, potion.values),
        (Kind::Potion, 0, 0, None)
    );
    assert_eq!(
        keyed(
            (&catalogue, &templates),
            (&Sockets::default(), Difficulty::Bronze),
            (9999, 4, 3),
            &mut script(&[]),
        ),
        None
    );
}

#[test]
fn a_containers_item_is_made_by_its_key_a_unique_of_the_key_15_only_raised() {
    const UNIQUE_SWORD: u32 = 1749;
    let templates = Templates::new(&[dagger_template()], &[]);
    let bare = Record {
        limits: None,
        ..record(0, [1, 1], [0, 0, 0])
    };
    let catalogue = catalogue(&[
        (DAGGER, 5, record(ANY, [1, 1], [1, 0, 0])),
        (
            UNIQUE_SWORD,
            5,
            record(ANY | 0x000F_0000, [30, 22], [1, 0, 0]),
        ),
        (GOLD[2], 15, bare),
        (5171, 9, bare),
    ]);
    let make = |item, key| {
        contained(
            (&catalogue, &templates),
            (&Sockets::default(), Difficulty::Bronze),
            (item, 18, key),
            &mut script(&[0; 64]),
        )
    };
    // The dagger by the maker's key 11 at the level 18, its pass's key 5.
    let dagger = make(DAGGER, CONTAINED_KEY).unwrap();
    assert_eq!(
        (dagger.kind, dagger.level, dagger.key, dagger.quality),
        (Kind::Weapon, 18, 5, 11)
    );
    assert!(dagger.values.is_some());
    // A unique of the key 15 only raised, of no quality; of a key rolled, the maker's as any.
    let raised = make(UNIQUE_SWORD, UNIQUE_KEY).unwrap();
    assert_eq!((raised.quality, raised.named), (0, None));
    assert_eq!(make(UNIQUE_SWORD, 3).unwrap().quality, 3);
    // Gold and a potion as they are; a type the table does not hold, none.
    for item in [GOLD[2], 5171] {
        let made = make(item, CONTAINED_KEY).unwrap();
        assert_eq!(
            (made.level, made.quality, made.values),
            (0, 0, None),
            "{item}"
        );
    }
    assert_eq!(make(9999, CONTAINED_KEY), None);
}

#[test]
fn a_containers_key_rises_with_the_time_played_and_the_openers_luck() {
    let rules = Rules::default();
    // `⌊0.5·v(t) + ⌊√(100·(ℓ − 100))⌋⌋`: an hour `v` 32.96, the luck 125 the root 50.
    assert_eq!(rules.opener_bonus(0, 100.0), Some(0));
    assert_eq!(rules.opener_bonus(60, 100.0), Some(16));
    assert_eq!(rules.opener_bonus(0, 125.0), Some(50));
    assert_eq!(rules.opener_bonus(60, 125.0), Some(66));
    assert_eq!(rules.opener_bonus(600, 100.0), Some(41));
    // A luck below 100 gives no bonus, and its key is 0 with no draw.
    assert_eq!(rules.opener_bonus(60, 99.0), None);
    assert_eq!(rules.contained_key(None, &mut script(&[])), 0);
    // No bonus: the factor 1.5, the sums 11, 25, 25, 30, 38, 47, 59, …: u = 1 the key 0, the
    // maker's 0; 26 the key 3, its 13 held at 11; 48 the key 6, its 10; 10,000 none, 0.
    let key = |bonus, roll| rules.contained_key(Some(bonus), &mut script(&[roll]));
    assert_eq!([0, 25, 47, 9_999].map(|roll| key(0, roll)), [0, 11, 10, 0]);
    // Ten hours, the bonus 41: the factor 350, the key 0 in 24.5 %, 1 in 31.5 %, 3 from 5,601.
    assert_eq!([2449, 2450, 5600].map(|roll| key(41, roll)), [0, 0, 11]);
}

#[test]
fn a_rewards_set_piece_is_one_of_a_least_level_up_to_the_heros_but_the_classes_sets() {
    let piece = |least| record(ANY, [least, 1], [1, 0, 0]);
    let mut catalogue = catalogue(&[
        (4001, 6, piece(1)),
        (4002, 6, piece(6)),
        (4003, 6, piece(7)),
        (4033, 6, piece(1)),
    ]);
    // The set 1 of three pieces; the sets 2 to 32 empty; the class's set 33 of its own.
    let mut sets = vec![Vec::new(); 33];
    sets[0] = vec![4001, 4002, 4003, 9999];
    sets[32] = vec![4033];
    catalogue.sets = sets;
    // At level 1 the least is 6: 4001 and 4002, by `R(0, 1)`; never the class's set's.
    assert_eq!(catalogue.reward_set_piece(1, &mut script(&[0])), Some(4001));
    assert_eq!(catalogue.reward_set_piece(1, &mut script(&[1])), Some(4002));
    // At level 7 the third too.
    assert_eq!(catalogue.reward_set_piece(7, &mut script(&[2])), Some(4003));
    // One alone, no roll; none, none.
    catalogue.sets[0] = vec![4001];
    assert_eq!(catalogue.reward_set_piece(1, &mut script(&[])), Some(4001));
    catalogue.sets[0].clear();
    assert_eq!(catalogue.reward_set_piece(1, &mut script(&[])), None);
}

#[test]
fn a_forced_set_piece_is_only_raised_to_its_droppers_level() {
    const PIECE: u32 = 4001;
    let rules = Rules::default();
    let templates = Templates::new(&[dagger_template()], &[]);
    let piece = Record {
        set: true,
        ..record(ANY, [1, 1], [1, 0, 0])
    };
    let mut catalogue = catalogue(&[(PIECE, 6, piece)]);
    catalogue.sets = vec![vec![PIECE]];
    let death = Death {
        dead: Dead {
            level: 12,
            ..dead(1, 12, Rank::Common)
        },
        hero: Hero {
            level: 12,
            ..Hero::default()
        },
        kill: Kill::default(),
        difficulty: Difficulty::Bronze,
        doll: false,
    };
    // One forced pass: no quality-key roll, the set piece keeps key 1 and no made values.
    let made = forced(
        &death,
        (&rules, &catalogue, &templates),
        PIECE,
        &mut LastJewel::default(),
        &mut script(&[]),
    );
    assert_eq!(made.len(), 1);
    assert_eq!((made[0].item, made[0].key, made[0].quality), (PIECE, 1, 0));
}

#[test]
fn forced_plain_item_keeps_key_16_and_low_creature_id_still_compounds() {
    const MUSKET: u32 = 1853;
    const UNIQUE_WEAPON: u32 = 1712;
    const SET_PIECE: u32 = 4001;
    let rules = Rules::default();
    let templates = Templates::new(&[dagger_template()], &[]);
    let plain = record(ANY, [1, 1], [1, 0, 0]);
    let unique = record(ANY | (0xF << 16), [1, 1], [1, 0, 0]);
    let piece = Record {
        set: true,
        ..record(ANY, [1, 1], [1, 0, 0])
    };
    let mut catalogue = catalogue(&[
        (MUSKET, 5, plain),
        (UNIQUE_WEAPON, 5, unique),
        (SET_PIECE, 6, piece),
    ]);
    catalogue.uniques.insert(5, vec![UNIQUE_WEAPON]);
    catalogue.sets = vec![vec![SET_PIECE]];
    let death = Death {
        dead: Dead {
            creature: 5,
            is_player: false,
            level: 10,
            worth: 10,
            ..dead(1, 10, Rank::Common)
        },
        hero: hero(10),
        ..Death::default()
    };
    // A forced non-unique, non-set weapon never rolls a quality key and stays key 16 / quality 0
    // (never swapped for a unique or set piece).
    let made = forced(
        &death,
        (&rules, &catalogue, &templates),
        MUSKET,
        &mut LastJewel::default(),
        &mut script(&[]),
    );
    assert_eq!(made.len(), 1);
    assert_eq!(
        (made[0].item, made[0].key, made[0].quality),
        (MUSKET, 16, 0)
    );
    // A forced unique takes key 0 without rolling a quality key.
    let made_unique = forced(
        &death,
        (&rules, &catalogue, &templates),
        UNIQUE_WEAPON,
        &mut LastJewel::default(),
        &mut script(&[]),
    );
    assert_eq!(made_unique.len(), 1);
    assert_eq!(
        (
            made_unique[0].item,
            made_unique[0].key,
            made_unique[0].quality
        ),
        (UNIQUE_WEAPON, 0, 0)
    );
    // A non-player NPC whose Creature.pak type id is <= 16 still compounds its bonus when worth < 40,
    // while a player hero (`is_player == true`) does not (`0x559BF0`).
    let mut dropping = Dropping {
        death: &death,
        rules: &rules,
        catalogue: &catalogue,
        templates: &templates,
        last: &mut LastJewel::default(),
    };
    let mut npc_bonus = 35;
    let _ = dropping.forced(MUSKET, &mut npc_bonus, &mut 0, &mut script(&[]));
    assert_eq!(npc_bonus, 17);

    let player_death = Death {
        dead: Dead {
            is_player: true,
            ..death.dead
        },
        ..death
    };
    let mut player_dropping = Dropping {
        death: &player_death,
        rules: &rules,
        catalogue: &catalogue,
        templates: &templates,
        last: &mut LastJewel::default(),
    };
    let mut player_bonus = 35;
    let _ = player_dropping.forced(MUSKET, &mut player_bonus, &mut 0, &mut script(&[]));
    assert_eq!(player_bonus, 35);
}

#[test]
fn a_rune_comes_by_the_heros_level_its_runes_and_its_arts() {
    let rules = Rules::default();
    let seraphim = |level, runes, arts| Hero {
        creature: 1,
        level,
        runes,
        arts,
        ..Hero::default()
    };
    // x = 1.85·10/(3/3 + 10) above 1: x⁵, held at 2, times 50.
    assert!((rules.rune_chance(10, false, &seraphim(10, 3, 10)) - 100.0).abs() < 1e-4);
    // x = 1.85/3 below 1: x⁴ times the weighing of the levels, times 50.
    let x = 1.85_f64 / 3.0;
    let weighing = f64::from(crate::fight::weighing(4, 1, rules.levels));
    let expected = (weighing * x.powi(4)).max(0.01) * 50.0;
    assert!((f64::from(rules.rune_chance(4, false, &seraphim(1, 0, 3))) - expected).abs() < 1e-3);
    // A boss's or a champion's: x⁵, at least 0.01, times 1.5.
    let ranked = x.powi(5).max(0.01) * 1.5 * 50.0;
    assert!((f64::from(rules.rune_chance(4, true, &seraphim(1, 0, 3))) - ranked).abs() < 1e-3);
    // The Battle Mage's 2.2 a level.
    let mage = Hero {
        creature: 3,
        ..seraphim(1, 0, 4)
    };
    let x = 2.2_f64 / 4.0;
    let expected =
        (f64::from(crate::fight::weighing(1, 1, rules.levels)) * x.powi(4)).max(0.01) * 50.0;
    assert!((f64::from(rules.rune_chance(1, false, &mage)) - expected).abs() < 1e-3);
}

#[test]
fn a_side_quests_rune_comes_by_the_heros_arts_and_runes_over_its_level() {
    let rules = Rules::default();
    let hero = |creature, level, runes, arts| Hero {
        creature,
        level,
        runes,
        arts,
        ..Hero::default()
    };
    // The Seraphim of level 1 with one art at level 1: x = 1/1.85, x⁵·1000 = 46, the count set
    // to 1; a roll of 0 to 46 always below 50.
    let mut given = 0;
    assert_eq!(rules.quest_rune_range(&hero(1, 1, 0, 1), &mut given), 46);
    assert_eq!(given, 1);
    assert!(rules.rune_given(46, &mut Rng::of(50, 39, 0)));
    // Her arts and runes behind the count given: they count as its two thirds and its third,
    // `(3/2 + 6)/4 = 1.75`, x = 1.75/1.85, x⁵·1000 = 757.
    let mut given = 9;
    assert_eq!(rules.quest_rune_range(&hero(1, 4, 0, 1), &mut given), 757);
    assert_eq!(given, 9);
    // The Dwarf and the Daemon take 1 for their runes per level; the range is held at 32,767.
    let mut given = 0;
    assert_eq!(
        rules.quest_rune_range(&hero(8, 1, 0, 30), &mut given),
        32_767
    );
    // A range of 0 rolls 0, below 50.
    assert!(rules.rune_given(0, &mut Rng::of(50, 39, 0)));
    let mut rng = Rng::of(50, 39, 0);
    let given = (0..1000)
        .filter(|_| rules.rune_given(32_767, &mut rng))
        .count();
    assert!(given < 10, "{given}");
}

#[test]
fn a_rune_is_one_of_the_runes_and_a_creature_makes_one_until_another_does() {
    let rules = Rules::default();
    let templates = Templates::default();
    let catalogue = Catalogue {
        readable: [5375, 5376].into_iter().collect(),
        runes: vec![5375, 5376, 5377],
        ..Catalogue::default()
    };
    let rune = |creature: u32, rolls: &[u32], last: &mut LastJewel| {
        let death = Death {
            dead: Dead {
                creature,
                ..dead(3, 5, Rank::Common)
            },
            hero: hero(5),
            ..Death::default()
        };
        let mut dropping = Dropping {
            death: &death,
            rules: &rules,
            catalogue: &catalogue,
            templates: &templates,
            last,
        };
        let mut dice = script(rolls);
        let made = dropping.kind(0, &mut dice);
        assert!(dice.0.is_empty(), "{:?} left", dice.0);
        made
    };
    // Below the 100 ‰ the second of the three runes.
    let mut last = LastJewel::default();
    assert_eq!(rune(76, &[180, 99, 1], &mut last), (Kind::Rune, Some(5376)));
    assert_eq!(last.rune, Some(0));
    // The same creature makes no rune again: gold.
    assert_eq!(
        rune(76, &[180, 299, 1], &mut last),
        (Kind::Gold, Some(5132))
    );
    // A rune whose entry has none, or the types 516, 592 and 593: a potion, the creature still
    // the last to make a rune.
    let mut last = LastJewel::default();
    assert_eq!(
        rune(76, &[180, 0, 2, 0], &mut last),
        (Kind::Potion, Some(5171))
    );
    assert_eq!(last.rune, Some(0));
    let mut last = LastJewel::default();
    assert_eq!(
        rune(592, &[180, 0, 0, 0], &mut last),
        (Kind::Potion, Some(5171))
    );
}

/// A template of the word 38 `word_38` for the type `item` alone.
fn named_template(item: u32, word_38: i32) -> WeaponModifier {
    let mut words = vec![item, 0, 0, 0, 0, 1];
    words.resize(53, 0);
    words[38] = word_38.cast_unsigned();
    WeaponModifier {
        id: 0,
        words,
        entries: Vec::new(),
    }
}

/// The name that the maker gives a made item of type `item`, of the values `values` and the
/// roll `coin`, of the names that `texts` holds.
fn made_name(
    tables: (&Rules, &Catalogue, &Templates),
    (item, values, coin): (u32, ItemValues, bool),
    texts: &[&str],
) -> Option<String> {
    let dropped = Dropped {
        kind: Kind::Armour,
        item,
        level: 1,
        key: 15,
        quality: 1,
        amount: 1,
        values: Some(values),
        named: Some(coin),
        socketed: Vec::new(),
        name_key: 0,
        script: None,
    };
    name(&dropped, tables, |key| texts.contains(&key))
}

#[test]
fn a_made_item_goes_by_the_words_of_its_element_and_its_class() {
    // The Daemonia's gloves 1221 (#1424): of the class 27, armour, their resistance poison's
    // alone. The original named three of them `Gen_st_gi_Handschuhe`, `…1` and again `…`.
    let rules = Rules::default();
    let templates = Templates::new(&[named_template(1221, 27)], &[]);
    let catalogue = catalogue(&[(1221, 6, record(ANY, [1, 1], [27, 0, 0]))]);
    let tables = (&rules, &catalogue, &templates);
    let poison = ItemValues {
        resistance: [0.0, 0.0, 0.0, 4.0],
        ..ItemValues::default()
    };
    let texts = [
        "EWT_Handschuhe",
        "Gen_st_gi_Handschuhe",
        "Gen_st_gi_Handschuhe1",
    ];
    let named = |coin, texts: &[&str]| made_name(tables, (1221, poison, coin), texts);
    assert_eq!(
        named(false, &texts).as_deref(),
        Some("Gen_st_gi_Handschuhe")
    );
    assert_eq!(
        named(true, &texts).as_deref(),
        Some("Gen_st_gi_Handschuhe1")
    );
    // Without a text for the words, the family's generic name; without that, the type's.
    assert_eq!(named(true, &texts[..1]).as_deref(), Some("EWT_Handschuhe"));
    assert_eq!(named(true, &[]), None);
    // An item that the maker did not make goes by its type's name.
    let fixed = Dropped {
        kind: Kind::Armour,
        item: 1221,
        level: 1,
        key: 15,
        quality: 1,
        amount: 1,
        values: Some(poison),
        named: None,
        socketed: Vec::new(),
        name_key: 0,
        script: None,
    };
    assert_eq!(name(&fixed, tables, |_| true), None);
    // The elements by their shares: fire above 50 per cent of the most damage, magic above 40,
    // poison of a bonus to its multiplier twice its value; else physical.
    let elements = [
        "Gen_st_ph_Handschuhe",
        "Gen_st_fe_Handschuhe",
        "Gen_st_ma_Handschuhe",
        "Gen_st_gi_Handschuhe",
    ];
    let element = |values| made_name(tables, (1221, values, false), &elements);
    let damage = |most: [f32; 4]| ItemValues {
        damage: most.map(|most| [1.0, most]),
        ..ItemValues::default()
    };
    assert_eq!(
        element(damage([4.0, 6.0, 0.0, 0.0])).as_deref(),
        Some(elements[1])
    );
    assert_eq!(
        element(damage([5.0, 5.0, 0.0, 0.0])).as_deref(),
        Some(elements[0])
    );
    assert_eq!(
        element(damage([8.0, 2.0, 10.0, 0.0])).as_deref(),
        Some(elements[2])
    );
    let mut bonus = ItemValues::default();
    bonus.bonuses[2] = fight::Bonus {
        condition: 0,
        effect: 0x328,
        value: 20,
    };
    assert_eq!(element(bonus).as_deref(), Some(elements[3]));
}

#[test]
fn a_made_items_bonuses_count_by_their_weight_into_its_names_digit() {
    // The effect 801's record: its first float 200, its third 0, its fourth 100.
    let mut norms = vec![[1.0_f32; 6]; names::NORMS];
    norms[1] = [200.0, 0.0, 0.0, 100.0, 0.0, 2.0];
    let rules = Rules {
        norms,
        ..Rules::default()
    };
    let templates = Templates::new(&[named_template(1221, 27)], &[]);
    let catalogue = catalogue(&[(1221, 6, record(ANY, [1, 1], [27, 0, 0]))]);
    let tables = (&rules, &catalogue, &templates);
    let with = |bonuses: &[(u16, u32, i16)]| {
        let mut values = ItemValues::default();
        for (slot, &(condition, effect, value)) in values.bonuses.iter_mut().zip(bonuses) {
            *slot = fight::Bonus {
                condition,
                effect,
                value,
            };
        }
        values
    };
    let texts: Vec<String> = (1..=5)
        .map(|digit| format!("Gen_st_ph_Handschuhe{digit}"))
        .chain(["Gen_st_ph_Handschuhe".to_owned()])
        .collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let named = |values, texts: &[&str]| made_name(tables, (1221, values, false), texts);
    // 50 of 801 weighs ⌊50·100/100 + 0.5⌋ = 50, 2.5 in the count, which keeps 2; the effect 840
    // counts 1 more.
    let two = with(&[(0, 801, 50)]);
    assert_eq!(named(two, &texts).as_deref(), Some(texts[1]));
    let three = with(&[(0, 801, 50), (0, 840, 1)]);
    assert_eq!(named(three, &texts).as_deref(), Some(texts[2]));
    // The highest digit with a text, down to the name without one.
    assert_eq!(
        named(three, &[texts[0], texts[5]]).as_deref(),
        Some(texts[0])
    );
    assert_eq!(named(three, &[texts[5]]).as_deref(), Some(texts[5]));
    // Against an opponent's class an eighth, 6, which weighs the least, 1; scaled by an
    // attribute, by the first float, 25, 1.5.
    let against = with(&[(5, 801, 50)]);
    assert_eq!(named(against, &texts).as_deref(), Some(texts[0]));
    let scaled = with(&[(0, 801 | 0x1_0000, 50)]);
    assert_eq!(named(scaled, &texts).as_deref(), Some(texts[0]));
    // At most 5.
    let many = with(&[(0, 801, 500)]);
    assert_eq!(named(many, &texts).as_deref(), Some(texts[4]));
    // Jewel factor (`record[5] = 2.0`), rounding (`+ 0.5`), and exact `SMALL` (`record[2] < 1e-5`)
    // boundary: `38 * 2 * 100 / 200 + 0.5 = 38.5` -> `p = 38` -> `n = 2` (whereas `- 0.5` or
    // `/ 2.0` gives `n = 1`), while `record[2] == 1e-5` yields `p = 0` -> `n = 1`.
    let mut jewel_norms = vec![[1.0_f32; 6]; names::NORMS];
    jewel_norms[1] = [200.0, 0.0, 0.0, 200.0, 0.0, 2.0];
    let jewel_rules = Rules {
        norms: jewel_norms,
        ..Rules::default()
    };
    let ring = self::catalogue(&[(1221, 8, record(ANY, [1, 1], [27, 0, 0]))]);
    assert_eq!(
        made_name(
            (&jewel_rules, &ring, &templates),
            (1221, with(&[(0, 801, 38)]), false),
            &texts
        )
        .as_deref(),
        Some(texts[1])
    );
    let mut edge_norms = vec![[1.0_f32; 6]; names::NORMS];
    edge_norms[1] = [200.0, 0.0, 0.000_01, 100.0, 0.0, 1.0];
    let edge_rules = Rules {
        norms: edge_norms,
        ..Rules::default()
    };
    assert_eq!(
        made_name(
            (&edge_rules, &catalogue, &templates),
            (1221, with(&[(0, 801, 38)]), false),
            &texts
        )
        .as_deref(),
        Some(texts[0])
    );
}

#[test]
fn a_made_mages_staff_takes_the_numbered_staff_of_its_band_and_leading_element() {
    use crate::fight::Bonus;
    let rules = Rules::default();
    // The roots 1876, of the quality 3, and 1715, of 15, of the class 24.
    let templates = Templates::new(&[named_template(1876, 24), named_template(1715, 24)], &[]);
    let catalogue = catalogue(&[
        (1876, 5, record(0x3_0000, [1, 1], [24, 0, 0])),
        (1715, 5, record(0xF_0000, [1, 1], [24, 0, 0])),
    ]);
    let tables = (&rules, &catalogue, &templates);
    let slots = |effects: &[u32], quality: u8| {
        let mut values = ItemValues {
            quality,
            ..ItemValues::default()
        };
        for (slot, &effect) in values.bonuses.iter_mut().zip(effects) {
            *slot = Bonus {
                condition: 0,
                effect,
                value: 1,
            };
        }
        values
    };
    let mut texts: Vec<String> = (2650..2730).map(|n: u32| n.to_string()).collect();
    texts.extend([
        "1876".to_owned(),
        "1715".to_owned(),
        "EWT_Magierstab".to_owned(),
    ]);
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let named = |item, values| made_name(tables, (item, values, false), &texts);
    // The root 1876 keeps its own name, whatever its slots.
    assert_eq!(named(1876, slots(&[28], 0)).as_deref(), Some("1876"));
    // Another takes the number of its leading group, seen in the original for the band 0: the
    // spell 28 gives 2658, 16 gives 2654, 11 gives 2662 and 30 gives 2666.
    assert_eq!(named(1715, slots(&[28], 0)).as_deref(), Some("2658"));
    assert_eq!(named(1715, slots(&[16], 0)).as_deref(), Some("2654"));
    assert_eq!(named(1715, slots(&[11], 0)).as_deref(), Some("2662"));
    assert_eq!(named(1715, slots(&[30], 0)).as_deref(), Some("2666"));
    // The first group's spells and its skill's effect: the offset 0.
    assert_eq!(
        named(1715, slots(&[615, 0x1_0004], 0)).as_deref(),
        Some("2650")
    );
    // Its count above 2 steps on, at most 3; the quality's band 20 on, by its bits 18 and 19.
    assert_eq!(named(1715, slots(&[5, 11, 23], 0)).as_deref(), Some("2663"));
    assert_eq!(
        named(1715, slots(&[5, 11, 23, 24, 614, 5], 0)).as_deref(),
        Some("2665")
    );
    assert_eq!(named(1715, slots(&[7], 4)).as_deref(), Some("2686"));
    assert_eq!(named(1715, slots(&[7], 15)).as_deref(), Some("2726"));
    // A tie, or no slot of the groups: the generic name; a number without a text likewise.
    assert_eq!(
        named(1715, slots(&[28, 16], 0)).as_deref(),
        Some("EWT_Magierstab")
    );
    assert_eq!(
        named(1715, slots(&[806, 813], 0)).as_deref(),
        Some("EWT_Magierstab")
    );
    assert_eq!(
        made_name(tables, (1715, slots(&[28], 0), false), &["EWT_Magierstab"]).as_deref(),
        Some("EWT_Magierstab")
    );
    // A plain staff of no text of its own takes the number too, never a composed name.
    assert_eq!(
        made_name(
            tables,
            (1876, slots(&[28], 0), false),
            &["2658", "Gen_st_ph_Magierstab"]
        )
        .as_deref(),
        Some("2658")
    );
}

#[test]
fn a_made_item_keeps_its_own_name_or_takes_its_weapon_kinds_word() {
    let rules = Rules::default();
    // Gloves of the weapons' category keep a name of their own that has a text, unless of a set.
    let templates = Templates::new(&[named_template(1221, 27)], &[]);
    let values = ItemValues::default();
    let own = ["1221", "Gen_st_ph_Handschuhe"];
    let weapon = catalogue(&[(1221, 5, record(ANY, [1, 1], [27, 0, 0]))]);
    assert_eq!(
        made_name((&rules, &weapon, &templates), (1221, values, false), &own).as_deref(),
        Some(own[0])
    );
    let piece = catalogue(&[(
        1221,
        5,
        Record {
            set: true,
            ..record(ANY, [1, 1], [27, 0, 0])
        },
    )]);
    assert_eq!(
        made_name((&rules, &piece, &templates), (1221, values, false), &own).as_deref(),
        Some(own[1])
    );
    // A template of the word 38 −1: a sword or an axe by its model, two-handed of the kind 2,
    // and a bow of the kind 7.
    let templates = Templates::new(&[named_template(1800, -1)], &[]);
    let of_kind = |kind, model: &str| {
        let mut catalogue = catalogue(&[(
            1800,
            5,
            Record {
                kind,
                ..record(ANY, [1, 1], [-1, 0, 0])
            },
        )]);
        catalogue.models.insert(1800, model.to_owned());
        catalogue
    };
    let words = [
        "Gen_st_ph_Schwert",
        "Gen_st_ph_2HSchwert",
        "Gen_st_ph_Axt",
        "Gen_st_ph_2HAxt",
        "Gen_st_ph_Bogen",
    ];
    let named = |catalogue: &Catalogue| {
        made_name(
            (&rules, catalogue, &templates),
            (1800, values, false),
            &words,
        )
    };
    assert_eq!(named(&of_kind(1, "SWORD_A.GRN")).as_deref(), Some(words[0]));
    assert_eq!(
        named(&of_kind(2, "SCHWERT_B.GRN")).as_deref(),
        Some(words[1])
    );
    assert_eq!(named(&of_kind(1, "AXE_C.GRN")).as_deref(), Some(words[2]));
    assert_eq!(named(&of_kind(2, "AXT_D.GRN")).as_deref(), Some(words[3]));
    assert_eq!(named(&of_kind(7, "BOW.GRN")).as_deref(), Some(words[4]));
}

#[test]
fn a_scripts_random_item_rolls_its_kind_its_class_and_its_level() {
    /// Dice that answer from a list, then 0.
    struct Answers(Vec<u32>);
    impl Dice for Answers {
        fn below(&mut self, n: u32) -> u32 {
            if self.0.is_empty() {
                0
            } else {
                self.0.remove(0).min(n.saturating_sub(1))
            }
        }
    }
    // Not a potion (0), a weapon (1), of the hero's class (1), 2 levels more, on gold.
    let item = script_item(10, 3, Difficulty::Gold, &mut Answers(vec![0, 1, 1, 2]));
    let ScriptItem::Wanted(wanted) = item else {
        panic!("{item:?}");
    };
    assert_eq!((wanted.category, wanted.class, wanted.level), (5, 3, 15));
    assert!(wanted.loose && wanted.quality == 14);
    // Neither a weapon nor an armour: the class and the level, then the category.
    let item = script_item(
        1,
        3,
        Difficulty::Bronze,
        &mut Answers(vec![0, 0, 0, 0, 0, 0]),
    );
    assert_eq!(
        item,
        ScriptItem::Wanted(Wanted {
            category: 5,
            level: 1,
            class: 0,
            loose: true,
            quality: 14,
            kind: None,
        })
    );
    assert!(matches!(
        script_item(1, 3, Difficulty::Bronze, &mut Answers(vec![1])),
        ScriptItem::Potion(_)
    ));
    // The weights summed: 497 of 995 falls in the helmets' (17).
    assert_eq!(random_category(&mut Answers(vec![16_384])), 17);
    assert_eq!(random_category(&mut Answers(vec![32_767])), 0);
}

#[test]
fn the_collect_modes_pass_gold_the_valuables_or_everything() {
    let none = [0; fight::SOCKETS];
    let mut two = none;
    two[..2].copy_from_slice(&[1, 2]);
    // Everything, and the element stones in every mode.
    assert!(collects(0, (1712, 1, false), (0, none), 1));
    assert!(collects(2, (6010, 0, true), (0, none), 1));
    // Gold alone.
    assert!(
        collects(2, (5133, 0, false), (0, none), 1)
            && !collects(2, (1712, 1, false), (15, none), 1)
    );
    // The valuables: gold, runes, the named potions, but no other potion.
    assert!(
        collects(1, (5132, 0, false), (0, none), 50)
            && collects(1, (900, 28, false), (0, none), 50)
    );
    assert!(
        collects(1, (5139, 9, false), (0, none), 1)
            && !collects(1, (5169, 9, false), (15, none), 1)
    );
    // Another item by the bar: a quality above 6 below the level 10, above 9 below 25.
    assert!(
        collects(1, (1712, 1, false), (7, none), 9)
            && !collects(1, (1712, 1, false), (7, none), 10)
    );
    assert!(
        collects(1, (1712, 1, false), (0, two), 24) && collects(1, (1712, 1, false), (0, two), 34)
    );
    assert!(
        !collects(1, (1712, 1, false), (12, two), 35)
            && collects(1, (1712, 1, false), (13, none), 35)
    );
}

/// The effects' records come from `Balance::effect_norms` (`0x5E22B0`); an empty list gives none,
/// and `BossBonus::Queen` reads `Balance::queen_boss_bonus` (0 when missing or negative).
#[test]
fn the_effects_records_and_queen_boss_bonus_read_typed_balance_fields() {
    let balance = Balance {
        effect_norms: vec![
            opensacred_data::tables::EffectNorm {
                slot: 0,
                values: [1.5, 0.0, 0.0, 0.0, 0.0, 0.0],
            },
            opensacred_data::tables::EffectNorm {
                slot: 1,
                values: [2.5, 0.0, 0.0, 0.0, 0.0, 0.0],
            },
        ],
        queen_boss_bonus: Some(25),
        ..Balance::default()
    };
    let norms = balance.effect_norms_table();
    assert_eq!(norms.len(), names::NORMS);
    assert_eq!((norms[0][0], norms[1][0]), (1.5, 2.5));
    assert!(Balance::default().effect_norms_table().is_empty());

    let queen_drop = [
        BossDrop {
            creature: 247,
            bonus: Some(BossBonus::Queen),
            more: Some([1, 2]),
            treasure: None,
            special: None,
        },
        BossDrop {
            creature: 354,
            bonus: Some(BossBonus::Queen),
            more: Some([1, 2]),
            treasure: None,
            special: None,
        },
    ];
    let with_bonus = Rules::default().with_bosses(&queen_drop, Some(&balance));
    let without_bonus = Rules::default().with_bosses(&queen_drop, Some(&Balance::default()));
    let negative_bonus = Rules::default().with_bosses(
        &queen_drop,
        Some(&Balance {
            queen_boss_bonus: Some(-5),
            ..Balance::default()
        }),
    );
    let queen_death = Death {
        dead: Dead {
            creature: 247,
            ..dead(3, 30, Rank::Boss)
        },
        hero: hero(30),
        ..Death::default()
    };
    let with = with_bonus.calls(&queen_death, &mut script(&[0, 0]));
    let without = without_bonus.calls(&queen_death, &mut script(&[0, 0]));
    let negative = negative_bonus.calls(&queen_death, &mut script(&[0, 0]));
    assert_eq!(with.bonus, without.bonus + 25);
    assert_eq!(negative.bonus, without.bonus);
}

#[test]
fn a_dropped_item_read_without_its_amount_and_sockets_is_one_with_none() {
    // A save written or trimmed by hand may leave both out (#4100).
    let mut text = serde_json::to_value(gold_pile(7)).expect("a drop as JSON");
    let fields = text.as_object_mut().expect("a drop's fields");
    fields.remove("amount");
    fields.remove("socketed");
    let read: Dropped = serde_json::from_value(text).expect("a drop without them");
    assert_eq!(read.amount, 1);
    assert!(read.socketed.is_empty());
    assert_eq!(read.item, gold_pile(7).item);
}

#[test]
fn forced_setdrop_runes_report_zero_random_runes_while_random_runes_count() {
    const RUNE: u32 = 5400;
    let rules = Rules::default();
    let templates = Templates::default();
    let mut catalogue = unlisted();
    catalogue.records.insert(
        RUNE,
        Record {
            limits: None,
            ..record(0, [1, 1], [0, 0, 0])
        },
    );
    catalogue.categories.insert(RUNE, RUNE_CATEGORY);
    catalogue.runes.push(RUNE);
    catalogue.readable.insert(RUNE);

    // 1. HEROES class drops nothing and reports 0 random runes.
    let hero_death = death(dead(HEROES, 5, Rank::Common), 5);
    assert_eq!(
        drops_with_random_runes(
            &hero_death,
            (&rules, &catalogue, &templates),
            &[],
            &mut LastJewel::default(),
            &mut Rng::of(1, 2, 3),
        ),
        (Vec::new(), 0)
    );

    // 2. Forced SetDrop category-28 rune drops Kind::Rune with `random_runes == 0`.
    let normal_death = death(dead(3, 5, Rank::Common), 5);
    let (forced_made, forced_random) = drops_with_random_runes(
        &normal_death,
        (&rules, &catalogue, &templates),
        &[(RUNE, 100)],
        &mut LastJewel::default(),
        &mut Rng::of(1, 2, 3),
    );
    assert!(
        forced_made
            .iter()
            .any(|t| t.dropped.kind == Kind::Rune && t.dropped.item == RUNE && !t.treasure)
    );
    assert_eq!(forced_random, 0);

    // 3. Random rune roll counts in `random_runes`, while random non-rune drops report 0.
    let mut saw_random_rune = false;
    let mut saw_non_rune = false;
    let mut rng = Rng::of(7, 13, 29);
    for id in 1..=2000_u64 {
        let mut d = death(dead(3, 5, Rank::Common), 5);
        d.dead.id = id;
        let (made, random_runes) = drops_with_random_runes(
            &d,
            (&rules, &catalogue, &templates),
            &[],
            &mut LastJewel::default(),
            &mut rng,
        );
        let rune_count = made.iter().filter(|t| t.dropped.kind == Kind::Rune).count();
        assert_eq!(random_runes, rune_count);
        if rune_count > 0 {
            saw_random_rune = true;
        } else if !made.is_empty() {
            saw_non_rune = true;
        }
        if saw_random_rune && saw_non_rune {
            break;
        }
    }
    assert!(saw_random_rune && saw_non_rune);
}

#[test]
fn never_drops_and_counts_as_hero_killer_cover_companions_side_7_and_turned_killers() {
    // Companions (`follower = true`), side-7 creatures (`SOLDIERS`), and spider types 71/75
    // never drop (`0x533BA8`).
    assert!(never_drops(71, 2, false));
    assert!(never_drops(75, 2, false));
    assert!(never_drops(76, crate::minds::SOLDIERS, false));
    assert!(never_drops(76, 2, true));
    assert!(!never_drops(76, 2, false));

    // Effect-14-turned killers (`+0x1F4` bit `0x40000`) and side-7 type-71 spiders count as the
    // local hero for drop credit (`0x533BA8`).
    assert!(counts_as_hero_killer(76, 2, true));
    assert!(counts_as_hero_killer(71, crate::minds::SOLDIERS, false));
    assert!(!counts_as_hero_killer(71, 2, false));
    assert!(!counts_as_hero_killer(76, crate::minds::SOLDIERS, false));
    assert!(!counts_as_hero_killer(76, 2, false));
}

#[test]
fn make_with_quality_runs_sockets_and_quality_pass_and_keeps_untemplated_records() {
    use opensacred_data::tables::{
        Balance, BalanceList, BalanceValue, BalanceVariable, Weapon, WeaponModifier,
    };

    let mut balance = Balance::default();
    balance.variables.push(BalanceVariable {
        name: "SlotFeasibility".into(),
        offset: 0,
        value: BalanceValue::I32(1000),
    });
    balance.variables.push(BalanceVariable {
        name: "SlotFeasibility2".into(),
        offset: 0,
        value: BalanceValue::I32(0),
    });
    balance.item_families.push(BalanceList {
        key: 0,
        records: vec![[u32::MAX, u32::MAX, 2], [801, 820, 100], [840, 869, 100]],
    });
    // Populate all 74 norm records so every kind succeeds.
    balance.effect_norms = (0..74u8)
        .map(|slot| opensacred_data::tables::EffectNorm {
            slot,
            values: [0.0, 0.0, 20.0, 10.0, 1.0, 1.0],
        })
        .collect();
    let sockets = Sockets::of(Some(&balance));

    let mut words = vec![0_u32; 53];
    words[0] = 1712;
    words[5] = 1;
    words[6] = 50;
    words[8..11].copy_from_slice(&[100, 100, 100]);
    words[38] = 0; // family 0
    // Static Weapon.pak record for an untemplated armour piece (item 4053) with 25 physical res.
    let mut static_words = vec![0_u16; 65];
    static_words[23] = 25; // resistance[0] at +0x32 (word offset 23 in words_84)
    let templates = Templates::new(
        &[WeaponModifier {
            id: 0,
            words,
            entries: Vec::new(),
        }],
        &[Weapon {
            id: 4053,
            parent: 0,
            name: String::new(),
            floats_00: [0.0; 5],
            bytes_14: [0; 4],
            float_18: 0.0,
            bytes_1c: [0; 8],
            words_84: static_words,
        }],
    )
    .with_balance(Some(&balance));

    let made = make_with_quality(
        (&templates, &sockets),
        (1712, 5, Some(1)),
        (10, Difficulty::Bronze, 3),
        &mut Rng::of(1, 2, 3),
    )
    .expect("templated weapon made");
    // Socket roll (`SlotFeasibility = 1000`) and `quality::pass` (`key = 3`) ran on made weapon.
    assert_ne!(made.sockets[0], 0);
    assert!(made.quality > 0, "quality={}", made.quality);
    assert!(
        made.bonuses.iter().any(|b| b.effect != 0),
        "bonuses={:?}",
        made.bonuses
    );

    // An untemplated item falls back to its static `Weapon.pak` record unchanged.
    let kept = make_with_quality(
        (&templates, &sockets),
        (4053, 6, None),
        (10, Difficulty::Bronze, 3),
        &mut Rng::of(1, 2, 3),
    )
    .expect("static record kept");
    assert_eq!(kept.resistance[0], 25.0);
    assert_eq!(kept.sockets, [0; 8]);
    assert!(
        make_with_quality(
            (&templates, &sockets),
            (9999, 5, None),
            (10, Difficulty::Bronze, 3),
            &mut Rng::of(1, 2, 3),
        )
        .is_none()
    );
}

#[test]
fn catalogue_type_names_fallback_and_names_bonuses_range() {
    use opensacred_data::tables::{Item, TypeName, Weapon};
    let make_item = |slot: u32, category: u8, name: &str| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: name.to_owned(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let make_weapon = |id: u32, kind: u8| {
        let mut bytes_1c = [0_u8; 8];
        bytes_1c[2] = kind;
        Weapon {
            id,
            parent: 0,
            name: String::new(),
            floats_00: [0.0; 5],
            bytes_14: [0; 4],
            float_18: 0.0,
            bytes_1c,
            words_84: vec![0; 20],
        }
    };
    let items = [
        make_item(1800, 5, "Axe_bright.grn"),
        make_item(2200, 6, "seraphim_armor.grn"),
        make_item(2201, 6, "TYPE_ARMOR_SERA_UP.GRN"),
        make_item(2202, 6, "TYPE_ARMOR_SERA_LO.grn"),
        make_item(2203, 6, "TYPE_ARMOR_SERA_NO_EXT"),
    ];
    let weapons = [
        make_weapon(1800, 1),
        make_weapon(2200, 0),
        make_weapon(2201, 0),
        make_weapon(2202, 0),
        make_weapon(2203, 0),
    ];
    let templates = Templates::new(&[named_template(1800, -1)], &weapons);
    let type_names = [
        TypeName {
            kind: 1800,
            name: "TYPE_WEAPON_GARDE_AXE".to_owned(),
        },
        TypeName {
            kind: 2200,
            name: "TYPE_ARMOR_SERA_PLATE".to_owned(),
        },
    ];
    let catalogue = Catalogue::new(&items, &weapons, &[], &templates).with_type_names(&type_names);
    let rules = Rules::default();
    let values = ItemValues {
        damage: [[10.0, 12.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        ..ItemValues::default()
    };
    let words = ["Gen_st_ph_Schwert", "Gen_st_ph_Axt", "Gen_st_ph_Axt1"];
    // `type_names` maps `1800` (`Axe_bright.grn`) to `TYPE_WEAPON_GARDE_AXE` -> `Axt` not `Schwert`.
    assert_eq!(
        made_name(
            (&rules, &catalogue, &templates),
            (1800, values, false),
            &words
        )
        .as_deref(),
        Some("Gen_st_ph_Axt")
    );
    // `type_names` maps unclassed `2200` to `TYPE_ARMOR_SERA_PLATE` -> Seraphim bit `0x1`.
    assert_eq!(catalogue.made_classes(2200, 0), 0x1);
    // Absent from `type_names`: `.GRN` and `.grn` keep `item.name`, else `"Bad_Item"` -> all classes.
    assert_eq!(catalogue.made_classes(2201, 0), 0x1);
    assert_eq!(catalogue.made_classes(2202, 0), 0x1);
    assert_eq!(catalogue.made_classes(2203, 0), crate::equipment::CLASSES);

    // `names::bonuses` delegates to `quality::kind_of`: 869 (kind 8) adds 1, 809 (kind 2) adds 0,
    // 801 (kind 0) and 805 (kind 1) weigh >= 1.
    let with_effect = |effect: u32| {
        let mut v = values;
        v.bonuses[0] = crate::fight::Bonus {
            condition: 0,
            effect,
            value: 10,
        };
        made_name((&rules, &catalogue, &templates), (1800, v, false), &words)
    };
    assert_eq!(with_effect(869).as_deref(), Some("Gen_st_ph_Axt1"));
    assert_eq!(with_effect(809).as_deref(), Some("Gen_st_ph_Axt"));
    assert_eq!(with_effect(801).as_deref(), Some("Gen_st_ph_Axt1"));
    assert_eq!(with_effect(805).as_deref(), Some("Gen_st_ph_Axt1"));
}

#[test]
fn heroes_class_runs_set_drop_and_set_22_before_guard() {
    let rules = Rules::default();
    let templates = Templates::default();
    let bare = Record {
        limits: None,
        ..record(0, [1, 1], [0, 0, 0])
    };
    let catalogue = catalogue(&[(DAGGER, 5, bare), (5137, 9, bare), (5171, 9, bare)]);
    let base = death(dead(HEROES, 5, Rank::Common), 5);
    // 1. Empty `scripted` + `potions = false` drops nothing.
    let (empty, _) = drops_with_random_runes(
        &base,
        (&rules, &catalogue, &templates),
        &[],
        &mut LastJewel::default(),
        &mut script(&[]),
    );
    assert!(empty.is_empty());
    // 2. `SetDrop` drops even when `dead.class == HEROES`.
    let (scripted_made, _) = drops_with_random_runes(
        &base,
        (&rules, &catalogue, &templates),
        &[(DAGGER, 100)],
        &mut LastJewel::default(),
        &mut script(&[0]),
    );
    assert_eq!(scripted_made.len(), 1);
    assert_eq!(scripted_made[0].dropped.item, DAGGER);
    // 3. Set 22 potion (`potions = true`, roll 9 -> hits 1-in-10, roll 0 -> 5137) drops for HEROES.
    let mut with_potions = base.clone();
    with_potions.kill.potions = true;
    let (potion_made, _) = drops_with_random_runes(
        &with_potions,
        (&rules, &catalogue, &templates),
        &[],
        &mut LastJewel::default(),
        &mut script(&[9, 0]),
    );
    assert_eq!(potion_made.len(), 1);
    assert_eq!(potion_made[0].dropped.item, 5137);
    // 4. Alchemy with exact `chance = 1000` runs exactly one forced pass (`while p > 0`).
    let rules_1000 = Rules {
        chance: 1000.0,
        ..Rules::default()
    };
    let mut with_alchemy = base;
    with_alchemy.kill.alchemy = Some((10.0, [0.0, 1.0, 100.0]));
    let (alchemy_made, _) = drops_with_random_runes(
        &with_alchemy,
        (&rules_1000, &catalogue, &templates),
        &[],
        &mut LastJewel::default(),
        &mut script(&[0, 0]),
    );
    assert_eq!(alchemy_made.len(), 1);
    assert_eq!(alchemy_made[0].dropped.item, 5171);
}

#[test]
fn anducar_and_anducar_demon_use_killer_creature_and_level() {
    let rules = Rules::default();
    // 1. Anducar (set 33 in `CLASS_SETS`): non-hero follower killer (type 76) draws `R(1, 9)`.
    let mut cat = catalogue(&[
        (CLASS_ITEMS[0], 6, record(ANY, [1, 1], [0, 0, 0])),
        (CLASS_ITEMS[3], 6, record(ANY, [1, 1], [0, 0, 0])),
    ]);
    cat.sets = vec![vec![DAGGER]; 65];
    let templates = Templates::default();
    let mut d = death(dead(3, 20, Rank::Boss), 50);
    d.hero.creature = 1; // Local hero is Seraphim (`CLASS_ITEMS[0] = 7921`).
    d.kill.by_player = false;
    d.kill.killer = Some((76, 10)); // Follower creature type 76, level 10.
    let mut last = LastJewel::default();
    let mut dropping = Dropping {
        death: &d,
        rules: &rules,
        catalogue: &cat,
        templates: &templates,
        last: &mut last,
    };
    // `r = 1 + 32 = 33` (in `33..=38`), then follower draws `R(1, 9)` -> `1 + 3 = 4` (`CLASS_ITEMS[3]`).
    let mut dice = script(&[32, 3]);
    let got = dropping.anducar(&mut dice);
    assert!(dice.0.is_empty(), "{:?}", dice.0);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].item, CLASS_ITEMS[3]);

    // 2. Anducar's demon: uses killer's class (0 for follower 76) and killer's level (10, not hero 50).
    let glad_only = 0x2_u32; // Gladiator bit only (Seraphim `class = 1` would reject it!).
    let unique_low = 7001_u32;
    let unique_high = 7002_u32;
    let mut dcat = catalogue(&[
        (DAGGER, 5, record(glad_only, [1, 1], [1, 0, 0])),
        (
            unique_low,
            5,
            Record {
                flags: UNIQUE,
                levels: [10, 10],
                ..record(0, [10, 10], [1, 0, 15])
            },
        ),
        (
            unique_high,
            5,
            Record {
                flags: UNIQUE,
                levels: [15, 15],
                ..record(0, [15, 15], [1, 0, 15])
            },
        ),
        (TREASURE_GOLD, 14, record(0, [1, 1], [0, 0, 0])),
    ]);
    dcat.lists.insert(5, vec![DAGGER]);
    dcat.uniques.insert(1, vec![unique_low, unique_high]);
    let mut dagger_tpl = dagger_template();
    dagger_tpl.words[38] = 1;
    let dtemplates = Templates::new(&[dagger_tpl], &[]);
    // Verify follower killer (76, level 10) filters uniques by level <= 10 (never picks 7002)
    // and chooses `DAGGER` (Gladiator-only) because `killer_class == 0` (unlike local hero 1).
    let mut saw_low = false;
    let mut rng = Rng::of(11, 22, 33);
    for _ in 0..150 {
        let mut last = LastJewel::default();
        let mut drop_ctx = Dropping {
            death: &d,
            rules: &rules,
            catalogue: &dcat,
            templates: &dtemplates,
            last: &mut last,
        };
        let made = drop_ctx.anducar_demon(&mut rng);
        assert!(
            made.iter().all(|t| t.dropped.item != unique_high),
            "unique above killer level 10 must never drop"
        );
        if made.iter().any(|t| t.dropped.item == unique_low) {
            saw_low = true;
            break;
        }
    }
    assert!(
        saw_low,
        "follower kill should drop unique at killer level 10"
    );
    // When local hero (Seraphim `1`, level `50`) kills Anducar's demon (`killer = None`),
    // `unique_high` (level 15 <= 50) CAN drop when `between(0, 1) == 1` picks `class = 0`.
    let mut hero_d = d.clone();
    hero_d.kill.by_player = true;
    hero_d.kill.killer = None;
    let mut saw_high = false;
    for _ in 0..200 {
        let mut last = LastJewel::default();
        let mut drop_ctx = Dropping {
            death: &hero_d,
            rules: &rules,
            catalogue: &dcat,
            templates: &dtemplates,
            last: &mut last,
        };
        if drop_ctx
            .anducar_demon(&mut rng)
            .iter()
            .any(|t| t.dropped.item == unique_high)
        {
            saw_high = true;
            break;
        }
    }
    assert!(
        saw_high,
        "hero level 50 kill should be able to drop level-15 unique"
    );

    // 3. Deterministic check on Anducar's demon: `between(0, 1) == 0` picks `killer_class`
    // (Gladiator `2`), excluding Seraphim-only items, and filters out `7911..=7930` and set pieces.
    struct ZeroDice;
    impl Dice for ZeroDice {
        fn below(&mut self, _: u32) -> u32 {
            0
        }
    }
    let (sera_item, glad_item) = (1701_u32, 1702_u32);
    let (u_sera, u_excluded, u_set, u_glad) = (7010_u32, 7915_u32, 7011_u32, 7012_u32);
    let mut det_cat = catalogue(&[
        (sera_item, 5, record(0x1, [1, 1], [10, 0, 0])),
        (glad_item, 5, record(0x2, [1, 1], [11, 0, 0])),
        (
            u_sera,
            5,
            Record {
                flags: UNIQUE,
                levels: [1, 1],
                ..record(0, [1, 1], [10, 0, 15])
            },
        ),
        (
            u_excluded,
            5,
            Record {
                flags: UNIQUE,
                levels: [1, 1],
                ..record(0, [1, 1], [11, 0, 15])
            },
        ),
        (
            u_set,
            5,
            Record {
                flags: UNIQUE,
                levels: [1, 1],
                set: true,
                ..record(0, [1, 1], [11, 0, 15])
            },
        ),
        (
            u_glad,
            5,
            Record {
                flags: UNIQUE,
                levels: [1, 1],
                ..record(0, [1, 1], [11, 0, 15])
            },
        ),
        (TREASURE_GOLD, 14, record(0, [1, 1], [0, 0, 0])),
    ]);
    det_cat.lists.insert(5, vec![sera_item, glad_item]);
    det_cat.uniques.insert(10, vec![u_sera]);
    det_cat.uniques.insert(11, vec![u_excluded, u_set, u_glad]);
    let mut t_sera = dagger_template();
    t_sera.words[0] = sera_item;
    t_sera.words[38] = 10;
    let mut t_glad = dagger_template();
    t_glad.words[0] = glad_item;
    t_glad.words[38] = 11;
    let det_templates = Templates::new(&[t_sera, t_glad], &[]);
    let mut glad_d = d;
    glad_d.kill.killer = Some((2, 50)); // Gladiator, level 50.
    let mut last = LastJewel::default();
    let mut det_drop = Dropping {
        death: &glad_d,
        rules: &rules,
        catalogue: &det_cat,
        templates: &det_templates,
        last: &mut last,
    };
    let det_made = det_drop.anducar_demon(&mut ZeroDice);
    assert!(det_made.iter().any(|t| t.dropped.item == u_glad));
    assert!(
        det_made
            .iter()
            .all(|t| !matches!(t.dropped.item, 7010 | 7915 | 7011))
    );
}

#[test]
fn forced_checks_bounds_category_word_38_and_flag_0x40_retries() {
    let rules = Rules::default();
    let word38_neg = 4001_u32;
    let flagged = 4002_u32;
    let zero_cat = 4003_u32;
    let out_of_bounds = 8192_u32;
    let mut cat = catalogue(&[
        (DAGGER, 5, record(ANY, [1, 1], [0, 0, 0])),
        (word38_neg, 5, record(ANY, [1, 1], [-1, 0, 0])),
        (flagged, 5, record(EXCLUDED, [1, 1], [0, 0, 0])),
        (zero_cat, 0, record(ANY, [1, 1], [0, 0, 0])),
        (0x1FFF, 5, record(ANY, [1, 1], [0, 0, 0])),
    ]);
    cat.categories.insert(out_of_bounds, 5);
    let templates = Templates::default();
    // `worth = 160` -> `compound(b)` computes `floor(b * sqrt(40*160)/40) = b * 2`.
    let mut d = death(dead(3, 10, Rank::Common), 10);
    d.dead.worth = 160;
    let mut last = LastJewel::default();
    let mut dropping = Dropping {
        death: &d,
        rules: &rules,
        catalogue: &cat,
        templates: &templates,
        last: &mut last,
    };

    // 1. Category 0, absent from catalogue, and id > 0x1FFF all become dagger 1712 on try 1,
    // while `0x1FFF` itself is still in bounds.
    for bad in [zero_cat, 4999, out_of_bounds] {
        let (mut bonus, mut misses) = (10, 0);
        let got = dropping
            .forced(bad, &mut bonus, &mut misses, &mut script(&[]))
            .expect("replaced with dagger 1712");
        assert_eq!((got.item, bonus, misses), (DAGGER, 20, 0), "{bad}");
    }
    let (mut bonus, mut misses) = (10, 0);
    let max_valid = dropping
        .forced(0x1FFF, &mut bonus, &mut misses, &mut script(&[]))
        .expect("0x1FFF stays valid");
    assert_eq!((max_valid.item, bonus, misses), (0x1FFF, 20, 0));

    // 2. Template word 38 == -1 retries all 6 tries compounding bonus and returns `None`.
    let (mut bonus, mut misses) = (10, 0);
    assert!(
        dropping
            .forced(word38_neg, &mut bonus, &mut misses, &mut script(&[]))
            .is_none()
    );
    assert_eq!((bonus, misses), (10 << 6, 0));

    // 3. Flag 0x40 compounds 6 times on pass 1 (5 retries + make on try 6), then 1 time on pass 2.
    let (mut bonus, mut misses) = (10, 0);
    let pass1 = dropping
        .forced(flagged, &mut bonus, &mut misses, &mut script(&[]))
        .expect("made on try 6 once 5 misses spent");
    assert_eq!((pass1.item, bonus, misses), (flagged, 10 << 6, 5));
    let pass2 = dropping
        .forced(flagged, &mut bonus, &mut misses, &mut script(&[]))
        .expect("made on try 1 on pass 2");
    assert_eq!((pass2.item, bonus, misses), (flagged, 10 << 7, 5));

    // 4. `forced_call` with exact `chance = 1000` runs one pass (`while p > 0`), not two.
    let rules_1000 = Rules {
        chance: 1000.0,
        ..Rules::default()
    };
    let once = forced(
        &d,
        (&rules_1000, &cat, &templates),
        DAGGER,
        &mut LastJewel::default(),
        &mut script(&[]),
    );
    assert_eq!(once.len(), 1);
}

#[test]
fn flight_dropped_starts_at_ground_plus_60() {
    let mut dice = script(&[10, 10, 6, 6, 6]);
    let mut flight = Flight::dropped([12.0, 34.0, 80.0], &mut dice);
    assert_eq!(flight.at, [12.0, 34.0, 140.0]);
    flight.step(0.016, |_, _| 80.0, |_, _| true);
    assert!(!flight.resting);
    assert!(flight.at[2] > 140.0, "at={:?}", flight.at);
}

#[test]
fn min_level_factor_and_effective_level_apply_to_catalogue_set_piece_and_quality_pass() {
    use opensacred_data::tables::{
        Balance, BalanceList, BalanceValue, BalanceVariable, Item, Weapon, WeaponModifier,
    };

    let balance_with = |min_factor: f32, gold_lev: f32, gold_sq: f32| {
        let mut balance = Balance::default();
        balance.variables.push(BalanceVariable {
            name: "MinLevelFactor".into(),
            offset: 0,
            value: BalanceValue::F32(min_factor),
        });
        balance.variables.push(BalanceVariable {
            name: "GoldXLev".into(),
            offset: 0,
            value: BalanceValue::F32(gold_lev),
        });
        balance.variables.push(BalanceVariable {
            name: "GoldX2Lev".into(),
            offset: 0,
            value: BalanceValue::F32(gold_sq),
        });
        balance.variables.push(BalanceVariable {
            name: "SlotFeasibility".into(),
            offset: 0,
            value: BalanceValue::I32(0),
        });
        balance.item_families.push(BalanceList {
            key: 0,
            records: vec![[u32::MAX, u32::MAX, 2], [801, 801, 100]],
        });
        // Norm for effect 801 (index 1): `f3 = 500.0`, `f5 = 1.0` so quality bonus scales linearly
        // with `making.level`.
        balance.effect_norms = (0..74u8)
            .map(|slot| opensacred_data::tables::EffectNorm {
                slot,
                values: [0.0, 0.0, 500.0, 0.0, 1.0, 1.0],
            })
            .collect();
        balance
    };

    let bal_default = balance_with(0.8, 300.0, 0.6);
    let bal_half = balance_with(0.5, 600.0, 1.2);
    let bal_zero = balance_with(0.0, 300.0, 0.6);
    let bal_neg = balance_with(-0.5, 300.0, 0.6);

    let rules_default = Rules::of(Some(&bal_default));
    let rules_half = Rules::of(Some(&bal_half));
    assert_eq!(rules_default.min_level_factor(), 0.8);
    assert_eq!(rules_half.min_level_factor(), 0.5);
    assert_eq!(Rules::of(Some(&bal_zero)).min_level_factor(), 0.8);
    assert_eq!(Rules::of(Some(&bal_neg)).min_level_factor(), 0.8);
    assert_eq!(rules_half.trade_caps().by_level, 600.0);
    assert!((rules_half.trade_caps().by_square - f64::from(1.2_f32)).abs() < 1e-9);

    // 1. `Catalogue::new` uses `templates.min_level_factor()` for `record.levels[0]`.
    let item_rec = Item {
        slot: 1712,
        kind: 2,
        class: 0,
        subclass: 0,
        name: "SWORD.GRN".into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, 5 << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let mut words_84 = vec![0_u16; 65];
    words_84[12] = 50; // damage[0][0] = 50
    words_84[16] = 50; // damage[0][1] = 50 -> D = 50, at scale 50 -> T = 100 -> own = 30
    let weapon_rec = Weapon {
        id: 1712,
        parent: 0,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84,
    };
    let mut tpl_words = vec![0_u32; 53];
    tpl_words[0] = 1712;
    tpl_words[5] = 1;
    tpl_words[6] = 50;
    tpl_words[8..11].copy_from_slice(&[100, 100, 100]);
    tpl_words[38] = 0;
    tpl_words[39] = 40;
    let tpl_floored = WeaponModifier {
        id: 0,
        words: tpl_words.clone(),
        entries: Vec::new(),
    };
    let mut tpl_plain_words = tpl_words;
    tpl_plain_words[39] = 0;
    let tpl_plain = WeaponModifier {
        id: 1,
        words: tpl_plain_words,
        entries: Vec::new(),
    };
    let templates_default = Templates::new(
        std::slice::from_ref(&tpl_floored),
        std::slice::from_ref(&weapon_rec),
    )
    .with_balance(Some(&bal_default));
    let templates_half = Templates::new(&[tpl_floored], std::slice::from_ref(&weapon_rec))
        .with_balance(Some(&bal_half));
    let templates_plain = Templates::new(&[tpl_plain], std::slice::from_ref(&weapon_rec))
        .with_balance(Some(&bal_default));

    let cat_default = Catalogue::new(
        std::slice::from_ref(&item_rec),
        std::slice::from_ref(&weapon_rec),
        &[],
        &templates_default,
    );
    let cat_half = Catalogue::new(&[item_rec], &[weapon_rec], &[], &templates_half);
    assert_eq!(cat_default.records[&1712].levels, [22, 30]);
    assert_eq!(cat_half.records[&1712].levels, [11, 30]);

    // 2. `Dropping::set_piece` compares `own * min_level_factor < hero.level`:
    // With `own = 20`, `hero.level = 15`: 0.8 gives `16 >= 15` (None), 0.5 gives `10 < 15` (Some).
    let mut set_cat = catalogue(&[(
        4001,
        6,
        Record {
            set: true,
            ..record(ANY, [10, 20], [0, 0, 0])
        },
    )]);
    set_cat.sets = vec![vec![4001]];
    let mut set_tpl = dagger_template();
    set_tpl.words[0] = 4001;
    let set_templates = Templates::new(&[set_tpl], &[]);
    let d = death(dead(3, 15, Rank::Common), 15);
    let mut last_a = LastJewel::default();
    let drop_default = Dropping {
        death: &d,
        rules: &rules_default,
        catalogue: &set_cat,
        templates: &set_templates,
        last: &mut last_a,
    };
    assert_eq!(drop_default.set_piece(&mut script(&[0])), None);
    let d_eq = death(dead(3, 16, Rank::Common), 16);
    let mut last_eq = LastJewel::default();
    let drop_eq = Dropping {
        death: &d_eq,
        rules: &rules_default,
        catalogue: &set_cat,
        templates: &set_templates,
        last: &mut last_eq,
    };
    assert_eq!(drop_eq.set_piece(&mut script(&[0])), None);
    let mut last_b = LastJewel::default();
    let drop_half = Dropping {
        death: &d,
        rules: &rules_half,
        catalogue: &set_cat,
        templates: &set_templates,
        last: &mut last_b,
    };
    assert_eq!(drop_half.set_piece(&mut script(&[0])), Some(4001));

    // 3. `drops::socket` (via `contained`) and `make_with_quality` pass `effective_level`:
    // `words[39] = 40` at level 10 produces larger quality bonuses than `words[39] = 0` at 10,
    // and level 300 clamps to 270 (matching level 270 identically).
    let floored_drop = contained(
        (&cat_default, &templates_default),
        (rules_default.sockets(), Difficulty::Bronze),
        (1712, 10, 6),
        &mut Rng::of(7, 11, 13),
    )
    .unwrap();
    let plain_drop = contained(
        (&cat_default, &templates_plain),
        (rules_default.sockets(), Difficulty::Bronze),
        (1712, 10, 6),
        &mut Rng::of(7, 11, 13),
    )
    .unwrap();
    let sum_bonuses =
        |v: &ItemValues| -> i32 { v.bonuses.iter().map(|b| i32::from(b.value)).sum() };
    assert!(
        sum_bonuses(&floored_drop.values.unwrap()) > sum_bonuses(&plain_drop.values.unwrap()),
        "word-39 floor must raise quality pass level in drops::socket"
    );
    let at_270 = contained(
        (&cat_default, &templates_plain),
        (rules_default.sockets(), Difficulty::Bronze),
        (1712, 270, 6),
        &mut Rng::of(7, 11, 13),
    )
    .unwrap();
    let at_300 = contained(
        (&cat_default, &templates_plain),
        (rules_default.sockets(), Difficulty::Bronze),
        (1712, 300, 6),
        &mut Rng::of(7, 11, 13),
    )
    .unwrap();
    assert_eq!(at_300.values, at_270.values);

    let mq_floored = make_with_quality(
        (&templates_default, rules_default.sockets()),
        (1712, 5, Some(1)),
        (10, Difficulty::Bronze, 6),
        &mut Rng::of(7, 11, 13),
    )
    .unwrap();
    let mq_plain = make_with_quality(
        (&templates_plain, rules_default.sockets()),
        (1712, 5, Some(1)),
        (10, Difficulty::Bronze, 6),
        &mut Rng::of(7, 11, 13),
    )
    .unwrap();
    assert!(sum_bonuses(&mq_floored) > sum_bonuses(&mq_plain));
    let mq_270 = make_with_quality(
        (&templates_plain, rules_default.sockets()),
        (1712, 5, Some(1)),
        (270, Difficulty::Bronze, 6),
        &mut Rng::of(7, 11, 13),
    )
    .unwrap();
    let mq_300 = make_with_quality(
        (&templates_plain, rules_default.sockets()),
        (1712, 5, Some(1)),
        (300, Difficulty::Bronze, 6),
        &mut Rng::of(7, 11, 13),
    )
    .unwrap();
    assert_eq!(mq_300, mq_270);
}

#[test]
fn flight_non_turning_bounces_off_unwalkable_cells_and_treasure_throws_wide() {
    // 1. Non-turning flights (`Flight::flung`, `Flight::disarmed`) test `walkable(nx, ny)`:
    // when blocked, position stays on the walkable side and horizontal velocity reverses.
    let mut flung = Flight::flung(0.0, 0.0, &mut script(&[200, 150, 15, 15, 15]));
    assert_eq!(flung.velocity, [1000.0, 500.0, 150.0]);
    flung.step(0.1, |_, _| 0.0, |x, _| x < 5.0);
    assert_eq!(flung.at[0], 0.0);
    assert_eq!(flung.at[1], 0.0);
    assert!((flung.velocity[0] - (-990.0)).abs() < 1e-3);
    assert!((flung.velocity[1] - (-495.0)).abs() < 1e-3);
    // Next step in the reversed direction is walkable and advances cleanly.
    flung.step(0.1, |_, _| 0.0, |x, _| x < 5.0);
    assert!((flung.at[0] - (-9.9)).abs() < 1e-3);
    assert!((flung.at[1] - (-4.95)).abs() < 1e-3);
    assert!(flung.velocity[0] < -900.0);

    let mut disarmed = Flight::disarmed([0.0, 0.0, 50.0], &mut script(&[200, 100, 15, 15, 15]));
    assert!(!disarmed.turns);
    assert!(disarmed.velocity[0] > 0.0);
    let vx0 = disarmed.velocity[0];
    let vy0 = disarmed.velocity[1];
    disarmed.step(0.1, |_, _| 0.0, |_, _| false);
    assert_eq!(disarmed.at[0], 0.0);
    assert_eq!(disarmed.at[1], 0.0);
    assert!((disarmed.velocity[0] - (-vx0 * (1.0 - DRAG * 0.1))).abs() < 1e-3);
    assert!((disarmed.velocity[1] - (-vy0 * (1.0 - DRAG * 0.1))).abs() < 1e-3);

    // 2. `Flight::treasure` draws `10 * R(-150, 150)` (`[-1500, 1500]`), rises at `RISES`,
    // spins at `R(-6, 6)`, and keeps `turns == true`.
    let max_t = Flight::treasure(10.0, 20.0, &mut script(&[300, 0, 12, 6, 0]));
    assert_eq!(max_t.at, [10.0, 20.0, 0.0]);
    assert_eq!(max_t.velocity, [1500.0, -1500.0, RISES]);
    assert_eq!(max_t.spin, [6.0, 0.0, -6.0]);
    assert!(max_t.turns && !max_t.resting && max_t.arc.is_none());

    // 3. `Dropping::treasure` flags the 2 keyed items `treasure: true` and the 8 gold
    // piles `treasure: false`.
    let rules = Rules::default();
    let templates = Templates::default();
    let mut cat = catalogue(&[
        (DAGGER, 5, record(ANY, [1, 1], [0, 0, 0])),
        (TREASURE_GOLD, 14, record(0, [1, 1], [0, 0, 0])),
    ]);
    for c in TREASURE_CATEGORIES {
        cat.lists.insert(c, vec![DAGGER]);
    }
    let d = death(dead(3, 10, Rank::Boss), 10);
    let mut last = LastJewel::default();
    let mut dropping = Dropping {
        death: &d,
        rules: &rules,
        catalogue: &cat,
        templates: &templates,
        last: &mut last,
    };
    let made = dropping.treasure([2000, 12, 14, 2], &mut Rng::of(5, 7, 11));
    let keyed: Vec<_> = made
        .iter()
        .filter(|t| t.dropped.kind != Kind::Gold)
        .collect();
    let gold: Vec<_> = made
        .iter()
        .filter(|t| t.dropped.kind == Kind::Gold)
        .collect();
    assert_eq!(keyed.len(), 2);
    assert!(keyed.iter().all(|t| t.treasure));
    assert_eq!(gold.len(), 8);
    assert!(gold.iter().all(|t| !t.treasure));
}

#[test]
fn catalogue_element_stone_predicate_and_collects_follow_0x428680() {
    use opensacred_data::tables::{Item, Weapon};
    let make_item = |slot: u32, flag_hi: u32, w14_2: u32, w58_2: u32| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: "STONE.GRN".into(),
        texture: 0,
        sprite: 0,
        byte_03: u8::try_from((flag_hi >> 24) & 0xFF).unwrap(),
        words_08: [0; 2],
        words_14: [0, 0, w14_2, 0, 0, 0, 12 << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0, 0, w58_2, 0, 0, 0, 0, 0, 0, 0],
    };
    let derived = Weapon {
        id: 9500,
        parent: 9001,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84: vec![0; 20],
    };
    let items = [
        make_item(9001, 0x0100_0000, 1, 0),
        make_item(9002, 0x0100_0000, 0, 0x0000_0100),
        make_item(9003, 0x0100_0000, 0, 0xFF00_00FF),
        make_item(9004, 0, 1, 0x00FF_FF00),
    ];
    let templates = Templates::default();
    let cat = Catalogue::new(&items, &[derived], &[], &templates);
    assert!(cat.is_element_stone(9001));
    assert!(cat.is_element_stone(9002));
    assert!(cat.is_element_stone(9500)); // derived from 9001
    assert!(!cat.is_element_stone(9003));
    assert!(!cat.is_element_stone(9004));

    // `collects` accepts any item with `element_stone == true` across all collect modes.
    for mode in [0, 1, 2, 3, 4] {
        assert!(collects(
            mode,
            (9001, 12, true),
            (0, [0; fight::SOCKETS]),
            1
        ));
    }
    assert!(!collects(2, (9001, 12, false), (0, [0; fight::SOCKETS]), 1));
}

#[test]
fn drops_with_random_runes_handles_doll_anducar_and_anducar_demon_boss_specials() {
    let mut rules = Rules {
        throws: 0,
        boss: [0, 0],
        ..Rules::default()
    };
    rules.bosses = vec![
        Boss {
            creature: 136,
            bonus: 0,
            more: None,
            treasure: None,
            special: Some(BossSpecial::Doll),
        },
        Boss {
            creature: 182,
            bonus: 0,
            more: None,
            treasure: None,
            special: Some(BossSpecial::Anducar),
        },
        Boss {
            creature: 183,
            bonus: 0,
            more: None,
            treasure: None,
            special: Some(BossSpecial::AnducarDemon),
        },
    ];
    let mut cat = catalogue(&[
        (DOLL, 15, record(0, [1, 1], [0, 0, 0])),
        (DAGGER, 5, record(ANY, [1, 1], [0, 0, 0])),
        (TREASURE_GOLD, 14, record(0, [1, 1], [0, 0, 0])),
    ]);
    cat.sets = vec![vec![DAGGER]; 65];
    for c in TREASURE_CATEGORIES {
        cat.lists.insert(c, vec![DAGGER]);
    }
    let templates = Templates::default();

    // 1. `BossSpecial::Doll`: drops `DOLL` iff `between(0, 25, dice) == 0 && !death.doll`.
    let doll_death = |creature: u32, has_doll: bool| {
        let mut d = death(dead(3, 1, Rank::Boss), 50);
        d.dead.creature = creature;
        d.doll = has_doll;
        d
    };
    let (got_doll, _) = drops_with_random_runes(
        &doll_death(136, false),
        (&rules, &cat, &templates),
        &[],
        &mut LastJewel::default(),
        &mut script(&[0]),
    );
    assert_eq!(got_doll.len(), 1);
    assert_eq!(got_doll[0].dropped.item, DOLL);
    assert!(!got_doll[0].treasure);

    let (missed_roll, _) = drops_with_random_runes(
        &doll_death(136, false),
        (&rules, &cat, &templates),
        &[],
        &mut LastJewel::default(),
        &mut script(&[1]),
    );
    assert!(missed_roll.is_empty());

    let (already_exists, _) = drops_with_random_runes(
        &doll_death(136, true),
        (&rules, &cat, &templates),
        &[],
        &mut LastJewel::default(),
        &mut script(&[0]),
    );
    assert!(already_exists.is_empty());

    // 2. `BossSpecial::Anducar`: drops Anducar's set item (`treasure: false`).
    let (anducar_made, _) = drops_with_random_runes(
        &doll_death(182, false),
        (&rules, &cat, &templates),
        &[],
        &mut LastJewel::default(),
        &mut script(&[0, 0]),
    );
    assert_eq!(anducar_made.len(), 1);
    assert_eq!(anducar_made[0].dropped.item, DAGGER);
    assert!(!anducar_made[0].treasure);

    // 3. `BossSpecial::AnducarDemon`: drops treasure gold (`treasure: false`) and keyed items
    // (`treasure: true`).
    let (demon_made, _) = drops_with_random_runes(
        &doll_death(183, false),
        (&rules, &cat, &templates),
        &[],
        &mut LastJewel::default(),
        &mut Rng::of(5, 7, 11),
    );
    assert!(demon_made.iter().any(|t| t.treasure));
    assert!(
        demon_made
            .iter()
            .any(|t| !t.treasure && t.dropped.item == TREASURE_GOLD)
    );
}

#[test]
fn catalogue_choose_compares_template_word_40_unsigned() {
    use opensacred_data::tables::{Item, Weapon, WeaponModifier};
    let make_item = |slot: u32| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: "SWORD.GRN".into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, 5 << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let make_weapon = |id: u32| Weapon {
        id,
        parent: 0,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84: vec![0; 20],
    };
    let make_tpl = |id: u32, w40: u32| {
        let mut words = vec![0_u32; 53];
        words[0] = id;
        words[5] = 1;
        words[40] = w40;
        WeaponModifier {
            id: 0,
            words,
            entries: Vec::new(),
        }
    };
    let items = [make_item(1712), make_item(1713), make_item(1714)];
    let weapons = [make_weapon(1712), make_weapon(1713), make_weapon(1714)];
    let templates = Templates::new(
        &[
            make_tpl(1712, u32::MAX),
            make_tpl(1713, 0x8000_0000),
            make_tpl(1714, 14),
        ],
        &weapons,
    );
    assert_eq!(templates.looked_up(1712), Some([0, 0, i64::from(u32::MAX)]));
    assert_eq!(
        templates.looked_up(1713),
        Some([0, 0, i64::from(0x8000_0000_u32)])
    );
    let cat = Catalogue::new(&items, &weapons, &[], &templates);
    let wanted = Wanted {
        category: 5,
        level: 20,
        class: 0,
        loose: true,
        quality: 14,
        kind: None,
    };
    // Only `1714` (word 40 == 14 <= 14) passes; `u32::MAX` and `0x8000_0000` are rejected unsigned.
    assert_eq!(
        cat.choose(wanted, &Hero::default(), &mut Rng::of(1, 2, 3)),
        Some(1714)
    );
}

#[test]
fn rules_drop_all_reads_balance_and_rolls_below_threshold() {
    use opensacred_data::tables::{Balance, BalanceValue, BalanceVariable};

    // Shipped default `DropAll = 0` never triggers even when `R(0, 1000)` returns 0.
    let default_rules = Rules::default();
    assert!(!default_rules.drop_all(&mut script(&[0])));

    let with_drop_all = |value: i32| {
        let mut balance = Balance::default();
        balance.variables.push(BalanceVariable {
            name: "DropAll".into(),
            offset: 0,
            value: BalanceValue::I32(value),
        });
        Rules::of(Some(&balance))
    };

    let half = with_drop_all(500);
    assert!(half.drop_all(&mut script(&[499])));
    assert!(!half.drop_all(&mut script(&[500])));
    assert!(!half.drop_all(&mut script(&[1000])));

    let thousand = with_drop_all(1000);
    assert!(thousand.drop_all(&mut script(&[999])));
    assert!(!thousand.drop_all(&mut script(&[1000])));

    let always = with_drop_all(1001);
    assert!(always.drop_all(&mut script(&[1000])));
}

#[test]
fn catalogue_keeps_all_non_zero_pieces_of_an_eleven_item_set() {
    let pieces: Vec<u32> = (4001..=4011).collect();
    let mut items = pieces.clone();
    items.push(0);
    let weapons: Vec<Weapon> = pieces.iter().map(|&id| weapon(id, 0)).collect();
    let set = ItemSet {
        slot: 66,
        items,
        hash: 0x8000_2345,
        bytes: [5, 66, 0, 0],
    };
    let templates = Templates::new(&[], &weapons);
    let catalogue = Catalogue::new(&[], &weapons, &[set], &templates);
    assert_eq!(catalogue.sets, vec![pieces.clone()]);
    for &piece in &pieces {
        assert!(catalogue.set_piece(piece), "piece {piece} must be marked");
    }
    assert!(!catalogue.set_piece(0));
}

#[test]
fn catalogue_is_empty_and_is_usable_rune_enforce_all_gates() {
    assert!(Catalogue::default().is_empty());

    let mut cat = catalogue(&[
        (
            5767,
            RUNES,
            Record {
                flags: 0x0040_0000,
                ..Record::default()
            },
        ),
        (
            5768,
            RUNES,
            Record {
                flags: 0x0040_0000,
                limits: Some([0, 0, 0]),
                ..Record::default()
            },
        ),
        (
            5769,
            RUNES,
            Record {
                flags: 0x0040_0000,
                limits: Some([-1, 0, 0]),
                ..Record::default()
            },
        ),
        (
            5776,
            RUNES,
            Record {
                flags: EXCLUDED,
                ..Record::default()
            },
        ),
        (
            5383,
            RUNES,
            Record {
                flags: 0x0000_0004,
                ..Record::default()
            },
        ),
        (
            1729,
            5,
            Record {
                flags: 0x0000_0001,
                ..Record::default()
            },
        ),
    ]);
    // 5622 is a category-28 rune with +0x6A != 0 but no Weapon.pak record.
    cat.slots.insert(5622, 5622);
    cat.categories.insert(5622, RUNES);
    for id in [5767, 5768, 5769, 5776, 5622, 1729] {
        cat.readable.insert(id);
    }

    assert!(!cat.is_empty());
    // Valid rune without template and valid rune with template word 38 != -1.
    assert!(cat.is_usable_rune(5767));
    assert!(cat.is_usable_rune(5768));
    // Rejected: wpmod word 38 == -1.
    assert!(!cat.is_usable_rune(5769));
    // Rejected: Weapon.pak EXCLUDED (0x40) bit set.
    assert!(!cat.is_usable_rune(5776));
    // Rejected: +0x6A == 0 (not in readable).
    assert!(!cat.is_usable_rune(5383));
    // Rejected: missing Weapon.pak record.
    assert!(!cat.is_usable_rune(5622));
    // Rejected: non-rune category (weapon).
    assert!(!cat.is_usable_rune(1729));
    // Rejected: unknown item not in catalogue.
    assert!(!cat.is_usable_rune(9999));
}

#[test]
fn resolve_item_slots_follows_0x4257a0_order_overwrite_clear_and_bounds() {
    use opensacred_data::tables::Weapon;

    let weapon = |id, parent| Weapon {
        id,
        parent,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84: Vec::new(),
    };
    let slots = resolve_item_slots(
        [1, 10, 20, 21, 1773, 500, TABLE - 1],
        &[
            // Overwrites occupied child slot 20 with parent 10.
            weapon(20, 10),
            // Clears occupied child slot 21 because parent 99 has no entry.
            weapon(21, 99),
            // Multi-hop in file order: 7908 -> 7803 -> 1773.
            weapon(7803, 1773),
            weapon(7908, 7803),
            // Forward parent reference: 7910 appears before derived parent 7804 -> cleared.
            weapon(7910, 7804),
            weapon(7804, 1773),
            // Exact 1..TABLE bounds: 0 and TABLE skipped; 1 and TABLE - 1 admitted.
            weapon(0, 10),
            weapon(500, 0),
            weapon(TABLE, 10),
            weapon(500, TABLE),
            weapon(TABLE - 2, 1),
            weapon(2, TABLE - 1),
        ],
    );
    assert_eq!(slots.get(&10), Some(&10));
    assert_eq!(slots.get(&20), Some(&10));
    assert_eq!(slots.get(&21), None);
    assert_eq!(slots.get(&7803), Some(&1773));
    assert_eq!(slots.get(&7908), Some(&1773));
    assert_eq!(slots.get(&7804), Some(&1773));
    assert_eq!(slots.get(&7910), None);
    assert_eq!(slots.get(&0), None);
    assert_eq!(slots.get(&500), Some(&500));
    assert_eq!(slots.get(&TABLE), None);
    assert_eq!(slots.get(&(TABLE - 2)), Some(&1));
    assert_eq!(slots.get(&2), Some(&(TABLE - 1)));
}
