//! Tests of combat art execution, targeting, and timed effects.

use super::*;

#[test]
fn the_daemons_emperor_fans_its_bolts_and_her_breath_leaves_her_at_her_acts_part() {
    // docs/re/arts.md, "The Daemon's": once `left` is below her act's part
    // ([`arts::DAEMON_ACTS`]), 1103 sends its fan of bolts of its magic and its physical damage
    // toward its target, and 1102's breath leaves her place toward the order's point.
    let record = weapon_art(1103, [0.0, 0.0], [10.0, 10.0], ([3, 0], [1, 0]));
    let level = 2;
    let mut stage = Stage::new(9, record.clone());
    let goblin = stage.creature(Vec3::X * 200.0, true, 40);
    stage.play(Playing {
        style: Style::Fan,
        level,
        ..Playing::stand_in(goblin)
    });
    stage.run(0.95 - arts::DAEMON_ACTS, true);
    assert!(stage.drain::<crate::bolts::Launch>().is_empty());
    stage.run(1.05 - arts::DAEMON_ACTS, true);
    let bolts = stage.drain::<crate::bolts::Launch>();
    let n = arts::daemon_ratio(&record, level);
    assert_eq!(bolts.len(), usize::try_from(2 * n + 1).unwrap());
    let damages = [
        arts::ring_poison(&record, level, 1.0),
        0.0,
        arts::fan_magic(&record, level, 1.0),
        0.0,
    ];
    for bolt in &bolts {
        assert_eq!((bolt.shooter, bolt.damages), (stage.hero, damages));
    }
    let sounds: Vec<_> = stage
        .drain::<crate::sfx::PlayAt>()
        .into_iter()
        .map(|play| match play.sound {
            crate::sfx::Of::Id(id) => Some(id),
            crate::sfx::Of::Profile(..) => None,
        })
        .collect();
    assert_eq!(sounds, [Some(2122)]);
    assert!(stage.regenerating());

    // Daemon's 1103 calls `DEMON_CAST` (2122) a second time when the fan count exceeds 9
    // (`0x51B262`; 9 bolts at `n = 4` plays once, 11 bolts at `n = 5` plays twice).
    for (n_base, expected_bolts, expected_plays) in [(4, 9, 1), (5, 11, 2)] {
        let record = weapon_art(1103, [0.0, 0.0], [10.0, 10.0], ([n_base, 0], [1, 0]));
        let mut stage = Stage::new(9, record);
        let goblin = stage.creature(Vec3::X * 200.0, true, 40);
        stage.play(Playing {
            style: Style::Fan,
            level: 1,
            ..Playing::stand_in(goblin)
        });
        stage.run(1.05 - arts::DAEMON_ACTS, true);
        assert_eq!(stage.drain::<crate::bolts::Launch>().len(), expected_bolts);
        let sounds: Vec<_> = stage
            .drain::<crate::sfx::PlayAt>()
            .into_iter()
            .filter_map(|play| match play.sound {
                crate::sfx::Of::Id(id) => Some(id),
                crate::sfx::Of::Profile(..) => None,
            })
            .collect();
        assert_eq!(sounds, vec![2122; expected_plays]);
    }

    let record = weapon_art(1102, [10.0, 10.0], [0.0; 2], ([3, 0], [1, 0]));
    let mut stage = Stage::new(9, record);
    let hero = stage.hero;
    stage.play(Playing {
        style: Style::Breath,
        point: Vec3::X * 300.0,
        ..Playing::stand_in(hero)
    });
    let breaths = |stage: &mut Stage| {
        let world = stage.app.world_mut();
        world.query::<&crate::breath::Breath>().iter(world).count()
    };
    stage.run(0.95 - arts::DAEMON_ACTS, true);
    assert_eq!(breaths(&mut stage), 0);
    stage.run(1.05 - arts::DAEMON_ACTS, true);
    assert_eq!(breaths(&mut stage), 1);
    assert!(stage.regenerating());

    // On foot, 1102 ordered on a creature turns her to the order's point rather than to the
    // creature (`0x51B764`; docs/re/arts.md, "The Daemon's", #5389).
    let mut record = weapon_art(1102, [10.0, 10.0], [0.0; 2], ([3, 0], [1, 0]));
    record.launch = 0;
    let mut stage = Stage::new(9, record);
    let creature_at = Vec3::X * 200.0;
    let point = Vec3::Z * 200.0;
    let goblin = stage.creature(creature_at, true, 40);
    stage.app.world_mut().entity_mut(stage.hero).insert(Making {
        art: 1102,
        target: goblin,
        point: Some(point),
        level: None,
    });
    stage.run(0.0, true);
    let facing = stage
        .app
        .world()
        .get::<Transform>(stage.hero)
        .unwrap()
        .rotation;
    assert!(
        (facing * Vec3::X - hero::facing(point) * Vec3::X).length() < 1e-4,
        "{facing:?} vs {:?}",
        hero::facing(point)
    );
}

#[test]
fn the_dwarfs_sweep_strikes_its_target_and_the_hostiles_about_it_and_ends_at_the_next_tick() {
    // docs/re/arts.md, "The Dwarf's", 1084: at its clip's hit point its target takes the strike
    // of its factor and each hostile creature within the sweep's reach of the target's place
    // the strike of the sweep's factor; its regeneration starts and it ends at the next tick
    // ("Which arts end at their act").
    let record = weapon_art(
        arts::SWEEP,
        [1.35, 0.15],
        [26_000.0, 0.6],
        ([100, 10], [0; 2]),
    );
    let level = 2;
    let mut stage = Stage::new(8, record.clone());
    let at = Vec3::X * 60.0;
    let target = stage.creature(at, true, 40);
    let about = stage.creature(at + Vec3::Z * 150.0, true, 40);
    // Beyond its sweep, peaceful, dead, or on another layer: none is struck (#5382).
    stage.creature(at + Vec3::Z * 170.0, true, 40);
    stage.creature(at + Vec3::X * 20.0, false, 40);
    stage.creature(at - Vec3::Z * 20.0, true, 0);
    let other_layer = stage.creature(at + Vec3::Z * 50.0, true, 40);
    stage
        .app
        .world_mut()
        .entity_mut(other_layer)
        .insert(crate::crowd::InTheWay::of(0, 0, Some((0, 0, 1))));
    assert!(arts::sweep_reaches(&record, [0.0, 150.0]));
    assert!(!arts::sweep_reaches(&record, [0.0, 170.0]));
    stage.play(Playing {
        style: Style::Sweep,
        points: vec![0.3],
        level,
        ..Playing::stand_in(target)
    });
    stage.run(0.25, true);
    assert!(stage.struck().is_empty());
    stage.run(0.35, true);
    let hits: Vec<(Entity, f32)> = stage
        .drain::<fight::Hit>()
        .iter()
        .map(|hit| (hit.target, hit.share))
        .collect();
    let part = arts::sweep_factor(&record, level);
    assert_eq!(hits, [(target, 1.0), (about, part)]);
    assert!(stage.regenerating());
    assert!(stage.playing().is_some());
    stage.run(0.4, true);
    assert!(stage.playing().is_none());

    // On a dead target on floor 1 (`Dies` + `Stashed`): strikes the corpse and hostiles about it
    // on floor 1 alone, skipping those on the ground (#5382).
    let mut stage = Stage::new(8, record.clone());
    let floor = Some((0, 0, 1));
    let corpse = stage.creature(at, true, 0);
    let world = stage.app.world_mut();
    let mind = world.entity_mut(corpse).take::<Mind>().unwrap();
    world.entity_mut(corpse).insert((
        Dies::default(),
        crate::npcs::Stashed {
            mind,
            way: crate::crowd::InTheWay::of(0, 0, floor),
            lain: 0.0,
        },
    ));
    let same_floor = stage.creature(at + Vec3::Z * 50.0, true, 40);
    stage
        .app
        .world_mut()
        .entity_mut(same_floor)
        .insert(crate::crowd::InTheWay::of(0, 0, floor));
    let ground_foe = stage.creature(at - Vec3::Z * 50.0, true, 40);
    stage
        .app
        .world_mut()
        .entity_mut(ground_foe)
        .insert(crate::crowd::InTheWay::of(0, 0, None));
    stage.play(Playing {
        style: Style::Sweep,
        points: vec![0.3],
        level,
        ..Playing::stand_in(corpse)
    });
    stage.run(0.35, true);
    let hits: Vec<(Entity, f32)> = stage
        .drain::<fight::Hit>()
        .iter()
        .map(|hit| (hit.target, hit.share))
        .collect();
    assert_eq!(hits, [(corpse, 1.0), (same_floor, part)]);
}

#[test]
fn the_dwarfs_hurl_throws_its_living_target_holds_and_strikes_it_and_ends_at_the_next_tick() {
    // docs/re/arts.md, "The Dwarf's", 1083: at its clip's hit point its target is thrown through
    // the air along the line from him, held for the hurl's seconds and struck with the hurl's
    // factor; its regeneration starts and it ends at the next tick ("Which arts end at their
    // act").
    let record = weapon_art(arts::HURL, [400.0, 0.3], [0.9, 0.1], ([0; 2], [0; 2]));
    let level = 3;
    let mut stage = Stage::new(8, record.clone());
    let at = Vec3::new(60.0, 0.0, 80.0);
    let goblin = stage.creature(at, true, 40);
    stage.play(Playing {
        style: Style::Hurl,
        points: vec![0.3],
        level,
        ..Playing::stand_in(goblin)
    });
    stage.run(0.25, true);
    assert!(stage.struck().is_empty());
    stage.run(0.35, true);
    let hits: Vec<(Entity, f32)> = stage
        .drain::<fight::Hit>()
        .iter()
        .map(|hit| (hit.target, hit.share))
        .collect();
    assert_eq!(hits, [(goblin, arts::hurl_factor(&record, level))]);
    let world = stage.app.world();
    let mind = world.get::<Mind>(goblin).unwrap();
    let speed = arts::hurl_speed(&record, level, (mind.creature, mind.level), mind.big);
    let along = at.xz().normalize() * speed;
    assert_eq!(
        world.get::<Knocked>(goblin),
        Some(&Knocked {
            by: stage.hero,
            left: 0.0,
            held: arts::hurl_hold(level, mind.level),
            throw: Some(arts::Flight::new(along.into(), arts::THROW_RISE)),
            unheld: false,
        })
    );
    assert!(stage.regenerating());
    stage.run(0.4, true);
    assert!(stage.playing().is_none());

    // On a dead target (`Dies` + `Stashed`): still throws, plays clip 175, and strikes, with no
    // hold time (`0x517EE2`, #5382).
    let mut stage = Stage::new(8, record.clone());
    let corpse = stage.creature(at, true, 0);
    let world = stage.app.world_mut();
    let mind = world.entity_mut(corpse).take::<Mind>().unwrap();
    let speed = arts::hurl_speed(&record, level, (mind.creature, mind.level), mind.big);
    let along = at.xz().normalize() * speed;
    world.entity_mut(corpse).insert((
        Dies::default(),
        crate::npcs::Stashed {
            mind,
            way: crate::crowd::InTheWay::of(0, 0, None),
            lain: 0.0,
        },
    ));
    stage.play(Playing {
        style: Style::Hurl,
        points: vec![0.3],
        level,
        ..Playing::stand_in(corpse)
    });
    stage.run(0.35, true);
    let hits: Vec<(Entity, f32)> = stage
        .drain::<fight::Hit>()
        .iter()
        .map(|hit| (hit.target, hit.share))
        .collect();
    assert_eq!(hits, [(corpse, arts::hurl_factor(&record, level))]);
    let world = stage.app.world();
    assert_eq!(
        world.get::<Knocked>(corpse),
        Some(&Knocked {
            by: stage.hero,
            left: 0.0,
            held: 0.0,
            throw: Some(arts::Flight::new(along.into(), arts::THROW_RISE)),
            unheld: false,
        })
    );
    assert_eq!(
        world
            .get::<crate::npcs::ScriptClip>(corpse)
            .map(crate::npcs::ScriptClip::slot),
        Some(arts::HIT_CLIP)
    );
}

