use super::*;

#[test]
fn a_creatures_spell_acts_once_its_share_left_of_the_clip_falls_below_the_spells() {
    // docs/re/ai.md, "The creatures' spells" (#5456): the share played its share left's rest.
    let at = |spell| acts_after(spell, 76);
    assert!((at(spells::FIREBALL) - 0.34).abs() < 1e-6);
    assert!((at(spells::HEALING) - 0.5).abs() < 1e-6);
    // The teleport at once; one of no share, as 9, at the clip's end.
    assert!([at(spells::TELEPORT), at(casts::SPIDER_SHOT)] == [0.0; 2]);
    assert!((at(9) - 1.0).abs() < 1e-6);
    // The spit at its own share of the clip played, the flowers' later.
    assert!((at(casts::SPIT) - casts::SPIT_AT).abs() < 1e-6);
    assert!((acts_after(casts::SPIT, 186) - casts::spit_at(186)).abs() < 1e-6);
}

#[test]
fn a_raised_dead_stands_up_as_itself_of_its_rank_and_most_health_its_items_its_own() {
    // docs/re/arts.md, "The creatures' own spells", 43 (#5404): the black magicians' raising
    // stands the same creature up, the nearest of its sector, so that a champion stays one.
    let mut world = World::new();
    world.insert_resource(Heights::row(&[0x40; 12]));
    let cell = |x: f32| Vec3::new(x * crate::iso::CELL, 0.0, 0.5 * crate::iso::CELL);
    let corpse = |world: &mut World, x, rank, most| {
        world
            .spawn((
                crate::npcs::Corpse {
                    creature: 76,
                    class: 0,
                    dialogue: false,
                    level: None,
                    hostile: true,
                    flags: 0,
                    spell: 0,
                },
                Transform::from_translation(cell(x)),
                crate::fight::Health {
                    current: 0,
                    most,
                    level: 12,
                },
                crate::fight::Ranked(rank),
                crate::npcs::Arms::holding_bow(1234),
            ))
            .id()
    };
    let champion = corpse(&mut world, 3.5, crate::fight::Rank::Champion, 900);
    corpse(&mut world, 8.5, crate::fight::Rank::Common, 100);
    let (raised, remade) = raising(&mut world, 263, cell(0.5)).expect("a dead to raise");
    assert_eq!(raised, champion);
    assert_eq!(
        remade.request,
        crate::npcs::Spawn {
            creature: 76,
            cells: vec![(3, 0)],
            floor: 0,
            level: Some(12),
            rank: crate::fight::Rank::Champion,
            hostile: Some(true),
            immortal: false,
            roams: false,
            heading: None,
            items: Vec::new(),
        }
    );
    assert_eq!(remade.most(), Some(900));
    let items = remade.carried.as_ref().map(crate::npcs::KeptItems::items);
    assert_eq!(items, Some(vec![1234]));
    // A corpse whose script's spell is 43 (`casts::RAISING`) is not raised (`0x523252`–`0x5232ED`).
    world
        .query::<&mut crate::npcs::Corpse>()
        .iter_mut(&mut world)
        .for_each(|mut corpse| {
            corpse.spell = 43;
        });
    assert!(raising(&mut world, 263, cell(0.5)).is_none());
    // A black magician raises none of its own kind.
    world
        .query::<&mut crate::npcs::Corpse>()
        .iter_mut(&mut world)
        .for_each(|mut corpse| {
            corpse.spell = 0;
            corpse.creature = 264;
        });
    assert!(raising(&mut world, 263, cell(0.5)).is_none());
}

#[test]
fn a_big_demons_lasers_strike_where_either_eyes_line_reaches() {
    let cell = |x: f32, y: f32| Vec3::new(x * crate::iso::CELL, 0.0, y * crate::iso::CELL);
    let (left, right, target) = (cell(0.5, 0.5), cell(0.5, 2.5), cell(10.5, 0.5));
    // A wall's cell on the left eye's line alone.
    let wall = |c: crate::paths::Cell| c != (5, 0);
    assert!(!crate::paths::laser_reaches(left, target, wall));
    assert!(crate::paths::laser_reaches(right, target, wall));
    assert!(lasers_reach([left, right], target, wall));
    assert!(!lasers_reach([left, left], target, wall));
    // Neither line clear: no strike.
    let walls = |c: crate::paths::Cell| c.0 != 5;
    assert!(!lasers_reach([left, right], target, walls));
}

#[test]
fn a_sprinters_aura_reaches_within_its_size_and_the_sprinters() {
    let reach = casts::SPRINTERS_AURA_REACH;
    let size = opensacred_rules::arrows::size(0);
    assert!(in_aura(
        Vec2::ZERO,
        Vec2::new(reach + size - 1.0, 0.0),
        size
    ));
    assert!(!in_aura(Vec2::ZERO, Vec2::new(reach + size, 0.0), size));
    assert!(in_aura(Vec2::ZERO, Vec2::new(0.0, reach + 19.0), 20.0));
}

#[test]
fn a_sprinters_aura_of_a_mage_off_the_timer_gives_nothing_its_time_running_on() {
    use std::time::Duration;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(100),
        ))
        .add_systems(Update, spread);
    let mind = |creature| {
        Mind::new(
            Vec3::ZERO,
            0,
            (false, false),
            None,
            [70.0, 180.0],
            (creature, 3),
        )
    };
    let world = app.world_mut();
    let mage = world
        .spawn((
            GlobalTransform::default(),
            mind(212),
            crate::sectors::OffTimer,
        ))
        .id();
    let sprinter = world
        .spawn((GlobalTransform::from_xyz(10.0, 0.0, 0.0), mind(211)))
        .id();
    let given = opensacred_rules::fight::Effect {
        id: SPRINTERS_DAMAGE,
        whole: 0,
        value: SPRINTERS_DAMAGE_VALUE,
        art: u32::from(casts::SPRINTERS_AURA),
        level: 0,
    };
    let aura = world
        .spawn((
            SprintersAura {
                mage,
                left: 10.0,
                cooldown: 0.0,
                given: vec![(given, 5.0)],
            },
            Transform::default(),
        ))
        .id();
    for _ in 0..5 {
        app.update();
    }
    let world = app.world();
    assert!(world.get::<crate::effects::Effects>(sprinter).is_none());
    assert!(world.get::<SprintersAura>(aura).unwrap().left < 10.0);
    // Its mage on the timer again, it gives its copy at once.
    app.world_mut()
        .entity_mut(mage)
        .remove::<crate::sectors::OffTimer>();
    app.update();
    let effects = app.world().get::<crate::effects::Effects>(sprinter);
    assert!(effects.is_some_and(|effects| effects.holds_any(&[casts::SPRINTERS_AURA])));
}

