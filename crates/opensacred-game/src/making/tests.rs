use super::*;

#[test]
fn an_art_acts_only_once_its_first_clip_has_blended_in() {
    let mut world = World::new();
    let target = world.spawn_empty().id();
    // The Dwarf's 1080 bare-handed: its hit point at 0.015 of a clip of 3.98 s, its blend
    // 0.2 s (docs/re/arts.md, "The wait for the clip's blend").
    let mut playing = Playing {
        style: Style::Attacke,
        node: AnimationNodeIndex::new(7),
        length: 3.98,
        seconds: 3.98,
        point: Vec3::ZERO,
        points: vec![0.015],
        struck: 0,
        fired: 0,
        gathered: Vec::new(),
        regenerated: false,
        target,
        last: None,
        level: 1,
        factor: 1.0,
        resume: false,
        clip: None,
        graph: AssetId::default(),
        played: 0.0,
        figures: Vec::new(),
        acted: None,
        stance: None,
        lost: false,
        blend: 0.2,
    };
    // Past its point at 0.1 s, but blending: it waits.
    assert!(!playing.blended(0.1 / 3.98));
    assert!(!playing.blended(0.199 / 3.98));
    // The blend has run just after 0.2 s, and from then on it waits no more, a later
    // clip's start included.
    assert!(playing.blended(0.201 / 3.98));
    assert!(playing.blended(0.0));
    // A cast's, with no blend, never waits.
    playing.blend = 0.0;
    assert!(playing.blended(0.0));
}

#[test]
fn an_arts_case_runs_at_a_tick_once_its_first_clip_has_blended_in() {
    // docs/re/arts.md, "The wait for the clip's blend" (#5360): the roar 1014, a `Rundum` and an
    // `Attacke` of no hit point go on to their case where `Act::ready` holds, a point of the clip
    // where it is past too (`Act::due`).
    let mut world = World::new();
    let target = world.spawn_empty().id();
    let hero = world
        .spawn(Playing {
            length: 3.98,
            seconds: 3.98,
            blend: 0.2,
            ..Playing::stand_in(target)
        })
        .id();
    // The first tick at 0.1 s, in the blend; a frame between the ticks past it; the next tick.
    for (seconds, at_tick, ready) in [(0.1, true, false), (0.25, false, false), (0.3, true, true)] {
        let done = seconds / 3.98;
        let mut entity = world.entity_mut(hero);
        let Some(mut playing) = entity.get_mut::<Playing>() else {
            panic!("the hero plays no art");
        };
        let blended = playing.blended(done);
        let act = Act {
            playing,
            done,
            finished: false,
            blended,
            at_tick,
            standing: AnimationNodeIndex::new(0),
            gun_held: false,
        };
        assert_eq!(act.ready(), ready, "at {seconds} s");
        // The Dwarf's 1080's hit point, 0.015 of its clip, comes with it; a later one waits.
        assert_eq!(act.due()(0.015, done), ready, "at {seconds} s");
        assert!(!act.due()(0.5, done));
    }
}

#[test]
fn the_hurled_blades_strike_nothing_before_their_clip_has_blended_in() {
    // docs/re/arts.md, "The wait for the clip's blend" (#5360): 1054's blades.
    #[derive(Resource, Default)]
    struct Struck(Vec<Entity>);
    fn struck(mut hits: MessageReader<fight::Hit>, mut struck: ResMut<Struck>) {
        struck.0.extend(hits.read().map(|hit| hit.target));
    }
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<WorldTick>()
        .init_resource::<Struck>()
        .add_message::<fight::Hit>()
        .add_message::<Spark>()
        .add_systems(Update, (blades, struck).chain());
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    let target = app.world_mut().spawn_empty().id();
    let hero = app
        .world_mut()
        .spawn((
            Playing {
                style: Style::Blades,
                blend: 0.2,
                ..Playing::stand_in(target)
            },
            Blade {
                right: true,
                size: 50.0,
            },
        ))
        .id();
    app.world_mut().spawn((
        Name::new("Bone_weapon_01"),
        GlobalTransform::IDENTITY,
        ChildOf(hero),
    ));
    let mind = Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (76, 8));
    assert!(mind.hostile());
    let health = Health {
        current: 40,
        most: 100,
        level: 1,
    };
    let goblin = app
        .world_mut()
        .spawn((GlobalTransform::IDENTITY, mind, health))
        .id();
    // At the blade's point, but in the blend: no strike.
    app.update();
    assert!(app.world().resource::<Struck>().0.is_empty());
    // The blend run (`Playing::blended` clears it): struck.
    if let Some(mut playing) = app.world_mut().get_mut::<Playing>(hero) {
        playing.blend = 0.0;
    }
    app.update();
    assert_eq!(app.world().resource::<Struck>().0, [goblin]);
}

#[test]
fn an_art_playing_plays_its_clip_again_after_a_load_its_hits_counted_on() {
    use crate::doings::{Moment, Saves};
    let mut world = World::new();
    let (target, gone) = (world.spawn_empty().id(), Entity::PLACEHOLDER);
    let playing = Playing {
        style: Style::Hardhit,
        node: AnimationNodeIndex::new(7),
        length: 1.2,
        seconds: 0.8,
        point: Vec3::ZERO,
        points: vec![0.4],
        struck: 1,
        fired: 0,
        gathered: vec![target, gone],
        regenerated: true,
        target,
        last: Some(gone),
        level: 3,
        factor: 1.0,
        resume: false,
        clip: None,
        graph: AssetId::default(),
        played: 0.0,
        figures: Vec::new(),
        acted: Some(1),
        stance: Some(1),
        lost: true,
        blend: 0.0,
    };
    let saved = playing.saved(&Moment::default()).unwrap();
    let text = crate::saves::text_of(&saved).unwrap();
    let back = Playing::again(ron::from_str(&text).unwrap(), &Moment::default()).unwrap();
    assert!(back.resume);
    // Its clip plays again from its start: no act, stance nor lost target counted from before
    // the save.
    assert_eq!((back.acted, back.stance, back.lost), (None, None, false));
    assert_eq!(
        (back.node, back.struck, back.regenerated),
        (playing.node, 1, true)
    );
    assert_eq!((back.gathered.clone(), back.last), (vec![target], None));
    assert!((back.length / back.seconds - 1.5).abs() < 1e-6);
}