#[test]
fn the_dwarfs_cannon_strikes_each_hostile_near_its_line_and_knocks_it_back_unheld() {
    // docs/re/arts.md, "The Dwarf's", 1087: once `left` is below the cannon's part for the
    // target's distance the shot goes along the line to his target, every hostile creature
    // near it struck, his target with the whole damages and the others with their share, each
    // knocked back by the kicks' roll, its hold taken off at once; its regeneration starts.
    let record = weapon_art(1087, [9.0, 13.5], [9.0, 13.5], ([0; 2], [0; 2]));
    let level = 5;
    let mut stage = Stage::new(8, record.clone());
    stage.app.insert_resource(crate::terrain::Heights::row(&[]));
    let target = stage.creature(Vec3::X * 300.0, true, 40);
    let beyond = stage.creature(Vec3::X * 500.0, true, 40);
    let corpse = stage.creature(Vec3::X * 350.0, true, 0);
    let world = stage.app.world_mut();
    let mind = world.entity_mut(corpse).take::<Mind>().unwrap();
    world.entity_mut(corpse).insert((
        Dies::default(),
        crate::npcs::Stashed {
            mind,
            way: crate::crowd::InTheWay::of(0, 0, None),
            lain: 0.0,
        },
    ));
    let beside = stage.creature(Vec3::new(300.0, 0.0, 300.0), true, 40);
    let peaceful = stage.creature(Vec3::X * 400.0, false, 40);
    stage.play(Playing {
        style: Style::Cannon,
        points: vec![0.43],
        level,
        ..Playing::stand_in(target)
    });
    let shot = 1.0 - arts::cannon_left(300.0);
    stage.run(shot - 0.05, true);
    assert!(stage.struck().is_empty());
    stage.run(shot + 0.05, true);
    let hits = stage.drain::<fight::Hit>();
    let gun = stage
        .app
        .world()
        .resource::<fight::Rules>()
        .glance_factor(&[], 0.0);
    let damages = |on_target| arts::cannon_damages(&record, level, [1.0; 4], gun, on_target);
    let struck: Vec<(Entity, Option<[f32; 4]>)> =
        hits.iter().map(|hit| (hit.target, hit.fixed)).collect();
    assert_eq!(
        struck,
        [
            (target, Some(damages(true))),
            (beyond, Some(damages(false))),
            (corpse, Some(damages(false))),
        ]
    );
    assert_eq!(stage.drain::<crate::gun_fires::Impact>().len(), 3);
    let world = stage.app.world();
    for knocked in [target, beyond] {
        assert_eq!(
            world.get::<Knocked>(knocked),
            Some(&Knocked {
                by: stage.hero,
                left: arts::CANNON_KNOCK,
                held: 0.0,
                throw: None,
                unheld: true,
            })
        );
    }
    for other in [beside, peaceful, corpse] {
        assert!(world.get::<Knocked>(other).is_none());
    }
    assert!(stage.regenerating());
    // Once.
    stage.run(shot + 0.1, true);
    assert!(stage.struck().is_empty());
}

#[test]
fn the_dwarfs_cannon_turns_and_shoots_only_after_its_flash() {
    // docs/re/arts.md, "The Dwarf's", 1087 (`0x518E44`, `0x5173AA`, `0x517B64`, `0x5174E7`):
    // before the flash he does not turn to his target; the flash's run never shoots even past the
    // shot's point; only from the next run does he turn and then shoot.
    let record = weapon_art(1087, [9.0, 13.5], [9.0, 13.5], ([0; 2], [0; 2]));
    let mut stage = Stage::new(8, record);
    stage.app.insert_resource(crate::terrain::Heights::row(&[]));
    let target = stage.creature(Vec3::Z * 300.0, true, 40);
    stage.play(Playing {
        style: Style::Cannon,
        points: vec![0.43],
        level: 1,
        ..Playing::stand_in(target)
    });
    let start_rotation = stage
        .app
        .world()
        .get::<Transform>(stage.hero)
        .unwrap()
        .rotation;
    // Before the flash (left = 0.9): neither turns nor flashes.
    stage.run(0.1, true);
    assert_eq!(
        stage
            .app
            .world()
            .get::<Transform>(stage.hero)
            .unwrap()
            .rotation,
        start_rotation
    );
    assert_eq!(stage.playing().map(|p| p.struck), Some(0));
    // First run past the flash threshold (left = 0.55): flashes, does not turn or shoot.
    stage.run(0.45, true);
    assert_eq!(
        stage
            .app
            .world()
            .get::<Transform>(stage.hero)
            .unwrap()
            .rotation,
        start_rotation
    );
    assert_eq!(stage.playing().map(|p| p.struck), Some(1));
    assert!(stage.struck().is_empty());
    // Next run after the flash while left >= cannon_left(300) (= 0.44): turns to the target.
    stage.run(0.5, true);
    assert_ne!(
        stage
            .app
            .world()
            .get::<Transform>(stage.hero)
            .unwrap()
            .rotation,
        start_rotation
    );
    assert!(stage.struck().is_empty());
    // Below cannon_left(300): shoots.
    stage.run(0.6, true);
    assert_eq!(stage.struck(), [target]);
    // Unflashed even past the shot's point: flashes first and never shoots in the same tick.
    let record = weapon_art(1087, [9.0, 13.5], [9.0, 13.5], ([0; 2], [0; 2]));
    let mut stage = Stage::new(8, record);
    stage.app.insert_resource(crate::terrain::Heights::row(&[]));
    let target = stage.creature(Vec3::X * 100.0, true, 40);
    stage.play(Playing {
        style: Style::Cannon,
        points: vec![0.43],
        level: 1,
        ..Playing::stand_in(target)
    });
    stage.run(0.8, true);
    assert_eq!(stage.playing().map(|p| p.struck), Some(1));
    assert!(stage.struck().is_empty());
    stage.run(0.85, true);
    assert_eq!(stage.struck(), [target]);
}

#[test]
fn the_flamers_flames_burn_the_hostiles_before_him_on_his_layer_at_its_runs_in_its_window() {
    // docs/re/arts.md, "The Dwarf's", 1085: from its clip's first hit point, at every run while
    // `left` lies within its flames' part ([`arts::FLAMES`]), each creature near the flames'
    // line on his layer, alive, hostile and reached by a straight way burns, once a burn, with
    // the flames' fire for their seconds; below the part's end it marks its act. The creatures
    // here stand within the line's reach whichever way it runs, or beyond it in every way.
    let record = weapon_art(1085, [0.0; 2], [9.0, 13.5], ([3, 0], [1, 0]));
    let level = 2;
    let mut stage = Stage::new(8, record.clone());
    stage.app.insert_resource(crate::terrain::Heights::row(&[]));
    let way = |stage: &mut Stage, creature: Entity, level: crate::terrain::Level| {
        stage
            .app
            .world_mut()
            .entity_mut(creature)
            .insert(crate::crowd::InTheWay::of(0, 0, level));
    };
    let near = stage.creature(Vec3::new(20.0, 0.0, 20.0), true, 40);
    way(&mut stage, near, None);
    // Beyond the line's reach, peaceful, on a floor above him: none burns.
    for (at, hostile, level) in [
        (Vec3::new(20.0, 0.0, 500.0), true, None),
        (Vec3::new(30.0, 0.0, 20.0), false, None),
        (Vec3::new(20.0, 0.0, 30.0), true, Some((1, 2, 0))),
    ] {
        let creature = stage.creature(at, hostile, 40);
        way(&mut stage, creature, level);
    }
    let hero = stage.hero;
    stage.play(Playing {
        style: Style::Flamer,
        points: vec![0.1],
        level,
        ..Playing::stand_in(hero)
    });
    let burned = |stage: &Stage| {
        stage
            .app
            .world()
            .get::<crate::burns::Burns>(stage.hero)
            .map(|burns| {
                burns
                    .burning()
                    .iter()
                    .map(|(on, burn)| (*on, burn.damage, burn.kind, burn.left))
                    .collect::<Vec<_>>()
            })
    };
    // Its hit point passed, its regeneration started, but before the flames' part: no burn.
    stage.run(1.0 - arts::FLAMES[0] - 0.05, true);
    assert!(stage.regenerating());
    assert_eq!(burned(&stage), None);
    // Within its part, between the ticks: none.
    stage.run(0.5, false);
    assert_eq!(burned(&stage), None);
    stage.run(0.5, true);
    let gun = stage
        .app
        .world()
        .resource::<fight::Rules>()
        .glance_factor(&[], 0.0);
    let fire = arts::gun_damage(record.value_58, level, 1.0, gun);
    let seconds = to_f32(arts::flame_seconds(&record, level));
    assert_eq!(burned(&stage), Some(vec![(near, fire, 1, seconds)]));
    // Past the flames' part, its act.
    stage.run(1.0 - arts::FLAMES[1] + 0.05, true);
    assert_eq!(
        stage.playing().map(|p| (p.struck, p.acted)),
        Some((2, Some(0)))
    );
}

