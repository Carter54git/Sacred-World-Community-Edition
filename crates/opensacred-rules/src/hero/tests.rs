use super::*;
use crate::fight::{Base, Experience, Rules, level_end, recordless};

/// A hero of the Seraphim's two skills and a class's list of fifteen.
fn seraphim() -> Base {
    let mut record = recordless(1);
    record.class = crate::minds::HEROES;
    record.skills = [12, 25];
    record.skills_extra = [12, 25, 1, 3, 4, 10, 9, 22, 7, 8, 2, 5, 6, 11, 14, 0];
    Base::of(&record)
}

/// `experience` raised to `level` under `rules`, each skill to learn learnt at once, the first
/// offered; the skill points of each level reached.
fn grown(base: &mut Base, experience: &mut Experience, level: u32, rules: &Rules) -> Vec<u32> {
    let mut points = Vec::new();
    for next in experience.level + 1..=level {
        let before = experience.skill_points;
        assert!(experience.add(level_end(next - 1) - experience.points, rules));
        points.push(experience.skill_points - before);
        while experience.to_learn() > 0 {
            let Some(&skill) = base.learnable_now(rules.offered()).first() else {
                break;
            };
            assert!(base.learn(skill, experience));
        }
    }
    points
}

/// The original's table: its new hero holds its record's two skills and learns none.
fn original() -> Skills {
    Skills {
        held: HELD,
        to_learn: 0,
        ..Skills::default()
    }
}

#[test]
fn the_tables_defaults_are_the_originals_but_the_starting_skills_chosen() {
    let hero = Hero::default();
    assert_eq!(hero.check(), Ok(()));
    assert_eq!(Rules::default().with_hero(&hero), Rules::default());
    let skills = &hero.skills;
    assert_eq!(
        (
            skills.held,
            skills.to_learn,
            skills.slots_a_point,
            skills.offered
        ),
        (0, 2, 2, 8)
    );
    // The original's two held become two to learn.
    assert_eq!((HELD, CHOSEN), (2, 2));
    assert_eq!((skills.opens_at.as_ref(), skills.most_points), (None, None));
    // The record's two skills and its class's list of sixteen, as `Creature.pak` holds them.
    let record = recordless(1);
    assert_eq!((record.skills.len(), record.skills_extra.len()), (2, 16));
    assert_eq!(
        usize::try_from(RECORD_SKILLS + LISTED).unwrap(),
        crate::fight::SLOTS
    );
}