#[test]
fn a_sprinters_aura_waits_a_second_even_when_it_finds_no_sprinter() {
    use std::time::Duration;
    // docs/re/arts.md, "The creatures' own spells" (#5405): `0x5B1C20` looks, gives, then waits
    // 1 s whether it found a sprinter or not.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(125),
        ))
        .add_systems(Update, spread);
    let mind = |creature| {
        Mind::new(
            Vec3::ZERO,
            0,
            (false, false),
            None,
            [70.0, 180.0],
            (creature, 3),
        )
    };
    let world = app.world_mut();
    let mage = world.spawn((GlobalTransform::default(), mind(212))).id();
    let given = opensacred_rules::fight::Effect {
        id: SPRINTERS_DAMAGE,
        whole: 0,
        value: SPRINTERS_DAMAGE_VALUE,
        art: u32::from(casts::SPRINTERS_AURA),
        level: 0,
    };
    let aura = world
        .spawn((
            SprintersAura {
                mage,
                left: 10.0,
                cooldown: 0.0,
                given: vec![(given, 5.0)],
            },
            Transform::default(),
        ))
        .id();
    // First look finds no sprinter, yet sets the 1 s cooldown.
    app.update();
    let cooldown = app.world().get::<SprintersAura>(aura).unwrap().cooldown;
    assert!((cooldown - 1.0).abs() < 1e-4, "{cooldown}");
    // A sprinter arriving during that second waits until the 1 s cooldown elapses.
    let sprinter = app
        .world_mut()
        .spawn((GlobalTransform::from_xyz(10.0, 0.0, 0.0), mind(211)))
        .id();
    for _ in 0..7 {
        app.update();
    }
    assert!(
        app.world()
            .get::<crate::effects::Effects>(sprinter)
            .is_none()
    );
    app.update();
    let effects = app.world().get::<crate::effects::Effects>(sprinter);
    assert!(effects.is_some_and(|effects| effects.holds_any(&[casts::SPRINTERS_AURA])));
}

#[test]
fn a_homing_fire_keeps_its_headings_rise_and_flies_down_at_its_target() {
    // docs/re/effects.md, "The homing fires" (#4715).
    use opensacred_data::world::{Cell, SIDE, Sector};
    use std::time::Duration;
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
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(33),
        ))
        .insert_resource(heights)
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::homing_fires::Bursts>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
        .add_systems(Update, home);
    let at = |x: f32, y: f32| crate::iso::ground(x + 0.5, 10.5) + Vec3::Y * y;
    let caster = app.world_mut().spawn_empty().id();
    let target = app
        .world_mut()
        .spawn(GlobalTransform::from_translation(at(16.0, 0.0)))
        .id();
    let fire = app
        .world_mut()
        .spawn((
            HomingFire {
                caster,
                target,
                charge: 0.0,
                left: casts::HOMING_FLIGHT,
                direction: (at(16.0, 0.0) - at(4.0, 0.0)).xz().normalize(),
                rise: 0.0,
                size: 30.0,
                damages: [1.0, 0.0, 0.0, 0.0],
                level: None,
            },
            Transform::from_translation(at(4.0, 120.0)),
        ))
        .id();
    for _ in 0..12 {
        app.update();
    }
    let world = app.world();
    let (fire, place) = (
        world.get::<HomingFire>(fire).unwrap(),
        world.get::<Transform>(fire).unwrap().translation,
    );
    // Turned down across its moves, its heading points at its target, and it has come down.
    let toward = (at(16.0, 0.0) - place).normalize();
    assert!(fire.rise < -0.05, "{}", fire.rise);
    assert!(fire.heading().angle_between(toward) < 0.05, "{place}");
    assert!(place.y < 100.0, "{place}");
}

#[test]
fn a_homing_fire_flies_over_water_and_bursts_at_rock() {
    // docs/re/effects.md, "The homing fires": its flight ends at a cell that `0x636D20`
    // refuses, one neither walked on nor flown over by an arrow.
    use std::time::Duration;
    for (ground, flies) in [(0x42, true), (0x40, true), (0x41, false)] {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(33),
            ))
            .insert_resource(Heights::row(&[0x40, ground, ground, 0x40]))
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::homing_fires::Bursts>()
            .add_message::<crate::sfx::Play>()
            .add_message::<crate::sfx::PlayAt>()
            .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
            .add_systems(Update, home);
        let at = |x: f32, y: f32| crate::iso::ground(x, 0.5) + Vec3::Y * y;
        let caster = app.world_mut().spawn_empty().id();
        let target = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(at(16.0, 0.0)))
            .id();
        // In the middle of the two cells of `ground`, flying along them for two frames.
        let fire = app
            .world_mut()
            .spawn((
                HomingFire {
                    caster,
                    target,
                    charge: 0.0,
                    left: casts::HOMING_FLIGHT,
                    direction: Vec2::X,
                    rise: 0.0,
                    size: 30.0,
                    damages: [1.0, 0.0, 0.0, 0.0],
                    level: None,
                },
                Transform::from_translation(at(1.6, 120.0)),
            ))
            .id();
        app.update();
        app.update();
        assert_eq!(
            app.world().get_entity(fire).is_ok(),
            flies,
            "the ground {ground:#x}"
        );
    }
}

/// A creature of the side `side` at `at`, alive, of the level 1, walking where `walks`.
fn creature_at(world: &mut World, side: u8, at: Vec3, walks: bool) -> Entity {
    let mut mind = Mind::new(Vec3::ZERO, 0, (false, false), None, [10.0, 20.0], (76, 2));
    mind.side = side;
    let bundle = (
        GlobalTransform::from_translation(at),
        InTheWay {
            stands: opensacred_rules::ways::InTheWay {
                stops: true,
                hostile: side != 3,
                creature: true,
            },
            level: None,
        },
        mind,
        crate::fight::Health {
            current: 50,
            most: 50,
            level: 1,
        },
    );
    let creature = world.spawn(bundle).id();
    if walks {
        world
            .entity_mut(creature)
            .insert(crate::npcs::Walk::to(Vec3::X, None, 100.0));
    }
    creature
}