#[test]
fn the_dwarfs_hardhit_plays_its_clip_on_at_its_strike_and_ends_at_the_next_tick() {
    // docs/re/arts.md, "Which arts end at their act" (`0x515500`, `0x515507`): 1079 strikes at its
    // hit point without replacing its clip with the standing clip, then ends at the next tick.
    let record = weapon_art(arts::DWARF_HARDHIT, [1.5, 0.1], [0.0; 2], ([0; 2], [0; 2]));
    let mut stage = Stage::new(8, record);
    let target = stage.creature(Vec3::X * 40.0, true, 40);
    stage.play(Playing {
        style: Style::Hardhit,
        points: vec![0.4],
        level: 1,
        ..Playing::stand_in(target)
    });
    // At the strike: hits the target, keeps its own clip playing (not cut to standing), sets
    // stance count to end at the next tick.
    stage.run(0.5, true);
    assert_eq!(stage.struck().len(), 1);
    assert_eq!(
        stage
            .app
            .world()
            .get::<AnimationTransitions>(stage.player)
            .and_then(AnimationTransitions::get_main_animation),
        Some(AnimationNodeIndex::new(STAGE_NODE))
    );
    assert_eq!(stage.playing().and_then(|p| p.stance), Some(1));
    // At the next tick: the art ends.
    stage.run(0.6, true);
    assert!(stage.playing().is_none());
}

#[test]
fn the_flamers_flames_run_along_the_cannons_bone() {
    // docs/re/arts.md, "The Dwarf's", 1085 (`0x44CDF0`): the flames run 300 along the x axis of
    // `canon_fx01` on the ground, not his facing.
    let record = weapon_art(1085, [0.0; 2], [9.0, 13.5], ([3, 0], [1, 0]));
    let mut stage = Stage::new(8, record);
    stage.app.insert_resource(crate::terrain::Heights::row(&[]));
    let hero = stage.hero;
    let angle = 20.0_f32.to_radians();
    let bone_gt = GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_y(-angle)));
    stage
        .app
        .world_mut()
        .spawn((Name::new("canon_fx01"), bone_gt, ChildOf(hero)));
    let bone_dir = bone_gt.affine().transform_vector3(Vec3::X).xz().normalize();
    let along_bone = stage.creature(
        Vec3::new(bone_dir.x * 280.0, 0.0, bone_dir.y * 280.0),
        true,
        40,
    );
    let along_facing = stage.creature(Vec3::new(280.0, 0.0, 0.0), true, 40);
    for creature in [along_bone, along_facing] {
        stage.app.world_mut().entity_mut(creature).insert((
            crate::crowd::InTheWay::of(0, 0, None),
            crate::arrows::Size(20.0),
        ));
    }
    stage.play(Playing {
        style: Style::Flamer,
        points: vec![0.1],
        level: 1,
        ..Playing::stand_in(hero)
    });
    stage.run(0.5, true);
    let burned: Vec<Entity> = stage
        .app
        .world()
        .get::<crate::burns::Burns>(hero)
        .map(|burns| burns.burning().iter().map(|(on, _)| *on).collect())
        .unwrap_or_default();
    assert_eq!(burned, [along_bone]);
}

#[test]
fn the_dwarfs_gun_rundum_shoots_its_target_then_those_gathered_at_its_hit_points_at_the_ticks() {
    // docs/re/arts.md, "The Dwarf's", 1078 with a gun: at each hit point of its clip, at the
    // world's first tick past it, the shot 0 takes the order's target, the shots 1 to 3 the
    // gathered three in turn and the shot 4 no one, toward the order's point, turning him to each;
    // the first starts its regeneration.
    let mut stage = Stage::new(
        8,
        weapon_art(arts::DWARF_RUNDUM, [1.0, 0.0], [0.0; 2], ([0; 2], [0; 2])),
    );
    let target = stage.creature(Vec3::X * 300.0, true, 40);
    let gathered: Vec<Entity> = [100.0, 200.0, 300.0]
        .map(|z| stage.creature(Vec3::new(50.0, 0.0, z), true, 40))
        .to_vec();
    stage
        .app
        .world_mut()
        .entity_mut(stage.hero)
        .insert(crate::fight::Holding(opensacred_rules::fight::Holds {
            gun: true,
            ..default()
        }));
    let point = Vec3::new(0.0, 0.0, 500.0);
    stage.play(Playing {
        style: Style::Rundum,
        points: vec![0.2, 0.35, 0.5, 0.6, 0.65],
        gathered: gathered.clone(),
        point,
        ..Playing::stand_in(target)
    });
    stage.run(0.1, true);
    assert!(stage.drain::<crate::sfx::Gunfire>().is_empty());
    // Its first two points passed at one tick: two shots.
    stage.run(0.4, true);
    assert_eq!(stage.struck(), [target, gathered[0]]);
    assert_eq!(stage.drain::<crate::sfx::Gunfire>().len(), 2);
    assert!(stage.regenerating());
    // Between the ticks none.
    stage.run(0.62, false);
    assert!(stage.struck().is_empty());
    // The rest, the last at no one, toward the order's point.
    stage.run(0.7, true);
    assert_eq!(stage.struck(), gathered[1..]);
    assert_eq!(stage.drain::<crate::sfx::Gunfire>().len(), 3);
    let rotation = stage
        .app
        .world()
        .get::<Transform>(stage.hero)
        .unwrap()
        .rotation;
    assert!((rotation * Vec3::X).distance(Vec3::Z) < 1e-4, "{rotation}");
    assert_eq!(
        stage.playing().map(|p| (p.fired, p.acted)),
        Some((5, Some(0)))
    );
}

#[test]
fn a_ready_art_on_the_hostile_under_the_cursor_is_made_on_it_at_the_grounds_point() {
    // docs/re/arts.md, "The right button": the order carries the creature under the cursor and
    // the point under the cursor, not the creature's place; with the art ready the hero takes it
    // as his weapon art's order, his attack ending.
    let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);
    let (here, there, over) = (at(5.0, 5.0), at(8.0, 5.0), at(8.0, 7.0));
    let (mut app, hero) = right_button(here, over, crate::terrain::Heights::row(&[]));
    let goblin = goblin_under_cursor(&mut app, there, None);
    let (making, attacks, _) = press_right(&mut app, hero, (true, false), Some((goblin, there)));
    let making = making.expect("the art is made");
    assert_eq!(
        (making.art, making.target, making.level),
        (1059, goblin, None)
    );
    assert!(making.point.is_some_and(|point| point.distance(over) < 1.0));
    assert!(!attacks);
}

#[test]
fn a_launch_type_3_art_keeps_the_creature_under_the_cursor_and_does_not_refuse_a_peaceful_one() {
    // docs/re/arts.md, "The special weapon arts" (#5366): launch type 3 preserves the creature
    // under the cursor in `Making.target` alongside the cursor cell's point, without routing it
    // through `order`'s hostile/friend creature arm.
    let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);
    let (here, there, over) = (at(5.0, 5.0), at(8.0, 5.0), at(8.0, 7.0));
    let (mut app, hero) = right_button(here, over, crate::terrain::Heights::row(&[]));
    let mut panther = weapon_art(1043, [1.0, 0.0], [0.0; 2], ([200, 0], [0; 2]));
    panther.launch = 3;
    let thorns = opensacred_data::tables::Spell {
        id: 39,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 3,
        regeneration: [0; 2],
        effects: [[0; 2]; 13],
        values: [[0; 2]; 3],
        caps: [0; 3],
        element: 0,
        classes: 0,
        flags: 0,
    };
    let entry = |table: u32, id: u16| opensacred_data::heroes::HeroArt {
        table,
        id,
        level: 1,
        bonus: 0,
        flags: 0,
        time: 10.0,
        factor: 1.0,
        remaining: 0.0,
    };
    let mut arts = HeroArts::new_game(
        &crate::tables::Tables::new(std::path::Path::new("no assets")),
        4,
        &[entry(2, 1043), entry(1, 39)],
        Vec::new(),
        None,
    );
    arts.tables = std::sync::Arc::new(opensacred_data::tables::Arts {
        spells: vec![thorns],
        weapon_arts: vec![panther],
    });
    app.insert_resource(arts);
    app.insert_resource(Selected(Some(1043)));
    let goblin = goblin_under_cursor(&mut app, there, None);
    let (making, ..) = press_right(&mut app, hero, (true, false), None);
    let making = making.expect("1043 is made on the goblin");
    assert_eq!((making.art, making.target), (1043, goblin));
    assert!(making.point.is_some_and(|point| point.distance(over) < 1.0));

    // Spell 39 (launch type 3) on the goblin keeps the goblin as its target for thorns to centre
    // on its place rather than `over`.
    app.insert_resource(Selected(Some(39)));
    let (making, ..) = press_right(&mut app, hero, (true, false), None);
    let making = making.expect("39 is made on the goblin");
    assert_eq!((making.art, making.target), (39, goblin));
    assert!(making.point.is_some_and(|point| point.distance(over) < 1.0));

    // 1043 aimed at a peaceful creature keeps it as `Making.target`, does not refuse it as a
    // non-hostile creature (no `Cut`), and turns the Dark Elf toward the creature rather than
    // the cursor cell's point.
    let mut stage = Stage::new(4, {
        let mut r = weapon_art(1043, [1.0, 0.0], [0.0; 2], ([200, 0], [0; 2]));
        r.launch = 3;
        r
    });
    let start = at(0.0, 0.0);
    let villager_at = at(0.0, 2.0);
    let point = at(2.0, 0.0);
    let villager = stage.creature(villager_at, false, 40);
    let world = stage.app.world_mut();
    world.insert_resource(crate::terrain::Heights::row(&[0x40, 0x40, 0x40]));
    world.entity_mut(stage.hero).insert((
        Transform::from_translation(start),
        Making {
            art: 1043,
            target: villager,
            point: Some(point),
            level: None,
        },
    ));
    stage.run(0.0, true);
    let world = stage.app.world();
    assert!(world.get::<Cut>(stage.hero).is_none());
    assert!(world.get::<Refused>(stage.hero).is_none());
    let facing = world.get::<Transform>(stage.hero).unwrap().rotation;
    assert!(
        (facing * Vec3::X - hero::facing(villager_at - start) * Vec3::X).length() < 1e-4,
        "{facing:?} vs {:?}",
        hero::facing(villager_at - start)
    );
}