#[test]
fn a_knock_above_10_plays_the_hit_clip_and_a_weaker_none() {
    let mut world = World::new();
    let strong = world.spawn_empty().id();
    let weak = world.spawn_empty().id();
    let mut queue = bevy::ecs::world::CommandQueue::default();
    {
        let mut commands = Commands::new(&mut queue, &world);
        hit_clip(&mut commands, strong, 1_000.0);
        hit_clip(&mut commands, weak, 10.0);
    }
    queue.apply(&mut world);
    // Laid over the clip in play from 0.25 whatever the creature (#3637).
    assert_eq!(
        world.get::<crate::hit_clips::HitClipAsked>(strong),
        Some(&crate::hit_clips::HitClipAsked {
            weight: 0.25,
            layers: 1
        })
    );
    assert!(world.get::<crate::hit_clips::HitClipAsked>(weak).is_none());
}

#[test]
fn the_dominations_target_is_stopped_unheld_under_the_effect_13_of_her_level() {
    // docs/re/arts.md, "The Vampiress's", 1024: it is stopped, held by nothing, and takes the
    // effect 13 for the art's seconds, of the whole value her level.
    let mut world = World::new();
    let mut mind = Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        Some(7),
        [70.0, 180.0],
        (76, 14),
    );
    assert!(mind.hears_alarm(7, false) && mind.fighting());
    let goblin = world.spawn(mind).id();
    let mut queue = bevy::ecs::world::CommandQueue::default();
    {
        let mut commands = Commands::new(&mut queue, &world);
        vampiress::dominated(&mut commands, goblin, 20.0, 4);
    }
    queue.apply(&mut world);
    let Some(mind) = world.get::<Mind>(goblin) else {
        panic!("the goblin has no mind");
    };
    assert!(!mind.held() && !mind.fighting());
    let mut effects = crate::effects::Effects::default();
    effects.add(
        opensacred_rules::fight::Effect {
            whole: 4,
            ..opensacred_rules::fight::Effect::new(opensacred_rules::arts::DOMINATED, 0.0)
        },
        20.0,
    );
    assert_eq!(world.get::<crate::effects::Effects>(goblin), Some(&effects));
}

#[test]
fn a_rundum_looks_about_the_right_blade_then_the_left_one() {
    let (right, hand, left, here) = (Vec3::X, Vec3::Y, Vec3::Z, Vec3::ONE);
    let points = |r, h: Option<Vec3>, l| rundum_points((r, || h), l, here).collect::<Vec<_>>();
    assert_eq!(
        points(Some(right), Some(hand), Some(left)),
        [(right, true), (left, false)]
    );
    // No weapon's bone in the right hand: the hand's own; the left's alone without its hand.
    assert_eq!(points(None, Some(hand), None), [(hand, true)]);
    assert_eq!(
        points(None, None, Some(left)),
        [(here, true), (left, false)]
    );
}

/// Sector (0, 0) walked on, but for the column of cells 3, open at the row `gap` if any.
fn column_walled(gap: Option<usize>) -> crate::terrain::Heights {
    use opensacred_data::world::{Cell, SIDE, Sector};
    let cell = |ground| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    let cells = (0..SIDE * SIDE)
        .map(|k| {
            let wall = k % SIDE == 3 && Some(k / SIDE) != gap;
            cell(if wall { 0x41 } else { 0x40 })
        })
        .collect();
    let mut heights = crate::terrain::Heights::default();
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
    heights
}

#[test]
fn an_art_on_an_enemy_wants_a_line_of_sight_or_a_way() {
    let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);
    let walled = column_walled(None);
    // On the same side, the line.
    assert!(enemy_reached(
        (at(5.0, 5.0), None),
        at(9.0, 5.0),
        &walled,
        false
    ));
    // Beyond the wall, neither a line nor a way (#3361).
    assert!(!enemy_reached(
        (at(1.0, 5.0), None),
        at(6.0, 5.0),
        &walled,
        false
    ));
    // A gap down the wall: no line, but a way.
    let gapped = column_walled(Some(20));
    assert!(enemy_reached(
        (at(1.0, 5.0), None),
        at(6.0, 5.0),
        &gapped,
        false
    ));
}

#[test]
fn an_arts_first_run_wants_a_walks_line_that_no_creature_but_its_target_stops() {
    // docs/re/arts.md, "The maker's turn" (#5363): 1059 at a goblin within reach behind a wall
    // that a way goes round, which the click's test admits, is refused at its first run.
    let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);
    let gapped = column_walled(Some(20));
    let (here, there) = (at(2.0, 5.0), at(4.0, 5.0));
    assert!(enemy_reached((here, None), there, &gapped, false));
    let none = |_, _| false;
    assert!(!first_run_way(
        (here, None),
        there,
        false,
        (&gapped, false),
        none
    ));
    // On the same side, the line; one creature on it the line goes round, three across it
    // stop it.
    let (near, beyond) = (at(5.0, 5.0), at(7.0, 5.0));
    assert!(first_run_way(
        (near, None),
        beyond,
        false,
        (&gapped, false),
        none
    ));
    let between = crate::paths::cell_of(at(6.0, 5.0).x, at(6.0, 5.0).z);
    let one = |cell, _| cell == between;
    assert!(first_run_way(
        (near, None),
        beyond,
        false,
        (&gapped, false),
        one
    ));
    let stands =
        |cell: crate::paths::Cell, _| cell.0 == between.0 && (cell.1 - between.1).abs() <= 1;
    assert!(!first_run_way(
        (near, None),
        beyond,
        false,
        (&gapped, false),
        stands
    ));
    // With a gun the line of sight, which the wall stops too.
    assert!(!first_run_way(
        (here, None),
        there,
        true,
        (&gapped, false),
        none
    ));
    assert!(first_run_way(
        (near, None),
        beyond,
        true,
        (&gapped, false),
        stands
    ));
}

