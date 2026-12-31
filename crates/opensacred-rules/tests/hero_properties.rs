//! Properties of the hero's skill slots over every field's range of the rules' own table of the
//! hero (`opensacred_rules::hero`; docs/13 §2.2, "The rules' own tables"): a hero raised level by
//! level under any table in range learns no skill twice, holds no more slots than it opens, and
//! takes the points its slots give, whether it learns or not.

use opensacred_data::tables::Creature;
use opensacred_rules::fight::{
    Base, Experience, Rules, SKILL_LEVELS, SLOTS, level_end, recordless,
};
use opensacred_rules::hero::{Hero, LISTED, RECORD_SKILLS, Skills};
use proptest::prelude::*;

/// The top level (`0x57F6E0`'s table).
const TOP: u32 = 216;

/// A table within every field's range, its slots within [`SLOTS`] (including the default
/// `SKILL_LEVELS.len()` slots when `opens_at` is `None`).
fn table() -> impl Strategy<Value = Hero> {
    let slots = u32::try_from(SLOTS).unwrap_or(u32::MAX);
    let default_opened = u32::try_from(SKILL_LEVELS.len()).unwrap_or(u32::MAX);
    (0..=RECORD_SKILLS)
        .prop_flat_map(move |held| (Just(held), 0..=(slots - held)))
        .prop_flat_map(move |(held, to_learn)| {
            let room = usize::try_from(slots - held - to_learn).unwrap_or(0);
            let some_levels = proptest::collection::vec(2..=TOP, 0..=room).prop_map(Some);
            let opens_at: BoxedStrategy<Option<Vec<u32>>> =
                if held + to_learn + default_opened <= slots {
                    prop_oneof![Just(None), some_levels].boxed()
                } else {
                    some_levels.boxed()
                };
            (
                Just((held, to_learn)),
                opens_at,
                1..=slots,
                proptest::option::of(0..=10_u32),
                0..=LISTED,
            )
        })
        .prop_map(
            |((held, to_learn), opens_at, slots_a_point, most_points, offered)| Hero {
                skills: Skills {
                    held,
                    to_learn,
                    opens_at,
                    slots_a_point,
                    most_points,
                    offered,
                },
            },
        )
}

/// A hero's type of two skills and a class's list of fifteen.
fn record() -> Creature {
    let mut record = recordless(1);
    record.class = 1;
    record.skills = [12, 25];
    record.skills_extra = [12, 25, 1, 3, 4, 10, 9, 22, 7, 8, 2, 5, 6, 11, 14, 0];
    record
}

/// The levels of the table, else the balance's, that open a slot up to `level`.
fn opened(hero: &Hero, level: u32) -> u32 {
    let balance = [3, 6, 12, 20, 30, 50];
    let levels = hero.skills.opens_at.as_deref().unwrap_or(&balance);
    u32::try_from(levels.iter().filter(|&&l| 1 < l && l <= level).count()).unwrap_or(u32::MAX)
}

proptest! {
    #[test]
    fn every_table_in_range_passes_its_check(hero in table()) {
        prop_assert_eq!(hero.check(), Ok(()));
    }

    #[test]
    fn opens_at_none_over_slot_budget_is_rejected(
        held in 0..=RECORD_SKILLS,
        extra in 1..=6_u32,
    ) {
        let slots = u32::try_from(SLOTS).unwrap();
        let default_opened = u32::try_from(SKILL_LEVELS.len()).unwrap();
        let hero = Hero {
            skills: Skills {
                held,
                to_learn: slots - held - default_opened + extra,
                opens_at: None,
                ..Skills::default()
            },
        };
        prop_assert!(hero.check().is_err());
    }

    #[test]
    fn a_hero_learning_nothing_keeps_its_slots_to_learn_and_takes_their_points(
        hero in table(),
        level in 2..=80_u32,
    ) {
        let rules = Rules::default().with_hero(&hero);
        let mut experience = Experience::starting(&hero.skills);
        let mut points = 0;
        for next in 2..=level {
            let before = experience.skill_points;
            prop_assert!(experience.add(level_end(next - 1) - experience.points, &rules));
            let n = hero.skills.held + hero.skills.to_learn + opened(&hero, next);
            let gained = experience.skill_points - before;
            prop_assert_eq!(gained, hero.skills.points(n));
            if let Some(most) = hero.skills.most_points {
                prop_assert!(gained <= most);
            }
            points += gained;
        }
        prop_assert_eq!(experience.skill_points, points);
        prop_assert_eq!(experience.attribute_points, level - 1);
        prop_assert_eq!(
            experience.to_learn(),
            hero.skills.to_learn + opened(&hero, level)
        );
    }

    #[test]
    fn a_hero_learning_all_it_is_offered_holds_no_skill_twice_nor_more_than_it_opens(
        hero in table(),
        level in 2..=80_u32,
    ) {
        let rules = Rules::default().with_hero(&hero);
        let record = record();
        let mut base = Base::hero(&record, &hero.skills);
        let mut experience = Experience::starting(&hero.skills);
        let mut idle = experience;
        for next in 2..=level {
            while experience.to_learn() > 0 {
                let offered = base.learnable_now(rules.offered());
                prop_assert!(offered.len() <= rules.offered());
                let Some(&skill) = offered.first() else {
                    break;
                };
                prop_assert!(base.learn(skill, &mut experience));
            }
            prop_assert!(experience.add(level_end(next - 1) - experience.points, &rules));
            prop_assert!(idle.add(level_end(next - 1) - idle.points, &rules));
            // A slot learnt counts in the points as one to learn.
            prop_assert_eq!(experience.skill_points, idle.skill_points);
        }
        let mut held: Vec<u8> = base.skills.iter().copied().filter(|&s| s != 0).collect();
        let count = u32::try_from(held.len()).unwrap();
        prop_assert!(count <= hero.skills.held + hero.skills.to_learn + opened(&hero, level));
        held.sort_unstable();
        held.dedup();
        prop_assert_eq!(u32::try_from(held.len()).unwrap(), count);
        // A hero holds no skill outside its type's record.
        for skill in held {
            prop_assert!(record.skills.contains(&skill) || record.skills_extra.contains(&skill));
        }
    }
}
