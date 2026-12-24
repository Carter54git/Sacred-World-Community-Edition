use opensacred_data::netscript::Operand;

use super::*;
use crate::npcs::tests::bare_npcs;

#[test]
fn a_kept_creature_that_goes_leaves_its_queue_and_its_mark_to_rise_which_a_save_keeps() {
    let mut world = bevy::ecs::world::World::new();
    let mut npcs = bare_npcs();
    let named = |name: &str| Placement {
        name: Some(name.to_owned()),
        ..Placement::default()
    };
    npcs.placements = vec![named("bauer"), named("knecht"), Placement::default()];
    world.insert_resource(npcs);
    world.add_observer(keep);
    // Quest 57's way: a walk's wait, then the function its queue calls after it.
    let steps = vec![
        Queued::Wait {
            other: None,
            until: Until::Time(3.0),
        },
        Queued::Call("tuerauf57".into()),
    ];
    let creature = |world: &mut bevy::ecs::world::World, source, current| {
        world
            .spawn((
                Placed { at: (0, 0), source },
                Transform::from_xyz(400.0, 0.0, 400.0),
                crowd::InTheWay {
                    stands: ways::InTheWay {
                        stops: true,
                        hostile: false,
                        creature: true,
                    },
                    level: None,
                },
                fight::Health {
                    current,
                    most: 72,
                    level: 3,
                },
                ScriptQueue(steps.clone().into()),
                RisesAgain,
            ))
            .id()
    };
    let farmer = creature(&mut world, Source::Kept(0), 40);
    let killed = creature(&mut world, Source::Kept(1), 0);
    let filled = creature(&mut world, Source::Filled(Box::default()), 40);
    for entity in [farmer, killed, filled] {
        world.despawn(entity);
    }
    // The farmer comes back where it stood with its queue's steps, the wait's 3 s left, and its
    // mark to rise; the killed one and the fill's leave none.
    let npcs = world.resource::<Npcs>();
    assert!(matches!(npcs.kept.again(0), Again::AtStood(_)));
    assert_eq!(npcs.queues.get(&0), Some(&SavedQueue(steps.clone())));
    assert!(npcs.placements[0].rises);
    assert_eq!(npcs.kept.again(1), Again::Not);
    assert_eq!(npcs.queues.len(), 1);
    // A save keeps the queue of the farmer away, and a load gives it back to take up.
    let saved = creatures(&mut world).unwrap();
    assert_eq!(saved.queues, vec![(0, SavedQueue(steps.clone()))]);
    let text = crate::saves::text_of(&saved).unwrap();
    let loaded: Creatures = ron::from_str(&text).unwrap();
    assert_eq!(loaded.queues, vec![(0, SavedQueue(steps))]);
    // A `DelNPC` of the farmer away removes it for good, and its queue with it.
    let removal = Record {
        kind: DEL_NPC,
        body: Body::Operands(vec![Operand {
            tag: 0x01,
            value: Value::Str("bauer".into()),
        }]),
    };
    let mut npcs = world.resource_mut::<Npcs>();
    npcs.regroup(&[removal], &[]);
    assert_eq!(npcs.kept.again(0), Again::Not);
    assert!(npcs.queues.is_empty());
    assert!(creatures(&mut world).unwrap().queues.is_empty());
}

#[test]
fn a_kept_creature_takes_up_its_walk_its_mind_and_its_effects_as_its_sector_brings_it_back() {
    use crate::names::{Id, Named, NamesPlugin};
    let mut app = App::new();
    app.add_plugins(NamesPlugin);
    let world = app.world_mut();
    let mut npcs = bare_npcs();
    npcs.placements = vec![Placement::default(), Placement::default()];
    world.insert_resource(npcs);
    world.add_observer(keep);
    let wolf = world.spawn(Named(Id::Born(5))).id();
    let creature = |world: &mut bevy::ecs::world::World, index, current| {
        let mut mind = ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
        assert!(mind.send_at(wolf));
        let mut effects = crate::effects::Effects::default();
        effects.add(Effect::new(1, 0.5), 30.0);
        world
            .spawn((
                (
                    Named(Id::Placed(u32::try_from(index).unwrap())),
                    Placed {
                        at: (0, 0),
                        source: Source::Kept(index),
                    },
                    Transform::from_xyz(400.0, 0.0, 400.0),
                    crowd::InTheWay {
                        stands: ways::InTheWay {
                            stops: true,
                            hostile: false,
                            creature: true,
                        },
                        level: None,
                    },
                ),
                fight::Health {
                    current,
                    most: 72,
                    level: 3,
                },
                mind,
                Walk::to(Vec3::new(900.0, 0.0, 400.0), None, 70.0),
                effects,
            ))
            .id()
    };
    let farmer = creature(world, 0, 40);
    let killed = creature(world, 1, 0);
    let before = crate::doings::Doing::of(world, farmer).unwrap();
    leave(world, &[farmer, killed]);
    world.despawn(farmer);
    world.despawn(killed);
    // The farmer leaves what it did; the killed one nothing.
    let left = world.resource::<Npcs>().left.clone();
    assert_eq!(left.keys().collect::<Vec<_>>(), [&0]);
    // Made again under its name, a levelled boss's levelling to wait for put on by its making,
    // it takes up its walk, its foe and its effect's seconds, and waits for no levelling.
    let again = world
        .spawn((
            Named(Id::Placed(0)),
            fight::Unfought { big: false },
            TakesUp(left[&0].clone()),
        ))
        .id();
    take_up(world);
    assert!(world.get::<TakesUp>(again).is_none());
    assert!(world.get::<fight::Unfought>(again).is_none());
    assert_eq!(crate::doings::Doing::of(world, again), Some(before));
    assert_eq!(world.get::<ai::Mind>(again).unwrap().foe(), Some(wolf));
    // Its foe gone meanwhile, it takes up the rest.
    world.despawn(again);
    world.despawn(wolf);
    let later = world
        .spawn((Named(Id::Placed(0)), TakesUp(left[&0].clone())))
        .id();
    take_up(world);
    assert_eq!(world.get::<ai::Mind>(later).unwrap().foe(), None);
    assert!(world.get::<Walk>(later).is_some());
    assert_eq!(
        world.get::<crate::effects::Effects>(later).unwrap().timed()[0].left,
        30.0
    );
}