#[test]
fn the_dwarfs_gun_rundum_gathers_the_hostiles_in_his_sight() {
    let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);
    let walled = column_walled(None);
    let mut world = World::new();
    let [target, behind, dead, far, near, nearer, next] =
        std::array::from_fn(|_| world.spawn_empty().id());
    let here = at(5.0, 5.0);
    // Nearest first: its target, one behind the wall, one dead, one 1,000 off or more, and
    // three in his sight, of which the first two fill the slots left.
    let listed = [
        (target, at(6.0, 5.0), 60, true),
        (behind, at(1.0, 5.0), 60, true),
        (dead, at(7.0, 5.0), 60, false),
        (near, at(8.0, 5.0), 60, true),
        (nearer, at(9.0, 5.0), 60, true),
        (next, at(10.0, 5.0), 60, true),
        (far, here + Vec3::X * 1_000.0, 60, true),
    ];
    assert_eq!(
        gathers((here, None, target), listed, (&walled, false)),
        [near, nearer, next]
    );
    // The wall gapped, the one behind it is in sight.
    let gapped = column_walled(Some(5));
    assert_eq!(
        gathers((here, None, target), listed, (&gapped, false)),
        [behind, near, nearer]
    );
    // Only the target listed: none.
    assert!(
        gathers(
            (here, None, target),
            listed.into_iter().take(1),
            (&walled, false)
        )
        .is_empty()
    );
}

#[test]
fn a_walk_in_the_claw_jumps_flight_takes_the_action_and_ends_the_flight() {
    // docs/re/arts.md, "A walk while an art plays", "The Vampiress's" (#5446): 1032 sets no bit,
    // so that a walk in its flight takes the action at the next tick, the flight ending there.
    let mut world = World::new();
    let target = world.spawn_empty().id();
    let flying = |style| Playing {
        style,
        struck: 1,
        ..Playing::stand_in(target)
    };
    let takes = |ends_flight| styles::WalkOrdered::Takes { ends_flight };
    assert_eq!(
        styles::walk_ordered(&flying(Style::Jump), 1032, true),
        takes(true)
    );
    // Between the world's ticks it waits.
    assert_eq!(
        styles::walk_ordered(&flying(Style::Jump), 1032, false),
        styles::WalkOrdered::Waits
    );
    // The Gladiator's and the Seraphim's jumps hold the bit to their landing, the Daemon's charge
    // to its end: the walk is lost.
    for art in [1003, 1017] {
        assert_eq!(
            styles::walk_ordered(&flying(Style::Jump), art, true),
            styles::WalkOrdered::Lost
        );
    }
    assert_eq!(
        styles::walk_ordered(&flying(Style::Charge), 1091, true),
        styles::WalkOrdered::Lost
    );
    // Landed, the Gladiator's takes it.
    let landed = Playing {
        struck: 2,
        ..flying(Style::Jump)
    };
    assert_eq!(styles::walk_ordered(&landed, 1003, true), takes(true));
    // The Dark Elf's leap flies on, the hero walking on from its landing.
    assert_eq!(
        styles::walk_ordered(&flying(Style::Panther), 1043, true),
        takes(false)
    );
}

#[test]
fn the_dwarfs_gun_rundum_marks_its_act_at_its_last_shot_and_plays_on_to_its_stance() {
    // docs/re/arts.md, "Which arts end at their act" (#5443): its run past its last hit point sets
    // the ending flag alone, so that it ends at the second tick after its stance.
    let mut world = World::new();
    let target = world.spawn_empty().id();
    let mut playing = Playing {
        style: Style::Rundum,
        points: vec![0.2, 0.35, 0.5, 0.6, 0.65],
        ..Playing::stand_in(target)
    };
    // Its fourth shot fired: no act yet.
    playing.fired = 4;
    assert!(!strikes::gun_rundum_ends(&mut playing, true, false));
    assert_eq!(playing.acted, None);
    // Its fifth, at a tick: its act marked, and it plays on.
    playing.fired = 5;
    assert!(!strikes::gun_rundum_ends(&mut playing, true, false));
    assert_eq!(playing.acted, Some(0));
    // An attack ordered meanwhile is taken at the second tick after the act.
    playing.acted = Some(2);
    assert!(playing.lets_go());
    assert!(!strikes::gun_rundum_ends(&mut playing, true, false));
    assert_eq!(playing.acted, Some(2));
    // The second tick after its stance started ends it.
    let finished = arts::ends_after_stance(Some(2));
    assert!(strikes::gun_rundum_ends(&mut playing, true, finished));
    // A frame between the ticks, or one in its clip's blend, marks nothing.
    let mut between = Playing {
        fired: 5,
        ..playing.clone()
    };
    between.acted = None;
    assert!(!strikes::gun_rundum_ends(&mut between, false, false));
    assert_eq!(between.acted, None);
    // A clip of no hit point marks it at its first run past the blend, with no shot.
    let mut none = Playing {
        style: Style::Rundum,
        ..Playing::stand_in(target)
    };
    assert!(!strikes::gun_rundum_ends(&mut none, true, false));
    assert_eq!(none.acted, Some(0));
}

#[test]
fn a_flight_that_a_wall_stops_sparks_at_its_flier() {
    use opensacred_data::world::{Cell, SIDE, Sector};
    use std::time::Duration;
    #[derive(Resource, Default)]
    struct Seen(Vec<crate::hit_sparks::Spark>);
    fn seen(mut sparks: MessageReader<crate::hit_sparks::Spark>, mut seen: ResMut<Seen>) {
        seen.0.extend(sparks.read().copied());
    }
    // The ground of sector (0, 0) walked on, but for the column of cells 3.
    let cell = |ground| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [0; 4],
        offsets: [0; 2],
        flags: 0,
        ground,
    };
    let cells = (0..SIDE * SIDE)
        .map(|k| cell(if k % SIDE == 3 { 0x41 } else { 0x40 }))
        .collect();
    let mut heights = crate::terrain::Heights::default();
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
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(50),
        ))
        .insert_resource(heights)
        .init_resource::<Seen>()
        .add_message::<crate::hit_sparks::Spark>()
        .add_systems(Update, (leap, seen).chain());
    let at = |cells: f32| Vec3::new(cells * crate::iso::CELL, 0.0, 30.0);
    // A hero's flight from the column 1 to the 5, over the wall, stops there with the sparks;
    // one within the open ground lands with none.
    for (to, sparked) in [(5.5, true), (2.5, false)] {
        app.world_mut().resource_mut::<Seen>().0.clear();
        let flier = app
            .world_mut()
            .spawn((
                Transform::from_translation(at(1.5)),
                Leap {
                    from: at(1.5),
                    to: at(to),
                    time: 0.5,
                    flown: 0.0,
                    peak: 0.0,
                    stops: true,
                },
            ))
            .id();
        for _ in 0..15 {
            app.update();
        }
        let expected = if sparked {
            vec![crate::hit_sparks::Spark {
                art: FLIGHT_STOP_SPARKS,
                by: flier,
                on: flier,
            }]
        } else {
            Vec::new()
        };
        assert_eq!(app.world().resource::<Seen>().0, expected);
        // Stopped short of the wall, or landed on its point.
        let x = app.world().get::<Transform>(flier).map(|t| t.translation.x);
        let landed = |x: f32| (x - to * crate::iso::CELL).abs() < 1.0;
        assert!(x.is_some_and(|x| x < 3.0 * crate::iso::CELL && landed(x) != sparked));
    }
}

