use super::*;

#[test]
fn a_hero_who_dies_on_horseback_plays_the_death_on_horseback() {
    // docs/re/horses.md, "Getting off and being thrown off": the rider's death plays 168,
    // where the model has it, else 173; one on foot falls by 173 or 174.
    use bevy::ecs::system::RunSystemOnce;
    let node = AnimationNodeIndex::new;
    for riding in [true, false] {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<GameSpeed>();
        world.init_resource::<crate::npcs::DyingDice>();
        world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
        let player = world
            .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
            .id();
        let mut clips = Clips::played_by(player);
        clips.dying = vec![
            (opensacred_rules::undead::DYING_A, node(5)),
            (opensacred_rules::horses::DEATH, node(6)),
        ];
        world.insert_resource(clips);
        let horse = world.spawn_empty().id();
        let hero = world
            .spawn((Transform::default(), Body::standing(), Dies::unkilled()))
            .id();
        if riding {
            world.entity_mut(hero).insert(crate::riding::Seat::Riding {
                horse,
                speeds: [0.0; 2],
                offset: Vec3::ZERO,
            });
        }
        world.run_system_once(fall).unwrap();
        let playing = world.get::<AnimationPlayer>(player).unwrap();
        let (played, not) = if riding { (6, 5) } else { (5, 6) };
        assert!(playing.animation(node(played)).is_some(), "{riding}");
        assert!(playing.animation(node(not)).is_none(), "{riding}");
    }
}

#[test]
fn a_hero_is_deaf_in_an_art_that_holds_the_bit_in_its_mounts_clip_and_held() {
    // docs/re/ai.md, "The bit `0x10` of `+0x200`", what sets it and what clears it.
    let mut app = App::new();
    app.add_systems(Update, deafen);
    let world = app.world_mut();
    let foe = world.spawn_empty().id();
    let making = |art| crate::making::Making {
        art,
        target: foe,
        point: None,
        level: None,
    };
    let playing = crate::making::Playing::stand_in(foe);
    let backbreaker = world
        .spawn((Body::standing(), making(1010), playing.clone()))
        .id();
    let thrown = world
        .spawn((Body::standing(), making(1013), playing.clone()))
        .id();
    let ordered = world.spawn((Body::standing(), making(1010))).id();
    let mounting = world
        .spawn((
            Body::standing(),
            crate::riding::Seat::Mounting {
                horse: foe,
                left: 1.0,
            },
        ))
        .id();
    let getting_off = world
        .spawn((
            Body::standing(),
            crate::riding::Seat::Dismounting { left: 1.0 },
        ))
        .id();
    // Held by the stone or the cage, it loses the orders given under the hold (#5453).
    let held = world
        .spawn((Body::standing(), crate::hero_held::HeroHeld))
        .id();
    app.update();
    let deaf = |app: &App, hero| app.world().get::<Deaf>(hero).is_some();
    assert!(deaf(&app, backbreaker) && deaf(&app, mounting) && deaf(&app, getting_off));
    assert!(deaf(&app, held));
    // The Gladiator's throw sets no bit, nor an art not yet run.
    assert!(!deaf(&app, thrown) && !deaf(&app, ordered));
    // Its end hears again.
    app.world_mut()
        .entity_mut(backbreaker)
        .remove::<crate::making::Playing>();
    app.update();
    assert!(!deaf(&app, backbreaker));
}

#[test]
fn the_view_stays_on_the_ground_under_a_leap() {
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
    let ground = heights.standing(100.0, 100.0, None).expect("the ground");
    // In a leap the hero's model rises on its arc, the view's point not (#4219).
    let flying = Vec3::new(100.0, ground + 40.0, 100.0);
    assert_eq!(
        seen_at(flying, true, None, &heights),
        Vec3::new(100.0, ground, 100.0)
    );
    // Out of one, its place itself, a floor's height or a walk's between two heights.
    assert_eq!(seen_at(flying, false, None, &heights), flying);
}

#[test]
fn a_queue_steers_a_body_short_of_its_target_only() {
    let (far, leg) = (Vec3::new(5000.0, 0.0, 0.0), Vec3::new(1400.0, 0.0, 0.0));
    let mut body = Body::standing();
    body.target = Some(far);
    let planned =
        |to: Vec3| paths::Planned::new(to, to, paths::Course::Straight(Vec2::ZERO), Vec3::ZERO);
    body.course = Some(planned(leg));
    body.steer();
    assert!(body.course.is_none());
    // Its leg its target: its course kept.
    body.course = Some(planned(far));
    body.steer();
    assert!(body.course.is_some());
}

#[test]
fn an_item_worn_takes_off_the_default_of_its_slot() {
    let worn = |slot, model: &str| crate::npcs::Held::worn(slot, 0, model.to_owned(), None);
    let models =
        |hero: &Hero| -> Vec<String> { hero.shown().into_iter().map(|held| held.model).collect() };
    let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
    // The Seraphim's hair in the slot 0, her default.
    hero.held = vec![worn(0, "hair")];
    assert_eq!(models(&hero), ["hair"]);
    // A helmet takes it off, an armour leaves it on; both off, it comes back.
    hero.wears = vec![worn(0, "helmet"), worn(1, "armour")];
    assert_eq!(models(&hero), ["helmet", "armour"]);
    hero.wears = vec![worn(1, "armour")];
    assert_eq!(models(&hero), ["hair", "armour"]);
    hero.wears.clear();
    assert_eq!(models(&hero), ["hair"]);
    // A form that shows no items.
    hero.bare = true;
    assert!(models(&hero).is_empty());
}

#[test]
fn game_speed_is_the_balance_variable_of_its_name() {
    let dir = std::env::temp_dir().join(format!("opensacred-game-speed-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("tables")).unwrap();
    let variable = |name: &str, value: f32| opensacred_data::tables::BalanceVariable {
        name: name.to_owned(),
        offset: 0,
        value: opensacred_data::tables::BalanceValue::F32(value),
    };
    let balance = opensacred_data::tables::Balance {
        variables: vec![variable("GameSpeed", 1.25)],
        ..Default::default()
    };
    std::fs::write(
        dir.join("tables").join(opensacred_data::tables::BALANCE),
        ron::to_string(&balance).unwrap(),
    )
    .unwrap();
    let speed = GameSpeed::read(&crate::tables::Tables::new(&dir)).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(speed.0, 1.25);
}

#[test]
fn a_stair_it_was_sent_to_ends_its_way() {
    let stair = (1105, 991);
    let centre = |(x, y): (i32, i32)| {
        let ground = iso::ground(x as f32 + 0.5, y as f32 + 0.5);
        Vec3::new(ground.x, 0.0, ground.z)
    };
    assert_eq!(paths::cell_of(centre(stair).x, centre(stair).z), stair);
    assert!(sent_to_stair(Some(centre(stair)), stair));
    assert!(!sent_to_stair(Some(centre((1110, 999))), stair));
    assert!(!sent_to_stair(None, stair));
}

#[test]
fn a_hero_landed_in_a_wall_steps_out_to_its_first_walkable_neighbour() {
    // Floor 3 of 17,11's tower about the landing (1135, 747), as the original's `cell-info`
    // read it: the stair down at (1134, 747), the row above closed, the row below open.
    let open = [
        (1136, 747),
        (1137, 747),
        (1134, 748),
        (1135, 748),
        (1136, 748),
    ];
    let walkable = |cell| open.contains(&cell) || cell == (1134, 747);
    let stair = |cell| cell == (1134, 747);
    // The original's hero stood at (1136, 747) 0.16 s later.
    assert_eq!(step_out((1135, 747), walkable, stair), Some((1136, 747)));
    // Never onto a stair, which would take it away again.
    assert_eq!(
        step_out((1135, 747), |cell| cell == (1134, 747), stair),
        None
    );
}

#[test]
fn a_hero_keeps_its_last_steps_gait_as_it_stands() {
    // `+0x1F8`, which its followers take (docs/re/ai.md, "Followers", "Moving").
    use bevy::ecs::system::RunSystemOnce;

    let mut world = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(100));
    world.insert_resource(time);
    world.init_resource::<crate::frame::WorldTick>();
    world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
    world.init_resource::<Heights>();
    world.init_resource::<crate::crowd::Crowd>();
    world.init_resource::<crate::crowd::Nearest>();
    world.insert_resource(GameSpeed(1.0));
    world.init_resource::<crate::doors::ClosedDoors>();
    let hero = world
        .spawn((Transform::default(), Body::standing(), Flies))
        .id();
    let mut step = |target: Option<Vec3>, gait: Gait| {
        world.resource_mut::<Hero>().gait = gait;
        world.get_mut::<Body>(hero).unwrap().target = target;
        world.run_system_once(run).unwrap();
        world.get::<Body>(hero).unwrap().gait()
    };
    let far = Some(Vec3::new(1_000.0, 0.0, 0.0));
    assert_eq!(step(None, Gait::Walk), None);
    assert_eq!(step(far, Gait::Run), Some(Gait::Run));
    // Standing, it keeps it whatever Shift says now.
    assert_eq!(step(None, Gait::Walk), Some(Gait::Run));
    assert_eq!(step(far, Gait::Walk), Some(Gait::Walk));
    assert_eq!(step(None, Gait::Run), Some(Gait::Walk));
}

/// Whether a hero whose model's scene holds an animation player (`player`), where the hero has
/// its clips (`clips`), is ready once the scene has spawned, before [`animate`] plays a clip.
fn ready_once_spawned(player: bool, clips: bool) -> bool {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::world_serialization::WorldSerializationPlugin,
    ))
    .register_type::<ChildOf>()
    .register_type::<Children>()
    .register_type::<AnimationPlayer>()
    .init_resource::<Ready>()
    .add_observer(still);
    if clips {
        app.insert_resource(Clips {
            graph: Handle::default(),
            idle: AnimationNodeIndex::new(0),
            stance: None,
            moving: [
                (Handle::default(), AnimationNodeIndex::new(1)),
                (Handle::default(), AnimationNodeIndex::new(2)),
            ],
            attacks: Vec::new(),
            attacks_stand_in: false,
            bolts: [None, None],
            arts: Vec::new(),
            dying: Vec::new(),
            pickup: None,
            riding: [None, None, None],
            riding_attack: None,
            knocked: None,
            defend: None,
            hit: None,
            talk: None,
            soaring: None,
            carried: None,
            scripted: std::collections::HashMap::new(),
            player: None,
        });
    }
    app.update();
    let mut scene = World::new();
    let root = scene.spawn_empty().id();
    let mut armature = scene.spawn(ChildOf(root));
    if player {
        armature.insert(AnimationPlayer::default());
    }
    let scene = app
        .world_mut()
        .resource_mut::<Assets<bevy::world_serialization::WorldAsset>>()
        .add(bevy::world_serialization::WorldAsset::new(scene));
    app.world_mut()
        .spawn((WorldAssetRoot(scene), Body::standing()));
    app.update();
    app.world().resource::<Ready>().0
}

