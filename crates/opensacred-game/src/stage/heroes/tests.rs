use std::collections::HashMap;

use serde_json::json;

use super::*;

/// A hero's model: bare hands' idle, stance, walk and run; the one-handed set's idle, run,
/// attacks and parry; the two-handed set's idle, stance and attack.
fn model() -> Slots {
    Slots::of([
        (1, "H_IDLE_BH"),
        (2, "H_IDLE_1H"),
        (3, "H_IDLE_2H"),
        (14, "H_FIDLE_BH"),
        (16, "H_FIDLE_2H"),
        (27, "H_WALK_BH"),
        (40, "H_RUN_BH"),
        (41, "H_RUN_1H"),
        (54, "H_DEF_1H"),
        (84, "H_ATT_1H_A"),
        (85, "H_ATT_1H_B"),
        (89, "H_ATT_2H_A"),
    ])
}

/// The weapons that the stand can show: two one-handed, a two-handed and a bow.
const WEAPONS: [(u32, u8); 4] = [(1200, 1), (1201, 2), (1300, 1), (1400, 7)];

fn listing(class: Class, slots: &Slots) -> HeroListing {
    HeroListing::of(class, "hero.glb".to_owned(), slots, |set| {
        holders(set, &WEAPONS)
    })
}

#[test]
fn a_heros_sets_take_its_models_clips_as_the_games_hero_picks_them() {
    let seraphim = listing(Class::Seraphim, &model());
    assert_eq!(seraphim.sets.len(), usize::from(LAST_SET) + 1);
    let one = seraphim.set(1).unwrap();
    assert_eq!(
        one,
        &SetClips {
            set: 1,
            items: Some(vec![1200]),
            stand: Some("H_IDLE_1H".to_owned()),
            // No stance of its own, a walk that falls back to bare hands'.
            stance: None,
            walk: Some("H_WALK_BH".to_owned()),
            run: Some("H_RUN_1H".to_owned()),
            attacks: vec!["H_ATT_1H_A".to_owned(), "H_ATT_1H_B".to_owned()],
            defend: Some("H_DEF_1H".to_owned()),
        }
    );
    let two = seraphim.set(2).unwrap();
    assert_eq!(two.stand.as_deref(), Some("H_IDLE_2H"));
    assert_eq!(two.stance.as_deref(), Some("H_FIDLE_2H"));
    assert_eq!(two.attacks, ["H_ATT_2H_A"]);
    assert_eq!(two.defend, None);
    // The Gladiator stands in his stance with the set 2, by his own case.
    let gladiator = listing(Class::Gladiator, &model());
    assert_eq!(
        gladiator.set(2).unwrap().stand.as_deref(),
        Some("H_FIDLE_2H")
    );
    assert_eq!(gladiator.set(1), seraphim.set(1));
}

#[test]
fn a_heros_own_case_takes_its_clip_only_where_its_model_has_it() {
    // A Gladiator's model without the stance stands in the set's idle.
    let mut slots: Vec<(u16, &str)> = vec![(1, "H_IDLE_BH"), (3, "H_IDLE_2H")];
    let gladiator = listing(Class::Gladiator, &Slots::of(slots.clone()));
    assert_eq!(
        gladiator.set(2).unwrap().stand.as_deref(),
        Some("H_IDLE_2H")
    );
    // The Vampiress by day: bare hands' stance of the slot 15, the idle of the slot 1 with the
    // set 1. Wood Elf (type 5) with crossbow (set 12) redirects stance to standing (no stance
    // clip even when slot 26 is filled).
    slots.extend([
        (2, "H_IDLE_1H"),
        (13, "H_IDLE_XBOW"),
        (14, "H_FIDLE_BH"),
        (15, "H_FIDLE_1H"),
        (26, "H_FIDLE_XBOW"),
    ]);
    let all = Slots::of(slots);
    let vampiress = listing(Class::Vampiress, &all);
    assert_eq!(
        vampiress.set(0).unwrap().stance.as_deref(),
        Some("H_FIDLE_1H")
    );
    assert_eq!(
        vampiress.set(1).unwrap().stand.as_deref(),
        Some("H_IDLE_BH")
    );
    let wood_elf = listing(Class::WoodElf, &all);
    assert_eq!(wood_elf.set(12).unwrap().stance, None);
    assert_eq!(
        wood_elf.set(12).unwrap().stand.as_deref(),
        Some("H_IDLE_XBOW")
    );
    let seraphim = listing(Class::Seraphim, &all);
    assert_eq!(
        seraphim.set(12).unwrap().stance.as_deref(),
        Some("H_FIDLE_XBOW")
    );
}