#[test]
fn a_wearers_bone_is_its_own_not_its_worn_items() {
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    let at = |y: f32| GlobalTransform::from_translation(Vec3::Y * y);
    let wearer = world.spawn(GlobalTransform::IDENTITY).id();
    world.spawn((Name::new(HAND_BONE), at(60.0), ChildOf(wearer)));
    // The worn item's node of the same name, at its rest pose, its last child, met first.
    let piece = world
        .spawn((
            crate::npcs::WornBy(wearer),
            GlobalTransform::IDENTITY,
            ChildOf(wearer),
        ))
        .id();
    world.spawn((Name::new(HAND_BONE), at(-36.0), ChildOf(piece)));
    let found = world
        .run_system_once(
            move |children: Query<&Children>,
                  bones: Query<(&Name, &GlobalTransform)>,
                  worn: Worn| {
                bone(wearer, &[HAND_BONE], &children, (&bones, &worn))
            },
        )
        .ok()
        .flatten();
    assert_eq!(found, Some(Vec3::Y * 60.0));
}

#[test]
fn the_dwarfs_guns_play_at_his_casts_rate() {
    // docs/re/arts.md, "The Dwarf's": the slots 147, 145 and 146 at the stats' `+0x3E` times
    // 0.01, so 1.5 at the casts' speed 150, whatever his attack speed.
    let slots = Slots::of([(147, "FLAMER"), (145, "MORTAR"), (146, "CANNON")]);
    let guns = super::clips(8, 13, Some(&slots), &HashMap::new());
    let node = |name: &ArtClipName| hero::ArtNode {
        style: name.style,
        node: None,
        clip: None,
        points: Vec::new(),
        rate: name.rate,
        fixed: name.fixed,
        cast: name.cast,
        halved: name.halved,
        blend: name.blend,
    };
    for style in [Style::Flamer, Style::Mortar, Style::Cannon] {
        let gun = node(guns.iter().find(|clip| clip.style == style).unwrap());
        let rate = art_rate(&gun, gun.rate, None, (1.4, arts::cast_rate(150.0)));
        assert!((rate - 1.5).abs() < 1e-6, "{style:?}: {rate}");
    }
    // A kick at its rate itself, another art times the attack's clip speed, and from the saddle
    // by its saddle's rate.
    let mut art = node(guns.first().unwrap());
    art.cast = false;
    assert_eq!(art_rate(&art, 1.0, None, (1.4, 1.5)), 1.0);
    art.fixed = false;
    assert_eq!(art_rate(&art, 0.5, None, (1.4, 1.5)), 0.7);
    assert_eq!(
        art_rate(&art, 0.5, Some(SaddleRate::Attack), (1.4, 1.5)),
        1.4
    );
    assert_eq!(art_rate(&art, 0.5, Some(SaddleRate::One), (1.4, 1.5)), 1.0);
}

#[test]
fn the_heroes_arts_play_their_models_clips_with_their_hit_points() {
    let slots = Slots::of([
        (211, "SERA_SPECIAL_MULTI_1H"),
        (153, "SERA_ATTACK_SPECIAL10"),
    ]);
    let points = HashMap::from([(
        "SERA_SPECIAL_MULTI_1H".to_owned(),
        vec![0.137, 0.228, 0.316, 0.454, 0.577, 0.726, 0.747, 0.0],
    )]);
    let clips = clips(1, 1, Some(&slots), &points);
    let attacke = clips.iter().find(|c| c.style == Style::Attacke).unwrap();
    assert_eq!(attacke.clip.as_deref(), Some("SERA_SPECIAL_MULTI_1H"));
    assert_eq!((attacke.points.len(), attacke.rate), (7, 0.73));
    let rundum = clips.iter().find(|c| c.style == Style::Rundum).unwrap();
    assert!(rundum.points.is_empty());
    // Her `Hardhit` plays one of the attack's clips.
    let hardhit = clips.iter().find(|c| c.style == Style::Hardhit).unwrap();
    assert_eq!(hardhit.clip, None);
    // The Mage's executor has the generic `Attacke` and `Hardhit` alone of those (#4601); his
    // spells play the clip of their slot whatever he holds, at their own rate (#872).
    let generic: Vec<_> = super::clips(3, 1, Some(&slots), &points)
        .iter()
        .map(|clip| (clip.style, clip.fixed))
        .collect();
    assert_eq!(generic, [(Style::Attacke, true), (Style::Hardhit, true)]);
    let mage = Slots::of([(155, "MAGE_CAST_MAGIC02"), (161, "MAGE_CAST_MAGIC08")]);
    let casts = super::clips(3, 4, Some(&mage), &points);
    let fireball = arts::style(spells::FIREBALL).unwrap();
    let cast = casts.iter().find(|c| c.style == fireball).unwrap();
    assert_eq!(cast.clip.as_deref(), Some("MAGE_CAST_MAGIC02"));
    assert!(cast.fixed && cast.rate == 1.0);
    // With his model's slots, his casts and the `Hardhit`'s attack's clip.
    assert_eq!(
        casts.iter().map(|c| c.style).collect::<Vec<_>>(),
        [Style::Hardhit, Style::Cast(155), Style::Cast(161)]
    );
}

#[test]
fn the_mortar_wants_its_point_on_the_makers_floor_and_a_straight_way_in_a_dungeon() {
    let cell = crate::iso::CELL;
    let here = Vec3::new(0.5, 0.0, 0.5) * cell;
    let point = Vec3::new(6.5, 0.0, 0.5) * cell;
    // A wall across the line at the cell 3.
    let walkable = |(x, _): crate::paths::Cell| x != 3;
    let floor = Some((1, 2, 0));
    // Outside a dungeon the shell flies over the wall.
    assert!(mortar_reaches((here, None), (point, None), false, walkable));
    // In one it wants a straight way.
    assert!(!mortar_reaches((here, None), (point, None), true, walkable));
    assert!(mortar_reaches((here, None), (point, None), true, |_| true));
    // Its point on another floor than the maker's, never.
    assert!(!mortar_reaches((here, None), (point, floor), false, |_| {
        true
    }));
    assert!(!mortar_reaches((here, floor), (point, None), true, |_| {
        true
    }));
    assert!(mortar_reaches((here, floor), (point, floor), true, |_| {
        true
    }));
}