#[test]
fn the_rings_and_the_fans_flames_strike_their_casters_foes_the_rings_only_those_that_walk() {
    // docs/re/arts.md, "The creatures' own spells": the hits of 69 (`0x5B1947`) and 71
    // (`0x5B1AF0`) strike each creature hostile to the caster within the sizes' sum, the
    // rings' only one that walks or fights, a follower of the hero as the hero.
    use bevy::ecs::system::RunSystemOnce;
    let struck = |moving_only: bool| {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Messages<crate::fight::Hit>>();
        let caster = creature_at(&mut world, 2, Vec3::new(500.0, 0.0, 0.0), false);
        let walking = creature_at(&mut world, 3, Vec3::ZERO, true);
        let idle = creature_at(&mut world, 3, Vec3::new(10.0, 0.0, 0.0), false);
        let fellow = creature_at(&mut world, 2, Vec3::new(0.0, 0.0, 10.0), true);
        let far = creature_at(&mut world, 3, Vec3::new(300.0, 0.0, 0.0), true);
        world.spawn((
            Flame {
                caster,
                wait: 0.0,
                left: 2.0,
                cooldown: 0.0,
                damages: [1.0; 4],
                level: None,
                size: 70.0,
                moving_only,
            },
            Transform::default(),
            Visibility::Hidden,
        ));
        world.run_system_once(burn).expect("the flames burn");
        let mut struck: Vec<&str> = world
            .resource::<Messages<crate::fight::Hit>>()
            .iter_current_update_messages()
            .map(|hit| {
                [
                    (walking, "walking"),
                    (idle, "idle"),
                    (fellow, "fellow"),
                    (far, "far"),
                ]
                .into_iter()
                .find(|&(one, _)| one == hit.target)
                .map_or("?", |(_, name)| name)
            })
            .collect();
        struck.sort_unstable();
        struck
    };
    assert_eq!(struck(true), ["walking"]);
    assert_eq!(struck(false), ["idle", "walking"]);
}

#[test]
fn a_rings_flame_waits_for_its_wave_then_strikes_once_a_second_until_its_life_ends() {
    // docs/re/arts.md, "The creatures' own spells", 69: each object waits for the wave from the
    // target's place (`casts::FLAMES_WAVE`), then rises, stands and sinks for its life
    // (`casts::FLAMES_LIFE`), its hit once a second striking each creature hostile to the caster
    // within its size and theirs that walks.
    use std::time::Duration;
    let frame = 0.05;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(50),
        ))
        .add_message::<crate::fight::Hit>()
        .add_systems(Update, burn);
    let world = app.world_mut();
    let caster = creature_at(world, 2, Vec3::new(500.0, 0.0, 0.0), false);
    creature_at(world, 3, Vec3::new(50.0, 0.0, 0.0), true);
    let (radius, _) = casts::RINGS_OF_FLAMES[1];
    let wait = radius / casts::FLAMES_WAVE;
    let flame = world
        .spawn((
            Flame {
                caster,
                wait,
                left: casts::FLAMES_LIFE,
                cooldown: 0.0,
                damages: [1.0; 4],
                level: None,
                size: casts::FLAMES_SIZE,
                moving_only: true,
            },
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    let (mut strikes, mut alive_until) = (Vec::new(), 0.0);
    for _ in 0..60 {
        app.update();
        let world = app.world();
        let elapsed = world.resource::<Time>().elapsed_secs();
        if world
            .resource::<Messages<crate::fight::Hit>>()
            .iter_current_update_messages()
            .next()
            .is_some()
        {
            strikes.push(elapsed);
        }
        if let Some(visibility) = world.get::<Visibility>(flame) {
            alive_until = elapsed;
            // Unseen while it waits for its wave.
            assert_eq!(
                *visibility == Visibility::Hidden,
                elapsed < wait + frame,
                "{elapsed}"
            );
        }
    }
    assert_eq!(strikes.len(), 2, "{strikes:?}");
    assert!(strikes[0] > wait && strikes[0] <= wait + 2.0 * frame + 1e-4);
    assert!(
        (strikes[1] - strikes[0] - 1.0).abs() <= frame + 1e-4,
        "{strikes:?}"
    );
    let ends = wait + casts::FLAMES_LIFE;
    assert!((alive_until - ends).abs() <= frame + 1e-4, "{alive_until}");
}

#[test]
fn a_homing_fire_whose_target_died_turns_to_its_casters_nearest_foe_else_to_its_caster() {
    // docs/re/arts.md, "The creatures' own spells", the homing flight: toward its target while
    // that lives, else the nearest creature the caster may fight within a squared 100,000
    // (`0x600570`), else toward its caster jittered.
    use std::time::Duration;
    let run = |foe: bool, frames: usize| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(33),
            ))
            .insert_resource(Heights::row(&[0x40; 12]))
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::homing_fires::Bursts>()
            .add_message::<crate::sfx::Play>()
            .add_message::<crate::sfx::PlayAt>()
            .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
            .add_systems(Update, home);
        let at = |x: f32| crate::iso::ground(x, 0.5);
        let world = app.world_mut();
        let caster = creature_at(world, 2, at(0.5), false);
        let dead = creature_at(world, 3, at(11.0), false);
        world.entity_mut(dead).insert(Dies::default());
        let next = foe.then(|| creature_at(world, 3, at(8.0), false));
        let fire = world
            .spawn((
                HomingFire {
                    caster,
                    target: dead,
                    charge: 0.0,
                    left: casts::HOMING_FLIGHT,
                    direction: -Vec2::X,
                    rise: 0.0,
                    size: 10.0,
                    damages: [1.0, 0.0, 0.0, 0.0],
                    level: None,
                },
                Transform::from_translation(at(10.0) + Vec3::Y * 120.0),
            ))
            .id();
        for _ in 0..frames {
            app.update();
        }
        let world = app.world();
        let fire = world.get::<HomingFire>(fire).cloned();
        (fire, next, dead)
    };
    let (fire, next, _) = run(true, 1);
    assert_eq!(fire.map(|fire| fire.target), next);
    // None about it: its target stays the dead behind it, and it keeps on toward its caster,
    // where toward its dead target it would turn back by 3 radians a second.
    let (fire, _, dead) = run(false, 6);
    let fire = fire.expect("it flies on");
    assert_eq!(fire.target, dead);
    assert!(fire.direction.x < -0.95, "{:?}", fire.direction);
}

