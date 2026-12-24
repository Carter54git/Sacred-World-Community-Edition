use bevy::ecs::system::RunSystemOnce;
use opensacred_rules::minds::{CastSight, Pursues, Pursuit};

use super::*;

/// A creature of the type `creature` in `group`, of the side 2, hostile to the hero, fighting.
fn member(creature: u32, group: Option<u32>) -> Mind {
    let mut mind = Mind::new(
        Vec3::ZERO,
        0x1,
        (true, false),
        group,
        [70.0, 180.0],
        (creature, 2),
    );
    mind.side = 2;
    mind.level = 10;
    mind
}

/// A world of the lists' observers.
fn world() -> World {
    let mut world = World::new();
    world.init_resource::<Lists>();
    world.init_resource::<Sights>();
    world.add_observer(made);
    world.add_observer(joins);
    world.add_observer(leaves);
    world
}

fn list(world: &World, group: u32) -> Vec<Entity> {
    world
        .resource::<Lists>()
        .0
        .get(&group)
        .cloned()
        .unwrap_or_default()
}

#[test]
fn a_list_holds_its_members_as_they_joined_and_its_last_takes_a_gone_ones_index() {
    let mut world = world();
    let [a, b, c] = [(); 3].map(|()| world.spawn(member(184, Some(7))).id());
    let alone = world.spawn(member(184, None)).id();
    assert_eq!(list(&world, 7), [a, b, c]);
    // A mind inserted again joins nothing twice.
    world.entity_mut(b).insert(member(184, Some(7)));
    assert_eq!(list(&world, 7), [a, b, c]);
    // Its death takes its mind and leaves its body in the list.
    world.entity_mut(b).remove::<Mind>();
    assert_eq!(list(&world, 7), [a, b, c]);
    world.despawn(a);
    assert_eq!(list(&world, 7), [c, b]);
    // A script's group joins its list, the old one keeping it.
    world.get_mut::<Mind>(alone).unwrap().group = Some(9);
    world.trigger(Joins(alone));
    world.get_mut::<Mind>(c).unwrap().group = Some(9);
    world.trigger(Joins(c));
    assert_eq!(list(&world, 9), [alone, c]);
    world.despawn(c);
    assert_eq!(list(&world, 7), [b]);
    assert_eq!(list(&world, 9), [alone]);
    world.despawn(b);
    assert!(!world.resource::<Lists>().0.contains_key(&7));
}

#[test]
fn a_member_sees_its_index_its_first_member_and_the_living_hostiles_near() {
    let mut world = world();
    let first = world
        .spawn((
            member(205, Some(4)),
            Transform::from_xyz(-500.0, 0.0, 0.0)
                .with_rotation(crate::hero::facing(Vec3::new(0.0, 0.0, 1.0))),
            InTheWay::of(0, 0, Some((1, 2, 1))),
        ))
        .id();
    let second = world
        .spawn((
            member(205, Some(4)),
            Transform::default(),
            InTheWay::of(0, 0, None),
        ))
        .id();
    let far = world
        .spawn((member(205, Some(4)), Transform::from_xyz(1200.0, 0.0, 0.0)))
        .id();
    let mut peaceful = member(205, Some(4));
    peaceful.side = opensacred_rules::minds::HEROES;
    world.spawn((peaceful, Transform::from_xyz(10.0, 0.0, 0.0)));
    let dead = world
        .spawn((member(205, Some(4)), Transform::from_xyz(20.0, 0.0, 0.0)))
        .id();
    world.entity_mut(dead).remove::<Mind>();
    world.run_system_once(see).unwrap();
    let sights = world.resource::<Sights>();
    let sight = sights.of(second);
    assert_eq!(sight.index, Some(1));
    assert_eq!(sight.members, 5);
    let seen = sight.first.unwrap();
    assert_eq!(seen.at, Spot::new(-500.0, 0.0));
    assert!((seen.facing - Spot::new(0.0, 1.0)).length() < 1e-5 && !seen.runs);
    // Itself and the first within 1,000; not the far one, the peaceful one nor the dead.
    assert_eq!(sight.near, 2);
    assert_eq!(sights.of(far).near, 1);
    assert_eq!(sights.first_level(second), Some(Some((1, 2, 1))));
    // The first sees no first member; the dead sees nothing.
    assert_eq!(sights.of(first).first, None);
    assert_eq!(sights.first_level(first), None);
    assert_eq!(sights.of(first).index, Some(0));
    assert_eq!(sights.of(dead), GroupSight::default());
    assert_eq!(sights.first_level(dead), None);
    assert_eq!(world.resource::<Lists>().members(4).first(), Some(&first));
    assert!(world.resource::<Lists>().members(99).is_empty());
}

/// What Anducar's guard or the demon prince sees: its target 600 off, fighting it or not.
fn sight(targeted: bool) -> (Pursuit, CastSight) {
    let pursuit = Pursuit {
        here: Spot::new(0.0, 0.0),
        hero: Spot::new(600.0, 0.0),
        walk: None,
        striking: false,
        health: Some((100, 100)),
        target_makes: false,
        listed: None,
        targeted,
        hero_size: 20,
        outdoors: true,
        fly_slot: false,
        ghost: false,
        ground: true,
        strikes_down: false,
        levels_meet: true,
        way: true,
        held: None,
        hired: false,
        boss: false,
        target_level: 1,
        time: 1.0,
    };
    let cast = CastSight {
        now: 0.0,
        at_hero: true,
        target_level: 10,
        held: false,
        uncaged: false,
        elite: false,
        hostiles: 0,
        crowded: false,
        nearest: false,
        scripted: 0,
        hero_low: false,
        followers: 0,
        friends: (false, false),
        id: 0,
        hornets: (0, false),
        hornet_lives: false,
        ranged_target: false,
        listed: 0,
        difficulty: opensacred_rules::drops::Difficulty::Bronze,
        fetzer: false,
        stare: None,
        group_strike: None,
        striker: None,
        group_non_striker: false,
        armed: false,
        leap: None,
        group: GroupSight {
            near: 1,
            ..GroupSight::default()
        },
        target_led: false,
        target_idle: false,
    };
    (pursuit, cast)
}