#[test]
fn a_hero_with_nothing_to_play_is_ready_once_its_scene_spawns() {
    // A model without animations (#538), or without the hero's clips.
    assert!(ready_once_spawned(false, false));
    assert!(ready_once_spawned(true, false));
    assert!(ready_once_spawned(false, true));
    // One that animates waits for its player to play the idle clip.
    assert!(!ready_once_spawned(true, true));
}

#[test]
fn a_first_step_after_a_placement_is_refused_onto_a_wall_or_a_triggers_cell() {
    // docs/re/movement.md, "The first step after a placement": onto a cell of the tests'
    // house's mass it is refused, onto the grass not; with no scripts, no trigger refuses it.
    let heights = Heights::house();
    assert!(first_step_refused(&heights, None, (4, 5), (5, 5), None));
    assert!(!first_step_refused(&heights, None, (1, 2), (2, 2), None));
    assert!(!first_step_refused(
        &heights,
        None,
        (4, 5),
        (5, 5),
        Some((0, 0, 1))
    ));
    // The object manager's put (the teleport spell's arrival, the Daemon's form ending, the
    // Vampiress's dash) marks nothing; the engine's teleport (a command's, a script's
    // `Teleport`, the rise) marks it, its first step then tested.
    let mut body = Body::standing();
    body.teleport(&mut Transform::default(), Vec3::ZERO);
    assert!(!body.just_placed);
    body.put(&mut Transform::default(), Vec3::ZERO, Arrival::Nearest);
    assert!(body.just_placed);
    // Nor does a later put of the object manager's clear it.
    body.teleport(&mut Transform::default(), Vec3::ZERO);
    assert!(body.just_placed);
}

#[test]
fn a_stop_plays_the_stance_of_its_own_loops_until_another_clip() {
    // docs/re/effects.md, "The arts' streaks": the stop (`0x54E6D0`) plays its stance of the
    // largest float's loops, the queued stance, the walk and the run 10,000 (#5218).
    let node = AnimationNodeIndex::new;
    let (stance, walk) = (node(1), node(2));
    let loops = |player: &AnimationPlayer, node| {
        player
            .animation(node)
            .map(bevy::animation::ActiveAnimation::repeat_mode)
    };
    let mut player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    let mut play = |player: &mut AnimationPlayer, node, playing, halted| {
        play_looped((player, &mut transitions), node, (playing, halted), 1.0);
    };
    play(&mut player, stance, false, false);
    assert_eq!(loops(&player, stance), Some(RepeatAnimation::Forever));
    // Stopped standing in it, the stance takes the stop's loops where it is.
    if let Some(stance) = player.animation_mut(stance) {
        stance.seek_to(0.5);
    }
    play(&mut player, stance, true, true);
    assert_eq!(
        loops(&player, stance),
        Some(RepeatAnimation::Count(STOP_LOOPS))
    );
    assert_eq!(
        player
            .animation(stance)
            .map(bevy::animation::ActiveAnimation::seek_time),
        Some(0.5)
    );
    // Played on, nothing changes; a walk, then the stance again, for ever.
    play(&mut player, stance, true, false);
    assert_eq!(
        loops(&player, stance),
        Some(RepeatAnimation::Count(STOP_LOOPS))
    );
    play(&mut player, walk, false, false);
    play(&mut player, stance, false, false);
    assert_eq!(loops(&player, stance), Some(RepeatAnimation::Forever));
    // Stopped walking, the stance plays as the stop's.
    play(&mut player, walk, false, false);
    play(&mut player, stance, false, true);
    assert_eq!(
        loops(&player, stance),
        Some(RepeatAnimation::Count(STOP_LOOPS))
    );
    // A stop's body waits for its stance until the system plays it.
    let mut body = Body::standing();
    body.halt();
    assert!(body.halted);
}

#[test]
fn the_hero_stands_in_its_stance_only_when_near_a_hostile() {
    let node = AnimationNodeIndex::new;
    let clips = |stance| Clips {
        graph: Handle::default(),
        idle: node(1),
        stance,
        moving: [(Handle::default(), node(2)), (Handle::default(), node(3))],
        attacks: Vec::new(),
        attacks_stand_in: false,
        bolts: [None, None],
        arts: Vec::new(),
        dying: Vec::new(),
        pickup: None,
        riding: [None, None, None],
        riding_attack: None,
        knocked: None,
        defend: None,
        hit: None,
        talk: None,
        soaring: None,
        carried: None,
        scripted: std::collections::HashMap::new(),
        player: None,
    };
    let with = clips(Some((node(4), Handle::default())));
    assert_eq!(with.node(None, true, (false, false)), node(4));
    assert_eq!(with.node(None, false, (false, false)), node(1));
    // Moving, its gait's clip; a model without a stance, its idle.
    assert_eq!(with.node(Some(Gait::Run), true, (false, false)), node(3));
    assert_eq!(clips(None).node(None, true, (false, false)), node(1));
    // Soaring without the form's clips, its own.
    assert_eq!(with.node(None, true, (false, true)), node(4));
}

#[test]
fn the_hero_takes_its_stance_by_its_look_or_by_a_shoo_until_its_next_look() {
    // docs/re/ai.md, "Children and jugglers": a shoo sets the stance's bit with no hostile
    // near, which the look sets within 350 of the nearest.
    let mut nearest = crate::crowd::Nearest::default();
    assert!(in_stance(&nearest, None, true));
    assert!(!in_stance(&nearest, None, false));
    nearest.found = true;
    nearest.distance = 200.0;
    assert!(in_stance(&nearest, None, false));
    nearest.distance = 350.0;
    assert!(!in_stance(&nearest, None, false));
    assert!(in_stance(&nearest, None, true));
}