#[test]
fn a_launch_type_5_art_over_a_peaceful_creature_targets_the_hero_with_no_turn_and_type_0_keeps_a_follower()
 {
    // docs/re/arts.md, "The right button", "The special weapon arts" (#5367): launch type 5 over
    // any creature (such as a peaceful villager) targets the hero with no point so facing is kept,
    // and launch type 0 keeps a non-hostile follower as `Making.target` without `order` refusing
    // it.
    let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);
    let (here, there, over) = (at(5.0, 5.0), at(8.0, 5.0), at(8.0, 7.0));
    let (mut app, hero) = right_button(here, over, crate::terrain::Heights::row(&[]));
    let mut boon = weapon_art(1047, [1.0, 0.0], [0.0; 2], ([200, 0], [0; 2]));
    boon.launch = 5;
    let mut trap = weapon_art(1050, [1.0, 0.0], [0.0; 2], ([200, 0], [0; 2]));
    trap.launch = 0;
    let entry = |id: u16| opensacred_data::heroes::HeroArt {
        table: 2,
        id,
        level: 1,
        bonus: 0,
        flags: 0,
        time: 10.0,
        factor: 1.0,
        remaining: 0.0,
    };
    let mut arts = HeroArts::new_game(
        &crate::tables::Tables::new(std::path::Path::new("no assets")),
        4,
        &[entry(1047), entry(1050)],
        Vec::new(),
        None,
    );
    arts.tables = std::sync::Arc::new(opensacred_data::tables::Arts {
        spells: Vec::new(),
        weapon_arts: vec![boon, trap],
    });
    app.insert_resource(arts);
    let spawn_friendly = |app: &mut App, follows: bool| {
        let mut mind = Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 8));
        mind.thinks.level = 1;
        let health = Health {
            current: 40,
            most: 100,
            level: 1,
        };
        let world = app.world_mut();
        let entity = world
            .spawn((
                GlobalTransform::from_translation(there),
                mind,
                health,
                crate::crowd::InTheWay::of(0, 0, None),
            ))
            .id();
        if follows {
            world
                .entity_mut(entity)
                .insert(crate::followers::Follower::of(hero));
        }
        world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(entity);
        entity
    };
    let _villager = spawn_friendly(&mut app, false);
    app.insert_resource(Selected(Some(1047)));
    let (making, ..) = press_right(&mut app, hero, (true, false), None);
    let making = making.expect("1047 is made on the hero");
    assert_eq!(
        (making.art, making.target, making.point),
        (1047, hero, None)
    );

    let follower = spawn_friendly(&mut app, true);
    app.insert_resource(Selected(Some(1050)));
    let (making, ..) = press_right(&mut app, hero, (true, false), None);
    let making = making.expect("1050 is made on the follower");
    assert_eq!((making.art, making.target), (1050, follower));
    assert!(making.point.is_some_and(|point| point.distance(over) < 1.0));

    // In `order`, launch type 5 with `point: None` keeps the hero's facing, and launch type 0
    // targeting a follower is not refused by `order`'s hostile/friend arm and turns toward the
    // follower rather than the cursor cell's point.
    let start = at(0.0, 0.0);
    let follower_at = at(0.0, 2.0);
    let point = at(2.0, 0.0);
    let kept = hero::facing(Vec3::NEG_Z);
    let mut stage = Stage::new(4, {
        let mut r = weapon_art(1047, [1.0, 0.0], [0.0; 2], ([200, 0], [0; 2]));
        r.launch = 5;
        r
    });
    let world = stage.app.world_mut();
    world.entity_mut(stage.hero).insert((
        Transform::from_translation(start).with_rotation(kept),
        Making {
            art: 1047,
            target: stage.hero,
            point: None,
            level: None,
        },
    ));
    stage.run(0.0, true);
    let world = stage.app.world();
    assert!(world.get::<Cut>(stage.hero).is_none());
    assert!(world.get::<Refused>(stage.hero).is_none());
    let facing = world.get::<Transform>(stage.hero).unwrap().rotation;
    assert!(
        (facing * Vec3::X - kept * Vec3::X).length() < 1e-4,
        "{facing:?} vs {kept:?}"
    );

    let mut stage = Stage::new(4, {
        let mut r = weapon_art(1050, [1.0, 0.0], [0.0; 2], ([200, 0], [0; 2]));
        r.launch = 0;
        r
    });
    let follower = stage.creature(follower_at, false, 40);
    let world = stage.app.world_mut();
    world
        .entity_mut(follower)
        .insert(crate::followers::Follower::of(stage.hero));
    world.entity_mut(stage.hero).insert((
        Transform::from_translation(start),
        Making {
            art: 1050,
            target: follower,
            point: Some(point),
            level: None,
        },
    ));
    stage.run(0.0, true);
    let world = stage.app.world();
    assert!(world.get::<Cut>(stage.hero).is_none());
    assert!(world.get::<Refused>(stage.hero).is_none());
    let facing = world.get::<Transform>(stage.hero).unwrap().rotation;
    assert!(
        (facing * Vec3::X - hero::facing(follower_at - start) * Vec3::X).length() < 1e-4,
        "{facing:?} vs {:?}",
        hero::facing(follower_at - start)
    );
}

#[test]
fn an_art_not_ready_walks_the_hero_to_its_targets_place_and_under_ctrl_does_nothing() {
    // docs/re/arts.md, "The right button": the hero's handler takes an art not ready as an order
    // to walk to the target's place; with Ctrl held the hero neither moves, nor strikes, nor
    // plays a clip.
    let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);
    let (here, there, over) = (at(5.0, 5.0), at(8.0, 5.0), at(8.0, 7.0));
    let (mut app, hero) = right_button(here, over, crate::terrain::Heights::row(&[]));
    let goblin = goblin_under_cursor(&mut app, there, None);
    let away = at(2.0, 2.0);
    let (making, attacks, (order, halted)) =
        press_right(&mut app, hero, (false, false), Some((goblin, away)));
    assert_eq!(making, None);
    assert!(!attacks);
    assert_eq!((order, halted), (Some(there), false));
    // Under Ctrl, the hero standing: he stays as he stands.
    assert_eq!(
        press_right(&mut app, hero, (false, true), None),
        (None, false, (None, false))
    );
}

#[test]
fn a_ready_art_at_a_hostile_on_another_level_stops_the_hero_and_one_not_ready_walks_to_it() {
    // docs/re/arts.md, "The right button": the launch type 1 is refused at a target whose layer
    // is not the hero's, which stops him where he stands, nothing made and no regeneration
    // started; an art not ready is the walk to the target's place before the launch test is
    // asked.
    let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);
    let (here, there, over) = (at(5.0, 5.0), at(8.0, 5.0), at(8.0, 7.0));
    let (mut app, hero) = right_button(here, over, crate::terrain::Heights::row(&[]));
    let goblin = goblin_under_cursor(&mut app, there, Some((0, 0, 1)));
    let away = at(2.0, 2.0);
    let (making, attacks, (order, halted)) =
        press_right(&mut app, hero, (true, false), Some((goblin, away)));
    assert_eq!(making, None);
    assert!(!attacks);
    assert_eq!((order, halted), (None, true));
    assert!(attacke_ready(&app));
    let (making, _, (order, _)) = press_right(&mut app, hero, (false, false), Some((goblin, away)));
    assert_eq!((making, order), (None, Some(there)));
}

#[test]
fn a_ready_art_at_a_hostile_with_neither_a_line_nor_a_way_to_it_stops_the_hero() {
    // docs/re/arts.md, "The special weapon arts": an art of the launch type 1 wants a line of
    // sight to its enemy, else a way to its place; refused, the weapon art stops the hero
    // ("The right button").
    let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, y + 0.5);
    let (here, there, over) = (at(1.0, 5.0), at(6.0, 5.0), at(6.0, 7.0));
    let (mut app, hero) = right_button(here, over, column_walled(None));
    let goblin = goblin_under_cursor(&mut app, there, None);
    let away = at(1.0, 2.0);
    let (making, attacks, (order, halted)) =
        press_right(&mut app, hero, (true, false), Some((goblin, away)));
    assert_eq!(making, None);
    assert!(!attacks);
    assert_eq!((order, halted), (None, true));
    assert!(attacke_ready(&app));
    // A gap down the wall: a way round it, and the art is made.
    app.insert_resource(column_walled(Some(20)));
    let (making, ..) = press_right(&mut app, hero, (true, false), Some((goblin, away)));
    assert!(making.is_some_and(|making| making.target == goblin));
}

#[test]
fn the_whirling_blow_turns_its_maker_a_whole_turn_in_360_degrees_over_its_rate_and_no_other_art() {
    // docs/re/arts.md, "The Seraphim's", 1020: while it runs her heading turns by its rate of
    // degrees a second of the frame's time, a whole turn in a whole turn's degrees over that
    // rate; no other art sets the bit that turns her.
    let turn = 360.0 / WHIRL_SPIN;
    assert!(spun(WHIRLING_BLOW, turn / 2.0).distance(-Vec3::X) < 1e-3);
    assert!(spun(WHIRLING_BLOW, turn).distance(Vec3::X) < 1e-3);
    assert!(spun(WHIRLING_BLOW, turn / 8.0).distance(Vec3::X) > 0.1);
    assert!(spun(1069, turn / 2.0).distance(Vec3::X) < 1e-6);
}

#[test]
fn the_whirling_blow_turns_her_from_the_grids_x_toward_its_y() {
    // docs/re/arts.md, "The Seraphim's", 1020 (`0x594C8F`, `0x450650`, `0x44DDC0`):
    // adds 1,000·dt degrees to her screen heading (clockwise on screen, from the grid's x toward
    // its y).
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    world.init_resource::<Time>();
    let target = world.spawn_empty().id();
    let hero = world
        .spawn((
            Transform::IDENTITY,
            Making {
                art: WHIRLING_BLOW,
                target,
                point: None,
                level: None,
            },
            Playing::stand_in(target),
            Body::standing(),
        ))
        .id();
    let start_deg = crate::npcs::degrees(Vec3::X);
    let start_heading = crate::followers::heading(&Transform::IDENTITY);
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f32(0.01));
    world.run_system_once(spin).expect("spin runs");
    let transform = *world.get::<Transform>(hero).expect("the hero");
    let end_deg = crate::npcs::degrees(transform.rotation * Vec3::X);
    let end_heading = crate::followers::heading(&transform);
    assert!(
        ((end_deg - start_deg) - 10.0).abs() < 0.01,
        "{start_deg} -> {end_deg}"
    );
    assert!(
        end_heading > start_heading,
        "{start_heading} -> {end_heading}"
    );
}