#[test]
fn a_homing_fire_whose_target_is_taken_out_of_the_world_ends_with_no_burst_after_its_charge() {
    // docs/re/effects.md, "Shaddar's slaves": a homing flight of the flag `0x10000` ends its
    // system at once at its target's stamp that differs, which the charge's flags do not
    // test.
    use std::time::Duration;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(33),
        ))
        .insert_resource(Heights::row(&[0x40, 0x40, 0x40, 0x40]))
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::homing_fires::Bursts>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
        .add_systems(Update, home);
    let at = |x: f32, y: f32| crate::iso::ground(x, 0.5) + Vec3::Y * y;
    let caster = app.world_mut().spawn_empty().id();
    let [gone, stays] = [0; 2].map(|_| {
        app.world_mut()
            .spawn(GlobalTransform::from_translation(at(3.5, 0.0)))
            .id()
    });
    let mut fire = |target, charge| {
        app.world_mut()
            .spawn((
                HomingFire {
                    caster,
                    target,
                    charge,
                    left: casts::HOMING_FLIGHT,
                    direction: Vec2::X,
                    rise: 0.0,
                    size: 30.0,
                    damages: [1.0, 0.0, 0.0, 0.0],
                    level: None,
                },
                Transform::from_translation(at(0.5, 120.0)),
            ))
            .id()
    };
    let (ends, charges, flies) = (fire(gone, 0.0), fire(gone, 0.2), fire(stays, 0.0));
    app.update();
    app.world_mut().despawn(gone);
    let mut bursts = 0;
    let mut run = |app: &mut App| {
        app.update();
        bursts += app
            .world()
            .resource::<Messages<crate::homing_fires::Bursts>>()
            .iter_current_update_messages()
            .count();
    };
    run(&mut app);
    let lives = |app: &App, fire| app.world().get_entity(fire).is_ok();
    assert!(!lives(&app, ends), "a fire in flight ends in that frame");
    assert!(lives(&app, charges), "a charging fire tests no target");
    assert!(lives(&app, flies));
    for _ in 0..8 {
        run(&mut app);
    }
    assert!(!lives(&app, charges), "it ends as its flight begins");
    assert!(lives(&app, flies));
    assert_eq!(bursts, 0);
}

#[test]
fn a_guards_fire_sounds_as_it_leaves_and_as_it_bursts_and_a_big_demons_not() {
    // docs/re/effects.md, "The homing fires": 1164 plays 2091 at its charge's end and 2001 at
    // its burst; 910 plays neither.
    use std::time::Duration;
    for (kind, sounds) in [
        (opensacred_rules::particles::HomingKind::Guard, true),
        (opensacred_rules::particles::HomingKind::Demon, false),
    ] {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(33),
            ))
            .insert_resource(Heights::row(&[0x40, 0x40, 0x41, 0x40]))
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::homing_fires::Bursts>()
            .add_message::<crate::sfx::Play>()
            .add_message::<crate::sfx::PlayAt>()
            .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
            .add_systems(Update, home);
        let at = |x: f32, y: f32| crate::iso::ground(x, 0.5) + Vec3::Y * y;
        let caster = app.world_mut().spawn_empty().id();
        let target = app
            .world_mut()
            .spawn(GlobalTransform::from_translation(at(16.0, 0.0)))
            .id();
        // Its charge ends at the second frame, and it flies along the row into the rock.
        app.world_mut().spawn((
            HomingFire {
                caster,
                target,
                charge: 0.05,
                left: casts::HOMING_FLIGHT,
                direction: Vec2::X,
                rise: 0.0,
                size: 30.0,
                damages: [1.0, 0.0, 0.0, 0.0],
                level: None,
            },
            Transform::from_translation(at(1.6, 120.0)),
            crate::homing_fires::Flames(kind),
        ));
        let (mut left, mut burst) = (Vec::new(), Vec::new());
        for _ in 0..40 {
            app.update();
            let world = app.world();
            left.extend(
                world
                    .resource::<Messages<crate::sfx::Play>>()
                    .iter_current_update_messages()
                    .map(|play| matches!(play.sound, crate::sfx::Of::Id(GUARDS_FIRE_LEAVES))),
            );
            burst.extend(
                world
                    .resource::<Messages<crate::sfx::PlayAt>>()
                    .iter_current_update_messages()
                    .map(|play| matches!(play.sound, crate::sfx::Of::Id(GUARDS_FIRE_BURSTS))),
            );
        }
        let bursts = app
            .world_mut()
            .query::<&HomingFire>()
            .iter(app.world())
            .count();
        assert_eq!(bursts, 0, "{kind:?}: it burst at the rock");
        let expected = if sounds { vec![true] } else { vec![] };
        assert_eq!((left, burst), (expected.clone(), expected), "{kind:?}");
    }
}

#[test]
fn a_rings_summoned_gods_child_is_common_with_its_wand() {
    let summoning = |creature, hired| Summoning {
        caster: Entity::PLACEHOLDER,
        creature,
        level: 20,
        side: 2,
        floor: None,
        left: SUMMONS,
        hired,
    };
    let (child, wand) = summoned(&summoning(145, true), (5, 7), 0);
    assert_eq!(child.rank, crate::fight::Rank::Common);
    assert_eq!(
        (child.creature, child.level, child.cells),
        (145, Some(20), vec![(5, 7)])
    );
    assert_eq!(wand, Some(1850));
    // Not hired, no wand; another type, none either.
    assert_eq!(summoned(&summoning(145, false), (5, 7), 0).1, None);
    assert_eq!(summoned(&summoning(76, true), (5, 7), 0).1, None);
}

#[test]
fn a_flowers_leap_plays_its_clip_at_the_panthers_rate_by_its_reach() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(crate::fight::Rules::default())
        .add_message::<crate::cast_sights::CreatureCast>()
        .add_message::<crate::events::Made>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::voices::Speak>()
        .add_systems(Update, begin);
    // An eiterblume's reach is 400 + 50·L at its level of the art, ⌊level/5⌋ + 1: 450 below
    // the level 5, 500 from 5, 550 from 10, beyond the rate's 500.
    let flowers: Vec<(Entity, f32)> = [(1, 1.4545), (5, 0.95), (10, 1.0)]
        .into_iter()
        .map(|(level, rate)| {
            let mut mind = Mind::new(
                Vec3::ZERO,
                0x1,
                (true, false),
                None,
                [10.0, 20.0],
                (186, 10),
            );
            mind.thinks.level = level;
            let cast = Casting::new(casts::FLOWER_LEAP, 0, Entity::PLACEHOLDER, Vec3::ZERO);
            (app.world_mut().spawn((cast, mind)).id(), rate)
        })
        .collect();
    app.update();
    for (flower, rate) in flowers {
        let clip = app.world().get::<ScriptClip>(flower);
        let played = clip.and_then(ScriptClip::rate).unwrap_or_default();
        assert!((played - rate).abs() < 1e-3, "{played} for {rate}");
    }
}