#[test]
fn the_daemon_soars_in_his_forms_clips_but_riding() {
    let node = AnimationNodeIndex::new;
    let mut clips = Clips {
        graph: Handle::default(),
        idle: node(1),
        stance: Some((node(4), Handle::default())),
        moving: [(Handle::default(), node(2)), (Handle::default(), node(3))],
        attacks: Vec::new(),
        attacks_stand_in: false,
        bolts: [None, None],
        arts: Vec::new(),
        dying: Vec::new(),
        pickup: None,
        riding: [None, Some((node(9), Handle::default())), None],
        riding_attack: None,
        knocked: None,
        defend: None,
        hit: None,
        talk: None,
        soaring: Some(Soaring {
            stand: node(5),
            moving: (node(6), Handle::default()),
            moving_name: "DAEM_ATTACK_SPECIAL05".to_owned(),
            strike: (node(7), Handle::default(), [0.27, 0.0]),
        }),
        carried: None,
        scripted: std::collections::HashMap::new(),
        player: None,
    };
    // Standing, in a fight or not, his form's stance; moving at either gait, its move.
    for fight in [false, true] {
        assert_eq!(clips.node(None, fight, (false, true)), node(5));
    }
    for gait in [Gait::Walk, Gait::Run] {
        assert_eq!(clips.node(Some(gait), false, (false, true)), node(6));
    }
    // Riding, the ride first; out of the form, his own.
    assert_eq!(clips.node(None, false, (true, true)), node(9));
    assert_eq!(clips.node(Some(Gait::Walk), false, (false, false)), node(2));
    // The steps time the moving clip in play: the form's, by its name, while it holds
    // (#3928), else the walk's or the run's, whose names the footsteps hold.
    for gait in [Gait::Walk, Gait::Run] {
        let (_, played, name) = clips.moving(gait, true);
        assert_eq!((played, name), (node(6), Some("DAEM_ATTACK_SPECIAL05")));
    }
    assert_eq!(clips.moving(Gait::Walk, false).1, node(2));
    assert_eq!(clips.moving(Gait::Run, false).1, node(3));
    assert_eq!(clips.moving(Gait::Run, false).2, None);
    // His charge runs by his running clip: his form's while it holds.
    assert_eq!(clips.running(true).0, node(6));
    assert_eq!(clips.running(false).0, node(3));
    clips.soaring = None;
    assert_eq!(clips.running(true).0, node(3));
    // A model without the form's clips steps by its own walk.
    assert_eq!(clips.moving(Gait::Walk, true).1, node(2));
}

#[test]
fn an_effect_50_makes_the_daemon_soar_whatever_its_key() {
    use opensacred_rules::fight::Effect;
    assert!(!soaring(None));
    let mut effects = crate::effects::Effects::default();
    assert!(!soaring(Some(&effects)));
    let mut formed = Effect::new(opensacred_rules::arts::FORMED, 0.0);
    formed.art = opensacred_rules::arts::DAEMON_FORM;
    effects.add(formed, 10.0);
    assert!(soaring(Some(&effects)));
}

#[test]
fn an_unseen_hero_is_stopped_by_creatures_while_riding_unless_trampling() {
    // docs/re/horses.md, "The cells and the buildings" (`0x4F7E10`, #5921): mounted, the horse
    // itself is tested and not the rider's invisibility, so an unseen mounted hero is blocked
    // by creatures unless the horse is trampling.
    use bevy::ecs::system::RunSystemOnce;
    let step_x = |mounted: bool, trampling: bool| {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = 2;
        world.insert_resource(hero);
        world.insert_resource(Heights::row(&[0x40; 8]));
        let mut crowd = crate::crowd::Crowd::default();
        let blocker = world.spawn_empty().id();
        crowd.add((2, 0), blocker, crate::crowd::InTheWay::of(0, 0, None));
        world.insert_resource(crowd);
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let start = iso::ground(1.5, 0.5);
        let dest = iso::ground(3.5, 0.5);
        let mut body = Body::standing();
        body.target = Some(dest);
        body.unplaced = false;
        let entity = world
            .spawn((
                Transform::from_translation(start),
                body,
                crate::spells::Unseen {
                    after: 0.0,
                    left: 10.0,
                },
            ))
            .id();
        if mounted {
            let mut horse = world.spawn_empty();
            if trampling {
                horse.insert(crate::trample::Trampling::for_test());
            }
            let horse = horse.id();
            world
                .entity_mut(entity)
                .insert(crate::riding::Seat::Riding {
                    horse,
                    speeds: [250.0, 250.0],
                    offset: Vec3::ZERO,
                });
        }
        for _ in 0..10 {
            world.run_system_once(run).unwrap();
        }
        world.get::<Transform>(entity).unwrap().translation.x
    };
    let blocker_x = iso::ground(2.0, 0.5).x;
    // Unmounted unseen hero passes right through cell (2, 0) to cell 3.
    assert!(step_x(false, false) > blocker_x + iso::CELL * 0.5);
    // Mounted unseen hero (not trampling) is stopped before cell (2, 0).
    assert!(step_x(true, false) < blocker_x);
    // Mounted unseen hero whose horse is trampling passes through cell (2, 0).
    assert!(step_x(true, true) > blocker_x + iso::CELL * 0.5);
}

#[test]
fn hero_on_floor_one_sent_within_25_cells_to_ground_exits_building() {
    // docs/decisions/movement.md, "The search's goal on the ground" (#6122): a hero on floor 1
    // ordered within 25 cells to an outdoor ground cell takes the building's exit with both
    // `onto = None` and `onto = Some(floor1)`.
    use bevy::ecs::system::RunSystemOnce;
    let floor1 = Some((0, 0, 1));
    let start = iso::ground(5.5, 5.5);
    let outside = iso::ground(5.5, 9.5);
    for onto in [None, Some(floor1)] {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(50));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.speeds = [180.0, 260.0];
        world.insert_resource(hero);
        world.insert_resource(Heights::built_house());
        world.init_resource::<crate::crowd::Crowd>();
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let mut body = Body::standing();
        body.level = floor1;
        body.target = Some(outside);
        body.onto = onto;
        body.unplaced = false;
        let entity = world.spawn((Transform::from_translation(start), body)).id();
        for _ in 0..80 {
            world.run_system_once(run).unwrap();
            if world.get::<Body>(entity).unwrap().target.is_none() {
                break;
            }
        }
        let body = world.get::<Body>(entity).unwrap();
        let at = world.get::<Transform>(entity).unwrap().translation;
        assert_eq!(body.level(), None, "onto={onto:?}");
        assert!(
            (at - outside).xz().length() <= ARRIVED,
            "{at} onto={onto:?}"
        );
    }
}

#[test]
fn hero_unreachable_walk_caches_failure_between_ticks() {
    // #6111: an unreachable walk caches `Course::Unreachable` rather than leaving `course`
    // `None` and repeating a full 64x64 BFS on every frame.
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(16));
    world.insert_resource(time);
    world.init_resource::<crate::frame::WorldTick>();
    world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
    // Solid wall across row 0..64 at x = 2 isolates cell (1, 0) from (5, 0) on row 0? Use
    // a 3x3 ring of walls around (5, 5).
    let mut sector = opensacred_data::world::Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![
            opensacred_data::world::Cell {
                tile: 0,
                overlays: Vec::new(),
                heights: [0; 4],
                light: [255; 4],
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0x40,
            };
            opensacred_data::world::SIDE * opensacred_data::world::SIDE
        ],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    for y in 4..=6 {
        for x in 4..=6 {
            if (x, y) != (5, 5) {
                sector.cells[y * opensacred_data::world::SIDE + x].ground = 0x41;
            }
        }
    }
    let mut heights = Heights::default();
    heights.add(&sector);
    world.insert_resource(heights);
    world.init_resource::<crate::crowd::Crowd>();
    world.init_resource::<crate::crowd::Nearest>();
    world.insert_resource(GameSpeed(1.0));
    world.init_resource::<crate::doors::ClosedDoors>();
    let mut body = Body::standing();
    body.target = Some(iso::ground(15.5, 5.5));
    body.unplaced = false;
    let entity = world
        .spawn((Transform::from_translation(iso::ground(5.5, 5.5)), body))
        .id();
    world.run_system_once(run).unwrap();
    let planned = world
        .get::<Body>(entity)
        .unwrap()
        .course
        .as_ref()
        .expect("failed search stored as Unreachable");
    assert!(planned.is_unreachable());
}