#[test]
fn the_hurled_blades_strike_the_nearest_hostile_they_touch_at_the_ticks_each_until_another() {
    // docs/re/arts.md, "The Seraphim's", 1054: each run strikes, with the art's factor, the
    // creature that the point of her socket touches by the sum of its size and the item's,
    // unless it is the one struck last, and it becomes the last; the nearest creature touched
    // stands for the first that the original finds, and where that may not be struck nothing is
    // (docs/decisions/arts.md, "Hurled blade strikes the nearest creature it touches").
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<WorldTick>()
        .add_message::<fight::Hit>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<Spark>()
        .add_systems(Update, blades);
    let target = app.world_mut().spawn_empty().id();
    let blade = Blade {
        right: true,
        size: 50.0,
    };
    let hero = app
        .world_mut()
        .spawn((
            Playing {
                style: Style::Blades,
                level: 3,
                factor: 1.6,
                ..Playing::stand_in(target)
            },
            blade,
            Making {
                art: 1054,
                target,
                point: None,
                level: None,
            },
        ))
        .id();
    app.world_mut().spawn((
        Name::new(blade_bones(blade)[0]),
        GlobalTransform::IDENTITY,
        ChildOf(hero),
    ));
    let reach = opensacred_rules::arrows::SIZE + blade.size;
    let creature = |app: &mut App, at: f32, hostile: bool| {
        let mut mind = Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (76, 8));
        mind.turned = !hostile;
        let health = Health {
            current: 40,
            most: 100,
            level: 1,
        };
        app.world_mut()
            .spawn((
                GlobalTransform::from_translation(Vec3::X * at),
                mind,
                health,
            ))
            .id()
    };
    let near = creature(&mut app, reach * 0.25, true);
    let far = creature(&mut app, reach * 0.75, true);
    let run = |app: &mut App, ticked: bool| {
        app.world_mut().resource_mut::<WorldTick>().seconds = ticked.then_some(0.1);
        app.update();
        let world = app.world_mut();
        let sparks: Vec<(u16, Entity, Entity)> = world
            .resource_mut::<Messages<Spark>>()
            .drain()
            .map(|spark| (spark.art, spark.by, spark.on))
            .collect();
        let hits: Vec<(Entity, f32, Option<u32>)> = world
            .resource_mut::<Messages<fight::Hit>>()
            .drain()
            .map(|hit| (hit.target, hit.share, hit.art))
            .collect();
        let swings: Vec<crate::sfx::Blow> = world
            .resource_mut::<Messages<crate::sfx::Blow>>()
            .drain()
            .collect();
        assert_eq!(swings.len(), hits.len());
        assert!(swings.iter().all(|s| matches!(
            *s,
            crate::sfx::Blow::Swing { striker, air: None } if striker == hero
        )));
        assert_eq!(
            sparks,
            hits.iter()
                .map(|&(on, ..)| (1054, hero, on))
                .collect::<Vec<_>>()
        );
        hits
    };
    assert_eq!(run(&mut app, true), [(near, 1.6, Some(3))]);
    // Between the ticks, and at the next with the last struck nearest: nothing.
    assert!(run(&mut app, false).is_empty());
    assert!(run(&mut app, true).is_empty());
    // The nearest gone beyond the blade's reach: the other.
    let away = GlobalTransform::from_translation(Vec3::X * (reach + 10.0));
    app.world_mut().entity_mut(near).insert(away);
    assert_eq!(run(&mut app, true), [(far, 1.6, Some(3))]);
    // Back, it is struck again.
    let back = GlobalTransform::from_translation(Vec3::X * (reach * 0.25));
    app.world_mut().entity_mut(near).insert(back);
    assert_eq!(run(&mut app, true), [(near, 1.6, Some(3))]);
    // A peaceful creature nearer than both: nothing.
    creature(&mut app, reach * 0.1, false);
    app.world_mut().entity_mut(near).insert(away);
    assert!(run(&mut app, true).is_empty());
}

#[test]
fn her_arts_act_at_their_share_take_a_click_at_the_second_tick_after_and_end_at_the_second_after_the_stance()
 {
    // docs/re/arts.md, "Her arts' ends": each art of her executor runs at the world's ticks, acts
    // once at its share of the clip and plays its clip to its end; "The click after the act": a
    // click after her act is taken at the second tick after it; "The art's end and the stance
    // after it": the art ends at the second tick after its stance started.
    for (art, style, left) in [
        (1033, Style::Kiss, arts::KISSES),
        (1024, Style::Dominate, arts::DOMINATES),
        (1035, Style::Bats, arts::BATS),
        (1031, Style::MasterBite, arts::MASTER_BITES),
        (1034, Style::Raise, arts::RAISES),
        (1026, Style::Summon, arts::SUMMONS),
        (1030, Style::Bite, arts::BITES),
        (1028, Style::Dash, arts::DASHES),
        (1022, Style::Changeling, arts::CHANGES),
    ] {
        let kind = arts::VAMPIRESS_BY_DAY;
        let (mut app, hero, player) = art_in_play((art, style, kind), Vec::new(), |world| {
            goblin_at(world, HERE + Vec3::X * 60.0)
        });
        let playing = |app: &App| {
            let playing = app.world().get::<Playing>(hero)?;
            Some((
                playing.struck,
                playing.acted,
                playing.lets_go(),
                playing.stance,
            ))
        };
        let point = 1.0 - left;
        // Before its share at a tick, and past it between the ticks: no act.
        played_at(&mut app, player, point - 0.05, true);
        played_at(&mut app, player, point + 0.02, false);
        assert_eq!(playing(&app), Some((0, None, false, None)), "{art}");
        // Past it at a tick: its act; a click taken at the second tick after it.
        played_at(&mut app, player, point + 0.02, true);
        assert_eq!(playing(&app), Some((1, Some(0), false, None)), "{art}");
        played_at(&mut app, player, point + 0.03, true);
        assert_eq!(playing(&app), Some((1, Some(1), false, None)), "{art}");
        played_at(&mut app, player, point + 0.04, true);
        assert_eq!(playing(&app), Some((1, Some(2), true, None)), "{art}");
        // Its stance as the clip's last blend is left, between the ticks; at its first tick the
        // art plays on, at its second it ends.
        played_at(&mut app, player, 0.95, false);
        assert_eq!(playing(&app), Some((1, Some(2), true, Some(0))), "{art}");
        played_at(&mut app, player, 0.96, true);
        assert_eq!(playing(&app).and_then(|(.., stance)| stance), Some(1));
        assert!(app.world().get::<Making>(hero).is_some(), "{art}");
        played_at(&mut app, player, 0.97, true);
        assert_eq!(playing(&app), None, "{art}");
        assert!(app.world().get::<Making>(hero).is_none(), "{art}");
    }
}

#[test]
fn her_bite_holds_and_heals_before_the_strike_even_when_the_strike_is_dropped() {
    // docs/re/arts.md, "The Vampiress's", 1030: below `arts::BITES` left of its clip its target
    // is held with the effect 15 keyed by 1030 for `arts::BITE_HOLD` and she takes her drain as
    // health, at most her most, before the strike, which is dropped for a dead or non-hostile
    // target.
    use opensacred_rules::fight::TIME;
    let record = plain_weapon_art(1030);
    let drain = arts::bite_drain(&record, 1);
    let bite = |side: u8, dead: bool, health: u32| {
        let records = vec![record.clone()];
        let (mut app, hero, player) = art_in_play(
            (1030, Style::Bite, arts::VAMPIRESS_BY_DAY),
            records,
            |world| {
                let goblin = goblin_at(world, HERE + Vec3::X * 60.0);
                world.get_mut::<Mind>(goblin).unwrap().side = side;
                if dead {
                    world.get_mut::<Health>(goblin).unwrap().current = 0;
                    world.entity_mut(goblin).insert(Dies::default());
                }
                goblin
            },
        );
        app.world_mut().get_mut::<Health>(hero).unwrap().current = health;
        played_at(&mut app, player, 1.0 - arts::BITES + 0.02, true);
        let target = app.world().get::<Playing>(hero).unwrap().target();
        let hits: Vec<fight::Hit> = app
            .world_mut()
            .resource_mut::<Messages<fight::Hit>>()
            .drain()
            .collect();
        let struck: Vec<_> = hits
            .iter()
            .map(|hit| (hit.target, hit.fixed, hit.kind))
            .collect();
        let held = timed_on(&app, target);
        let health = app.world().get::<Health>(hero).unwrap().current;
        (target, struck, held, health)
    };
    let (target, struck, held, health) = bite(2, false, 100);
    let fixed = Some([f32::from(u16::try_from(drain).unwrap()), 0.0, 0.0, 0.0]);
    assert_eq!(struck, [(target, fixed, fight::Kind::Plain)]);
    assert_eq!(held, [(TIME, 0, 1030, arts::BITE_HOLD)]);
    assert_eq!(health, 100 + drain);
    assert_eq!(bite(2, false, 190).3, 200);
    // A peaceful or dead creature in reach still heals her and takes the effect 15, with no strike.
    for (side, dead) in [(3, false), (2, true)] {
        let (_, struck, held, health) = bite(side, dead, 100);
        assert!(struck.is_empty());
        assert_eq!(held, [(TIME, 0, 1030, arts::BITE_HOLD)]);
        assert_eq!(health, 100 + drain);
    }
}

#[test]
fn her_domination_holds_a_living_foe_but_a_boss_under_the_effect_13_of_her_level_for_its_seconds() {
    // docs/re/arts.md, "The Vampiress's", 1024: below `arts::DOMINATES` left of its clip its
    // target, no boss nor champion, is stopped and takes the effect 13 of the whole value her
    // level for its seconds; docs/decisions/arts.md, "Domination and bite of a living foe
    // alone".
    let record = plain_weapon_art(1024);
    let dominate = |side: u8, rank: Option<fight::Rank>| {
        let records = vec![record.clone()];
        let (mut app, hero, player) = art_in_play(
            (1024, Style::Dominate, arts::VAMPIRESS_BY_DAY),
            records,
            |world| {
                let goblin = goblin_at(world, HERE + Vec3::X * 60.0);
                world.get_mut::<Mind>(goblin).unwrap().side = side;
                if let Some(rank) = rank {
                    world.entity_mut(goblin).insert(fight::Ranked(rank));
                }
                goblin
            },
        );
        played_at(&mut app, player, 1.0 - arts::DOMINATES + 0.02, true);
        let target = app.world().get::<Playing>(hero).unwrap().target();
        timed_on(&app, target)
    };
    let seconds = arts::domination_seconds(&record, 1, 1);
    assert_eq!(dominate(2, None), [(arts::DOMINATED, 10, 0, seconds)]);
    for rank in [fight::Rank::Boss, fight::Rank::Champion] {
        assert!(dominate(2, Some(rank)).is_empty(), "{rank:?}");
    }
    assert!(dominate(3, None).is_empty());
}