#[test]
fn a_hired_creature_is_dismissed_as_its_master_dies_its_home_moved_from_afar() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).add_systems(Update, dismiss);
    let mind = || {
        Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [10.0, 20.0],
            (76, 10),
        )
    };
    let master = app.world_mut().spawn_empty().id();
    // One 700 from its home, one 300 from it.
    let [far, near] = [700.0, 300.0].map(|x| {
        app.world_mut()
            .spawn((
                Summoned(master),
                Hired,
                mind(),
                Transform::from_xyz(x, 0.0, 0.0),
            ))
            .id()
    });
    // While its master lives, nothing.
    app.update();
    assert!(app.world().get::<Hired>(far).is_some());
    app.world_mut().entity_mut(master).despawn();
    app.update();
    for (creature, home) in [(far, 700.0), (near, 0.0)] {
        let world = app.world();
        assert!(world.get::<Hired>(creature).is_none());
        assert!(world.get::<Summoned>(creature).is_none());
        let mind = world.get::<Mind>(creature).unwrap();
        assert_eq!((mind.home.x, mind.home.y), (home, 0.0));
    }
}

#[derive(Resource, Default)]
struct Struck(Vec<Entity>);

fn collect(mut hits: MessageReader<crate::fight::Hit>, mut struck: ResMut<Struck>) {
    struck.0.extend(hits.read().map(|hit| hit.target));
}

#[test]
fn a_goblin_mages_ball_strikes_the_hero_and_her_follower_not_its_friends() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Heights::row(&[0x40; 8]))
        .init_resource::<Struck>()
        .add_message::<crate::fight::Hit>()
        .add_systems(Update, (throw, collect).chain());
    let health = crate::fight::Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let mind = |creature, side| {
        let mut mind = Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [10.0, 20.0],
            (creature, 10),
        );
        mind.side = side;
        mind
    };
    let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
    // A goblin mage of the monsters' side, the hero, a follower of hers of the townsfolk's and
    // a goblin by her, all where its ball lands, and another follower beyond its size.
    let caster = app
        .world_mut()
        .spawn((at(300.0), mind(127, 2), health))
        .id();
    let hero = app
        .world_mut()
        .spawn((at(0.0), crate::hero::Body::standing(), health))
        .id();
    let follower = app.world_mut().spawn((at(10.0), mind(679, 3), health)).id();
    app.world_mut().spawn((at(-10.0), mind(76, 2), health));
    app.world_mut().spawn((at(100.0), mind(679, 3), health));
    app.world_mut().spawn((
        Ball {
            caster,
            from: Vec3::new(300.0, 0.0, 0.0),
            to: Vec3::ZERO,
            flown: 1.0,
            damages: [1.0; 4],
            level: None,
        },
        Transform::default(),
    ));
    app.update();
    assert_eq!(app.world().resource::<Struck>().0, vec![hero, follower]);
}

#[test]
fn a_peaceful_goblin_mages_ball_heals_the_hero_by_it() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Heights::row(&[0x40; 8]))
        .init_resource::<Struck>()
        .add_message::<crate::fight::Hit>()
        .add_systems(Update, (throw, collect).chain());
    let health = |current| crate::fight::Health {
        current,
        most: 50,
        level: 1,
    };
    let mut mind = Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [10.0, 20.0],
        (127, 10),
    );
    // A goblin mage of the townsfolk's side, peaceful to the hero.
    mind.side = 3;
    assert!(!mind.hostile());
    let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
    let caster = app.world_mut().spawn((at(300.0), mind, health(50))).id();
    let hero = app
        .world_mut()
        .spawn((at(0.0), crate::hero::Body::standing(), health(10)))
        .id();
    let heal = opensacred_data::tables::Spell {
        id: spells::HEALING,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 1,
        regeneration: [0, 0],
        effects: [[0, 0]; 13],
        values: [[20, 0], [0, 0], [0, 0]],
        caps: [0; 3],
        element: 0,
        classes: 0,
        flags: 0,
    };
    app.insert_resource(crate::arts::HeroArts {
        tables: std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: vec![heal],
            weapon_arts: Vec::new(),
        }),
        ..default()
    });

    app.world_mut().spawn((
        Ball {
            caster,
            from: Vec3::new(300.0, 0.0, 0.0),
            to: Vec3::ZERO,
            flown: 1.0,
            damages: [1.0; 4],
            level: None,
        },
        Transform::default(),
    ));
    app.update();
    assert!(app.world().resource::<Struck>().0.is_empty());
    let healed = app.world().get::<crate::fight::Health>(hero).unwrap();
    assert_eq!(healed.current, 30);
}

#[test]
fn a_casts_object_saved_goes_on_by_its_casters_name_in_its_look() {
    use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
    let mut saved = App::new();
    saved.add_plugins(NamesPlugin);
    let guard = saved.world_mut().spawn(Named(Id::Placed(3))).id();
    let hero = saved.world_mut().spawn(Named(Id::Hero)).id();
    let gone = saved.world_mut().spawn_empty().id();
    let fire = HomingFire {
        caster: guard,
        target: hero,
        charge: 0.2,
        left: 3.0,
        direction: Vec2::X,
        rise: 0.0,
        size: 30.0,
        damages: [1.0, 2.0, 0.0, 0.0],
        level: None,
    };
    let at = Vec3::new(1.0, 2.0, 3.0);
    saved.world_mut().spawn((
        fire.clone(),
        Transform::from_translation(at),
        crate::homing_fires::Flames(opensacred_rules::particles::HomingKind::Guard),
    ));
    // One of a caster that no save names, which the load leaves out.
    saved.world_mut().spawn((
        Flame {
            caster: gone,
            wait: 0.5,
            left: 2.0,
            cooldown: 0.0,
            damages: [0.0; 4],
            level: None,
            size: 40.0,
            moving_only: false,
        },
        Transform::default(),
        Visibility::Hidden,
    ));
    let mut refs = Refs::default();
    let objects = saved_objects(saved.world_mut());
    let objects = mapped(
        objects,
        &mut Saving {
            world: saved.world(),
            refs: &mut refs,
        },
    );
    let text = crate::saves::text_of(&(&refs, &objects)).unwrap();
    let (refs, objects): (Refs, Vec<SavedCastObject>) = ron::from_str(&text).unwrap();
    let mut loaded = App::new();
    loaded.add_plugins(NamesPlugin);
    loaded.world_mut().spawn_batch((0..5).map(|_| ()));
    let guard = loaded.world_mut().spawn(Named(Id::Placed(3))).id();
    let hero = loaded.world_mut().spawn(Named(Id::Hero)).id();
    let objects = mapped(
        objects,
        &mut Loading {
            refs: &refs,
            names: loaded.world().resource::<Names>(),
            lost: 0,
        },
    );
    objects_again(loaded.world_mut(), objects);
    let world = loaded.world_mut();
    let mut fires = world.query::<(&HomingFire, &Transform, &crate::homing_fires::Flames)>();
    let made: Vec<_> = fires
        .iter(world)
        .map(|(fire, place, flames)| (fire.clone(), place.translation, flames.0))
        .collect();
    assert_eq!(
        made,
        [(
            HomingFire {
                caster: guard,
                target: hero,
                ..fire
            },
            at,
            opensacred_rules::particles::HomingKind::Guard
        )]
    );
    assert_eq!(world.query::<&Flame>().iter(world).count(), 0);
}