#[test]
fn mounted_hero_keeps_ground_level_cannot_wade_and_is_blocked_by_own_follower() {
    use bevy::ecs::system::RunSystemOnce;
    // 1. Mounted hero standing on a house entrance `(5, 6)` stays on ground (`None`), never
    // transitions to floor 1.
    let mut world = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(50));
    world.insert_resource(time);
    world.init_resource::<crate::frame::WorldTick>();
    world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
    world.insert_resource(Heights::built_house());
    world.init_resource::<crate::crowd::Crowd>();
    world.init_resource::<crate::crowd::Nearest>();
    world.insert_resource(GameSpeed(1.0));
    world.init_resource::<crate::doors::ClosedDoors>();
    let horse = world.spawn_empty().id();
    let mut body = Body::standing();
    body.unplaced = false;
    let entity = world
        .spawn((
            Transform::from_translation(iso::ground(5.5, 6.5)),
            body,
            crate::riding::Seat::Riding {
                horse,
                speeds: [200.0, 300.0],
                offset: Vec3::ZERO,
            },
        ))
        .id();
    world.run_system_once(run).unwrap();
    assert_eq!(world.get::<Body>(entity).unwrap().level(), None);

    // 2. Mounted Daemon in form 1094 cannot wade across low water (`0x92`), whereas on foot
    // she crosses it.
    let wade_x = |mounted: bool| {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = 9;
        hero.speeds = [200.0, 250.0];
        world.insert_resource(hero);
        let mut sector = opensacred_data::world::Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![
                opensacred_data::world::Cell {
                    tile: 0,
                    overlays: Vec::new(),
                    heights: [0; 4],
                    light: [255; 4],
                    heights2: [0; 4],
                    offsets: [0; 2],
                    flags: 0,
                    ground: 0x40,
                };
                opensacred_data::world::SIDE * opensacred_data::world::SIDE
            ],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        // A river of wadable water (`0x92`, corner heights 0 < 2) across columns 2 and 3.
        for y in 0..opensacred_data::world::SIDE {
            for x in [2, 3] {
                sector.cells[y * opensacred_data::world::SIDE + x].ground = 0x92;
            }
        }
        let mut heights = Heights::default();
        heights.add(&sector);
        world.insert_resource(heights);
        world.init_resource::<crate::crowd::Crowd>();
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let mut effects = crate::effects::Effects::default();
        effects.add(
            opensacred_rules::fight::Effect {
                art: u32::from(opensacred_rules::arts::FORM),
                ..opensacred_rules::fight::Effect::new(50, 0.0)
            },
            30.0,
        );
        let mut body = Body::standing();
        body.target = Some(iso::ground(4.5, 0.5));
        body.unplaced = false;
        let entity = world
            .spawn((
                Transform::from_translation(iso::ground(1.5, 0.5)),
                body,
                effects,
            ))
            .id();
        if mounted {
            let horse = world.spawn_empty().id();
            world
                .entity_mut(entity)
                .insert(crate::riding::Seat::Riding {
                    horse,
                    speeds: [250.0, 250.0],
                    offset: Vec3::ZERO,
                });
        }
        for _ in 0..10 {
            world.run_system_once(run).unwrap();
        }
        world.get::<Transform>(entity).unwrap().translation.x
    };
    let water_x = iso::ground(2.0, 0.5).x;
    assert!(wade_x(false) > iso::ground(4.0, 0.5).x);
    assert!(wade_x(true) < water_x);

    // 3. Mounted hero is blocked by its own follower unless trampling.
    let follower_x = |mounted: bool, trampling: bool| {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.speeds = [250.0, 250.0];
        world.insert_resource(hero);
        world.insert_resource(Heights::row(&[0x40; 8]));
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let mut body = Body::standing();
        body.target = Some(iso::ground(3.5, 0.5));
        body.unplaced = false;
        let entity = world
            .spawn((Transform::from_translation(iso::ground(1.5, 0.5)), body))
            .id();
        let follower = world.spawn_empty().id();
        let mut crowd = crate::crowd::Crowd::default();
        crowd.add((1, 0), entity, crate::crowd::InTheWay::of(0, 0, None));
        crowd.spare(
            (2, 0),
            follower,
            crate::crowd::InTheWay::of(0, 0x101, None),
            Some(entity),
        );
        world.insert_resource(crowd);
        if mounted {
            let mut horse = world.spawn_empty();
            if trampling {
                horse.insert(crate::trample::Trampling::for_test());
            }
            let horse = horse.id();
            world
                .entity_mut(entity)
                .insert(crate::riding::Seat::Riding {
                    horse,
                    speeds: [250.0, 250.0],
                    offset: Vec3::ZERO,
                });
        }
        for _ in 0..10 {
            world.run_system_once(run).unwrap();
        }
        world.get::<Transform>(entity).unwrap().translation.x
    };
    let blocker_x = iso::ground(2.0, 0.5).x;
    assert!(follower_x(false, false) > blocker_x + iso::CELL * 0.5);
    assert!(follower_x(true, false) < blocker_x);
    assert!(follower_x(true, true) > blocker_x + iso::CELL * 0.5);
}

#[test]
fn water_form_hero_stopped_by_hostile_during_cast_and_ctrl_attack_not_weapon_art_order() {
    use bevy::ecs::system::RunSystemOnce;
    #[derive(Clone, Copy)]
    enum Mode {
        SpellCast,
        WeaponArtOrder,
        CtrlAttack,
    }
    let step_x = |mode: Mode| {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(100));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        let mut hero = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero.creature = 3;
        hero.speeds = [250.0, 250.0];
        world.insert_resource(hero);
        world.insert_resource(Heights::row(&[0x40; 8]));
        let mut crowd = crate::crowd::Crowd::default();
        let hostile = world.spawn_empty().id();
        crowd.add(
            (2, 0),
            hostile,
            crate::crowd::InTheWay::of(0, crate::crowd::flags_word([0x12]), None),
        );
        world.insert_resource(crowd);
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let mut body = Body::standing();
        body.target = Some(iso::ground(3.5, 0.5));
        body.unplaced = false;
        let entity = world
            .spawn((
                Transform::from_translation(iso::ground(1.5, 0.5)),
                body,
                crate::spells::Unseen {
                    after: 0.0,
                    left: 10.0,
                },
            ))
            .id();
        match mode {
            Mode::SpellCast => {
                world.entity_mut(entity).insert(crate::making::Making {
                    art: 5,
                    target: hostile,
                    point: None,
                    level: None,
                });
            }
            Mode::WeaponArtOrder => {
                world.entity_mut(entity).insert(crate::making::Making {
                    art: 1000,
                    target: hostile,
                    point: None,
                    level: None,
                });
            }
            Mode::CtrlAttack => {
                world
                    .entity_mut(entity)
                    .insert(crate::attack::Attack::in_air(Vec3::ZERO));
            }
        }
        for _ in 0..10 {
            world.run_system_once(run).unwrap();
        }
        world.get::<Transform>(entity).unwrap().translation.x
    };
    let blocker_x = iso::ground(2.0, 0.5).x;
    // Water form stays unseen during ordered weapon art (AI state 11), breaks on spell cast
    // (AI state 6) and Ctrl-click attack (target == None).
    assert!(step_x(Mode::WeaponArtOrder) > blocker_x + iso::CELL * 0.5);
    assert!(step_x(Mode::SpellCast) < blocker_x);
    assert!(step_x(Mode::CtrlAttack) < blocker_x);
}

#[test]
fn teleport_at_preserves_floor_two_and_marks_exit_transition() {
    let heights = crate::terrain::tests::two_floors();
    let (floor1, floor2) = (Some((0, 0, 1)), Some((0, 0, 2)));
    let mut transform = Transform::from_translation(iso::ground(4.5, 5.5));
    let mut body = Body::standing_on(floor2);
    // Floor 2 -> another floor-2 cell preserves floor 2 and updates height to floor 2's lift.
    body.teleport_at(&mut transform, iso::ground(6.5, 5.5), floor2, &heights);
    assert_eq!(body.level(), floor2);
    assert!(!body.just_placed());
    assert_eq!(
        transform.translation.y,
        heights
            .standing(transform.translation.x, transform.translation.z, floor2)
            .unwrap()
    );
    // Floor 1 -> exit cell (5, 7) drops to ground and sets just_placed.
    body.level = floor1;
    body.teleport_at(&mut transform, iso::ground(5.5, 7.5), floor1, &heights);
    assert_eq!(body.level(), None);
    assert!(body.just_placed());
}