#[test]
fn a_point_wants_a_straight_way_a_place_to_stand_and_the_makers_floor() {
    let cell = crate::iso::CELL;
    let here = Vec3::new(0.5, 0.0, 0.5) * cell;
    let point = Vec3::new(6.5, 0.0, 0.5) * cell;
    let floor = Some((1, 2, 0));
    let open = |_| true;
    assert!(point_reached((here, None), (point, None), (open, open)));
    // A wall across the line at the cell 3, wherever.
    assert!(!point_reached(
        (here, None),
        (point, None),
        (|(x, _)| x != 3, open)
    ));
    // The water there, which the line flies over and nothing stands on (#3358).
    assert!(point_reached(
        (here, None),
        (point, None),
        (open, |(x, _)| x != 3)
    ));
    // The point's own cell not to be stood on.
    assert!(!point_reached(
        (here, None),
        (point, None),
        (open, |(x, _)| x != 6)
    ));
    // Another floor than the maker's.
    assert!(!point_reached((here, None), (point, floor), (open, open)));
    assert!(point_reached((here, floor), (point, floor), (open, open)));
}

#[test]
fn a_boss_by_its_rank_is_knocked_back_at_a_lower_chance() {
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    let boss = world.spawn(fight::Ranked(fight::Rank::Boss)).id();
    let champion = world.spawn(fight::Ranked(fight::Rank::Champion)).id();
    let common = world.spawn_empty().id();
    let bosses = world
        .run_system_once(move |ranks: Query<&fight::Ranked>| {
            [boss, champion, common].map(|entity| is_boss(&ranks, entity))
        })
        .unwrap();
    assert_eq!(bosses, [true, false, false]);
    // A kick of the level 1 at a goblin of level 10: 50 % at a common creature, 50/1.3 at a boss.
    let mut mind = Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (76, 8));
    mind.thinks.level = 10;
    let knocks = |boss| {
        let mut dice = Rng::of(50, 39, 10);
        (0..10_000)
            .filter(|_| knocks_back(&mut dice, 1, &mind, boss))
            .count()
    };
    assert!((4_700..5_300).contains(&knocks(false)));
    assert!((3_600..4_200).contains(&knocks(true)));
    assert!(may_knock(1, &mind, true));
}

#[test]
fn a_kick_sparks_at_its_target_living_or_dead_and_strikes_only_the_living() {
    // docs/re/arts.md, "The kicks": the sparks come whether the target lives or not, the strike
    // dropped at a body, and none where no creature is its target.
    let health = |current| Health {
        current,
        most: 100,
        level: 1,
    };
    assert_eq!(kicks::kicked(Some(&health(40)), false), (true, true));
    // Struck down this frame, or dying, or lying dead.
    assert_eq!(kicks::kicked(Some(&health(0)), false), (true, false));
    assert_eq!(kicks::kicked(None, true), (true, false));
    // No creature.
    assert_eq!(kicks::kicked(None, false), (false, false));
}

#[test]
fn a_slide_goes_from_its_kickers_place_and_ends_where_its_kicker_is_gone_or_itself() {
    use std::time::Duration;
    // docs/re/arts.md, "The slide" (#4707).
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(50),
        ))
        .insert_resource(column_walled(None))
        .add_message::<fight::Hit>()
        .add_systems(Update, knock);
    let at = |x: f32| crate::iso::ground(x + 0.5, 10.5);
    let kicker = app
        .world_mut()
        .spawn(GlobalTransform::from_translation(at(5.0)))
        .id();
    let knocked = |app: &mut App, by: Option<Entity>| {
        let world = app.world_mut();
        let entity = world
            .spawn((
                Transform::from_translation(at(6.0)),
                crate::crowd::InTheWay::object(None),
            ))
            .id();
        world.entity_mut(entity).insert(Knocked {
            by: by.unwrap_or(entity),
            left: 1_000.0,
            held: 0.0,
            throw: None,
            unheld: false,
        });
        entity
    };
    let sliding = knocked(&mut app, Some(kicker));
    let alone = knocked(&mut app, None);
    let gone = app.world_mut().spawn_empty().id();
    let orphan = knocked(&mut app, Some(gone));
    app.world_mut().despawn(gone);
    for _ in 0..3 {
        app.update();
    }
    let x = |app: &App, entity| {
        app.world()
            .get::<Transform>(entity)
            .map(|t| t.translation.x)
    };
    // Away from its kicker, sliding on.
    assert!(x(&app, sliding).is_some_and(|x| x > at(6.0).x + 1.0));
    assert!(app.world().get::<Knocked>(sliding).is_some());
    // Knocked by itself or by one gone, it stands, its slide over.
    for entity in [alone, orphan] {
        assert_eq!(x(&app, entity), Some(at(6.0).x));
        assert!(app.world().get::<Knocked>(entity).is_none());
    }
}

#[test]
fn the_clip_in_play_lasts_its_seconds_at_its_speed() {
    let mut animations = Assets::<AnimationClip>::default();
    let mut clip = AnimationClip::default();
    clip.set_duration(3.0);
    let clip = animations.add(clip);
    let (graph, node) = AnimationGraph::from_clip(clip);
    let mut player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions
        .play(&mut player, node, Duration::ZERO)
        .set_speed(1.5);
    let seconds = in_play((&player, &transitions), Some(&graph), &animations);
    assert_eq!(seconds, Some(2.0));
    // Two loops last twice as long; one for ever lasts past any end, its streak 1 s.
    if let Some(playing) = player.animation_mut(node) {
        playing.set_repeat(bevy::animation::RepeatAnimation::Count(2));
    }
    assert_eq!(
        in_play((&player, &transitions), Some(&graph), &animations),
        Some(4.0)
    );
    if let Some(playing) = player.animation_mut(node) {
        playing.repeat();
    }
    let looping = in_play((&player, &transitions), Some(&graph), &animations);
    assert_eq!(looping, Some(f32::INFINITY));
    assert_eq!(
        looping.map(opensacred_rules::particles::streak_seconds),
        Some(1.0)
    );
    // A stop's stance (#5218) ends so far on that its streak lasts 0 ms.
    if let Some(playing) = player.animation_mut(node) {
        playing.set_repeat(bevy::animation::RepeatAnimation::Count(
            crate::hero::STOP_LOOPS,
        ));
    }
    let stopped = in_play((&player, &transitions), Some(&graph), &animations);
    assert_eq!(stopped, Some(0.0));
    assert_eq!(
        stopped.map(opensacred_rules::particles::streak_seconds),
        Some(0.0)
    );
    // No graph, or nothing playing: none.
    assert_eq!(in_play((&player, &transitions), None, &animations), None);
    let idle = AnimationTransitions::new();
    assert_eq!(in_play((&player, &idle), Some(&graph), &animations), None);
}