#[test]
fn a_summons_place_is_on_the_circle_about_its_caster_through_its_target_where_it_may_stand() {
    // docs/re/ai.md, "The creatures' spells": the order's place, found as the summon is
    // chosen; none where no cell of the circle may be walked on.
    use opensacred_data::world::{Cell, SIDE, Sector};
    use opensacred_rules::spawning::Script;
    let heights = |ground| {
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground,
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
    };
    let here = crate::iso::ground(30.5, 30.5);
    let target = crate::iso::ground(36.5, 30.5);
    let radius = (target - here).xz().length().round();
    let place = summon_place(
        (here, target),
        None,
        &heights(0x40),
        &mut Script::new(vec![90]),
    );
    let place = place.unwrap_or(target);
    assert!(
        ((place - here).xz().length() - radius).abs() < 1.5,
        "{place}"
    );
    assert!((place - target).xz().length() > 1.0, "{place}");
    let walled = heights(0x41);
    assert_eq!(
        summon_place((here, target), None, &walled, &mut Script::new(vec![90])),
        None
    );
}

#[test]
fn demon_fire_50_and_fan_of_flames_71_do_not_act_when_their_target_is_gone() {
    // docs/re/arts.md, "The creatures' own spells" (#5406): spells 50 and 71 act only while their
    // order's target is still in the world.
    let spell = |id: u16| opensacred_data::tables::Spell {
        id,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 1,
        regeneration: [0; 2],
        effects: [[0; 2]; 13],
        values: [[10, 0]; 3],
        caps: [0; 3],
        element: 1,
        classes: 0,
        flags: 0,
    };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(crate::arts::HeroArts {
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: vec![spell(casts::DEMON_FIRE), spell(casts::FAN_OF_FLAMES)],
                weapon_arts: Vec::new(),
            }),
            ..default()
        })
        .insert_resource(Heights::row(&[0x40; 8]))
        .init_resource::<Assets<AnimationClip>>()
        .init_resource::<crate::fight::Rules>()
        .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .add_message::<crate::bolts::Launch>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::spits::Spat>()
        .add_message::<crate::fx::SmallFire>()
        .add_systems(Update, act);
    let here = crate::iso::ground(2.5, 0.5);
    let point = crate::iso::ground(5.5, 0.5);
    let gone = app.world_mut().spawn_empty().id();
    app.world_mut().despawn(gone);
    let spawn_caster = |world: &mut World, spell_id: u16, creature: u32, target: Entity| {
        world
            .spawn((
                Casting::new(spell_id, 0, target, point),
                ClipActs,
                Transform::from_translation(here),
                Mind::new(here, 0, (true, false), None, [70.0, 180.0], (creature, 10)),
                InTheWay::of(2, 0, None),
            ))
            .id()
    };
    // With the target despawned before the act, neither 50 nor 71 spawns its objects or fires.
    spawn_caster(app.world_mut(), casts::DEMON_FIRE, 134, gone);
    spawn_caster(app.world_mut(), casts::FAN_OF_FLAMES, 140, gone);
    app.update();
    let world = app.world_mut();
    assert_eq!(world.query::<&HomingFire>().iter(world).count(), 0);
    assert_eq!(world.query::<&Flame>().iter(world).count(), 0);
    assert!(
        world
            .resource_mut::<Messages<crate::fx::SmallFire>>()
            .drain()
            .next()
            .is_none()
    );
    // With a living target present in the world, both act normally; 71 plays 2095 and 2064 at its
    // caster.
    let target = world.spawn(GlobalTransform::from_translation(point)).id();
    spawn_caster(world, casts::DEMON_FIRE, 134, target);
    let fan_caster = spawn_caster(world, casts::FAN_OF_FLAMES, 140, target);
    app.update();
    let world = app.world_mut();
    assert_eq!(world.query::<&HomingFire>().iter(world).count(), 1);
    assert!(world.query::<&Flame>().iter(world).count() > 0);
    let fan_sounds: Vec<u32> = world
        .resource_mut::<Messages<crate::sfx::Play>>()
        .drain()
        .filter(|play| play.at == Some(fan_caster))
        .filter_map(|play| match play.sound {
            crate::sfx::Of::Id(id) => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(fan_sounds, vec![2095, 2064]);
}

#[test]
fn a_goblin_mages_ball_breaks_at_a_cell_that_may_not_be_passed() {
    // docs/re/arts.md, "The creatures' own spells" (#5419): cell 2 is blocked (neither walkable
    // nor kind 2), so the ball breaks in flight without landing, striking, or summoning.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Heights::row(&[0x40, 0x40, 0x41, 0x40, 0x40]))
        .init_resource::<Struck>()
        .add_message::<crate::fight::Hit>()
        .add_systems(Update, (throw, collect).chain());
    let from = crate::iso::ground(0.5, 0.5);
    let to = crate::iso::ground(4.5, 0.5);
    let caster = app
        .world_mut()
        .spawn((
            GlobalTransform::from_translation(from),
            Mind::new(from, 0x1, (false, false), None, [10.0, 20.0], (127, 10)),
        ))
        .id();
    let ball = app
        .world_mut()
        .spawn((
            Ball {
                caster,
                from,
                to,
                flown: 0.49,
                damages: [10.0; 4],
                level: None,
            },
            Transform::from_translation(from),
        ))
        .id();
    // Advance one fixed delta so `flown` reaches ~0.50, right over blocked cell 2.
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(0.01));
    app.update();
    assert!(app.world().get_entity(ball).is_err());
    assert!(app.world().resource::<Struck>().0.is_empty());
    let summons = app
        .world_mut()
        .query::<&Summoning>()
        .iter(app.world())
        .count();
    assert_eq!(summons, 0);
}