#[test]
fn hero_run_drops_off_building_switches_buildings_and_lifts_only_mass_nibbles() {
    use bevy::ecs::system::RunSystemOnce;
    use opensacred_data::world::{Building, Cell, Layer, LayerCell, SIDE, Sector};
    let cell = |ground, flags, offsets| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets,
        flags,
        ground,
    };
    let mut cells = vec![cell(0x40, 0, [0, 0]); SIDE * SIDE];
    // Building A anchored at (4, 4), 2 floors:
    // (4, 4) bit-3 nibble-0 (no lift), (5, 4) bit-2 nibble-1 (lifts), (5, 5) nibble-1.
    cells[4 * SIDE + 4] = cell(0xD0, 0x1 | 0x8, [0, 0]);
    cells[4 * SIDE + 5] = cell(0xD1, 0x1 | 0x4, [-1, 0]);
    cells[5 * SIDE + 5] = cell(0xD1, 0x1, [-1, -1]);
    // Adjacent building B anchored at (6, 4), 1 floor only.
    cells[4 * SIDE + 6] = cell(0xD1, 0x1, [0, 0]);
    cells[5 * SIDE + 6] = cell(0xD1, 0x1, [0, -1]);
    let open = |x, width| Layer {
        x,
        y: 4,
        width,
        height: 2,
        cells: vec![
            LayerCell {
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0xD0,
            };
            usize::try_from(width * 2).unwrap()
        ],
    };
    let make_heights = || {
        let mut h = Heights::default();
        h.add(&Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: cells.clone(),
            statics: Vec::new(),
            layers: vec![open(4, 2), open(4, 2), open(6, 1)],
            buildings: vec![
                Building {
                    cell: u16::try_from(4 * SIDE + 4).unwrap(),
                    floors: vec![1, 2],
                    heights: vec![0, 112],
                    open: false,
                },
                Building {
                    cell: u16::try_from(4 * SIDE + 6).unwrap(),
                    floors: vec![3],
                    heights: vec![0],
                    open: false,
                },
            ],
        });
        h
    };
    let resolve = |at_cell: (i32, i32), start_level: Level| {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
        world.insert_resource(make_heights());
        world.init_resource::<crate::crowd::Crowd>();
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let mut body = Body::standing_on(start_level);
        body.unplaced = false;
        let pos = iso::ground(at_cell.0 as f32 + 0.5, at_cell.1 as f32 + 0.5);
        let entity = world.spawn((Transform::from_translation(pos), body)).id();
        world.run_system_once(run).unwrap();
        world.get::<Body>(entity).unwrap().level()
    };
    let (a1, a2, b1) = (Some((0, 0, 1)), Some((0, 0, 2)), Some((0, 0, 3)));
    // Bit-3 nibble-0 stays on ground; bit-2 nibble-1 lifts onto A floor 1.
    assert_eq!(resolve((4, 4), None), None);
    assert_eq!(resolve((5, 4), None), a1);
    // Floor 1 over non-building cell (2, 4) drops to ground without an exit.
    assert_eq!(resolve((2, 4), a1), None);
    // A floor 1 over adjacent B switches to B floor 1; A floor 2 drops to ground.
    assert_eq!(resolve((6, 5), a1), b1);
    assert_eq!(resolve((6, 5), a2), None);
}

#[test]
fn order_target_and_steer_fall_back_to_ground_height_zero_and_remap_treppe_stairs() {
    use bevy::ecs::system::RunSystemOnce;
    let heights = Heights::row(&[0x40; 10]);
    let buildings = crate::buildings::Buildings::default();
    let tables = crate::tables::Tables::with_stairs(&[((2, 0, 0), [7, 0])]);
    let sight = |x: f32, y: f32, height: f32| {
        let point = iso::ground(x, y).with_y(height);
        let forward = iso::forward();
        Ray3d::new(point - forward * 5_000.0, Dir3::new(forward).unwrap())
    };
    // (1) Unwalkable / off-sector ray with hero at y = 200.0 on floor 1 falls back to y = 0.0
    // and ground floor `None`.
    let miss_ray = sight(200.5, 200.5, 0.0);
    let (miss_point, miss_level) = order_target(
        miss_ray,
        &heights,
        &buildings,
        Some(&tables),
        (200.0, Some((0, 0, 1))),
    );
    assert_eq!(miss_level, None);
    assert!(miss_point.y.abs() < 1e-3, "{miss_point:?}");
    let expected_miss = crate::pick::at_height(miss_ray, 0.0);
    assert!((miss_point - expected_miss).length() < 1e-3);
    // (2) Picking a `treppe.bin` key cell (2, 0, floor 0) remaps to (7, 0)'s centre.
    let hit_ray = sight(2.5, 0.5, 0.0);
    let (remapped, remapped_level) =
        order_target(hit_ray, &heights, &buildings, Some(&tables), (0.0, None));
    assert_eq!(remapped_level, None);
    assert_eq!(paths::cell_of(remapped.x, remapped.z), (7, 0));
    // (3) `Body::send_onto(miss_point, miss_level)` followed by `take_orders` orders
    // `onto = Some(None)` (explicit ground floor), not `onto = None` (keep floor 1).
    let mut world = World::new();
    let mut body = Body::standing_on(Some((0, 0, 1)));
    body.send_onto(miss_point, miss_level);
    assert_eq!(body.order.map(|(_, onto, _)| onto), Some(Some(None)));
    let entity = world.spawn(body).id();
    world.run_system_once(take_orders).unwrap();
    assert_eq!(world.get::<Body>(entity).unwrap().onto(), Some(None));
}

#[test]
fn hero_on_closed_cell_cannot_step_into_adjacent_wall() {
    // #6133: dropping `walkable(from)` prevents a hero standing on a closed cell from
    // stepping directly into an adjacent wall cell.
    use bevy::ecs::system::RunSystemOnce;

    let heights = Heights::row(&[0x41, 0x41, 0x40]);
    let mut world = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(50));
    world.insert_resource(time);
    world.init_resource::<crate::frame::WorldTick>();
    world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
    world.insert_resource(heights);
    world.init_resource::<crate::crowd::Crowd>();
    world.init_resource::<crate::crowd::Nearest>();
    world.insert_resource(GameSpeed(1.0));
    world.init_resource::<crate::doors::ClosedDoors>();
    let start = paths::centre((0, 0)).lerp(paths::centre((1, 0)), 0.48);
    let start = Vec3::new(start.x, 0.0, start.y);
    let goal = paths::centre((1, 0));
    let mut body = Body::standing();
    body.unplaced = false;
    body.target = Some(Vec3::new(goal.x, 0.0, goal.y));
    let hero = world.spawn((Transform::from_translation(start), body)).id();
    world.run_system_once(run).unwrap();
    let after = world.get::<Transform>(hero).unwrap().translation;
    assert_eq!(paths::cell_of(after.x, after.z), (0, 0));
}

