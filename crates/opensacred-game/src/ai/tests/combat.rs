//! Tests of AI combat, groups, targeting, and special actions.

use super::*;

#[test]
fn a_creatures_script_playanim_clip_loses_an_alarms_wake() {
    // docs/re/ai.md, "Dormant and awake" (#5505): a wake reaching a creature in any standing-action
    // sub-state >= 100 (`ScriptClip`, including a script's `PlayAnim`, `0x542CAE`, `0x5445DF`) is
    // lost, whereas a bare `ScriptQueue` (script walk, sub-state < 100) keeps it.
    let run = |clip: bool| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<crate::voices::Speak>()
            .add_message::<Push>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<SwoopPassed>()
            .add_message::<crate::fight::DecidesAtRange>()
            .init_resource::<Minds>()
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .init_resource::<FightRules>()
            .init_resource::<crate::fight::Experience>()
            .init_resource::<crate::frame::WorldTick>()
            .insert_resource(open_field())
            .add_systems(Update, think);
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        app.world_mut().spawn((
            Transform::from_translation(at_cell(5.5, 5.5)),
            Body::standing(),
        ));
        let mut mind = Mind::new(
            at_cell(50.5, 50.5),
            0x0,
            (false, false),
            Some(4),
            [70.0, 180.0],
            (76, 2),
        );
        // Woken by an alarm while dormant.
        assert!(mind.wakes(4, false));
        assert!(mind.awake());
        let mut entity = app.world_mut().spawn((
            mind,
            Transform::from_translation(at_cell(50.5, 50.5)),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
        ));
        if clip {
            entity.insert(crate::npcs::ScriptClip::played(10, 1));
        } else {
            entity.insert(crate::npcs::ScriptQueue::default());
        }
        let id = entity.id();
        app.update();
        app.world().get::<Mind>(id).unwrap().awake()
    };
    assert!(!run(true));
    assert!(run(false));
}

#[test]
fn a_member_moved_to_another_group_still_answers_its_old_groups_alarm() {
    // docs/re/ai.md, "Groups", "The group's list" (#5511): `SetNPCState` moves `mind.group` to the
    // new group while leaving the creature in its old group's list (`0x4629EF`), so the old
    // group's alarm (`0x46AE70`) still reaches it.
    let mut app = App::new();
    app.add_plugins(crate::groups::GroupsPlugin)
        .init_resource::<crate::frame::WorldTick>()
        .add_message::<crate::fight::Hit>()
        .add_systems(Update, alarm_at_once);
    let hero = app.world_mut().spawn(Body::standing()).id();
    let member = |group| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            Some(group),
            [70.0, 180.0],
            (76, 2),
        );
        mind.side = 2;
        (mind, crate::groups::Listed::default())
    };
    let (mut raiser_mind, raiser_listed) = member(1);
    assert!(raiser_mind.hears_alarm(1, false));
    let raiser = app.world_mut().spawn((raiser_mind, raiser_listed)).id();
    let moved = app.world_mut().spawn(member(1)).id();
    let outsider = app.world_mut().spawn(member(3)).id();
    // `SetNPCState` changes `mind.group` to 2 and joins list 2 without leaving list 1.
    app.world_mut().get_mut::<Mind>(moved).unwrap().group = Some(2);
    app.world_mut().trigger(crate::groups::Joins(moved));
    // Group 1's alarm reaches `moved`, while `outsider` in group 3 stays idle.
    app.world_mut().write_message(crate::fight::Hit {
        attacker: hero,
        target: raiser,
        fixed: None,
        kind: crate::fight::Kind::Plain,
        word: crate::fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
        share: 1.0,
        ranged: false,
        art: None,
    });
    app.update();
    assert!(app.world().get::<Mind>(moved).unwrap().fighting());
    assert!(!app.world().get::<Mind>(outsider).unwrap().fighting());
}

#[test]
fn a_townsperson_field_roll_does_not_stop() {
    // docs/re/ai.md, "The roll" (`0x4F22F0`, #5509): a flag-8 townsperson taking the field branch
    // (`Decision::Again`) returns without setting `activity::NONE` or walking off a door's point.
    let here = at_cell(10.5, 10.5);
    let farmer_mind = || {
        let mut mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
        mind.active = true;
        mind.activity = minds::activity::WALKS;
        mind
    };
    let find_seed = |want_again: bool| {
        (1usize..500)
            .find(|&seed| {
                let mut rng = crate::seed::dice(seed);
                let decision =
                    minds::townsperson::<Entity>(&farmer_mind().thinks, None, None, None, &mut rng);
                if want_again {
                    decision == minds::Decision::Again
                } else {
                    decision == minds::Decision::Stop
                }
            })
            .expect("seed for townsperson decision")
    };
    let run_with = |seed: usize| {
        let mut nearest = Nearest::default();
        nearest.looked = true;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: crate::seed::dice(seed),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .insert_resource(nearest)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(open_field())
            .add_systems(Update, behave);
        app.world_mut()
            .spawn((Transform::from_translation(here), Body::standing()));
        let farmer = app
            .world_mut()
            .spawn((
                farmer_mind(),
                Transform::from_translation(here),
                InTheWay::of(0, 0, None),
            ))
            .id();
        app.update();
        let activity = app.world().get::<Mind>(farmer).unwrap().activity;
        let walks = app.world().get::<Walk>(farmer).is_some();
        (activity, walks)
    };
    assert_eq!(run_with(find_seed(true)), (minds::activity::WALKS, false));
    assert_eq!(run_with(find_seed(false)), (minds::activity::NONE, false));
}

#[test]
fn second_striker_follows_the_groups_list_order() {
    // docs/re/ai.md, "The group's list" (`0x4EB8E0`, #5547): the second other striker is taken in
    // `groups::Lists` joining order, not ECS query order.
    let mut world = World::new();
    world.init_resource::<crate::groups::Lists>();
    world.init_resource::<crate::groups::Sights>();
    let mut app = App::new();
    app.add_plugins(crate::groups::GroupsPlugin)
        .init_resource::<crate::frame::WorldTick>();
    let mut spawn = |creature| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            Some(7),
            [70.0, 180.0],
            (creature, 2),
        );
        mind.side = 2;
        app.world_mut().spawn(mind).id()
    };
    let a = spawn(76);
    let b = spawn(76);
    let c = spawn(76);
    let watcher = spawn(76);
    let lists = app.world().resource::<crate::groups::Lists>();
    assert_eq!(lists.members(7), &[a, b, c, watcher]);
    let mut strikers = std::collections::HashMap::new();
    strikers.insert(c, (7, 30, Spot::new(300.0, 0.0), true));
    strikers.insert(a, (7, 10, Spot::new(100.0, 0.0), true));
    strikers.insert(b, (7, 20, Spot::new(200.0, 0.0), true));
    // Index 1 among [a, b, c] is always `b`, regardless of HashMap insertion order.
    assert_eq!(
        second_striker(watcher, 7, Some(lists), &strikers, true),
        Some((Spot::new(200.0, 0.0), 20))
    );
    assert_eq!(
        second_striker(watcher, 7, Some(lists), &strikers, false),
        Some((Spot::new(200.0, 0.0), 20))
    );
    // When `b` only makes an art (`strikes = false`), `strikes_only = false` still takes `b`
    // while `strikes_only = true` skips `b` and takes `c`.
    strikers.insert(b, (7, 20, Spot::new(200.0, 0.0), false));
    assert_eq!(
        second_striker(watcher, 7, Some(lists), &strikers, false),
        Some((Spot::new(200.0, 0.0), 20))
    );
    assert_eq!(
        second_striker(watcher, 7, Some(lists), &strikers, true),
        Some((Spot::new(300.0, 0.0), 30))
    );
    let _ = world;
}

#[test]
fn the_larvas_hiding_line_spares_itself_and_hero_but_stops_at_other_creatures() {
    // #6175 (`0x4D9950`, `0x4D9995`, `0x4F823D`): the hiding line runs from the candidate point
    // to the hero, sparing both the larva itself and the hero while stopping at any other
    // creature.
    use opensacred_data::world::{Cell, SIDE, Sector};
    let walkable = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let wall = Cell {
        ground: 0x01,
        ..walkable.clone()
    };
    let mut cells = vec![walkable; SIDE * SIDE];
    // Narrow 1-cell doorway across hero's cell (29, 20), larva's cell (30, 20), and (31, 20).
    for x in 29..=31 {
        cells[19 * SIDE + x] = wall.clone();
        cells[21 * SIDE + x] = wall.clone();
    }
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let mut world = World::new();
    let hero = world.spawn_empty().id();
    let larva = world.spawn_empty().id();
    let bystander = world.spawn_empty().id();
    let hero_at = at_cell(29.0, 20.0);
    let larva_at = at_cell(30.0, 20.0);
    let first = opensacred_rules::minds::hiding_points(spot(larva_at), 0)
        .next()
        .unwrap();
    let is_first = |found: Option<Vec3>| {
        found.is_some_and(|at| (at.xz() - Vec2::new(first.x, first.y)).length() < 1.0)
    };
    // With only the hero and the larva itself in `Crowd`, both are spared so the line from the
    // point at angle 0 to the hero passes cleanly through (30, 20): angle 0 is not taken.
    let mut crowd = Crowd::default();
    crowd.add((29, 20), hero, InTheWay::of(0, 1, None));
    crowd.add((30, 20), larva, InTheWay::of(0, 1, None));
    assert!(!is_first(hiding_place(
        (larva, larva_at, None),
        (hero, hero_at),
        0,
        (&heights, &crowd),
    )));
    // Placing a third creature in the doorway at (31, 20) blocks the line between the point and
    // the hero, so the point at angle 0 is taken.
    crowd.add((31, 20), bystander, InTheWay::of(0, 1, None));
    assert!(is_first(hiding_place(
        (larva, larva_at, None),
        (hero, hero_at),
        0,
        (&heights, &crowd),
    )));
}