#[test]
fn the_prince_sends_its_idle_members_near_at_the_hero_and_the_guard_clears_its_lists_marks() {
    use opensacred_rules::spawning::Script;
    let mut world = world();
    let mut prince = member(185, Some(3));
    assert!(prince.send_at_hero());
    let prince = world.spawn((prince, Transform::default())).id();
    let idle = world
        .spawn((member(249, Some(3)), Transform::from_xyz(900.0, 0.0, 0.0)))
        .id();
    let far = world
        .spawn((member(249, Some(3)), Transform::from_xyz(1100.0, 0.0, 0.0)))
        .id();
    // A member near that fights another and has decided since, so that the event would take it.
    let (pursuit, cast) = sight(false);
    let mut busy = member(249, Some(3));
    assert!(busy.send_at(far));
    busy.thinks
        .pursue(&pursuit, || true, &mut crate::spawning::Rng::of(1, 2, 3));
    let busy = world
        .spawn((busy, Transform::from_xyz(900.0, 0.0, 0.0)))
        .id();
    // Beyond its reach and 30, its fan by a coin of 0, calling its group.
    let decided = world.get_mut::<Mind>(prince).unwrap().thinks.cast(
        &pursuit,
        &cast,
        || true,
        &mut Script::new(vec![0]),
    );
    assert!(
        matches!(decided, Some(Pursues::Casts { .. })),
        "{decided:?}"
    );
    world.run_system_once(answer).unwrap();
    assert!(world.get::<Mind>(idle).unwrap().fighting());
    assert!(!world.get::<Mind>(far).unwrap().fighting());
    // It calls no member that fights (`0x4EB890`).
    assert_eq!(world.get::<Mind>(busy).unwrap().foe(), Some(far));
    // Anducar's guard's third roll sets every mark of its list to 0, the prince's too.
    let mut guard = member(184, Some(3));
    assert!(guard.send_at_hero());
    let guard = world.spawn((guard, Transform::default())).id();
    let (pursuit, cast) = sight(true);
    world.get_mut::<Mind>(guard).unwrap().thinks.cast(
        &pursuit,
        &cast,
        || true,
        &mut Script::new(vec![0, 0, 1, 2]),
    );
    world.run_system_once(answer).unwrap();
    for member in [prince, idle, far, guard] {
        assert_eq!(world.get::<Mind>(member).unwrap().mark(), 0);
    }
}

#[test]
fn group_is_dead_prunes_dead_and_raised_members_by_swap_ahead_of_the_first_living() {
    // docs/re/ai.md, "The group's list" (`0x48C860`, `0x48CAE8`, `0x48CB10`, `0x4AA1D0`).
    let mut app = App::new();
    app.add_plugins(GroupsPlugin)
        .init_resource::<crate::frame::WorldTick>();
    let group = crate::npcs::SCRIPT_GROUP | 42;
    let spawn = |app: &mut App, flags: u32, dead: bool| {
        let mind = Mind::new(
            Vec3::ZERO,
            flags,
            (false, true),
            Some(group),
            [70.0, 180.0],
            (76, 2),
        );
        let entity = app.world_mut().spawn(mind).id();
        if dead {
            let mind = app.world_mut().entity_mut(entity).take::<Mind>().unwrap();
            app.world_mut().entity_mut(entity).insert((
                Dies::default(),
                crate::npcs::Stashed {
                    mind,
                    way: InTheWay::of(0, 0, None),
                    lain: 0.0,
                },
            ));
        }
        entity
    };
    let dead_a = spawn(&mut app, 0x1, true);
    let dead_b = spawn(&mut app, 0x1, true);
    let alive_c = spawn(&mut app, 0x1, false);
    let raised_d = spawn(&mut app, 0x1 | crate::followers::RAISED, false);
    assert_eq!(
        app.world().resource::<Lists>().members(group),
        &[dead_a, dead_b, alive_c, raised_d]
    );
    app.world_mut()
        .write_message(crate::compass::GroupAsked { group, dead: false });
    app.update();
    // Index 0 (`dead_a`) swap-removes `raised_d` into 0, which is raised and also swap-removes
    // `alive_c` into 0; `alive_c` is living so scanning stops, leaving `[alive_c, dead_b]`.
    assert_eq!(
        app.world().resource::<Lists>().members(group),
        &[alive_c, dead_b]
    );
    assert_eq!(
        app.world()
            .get::<crate::npcs::Stashed>(dead_a)
            .unwrap()
            .mind
            .group,
        None
    );
    assert_eq!(app.world().get::<Mind>(raised_d).unwrap().group, None);
    assert_eq!(app.world().get::<Mind>(alive_c).unwrap().group, Some(group));
    assert_eq!(
        app.world()
            .get::<crate::npcs::Stashed>(dead_b)
            .unwrap()
            .mind
            .group,
        Some(group)
    );
    assert!(
        !app.world()
            .get::<Listed>(dead_a)
            .unwrap()
            .0
            .contains(&group)
    );
    assert!(
        !app.world()
            .get::<Listed>(raised_d)
            .unwrap()
            .0
            .contains(&group)
    );
}