#[test]
fn first_step_guard_survives_zero_delta_and_clears_orders_on_refusal() {
    // #6134: (1) `just_placed` is preserved across `dt == 0.0` frames; (2) refusal
    // (`0x54E6D0(1, 0)`) clears pending `Attack`/`Making`/`Picks` orders and halts the hero.
    use bevy::ecs::system::RunSystemOnce;

    let heights = Heights::row(&[0x40, 0x40, 0x43]);
    let mut world = World::new();
    world.insert_resource(Time::<()>::default());
    world.init_resource::<crate::frame::WorldTick>();
    world.insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO));
    world.insert_resource(heights);
    world.init_resource::<crate::crowd::Crowd>();
    world.init_resource::<crate::crowd::Nearest>();
    world.insert_resource(GameSpeed(1.0));
    world.init_resource::<crate::doors::ClosedDoors>();
    let dummy = world.spawn_empty().id();
    let from = paths::centre((1, 0)).lerp(paths::centre((2, 0)), 0.48);
    let from = Vec3::new(from.x, 0.0, from.y);
    let beyond = paths::centre((2, 0));
    let mut body = Body::standing();
    body.unplaced = false;
    body.just_placed = true;
    body.target = Some(Vec3::new(beyond.x, 0.0, beyond.y));
    let hero = world
        .spawn((
            Transform::from_translation(from),
            body,
            crate::attack::Attack::in_air(Vec3::ZERO),
            crate::making::Making {
                art: 1,
                target: dummy,
                point: None,
                level: None,
            },
            crate::pickup::Picks::of(dummy),
        ))
        .id();
    // Frame with dt == 0.0 must not consume `just_placed`.
    world.run_system_once(run).unwrap();
    assert!(world.get::<Body>(hero).unwrap().just_placed);
    assert!(world.get::<crate::attack::Attack>(hero).is_some());
    // Next frame steps into teleport cell (2, 0): refused, halting and clearing orders.
    world
        .resource_mut::<Time<()>>()
        .advance_by(std::time::Duration::from_millis(50));
    world.run_system_once(run).unwrap();
    let body = world.get::<Body>(hero).unwrap();
    assert!(!body.just_placed);
    assert!(body.halted);
    assert!(body.target.is_none());
    assert!(world.get::<crate::attack::Attack>(hero).is_none());
    assert!(world.get::<crate::making::Making>(hero).is_none());
    assert!(world.get::<crate::pickup::Picks>(hero).is_none());
}

#[test]
fn daemon_form_1094_leg_selects_wadable_water_beyond_25_cells() {
    // #6129: `hero::run` passes `open` (not `heights.walkable_on`) to `paths::leg`, so a
    // Daemon in form 1094 sent > 25 cells across wadable water (`0x92`) picks a wadable leg
    // cell around `k = 27` instead of collapsing to `k = 2`.
    use bevy::ecs::system::RunSystemOnce;

    let mut sector = opensacred_data::world::Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![
            opensacred_data::world::Cell {
                tile: 0,
                overlays: Vec::new(),
                heights: [0; 4],
                light: [255; 4],
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0x40,
            };
            opensacred_data::world::SIDE * opensacred_data::world::SIDE
        ],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    for y in 0..opensacred_data::world::SIDE {
        for x in 4..=42 {
            sector.cells[y * opensacred_data::world::SIDE + x].ground = 0x92;
        }
    }
    let mut heights = Heights::default();
    heights.add(&sector);
    let mut world = World::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(16));
    world.insert_resource(time);
    world.init_resource::<crate::frame::WorldTick>();
    let mut hero_res = Hero::new(String::new(), Default::default(), Vec3::ZERO);
    hero_res.creature = 9;
    world.insert_resource(hero_res);
    world.insert_resource(heights);
    world.init_resource::<crate::crowd::Crowd>();
    world.init_resource::<crate::crowd::Nearest>();
    world.insert_resource(GameSpeed(1.0));
    world.init_resource::<crate::doors::ClosedDoors>();
    let mut effects = crate::effects::Effects::default();
    effects.add(
        opensacred_rules::fight::Effect {
            art: u32::from(opensacred_rules::arts::FORM),
            ..opensacred_rules::fight::Effect::new(50, 0.0)
        },
        30.0,
    );
    let mut body = Body::standing();
    body.unplaced = false;
    body.target = Some(iso::ground(40.5, 5.5));
    let entity = world
        .spawn((
            Transform::from_translation(iso::ground(2.5, 5.5)),
            body,
            effects,
        ))
        .id();
    world.run_system_once(run).unwrap();
    let course = world
        .get::<Body>(entity)
        .unwrap()
        .course
        .as_ref()
        .expect("planned course");
    let leg_cell = paths::cell_of(course.leg.x, course.leg.z);
    assert!(
        leg_cell.0 >= 25,
        "expected wadable leg >= 25, got {leg_cell:?}"
    );
}

#[test]
fn hero_sent_to_closed_cell_stops_at_beside_centre_not_border() {
    // #6130: sending the hero to a closed cell on the same floor stops at `beside`'s centre
    // without stepping toward the closed cell's border (both approaching from afar and
    // already standing adjacent).
    let mut sector = opensacred_data::world::Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![
            opensacred_data::world::Cell {
                tile: 0,
                overlays: Vec::new(),
                heights: [0; 4],
                light: [255; 4],
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0x40,
            };
            opensacred_data::world::SIDE * opensacred_data::world::SIDE
        ],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    };
    sector.cells[5 * opensacred_data::world::SIDE + 6].ground = 0x41;
    let mut heights = Heights::default();
    heights.add(&sector);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ))
        .insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO))
        .insert_resource(heights)
        .init_resource::<crate::crowd::Crowd>()
        .init_resource::<crate::crowd::Nearest>()
        .insert_resource(GameSpeed(1.0))
        .init_resource::<crate::doors::ClosedDoors>()
        .init_resource::<crate::frame::WorldTick>()
        .add_systems(
            Update,
            (
                |time: Res<Time>, mut tick: ResMut<crate::frame::WorldTick>| {
                    tick.gather(time.delta_secs());
                },
                run,
            )
                .chain(),
        );
    let closed_target = iso::ground(6.5, 5.5);
    let mut body = Body::standing();
    body.unplaced = false;
    body.target = Some(closed_target);
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(iso::ground(2.5, 5.5)), body))
        .id();
    let beside_centre = iso::ground(5.5, 5.5);
    for _ in 0..200 {
        app.update();
        if app.world().get::<Body>(hero).unwrap().target.is_none() {
            break;
        }
    }
    assert!(app.world().get::<Body>(hero).unwrap().target.is_none());
    let final_pos = app.world().get::<Transform>(hero).unwrap().translation;
    assert!(
        (final_pos - beside_centre).xz().length() <= ARRIVED,
        "expected stop at beside centre {beside_centre:?}, got {final_pos:?}"
    );
    // Ordering again from already-beside cell stops without stepping toward the closed cell.
    let before = final_pos;
    app.world_mut().get_mut::<Body>(hero).unwrap().target = Some(closed_target);
    app.world_mut().get_mut::<Body>(hero).unwrap().course = None;
    app.update();
    assert!(app.world().get::<Body>(hero).unwrap().target.is_none());
    assert_eq!(
        app.world().get::<Transform>(hero).unwrap().translation,
        before
    );
}

#[test]
fn steer_held_gates_on_moving_and_ticks_after_take_orders() {
    // #6144: (1) holding Left > 0.4 s while standing (`moving == None`) posts no walk order;
    // (2) holding Left > 0.4 s while moving posts no order on non-tick frames and leaves
    // `body.ordered() == true` after `take_orders` on tick frames.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(250),
        ))
        .insert_resource(Heights::row(&[0x40; 10]))
        .init_resource::<crate::buildings::Buildings>()
        .init_resource::<crate::attack::Aim>()
        .init_resource::<crate::frame::WorldTick>()
        .insert_resource(crate::hud::Pointer(Some(Vec2::new(400.0, 300.0))))
        .init_resource::<ButtonInput<MouseButton>>()
        .add_systems(
            Update,
            (take_orders.run_if(crate::frame::ticked), steer_held).chain(),
        );
    let projection = Projection::Orthographic(OrthographicProjection::default_3d());
    let mut camera = Camera::default();
    camera.computed.clip_from_view = projection.get_clip_from_view();
    camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
        physical_size: UVec2::new(800, 600),
        scale_factor: 1.0,
    });
    app.world_mut().spawn((
        Camera3d::default(),
        camera,
        GlobalTransform::from(
            Transform::from_xyz(100.0, 1_000.0, 100.0)
                .looking_at(Vec3::new(100.0, 0.0, 100.0), Vec3::Z),
        ),
    ));
    let mut body = Body::standing();
    body.unplaced = false;
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(iso::ground(1.5, 0.5)), body))
        .id();
    // Press Left on frame 1 (clears `just_pressed` afterwards so `pressed` holds without it).
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .clear_just_pressed(MouseButton::Left);
    // Advance past HELD (0.4 s) on a tick frame while standing (`moving == None`): no order.
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    app.update();
    app.update();
    assert!(!app.world().get::<Body>(hero).unwrap().ordered());
    // Now mark hero moving (`moving == Some(Gait::Run)`): non-tick frame posts no order.
    app.world_mut().get_mut::<Body>(hero).unwrap().moving = Some(Gait::Run);
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = None;
    app.update();
    assert!(!app.world().get::<Body>(hero).unwrap().ordered());
    // Tick frame: `take_orders` runs first, then `steer_held` posts so `ordered()` stays true.
    app.world_mut()
        .resource_mut::<crate::frame::WorldTick>()
        .seconds = Some(0.1);
    app.update();
    assert!(app.world().get::<Body>(hero).unwrap().ordered());
}