#[test]
fn hornet_flanks_on_targets_floor_and_princes_guard_walks_on_first_members_floor() {
    // docs/re/ai.md, "The hornets and the larvae" (`0x4D89F2`) and "The group's list" (`0x4DA8AB`,
    // #5548): hornet 190 flanks on its target's floor, and a prince's guard walks to its place on
    // its group's first member's floor.
    let upper = Some((0, 0, 1));
    let walk_level = |app: &App, entity: Entity| app.world().get::<Walk>(entity).map(Walk::level);

    // 1. Hornet 190 on ground flanking the hero on `upper`.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue);
    let at = at_cell(10.0, 5.0);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(at), Body::standing_on(upper)))
        .id();
    let mut hornet_mind = Mind::new(
        at,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (opensacred_rules::casts::HORNET, 2),
    );
    hornet_mind.side = 2;
    assert!(hornet_mind.send_at_hero());
    let hornet = app
        .world_mut()
        .spawn((
            hornet_mind,
            Transform::from_translation(at + Vec3::new(150.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crate::fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
        ))
        .id();
    let mut ally_mind = Mind::new(
        at,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (opensacred_rules::casts::HORNET, 2),
    );
    ally_mind.side = 2;
    let ally = app
        .world_mut()
        .spawn((
            ally_mind,
            Transform::from_translation(at + Vec3::new(80.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crate::fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
            Strikes::at(hero, 0),
        ))
        .id();
    app.world_mut().resource_mut::<Nearest>().hostiles = vec![ally, hornet];
    let flanked = (0..10).find_map(|_| {
        app.update();
        walk_level(&app, hornet)
    });
    assert_eq!(flanked, Some(upper));

    // 2. Prince's guard 205 on ground walking to its place beside its group's first member on
    // `upper`.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, crate::groups::GroupsPlugin))
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<crate::frame::WorldTick>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    let mut first_mind = Mind::new(at, 0x1, (false, true), Some(4), [70.0, 180.0], (205, 2));
    first_mind.side = 2;
    let mut guard_mind = Mind::new(at, 0x1, (false, true), Some(4), [70.0, 180.0], (205, 2));
    guard_mind.side = 2;
    assert!(guard_mind.send_at_hero());
    let reach = minds::reach_f32(guard_mind.thinks.size(), minds::SIZE);
    app.world_mut().spawn((
        Transform::from_translation(at + Vec3::new(3.0 * reach, 0.0, 0.0)),
        Body::standing(),
    ));
    app.world_mut().spawn((
        first_mind,
        Transform::from_translation(at),
        InTheWay::of(0, 0, upper),
        crate::buildings::Layered {
            building: None,
            layer: 1,
            open: false,
        },
        crate::fight::Health {
            current: 50,
            most: 50,
            level: 1,
        },
    ));
    let guard = app
        .world_mut()
        .spawn((
            guard_mind,
            Transform::from_translation(at + Vec3::new(0.0, 0.0, 60.0)),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
            crate::fight::Health {
                current: 20,
                most: 50,
                level: 1,
            },
        ))
        .id();
    let placed = (0..10).find_map(|_| {
        app.update();
        walk_level(&app, guard)
    });
    assert_eq!(placed, Some(upper));
}

#[test]
fn a_child_running_after_the_hero_joins_a_playmate_and_a_standing_one_keeps_the_hero() {
    // docs/re/ai.md, "Children and jugglers" (`0x4EE820`, #5573, #5569): a child running after
    // the hero within 599 rounded of a playing child switches its partner to the player, while one
    // standing beside the hero keeps the hero, and one at 599.6 is too far.
    let here = at_cell(10.0, 10.0);
    let leader_at = here + Vec3::new(300.0, 0.0, 0.0);
    let child_mind = |flags| {
        let mut mind = Mind::new(
            leader_at,
            flags,
            (true, true),
            None,
            [70.0, 180.0],
            (702, 3),
        );
        mind.active = true;
        mind
    };
    let mut nearest = Nearest::default();
    nearest.looked = true;
    nearest.hostiles.push(Entity::PLACEHOLDER);
    nearest.distance = 100.0;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(open_field())
        .add_systems(Update, behave);
    // Open field has no settlement bit on the hero's cell, so the leader always plays (`Child::Plays`).
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(here), Body::standing()))
        .id();
    let leader = app
        .world_mut()
        .spawn((
            child_mind(0x8),
            Transform::from_translation(leader_at),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Running after the hero within 500 of `leader`: switches partner to `leader`.
    let mut running_mind = child_mind(0x8);
    running_mind.partner = Some(hero);
    let running = app
        .world_mut()
        .spawn((
            running_mind,
            Transform::from_translation(leader_at + Vec3::new(500.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            Walk::run(here, None, 180.0),
        ))
        .id();
    // Standing in danger > 500 from the hero (within 250 of `leader`): keeps `hero`.
    let mut standing_mind = child_mind(0x2000);
    standing_mind.partner = Some(hero);
    let standing = app
        .world_mut()
        .spawn((
            standing_mind,
            Transform::from_translation(here + Vec3::new(550.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Idle child at 599.4 from `leader` joins `leader`, idle child at 599.6 does not (rounded <= 599).
    let mut near_mind = child_mind(0x8);
    near_mind.active = false;
    let near = app
        .world_mut()
        .spawn((
            near_mind,
            Transform::from_translation(leader_at + Vec3::new(599.4, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    let mut far_mind = child_mind(0x8);
    far_mind.active = false;
    let far = app
        .world_mut()
        .spawn((
            far_mind,
            Transform::from_translation(leader_at + Vec3::new(599.6, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Mind>(running).unwrap().partner,
        Some(leader)
    );
    assert_eq!(
        app.world().get::<Mind>(standing).unwrap().partner,
        Some(hero)
    );
    assert_eq!(app.world().get::<Mind>(near).unwrap().partner, Some(leader));
    assert_eq!(app.world().get::<Mind>(far).unwrap().partner, None);
}

#[test]
fn a_peaceful_horse_trader_with_a_stabled_horse_stays_when_struck() {
    // docs/re/ai.md, "Foes among the creatures" (#5574): a peaceful creature on foot that owns a
    // stabled horse has a horse link (`+0x570`) and does not run off when struck, while one
    // without a horse does.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::fight::Hit>()
        .init_resource::<Minds>()
        .add_systems(Update, run_off);
    let world = app.world_mut();
    let foe = world
        .spawn((
            Transform::from_xyz(100.0, 0.0, 0.0),
            crate::fight::Health {
                current: 50,
                most: 100,
                level: 1,
            },
        ))
        .id();
    let fighter = |world: &mut World, name: Option<&str>| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x4000,
            (false, true),
            None,
            [70.0, 180.0],
            (640, 3),
        );
        mind.side = 7;
        assert!(!mind.hostile() && mind.send_at(foe));
        let mut entity = world.spawn((mind, Transform::default(), InTheWay::of(0, 0, None)));
        if let Some(name) = name {
            entity.insert(crate::npcs::ScriptName(name.into()));
        }
        entity.id()
    };
    let trader = fighter(world, Some("StableMaster"));
    let plain = fighter(world, Some("OtherNpc"));
    world.spawn(crate::stables::Stabled {
        trader: "stablemaster".into(),
    });
    for target in [trader, plain] {
        world.write_message(crate::fight::Hit {
            attacker: foe,
            target,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: None,
            kind: crate::fight::Kind::Plain,
            word: crate::fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
        });
    }
    app.update();
    assert!(app.world().get::<Walk>(trader).is_none());
    assert!(app.world().get::<Walk>(plain).is_some());
}

#[test]
fn a_walking_creatures_next_point_comes_from_its_ways_point_1() {
    // docs/re/ai.md (`0x4DAB44`, #5581): `Walk::next_point` returns point 1 of a planned multi-cell
    // way, not the walk's end, and falls back to the leg/target for a straight course.
    let start = at_cell(10.0, 10.0);
    let end = at_cell(16.0, 10.0);
    let way = vec![
        ((10, 10), (None, 0, false)),
        ((12, 10), (None, 0, false)),
        ((16, 10), (None, 0, false)),
    ];
    let planned = paths::Planned::new(end, end, paths::Course::Way(way, None), start);
    let walk = Walk::run(end, None, 180.0).with_course(planned);
    let point_1 = at_cell(12.0, 10.0);
    assert!((walk.next_point() - point_1).xz().length() < 0.01);
    assert!((walk.target() - end).xz().length() < 0.01);
    let straight = paths::Planned::new(end, end, paths::Course::Straight(start.xz()), start);
    let walk = Walk::run(end, None, 180.0).with_course(straight);
    assert!((walk.next_point() - end).xz().length() < 0.01);
}

#[test]
fn a_townsperson_within_350_of_a_closed_door_leaves_it_out_at_its_next_decision() {
    // docs/re/ai.md, "Houses and doors", "The door left out" (`0x4F1056`, `0x4F10B1`, #5652):
    // a townsperson within 350 of a door that stays closed after its open request keeps that door
    // in `+0x124` (`Mind::door`) and leaves it out at its next decision, choosing another door.
    use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};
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
    let layer_cell = LayerCell {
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
        layers: vec![Layer {
            x: 10,
            y: 10,
            width: 31,
            height: 31,
            cells: vec![layer_cell; 31 * 31],
        }],
        buildings: vec![Building {
            cell: 20 * 64 + 20,
            floors: vec![1],
            heights: vec![0],
            open: false,
        }],
    });
    let here = at_cell(20.0, 20.0);
    let mut nearest = Nearest::default();
    nearest.looked = true;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(Clock::at(22, 0))
        .init_resource::<Daemon>()
        .insert_resource(heights)
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(here), Body::standing()));
    let latched = app
        .world_mut()
        .spawn((
            Object {
                at: here + Vec3::new(100.0, 0.0, 0.0),
                level: None,
            },
            Door::for_test(false),
        ))
        .id();
    let second = app
        .world_mut()
        .spawn((
            Object {
                at: here + Vec3::new(250.0, 0.0, 0.0),
                level: None,
            },
            Door::for_test(true),
        ))
        .id();
    let mut mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    mind.active = true;
    let folk = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(here),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Run until the evening's way rolls to go in: tries the nearest door (`latched`), writes
    // `+0x124`, requests `Swing::to(true)`, and does not walk through the closed door.
    for _ in 0..30 {
        app.update();
        if app.world().get::<Mind>(folk).unwrap().door == Some(latched) {
            break;
        }
        app.world_mut().entity_mut(folk).remove::<Walk>();
    }
    assert_eq!(app.world().get::<Mind>(folk).unwrap().door, Some(latched));
    assert!(
        app.world()
            .get::<Swing>(latched)
            .is_some_and(|swing| swing.open)
    );
    assert!(app.world().get::<Walk>(folk).is_none());
    // `latched` stays closed (`open == false`): next evening go-in leaves `latched` out and picks
    // `second`.
    app.world_mut().entity_mut(latched).remove::<Swing>();
    for _ in 0..30 {
        app.update();
        if app.world().get::<Mind>(folk).unwrap().door == Some(second) {
            break;
        }
        app.world_mut().entity_mut(folk).remove::<Walk>();
    }
    assert_eq!(app.world().get::<Mind>(folk).unwrap().door, Some(second));
    assert!(app.world().get::<Walk>(folk).is_some());
}

#[test]
fn a_child_in_danger_runs_off_and_a_creature_partner_follower_stands() {
    // docs/re/ai.md, "Partners"; docs/decisions/ai.md, "A follower of a creature partner in
    // danger stands" (#5657).
    let here = at_cell(20.0, 20.0);
    let mut nearest = Nearest::default();
    nearest.hostiles.push(Entity::PLACEHOLDER);
    nearest.distance = 100.0;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(open_field())
        .add_systems(Update, behave);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(here), Body::standing()))
        .id();
    let partner = app
        .world_mut()
        .spawn((
            Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
            Transform::from_translation(here + Vec3::new(0.0, 0.0, 400.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Child following hero (flags without 0x8 so open_field's non-settlement ground keeps partner)
    // at 220 from hero in danger -> runs 700 beyond itself.
    let mut child_mind = Mind::new(here, 0x2000, (true, true), None, [70.0, 180.0], (702, 3));
    child_mind.partner = Some(hero);
    let child_at = here + Vec3::new(220.0, 0.0, 0.0);
    let child = app
        .world_mut()
        .spawn((
            child_mind,
            Transform::from_translation(child_at),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Follower of a creature partner at 220 in danger -> stands, partner kept.
    let mut folk_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    folk_mind.partner = Some(partner);
    let folk = app
        .world_mut()
        .spawn((
            folk_mind,
            Transform::from_translation(here + Vec3::new(220.0, 0.0, 400.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    let child_walk = app
        .world()
        .get::<Walk>(child)
        .expect("child runs off from hero in danger");
    assert!(child_walk.runs());
    assert!(
        (child_walk.target() - (child_at + Vec3::new(700.0, 0.0, 0.0)))
            .xz()
            .length()
            < 1.0
    );
    assert_eq!(app.world().get::<Mind>(child).unwrap().partner, Some(hero));
    assert!(app.world().get::<Walk>(folk).is_none());
    assert_eq!(
        app.world().get::<Mind>(folk).unwrap().partner,
        Some(partner)
    );
}

#[test]
fn a_fidgeting_follower_orders_no_walk_and_a_meeting_stops_a_fighting_partner() {
    // docs/re/ai.md, "Partners" (`0x4EF4BD`, `0x54E6D0`, #5659).
    let here = at_cell(20.0, 20.0);
    let rng = (0..)
        .map(|seed| Rng::of(3, 4, seed))
        .find(|rng| rng.clone().below(2) == 0)
        .unwrap();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng,
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(open_field())
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(here), Body::standing()));
    let partner = app
        .world_mut()
        .spawn((
            Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
            Transform::from_translation(here),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Fidgeting follower 300 off -> orders no walk, forgets partner.
    let mut fidget_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    fidget_mind.partner = Some(partner);
    let fidgeter = app
        .world_mut()
        .spawn((
            fidget_mind,
            Transform::from_translation(here + Vec3::new(300.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            crate::npcs::ScriptClip::fidget(8),
        ))
        .id();
    // Fighting partner at 170 from a meeting follower -> meeting stops it out of its fight.
    let mut fighter_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    assert!(fighter_mind.send_at_hero());
    let fighter = app
        .world_mut()
        .spawn((
            fighter_mind,
            Transform::from_translation(here + Vec3::new(0.0, 0.0, 200.0)),
            InTheWay::of(0, 0, None),
            Walk::run(here, None, 180.0),
            crate::fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
        ))
        .id();
    let mut meeter_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    meeter_mind.partner = Some(fighter);
    let meeter = app
        .world_mut()
        .spawn((
            meeter_mind,
            Transform::from_translation(here + Vec3::new(170.0, 0.0, 200.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    assert!(app.world().get::<Walk>(fidgeter).is_none());
    assert_eq!(app.world().get::<Mind>(fidgeter).unwrap().partner, None);
    assert!(app.world().get::<Talks>(meeter).is_some());
    assert!(!app.world().get::<Mind>(fighter).unwrap().fighting());
    assert!(app.world().get::<Walk>(fighter).is_none());
}

#[test]
fn a_follower_walks_onto_its_partners_floor_and_steps_off_to_a_rolled_floor() {
    // docs/re/ai.md, "Partners", "The walk", "The step-off" (`0x4EF6E4`, `0x4EF63C`, #5661).
    use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};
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
    let layer_cell = LayerCell {
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let layer = || Layer {
        x: 5,
        y: 5,
        width: 40,
        height: 40,
        cells: vec![layer_cell; 40 * 40],
    };
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![cell; SIDE * SIDE],
        statics: Vec::new(),
        layers: vec![layer(), layer()],
        buildings: vec![Building {
            cell: 20 * 64 + 20,
            floors: vec![1, 2],
            heights: vec![0, 100],
            open: false,
        }],
    });
    let floor1 = heights.floor_level((20, 20), 1);
    let floor2 = heights.floor_level((20, 20), 2);
    assert!(floor1.is_some() && floor2.is_some());
    let here = at_cell(20.0, 20.0);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(heights)
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(here), Body::standing()));
    let partner = app
        .world_mut()
        .spawn((
            Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
            Transform::from_translation(here),
            InTheWay::of(0, 0, floor1),
        ))
        .id();
    let mut walker_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    walker_mind.partner = Some(partner);
    let walker = app
        .world_mut()
        .spawn((
            walker_mind,
            Transform::from_translation(here + Vec3::new(300.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    let mut stepper_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    stepper_mind.partner = Some(partner);
    let stepper = app
        .world_mut()
        .spawn((
            stepper_mind,
            Transform::from_translation(here + Vec3::new(40.0, 0.0, 0.0)),
            InTheWay::of(0, 0, floor2),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Walk>(walker).unwrap().onto_level(),
        Some(floor1)
    );
    let mut seen_floors = std::collections::HashSet::new();
    for seed in 1..40 {
        app.world_mut().entity_mut(stepper).remove::<Walk>();
        app.world_mut().resource_mut::<Minds>().rng = crate::seed::dice(seed);
        app.update();
        let onto = app
            .world()
            .get::<Walk>(stepper)
            .expect("steps off on floor 2")
            .onto_level()
            .expect("onto set");
        seen_floors.insert(onto);
    }
    assert!(seen_floors.contains(&None));
    assert!(seen_floors.contains(&floor1));
    assert!(seen_floors.contains(&floor2));
}

#[test]
fn a_follower_within_150_with_no_step_off_point_stands_without_meeting() {
    // docs/re/ai.md, "Partners", "The step-off" (`0x4EF565`, `0x4F00B4`, #5662).
    let here = at_cell(20.0, 20.0);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(Heights::default())
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(here), Body::standing()));
    let partner = app
        .world_mut()
        .spawn((
            Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
            Transform::from_translation(here),
            InTheWay::of(0, 0, None),
        ))
        .id();
    let mut mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    mind.partner = Some(partner);
    let folk = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(here + Vec3::new(120.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Mind>(folk).unwrap().partner,
        Some(partner)
    );
    assert!(app.world().get::<Talks>(folk).is_none());
    assert!(app.world().get::<Walk>(folk).is_none());
}

#[test]
fn a_partner_acting_in_strike_cast_or_art_puts_its_follower_in_danger_and_gone_is_forgotten() {
    // docs/re/ai.md, "Partners", "The danger" (`0x4EF373`–`0x4EF455`, #5664);
    // docs/decisions/ai.md, "A townsperson forgets a gone, dead or off-timer partner" (#5665).
    let here = at_cell(20.0, 20.0);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(open_field())
        .add_systems(Update, behave);
    let hero = app
        .world_mut()
        .spawn((
            Transform::from_translation(here),
            Body::standing(),
            crate::attack::Striking::stand_in(),
        ))
        .id();
    // Creature partner casting a spell (AI state 6) with `mind.fighting() == false`.
    let caster = app
        .world_mut()
        .spawn((
            Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
            Transform::from_translation(here),
            InTheWay::of(0, 0, None),
            crate::creature_casts::Casting::new(7, 0, hero, here),
        ))
        .id();
    let mut folk_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    folk_mind.partner = Some(caster);
    let folk = app
        .world_mut()
        .spawn((
            folk_mind,
            Transform::from_translation(here + Vec3::new(600.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Child following a striking hero 600 off -> stands in danger too.
    let mut child_mind = Mind::new(here, 0x2000, (true, true), None, [70.0, 180.0], (702, 3));
    child_mind.partner = Some(hero);
    let child = app
        .world_mut()
        .spawn((
            child_mind,
            Transform::from_translation(here + Vec3::new(0.0, 0.0, 600.0)),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    assert!(app.world().get::<Walk>(folk).is_none());
    assert_eq!(app.world().get::<Mind>(folk).unwrap().partner, Some(caster));
    assert!(app.world().get::<Walk>(child).is_none());
    assert_eq!(app.world().get::<Mind>(child).unwrap().partner, Some(hero));
    // Once `caster` is despawned, `folk` forgets it at once (#5665).
    app.world_mut().despawn(caster);
    app.update();
    assert_eq!(app.world().get::<Mind>(folk).unwrap().partner, None);
}

#[test]
fn a_child_following_the_hero_takes_her_last_steps_gait_and_dialogue_follower_checks_icon() {
    // docs/re/ai.md, "Partners", "The gait" (#5695) and "The meeting" (`0x4FC588`, #5658).
    let here = at_cell(20.0, 20.0);
    let rng = (0..)
        .map(|seed| Rng::of(3, 4, seed))
        .find(|rng| rng.clone().below(2) == 0)
        .unwrap();
    let run_case = |body: Body, shift_held: bool| -> bool {
        let mut keys = ButtonInput::<KeyCode>::default();
        if shift_held {
            keys.press(KeyCode::ShiftLeft);
        }
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: rng.clone(),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .insert_resource(keys)
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(open_field())
            .add_systems(Update, behave);
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(here), body))
            .id();
        let mut child_mind = Mind::new(here, 0x2000, (true, true), None, [70.0, 180.0], (702, 3));
        child_mind.partner = Some(hero);
        let child = app
            .world_mut()
            .spawn((
                child_mind,
                Transform::from_translation(here + Vec3::new(300.0, 0.0, 0.0)),
                InTheWay::of(0, 0, None),
            ))
            .id();
        app.update();
        app.world()
            .get::<Walk>(child)
            .expect("child follows")
            .runs()
    };
    // Standing after a run with Shift held now -> runs; no step taken yet -> walks (#5695).
    assert!(run_case(Body::stood_after(crate::hero::Gait::Run), true));
    assert!(!run_case(Body::standing(), false));

    // Dialogue follower meeting a partner with icon 13 (blocked) vs 126 (allowed) (#5658).
    let meets_icon = |talk_name: &str| -> bool {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: rng.clone(),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(open_field())
            .insert_resource(Npcs::with_icons(&[("low", 13), ("open_quest", 126)]))
            .add_systems(Update, behave);
        app.world_mut()
            .spawn((Transform::from_translation(here), Body::standing()));
        let partner = app
            .world_mut()
            .spawn((
                Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3)),
                Transform::from_translation(here),
                InTheWay::of(0, 0, None),
                crate::npcs::Talk(talk_name.into()),
            ))
            .id();
        let mut folk_mind = Mind::new(here, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
        folk_mind.dialogue = true;
        folk_mind.partner = Some(partner);
        let folk = app
            .world_mut()
            .spawn((
                folk_mind,
                Transform::from_translation(here + Vec3::new(170.0, 0.0, 0.0)),
                InTheWay::of(0, 0, None),
            ))
            .id();
        app.update();
        app.world().get::<Talks>(folk).is_some()
    };
    assert!(!meets_icon("low"));
    assert!(meets_icon("open_quest"));
}

#[test]
fn a_strolling_guard_walks_past_90_until_woken_into_state_2() {
    // docs/re/ai.md, "The guards' mode on a hostile creature" (`0x4EFCFA`, `0x4EFC5D`,
    // `0x544401`–`0x54440F`): a guard's stroll leaves it in the AI's state 0 (`active = false`),
    // so it walks past 90 from its post until woken back into state 2, then turns back.
    let mut app = App::new();
    let mut nearest = Nearest::default();
    nearest.hero_idle = true;
    let mut tick = crate::frame::WorldTick::default();
    tick.seconds = Some(0.1);
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .init_resource::<Heights>()
        .insert_resource(tick)
        .insert_resource(FightRules::default())
        .insert_resource(crate::fight::Experience::default())
        .add_systems(Update, (think, behave).chain());
    let post = Vec3::new(1_000.0, 0.0, 1_000.0);
    app.world_mut().spawn((
        Transform::from_translation(post + Vec3::new(200.0, 0.0, 0.0)),
        Body::standing(),
    ));
    let mut mind = Mind::new(post, 0x4000, (false, false), None, [70.0, 180.0], (76, 7));
    mind.active = false;
    let far_target = post + Vec3::new(180.0, 0.0, 0.0);
    let guard = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(post + Vec3::new(100.0, 0.0, 0.0)),
            InTheWay::of(0, 0, None),
            Layered::of(&Heights::default(), None, 0),
            Walk::to(far_target, None, 70.0),
        ))
        .id();
    // Without a wake (`looked = false`), the strolling guard stays in state 0 and walks past 90.
    app.update();
    assert!(!app.world().get::<Mind>(guard).unwrap().active);
    assert_eq!(app.world().get::<Walk>(guard).unwrap().target(), far_target);
    // Once the hero's look wakes it, `think` restores state 2 (`active = true`), `behave` turns
    // it back to its post, and that walk leaves it in state 0 (`active = false`) again.
    app.world_mut().resource_mut::<Nearest>().looked = true;
    app.update();
    assert_eq!(app.world().get::<Walk>(guard).unwrap().target(), post);
    assert!(!app.world().get::<Mind>(guard).unwrap().active);
}

#[test]
fn townsperson_far_dormancy_remeasures_distance_after_put_in_house() {
    // docs/re/ai.md, "A behaviour's far dormancy" (`0x4F0ADC`, `0x4F0BA0`): a townsperson put
    // into a house at dusk sets its far-dormancy timer from the house's distance to the hero.
    use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};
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
    let layer_cell = LayerCell {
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
        layers: vec![Layer {
            x: 0,
            y: 0,
            width: u32::try_from(SIDE).unwrap(),
            height: u32::try_from(SIDE).unwrap(),
            cells: vec![layer_cell; SIDE * SIDE],
        }],
        buildings: vec![Building {
            cell: 5 * 64 + 47,
            floors: vec![1],
            heights: vec![0],
            open: false,
        }],
    });
    let hero_at = at_cell(5.0, 5.0);
    let folk_at = at_cell(20.0, 5.0); // ~805 from hero (> 600 at zoom 1.0)
    let door_at = at_cell(47.0, 5.0); // ~1,449 from folk (<= 1,500), ~2,254 from hero
    let mut nearest = Nearest::default();
    nearest.looked = true;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(Clock::at(22, 0))
        .init_resource::<Daemon>()
        .insert_resource(heights)
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(hero_at), Body::standing()));
    app.world_mut().spawn((
        Object {
            at: door_at,
            level: None,
        },
        Door::for_test(true),
    ));
    let mut mind = Mind::new(folk_at, 0x8, (true, true), None, [70.0, 180.0], (640, 3));
    mind.active = true;
    let folk = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(folk_at),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    let mut mind = app.world().get::<Mind>(folk).unwrap().clone();
    let put = app.world().get::<PutAt>(folk).expect("put into house");
    assert!(!mind.active && !mind.awake());
    let house_d = (put.at - hero_at).xz().length().round();
    let old_d = (folk_at - hero_at).xz().length().round();
    let whole_house = (house_d / 250.0).floor();
    let whole_old = (old_d / 250.0).floor();
    assert!(
        whole_house >= whole_old + 4.0,
        "{whole_house} vs {whole_old}"
    );
    // Timer fires once `whole_house − r/3` seconds are counted (`r` in 1..=10).
    let mut rng = crate::seed::dice(9);
    let mut counted = 0.0;
    while !mind.awake() && counted < 20.0 {
        mind.run_timer(0.05, (false, false), &mut rng);
        counted += 0.05;
    }
    let low = whole_house - 10.0 * 0.333_333_34;
    let high = whole_house - 0.333_333_34;
    assert!(
        counted >= low - 0.1 && counted <= high + 0.1,
        "fired after {counted:.2} s, expected in [{low:.2}, {high:.2}] (old would be ~{whole_old})"
    );
}

#[test]
fn crab_163_class_0_does_not_run_townsfolk_behaviour_or_teleport_at_dusk() {
    use opensacred_data::world::{Building, Cell, Layer, LayerCell, Sector};
    const SIDE: usize = 64;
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
    let layer_cell = LayerCell {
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
        layers: vec![Layer {
            x: 0,
            y: 0,
            width: u32::try_from(SIDE).unwrap(),
            height: u32::try_from(SIDE).unwrap(),
            cells: vec![layer_cell; SIDE * SIDE],
        }],
        buildings: vec![Building {
            cell: 5 * 64 + 47,
            floors: vec![1],
            heights: vec![0],
            open: false,
        }],
    });
    let hero_at = at_cell(5.0, 5.0);
    let crab_at = at_cell(20.0, 5.0); // beyond `is_far` (> 600 at zoom 1.0)
    let door_at = at_cell(47.0, 5.0);
    let mut nearest = Nearest::default();
    nearest.looked = true;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(Clock::at(22, 0))
        .init_resource::<Daemon>()
        .insert_resource(heights)
        .add_systems(Update, behave);
    app.world_mut()
        .spawn((Transform::from_translation(hero_at), Body::standing()));
    app.world_mut().spawn((
        Object {
            at: door_at,
            level: None,
        },
        Door::for_test(true),
    ));
    let mut mind = Mind::new(crab_at, 0, (true, false), None, [70.0, 180.0], (163, 0));
    mind.still = true;
    assert!(mind.is_townsperson());
    mind.active = true;
    let crab = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(crab_at),
            InTheWay::of(0, 0, None),
        ))
        .id();
    app.update();
    assert!(app.world().get::<PutAt>(crab).is_none());
    assert!(app.world().get::<Walk>(crab).is_none());
    assert!(app.world().get::<Plays>(crab).is_none());
    assert_eq!(app.world().get::<Mind>(crab).unwrap().activity, 0);
}

#[test]
fn specials_clock_counts_from_the_runs_first_decision() {
    // docs/re/ai.md, "The casters' deadline" (`0x4D4EC0`–`0x4D4EF1`): the clock starts at 0 at the
    // first specials decision of a run, not from program start.
    let mut minds = Minds::default();
    assert_eq!(minds.specials_elapsed(100.0), 0.0);
    assert_eq!(minds.specials_clock(100.0), 0.0);
    assert_eq!(minds.specials_clock(112.5), 12.5);
    assert_eq!(minds.specials_elapsed(112.5), 12.5);
}

#[test]
fn a_guard_woken_in_mid_strike_switches_foe_or_cuts_its_strike_when_returning_to_post() {
    // docs/re/ai.md, "The guards' mode on a hostile creature" (`0x4EF150`, #5909): a guard woken
    // mid-strike switches to a hostile within 500 and keeps its strike running, or cuts its strike
    // and leaves its fight when strolling / walking home with no hostile within 500.
    let mut app = App::new();
    let mut nearest = Nearest::default();
    nearest.hero_idle = true;
    app.add_plugins(MinimalPlugins)
        .insert_resource(Minds {
            rng: crate::seed::dice(1),
            specials_origin: None,
        })
        .init_resource::<Crowd>()
        .insert_resource(nearest)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Clock>()
        .init_resource::<Daemon>()
        .insert_resource(open_field())
        .add_systems(Update, behave);
    let post = at_cell(10.0, 10.0);
    app.world_mut().spawn((
        Transform::from_translation(post + Vec3::X * 200.0),
        Body::standing(),
    ));
    let old_foe = app.world_mut().spawn_empty().id();
    let new_foe_mind = Mind::new(post, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
    let new_foe = app
        .world_mut()
        .spawn((
            new_foe_mind,
            Transform::from_translation(post + Vec3::X * 200.0),
            InTheWay::of(0, 0, None),
        ))
        .id();
    // Case 1: guard woken mid-strike with a hostile within 500 switches its foe and keeps striking.
    let mut guard_with_foe = Mind::new(post, 0x4000, (false, false), None, [70.0, 180.0], (76, 7));
    assert!(guard_with_foe.send_at(old_foe));
    guard_with_foe.active = true;
    let switching = app
        .world_mut()
        .spawn((
            guard_with_foe,
            Transform::from_translation(post),
            InTheWay::of(0, 0, None),
            Strikes::at(old_foe, 0),
        ))
        .id();
    // Case 2: guard woken mid-strike far from its post with no hostile within 500 walks home,
    // cutting its strike and leaving its fight.
    let far_post = at_cell(24.0, 10.0);
    let mut guard_alone = Mind::new(
        far_post,
        0x4000,
        (false, false),
        None,
        [70.0, 180.0],
        (76, 7),
    );
    assert!(guard_alone.send_at(old_foe));
    guard_alone.active = true;
    let returning = app
        .world_mut()
        .spawn((
            guard_alone,
            Transform::from_translation(far_post + Vec3::X * 200.0),
            InTheWay::of(0, 0, None),
            Strikes::at(old_foe, 0),
        ))
        .id();
    app.update();
    let switched_mind = app.world().get::<Mind>(switching).unwrap();
    assert_eq!(switched_mind.foe(), Some(new_foe));
    assert!(switched_mind.fighting());
    assert!(app.world().get::<Strikes>(switching).is_some());

    let returned_mind = app.world().get::<Mind>(returning).unwrap();
    assert!(!returned_mind.fighting() && returned_mind.foe().is_none());
    assert!(app.world().get::<Strikes>(returning).is_none());
    assert!(app.world().get::<Walk>(returning).is_some());
}

#[test]
fn face_skips_queued_talkers() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).add_systems(Update, face);
    app.world_mut().spawn((
        Body::standing(),
        Transform::from_translation(Vec3::new(0.0, 0.0, 100.0)),
    ));
    let mind = || Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3));
    let queued = app
        .world_mut()
        .spawn((
            Transform::default(),
            mind(),
            crate::npcs::Talk("dlg".into()),
            crate::npcs::ScriptQueue::default(),
        ))
        .id();
    let free = app
        .world_mut()
        .spawn((
            Transform::default(),
            mind(),
            crate::npcs::Talk("dlg".into()),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<Transform>(queued).unwrap().rotation,
        Quat::IDENTITY
    );
    assert_ne!(
        app.world().get::<Transform>(free).unwrap().rotation,
        Quat::IDENTITY
    );
}

#[test]
fn mirrored_step_back_preserves_mode_15_while_step_off_keeps_no_distance_stop() {
    // #6136: `Pursues::StepsBack` preserves the prior walk's mode 15 tracked target and `R` when
    // mirroring a moving creature (`0x4E4677`, `0x598915`), while a standing `step_off` keeps no
    // distance stop (`tracks == None`, default `within == ARRIVED`).
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, crate::groups::GroupsPlugin))
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<crate::frame::WorldTick>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    let origin = at_cell(10.0, 10.0);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(origin), Body::standing()))
        .id();
    let layered = crate::buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    let make_mind = || {
        let mut m = Mind::new(origin, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
        m.side = 2;
        assert!(m.send_at_hero());
        m
    };
    let reach = minds::reach_f32(make_mind().thinks.size(), minds::SIZE);
    let near = origin + Vec3::X * (reach * 0.3);

    // 1. Standing creature `< lo` -> `step_off`: backwards walk with no tracked target.
    let standing = app
        .world_mut()
        .spawn((
            make_mind(),
            Transform::from_translation(near),
            InTheWay::of(0, 0, None),
            layered,
        ))
        .id();
    // 2. Second creature starts standing `< lo`; tick 1 sets `stepped = true` via `step_off`,
    // then inserting a mode 15 `ComesOn` walk (`tracks = Some(hero)`, `within = reach`) and
    // ticking again invokes `mirrored`, which must preserve `tracks = Some(hero)` and
    // `within = reach`.
    let mirrored = app
        .world_mut()
        .spawn((
            make_mind(),
            Transform::from_translation(near),
            InTheWay::of(0, 0, None),
            layered,
        ))
        .id();
    app.update();
    let step_off_walk = app.world().get::<Walk>(standing).expect("step_off walk");
    assert!(step_off_walk.is_backwards());
    assert_eq!(step_off_walk.tracks(), None);
    assert!((step_off_walk.within_distance() - crate::hero::ARRIVED).abs() < 1e-3);

    app.world_mut().entity_mut(mirrored).insert(
        Walk::run(origin, None, 180.0)
            .within(reach)
            .coming_on()
            .tracking(hero),
    );
    app.update();
    let mirrored_walk = app.world().get::<Walk>(mirrored).expect("mirrored walk");
    assert!(mirrored_walk.is_backwards());
    assert_eq!(mirrored_walk.tracks(), Some(hero));
    assert!((mirrored_walk.within_distance() - reach).abs() < 1e-3);
}

#[test]
fn way_onto_uses_target_floor_for_long_leg_and_respects_wide_radius() {
    // #6129: (1) `ai::way_onto` tests `ways::nearer` on `heights.on_floor(cell, floor)` so a
    // >25-cell path from floor 1 of `Heights::built_house()` to outside ground `onto = Some(None)`
    // succeeds instead of collapsing to `k = 2` inside floor 1; (2) `way_onto_wide` with
    // `radius > 0` rejects a 1-cell gap in a wall outside the 5×5 marks.
    let house = Heights::built_house();
    let floor1 = Some((0, 0, 1));
    assert!(way_onto(
        at_cell(5.0, 5.0),
        floor1,
        (spot(at_cell(5.0, 35.0)), Some(None)),
        &house,
    ));

    let mut heights = walled();
    heights.free((10, 10), None);
    let from = at_cell(10.0, 4.0);
    let across = spot(at_cell(10.0, 15.0));
    assert!(way_onto_wide(from, None, (across, None), 0, &heights));
    assert!(!way_onto_wide(from, None, (across, None), 1, &heights));
}

#[test]
fn way_onto_succeeds_for_closed_target_with_open_neighbour_and_adjacent() {
    // #6155 (`0x4F8560`): `ai::way_onto` / `way_to` asks `paths::goal`, so a closed cell with a
    // reachable open neighbour (or already adjacent on the same floor) returns `true`, while a
    // closed cell sealed off from every neighbour returns `false`.
    let mut heights = open_field();
    heights.occupy((6, 5), None);
    assert!(way_to(
        at_cell(2.0, 5.0),
        None,
        spot(at_cell(6.0, 5.0)),
        &heights
    ));
    assert!(way_to(
        at_cell(5.0, 5.0),
        None,
        spot(at_cell(6.0, 5.0)),
        &heights
    ));
    let walled = walled();
    assert!(!way_to(
        at_cell(10.0, 4.0),
        None,
        spot(at_cell(10.0, 15.0)),
        &walled
    ));
}

#[test]
fn strike_chain_requires_straight_way_to_target_or_targets_group() {
    // #6156 (`0x4DB8A0`): melee strike chaining tests a straight way (`0x4FCC80`, own id, flag 0)
    // to the target (`0x4DB946`) or else to a living member of the target's group (`0x4DBA7C`).
    use opensacred_data::world::{Cell, SIDE, Sector};
    let walkable = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let wall = Cell {
        ground: 0x01,
        ..walkable.clone()
    };
    let mut cells = vec![walkable; SIDE * SIDE];
    for y in 16..=24 {
        cells[y * SIDE + 12] = wall.clone();
    }
    let make_heights = || {
        let mut heights = Heights::default();
        heights.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: cells.clone(),
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        });
        heights
    };
    let seed = (0_u32..1000)
        .find(|&s| Rng::of(s, 0, 0).below(4) == 0)
        .expect("seed rolling 0 mod 4");
    let run_case = |with_group_mate: bool| {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, crate::groups::GroupsPlugin))
            .add_message::<crate::voices::Speak>()
            .add_message::<Push>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<SwoopPassed>()
            .add_message::<crate::fight::DecidesAtRange>()
            .init_resource::<crate::frame::WorldTick>()
            .insert_resource(Minds {
                rng: Rng::of(seed, 0, 0),
                ..Default::default()
            })
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .insert_resource(make_heights())
            .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
        app.world_mut()
            .resource_mut::<crate::frame::WorldTick>()
            .seconds = Some(0.1);
        let hero_at = at_cell(14.0, 20.0);
        app.world_mut()
            .spawn((Transform::from_translation(hero_at), Body::standing()));
        let layered = crate::buildings::Layered {
            building: None,
            layer: 0,
            open: false,
        };
        let striker_at = crate::iso::ground(11.7, 20.5);
        let mut foe_mind = Mind::new(striker_at, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
        foe_mind.side = 1;
        foe_mind.group = Some(7);
        let mut striker_mind =
            Mind::new(striker_at, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
        striker_mind.side = 2;
        assert!(striker_mind.send_at_hero());
        let reach = minds::reach_f32(striker_mind.size(), foe_mind.size());
        let foe_at = striker_at + Vec3::X * reach;
        assert_eq!(paths::cell_of(striker_at.x, striker_at.z), (11, 20));
        assert!(paths::cell_of(foe_at.x, foe_at.z).0 > 12);
        let foe = app
            .world_mut()
            .spawn((
                foe_mind,
                crate::groups::Listed::default(),
                Transform::from_translation(foe_at),
                InTheWay::of(0, 0, None),
                layered,
            ))
            .id();
        if with_group_mate {
            let mate_at = crate::iso::ground(10.5, 20.5);
            let mut mate_mind =
                Mind::new(mate_at, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
            mate_mind.side = 1;
            mate_mind.group = Some(7);
            app.world_mut().spawn((
                mate_mind,
                crate::groups::Listed::default(),
                Transform::from_translation(mate_at),
                InTheWay::of(0, 0, None),
                layered,
            ));
        }
        striker_mind.foe = Some(foe);
        let striker = app
            .world_mut()
            .spawn((
                striker_mind,
                Transform::from_translation(striker_at),
                InTheWay::of(0, 0, None),
                layered,
                crate::npcs::StrikeEnded,
            ))
            .id();
        app.update();
        app.world().get::<Strikes>(striker).is_some()
    };
    assert!(!run_case(false));
    assert!(run_case(true));
}

#[test]
fn type_56_dasher_straight_way_is_not_blocked_by_intervening_creatures() {
    // #6174 (`0x4D5B20`): type 56 dash straight-way test uses own id (`clear()`), so intervening
    // creatures in a 1-cell corridor do not prevent the dash when `below(11) == 0`.
    use opensacred_data::world::{Cell, SIDE, Sector};
    let walkable = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let wall = Cell {
        ground: 0x01,
        ..walkable.clone()
    };
    let mut cells = vec![walkable; SIDE * SIDE];
    for x in 8..=18 {
        cells[19 * SIDE + x] = wall.clone();
        cells[21 * SIDE + x] = wall.clone();
    }
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let seed = (0_u32..1000)
        .find(|&s| Rng::of(s, 0, 0).below(11) == 0)
        .expect("seed rolling 0 mod 11");
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, crate::groups::GroupsPlugin))
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<crate::frame::WorldTick>()
        .insert_resource(Minds {
            rng: Rng::of(seed, 0, 0),
            ..Default::default()
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(heights)
        .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    let hero_at = at_cell(10.0, 20.0);
    let dasher_at = at_cell(15.0, 20.0);
    app.world_mut()
        .spawn((Transform::from_translation(hero_at), Body::standing()));
    let bystander_a = app.world_mut().spawn_empty().id();
    let bystander_b = app.world_mut().spawn_empty().id();
    {
        let mut crowd = app.world_mut().resource_mut::<Crowd>();
        crowd.add((12, 20), bystander_a, InTheWay::of(0, 0, None));
        crowd.add((13, 20), bystander_b, InTheWay::of(0, 0, None));
    }
    let mut mind = Mind::new(
        dasher_at,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (minds::DASHER, 2),
    );
    mind.side = 2;
    assert!(mind.send_at_hero());
    let dasher = app
        .world_mut()
        .spawn((
            mind,
            Transform::from_translation(dasher_at),
            InTheWay::of(0, 0, None),
            crate::buildings::Layered {
                building: None,
                layer: 0,
                open: false,
            },
        ))
        .id();
    app.update();
    let after = app.world().get::<Transform>(dasher).unwrap().translation;
    assert!(
        after.x < dasher_at.x - 50.0,
        "expected type 56 dasher to dash past corridor bystanders, got {after:?} from {dasher_at:?}"
    );
}

#[test]
fn way_onto_rejects_out_of_world_target_before_leg() {
    let heights = open_field();
    let inside = at_cell(10.0, 10.0);
    // Far out-of-world negative target (>25 cells away so `nearer` would otherwise pull it onto
    // an in-world leg): rejected by `0x4FABE0`'s `0..6400` bounds check.
    let far_negative = Spot::new(-2000.0, 10.0 * crate::iso::CELL);
    assert!(!way_onto(inside, None, (far_negative, None), &heights));
    let far_past_max = Spot::new(6500.0 * crate::iso::CELL, 10.0 * crate::iso::CELL);
    assert!(!way_onto(inside, None, (far_past_max, None), &heights));
    let near_inside = Spot::new(15.0 * crate::iso::CELL, 10.0 * crate::iso::CELL);
    assert!(way_onto(inside, None, (near_inside, None), &heights));
}

#[test]
fn riding_partner_is_stopped_unless_spared_and_non_riding_stop_skips_door_substates() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Nearest>()
        .add_systems(Update, reaim);
    let at = at_cell(10.0, 10.0);
    let target = at + Vec3::X * 50.0;
    let horse = app.world_mut().spawn_empty().id();
    let seat = crate::riding::Seat::Riding {
        horse,
        speeds: [70.0, 180.0],
        offset: Vec3::ZERO,
    };

    // Case 1: riding hero partner without state 1/4/8/12 is stopped when follower ends within
    // `within`.
    let mut body = Body::standing();
    body.send_onto(at + Vec3::X * 300.0, None);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(at), body, seat))
        .id();
    let mut follower_mind = Mind::new(at, 0x400, (false, false), None, [70.0, 180.0], (200, 3));
    follower_mind.partner = Some(hero);
    let follower = app
        .world_mut()
        .spawn((
            Transform::from_translation(at),
            follower_mind,
            Walk::to(target, None, 70.0).within(100.0),
        ))
        .id();
    app.update();
    assert!(app.world().get::<Walk>(follower).is_none());
    assert!(!app.world().get::<Body>(hero).unwrap().ordered());

    // Case 2: riding hero in AI state 12 (`Collects`) is spared while follower's walk still ends.
    app.world_mut()
        .get_mut::<Body>(hero)
        .unwrap()
        .send_onto(at + Vec3::X * 300.0, None);
    app.world_mut()
        .entity_mut(hero)
        .insert(crate::pickup::Collects::seeking());
    app.world_mut()
        .entity_mut(follower)
        .insert(Walk::to(target, None, 70.0).within(100.0));
    app.update();
    assert!(app.world().get::<Walk>(follower).is_none());
    assert!(app.world().get::<Body>(hero).unwrap().ordered());

    // Case 3: non-riding NPC partner stop is skipped when the follower is in door sub-state 2/3
    // (`mind.door.is_some() && mind.entering.is_none()`), and stops once clear of it.
    let partner_npc = app
        .world_mut()
        .spawn((
            Transform::from_translation(at + Vec3::X * 40.0),
            InTheWay::of(0, 0, None),
            Mind::new(at, 0x400, (false, false), None, [70.0, 180.0], (200, 3)),
        ))
        .id();
    let door = app.world_mut().spawn_empty().id();
    let mut door_mind = Mind::new(at, 0x400, (false, false), None, [70.0, 180.0], (200, 3));
    door_mind.partner = Some(partner_npc);
    door_mind.door = Some(door);
    let door_walker = app
        .world_mut()
        .spawn((
            Transform::from_translation(at),
            door_mind,
            Walk::to(at + Vec3::X * 300.0, None, 70.0).within(100.0),
        ))
        .id();
    app.update();
    assert!(
        app.world().get::<Walk>(door_walker).is_some(),
        "non-riding partner stop must be skipped in AI sub-state 2/3"
    );
    app.world_mut().get_mut::<Mind>(door_walker).unwrap().door = None;
    app.update();
    assert!(app.world().get::<Walk>(door_walker).is_none());
}

#[test]
fn own_id_reaches_skips_creatures_but_stops_at_category_4_objects_and_way_onto_gated_enforces_gates()
 {
    let heights = open_field();
    let here = at_cell(30.0, 20.0);
    let target = spot(at_cell(36.0, 20.0));
    let mut world = World::new();
    let guard = world.spawn_empty().id();
    let mut crowd = Crowd::default();
    crowd.add((33, 20), guard, InTheWay::of(0, 0, None));
    assert!(reaches(here, None, target, &heights, Some(&crowd)));

    // Place a 3-cell vertical wall of category-4 objects so the straight-way single-cell detour
    // cannot step around them (`0x4FCC80` + `0x4F7E10`).
    for dy in -1..=1 {
        let obj = world.spawn_empty().id();
        crowd.add((33, 20 + dy), obj, InTheWay::object(None));
    }
    assert!(!reaches(here, None, target, &heights, Some(&crowd)));

    // `way_onto_gated` (`0x4F7710`) enforces unwalkable-start and 1,300-unit townsperson gates.
    let unowned_gate = WayGate {
        exempt_start: false,
        hero_follower: false,
        flags: 0x8,
    };
    let follower_gate = WayGate {
        exempt_start: true,
        hero_follower: true,
        flags: 0x8,
    };
    let far_spot = spot(at_cell(60.0, 20.0)); // > 1,300 units from (30, 20)
    assert!(!way_onto_gated(
        here,
        None,
        (far_spot, None),
        0,
        unowned_gate,
        &heights,
        None,
    ));
    assert!(way_onto_gated(
        here,
        None,
        (far_spot, None),
        0,
        follower_gate,
        &heights,
        None,
    ));
    // Unwalkable start cell (outside open_field at cell (-5, -5) vs inside closed cell):
    let closed_house = Heights::house();
    let wall_pos = at_cell(4.0, 4.0); // wall cell on ground in Heights::house()
    let open_goal = spot(at_cell(5.0, 9.0));
    assert!(!closed_house.walkable_on((4, 4), None));
    assert!(!way_onto_gated(
        wall_pos,
        None,
        (open_goal, None),
        0,
        unowned_gate,
        &closed_house,
        None,
    ));
    assert!(way_onto_gated(
        wall_pos,
        None,
        (open_goal, None),
        0,
        follower_gate,
        &closed_house,
        None,
    ));
}

#[test]
fn wide_way_onto_bypasses_corner_check_on_goal_and_crowd_goal_neighbours() {
    // #7155 (`0x4F8560`, `0x4F9410`): a wide walker (`radius = 1`) reaches a target cell adjacent
    // to water/boulders (`Goal::Cell` marks `to`), and with `crowd` occupying the target cell in a
    // tight corner (`+0x259 = 0`) `Goal::Around` marks the target's walkable eight neighbours so
    // `way_onto_gated` succeeds too.
    use opensacred_data::world::{Cell, SIDE, Sector};
    let mut sector = Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![
            Cell {
                tile: 0,
                overlays: Vec::new(),
                heights: [0; 4],
                light: [255; 4],
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0x40,
            };
            SIDE * SIDE
        ],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    // River/boulder wall at y = 11..=13 with a 3-cell-wide ford at x = 8..=10, plus a 1-cell nook
    // behind the wall at (15, 10) flanked by walls at (14, 10) and (16, 10), so its approach
    // (15, 9) fails `wide_passes(radius=1)` while (15, 8) behind it is wide-passable.
    for y in 11..=13 {
        for x in 0..SIDE {
            if !(8..=10).contains(&x) {
                sector.cells[y * SIDE + x].ground = 0x92;
            }
        }
    }
    sector.cells[10 * SIDE + 14].ground = 0x92;
    sector.cells[10 * SIDE + 16].ground = 0x92;

    let mut heights = Heights::default();
    heights.add(&sector);

    // Target at (12, 10) directly behind the riverbank (11..13, 11): `wide_passes((12, 10), 1)` is
    // false, while (12, 9) behind it is wide-passable.
    let from = at_cell(12.0, 18.0);
    let behind_bank = spot(at_cell(12.0, 10.0));
    assert!(way_onto_wide(from, None, (behind_bank, None), 1, &heights));

    // Target tucked in the 1-cell nook at (15, 10): without `crowd`, `Goal::Cell` marks only
    // (15, 10) so narrow approach (15, 9) rejects a wide walker; with `crowd` occupying (15, 10)
    // (`+0x259 = 0`), `Goal::Around` marks (15, 9) passable so `way_onto_gated` succeeds.
    let nook = spot(at_cell(15.0, 10.0));
    assert!(!way_onto_wide(from, None, (nook, None), 1, &heights));
    let mut world = World::new();
    let (giant, hero) = (world.spawn_empty().id(), world.spawn_empty().id());
    let mut crowd = Crowd::default();
    crowd.add((15, 10), hero, InTheWay::of(0, 0, None));
    let gate = WayGate {
        exempt_start: true,
        hero_follower: false,
        flags: 0x1,
    };
    assert!(way_onto_gated(
        from,
        None,
        (nook, None),
        1,
        gate,
        &heights,
        Some((&crowd, giant)),
    ));
}

#[test]
fn idle_action_stroll_requires_clear_straight_way_before_ordering() {
    // `0x54EA30` tests `0x4FCC80` at `0x54F261` (own id, flag 0) before ordering an idle stroll:
    // on open ground a strolling creature gets a `Walk`, while surrounded by closed cells it does
    // not.
    let run_stroll = |heights: Heights| -> bool {
        let mut app = App::new();
        let mut tick = crate::frame::WorldTick::default();
        tick.seconds = Some(0.5);
        let mut nearest = Nearest::default();
        nearest.looked = true;
        app.add_plugins(MinimalPlugins)
            .insert_resource(Minds {
                rng: crate::seed::dice(42),
                specials_origin: None,
            })
            .init_resource::<Crowd>()
            .insert_resource(nearest)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Clock>()
            .init_resource::<Daemon>()
            .insert_resource(heights)
            .insert_resource(tick)
            .insert_resource(FightRules::default())
            .insert_resource(crate::fight::Experience::default())
            .add_systems(Update, think);
        let at = at_cell(30.0, 20.0);
        // Place hero within `minds::RANGE` and past `WAKES` with `looked = true`, so the hostile
        // creature runs `idle_action` (`0x54EA30`) each tick.
        app.world_mut().spawn((
            Transform::from_translation(at_cell(45.0, 20.0)),
            Body::standing(),
        ));
        let mind = Mind::new(at, 0x1, (false, false), None, [70.0, 180.0], (76, 2));
        let creature = app
            .world_mut()
            .spawn((
                mind,
                Transform::from_translation(at),
                InTheWay::of(0, 0, None),
                Layered::of(&Heights::default(), None, 0),
            ))
            .id();
        for _ in 0..40 {
            app.update();
            if app.world().get::<Walk>(creature).is_some() {
                return true;
            }
        }
        false
    };
    assert!(
        run_stroll(open_field()),
        "open ground should allow idle-action strolls"
    );
    assert!(
        !run_stroll(Heights::default()),
        "unloaded/closed terrain should suppress idle-action strolls via 0x54F261"
    );
}

#[test]
fn pass_terror_checks_effect_855_on_npc_arms() {
    use opensacred_rules::fight::{Bonus, CAGING, ItemValues};
    let mut item = ItemValues::default();
    item.bonuses[0] = Bonus {
        condition: 0,
        effect: CAGING,
        value: 100,
    };
    let mut app = App::new();
    app.init_resource::<Minds>()
        .add_message::<SwoopPassed>()
        .add_systems(Update, pass_terror);
    let target = app
        .world_mut()
        .spawn(crate::npcs::Arms::wearing_values(item))
        .id();
    let flyer = app
        .world_mut()
        .spawn((
            Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 2)),
            Walk::run(Vec3::X, None, 180.0),
        ))
        .id();
    app.world_mut().write_message(SwoopPassed { flyer, target });
    app.update();
    assert!(
        app.world().get::<Walk>(flyer).is_none(),
        "NPC wearing effect 855 should set the swooping flyer down"
    );
    let spawned = app
        .world_mut()
        .query::<&DespawnOnExit<crate::game::AppState>>()
        .iter(app.world())
        .count();
    assert_eq!(
        spawned,
        usize::try_from(minds::PASS_CAGES).unwrap(),
        "effect 855 with value 100 should cage the swooping flyer with PASS_CAGES cages"
    );
}

#[test]
fn mounted_black_rider_turns_mount_by_mount_facing_on_strikes_refused_and_shots() {
    // docs/re/horses.md, "Fighting from horseback" and "The black riders" (`0x4E50CC`,
    // `0x4DCF82`): attacking mounted riders turn their mount by `mount_facing`.
    use opensacred_rules::horses::MountTurn;

    let run = |ranged: bool, offset: Vec3, off_floor: bool, expect_strikes: bool| -> Quat {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<crate::voices::Speak>()
            .add_message::<Push>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::sfx::Blow>()
            .add_message::<SwoopPassed>()
            .add_message::<crate::fight::DecidesAtRange>()
            .init_resource::<Minds>()
            .init_resource::<Crowd>()
            .init_resource::<Nearest>()
            .insert_resource(open_field())
            .add_systems(Update, pursue);
        let hero_at = at_cell(10.0, 10.0);
        let rider_at = hero_at + offset;
        let hero = app
            .world_mut()
            .spawn((Transform::from_translation(hero_at), Body::standing()))
            .id();
        let layered = crate::buildings::Layered {
            building: None,
            layer: 0,
            open: false,
        };
        let horse = app
            .world_mut()
            .spawn((
                Transform::from_translation(rider_at),
                InTheWay::of(0, 0, None),
                layered,
                Mind::new(
                    rider_at,
                    0,
                    (false, false),
                    None,
                    [100.0, 200.0],
                    (minds::BLACK_HORSE, 4),
                ),
            ))
            .id();
        let mut mind = Mind::new(
            rider_at,
            0x1,
            (false, true),
            None,
            [100.0, 200.0],
            (minds::BLACK_RIDER, 2),
        );
        mind.ranged = ranged;
        mind.side = 5;
        mind.thinks.rides = true;
        assert!(mind.send_at_hero());
        let rider = app
            .world_mut()
            .spawn((
                mind,
                Transform::from_translation(rider_at),
                InTheWay::of(0, 0, None),
                layered,
                crate::riding::Seat::Riding {
                    horse,
                    speeds: [100.0, 200.0],
                    offset: Vec3::ZERO,
                },
            ))
            .id();
        if expect_strikes {
            let struck = (0..10).any(|_| {
                app.update();
                app.world().get::<Strikes>(rider).is_some()
            });
            assert!(struck, "ranged={ranged} rider never entered Strikes");
        } else {
            // Stand nearer than the band's lower bound on the same floor first so `pursue`
            // steps back and sets `stepped = true`, then move the hero to another floor and
            // clear `Walk` at `rider_at` so the next tick enters `Pursues::Refused`.
            app.world_mut()
                .get_mut::<Transform>(rider)
                .unwrap()
                .translation = hero_at + Vec3::new(20.0, 0.0, 0.0);
            let stepped = (0..10).any(|_| {
                app.update();
                app.world().get::<Walk>(rider).is_some()
            });
            assert!(stepped, "rider never stepped back before Refused");
            if off_floor {
                app.world_mut()
                    .entity_mut(hero)
                    .insert(Body::standing_on(Some((0, 0, 1))));
            }
            {
                let mut transform = app.world_mut().get_mut::<Transform>(rider).unwrap();
                transform.translation = rider_at;
                transform.rotation = Quat::IDENTITY;
            }
            app.world_mut().entity_mut(rider).remove::<Walk>();
            app.update();
            assert!(app.world().get::<Strikes>(rider).is_none());
        }
        app.world().get::<Transform>(rider).unwrap().rotation
    };

    let sample = Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [100.0, 200.0],
        (minds::BLACK_RIDER, 2),
    );
    let reach = minds::reach_f32(sample.thinks.size(), minds::SIZE);
    let melee_offset = Vec3::new(3.0, 0.0, 1.0).normalize() * (reach - 1.0);
    let expected_strike = crate::riding::mount_facing(
        -melee_offset,
        MountTurn::Strike,
        (minds::BLACK_RIDER, minds::BLACK_HORSE),
    )
    .unwrap();
    // 1. Melee `Pursues::Strikes` -> `MountTurn::Strike` (`-0.79` rad).
    let strike_rot = run(false, melee_offset, false, true);
    assert!(
        strike_rot.dot(expected_strike).abs() > 0.999,
        "Strikes: actual={strike_rot:?} expected={expected_strike:?}"
    );
    // 2. Melee `Pursues::Refused` (hero on another floor) -> `MountTurn::Strike` (`-0.79` rad).
    let refused_rot = run(false, melee_offset, true, false);
    assert!(
        refused_rot.dot(expected_strike).abs() > 0.999,
        "Refused: actual={refused_rot:?} expected={expected_strike:?}"
    );
    // 3. Standing bow `Pursues::Shoots` (within 250..650) -> `MountTurn::Shot` (`+1.479` rad).
    let shot_offset = Vec3::new(400.0, 0.0, 120.0);
    let expected_shot = crate::riding::mount_facing(
        -shot_offset,
        MountTurn::Shot,
        (minds::BLACK_RIDER, minds::BLACK_HORSE),
    )
    .unwrap();
    let shot_rot = run(true, shot_offset, false, true);
    assert!(
        shot_rot.dot(expected_shot).abs() > 0.999,
        "Shoots: actual={shot_rot:?} expected={expected_shot:?}"
    );
}

#[test]
fn a_follower_leaves_combat_when_its_foe_turns_peaceful_and_joins_the_party() {
    // #7124 / #7076 (`0x4E0A06`, `0x4DC3D3`, `0x4DB8ED`, `0x4E7B50`, `0x4E8505`): a fighting
    // follower (Wilbur, type 83, unmarked) attacking a hostile quest NPC (quest 603's groom,
    // type 671) chains while the target stays hostile, and stops combat at once—clearing walk,
    // strikes, strike-end, and post-shot wait—once the target turns peaceful and joins the party.
    let chain_seed = (0_u32..1000)
        .find(|&s| Rng::of(s, 0, 0).below(5) != 0)
        .expect("seed rolling non-zero mod 5 for unmarked chain");
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<crate::frame::WorldTick>()
        .insert_resource(Minds {
            rng: Rng::of(chain_seed, 0, 0),
            ..Default::default()
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    let layered = crate::buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    let hero_at = at_cell(10.5, 10.5);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(hero_at), Body::standing()))
        .id();
    let wilbur_at = at_cell(12.5, 10.5);
    let mut wilbur_mind = Mind::new(
        wilbur_at,
        minds::FOLLOWS,
        (false, true),
        None,
        [70.0, 180.0],
        (83, 3),
    );
    wilbur_mind.side = crate::followers::HIRED_SIDE;
    let mut groom_mind = Mind::new(
        wilbur_at,
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (671, 14),
    );
    groom_mind.side = 2;
    let reach = minds::reach_f32(wilbur_mind.size(), groom_mind.size());
    let groom_at = wilbur_at + Vec3::X * reach;
    let groom = app
        .world_mut()
        .spawn((
            groom_mind,
            Transform::from_translation(groom_at),
            InTheWay::of(0, 0, None),
            layered,
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 5,
            },
        ))
        .id();
    assert!(wilbur_mind.send_at(groom));
    let wilbur = app
        .world_mut()
        .spawn((
            wilbur_mind,
            crate::followers::Follower::of(hero),
            Transform::from_translation(wilbur_at),
            InTheWay::of(0, 0, None),
            layered,
            crate::npcs::StrikeEnded,
        ))
        .id();
    // While the groom is hostile, unmarked Wilbur stays in combat and chains his next strike.
    app.update();
    assert!(app.world().get::<Mind>(wilbur).unwrap().fighting());
    assert_eq!(app.world().get::<Mind>(wilbur).unwrap().foe(), Some(groom));
    assert!(app.world().get::<Strikes>(wilbur).is_some());

    // Groom surrenders (`_0E` -> side 3) and joins the party as an escort (`_37`).
    app.world_mut().get_mut::<Mind>(groom).unwrap().side = crate::followers::HIRED_SIDE;
    app.world_mut()
        .entity_mut(groom)
        .insert(crate::followers::Follower::of(hero));
    app.world_mut().resource_mut::<Minds>().rng = Rng::of(chain_seed, 0, 0);
    app.world_mut()
        .entity_mut(wilbur)
        .insert((Walk::run(groom_at, None, 180.0), crate::npcs::StrikeEnded));
    // Also check a ranged follower waiting in `ShotEnded` against the now-allied groom.
    let mut archer_mind = Mind::new(
        at_cell(16.5, 10.5),
        minds::FOLLOWS,
        (false, true),
        None,
        [70.0, 180.0],
        (307, 3),
    );
    archer_mind.side = crate::followers::HIRED_SIDE;
    archer_mind.ranged = true;
    assert!(archer_mind.send_at(groom));
    let archer = app
        .world_mut()
        .spawn((
            archer_mind,
            crate::followers::Follower::of(hero),
            Transform::from_translation(at_cell(16.5, 10.5)),
            InTheWay::of(0, 0, None),
            layered,
            crate::npcs::ShotEnded::default(),
        ))
        .id();
    app.update();
    let world = app.world();
    let wilbur_after = world.get::<Mind>(wilbur).unwrap();
    assert!(!wilbur_after.fighting());
    assert!(wilbur_after.foe().is_none());
    assert!(world.get::<Walk>(wilbur).is_none());
    assert!(world.get::<Strikes>(wilbur).is_none());
    assert!(world.get::<crate::npcs::StrikeEnded>(wilbur).is_none());
    let archer_after = world.get::<Mind>(archer).unwrap();
    assert!(!archer_after.fighting());
    assert!(archer_after.foe().is_none());
    assert!(world.get::<crate::npcs::ShotEnded>(archer).is_none());
}

#[test]
fn a_creature_fighting_the_hero_leaves_combat_when_it_turns_peaceful() {
    // `0x4E0A06`, `0x4DC3D3`, `0x4E8505`: melee and ranged creatures fighting the hero leave
    // combat when they turn peaceful or when a hostile is turned by effect 14, while a turned
    // peaceful creature stays hostile to the hero.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<crate::frame::WorldTick>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    let layered = crate::buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    let hero_at = at_cell(10.5, 10.5);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(hero_at), Body::standing()))
        .id();
    let mut melee_mind = Mind::new(
        at_cell(12.5, 10.5),
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (671, 14),
    );
    melee_mind.side = 2;
    assert!(melee_mind.send_at_hero());
    melee_mind.side = 3;
    let melee = app
        .world_mut()
        .spawn((
            melee_mind,
            Transform::from_translation(at_cell(12.5, 10.5)),
            InTheWay::of(0, 0, None),
            layered,
            Walk::run(hero_at, None, 180.0),
            Strikes::for_test(hero),
            crate::npcs::StrikeEnded,
        ))
        .id();
    let mut ranged_mind = Mind::new(
        at_cell(16.5, 10.5),
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (307, 2),
    );
    ranged_mind.ranged = true;
    ranged_mind.side = 2;
    assert!(ranged_mind.send_at_hero());
    ranged_mind.side = 3;
    let ranged = app
        .world_mut()
        .spawn((
            ranged_mind,
            Transform::from_translation(at_cell(16.5, 10.5)),
            InTheWay::of(0, 0, None),
            layered,
            crate::npcs::ShotEnded::default(),
        ))
        .id();
    let mut turned_hostile_mind = Mind::new(
        at_cell(13.5, 10.5),
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (76, 2),
    );
    turned_hostile_mind.side = 2;
    assert!(turned_hostile_mind.send_at_hero());
    turned_hostile_mind.turned = true;
    let turned_hostile = app
        .world_mut()
        .spawn((
            turned_hostile_mind,
            Transform::from_translation(at_cell(13.5, 10.5)),
            InTheWay::of(0, 0, None),
            layered,
        ))
        .id();
    let mut turned_peaceful_mind = Mind::new(
        at_cell(14.5, 10.5),
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (671, 14),
    );
    turned_peaceful_mind.side = 3;
    turned_peaceful_mind.turned = true;
    assert!(turned_peaceful_mind.send_at_hero());
    let turned_peaceful = app
        .world_mut()
        .spawn((
            turned_peaceful_mind,
            Transform::from_translation(at_cell(14.5, 10.5)),
            InTheWay::of(0, 0, None),
            layered,
        ))
        .id();
    app.update();
    let world = app.world();
    assert!(!world.get::<Mind>(melee).unwrap().fighting());
    assert!(world.get::<Walk>(melee).is_none());
    assert!(world.get::<Strikes>(melee).is_none());
    assert!(world.get::<crate::npcs::StrikeEnded>(melee).is_none());
    assert!(!world.get::<Mind>(ranged).unwrap().fighting());
    assert!(world.get::<crate::npcs::ShotEnded>(ranged).is_none());
    assert!(!world.get::<Mind>(turned_hostile).unwrap().fighting());
    assert!(world.get::<Mind>(turned_peaceful).unwrap().fighting());
}

#[test]
fn a_strike_chain_group_fallback_skips_non_hostile_group_members() {
    // `0x4DB8A0` (`0x4DB8ED`, `0x4DBA7C`): group-member fallback for strike chaining requires the
    // group member to be hostile to the attacker, not merely alive with a clear straight way.
    use opensacred_data::world::{Cell, SIDE, Sector};
    let walkable = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground: 0x40,
    };
    let wall = Cell {
        ground: 0x01,
        ..walkable.clone()
    };
    let mut cells = vec![walkable; SIDE * SIDE];
    for y in 18..=22 {
        cells[y * SIDE + 12] = wall.clone();
    }
    let mut heights = Heights::default();
    heights.add(&Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells,
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let seed = (0_u32..1000)
        .find(|&s| Rng::of(s, 0, 0).below(4) == 0)
        .expect("seed rolling 0 mod 4");
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, crate::groups::GroupsPlugin))
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<crate::frame::WorldTick>()
        .insert_resource(Minds {
            rng: Rng::of(seed, 0, 0),
            ..Default::default()
        })
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(heights)
        .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    app.world_mut().spawn((
        Transform::from_translation(at_cell(14.0, 20.0)),
        Body::standing(),
    ));
    let layered = crate::buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    let striker_at = crate::iso::ground(11.7, 20.5);
    let mut foe_mind = Mind::new(striker_at, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
    foe_mind.side = 1;
    foe_mind.group = Some(7);
    let mut striker_mind = Mind::new(striker_at, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
    striker_mind.side = 2;
    let reach = minds::reach_f32(striker_mind.size(), foe_mind.size());
    let foe_at = striker_at + Vec3::X * reach;
    let foe = app
        .world_mut()
        .spawn((
            foe_mind,
            crate::groups::Listed::default(),
            Transform::from_translation(foe_at),
            InTheWay::of(0, 0, None),
            layered,
        ))
        .id();
    // Group mate has an open straight way, but shares side 2 with striker (non-hostile).
    let mate_at = crate::iso::ground(10.5, 20.5);
    let mut mate_mind = Mind::new(mate_at, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
    mate_mind.side = 2;
    mate_mind.group = Some(7);
    app.world_mut().spawn((
        mate_mind,
        crate::groups::Listed::default(),
        Transform::from_translation(mate_at),
        InTheWay::of(0, 0, None),
        layered,
    ));
    assert!(striker_mind.send_at(foe));
    let striker = app
        .world_mut()
        .spawn((
            striker_mind,
            Transform::from_translation(striker_at),
            InTheWay::of(0, 0, None),
            layered,
            crate::npcs::StrikeEnded,
        ))
        .id();
    app.update();
    assert!(app.world().get::<Strikes>(striker).is_none());
}

#[test]
fn a_creature_leaves_combat_on_zero_hp_foe_or_dismounted_hero_horse() {
    // `0x4E06A2` (`0x549080`) stops pursuit against a 0-HP foe before `Dies` removes its `Mind`,
    // and `0x42381F`–`0x423846` keeps a hostile attacker on a hero-ridden horse only while ridden.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<crate::voices::Speak>()
        .add_message::<Push>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<SwoopPassed>()
        .add_message::<crate::fight::DecidesAtRange>()
        .init_resource::<crate::frame::WorldTick>()
        .init_resource::<Minds>()
        .init_resource::<Crowd>()
        .init_resource::<Nearest>()
        .insert_resource(open_field())
        .add_systems(Update, pursue.in_set(Thinks).in_set(Step::Crowd));
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    let layered = crate::buildings::Layered {
        building: None,
        layer: 0,
        open: false,
    };
    let horse_at = at_cell(12.5, 10.5);
    let mut horse_mind = Mind::new(horse_at, 0, (false, false), None, [100.0, 200.0], (518, 4));
    horse_mind.side = 4;
    let horse = app
        .world_mut()
        .spawn((
            horse_mind,
            Transform::from_translation(horse_at),
            InTheWay::of(0, 0, None),
            layered,
            crate::fight::Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    let hero = app
        .world_mut()
        .spawn((
            Transform::from_translation(horse_at),
            Body::standing(),
            crate::riding::Seat::Riding {
                horse,
                speeds: [100.0, 200.0],
                offset: Vec3::ZERO,
            },
        ))
        .id();
    let mut vs_horse_mind = Mind::new(
        at_cell(14.5, 10.5),
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (76, 2),
    );
    vs_horse_mind.side = 2;
    assert!(vs_horse_mind.send_at(horse));
    let vs_horse = app
        .world_mut()
        .spawn((
            vs_horse_mind,
            Transform::from_translation(at_cell(14.5, 10.5)),
            InTheWay::of(0, 0, None),
            layered,
        ))
        .id();
    let mut dying_foe_mind = Mind::new(
        at_cell(18.5, 10.5),
        0x1,
        (false, true),
        None,
        [70.0, 180.0],
        (76, 2),
    );
    dying_foe_mind.side = 2;
    let dying_foe = app
        .world_mut()
        .spawn((
            dying_foe_mind,
            Transform::from_translation(at_cell(18.5, 10.5)),
            InTheWay::of(0, 0, None),
            layered,
            crate::fight::Health {
                current: 0,
                most: 100,
                level: 1,
            },
        ))
        .id();
    let mut follower_mind = Mind::new(
        at_cell(16.5, 10.5),
        minds::FOLLOWS,
        (false, true),
        None,
        [70.0, 180.0],
        (83, 3),
    );
    follower_mind.side = crate::followers::HIRED_SIDE;
    assert!(follower_mind.send_at(dying_foe));
    let follower = app
        .world_mut()
        .spawn((
            follower_mind,
            Transform::from_translation(at_cell(16.5, 10.5)),
            InTheWay::of(0, 0, None),
            layered,
            Walk::run(at_cell(18.5, 10.5), None, 180.0),
            Strikes::for_test(dying_foe),
        ))
        .id();
    // Tick 1: hero rides horse -> goblin stays fighting horse; 0-HP foe -> follower leaves fight.
    app.update();
    assert!(app.world().get::<Mind>(vs_horse).unwrap().fighting());
    assert!(!app.world().get::<Mind>(follower).unwrap().fighting());
    assert!(app.world().get::<Walk>(follower).is_none());
    assert!(app.world().get::<Strikes>(follower).is_none());

    // Tick 2: hero dismounts -> unridden side-4 horse is friendly to side-2 goblin, who stops.
    app.world_mut()
        .entity_mut(hero)
        .remove::<crate::riding::Seat>();
    app.update();
    assert!(!app.world().get::<Mind>(vs_horse).unwrap().fighting());
    assert!(app.world().get::<Mind>(vs_horse).unwrap().foe().is_none());
}