#[test]
fn a_spell_holds_the_bit_0x10_until_its_act_and_an_art_by_its_own_runs() {
    // docs/re/arts.md, "A click during the cast" and "A walk while an art plays".
    let target = Entity::PLACEHOLDER;
    let mut cast = Playing {
        style: Style::Cast(154),
        ..Playing::stand_in(target)
    };
    assert!(cast.holds_bit(2));
    cast.struck = 1;
    assert!(!cast.holds_bit(2));
    let mut bite = Playing::stand_in(target);
    assert!(!bite.holds_bit(1030) && bite.holds_bit(1010));
    // The bite holds it from its act, the backbreaker loses it at its let-go.
    bite.struck = 1;
    assert!(bite.holds_bit(1030) && !bite.holds_bit(1010));
}

#[test]
fn an_attack_ordered_after_a_spells_act_is_taken_at_the_second_tick_after_it() {
    // docs/re/arts.md, "A click during the cast" (#5393): not held to the cast's end.
    let mut cast = Playing {
        style: Style::Cast(154),
        ..Playing::stand_in(Entity::PLACEHOLDER)
    };
    assert!(!cast.lets_go());
    cast.spell_acts();
    assert!(cast.struck == 1 && !cast.holds_bit(2));
    // The ticks of the world after it, as `styles::advance` counts them.
    let mut taken = Vec::new();
    for _ in 0..3 {
        taken.push(cast.lets_go());
        cast.acted = cast.acted.map(|ticks| ticks + 1);
    }
    assert_eq!(taken, [false, false, true]);
}

#[test]
fn the_daemons_attacke_with_a_bow_is_the_attackes_shot() {
    // Her `Attacke` 1092 with a bow or a crossbow is 1063's shot, as every class's own (#5042);
    // with a gun, bare-handed or for her other arts, no shot.
    assert_eq!(bow_shot(1092, true, false), Some(arts::BOW_ATTACKE));
    assert_eq!(bow_shot(1080, true, false), Some(arts::BOW_ATTACKE));
    assert_eq!(bow_shot(1092, true, true), None);
    assert_eq!(bow_shot(1092, false, false), None);
    for art in [1090, 1091, 1097] {
        assert_eq!(bow_shot(art, true, false), None, "{art}");
    }
    assert_eq!(bow_shot(1070, true, false), Some(arts::BOW_HARDHIT));
    assert_eq!(bow_shot(1069, true, false), Some(arts::BOW_RUNDUM));
}

#[test]
fn an_attacke_takes_the_nearest_of_the_heros_list_once_its_target_dies_or_leaves() {
    let [target, far, near, friend] = [1, 2, 3, 4].map(Entity::from_raw_u32).map(Option::unwrap);
    let creature = |distance, hostile| Candidate {
        id: 0,
        distance,
        reach: 130,
        hostile,
        alive: true,
    };
    // The hero's list, nearest first: a creature he may not strike, then two goblins.
    let listed = [
        (friend, creature(20, false)),
        (near, creature(60, true)),
        (far, creature(120, true)),
    ];
    // Its target alive within the reach and 45, whether listed or not, its hostility not asked.
    let kept = creature(100, false);
    assert_eq!(
        strikes::attacke_next(target, Some(kept), &listed),
        Some(target)
    );
    // Dead, a body, or beyond the reach and 45: the nearest of the list it may strike.
    let dead = Candidate {
        alive: false,
        ..kept
    };
    assert_eq!(
        strikes::attacke_next(target, Some(dead), &listed),
        Some(near)
    );
    assert_eq!(strikes::attacke_next(target, None, &listed), Some(near));
    let beyond = creature(176, true);
    assert_eq!(
        strikes::attacke_next(target, Some(beyond), &listed),
        Some(near)
    );
    // A listed target beyond them is not taken again; none left ends the art.
    let listed = [(near, beyond), (far, creature(120, true))];
    assert_eq!(strikes::attacke_next(near, None, &listed), Some(far));
    assert_eq!(strikes::attacke_next(near, None, &listed[..1]), None);
}

#[test]
fn an_attacke_that_lost_its_target_gives_a_running_combo_no_next_step() {
    let target = Entity::from_raw_u32(1).unwrap();
    assert!(Playing::acted_at(target).next_step_due(1059, None));
    assert!(!Playing::lost_at(target).next_step_due(1059, None));
}

#[test]
fn a_boon_on_a_friend_is_his_but_the_daemons_forms_change_their_maker_on_any_creature() {
    // docs/re/arts.md, "The special weapon arts" and "The Daemon's" (#3124, #5365).
    let [hero, target] = [1, 2].map(Entity::from_raw_u32).map(Option::unwrap);
    assert_eq!(boons::bearer(Some(2), 1015, (hero, target), true), target);
    assert_eq!(boons::bearer(Some(2), 1015, (hero, target), false), hero);
    assert_eq!(boons::bearer(Some(0), 1015, (hero, target), true), hero);
    for form in [arts::FORM, 1097, 1100] {
        assert_eq!(boons::bearer(Some(2), form, (hero, target), true), hero);
    }
}