#[test]
fn fast_multi_cell_step_blocks_at_wall_and_stops_at_transition_centre() {
    // #6154 (`0x5961F5`, `0x596340`): a multi-cell frame step neither jumps over a 1-cell
    // wall nor skips past a teleport/floor-change cell, stopping at the transition's centre.
    use bevy::ecs::system::RunSystemOnce;

    let run_step = |row: &[u8]| {
        let heights = Heights::row(row);
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(250));
        world.insert_resource(time);
        world.init_resource::<crate::frame::WorldTick>();
        let mut hero_res = Hero::new(String::new(), Default::default(), Vec3::ZERO);
        hero_res.speeds = [1_000.0, 1_000.0];
        world.insert_resource(hero_res);
        world.insert_resource(heights);
        world.init_resource::<crate::crowd::Crowd>();
        world.init_resource::<crate::crowd::Nearest>();
        world.insert_resource(GameSpeed(1.0));
        world.init_resource::<crate::doors::ClosedDoors>();
        let start = iso::ground(0.5, 0.5);
        let goal = iso::ground(4.5, 0.5);
        let mut body = Body::standing();
        body.unplaced = false;
        body.target = Some(goal);
        body.course = Some(paths::Planned::new(
            goal,
            goal,
            paths::Course::Straight(start.xz()),
            start,
        ));
        let hero = world.spawn((Transform::from_translation(start), body)).id();
        world.run_system_once(run).unwrap();
        world.get::<Transform>(hero).unwrap().translation
    };

    // 1-cell wall at (2, 0) blocks a >2-cell step toward (4, 0).
    let blocked = run_step(&[0x40, 0x40, 0x41, 0x40, 0x40]);
    assert_eq!(paths::cell_of(blocked.x, blocked.z), (0, 0));

    // Teleport nibble 3 at (2, 0) stops the step at (2, 0)'s centre instead of jumping past it.
    let stopped = run_step(&[0x40, 0x40, 0x43, 0x40, 0x40]);
    assert_eq!(paths::cell_of(stopped.x, stopped.z), (2, 0));
    let centre = paths::centre((2, 0));
    assert!((stopped.xz() - centre).length() < 0.01, "{stopped:?}");
}

#[test]
fn steer_preserves_searched_window_mode_and_recomputes_leg() {
    // #6148: `Body::steer()` clears `course` so `paths::leg` recomputes toward a far target,
    // while preserving `Planned::searched()` so a 3+-cell course forces window search
    // (`Course::Way`, never `Course::Straight`) even on clear open ground.
    let mut heights = Heights::default();
    heights.add(&opensacred_data::world::Sector {
        x: 0,
        y: 0,
        id: 0,
        liquids: [0; 2],
        cells: vec![
            opensacred_data::world::Cell {
                tile: 0,
                overlays: Vec::new(),
                heights: [0; 4],
                light: [255; 4],
                heights2: [0; 4],
                offsets: [0; 2],
                flags: 0,
                ground: 0x40,
            };
            opensacred_data::world::SIDE * opensacred_data::world::SIDE
        ],
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(16),
        ))
        .insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO))
        .insert_resource(heights)
        .init_resource::<crate::crowd::Crowd>()
        .init_resource::<crate::crowd::Nearest>()
        .insert_resource(GameSpeed(1.0))
        .init_resource::<crate::doors::ClosedDoors>()
        .init_resource::<crate::frame::WorldTick>()
        .add_systems(Update, run);
    let start = iso::ground(5.5, 5.5);
    let old_leg = iso::ground(20.5, 5.5);
    let far_target = iso::ground(50.5, 5.5);
    let s = (None, 0, false);
    let searched = paths::Planned::new(
        old_leg,
        old_leg,
        paths::Course::Way(vec![((5, 5), s), ((6, 5), s), ((7, 5), s)], None),
        start,
    );
    assert!(searched.searched());
    let mut body = Body::standing();
    body.unplaced = false;
    body.target = Some(far_target);
    body.course = Some(searched);
    body.steer();
    assert!(body.course.is_none());
    let hero = app
        .world_mut()
        .spawn((Transform::from_translation(start), body))
        .id();
    app.update();
    let planned = app
        .world()
        .get::<Body>(hero)
        .unwrap()
        .course
        .as_ref()
        .expect("replanned course");
    assert!(
        matches!(planned.course, paths::Course::Way(..)),
        "expected window search Course::Way after steering a searched course, got {:?}",
        planned.course
    );
    assert!(
        (planned.sought - old_leg).xz().length() > iso::CELL,
        "expected paths::leg to recompute beyond old_leg {old_leg:?}, got {:?}",
        planned.sought
    );
    // Steering a straight course keeps `line = true` and yields `Course::Straight`.
    {
        let mut body = app.world_mut().get_mut::<Body>(hero).unwrap();
        body.course = Some(paths::Planned::new(
            old_leg,
            old_leg,
            paths::Course::Straight(start.xz()),
            start,
        ));
        body.steer();
    }
    app.update();
    let straight = app
        .world()
        .get::<Body>(hero)
        .unwrap()
        .course
        .as_ref()
        .expect("straight course");
    assert!(
        matches!(straight.course, paths::Course::Straight(..)),
        "expected Course::Straight after steering a straight course, got {:?}",
        straight.course
    );
}

#[test]
fn popup_stamped_hero_is_blocked_by_peaceful_creatures_only_and_clip_speed_takes_motion_factor() {
    // `0x4F7E10`: hero with open own-dialogue `Talking` (`Popup`, `creature == hero`, `+0x245 > 0`)
    // is blocked by peaceful live non-big non-critter creatures, still not by category-4
    // objects, while a click talk (`creature != hero`) leaves peaceful creatures passable.
    let mut world = World::new();
    let npc = world.spawn_empty().id();
    let guard = world.spawn_empty().id();
    let barrel = world.spawn_empty().id();
    let hero = world.spawn(Body::standing()).id();
    let mut crowd = crate::crowd::Crowd::default();
    crowd.add((1, 1), guard, crate::crowd::InTheWay::of(0, 0, None));
    crowd.add((2, 1), barrel, crate::crowd::InTheWay::object(None));
    let heights = Heights::house();
    let open_cell = (5, 9);
    crowd.add(open_cell, guard, crate::crowd::InTheWay::of(0, 0, None));
    crowd.add((6, 9), barrel, crate::crowd::InTheWay::object(None));

    // Click talk on an NPC does not stamp `+0x245` on the hero.
    world
        .entity_mut(hero)
        .insert(crate::talk::Talking::with(npc, true));
    let click_pass = HeroPass::from_world(&world, hero);
    assert!(!click_pass.popup_stamped);
    assert!(click_pass.passes(&heights, Some(&crowd), open_cell, None));

    // Open hero `Popup` (`creature == hero`) stamps `+0x245` on the hero.
    world
        .entity_mut(hero)
        .insert(crate::talk::Talking::with(hero, true));
    let popup_pass = HeroPass::from_world(&world, hero);
    assert!(popup_pass.popup_stamped);
    assert!(!popup_pass.passes(&heights, Some(&crowd), open_cell, None));
    assert!(popup_pass.passes(&heights, Some(&crowd), (6, 9), None));

    // `0x413610`: `hero::run` multiplies clip speed by `motions::Factors`.
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(16),
    ))
    .insert_resource(Hero::new(String::new(), Default::default(), Vec3::ZERO))
    .insert_resource(Heights::house())
    .init_resource::<crate::crowd::Crowd>()
    .init_resource::<crate::crowd::Nearest>()
    .insert_resource(GameSpeed(1.25))
    .init_resource::<crate::doors::ClosedDoors>()
    .init_resource::<crate::frame::WorldTick>()
    .init_resource::<crate::motions::Factors>()
    .add_systems(Update, run);
    let mut idle_clip = AnimationClip::default();
    idle_clip.set_duration(1.0);
    let idle_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(idle_clip);
    app.world_mut()
        .resource_mut::<crate::motions::Factors>()
        .insert_for_test(idle_handle.id(), 1.2);
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let idle_node = graph.add_clip(idle_handle.clone(), 1.0, root);
    let graph_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    let player = app
        .world_mut()
        .spawn((
            AnimationPlayer::default(),
            AnimationTransitions::new(),
            AnimationGraphHandle(graph_handle.clone()),
        ))
        .id();
    let mut clips = Clips::played_by(player);
    clips.graph = graph_handle;
    clips.idle = idle_node;
    app.insert_resource(clips);
    let mut body = Body::standing();
    body.unplaced = false;
    app.world_mut()
        .spawn((Transform::from_translation(iso::ground(5.5, 9.5)), body));
    app.update();
    let played_speed = app
        .world()
        .get::<AnimationPlayer>(player)
        .and_then(|p| p.animation(idle_node))
        .map(bevy::animation::ActiveAnimation::speed)
        .unwrap_or_default();
    assert!(
        (played_speed - 1.5).abs() < 1e-5,
        "expected 1.25 * 1.2 = 1.5, got {played_speed}"
    );
}