#[test]
fn her_master_bite_turns_a_foe_below_her_bound_over_and_waits_for_one_of_no_big_type() {
    // docs/re/arts.md, "The Vampiress's", 1031: below `arts::MASTER_BITES` left of its clip its
    // target, of no big type and of a level below `0.4·l + 5·L`, takes the effect 14 of the whole
    // value 1 keyed by 1031 for its seconds; without a target of no big type it waits.
    let record = plain_weapon_art(1031);
    let bite = |level: u32, big: bool| {
        let records = vec![record.clone()];
        let (mut app, hero, player) = art_in_play(
            (1031, Style::MasterBite, arts::VAMPIRESS_BY_DAY),
            records,
            |world| {
                let goblin = goblin_at(world, HERE + Vec3::X * 60.0);
                let mut mind = world.get_mut::<Mind>(goblin).unwrap();
                mind.big = big;
                world.get_mut::<Health>(goblin).unwrap().level = level;
                goblin
            },
        );
        played_at(&mut app, player, 1.0 - arts::MASTER_BITES + 0.02, true);
        let playing = app.world().get::<Playing>(hero).unwrap();
        let (struck, target) = (playing.struck, playing.target());
        (struck, timed_on(&app, target))
    };
    let seconds = arts::master_bite_seconds(&record, 1);
    let converted = opensacred_rules::spells::CONVERTED;
    assert_eq!(bite(1, false), (1, vec![(converted, 1, 1031, seconds)]));
    // Of the level of her bound: it acts, but takes none.
    assert_eq!(bite(9, false), (1, Vec::new()));
    // Of a big type: it waits.
    assert_eq!(bite(1, true), (0, Vec::new()));
}

#[test]
fn her_call_of_the_wolf_summons_her_kinds_wolf_of_her_level_and_the_calls_about_its_point() {
    // docs/re/arts.md, "The Vampiress's", 1026: below `arts::SUMMONS` left of its clip a
    // summoning at the first point about the call's that a straight way from her reaches makes a
    // wolf of her level and the call's by day for her follower.
    let kind = arts::VAMPIRESS_BY_DAY;
    let (mut app, hero, player) = art_in_play((1026, Style::Summon, kind), Vec::new(), |world| {
        world.spawn_empty().id()
    });
    played_at(&mut app, player, 1.0 - arts::SUMMONS + 0.02, true);
    let summonings: Vec<_> = app
        .world_mut()
        .query::<(&crate::followers::Summoning, &Transform)>()
        .iter(app.world())
        .map(|(summoning, at)| (summoning.makes(), at.translation))
        .collect();
    let wolf = opensacred_rules::casts::summoned(kind, 0);
    let level = arts::wolf_level(10, 1, false);
    assert_eq!(summonings.len(), 1);
    assert_eq!(summonings[0].0, (hero, wolf, level));
    // The first radius's point, within 10 of the call's along each axis.
    let off = summonings[0].1 - (HERE + Vec3::X * 100.0);
    assert!(off.x.abs() <= 10.0 && off.z.abs() <= 10.0, "{off}");
}

#[test]
fn her_awakening_stands_its_dead_up_as_her_follower_for_twice_its_factor_in_seconds() {
    // docs/re/arts.md, "The Vampiress's", 1034: below `arts::RAISES` left of its clip its dead
    // creature rises as her follower for twice its factor in seconds (the effect 29).
    let record = plain_weapon_art(1034);
    let (mut app, hero, player) = art_in_play(
        (1034, Style::Raise, arts::VAMPIRESS_BY_DAY),
        vec![record.clone()],
        |world| {
            let at = HERE + Vec3::X * 60.0;
            let mind = Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
            world
                .spawn((
                    Transform::from_translation(at),
                    GlobalTransform::from_translation(at),
                    crate::npcs::Corpse {
                        creature: 76,
                        class: 2,
                        dialogue: false,
                        level: None,
                        hostile: true,
                        flags: 0,
                        spell: 0,
                    },
                    crate::npcs::Stashed {
                        mind,
                        way: crate::crowd::InTheWay::of(0, 0, None),
                        lain: 3.0,
                    },
                    Dies::default(),
                ))
                .id()
        },
    );
    app.insert_resource(crate::npcs::Npcs::bare(&[]));
    played_at(&mut app, player, 1.0 - arts::RAISES + 0.02, true);
    let dead = app.world().get::<Playing>(hero).unwrap().target();
    let world = app.world();
    assert!(world.get::<Dies>(dead).is_none());
    assert!(world.get::<crate::npcs::Corpse>(dead).is_none());
    let master = world
        .get::<crate::followers::Follower>(dead)
        .map(|f| f.master);
    assert_eq!(master, Some(hero));
    let flags = world.get::<Mind>(dead).unwrap().flags;
    assert_ne!(flags & crate::followers::RAISED, 0);
    let seconds = arts::raised_seconds(&record, 1);
    assert_eq!(
        timed_on(&app, dead),
        [(crate::effects::LIFETIME, 0, 0, seconds)]
    );
}

#[test]
fn the_vipers_kick_stuns_its_target_and_the_heros_hostiles_within_its_radius_under_the_effect_35() {
    // docs/re/arts.md, "The Dark Elf's", 1042: once `left` is below `arts::VIPER_LEFT`, its
    // target and every other creature of the hero's list within `[+0x50] + [+0x54]·L` of it, each by a kick's
    // roll, stopped, held for `[+0x58] + [+0x5C]·L` seconds, the effect 35 for that time keyed
    // by 1042, and an object 864 at it; docs/decisions/arts.md, "Viper holds each by its own
    // period".
    use opensacred_rules::spells::BORNE;
    let record = plain_weapon_art(1042);
    let (radius, seconds) = arts::viper(&record, 1);
    let mut others = Vec::new();
    let (mut app, hero, player) =
        art_in_play((1042, Style::Viper, 0), vec![record.clone()], |world| {
            let target = goblin_at(world, HERE + Vec3::X * 60.0);
            let near = goblin_at(world, HERE + Vec3::X * (60.0 + radius - 10.0));
            let far = goblin_at(world, HERE + Vec3::X * (60.0 + radius + 10.0));
            others.extend([near, far]);
            target
        });
    let target = app.world().get::<Playing>(hero).unwrap().target();
    let [near, far] = [others[0], others[1]];
    app.world_mut()
        .resource_mut::<crate::crowd::Nearest>()
        .hostiles = vec![near, target, far];
    played_at(&mut app, player, 1.0 - arts::VIPER_LEFT - 0.05, true);
    assert!(timed_on(&app, target).is_empty());
    played_at(&mut app, player, 1.0 - arts::VIPER_LEFT + 0.02, true);
    for stung in [target, near] {
        assert_eq!(timed_on(&app, stung), [(BORNE, 0, 1042, seconds)]);
        assert!(app.world().get::<Mind>(stung).unwrap().held());
    }
    assert!(timed_on(&app, far).is_empty());
    assert!(!app.world().get::<Mind>(far).unwrap().held());
    let mut circles: Vec<Entity> = app
        .world_mut()
        .query::<&crate::dark_sights::Sight>()
        .iter(app.world())
        .filter(|sight| sight.kind == DarkSightKind::Circle)
        .map(|sight| sight.bearer)
        .collect();
    circles.sort_unstable();
    let mut stung = vec![target, near];
    stung.sort_unstable();
    assert_eq!(circles, stung);
    // It plays on to its end.
    assert!(app.world().get::<Making>(hero).is_some());
}

#[test]
fn a_spells_act_reads_the_heros_level_in_play_at_the_act() {
    // docs/re/arts.md, "The spells' cast" (#5396): `0x522480` reads the spell's level in play
    // (`0x580A10`, or a combo step's `0x56ABE0`) at the act rather than freezing it when the cast
    // clip began.
    let mut stage = Stage::new(3, weapon_art(15, [0.0; 2], [0.0; 2], ([0; 2], [0; 2])));
    stage
        .app
        .world_mut()
        .resource_mut::<HeroArts>()
        .arts
        .entries[0]
        .table = arts::Table::Spells;
    let goblin = stage.creature(Vec3::X * 200.0, true, 40);
    stage.play(Playing {
        style: Style::Cast(154),
        points: vec![0.4],
        level: 1,
        ..Playing::stand_in(goblin)
    });
    // Raise the hero's level in play for spell 15 between clip start and act.
    stage
        .app
        .world_mut()
        .resource_mut::<HeroArts>()
        .arts
        .entries[0]
        .level = 5;
    stage.run(0.45, true);
    let acts = stage.drain::<crate::spells::Acts>();
    assert_eq!(acts.len(), 1);
    assert_eq!(acts[0].level, 5);

    // A combo step carries its own level (`making.level`, `0x56ABE0`) even when the hero's entry
    // holds another level.
    stage.play(Playing {
        style: Style::Cast(154),
        points: vec![0.4],
        level: 1,
        ..Playing::stand_in(goblin)
    });
    stage
        .app
        .world_mut()
        .get_mut::<Making>(stage.hero)
        .unwrap()
        .level = Some(3);
    stage.run(0.45, true);
    let acts = stage.drain::<crate::spells::Acts>();
    assert_eq!(acts.len(), 1);
    assert_eq!(acts[0].level, 3);
}

#[test]
fn the_mortar_resolves_its_shells_level_from_its_target_and_landing_cell() {
    // docs/re/arts.md, "The Dwarf's" (`0x5FCCB0`, #5915): takes the living target's floor if
    // alive, else the caster's, and resolves the shell's landing floor at `at`.
    let floor = Some((0, 0, 1));
    let cell_center = |cx: f32, cy: f32| crate::iso::ground(cx + 0.5, cy + 0.5);
    let spawn_shell = |hero_at: Vec3,
                       hero_level: crate::terrain::Level,
                       target_at: Vec3,
                       target_level: crate::terrain::Level| {
        let mut stage = Stage::new(
            7,
            weapon_art(1086, [10.0, 0.0], [5.0, 0.0], ([0; 2], [0; 2])),
        );
        stage
            .app
            .insert_resource(crate::terrain::Heights::built_house());
        stage.app.world_mut().entity_mut(stage.hero).insert((
            Transform::from_translation(hero_at),
            Body::standing_on(hero_level),
        ));
        let target = stage.creature(target_at, true, 40);
        stage
            .app
            .world_mut()
            .entity_mut(target)
            .insert(crate::crowd::InTheWay::of(0, 0, target_level));
        stage.play(Playing {
            style: Style::Mortar,
            points: vec![0.4],
            point: target_at,
            ..Playing::stand_in(target)
        });
        stage.run(0.45, true);
        let world = stage.app.world_mut();
        let levels: Vec<_> = world
            .query::<&crate::guns::Shell>()
            .iter(world)
            .map(crate::guns::Shell::level)
            .collect();
        assert_eq!(levels.len(), 1);
        levels[0]
    };
    // Hero on ground, target on floor 1 inside the house mass (5, 5), > 200 away: shell lands on
    // floor 1 at (5, 5).
    assert_eq!(
        spawn_shell(cell_center(0.0, 5.0), None, cell_center(5.0, 5.0), floor),
        floor
    );
    // Hero on floor 1, target on floor 1 just outside the house at (5, 9): shell drops to ground.
    assert_eq!(
        spawn_shell(cell_center(5.0, 5.0), floor, cell_center(5.0, 9.0), floor),
        None
    );
    // Hero and target both on ground, target pushed onto building mass (5, 5): ground impact snaps
    // onto floor 1.
    assert_eq!(
        spawn_shell(cell_center(0.0, 5.0), None, cell_center(5.0, 5.0), None),
        floor
    );
}