#[test]
fn a_knocks_stop_ends_a_creatures_cast_and_walk_but_spares_an_idle_one_and_one_near_death() {
    // docs/re/arts.md, "The kicks" (#5370): the event 3's stop `0x54E6D0(0, 1)`.
    use crate::creature_casts::Casting;
    use crate::npcs::{ClipActs, ScriptClip, Walk};
    let mut world = World::new();
    let health = |current| Health {
        current,
        most: 50,
        level: 1,
    };
    let cast = || Casting::new(1, 0, Entity::PLACEHOLDER, Vec3::ZERO);
    let caster = world
        .spawn((
            health(50),
            cast(),
            ScriptClip::casting(10, 0.5),
            ClipActs,
            Walk::to(Vec3::X, None, 1.0),
        ))
        .id();
    stop(world.entity_mut(caster));
    let caster = world.entity(caster);
    assert!(!caster.contains::<Casting>() && !caster.contains::<ScriptClip>());
    assert!(!caster.contains::<ClipActs>() && !caster.contains::<Walk>());
    // An idle one keeps its fidget; one of a health of 1 its cast.
    let idle = world.spawn((health(50), ScriptClip::fidget(1))).id();
    stop(world.entity_mut(idle));
    assert!(world.entity(idle).contains::<ScriptClip>());
    let dying = world
        .spawn((health(1), cast(), ScriptClip::casting(10, 0.5)))
        .id();
    stop(world.entity_mut(dying));
    assert!(world.entity(dying).contains::<Casting>());
    assert!(world.entity(dying).contains::<ScriptClip>());
    // A knocker's own clip, given after the stop, plays.
    let thrown = world
        .spawn((health(50), cast(), ScriptClip::casting(10, 0.5)))
        .id();
    world
        .commands()
        .entity(thrown)
        .queue(stop)
        .insert(ScriptClip::fall(arts::HIT_CLIP));
    world.flush();
    assert!(!world.entity(thrown).contains::<Casting>());
    assert_eq!(
        world.get::<ScriptClip>(thrown).map(ScriptClip::slot),
        Some(arts::HIT_CLIP)
    );
}

#[test]
fn the_flamers_flames_burn_and_end_at_its_runs_alone() {
    // docs/re/arts.md, "The Dwarf's", 1085: at every run while what is left of its clip lies
    // below 0.65 its line burns, and below 0.2 it ends; its runs come at the world's ticks alone
    // ("At the world's ticks"), so that a frame between them does neither.
    use super::guns::Flames;
    for (left, runs, flames) in [
        (0.7, true, Flames::Wait),
        (0.5, true, Flames::Burn),
        (0.5, false, Flames::Wait),
        (0.1, true, Flames::End),
        (0.1, false, Flames::Wait),
    ] {
        assert_eq!(Flames::at(left, runs), flames, "{left} left, runs {runs}");
    }
}

#[test]
fn the_cannons_shot_passes_a_cell_that_arrows_fly_over_and_stops_at_a_wall() {
    // docs/re/arts.md, "The Dwarf's": the shot steps to the first cell that `0x636A60` refuses,
    // passing those of the ground byte's low nibble 2 (fences, low walls, water); a wall's (1)
    // stops it.
    use opensacred_rules::arts::{CANNON_STEP, CANNON_STEPS};
    let from = crate::iso::ground(0.5, 0.5).xz();
    let mut grounds = [0x40; 11];
    grounds[5] = 0x42;
    let open = crate::terrain::Heights::row(&grounds);
    let all = CANNON_STEP * f32::from(u8::try_from(CANNON_STEPS).unwrap());
    assert_eq!(super::guns::cannon_reach(&open, from, Vec2::X, None), all);
    // Its 13th step of 40 from the cell's middle is the first on the wall's cell 10.
    grounds[10] = 0x41;
    let walled = crate::terrain::Heights::row(&grounds);
    assert_eq!(
        super::guns::cannon_reach(&walled, from, Vec2::X, None),
        12.0 * CANNON_STEP
    );
}

#[test]
fn a_landing_of_1091_takes_off_a_forms_turn_and_fierceness_but_leaves_its_resistance() {
    // docs/re/arts.md, "The Daemon's": 1091's landing takes off every effect keyed by 1094 and by
    // `0x4321` (`0x5888F0`), the forms' 53, 1097's 3 and 1, and their 60 among them; each
    // form's resistance is keyed by the form, and stays.
    let record = |id| opensacred_data::tables::WeaponArt {
        id,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        value_3c: 0,
        regeneration: [4.0, 0.5],
        distance: 0,
        launch: 2,
        factor: [44.0, 1.0],
        value_58: [10.0, 20.0],
        value_60: [15, 5],
        value_68: [15, 871],
        classes: 0x80_0000,
        flags: 0,
    };
    for (form, resistance) in [(1097, 7), (1098, 8), (1099, 10), (1100, 9)] {
        let boon = arts::form(&record(form), 3).unwrap();
        let mut effects = crate::effects::Effects::default();
        for (effect, seconds) in boon.effects {
            effects.add(effect, seconds);
        }
        effects.take_off(&[1094, arts::DAEMON_FORM]);
        let left: Vec<(u32, u32)> = effects
            .timed()
            .iter()
            .filter(|timed| timed.left > 0.0)
            .map(|timed| (timed.effect.id, timed.effect.art))
            .collect();
        assert_eq!(left, [(resistance, u32::from(form))], "{form}");
    }
}

#[test]
fn a_spells_lock_reads_its_targets_effects_but_of_the_launch_types_0_and_5() {
    // docs/re/arts.md, "The spells' lock and their objects' tables": the test refuses a spell
    // while its target holds an effect keyed by it, its caster for the launch types 0 and 5 or
    // without a creature for its target (`0x51DA76`); a weapon art's lock is its maker's.
    let keyed = |art| {
        let mut effects = crate::effects::Effects::default();
        effects.add(
            opensacred_rules::fight::Effect {
                art,
                ..opensacred_rules::fight::Effect::new(0x22, 1.0)
            },
            10.0,
        );
        effects
    };
    let (locked, free, art_locked) = (keyed(25), crate::effects::Effects::default(), keyed(1044));
    let refused = |art: u16, launch, own, target| {
        lock_holder((art, Some(launch)), Some(own), target)
            .is_some_and(|effects| effects.holds_any(arts::refused_while(art)))
    };
    assert!(refused(25, 1, &free, Some(Some(&locked))));
    assert!(!refused(25, 1, &locked, Some(Some(&free))));
    assert!(!refused(25, 2, &locked, Some(None)));
    assert!(refused(25, 5, &locked, Some(Some(&free))));
    assert!(refused(25, 0, &locked, Some(Some(&free))));
    assert!(refused(25, 1, &locked, None));
    assert!(refused(1044, 1, &art_locked, Some(Some(&free))));
}