#[test]
fn a_set_is_held_by_the_first_weapon_of_its_kind_two_weapons_by_two_one_handed() {
    assert_eq!(holders(0, &WEAPONS), Some(Vec::new()));
    assert_eq!(holders(1, &WEAPONS), Some(vec![1200]));
    assert_eq!(holders(2, &WEAPONS), Some(vec![1201]));
    assert_eq!(holders(7, &WEAPONS), Some(vec![1400]));
    assert_eq!(holders(TWO_WEAPONS, &WEAPONS), Some(vec![1200, 1200]));
    assert_eq!(holders(11, &WEAPONS), None);
    assert_eq!(holders(TWO_WEAPONS, &[(1201, 2)]), None);
}

#[test]
fn the_hero_listing_prints_a_line_a_set_and_gives_the_same_as_json() {
    let mut heroes = listing(Class::WoodElf, &model());
    heroes.sets.truncate(2);
    heroes.sets[1].items = None;
    assert_eq!(
        heroes.lines(),
        [
            "wood-elf (creature 5): hero.glb, 2 weapon sets",
            "  set 0, bare hands: stand H_IDLE_BH, stance H_FIDLE_BH, walk H_WALK_BH, run H_RUN_BH, \
             attacks H_ATT_2H_A, defend none",
            "  set 1, no weapon of its kind: stand H_IDLE_1H, stance none, walk H_WALK_BH, run \
             H_RUN_1H, attacks H_ATT_1H_A H_ATT_1H_B, defend H_DEF_1H",
        ]
    );
    assert_eq!(
        heroes.json(),
        json!({
            "class": "wood-elf",
            "creature": 5,
            "model": "hero.glb",
            "sets": [
                {
                    "set": 0, "items": [], "stand": "H_IDLE_BH", "stance": "H_FIDLE_BH",
                    "walk": "H_WALK_BH", "run": "H_RUN_BH", "attacks": ["H_ATT_2H_A"],
                    "defend": null,
                },
                {
                    "set": 1, "items": null, "stand": "H_IDLE_1H", "stance": null,
                    "walk": "H_WALK_BH", "run": "H_RUN_1H",
                    "attacks": ["H_ATT_1H_A", "H_ATT_1H_B"], "defend": "H_DEF_1H",
                },
            ],
        })
    );
}

#[test]
fn the_stand_puts_the_hero_up_in_its_set_playing_the_clip_asked_or_its_standing_clip() {
    let slots = model();
    let heroes = listing(Class::Gladiator, &slots);
    let clips = ["H_IDLE_BH", "H_FIDLE_2H", "H_ATT_2H_A"]
        .map(|name| motions::Clip {
            name: name.to_owned(),
            slots: Vec::new(),
            length: 1.0,
        })
        .to_vec();
    let types = Listing::of(2, "hero.glb".to_owned(), clips, &HashMap::new());
    let shown = |set, asked| hero_of(&types, &heroes, set, asked, -45.0);
    assert_eq!(
        shown(2, None),
        Ok(Subject::Creature {
            creature: 2,
            clip: Some("H_FIDLE_2H".to_owned()),
            heading: -45.0,
            items: vec![1201],
        })
    );
    assert_eq!(
        shown(0, Some("h_att_2h_a")),
        Ok(Subject::Creature {
            creature: 2,
            clip: Some("H_ATT_2H_A".to_owned()),
            heading: -45.0,
            items: Vec::new(),
        })
    );
    assert_eq!(
        shown(1, Some("H_SPIN")),
        Err(Unshown::Missing("H_SPIN".to_owned()))
    );
    assert!(matches!(shown(11, None), Err(Unshown::Refused(_))));
    assert!(matches!(
        shown(LAST_SET + 1, None),
        Err(Unshown::Refused(_))
    ));
    // A model of no standing clip in the set tells it missing by no name.
    let bare = listing(Class::Gladiator, &Slots::of([(84, "H_ATT_1H_A")]));
    assert_eq!(
        hero_of(&types, &bare, 1, None, 0.0),
        Err(Unshown::Missing(String::new()))
    );
}