#[test]
fn vampiress_dash_preserves_floor_two_and_marks_intermediate_transition_cells() {
    let floor2 = Some((0, 0, 2));
    let cell_center = |cx: f32, cy: f32| crate::iso::ground(cx + 0.5, cy + 0.5);
    let dash_art = weapon_art(1028, [400.0, 25.0], [0.0, 0.0], ([0; 2], [0; 2]));

    // (1) Dash on floor 2 of `two_floors()` from (4, 5) to (6, 5) keeps floor 2.
    let mut stage = Stage::new(6, dash_art.clone());
    stage
        .app
        .insert_resource(crate::terrain::tests::two_floors());
    let from = cell_center(4.0, 5.0);
    let to = cell_center(6.0, 5.0);
    stage
        .app
        .world_mut()
        .entity_mut(stage.hero)
        .insert((Transform::from_translation(from), Body::standing_on(floor2)));
    stage.play(Playing {
        style: Style::Dash,
        point: to,
        figures: vec![[cell_center(5.0, 5.0).x, cell_center(5.0, 5.0).z]],
        ..Playing::stand_in(stage.hero)
    });
    stage.run(0.3, true);
    let body = stage.app.world().get::<Body>(stage.hero).unwrap();
    assert_eq!(body.level(), floor2);
    assert!(!body.just_placed());

    // (2) Dash on ground across entrance (5, 6) at a 30th step onto ordinary ground (5, 8)
    // lands on ground with `just_placed == true`.
    let mut stage = Stage::new(6, dash_art);
    stage
        .app
        .insert_resource(crate::terrain::tests::two_floors());
    let entrance = cell_center(5.0, 6.0);
    let outside = cell_center(5.0, 8.0);
    stage.app.world_mut().entity_mut(stage.hero).insert((
        Transform::from_translation(cell_center(5.0, 9.0)),
        Body::standing(),
    ));
    stage.play(Playing {
        style: Style::Dash,
        point: outside,
        figures: vec![[entrance.x, entrance.z]],
        ..Playing::stand_in(stage.hero)
    });
    stage.run(0.3, true);
    let body = stage.app.world().get::<Body>(stage.hero).unwrap();
    assert_eq!(body.level(), None);
    assert!(body.just_placed());
}

#[test]
fn straight_line_from_building_floor_one_reaches_ground_outside_via_line_level() {
    // #6137: `paths::straight` callers starting on a building floor resolve each cell through
    // `Heights::straight_level` (`Heights::line_level`), so a line from floor 1 of
    // `Heights::built_house()` out through the open doorway onto the ground passes, while a line
    // from floor 2 onto ground resolves to ground and onto a 1-floor building closes.
    let house = crate::terrain::Heights::built_house();
    let floor1 = Some((0, 0, 1));
    let inside = crate::iso::ground(5.5, 5.5);
    let outside = crate::iso::ground(5.5, 9.5);
    assert!(in_sight(inside, outside, floor1, (&house, false)));
    assert!(first_run_way(
        (inside, floor1),
        outside,
        false,
        (&house, false),
        |cell, level| house.walkable_on(cell, level),
    ));
    let two = crate::terrain::tests::two_floors();
    let floor2 = Some((0, 0, 2));
    assert_eq!(two.straight_level((5, 5), floor2), Some(floor2));
    assert_eq!(two.straight_level((5, 9), floor2), Some(None));
}

#[test]
fn awakening_and_dash_step_around_single_closed_cell_via_straight() {
    // #6140: `making/order.rs` uses `paths::straight` (`0x4FCC80`) for awakening (1034) and
    // Vampiress dash (1028), stepping around a single isolated closed cell with open neighbours
    // while still rejecting a 3-cell wall.
    use opensacred_data::world::{Cell, SIDE, Sector};
    let make_heights = |full_wall: bool| {
        let mut cells = vec![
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
        ];
        cells[5 * SIDE + 5].ground = 0x41;
        if full_wall {
            cells[4 * SIDE + 5].ground = 0x41;
            cells[6 * SIDE + 5].ground = 0x41;
        }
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
    };
    let here = crate::iso::ground(3.5, 5.5);
    let target_pt = crate::iso::ground(7.5, 5.5);

    // 1. Awakening (1034, Style::Raise)
    let check_raise = |full_wall: bool| {
        let mut stage = Stage::new(arts::VAMPIRESS_BY_DAY, plain_weapon_art(1034));
        stage.app.insert_resource(make_heights(full_wall));
        let mut clips = Clips::played_by(stage.player);
        clips.arts.push(crate::hero::ArtNode {
            style: Style::Raise,
            node: Some(AnimationNodeIndex::new(STAGE_NODE)),
            clip: Some(
                stage
                    .app
                    .world_mut()
                    .resource_mut::<Assets<AnimationClip>>()
                    .add(AnimationClip::default()),
            ),
            points: vec![0.5],
            rate: 1.0,
            fixed: false,
            cast: false,
            halved: false,
            blend: 0.0,
            stand_in: false,
        });
        stage.app.insert_resource(clips);
        stage
            .app
            .world_mut()
            .entity_mut(stage.hero)
            .insert(Transform::from_translation(here));
        let corpse = stage
            .app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(target_pt),
                crate::npcs::Corpse {
                    creature: 76,
                    class: 2,
                    dialogue: false,
                    level: None,
                    hostile: true,
                    flags: 0,
                    spell: 0,
                },
            ))
            .id();
        stage.app.world_mut().entity_mut(stage.hero).insert(Making {
            art: 1034,
            target: corpse,
            point: None,
            level: None,
        });
        stage.app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
        stage.app.update();
        stage.playing().is_some()
    };
    assert!(check_raise(false));
    assert!(!check_raise(true));

    // 2. Vampiress Dash (1028, Style::Dash)
    let check_dash = |full_wall: bool| {
        let mut stage = Stage::new(
            arts::VAMPIRESS_BY_DAY,
            weapon_art(1028, [400.0, 25.0], [0.0, 0.0], ([0; 2], [0; 2])),
        );
        stage.app.insert_resource(make_heights(full_wall));
        let mut clips = Clips::played_by(stage.player);
        clips.arts.push(crate::hero::ArtNode {
            style: Style::Dash,
            node: Some(AnimationNodeIndex::new(STAGE_NODE)),
            clip: Some(
                stage
                    .app
                    .world_mut()
                    .resource_mut::<Assets<AnimationClip>>()
                    .add(AnimationClip::default()),
            ),
            points: vec![0.5],
            rate: 1.0,
            fixed: false,
            cast: false,
            halved: false,
            blend: 0.0,
            stand_in: false,
        });
        stage.app.insert_resource(clips);
        stage
            .app
            .world_mut()
            .entity_mut(stage.hero)
            .insert(Transform::from_translation(here));
        let hero = stage.hero;
        stage.app.world_mut().entity_mut(hero).insert(Making {
            art: 1028,
            target: hero,
            point: Some(target_pt),
            level: None,
        });
        stage.app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
        stage.app.update();
        stage.playing().is_some()
    };
    assert!(check_dash(false));
    assert!(!check_dash(true));
}

#[test]
fn flamer_burns_across_low_fences_and_outside_dungeon_triggers_via_flown_onto() {
    // #6141 (`0x517027`): Dwarf flamethrower target gathering uses `flown_onto` (flag 1), so
    // flames burn hostiles behind 2 consecutive low-fence cells (`0x42`, heights < 2) and behind
    // 2 consecutive closed ground triggers outside a dungeon, while closed triggers block inside
    // a dungeon.
    use opensacred_data::world::{Cell, SIDE, Sector};
    let run_flamer = |low_fence: bool, closed_triggers: bool, in_dungeon: bool| {
        let record = weapon_art(1085, [0.0; 2], [9.0, 13.5], ([3, 0], [1, 0]));
        let mut stage = Stage::new(8, record);
        let mut cells = vec![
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
        ];
        if low_fence {
            cells[5 * SIDE + 4].ground = 0x42;
            cells[5 * SIDE + 5].ground = 0x42;
        }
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
        if closed_triggers {
            heights.occupy((4, 5), None);
            heights.occupy((5, 5), None);
        }
        stage.app.insert_resource(heights);
        stage.app.insert_resource(if in_dungeon {
            crate::daynight::Dungeons::with_sectors([(0, 0)])
        } else {
            crate::daynight::Dungeons::default()
        });
        let here = crate::iso::ground(2.5, 5.5);
        let foe_at = crate::iso::ground(6.5, 5.5);
        let hero = stage.hero;
        stage
            .app
            .world_mut()
            .entity_mut(hero)
            .insert(Transform::from_translation(here));
        let foe = stage.creature(foe_at, true, 40);
        stage.app.world_mut().entity_mut(foe).insert((
            crate::crowd::InTheWay::of(0, 0, None),
            crate::arrows::Size(20.0),
        ));
        stage.play(Playing {
            style: Style::Flamer,
            points: vec![0.1],
            level: 1,
            ..Playing::stand_in(hero)
        });
        stage.run(0.5, true);
        stage
            .app
            .world()
            .get::<crate::burns::Burns>(hero)
            .is_some_and(|burns| burns.burning().iter().any(|&(on, _)| on == foe))
    };
    assert!(run_flamer(true, false, false));
    assert!(run_flamer(false, true, false));
    assert!(!run_flamer(false, true, true));
}

#[test]
fn adrenaline_hum_includes_particle_fade_duration() {
    // #6271 (`0x7946A0`, `0x761A20`, `0x794CE0`): Dark Elf 1047/1048's object 864 fades alpha
    // at -800/s (255/800 = 0.31875 s) past the boon's seconds while `DELF_ADRENALIN_LOOP` loops.
    let record = weapon_art(1047, [0.0; 2], [0.0; 2], ([30, 1], [1, 0]));
    let mut stage = Stage::new(4, record);
    let hero = stage.hero;
    stage.play(Playing {
        style: Style::Boon,
        points: vec![0.1],
        level: 1,
        ..Playing::stand_in(hero)
    });
    stage.run(0.5, true);
    let mut query = stage
        .app
        .world_mut()
        .query::<(&crate::hums::Hum, &crate::spells::Fades, &ChildOf)>();
    let fades: Vec<f32> = query
        .iter(stage.app.world())
        .filter(|(hum, _, parent)| hum.0 == ADRENALINE_LOOP && parent.parent() == hero)
        .map(|(_, fades, _)| fades.0)
        .collect();
    assert_eq!(fades.len(), 2, "{fades:?}");
    let expected = 31.0 + 255.0 / 800.0;
    for duration in fades {
        assert!(
            (duration - expected).abs() < 1e-5,
            "{duration} vs {expected}"
        );
    }
}