#[test]
fn facing_zero_vector_turns_to_screen_right() {
    // docs/re/drawing.md, "The models' turn" (`0x44DBF0`): a zero-length vector turns a model
    // to face screen right (0°, `+FRAC_PI_4`).
    let zero = facing(Vec3::ZERO);
    let right = facing(crate::npcs::heading(0.0));
    assert!(zero.abs_diff_eq(right, 1e-5), "{zero:?} vs {right:?}");
    assert!(
        zero.abs_diff_eq(Quat::from_rotation_y(FRAC_PI_4), 1e-5),
        "{zero:?}"
    );
}

#[test]
fn spawn_faces_hero_heading_from_items_table() {
    use bevy::asset::AssetApp;
    use bevy::world_serialization::WorldAsset;

    // `0x5FB530`, `0x5FB726` (docs/re/drawing.md, "The models' turn"): new-game spawn facing
    // comes from `hero.heading` (`Item::angle()`): 90° for Gladiator/Seraphim, 0° for Wood
    // Elf/Dwarf/Daemon.
    for expected in [90.0_f32, 0.0] {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Gltf>()
            .init_asset::<AnimationGraph>()
            .init_asset::<WorldAsset>()
            .add_systems(Update, spawn);

        let scene = app
            .world_mut()
            .resource_mut::<Assets<WorldAsset>>()
            .reserve_handle();
        let gltf = app.world_mut().resource_mut::<Assets<Gltf>>().add(Gltf {
            scenes: vec![scene],
            named_scenes: default(),
            meshes: default(),
            named_meshes: default(),
            materials: default(),
            named_materials: default(),
            nodes: default(),
            named_nodes: default(),
            skins: default(),
            named_skins: default(),
            default_scene: None,
            animations: default(),
            named_animations: default(),
            source: None,
        });
        let mut hero = Hero::new("hero.glb".into(), Default::default(), Vec3::ZERO);
        hero.heading = expected;
        hero.gltf = Some(gltf);
        app.insert_resource(hero);

        app.update();

        let mut query = app.world_mut().query_filtered::<&Transform, With<Body>>();
        let transform = query.single(app.world()).expect("hero body spawned");
        let actual = crate::npcs::heading_of(transform.rotation);
        let apart = (actual - expected).rem_euclid(360.0);
        assert!(
            apart.min(360.0 - apart) < 1e-3,
            "expected {expected}°, got {actual}°"
        );
    }
}

#[test]
fn clips_standing_respects_shooed_and_hero_applies_gait_fallback_speeds() {
    // `#6763`: `Clips::standing` honours `shooed` (`in_stance`) even with no hostile nearby.
    let stance = AnimationNodeIndex::new(7);
    let clips = Clips::played_by(Entity::PLACEHOLDER).with_stance(stance, Handle::default());
    let nearest = crate::crowd::Nearest::default();
    assert_eq!(
        clips.standing(&nearest, None, (false, None, false)),
        clips.idle
    );
    assert_eq!(clips.standing(&nearest, None, (false, None, true)), stance);

    // `#6757`: `clips_of_slots` records `0x5467A0` walk/run gait fallbacks and `Hero` applies
    // them through `set_gait_fallbacks`, `set_speeds`, and `set_pace`.
    let hits = std::collections::HashMap::new();
    let points = std::collections::HashMap::new();
    let presets = ["IDLE", "WALK", "RUN"];
    let run_only = crate::motions::Slots::of([(1, "IDLE"), (40, "RUN")]);
    let run_clips =
        crate::game::clips_of_slots(Some(&run_only), presets, (1, 0, false), &hits, &points);
    assert_eq!(run_clips.gait_fallbacks, [true, false]);

    let walk_only = crate::motions::Slots::of([(1, "IDLE"), (27, "WALK")]);
    let walk_clips =
        crate::game::clips_of_slots(Some(&walk_only), presets, (1, 0, false), &hits, &points);
    assert_eq!(walk_clips.gait_fallbacks, [false, true]);

    let mut hero = Hero::new("hero.glb".into(), Default::default(), Vec3::ZERO);
    hero.set_gait_fallbacks(run_clips.gait_fallbacks);
    hero.set_speeds([70, 180], 1.0, 1.0);
    assert_eq!(hero.speeds, [180.0, 180.0]);
    hero.set_pace(1.5);
    assert_eq!(hero.speeds, [270.0, 270.0]);

    hero.set_gait_fallbacks(walk_clips.gait_fallbacks);
    hero.set_speeds([70, 180], 1.0, 1.0);
    assert_eq!(hero.speeds, [70.0, 70.0]);
}

#[test]
fn hero_animate_and_fall_scale_idle_and_dying_clips_by_motions_factors() {
    // `0x413610` (#6764): `hero::animate` (idle) and `hero::fall` (dying + respawn idle) apply
    // `motions::Factors`.
    use bevy::asset::AssetApp;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<AnimationClip>()
        .init_asset::<AnimationGraph>()
        .insert_resource(GameSpeed(1.25))
        .init_resource::<Ready>()
        .init_resource::<crate::motions::Factors>()
        .insert_resource(Hero::new("hero.glb".into(), Default::default(), Vec3::ZERO))
        .add_systems(Update, (animate, fall));

    let h_idle = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(AnimationClip::default());
    let h_die = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(AnimationClip::default());
    app.world_mut()
        .resource_mut::<crate::motions::Factors>()
        .insert_for_test(h_idle.id(), 1.5);
    app.world_mut()
        .resource_mut::<crate::motions::Factors>()
        .insert_for_test(h_die.id(), 1.6);

    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let idle = graph.add_clip(h_idle, 1.0, root);
    let die = graph.add_clip(h_die, 1.0, root);
    let graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);

    let mut clips = Clips::played_by(Entity::PLACEHOLDER).with_graph(graph, idle);
    clips.player = None;
    clips.dying = vec![(opensacred_rules::undead::DYING_A, die)];
    app.insert_resource(clips);

    let body = app
        .world_mut()
        .spawn((Body::standing(), Transform::default()))
        .id();
    let player = app
        .world_mut()
        .spawn((AnimationPlayer::default(), ChildOf(body)))
        .id();

    // `hero::animate` starts idle at `GameSpeed * 1.5`.
    app.update();
    let idle_speed = app
        .world()
        .get::<AnimationPlayer>(player)
        .unwrap()
        .animation(idle)
        .unwrap()
        .speed();
    assert!((idle_speed - 1.25 * 1.5).abs() < 1e-4, "{idle_speed}");

    // `hero::fall` starts dying clip at `GameSpeed * 1.6`.
    app.world_mut()
        .entity_mut(body)
        .insert(crate::npcs::Dies::default());
    app.update();
    let die_speed = app
        .world()
        .get::<AnimationPlayer>(player)
        .unwrap()
        .animation(die)
        .unwrap()
        .speed();
    assert!((die_speed - 1.25 * 1.6).abs() < 1e-4, "{die_speed}");

    // Respawn after `LIES` seconds starts idle at `GameSpeed * 1.5`.
    app.world_mut().get_mut::<Fallen>(body).unwrap().lain = LIES + 1.0;
    app.update();
    let respawn_speed = app
        .world()
        .get::<AnimationPlayer>(player)
        .unwrap()
        .animation(idle)
        .unwrap()
        .speed();
    assert!((respawn_speed - 1.25 * 1.5).abs() < 1e-4, "{respawn_speed}");
}