#[test]
fn goblin_mage_ball_plays_wurfcast_at_unity_rate_factor() {
    let spell = opensacred_data::tables::Spell {
        id: BALL,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 1,
        regeneration: [0; 2],
        effects: [[0; 2]; 13],
        values: [[10, 0]; 3],
        caps: [0; 3],
        element: 1,
        classes: 0,
        flags: 0,
    };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(crate::arts::HeroArts {
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: vec![spell],
                weapon_arts: Vec::new(),
            }),
            ..default()
        })
        .insert_resource(Heights::row(&[0x40; 8]))
        .init_resource::<Assets<AnimationClip>>()
        .init_resource::<crate::fight::Rules>()
        .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .add_message::<crate::bolts::Launch>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::spits::Spat>()
        .add_message::<crate::fx::SmallFire>()
        .add_systems(Update, act);
    let here = crate::iso::ground(1.5, 0.5);
    let point = crate::iso::ground(4.5, 0.5);
    let target = app
        .world_mut()
        .spawn(GlobalTransform::from_translation(point))
        .id();
    let caster = app
        .world_mut()
        .spawn((
            Casting::new(BALL, 0, target, point),
            ClipActs,
            Transform::from_translation(here),
            Mind::new(here, 0, (true, false), None, [70.0, 180.0], (127, 10)),
            InTheWay::of(2, 0, None),
        ))
        .id();
    app.update();
    let plays: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<crate::sfx::Play>>()
        .drain()
        .collect();
    assert_eq!(plays.len(), 1);
    assert_eq!(plays[0].sound, crate::sfx::Of::Id(balls::BALL_SOUND));
    assert_eq!(plays[0].at, Some(caster));
    assert_eq!(plays[0].rate, (0.5, crate::sfx::Roll::None));
}

#[test]
fn medium_spider_shot_omits_sera_plasmashot_start_sound() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Heights::row(&[0x40; 8]))
        .init_resource::<Assets<AnimationClip>>()
        .init_resource::<crate::fight::Rules>()
        .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .add_message::<crate::bolts::Launch>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::spits::Spat>()
        .add_message::<crate::fx::SmallFire>()
        .add_systems(Update, act);
    let here = crate::iso::ground(1.5, 0.5);
    let point = crate::iso::ground(4.5, 0.5);
    let target = app
        .world_mut()
        .spawn(GlobalTransform::from_translation(point))
        .id();
    let mut spider_sounds = Vec::new();
    for seed in 0..8 {
        app.world_mut()
            .insert_resource(crate::spells::Dice(crate::seed::dice(seed)));
        app.world_mut().spawn((
            Casting::new(casts::SPIDER_SHOT, 0, target, point),
            ClipActs,
            Transform::from_translation(here),
            Mind::new(here, 0, (true, false), None, [70.0, 180.0], (75, 10)),
            InTheWay::of(2, 0, None),
        ));
        app.update();
        let launches: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<crate::bolts::Launch>>()
            .drain()
            .collect();
        assert_eq!(launches.len(), 1);
        assert_eq!(launches[0].course.sounds.start, None);
        for play in app
            .world_mut()
            .resource_mut::<Messages<crate::sfx::Play>>()
            .drain()
        {
            assert_ne!(play.sound, crate::sfx::Of::Id(2072));
            spider_sounds.push(play.sound);
        }
    }
    assert!(
        !spider_sounds.is_empty()
            && spider_sounds
                .iter()
                .all(|s| matches!(s, crate::sfx::Of::Id(1242 | 1243 | 1248 | 1249))),
        "{spider_sounds:?}"
    );
}

#[test]
fn creature_casts_play_cast_and_act_sounds_without_doubling_fan_or_demon_fire() {
    // 1. Cast sounds (`0x51E110`): spell 5 at caster, spell 7 (HEAL) at target, pseudo-spell none.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(crate::fight::Rules::default())
        .add_message::<crate::cast_sights::CreatureCast>()
        .add_message::<crate::events::Made>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::voices::Speak>()
        .add_systems(Update, begin);
    let target = app.world_mut().spawn_empty().id();
    let mind = || Mind::new(Vec3::ZERO, 1, (true, false), None, [10.0, 20.0], (48, 10));
    let fireball = app
        .world_mut()
        .spawn((
            Casting::new(spells::FIREBALL, 0, target, Vec3::ZERO),
            mind(),
        ))
        .id();
    let _heal = app
        .world_mut()
        .spawn((Casting::new(casts::HEAL, 0, target, Vec3::ZERO), mind()))
        .id();
    let _spider = app
        .world_mut()
        .spawn((
            Casting::new(casts::SPIDER_SHOT, 0, target, Vec3::ZERO),
            mind(),
        ))
        .id();
    app.update();
    let played: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<crate::sfx::Play>>()
        .drain()
        .map(|p| (p.sound, p.at, p.rate))
        .collect();
    assert_eq!(played.len(), 2);
    assert!(played.contains(&(
        crate::sfx::Of::Id(2000),
        Some(fireball),
        (0.5, crate::sfx::Roll::None)
    )));
    assert!(played.contains(&(
        crate::sfx::Of::Id(2086),
        Some(target),
        (0.5, crate::sfx::Roll::None)
    )));

    // 2. Act sounds (`0x522480`): spell 13 plays 2041 once; spell 71 plays 2095+2064 once (not
    // doubled); spell 50 plays 2084 once at (0.49, Roll::Share(0.02)) (not doubled).
    let spell_record = |id: u16| opensacred_data::tables::Spell {
        id,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 1,
        regeneration: [0; 2],
        effects: [[0; 2]; 13],
        values: [[10, 0]; 3],
        caps: [0; 3],
        element: 1,
        classes: 0,
        flags: 0,
    };
    let tables = std::sync::Arc::new(opensacred_data::tables::Arts {
        spells: vec![
            spell_record(spells::LIGHTNING),
            spell_record(casts::FAN_OF_FLAMES),
            spell_record(casts::DEMON_FIRE),
        ],
        weapon_arts: Vec::new(),
    });
    let mut act_app = App::new();
    act_app
        .add_plugins(MinimalPlugins)
        .insert_resource(Heights::row(&[0x40; 8]))
        .init_resource::<Assets<AnimationClip>>()
        .init_resource::<crate::fight::Rules>()
        .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
        .insert_resource(crate::arts::HeroArts {
            tables,
            ..default()
        })
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .add_message::<crate::bolts::Launch>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::spits::Spat>()
        .add_message::<crate::fx::SmallFire>()
        .add_systems(Update, act);
    let here = crate::iso::ground(1.5, 0.5);
    let point = crate::iso::ground(4.5, 0.5);
    let victim = act_app
        .world_mut()
        .spawn(GlobalTransform::from_translation(point))
        .id();
    let spawn_act = |app: &mut App, spell: u16, creature: u32| -> Entity {
        app.world_mut()
            .spawn((
                Casting::new(spell, 0, victim, point),
                ClipActs,
                Transform::from_translation(here),
                Mind::new(here, 0, (true, false), None, [70.0, 180.0], (creature, 10)),
                InTheWay::of(2, 0, None),
            ))
            .id()
    };
    let mummy = spawn_act(&mut act_app, spells::LIGHTNING, 66);
    let prince = spawn_act(&mut act_app, casts::FAN_OF_FLAMES, 367);
    let demon = spawn_act(&mut act_app, casts::DEMON_FIRE, 53);
    act_app.update();
    let act_played: Vec<_> = act_app
        .world_mut()
        .resource_mut::<Messages<crate::sfx::Play>>()
        .drain()
        .map(|p| (p.sound, p.at, p.rate))
        .collect();
    assert_eq!(act_played.len(), 4, "{act_played:?}");
    assert!(act_played.contains(&(
        crate::sfx::Of::Id(2041),
        Some(mummy),
        (0.5, crate::sfx::Roll::None)
    )));
    assert!(act_played.contains(&(
        crate::sfx::Of::Id(2095),
        Some(prince),
        (0.5, crate::sfx::Roll::None)
    )));
    assert!(act_played.contains(&(
        crate::sfx::Of::Id(2064),
        Some(prince),
        (0.5, crate::sfx::Roll::None)
    )));
    assert!(act_played.contains(&(
        crate::sfx::Of::Id(2084),
        Some(demon),
        (0.49, crate::sfx::Roll::Share(0.02))
    )));
}