#[test]
fn leap_and_thrown_knocked_keep_shadow_plane_on_ground_and_clear_on_landing() {
    use std::time::Duration;

    use bevy::asset::AssetApp;
    use bevy::render::storage::ShaderBuffer;
    use bevy::time::TimeUpdateStrategy;

    // docs/re/drawing.md, "The models' shadows" (`0x406FF0`, `0x44D56A`): airborne `Leap` and
    // thrown `Knocked` creatures carry `shadows::Plane(ground_y)` so `shadows::ground` writes
    // `ground_y` into `Grounds`, then remove `Plane` on landing.
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<ShaderBuffer>()
        .init_resource::<crate::shadows::Grounds>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(column_walled(None))
        .add_message::<crate::hit_sparks::Spark>()
        .add_message::<fight::Hit>()
        .add_systems(Update, ((leap, knock), crate::shadows::ground).chain());

    let start = crate::iso::ground(5.5, 5.5);
    let end = crate::iso::ground(7.5, 5.5);
    let leaper = app
        .world_mut()
        .spawn((
            Transform::from_translation(start),
            crate::hero::Body::standing(),
            crate::models::Ordered::with_slot(1),
            crate::shadows::Casts,
            Leap {
                from: start,
                to: end,
                time: 0.4,
                flown: 0.0,
                peak: 80.0,
                stops: false,
            },
        ))
        .id();
    let thrower = app.world_mut().spawn_empty().id();
    let thrown = app
        .world_mut()
        .spawn((
            Transform::from_translation(start),
            crate::crowd::InTheWay::of(0, 0, None),
            crate::models::Ordered::with_slot(2),
            crate::shadows::Casts,
            Knocked {
                by: thrower,
                left: 0.0,
                held: 2.0,
                throw: Some(arts::Flight::new([100.0, 0.0], arts::THROW_RISE)),
                unheld: false,
            },
        ))
        .id();

    app.update();
    app.update();
    assert!(app.world().get::<Transform>(leaper).unwrap().translation.y > start.y + 1.0);
    assert!(app.world().get::<Transform>(thrown).unwrap().translation.y > start.y + 1.0);
    assert_eq!(
        app.world()
            .get::<crate::shadows::Plane>(leaper)
            .map(|p| p.0),
        Some(start.y)
    );
    assert_eq!(
        app.world()
            .get::<crate::shadows::Plane>(thrown)
            .map(|p| p.0),
        Some(start.y)
    );
    assert_eq!(
        app.world().resource::<crate::shadows::Grounds>().root_y(1),
        Some(start.y)
    );
    assert_eq!(
        app.world().resource::<crate::shadows::Grounds>().root_y(2),
        Some(start.y)
    );

    for _ in 0..40 {
        app.update();
    }
    assert!(app.world().get::<Leap>(leaper).is_none());
    assert!(app.world().get::<crate::shadows::Plane>(leaper).is_none());
    assert!(app.world().get::<Knocked>(thrown).is_none());
    assert!(app.world().get::<crate::shadows::Plane>(thrown).is_none());
}

#[test]
fn art_clip_attack_picks_first_clip_four_times_in_five() {
    // Generic `Hardhit` (art 1001) on Seraphim (kind 1) has `ArtClip::Attack` (`action.node ==
    // None`); `0x5467A0(4)` picks the class's first attack slot four times in five
    // (`minds::hero_attack`, #6754), not uniformly.
    let record = weapon_art(1001, [10.0, 5.0], [0.0; 2], ([0, 0], [0, 0]));
    let mut stage = Stage::new(1, record);
    let node0 = AnimationNodeIndex::new(20);
    let node1 = AnimationNodeIndex::new(21);
    let clip0 = stage
        .app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(AnimationClip::default());
    let clip1 = stage
        .app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(AnimationClip::default());
    {
        let mut clips = stage.app.world_mut().resource_mut::<Clips>();
        clips.attacks = vec![(node0, clip0, [0.4, 0.0]), (node1, clip1, [0.5, 0.0])];
        clips.arts = vec![crate::hero::ArtNode {
            style: Style::Hardhit,
            node: None,
            clip: None,
            points: Vec::new(),
            rate: 1.0,
            fixed: false,
            cast: false,
            halved: false,
            blend: 0.15,
            stand_in: false,
        }];
    }
    let foe = stage.creature(Vec3::X * 50.0, true, 100);
    let mut first = 0usize;
    let mut second = 0usize;
    for _ in 0..200 {
        stage.app.world_mut().entity_mut(stage.hero).insert(Making {
            art: 1001,
            target: foe,
            point: Some(Vec3::X * 50.0),
            level: Some(1),
        });
        stage.app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
        stage.app.update();
        let played = stage.app.world().get::<Playing>(stage.hero).unwrap().node;
        if played == node0 {
            first += 1;
        } else if played == node1 {
            second += 1;
        }
        stage
            .app
            .world_mut()
            .entity_mut(stage.hero)
            .remove::<(Making, Playing, OnTheWay)>();
    }
    assert_eq!(first + second, 200);
    assert!(
        (140..=180).contains(&first),
        "expected ~80% first slot (140..=180), got {first}/200 (second={second})"
    );
}

#[test]
fn choosing_clips_uses_stand_in_with_lacking_points_and_order_suppresses_stand_in_factors() {
    // `0x4118B0` (#6766, #6764): lacking art slots in `79..=153` resolve stand-ins (`89`, `84`,
    // `79`) timed by `INVALID_MOTION` record 0 with `stand_in == true`, and `making::order`
    // suppresses `motions::Factors` on both stand-in art clips and stand-in `ArtClip::Attack`.
    let slots = Slots::of([(84, "ATK_1H")]);
    let points = HashMap::from([
        ("ATK_1H".to_owned(), vec![0.7]),
        (crate::motions::LACKING.to_owned(), vec![0.25]),
    ]);
    let chosen = super::clips(8, 13, Some(&slots), &points);
    let mortar = chosen
        .iter()
        .find(|clip| clip.style == Style::Mortar)
        .expect("Dwarf mortar action");
    assert_eq!(mortar.clip.as_deref(), Some("ATK_1H"));
    assert!(mortar.stand_in);
    assert_eq!(mortar.points, vec![0.25]);

    // Check `making::order` factor suppression for stand-in `ArtClip::Attack` (`attacks_stand_in`)
    // vs non-stand-in.
    let run_speed = |attacks_stand_in: bool| {
        let record = weapon_art(1001, [10.0, 5.0], [0.0; 2], ([0, 0], [0, 0]));
        let mut stage = Stage::new(1, record);
        let node = AnimationNodeIndex::new(20);
        let clip = stage
            .app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(AnimationClip::default());
        stage
            .app
            .world_mut()
            .resource_mut::<crate::motions::Factors>()
            .insert_for_test(clip.id(), 1.5);
        {
            let mut clips = stage.app.world_mut().resource_mut::<Clips>();
            clips.attacks = vec![(node, clip, [0.4, 0.0])];
            clips.attacks_stand_in = attacks_stand_in;
            clips.arts = vec![crate::hero::ArtNode {
                style: Style::Hardhit,
                node: None,
                clip: None,
                points: Vec::new(),
                rate: 1.0,
                fixed: true,
                cast: false,
                halved: false,
                blend: 0.15,
                stand_in: false,
            }];
        }
        let foe = stage.creature(Vec3::X * 50.0, true, 100);
        stage.app.world_mut().entity_mut(stage.hero).insert(Making {
            art: 1001,
            target: foe,
            point: Some(Vec3::X * 50.0),
            level: Some(1),
        });
        stage.app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
        stage.app.update();
        stage
            .app
            .world()
            .get::<AnimationPlayer>(stage.player)
            .unwrap()
            .animation(node)
            .unwrap()
            .speed()
    };
    assert!((run_speed(true) - 1.0).abs() < 1e-4);
    assert!((run_speed(false) - 1.5).abs() < 1e-4);
}

#[test]
fn right_clicking_a_mounted_foes_horse_redirects_making_to_its_rider_and_not_hero_mount() {
    use bevy::camera::CameraProjection as _;

    let mut arts = HeroArts {
        arts: opensacred_rules::arts::Arts::default(),
        kind: 1,
        tables: std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: Vec::new(),
            weapon_arts: vec![weapon_art(1059, [1.0, 0.0], [0.0; 2], ([0; 2], [0; 2]))],
        }),
        skills: Vec::new(),
        shortening: opensacred_rules::arts::Shortening::default(),
        combo_uses: None,
        speeds: opensacred_rules::arts::Speeds::default(),
    };
    arts.learn(1059, 1).expect("learn 1059");
    arts.ready();
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::hud::Pointer>()
        .init_resource::<crate::under_cursor::UnderCursor>()
        .insert_resource(Selected(Some(1059)))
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
    world.spawn((
        camera,
        GlobalTransform::from(
            Transform::from_xyz(0.0, 1_000.0, 0.0).looking_at(Vec3::ZERO, Vec3::Z),
        ),
    ));
    let hero = world
        .spawn((GlobalTransform::default(), Body::standing()))
        .id();
    let mut hostile = Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (279, 0));
    hostile.provoked = true;
    let rider = world
        .spawn((
            GlobalTransform::default(),
            hostile,
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    let foe_horse = world
        .spawn((
            GlobalTransform::default(),
            Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (56, 4)),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
            crate::riding::Ridden::by(rider, None),
        ))
        .id();
    let hero_horse = world
        .spawn((
            GlobalTransform::default(),
            Mind::new(Vec3::ZERO, 0, (false, true), None, [70.0, 180.0], (56, 4)),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
            crate::riding::Ridden::by(hero, None),
        ))
        .id();

    world.resource_mut::<crate::hud::Pointer>().0 = Some(Vec2::new(400.0, 300.0));
    world.resource_mut::<crate::under_cursor::UnderCursor>().0 = Some(foe_horse);
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    app.update();
    assert_eq!(
        app.world().get::<Making>(hero).map(|m| m.target),
        Some(rider)
    );

    // Hero-ridden horse is NOT redirected to the hero (so an enemy-targeted art does not cast).
    app.world_mut().entity_mut(hero).remove::<Making>();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .reset_all();
    app.world_mut()
        .resource_mut::<crate::under_cursor::UnderCursor>()
        .0 = Some(hero_horse);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    app.update();
    assert!(app.world().get::<Making>(hero).is_none());
}