#[test]
fn a_script_that_changes_a_kept_creature_away_drops_its_doing_and_keeps_its_queue() {
    let op = |tag, value| Operand { tag, value };
    let named = |kind, name: &str, rest: &[Operand]| {
        let mut ops = vec![op(0x01, Value::Str(name.into()))];
        ops.extend_from_slice(rest);
        Record {
            kind,
            body: Body::Operands(ops),
        }
    };
    let mut npcs = bare_npcs();
    npcs.placements = ["bauer", "knecht", "magd", "hirte"]
        .into_iter()
        .map(|name| Placement {
            name: Some(name.to_owned()),
            ..Placement::default()
        })
        .collect();
    let stood = Stood {
        cell: (3300, 10),
        layer: 0,
        heading: 0.0,
        health: fight::Health {
            current: 40,
            most: 72,
            level: 3,
        },
        marked: false,
    };
    let left = Left {
        doing: crate::doings::Doing::default(),
        refs: crate::names::Refs::default(),
    };
    for index in 0..4 {
        npcs.kept.went.insert(index, Some(stood));
        npcs.left.insert(index, left.clone());
        npcs.queues
            .insert(index, SavedQueue(vec![Queued::Call("f".into())]));
    }
    // A `SetNPCState` that turns the farmer hostile, a `SetCV` of the farmhand's strength and a
    // teleport of the maid each drop what it did; the herdsman, named by none, keeps it.
    npcs.restate(
        &[named(SET_NPC_STATE, "bauer", &[op(0x08, Value::Marker)])],
        &[],
    );
    npcs.revalue(
        &[named(
            SET_CV,
            "knecht",
            &[op(0x0B, Value::I32(0)), op(0x0B, Value::I32(50))],
        )],
        &[],
    );
    assert!(npcs.put_away("magd", (3400, 20), 0, None));
    assert_eq!(npcs.left.keys().collect::<Vec<_>>(), [&3]);
    assert_eq!(npcs.queues.len(), 4);
    // A `DelNPC` drops both.
    npcs.regroup(&[named(DEL_NPC, "hirte", &[])], &[]);
    assert!(npcs.left.is_empty());
    assert_eq!(npcs.queues.len(), 3);
}

#[test]
fn a_save_keeps_what_the_kept_creatures_away_did() {
    let mut world = bevy::ecs::world::World::new();
    let mut npcs = bare_npcs();
    npcs.placements = vec![Placement::default(); 4];
    let stood = Stood {
        cell: (3300, 10),
        layer: 0,
        heading: 0.0,
        health: fight::Health {
            current: 40,
            most: 72,
            level: 3,
        },
        marked: false,
    };
    let left = Left {
        doing: crate::doings::Doing::default(),
        refs: crate::names::Refs::default(),
    };
    // One away, and one killed whose record a save leaves out.
    npcs.kept.went.insert(0, Some(stood));
    npcs.kept.went.insert(1, None);
    npcs.left.insert(0, left.clone());
    npcs.left.insert(1, left.clone());
    world.insert_resource(npcs);
    // And two in the world: one beyond the sectors that a load brings in about the hero, whose
    // doing the save keeps so, and one within them, whose doing the load's resume gives back.
    world.spawn((hero::Body::standing(), Transform::default()));
    let standing = |world: &mut bevy::ecs::world::World, index, x| {
        let mind = ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
        world.spawn((
            Placed {
                at: (0, 0),
                source: Source::Kept(index),
            },
            Transform::from_xyz(x, 0.0, 400.0),
            crowd::InTheWay {
                stands: ways::InTheWay {
                    stops: true,
                    hostile: false,
                    creature: true,
                },
                level: None,
            },
            fight::Health {
                current: 40,
                most: 72,
                level: 3,
            },
            mind,
        ));
    };
    standing(&mut world, 2, 100_000.0);
    standing(&mut world, 3, 400.0);
    let saved = creatures(&mut world).unwrap();
    let kept: Vec<usize> = saved.left.iter().map(|&(index, _)| index).collect();
    assert_eq!(kept, [0, 2]);
    assert_eq!(saved.left[0].1, left);
    // Through the save's text, and a load that takes it up as its sector comes in; a save of
    // an older version without the field reads none.
    let text = crate::saves::text_of(&saved).unwrap();
    let loaded: Creatures = ron::from_str(&text).unwrap();
    assert_eq!(loaded, saved);
    let mut npcs = bare_npcs();
    npcs.placements = vec![Placement::default(); 4];
    npcs.remember(loaded);
    assert_eq!(npcs.left.get(&0), Some(&left));
    let none = Creatures {
        left: Vec::new(),
        ..saved
    };
    let text = crate::saves::text_of(&none).unwrap();
    let older: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("left:"))
        .collect();
    assert!(older.len() < text.lines().count());
    let read: Creatures = ron::from_str(&older.join("\n")).unwrap();
    assert_eq!(read, none);
}