#[test]
fn a_file_reads_with_its_missing_fields_the_originals() {
    let hero: Hero = serde_json::from_str(r#"{"skills": {"offered": 13}}"#).unwrap();
    assert_eq!(
        hero.skills,
        Skills {
            offered: 13,
            ..Skills::default()
        }
    );
    assert!(serde_json::from_str::<Hero>(r#"{"skills": {"offerd": 13}}"#).is_err());
}

#[test]
fn each_field_is_checked_against_its_range() {
    let with = |change: fn(&mut Skills)| {
        let mut hero = Hero { skills: original() };
        change(&mut hero.skills);
        hero.check()
    };
    // Its bounds pass.
    assert_eq!(with(|s| s.held = 0), Ok(()));
    assert_eq!(with(|s| s.opens_at = Some(vec![2, 216])), Ok(()));
    assert_eq!(with(|s| s.slots_a_point = 1), Ok(()));
    assert_eq!(with(|s| s.slots_a_point = 18), Ok(()));
    assert_eq!(with(|s| s.offered = 0), Ok(()));
    assert_eq!(with(|s| s.offered = 16), Ok(()));
    assert_eq!(with(|s| s.most_points = Some(0)), Ok(()));
    assert_eq!(with(|s| s.opens_at = Some(Vec::new())), Ok(()));
    // Two held, two to learn and fourteen opened are the most slots a hero holds.
    assert_eq!(
        with(|s| {
            s.to_learn = 2;
            s.opens_at = Some((5..=70).step_by(5).collect());
        }),
        Ok(())
    );
    // Past them, the field is named.
    let refused = |result: Result<(), String>, field: &str| {
        let error = result.unwrap_err();
        assert!(error.starts_with(field), "{error}");
    };
    refused(with(|s| s.held = 3), "skills.held");
    refused(with(|s| s.opens_at = Some(vec![1])), "skills.opens_at");
    refused(with(|s| s.opens_at = Some(vec![217])), "skills.opens_at");
    refused(with(|s| s.slots_a_point = 0), "skills.slots_a_point");
    refused(with(|s| s.slots_a_point = 19), "skills.slots_a_point");
    refused(with(|s| s.offered = 17), "skills.offered");
    refused(
        with(|s| {
            s.to_learn = 3;
            s.opens_at = Some((5..=70).step_by(5).collect());
        }),
        "skills: 19 slots",
    );
    // `opens_at: None` uses the balance's 6 default skill levels (`SKILL_LEVELS.len()`).
    assert_eq!(
        with(|s| {
            s.held = 2;
            s.to_learn = 10;
            s.opens_at = None;
        }),
        Ok(())
    );
    assert_eq!(
        with(|s| {
            s.held = 0;
            s.to_learn = 12;
            s.opens_at = None;
        }),
        Ok(())
    );
    refused(
        with(|s| {
            s.held = 2;
            s.to_learn = 11;
            s.opens_at = None;
        }),
        "skills: 19 slots",
    );
    refused(
        with(|s| {
            s.held = 2;
            s.to_learn = 13;
            s.opens_at = None;
        }),
        "skills: 21 slots",
    );
    refused(
        with(|s| {
            s.held = 0;
            s.to_learn = 13;
            s.opens_at = None;
        }),
        "skills: 19 slots",
    );
    refused(with(|s| s.to_learn = u32::MAX), "skills: ");
}

#[test]
fn a_level_gives_the_slots_divided_and_rounded_up_at_most_its_most() {
    let skills = Skills::default();
    assert_eq!(
        (skills.points(0), skills.points(7), skills.points(8)),
        (0, 4, 4)
    );
    let thirds = Skills {
        slots_a_point: 3,
        most_points: Some(2),
        ..Skills::default()
    };
    assert_eq!(
        (thirds.points(3), thirds.points(4), thirds.points(9)),
        (1, 2, 2)
    );
    let zero = Skills {
        slots_a_point: 0,
        ..Skills::default()
    };
    // A divisor the check refuses divides as 1.
    assert_eq!(zero.points(5), 5);
}

#[test]
fn a_slot_every_fifth_level_and_thirteen_offered_learn_the_whole_list() {
    let hero = Hero {
        skills: Skills {
            opens_at: Some((5..=65).step_by(5).collect()),
            offered: 13,
            ..Skills::default()
        },
    };
    assert_eq!(hero.check(), Ok(()));
    let rules = Rules::default().with_hero(&hero);
    let mut base = seraphim();
    let mut experience = Experience::starting(&hero.skills);
    // The first slot opens at 5, not 3, and thirteen are offered with two held.
    assert_eq!(base.learnable_now(rules.offered()).len(), 13);
    grown(&mut base, &mut experience, 4, &rules);
    assert_eq!(experience.to_learn(), 0);
    let points = grown(&mut base, &mut experience, 65, &rules);
    let mut held: Vec<u8> = base.skills.iter().copied().filter(|&s| s != 0).collect();
    held.sort_unstable();
    let mut listed: Vec<u8> = seraphim()
        .learnable
        .into_iter()
        .filter(|&s| s != 0)
        .collect();
    listed.sort_unstable();
    assert_eq!(held, listed);
    assert!(base.learnable_now(rules.offered()).is_empty());
    // Fifteen slots, eight points at the level 65 that opens the last.
    assert_eq!(points.last(), Some(&8));
}

#[test]
fn a_new_hero_with_fifteen_offered_sees_and_learns_the_whole_list() {
    let hero = Hero {
        skills: Skills {
            opens_at: Some((5..=65).step_by(5).collect()),
            offered: 15,
            ..Skills::default()
        },
    };
    assert_eq!(hero.check(), Ok(()));
    let rules = Rules::default().with_hero(&hero);
    let mut record = recordless(1);
    record.class = crate::minds::HEROES;
    record.skills = [12, 25];
    record.skills_extra = seraphim().learnable;
    let mut base = Base::hero(&record, rules.skills());
    let mut experience = Experience::starting(rules.skills());
    // With `held = 0` and `offered = 15`, all 15 class skills appear at level 1.
    assert_eq!(base.learnable_now(rules.offered()).len(), 15);
    assert_eq!(experience.to_learn(), 2);
    while experience.to_learn() > 0 {
        let skill = base.learnable_now(rules.offered())[0];
        assert!(base.learn(skill, &mut experience));
    }
    let points = grown(&mut base, &mut experience, 65, &rules);
    let mut held: Vec<u8> = base.skills.iter().copied().filter(|&s| s != 0).collect();
    held.sort_unstable();
    let mut listed: Vec<u8> = record
        .skills_extra
        .into_iter()
        .filter(|&s| s != 0)
        .collect();
    listed.sort_unstable();
    assert_eq!(held, listed);
    assert!(base.learnable_now(rules.offered()).is_empty());
    assert_eq!(points.last(), Some(&8));
}

#[test]
fn a_new_hero_holds_none_and_learns_two_of_its_classs_list() {
    let rules = Rules::default();
    let mut record = recordless(1);
    record.class = crate::minds::HEROES;
    record.skills = [12, 25];
    record.skills_extra = seraphim().learnable;
    // As the game makes a new hero, by the rules' table.
    let mut base = Base::hero(&record, rules.skills());
    assert_eq!(base.learnable, record.skills_extra);
    assert_eq!(base.skills, [0; crate::fight::SLOTS]);
    let mut experience = Experience::starting(rules.skills());
    assert_eq!((experience.to_learn(), experience.skill_points), (2, 0));
    // Its type's two skills are offered first (docs/re/character.md, "The setting
    // `DEFAULT_SKILLS`").
    assert_eq!(
        base.learnable_now(rules.offered()),
        [12, 25, 1, 3, 4, 10, 9, 22]
    );
    // Seen: one skill point at the level 2, then two more and a third to learn at the level 3.
    let mut kept = experience;
    assert!(kept.add(level_end(1), &rules));
    assert_eq!((kept.skill_points, kept.to_learn()), (1, 2));
    assert!(kept.add(level_end(2) - kept.points, &rules));
    assert_eq!((kept.skill_points, kept.to_learn()), (3, 3));
    // Learnt, its skills count as they did to learn.
    let points = grown(&mut base, &mut experience, 3, &rules);
    assert_eq!(points, [1, 2]);
    // Its record's two learnt first, then the list's next.
    assert_eq!(base.skills[..4], [12, 25, 1, 0]);
    // The original's new hero holds its record's two, and its levels give the same points.
    let mut held = Base::hero(&record, &original());
    assert_eq!(held.skills[..3], [12, 25, 0]);
    let mut start = Experience::starting(&original());
    let rules_held = Rules::default().with_hero(&Hero { skills: original() });
    assert_eq!(grown(&mut held, &mut start, 3, &rules_held), [1, 2]);
}

#[test]
#[ignore = "needs the game files in OriginalGame/"]
fn each_classs_new_hero_holds_none_and_is_offered_its_records_two_first() {
    let rules = Rules::default();
    // The eight classes' types (docs/02 §6.2).
    let heroes: Vec<_> = crate::arts::tests::game_heroes()
        .into_iter()
        .filter(|record| [1, 2, 3, 4, 5, 6, 8, 9].contains(&record.id))
        .collect();
    assert_eq!(heroes.len(), 8);
    for record in heroes {
        let mut base = Base::hero(&record, rules.skills());
        let mut experience = Experience::starting(rules.skills());
        assert_eq!(base.skills, [0; crate::fight::SLOTS], "{}", record.id);
        assert_eq!(experience.to_learn(), 2, "{}", record.id);
        let offered = base.learnable_now(rules.offered());
        assert_eq!(offered[..2], record.skills, "{}", record.id);
        assert_eq!(offered.len(), 8, "{}", record.id);
        for skill in record.skills {
            assert!(base.learn(skill, &mut experience), "{}", record.id);
        }
        assert_eq!(base.skills, Base::of(&record).skills, "{}", record.id);
        assert_eq!(experience.to_learn(), 0, "{}", record.id);
    }
}

#[test]
fn a_hero_holding_one_keeps_its_records_first_skill() {
    let mut record = recordless(1);
    record.class = crate::minds::HEROES;
    record.skills = [12, 25];
    let base = Base::hero(
        &record,
        &Skills {
            held: 1,
            ..Skills::default()
        },
    );
    assert_eq!(base.skills[..3], [12, 0, 0]);
}

#[test]
fn the_tables_levels_take_the_balances_place() {
    let hero = Hero {
        skills: Skills {
            opens_at: Some(vec![2]),
            ..Skills::default()
        },
    };
    let rules = Rules::default().with_hero(&hero);
    let mut experience = Experience::default();
    assert!(experience.add(level_end(1), &rules));
    assert_eq!(experience.to_learn(), 1);
    // Under the balance's, no skill opens before the level 3.
    let mut plain = Experience::default();
    assert!(plain.add(level_end(1), &Rules::default()));
    assert_eq!(plain.to_learn(), 0);
    // A table that names none keeps the balance's.
    let balance_levels = Rules::default().with_hero(&Hero::default());
    let mut three = Experience::default();
    assert!(three.add(level_end(2), &balance_levels));
    assert_eq!(three.to_learn(), 1);
}

#[test]
fn a_hero_started_again_keeps_its_skills_and_learns_the_starts_it_lacks() {
    let slots = |held: &[u8]| {
        let mut slots = [0; crate::fight::SLOTS];
        slots[..held.len()].copy_from_slice(held);
        slots
    };
    let mut base = seraphim();
    base.skills = slots(&[]);
    let skills = Skills::default();
    // Holding none, its two to learn again; holding one, one; holding three, none.
    let none = Experience::restarted(&skills, &base);
    assert_eq!((none.to_learn(), none.level, none.skill_points), (2, 1, 0));
    base.skills = slots(&[12]);
    assert_eq!(Experience::restarted(&skills, &base).to_learn(), 1);
    base.skills = slots(&[12, 25, 1]);
    let mut three = Experience::restarted(&skills, &base);
    assert_eq!(three.to_learn(), 0);
    // Its three slots count in the level 2's points: ⌈3/2⌉.
    assert!(three.add(level_end(1), &Rules::default()));
    assert_eq!(three.skill_points, 2);
    // Under the original's table its two held, none to learn.
    base.skills = slots(&[12, 25]);
    assert_eq!(Experience::restarted(&original(), &base).to_learn(), 0);
}