#[test]
fn creature_cast_emits_cast_voice_and_holy_shield_attaches_loop() {
    // 1. `begin` emits `voices::Speak { group: CAST }` (`0x51D438`).
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(crate::fight::Rules::default())
        .add_message::<crate::cast_sights::CreatureCast>()
        .add_message::<crate::events::Made>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::voices::Speak>()
        .add_systems(Update, begin);
    let caster = app
        .world_mut()
        .spawn((
            Casting::new(spells::FIREBALL, 0, Entity::PLACEHOLDER, Vec3::ZERO),
            Mind::new(Vec3::ZERO, 1, (true, false), None, [10.0, 20.0], (53, 10)),
        ))
        .id();
    app.update();
    let spoke: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<crate::voices::Speak>>()
        .drain()
        .map(|s| (s.speaker, s.group))
        .collect();
    assert_eq!(spoke, vec![(caster, crate::voices::CAST)]);

    // 2. Creature-cast holy shield attaches `Hum(2040)` + `Fades(seconds)` (`0x785DE0`).
    let mut shield_record = opensacred_data::tables::Spell {
        id: spells::HOLY_SHIELD,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 1,
        regeneration: [0; 2],
        effects: [[0; 2]; 13],
        values: [[15, 0], [0, 0], [0, 0]],
        caps: [0; 3],
        element: 1,
        classes: 0,
        flags: 0,
    };
    shield_record.values[1] = [100, 0];
    let tables = std::sync::Arc::new(opensacred_data::tables::Arts {
        spells: vec![shield_record],
        weapon_arts: Vec::new(),
    });
    let mut act_app = App::new();
    act_app
        .add_plugins(MinimalPlugins)
        .insert_resource(Heights::row(&[0x40; 8]))
        .init_resource::<Assets<AnimationClip>>()
        .init_resource::<crate::fight::Rules>()
        .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
        .insert_resource(crate::arts::HeroArts {
            tables,
            ..default()
        })
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .add_message::<crate::bolts::Launch>()
        .add_message::<crate::fight::Hit>()
        .add_message::<crate::spits::Spat>()
        .add_message::<crate::fx::SmallFire>()
        .add_systems(Update, act);
    let here = crate::iso::ground(1.5, 0.5);
    let cleric = act_app
        .world_mut()
        .spawn((
            Casting::new(spells::HOLY_SHIELD, 0, Entity::PLACEHOLDER, here),
            ClipActs,
            Transform::from_translation(here),
            Mind::new(here, 0, (true, false), None, [70.0, 180.0], (250, 10)),
            InTheWay::of(2, 0, None),
        ))
        .id();
    act_app.update();
    let hums: Vec<(u32, f32)> = act_app
        .world_mut()
        .query::<(&ChildOf, &crate::hums::Hum, &crate::spells::Fades)>()
        .iter(act_app.world())
        .filter(|(parent, ..)| parent.parent() == cleric)
        .map(|(_, hum, fades)| (hum.0, fades.0))
        .collect();
    assert_eq!(hums, vec![(2040, 15.0)]);
}

#[test]
fn stone_hold_refuses_big_creature_types() {
    let run = |big_target: bool, self_target: bool| -> bool {
        let stone_record = opensacred_data::tables::Spell {
            id: spells::STONE,
            name: 0,
            description: 0,
            short_description: 0,
            icon: String::new(),
            sprites: [0; 3],
            launch: 1,
            regeneration: [0; 2],
            effects: [[0; 2]; 13],
            values: [[3, 0], [0, 0], [0, 0]],
            caps: [0; 3],
            element: 0,
            classes: 0,
            flags: 0,
        };
        let tables = std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: vec![stone_record],
            weapon_arts: Vec::new(),
        });
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Heights::row(&[0x40; 8]))
            .init_resource::<Assets<AnimationClip>>()
            .init_resource::<crate::fight::Rules>()
            .insert_resource(crate::spells::Dice(crate::seed::dice(0)))
            .insert_resource(crate::arts::HeroArts {
                tables,
                ..default()
            })
            .add_message::<crate::sfx::Play>()
            .add_message::<crate::sfx::PlayAt>()
            .add_message::<crate::bolts::Launch>()
            .add_message::<crate::fight::Hit>()
            .add_message::<crate::spits::Spat>()
            .add_message::<crate::fx::SmallFire>()
            .add_systems(Update, act);
        let here = crate::iso::ground(1.5, 0.5);
        let mut caster_mind = Mind::new(here, 0, (true, false), None, [70.0, 180.0], (250, 10));
        if self_target {
            caster_mind.big = big_target;
        }
        let target = if self_target {
            Entity::PLACEHOLDER
        } else {
            let mut target_mind = Mind::new(here, 0, (true, false), None, [70.0, 180.0], (250, 10));
            target_mind.big = big_target;
            app.world_mut()
                .spawn((
                    Transform::from_translation(here),
                    target_mind,
                    crate::effects::Effects::default(),
                ))
                .id()
        };
        let caster = app
            .world_mut()
            .spawn((
                ClipActs,
                Transform::from_translation(here),
                caster_mind,
                InTheWay::of(2, 0, None),
                crate::effects::Effects::default(),
            ))
            .id();
        let aimed = if self_target { caster } else { target };
        app.world_mut()
            .entity_mut(caster)
            .insert(Casting::new(spells::STONE, 0, aimed, here));
        app.update();
        app.world()
            .get::<crate::effects::Effects>(aimed)
            .is_some_and(|effects| effects.holds_any(&[spells::STONE]))
    };

    assert!(!run(true, false), "big target must not be stoned");
    assert!(!run(true, true), "big self-target must not be stoned");
    assert!(run(false, false), "non-big target must be stoned");
    assert!(run(false, true), "non-big self-target must be stoned");
}