#[test]
fn under_a_combo_the_dwarfs_sweep_and_a_short_cast_play_on_to_the_runners_test() {
    // docs/re/arts.md, "A hero's combos", "The spells' cast" (#5468).
    let target = Entity::PLACEHOLDER;
    let acted = Playing {
        struck: 1,
        ..Playing::stand_in(target)
    };
    // The Dwarf's 1084 at its act under a combo plays on, its own clip in play: the runner gives
    // no step with half its clip left, and one below 0.3 left.
    let mut sweep = Playing {
        style: Style::Sweep,
        ..acted.clone()
    };
    strikes::sweep_ends(&mut sweep, arts::SWEEP, true);
    assert_eq!(sweep.stance, None);
    let due = |left: f32, playing: &Playing| {
        opensacred_rules::combos::next_step_due(
            true,
            left,
            arts::SWEEP,
            playing.stance.is_some(),
            None,
        )
    };
    assert!(!due(0.5, &sweep));
    assert!(due(0.29, &sweep));
    // Once the combo has gone, and without one at its act, it ends at the next tick.
    strikes::sweep_ends(&mut sweep, arts::SWEEP, false);
    assert_eq!(sweep.stance, Some(1));
    let mut alone = Playing {
        style: Style::Sweep,
        ..acted.clone()
    };
    strikes::sweep_ends(&mut alone, arts::SWEEP, false);
    assert_eq!(alone.stance, Some(1));
    // A stance that its clip's end started is kept, and before its act it ends not.
    let mut late = Playing {
        stance: Some(0),
        ..acted.clone()
    };
    strikes::sweep_ends(&mut late, arts::SWEEP, false);
    assert_eq!(late.stance, Some(0));
    let mut early = Playing::stand_in(target);
    strikes::sweep_ends(&mut early, arts::SWEEP, false);
    assert_eq!(early.stance, None);

    // A cast of a clip of 0.8 s that acted, with 0.29 s of it left: alone it ends; under a combo
    // it plays on, the runner giving no step until less than 0.3 of its clip is left, 0.24 s.
    let cast = Playing {
        style: Style::Cast(154),
        seconds: 0.8,
        ..acted
    };
    assert!(magic::cast_ends(&cast, 0.29, false, false));
    assert!(!magic::cast_ends(&cast, 0.29, false, true));
    let step = |left: f32| {
        opensacred_rules::combos::next_step_due(true, left / 0.8, 154, false, Some(left))
    };
    assert!(!step(0.29));
    assert!(step(0.23));
    // Its clip done, it ends under a combo too; before its act it ends not.
    assert!(magic::cast_ends(&cast, 0.0, true, true));
    let unacted = Playing { struck: 0, ..cast };
    assert!(!magic::cast_ends(&unacted, 0.1, false, false));
}

#[test]
fn ctrl_makes_the_wood_elfs_bow_rundum_on_bare_ground_and_without_it_nothing() {
    // docs/re/arts.md, "An art in a strike": Ctrl skips the launch test of a class's bow art
    // with a bow in hand, so that it is made at the point clicked.
    use bevy::camera::CameraProjection;
    let rundum = WeaponArt {
        id: 1061,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        value_3c: 0,
        regeneration: [15.0, 1.0],
        distance: 130,
        launch: 1,
        factor: [1.0, 0.0],
        value_58: [0.0, 0.0],
        value_60: [0, 0],
        value_68: [0, 0],
        classes: 0,
        flags: 0,
    };
    let entry = opensacred_data::heroes::HeroArt {
        table: 2,
        id: 1061,
        level: 1,
        bonus: 0,
        flags: 0,
        time: 15.0,
        factor: 1.0,
        remaining: 0.0,
    };
    let mut arts = HeroArts::new_game(
        std::path::Path::new("no assets"),
        5,
        &[entry],
        Vec::new(),
        None,
    );
    arts.tables = std::sync::Arc::new(opensacred_data::tables::Arts {
        spells: Vec::new(),
        weapon_arts: vec![rundum],
    });
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(crate::hud::Pointer(Some(Vec2::new(400.0, 300.0))))
        .insert_resource(crate::under_cursor::UnderCursor(None))
        .insert_resource(Selected(Some(1061)))
        .insert_resource(arts)
        .add_message::<crate::trample::Start>()
        .add_systems(Update, aim);
    let world = app.world_mut();
    let mut projection = OrthographicProjection {
        far: 5_000.0,
        ..OrthographicProjection::default_3d()
    };
    projection.update(800.0, 600.0);
    let mut camera = Camera::default();
    camera.computed.clip_from_view = projection.get_clip_from_view();
    camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
        physical_size: UVec2::new(800, 600),
        scale_factor: 1.0,
    });
    // The cursor over the ground at 100,0,0.
    world.spawn((
        camera,
        GlobalTransform::from(
            Transform::from_xyz(100.0, 1_000.0, 0.0)
                .looking_at(Vec3::new(100.0, 0.0, 0.0), Vec3::Z),
        ),
    ));
    let bow = crate::fight::Holding(opensacred_rules::fight::Holds {
        ranged: true,
        class: 7,
        ..default()
    });
    let hero = world
        .spawn((
            Transform::default(),
            GlobalTransform::default(),
            Body::standing(),
            bow,
        ))
        .id();
    let press = |app: &mut App, ctrl: bool| {
        let world = app.world_mut();
        world.entity_mut(hero).remove::<Making>();
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        if ctrl {
            keys.press(KeyCode::ControlLeft);
        }
        let mut buttons = world.resource_mut::<ButtonInput<MouseButton>>();
        buttons.reset_all();
        buttons.press(MouseButton::Right);
        app.update();
        app.world()
            .get::<Making>(hero)
            .map(|making| (making.art, making.target, making.point))
    };
    // Without Ctrl, no creature under the cursor: nothing.
    assert_eq!(press(&mut app, false), None);
    // With Ctrl: made on the hero at the ground's point.
    let (art, target, point) = press(&mut app, true).unwrap();
    assert_eq!((art, target), (1061, hero));
    assert!(point.is_some_and(|point| point.distance(Vec3::new(100.0, 0.0, 0.0)) < 1.0));
    // A sword in hand: Ctrl skips nothing.
    app.world_mut()
        .entity_mut(hero)
        .insert(crate::fight::Holding(opensacred_rules::fight::Holds {
            weapon: true,
            class: 1,
            ..default()
        }));
    assert_eq!(press(&mut app, true), None);
}
