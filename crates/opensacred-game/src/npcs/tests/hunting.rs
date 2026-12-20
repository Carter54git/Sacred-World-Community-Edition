//! Tests of what an Underworld hunter earns of its hunted one it kills (`earn`; docs/re/fight.md, "The hero's levels").

use super::*;

#[test]
fn an_underworld_hunters_kill_of_its_hunted_one_gives_it_its_fixed_amount() {
    let mut app = earning();
    let world = app.world_mut();
    // A creature of `ranked`'s of the type `creature`, of the level 30 at its level's start.
    let of_30 = |world: &mut bevy::prelude::World, creature: u32| {
        let entity = ranked(world, fight::Rank::Common, None);
        let mut entity = world.entity_mut(entity);
        entity.insert(fight::Points(fight::level_start(30)));
        entity.get_mut::<fight::Health>().unwrap().level = 30;
        entity.get_mut::<ai::Mind>().unwrap().creature = creature;
        entity.id()
    };
    let hunter = of_30(world, 189);
    let hunted = of_30(world, 245);
    world.write_message(fight::Kill {
        victim: hunted,
        ..kill_by(hunter)
    });
    // Another type of victim, or the hunted one a follower, gives the kill's reckoning.
    let other = of_30(world, 189);
    let plain = of_30(world, 76);
    let followed = of_30(world, 188);
    let leader = world.spawn_empty().id();
    crate::followers::rehire(world, followed, leader, (false, false));
    // Its master alone fails the gate.
    world.get_mut::<ai::Mind>(followed).unwrap().flags = 0;
    world.write_message(fight::Kill {
        victim: plain,
        ..kill_by(other)
    });
    let third = of_30(world, 334);
    world.write_message(fight::Kill {
        victim: followed,
        ..kill_by(third)
    });
    app.update();
    let rules = &bare_npcs().fight;
    let fixed = opensacred_rules::fight::hunters_experience(
        (189, 30, 0, false),
        (245, 0, false),
        true,
        rules.difficulty(),
    )
    .unwrap();
    let reckoned = fight::experience_with([100, 10], 1, 30, rules, (0.0, 0.0), fight::Rank::Common);
    let points =
        |entity| app.world().get::<fight::Points>(entity).unwrap().0 - fight::level_start(30);
    assert_eq!(points(hunter), u64::from(fixed));
    assert_eq!(points(other), u64::from(reckoned));
    assert_eq!(points(third), u64::from(reckoned));
    assert_ne!(fixed, reckoned);
}
