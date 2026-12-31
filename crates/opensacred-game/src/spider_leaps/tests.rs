use std::time::Duration;

use bevy::ecs::message::Messages;
use bevy::ecs::system::RunSystemOnce;

use super::*;
use crate::fight::Hit;

/// Sector (0, 0) all walkable on the ground, at the height 0.
fn ground() -> Heights {
    use opensacred_data::world::{Cell, SIDE, Sector};
    let cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    heights
}

/// Runs a tick of a tenth of a second: the leap's frame, then its strike.
fn tick(world: &mut World) -> Vec<(Entity, Entity)> {
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(100));
    world.run_system_once(hop).unwrap();
    world.run_system_once(strike).unwrap();
    world
        .resource_mut::<Messages<Hit>>()
        .drain()
        .map(|hit| (hit.attacker, hit.target))
        .collect()
}

#[test]
fn a_spider_leaps_from_the_height_15_strikes_above_30_its_target_and_itself_and_lands() {
    let mut world = World::new();
    world.insert_resource(ground());
    world.init_resource::<Time>();
    world.init_resource::<Messages<Hit>>();
    let from = crate::iso::ground(5.5, 5.5);
    let heading = crate::hero::facing(Vec3::Z);
    let spider = world
        .spawn((
            Transform::from_translation(from).with_rotation(heading),
            InTheWay::of(0, 0, None),
        ))
        .id();
    let target = world.spawn_empty().id();
    let mut commands = world.commands();
    leap(
        &mut commands,
        spider,
        Some(target),
        ([100.0, 0.0], [0.0, 0.0, 3.0]),
    );
    world.flush();
    // 15 then 30 over the ground: it waits; then 42, above 30: its target, then itself.
    assert!(tick(&mut world).is_empty());
    assert_eq!(
        world.get::<crate::shadows::Plane>(spider).map(|p| p.0),
        Some(from.y)
    );
    let hops = *world.get::<Hops>(spider).unwrap();
    assert!(
        (hops.flight.height - 30.0).abs() < 1e-3,
        "{}",
        hops.flight.height
    );
    assert!(hops.waits());
    assert_eq!(tick(&mut world), [(spider, target), (spider, spider)]);
    assert!(!world.get::<Hops>(spider).unwrap().waits());
    // It flies on, once struck, and turns by its spin until it lands, its heading back.
    let mut ticks = 0;
    while world.get::<Hops>(spider).is_some() {
        assert!(tick(&mut world).is_empty());
        let rotation = world.get::<Transform>(spider).unwrap().rotation;
        if world.get::<Hops>(spider).is_some() {
            assert!(rotation.angle_between(heading) > 0.1);
            assert_eq!(
                world.get::<crate::shadows::Plane>(spider).map(|p| p.0),
                Some(from.y)
            );
        }
        ticks += 1;
        assert!(ticks < 20, "it never landed");
    }
    assert!(world.get::<crate::shadows::Plane>(spider).is_none());
    let landed = world.get::<Transform>(spider).unwrap();
    assert!(
        landed.rotation.abs_diff_eq(heading, 1e-5),
        "{} {}",
        landed.rotation,
        heading
    );
    assert!((landed.translation.y - from.y).abs() < 1e-3);
    assert!(
        landed.translation.x > from.x + 3.0,
        "{}",
        landed.translation
    );
}

#[test]
fn a_spider_with_no_target_strikes_the_hero() {
    let mut world = World::new();
    world.insert_resource(ground());
    world.init_resource::<Time>();
    world.init_resource::<Messages<Hit>>();
    let hero = world.spawn(crate::hero::Body::standing()).id();
    let spider = world
        .spawn((
            Transform::from_translation(crate::iso::ground(5.5, 5.5)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    let mut commands = world.commands();
    leap(&mut commands, spider, None, ([0.0, 0.0], [0.0; 3]));
    world.flush();
    tick(&mut world);
    assert_eq!(tick(&mut world), [(spider, hero), (spider, spider)]);
}
