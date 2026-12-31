use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use opensacred_rules::ways;

use super::*;

#[derive(Resource, Default)]
struct Struck(Vec<Entity>);

fn collect(mut hits: MessageReader<fight::Hit>, mut struck: ResMut<Struck>) {
    struck.0.extend(hits.read().map(|hit| hit.target));
}

/// The ground of sector (0, 0) walked on, but for the cells of the column `wall` where one is.
fn ground(wall: Option<i32>) -> crate::terrain::Heights {
    ground_by(|x, _| Some(x) == wall)
}

/// One sector of flat ground whose cells that `closed` takes may not be walked on.
fn ground_by(closed: impl Fn(i32, i32) -> bool) -> crate::terrain::Heights {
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
            let x = i32::try_from(k % SIDE).unwrap_or(0);
            let y = i32::try_from(k / SIDE).unwrap_or(0);
            cell(if closed(x, y) { 0x41 } else { 0x40 })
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

/// An app that runs the chain lightnings on `heights`, collecting their strikes.
fn chains(heights: crate::terrain::Heights) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .insert_resource(heights)
        .init_resource::<Struck>()
        .add_message::<fight::Hit>()
        .add_systems(Update, (chain, collect).chain());
    app
}

#[test]
fn a_hell_disk_heads_round_a_fence_by_its_way() {
    // A fence along the column 5 from the row 0 to the row 8, open beyond.
    let fence = |x: i32, y: i32| x == 5 && (0..=8).contains(&y);
    let passes = |(x, y): crate::paths::Cell| !fence(x, y);
    let at = |x: f32, y: f32, height: f32| {
        Vec3::new(
            (x + 0.5) * crate::iso::CELL,
            height,
            (y + 0.5) * crate::iso::CELL,
        )
    };
    // A clear line: the aim itself.
    let (open, beyond) = (at(3.0, 10.0, 50.0), at(7.0, 10.0, 100.0));
    assert_eq!(disk_way(open, beyond, passes), Some(beyond));
    // Across the fence: the farthest cell of its way round by the opening that it reaches in
    // a straight line, at the aim's height.
    let (from, aim) = (at(3.0, 4.0, 50.0), at(7.0, 4.0, 100.0));
    let point = disk_way(from, aim, passes).expect("a way round");
    assert_eq!(point.y, 100.0);
    let cell = crate::paths::cell_of(point.x, point.z);
    assert!(cell.0 < 5 && cell.1 > 4, "{cell:?}");
    assert!(crate::paths::clear(from.xz(), point.xz(), passes));
    // Closed along the whole window: no way.
    assert_eq!(disk_way(from, aim, |(x, _)| x != 5), None);
    // Flown by its way, it comes round to its aim within three seconds, where the line
    // straight at it beat against the fence.
    let heights = ground_by(fence);
    let fly = |by_way: bool| {
        let mut transform = Transform::from_translation(from);
        let mut heading = Vec3::Y;
        for _ in 0..180 {
            let toward = if by_way {
                disk_way(transform.translation, aim, |cell| {
                    heights.passes(cell, None)
                })
                .unwrap_or(aim)
            } else {
                aim
            };
            heading = hell_disk(
                &mut transform,
                heading,
                (toward, false),
                (spells::DISK_SPEED, 1.0 / 60.0),
                None,
                &heights,
            );
        }
        (transform.translation.xz() - aim.xz()).length()
    };
    assert!(fly(true) < crate::iso::CELL, "{}", fly(true));
    assert!(fly(false) > 2.0 * crate::iso::CELL, "{}", fly(false));
}

#[test]
fn a_purgatory_is_quenched_at_a_cell_that_it_may_not_pass() {
    #[derive(Resource, Default)]
    struct Seen(Vec<Entity>);
    fn seen(mut quenched: MessageReader<crate::purgatories::Quenched>, mut seen: ResMut<Seen>) {
        seen.0.extend(quenched.read().map(|quenched| quenched.0));
    }
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(ground(Some(3)))
        .init_resource::<Seen>()
        .add_message::<crate::purgatories::Quenched>()
        .add_systems(Update, (quench, seen).chain());
    let disk = |flight, left| Disk {
        caster: Entity::PLACEHOLDER,
        target: None,
        last: None,
        damages: [1.0; 4],
        level: None,
        left,
        cooldown: 0.0,
        speed: spells::PURGATORY_SPEED,
        reach: spells::DISK_REACH,
        all: true,
        flight,
    };
    let at = |cell: f32| Transform::from_xyz((cell + 0.5) * crate::iso::CELL, 0.0, 30.0);
    let walled = app
        .world_mut()
        .spawn((disk(Flight::Homes, 5.0), at(3.0)))
        .id();
    let open = app
        .world_mut()
        .spawn((disk(Flight::Homes, 5.0), at(2.0)))
        .id();
    // A hell disk flies over it; one whose time ran out goes by its own system.
    let hell = app
        .world_mut()
        .spawn((disk(Flight::HellDisk { heading: Vec3::Y }, 5.0), at(3.0)))
        .id();
    let over = app
        .world_mut()
        .spawn((disk(Flight::Homes, 0.0), at(3.0)))
        .id();
    app.update();
    assert_eq!(app.world().resource::<Seen>().0, vec![walled]);
    let world = app.world();
    assert!(world.get_entity(walled).is_err());
    assert!(
        [open, hell, over]
            .iter()
            .all(|e| world.get_entity(*e).is_ok())
    );
}

#[test]
fn a_heros_chain_lightning_ends_at_a_cell_that_may_not_be_passed() {
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let way = InTheWay {
        stands: ways::InTheWay {
            stops: true,
            hostile: true,
            creature: true,
        },
        level: None,
    };
    let goblin = || ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [10.0, 20.0], (1, 10));
    let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
    let chain = |caster, first| Chain {
        caster,
        last: caster,
        first: Some(first),
        left: 2,
        damages: [1.0; 4],
        level: None,
        leaps: 0.0,
        impact: None,
    };
    // The Mage, a goblin 100 before her and another 300 off, with or without a wall of the
    // cells of the column 3 between them: with none, her chain strikes the far one and leaps
    // to the near one; with it, her first strike at the far one stops at the wall, none
    // struck, and from the near one her leap to the far one stops there too.
    for (wall, near_first, struck) in [
        (None, false, vec![1, 0]),
        (Some(3), false, vec![]),
        (Some(3), true, vec![0]),
    ] {
        let mut app = chains(ground(wall));
        let hero = app
            .world_mut()
            .spawn((at(0.0), crate::hero::Body::standing(), health))
            .id();
        let goblins =
            [100.0, 300.0].map(|x| app.world_mut().spawn((at(x), goblin(), way, health)).id());
        let first = goblins[if near_first { 0 } else { 1 }];
        app.world_mut().spawn(chain(hero, first));
        for _ in 0..20 {
            app.update();
        }
        let expected: Vec<Entity> = struck.iter().map(|&k| goblins[k]).collect();
        assert_eq!(app.world().resource::<Struck>().0, expected, "{wall:?}");
        assert!(
            app.world_mut()
                .query::<&Chain>()
                .iter(app.world())
                .next()
                .is_none()
        );
    }
}

#[test]
fn a_chain_lightnings_bolts_end_at_their_targets_necks_and_leap_on_from_the_last_impact() {
    // docs/re/effects.md, "The chain lightning": the first bolt from the caster's left hand, else
    // over her place; each to its target's neck, else its root, else its place, not lifted; a
    // leap's from where the last bolt ended, its target since moved away.
    let mut app = chains(ground(None));
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let way = InTheWay {
        stands: ways::InTheWay {
            stops: true,
            hostile: true,
            creature: true,
        },
        level: None,
    };
    let goblin = || ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [10.0, 20.0], (1, 10));
    let at = |x: f32, y: f32| GlobalTransform::from_translation(Vec3::new(x, y, 0.0));
    let hero = app
        .world_mut()
        .spawn((at(0.0, 0.0), crate::hero::Body::standing(), health))
        .id();
    let near = app
        .world_mut()
        .spawn((at(100.0, 0.0), goblin(), way, health))
        .id();
    let neck = app
        .world_mut()
        .spawn((
            Name::new(crate::making::NECK),
            at(100.0, 60.0),
            ChildOf(near),
        ))
        .id();
    let far = app
        .world_mut()
        .spawn((at(300.0, 0.0), goblin(), way, health))
        .id();
    app.world_mut().spawn(Chain {
        caster: hero,
        last: hero,
        first: Some(near),
        left: 2,
        damages: [1.0; 4],
        level: None,
        leaps: 0.0,
        impact: None,
    });
    let bolts = |app: &mut App| {
        app.world_mut()
            .query::<&crate::chain_bolts::Unmade>()
            .iter(app.world())
            .map(|bolt| (bolt.from, bolt.to))
            .collect::<Vec<_>>()
    };
    app.update();
    assert_eq!(
        bolts(&mut app),
        [(Vec3::new(0.0, 80.0, 0.0), Vec3::new(100.0, 60.0, 0.0))]
    );
    // The near one moves on before the leap.
    *app.world_mut().get_mut::<GlobalTransform>(near).unwrap() = at(150.0, 0.0);
    *app.world_mut().get_mut::<GlobalTransform>(neck).unwrap() = at(150.0, 60.0);
    for _ in 0..10 {
        app.update();
    }
    let mut made = bolts(&mut app);
    made.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    assert_eq!(
        made,
        [
            (Vec3::new(0.0, 80.0, 0.0), Vec3::new(100.0, 60.0, 0.0)),
            (Vec3::new(100.0, 60.0, 0.0), Vec3::new(300.0, 0.0, 0.0)),
        ]
    );
    assert_eq!(app.world().resource::<Struck>().0, vec![near, far]);
}

#[test]
fn a_creatures_chain_lightning_leaps_between_the_hero_and_her_follower() {
    let mut app = chains(ground(None));
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let way = InTheWay {
        stands: ways::InTheWay {
            stops: true,
            hostile: false,
            creature: true,
        },
        level: None,
    };
    let mind = |creature, side| {
        let mut mind = ai::Mind::new(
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
    // The god's child, of the monsters' side, beside the hero and a follower of hers of the
    // townsfolk's; another monster beside her, which its chain leaves alone.
    let caster = app
        .world_mut()
        .spawn((at(150.0), mind(145, 2), way, health))
        .id();
    let hero = app
        .world_mut()
        .spawn((at(0.0), crate::hero::Body::standing(), health))
        .id();
    let follower = app
        .world_mut()
        .spawn((at(100.0), mind(679, 3), way, health))
        .id();
    app.world_mut()
        .spawn((at(-50.0), mind(145, 2), way, health));
    // Its first strike on the hero, four to leap after.
    app.world_mut().spawn(Chain {
        caster,
        last: caster,
        first: Some(hero),
        left: 5,
        damages: [1.0; 4],
        level: None,
        leaps: 0.0,
        impact: None,
    });
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<Struck>().0,
        vec![hero, follower, hero, follower, hero]
    );
    // Its caster gone, a chain ends.
    app.world_mut().resource_mut::<Struck>().0.clear();
    app.world_mut().entity_mut(caster).despawn();
    app.world_mut().spawn(Chain {
        caster,
        last: hero,
        first: None,
        left: 4,
        damages: [1.0; 4],
        level: None,
        leaps: 0.0,
        impact: None,
    });
    app.update();
    app.update();
    assert!(app.world().resource::<Struck>().0.is_empty());
}

#[test]
fn a_chain_lightning_ends_as_its_last_strike_lies_outside_the_3_by_3_about_the_hero() {
    // docs/re/spawning.md, "The sectors' functions": its segments 799 and 872, of no system
    // flags, go as their sector leaves the 3 × 3, and its leaps with them.
    let mut app = chains(ground(None));
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let way = InTheWay {
        stands: ways::InTheWay {
            stops: true,
            hostile: true,
            creature: true,
        },
        level: None,
    };
    let foe = |app: &mut App, x: f32| {
        let mind = ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (true, false),
            None,
            [10.0, 20.0],
            (145, 10),
        );
        app.world_mut()
            .spawn((
                GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0)),
                mind,
                way,
                health,
            ))
            .id()
    };
    let hero = app
        .world_mut()
        .spawn((
            GlobalTransform::default(),
            crate::hero::Body::standing(),
            health,
        ))
        .id();
    // Two sectors along and a half: its last strike and the foe beside it outside the 3 × 3.
    let sector = crate::iso::CELL * f32::from(u16::try_from(opensacred_data::world::SIDE).unwrap());
    let (far, beside) = (
        foe(&mut app, 2.5 * sector),
        foe(&mut app, 2.5 * sector + 100.0),
    );
    let chain = app
        .world_mut()
        .spawn(Chain {
            caster: hero,
            last: far,
            first: None,
            left: 3,
            damages: [1.0; 4],
            level: None,
            leaps: 0.0,
            impact: None,
        })
        .id();
    app.update();
    assert!(app.world().get_entity(chain).is_err());
    assert!(app.world().resource::<Struck>().0.is_empty());
    // Within the 3 × 3 it leaps on.
    let (near, next) = (
        foe(&mut app, 0.5 * sector),
        foe(&mut app, 0.5 * sector + 100.0),
    );
    app.world_mut().spawn(Chain {
        caster: hero,
        last: near,
        first: None,
        left: 3,
        damages: [1.0; 4],
        level: None,
        leaps: 0.0,
        impact: None,
    });
    for _ in 0..10 {
        app.update();
    }
    let struck = &app.world().resource::<Struck>().0;
    assert!(
        struck.contains(&next) && !struck.contains(&beside),
        "{struck:?}"
    );
}

#[test]
fn the_tentacles_kill_bursts_an_undead_that_would_rise_and_one_tentacle_rises_a_kill() {
    // docs/re/fight.md, "The kill under the tentacles": the kill bursts its victim whatever its
    // class (`0x53382F`), one that rises too, though the hero's kill makes none rise there
    // (`undead::Fate::last_under_tentacles`); a skeleton warrior's body of its new type is the
    // kill's own, raising no second tentacle; a body that a dialogue holds is not destroyed.
    let tentacles = opensacred_data::tables::Spell {
        id: opensacred_rules::spells::TENTACLES,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 5,
        regeneration: [10, 2],
        effects: [[0, 0]; 13],
        values: [[44, 1], [10, 0], [0, 0]],
        caps: [0; 3],
        element: 0,
        classes: 0x100,
        flags: 0,
    };
    let mut world = World::new();
    world.insert_resource(crate::arts::HeroArts {
        tables: std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: vec![tentacles],
            weapon_arts: Vec::new(),
        }),
        ..default()
    });
    world.init_resource::<Messages<crate::sfx::PlayAt>>();
    world.add_observer(killed);
    let mut effects = Effects::default();
    effects.add(
        Effect {
            id: opensacred_rules::spells::TENTACLED,
            whole: 2,
            value: 0.0,
            art: u32::from(opensacred_rules::spells::TENTACLES),
            level: 0,
        },
        30.0,
    );
    world.spawn((Body::standing(), effects));
    let rising = || {
        let mut dies = Dies::default();
        dies.rises = true;
        dies
    };
    let undead = world.spawn(GlobalTransform::default()).id();
    world.entity_mut(undead).insert(rising());
    world.flush();
    let changed = world.spawn(GlobalTransform::default()).id();
    world
        .entity_mut(changed)
        .insert((rising(), crate::undead::Rises::of(Some(113))));
    let talker = world
        .spawn((
            GlobalTransform::default(),
            crate::npcs::Talk("a dialogue".into()),
        ))
        .id();
    world.entity_mut(talker).insert(Dies::default());
    world.flush();
    let bursts = |world: &World, entity| world.get::<crate::undead::Bursts>(entity).is_some();
    assert!(bursts(&world, undead) && bursts(&world, talker));
    assert!(!bursts(&world, changed));
    let raised = world.query::<&Tentacle>().iter(&world).count();
    assert_eq!(raised, 2, "the undead's and the talker's");
}

/// A hero of the creature type `kind` wearing what gives the creature's flags `flags`, with
/// the spring's record (its effect 11 of `95 + 5·L`, its seconds `70 + 2·L`).
fn spring_world(kind: u32, flags: u32) -> (World, Entity) {
    let mut spring = opensacred_data::tables::Spell {
        id: SPRING,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 5,
        regeneration: [10, 2],
        effects: [[0, 0]; 13],
        values: [[0, 0]; 3],
        caps: [0; 3],
        element: 0,
        classes: 4,
        flags: 0,
    };
    spring.effects[11] = [95, 5];
    spring.values[0] = [70, 2];
    let mut world = World::new();
    world.insert_resource(crate::arts::HeroArts {
        kind,
        tables: std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: vec![spring],
            weapon_arts: Vec::new(),
        }),
        ..default()
    });
    world.init_resource::<fight::Experience>();
    let holding = fight::Holding(opensacred_rules::fight::Holds {
        sets: opensacred_rules::set_bonuses::Stats {
            creature_flags: flags,
            ..default()
        },
        ..default()
    });
    let hero = world.spawn((Body::standing(), holding)).id();
    (world, hero)
}

/// The loops held by the hero's children, by their sounds.
fn hums_at(world: &mut World, hero: Entity) -> Vec<u32> {
    world
        .query::<(&crate::hums::Hum, &ChildOf)>()
        .iter(world)
        .filter(|(_, parent)| parent.parent() == hero)
        .map(|(hum, _)| hum.0)
        .collect()
}

fn springs(world: &World, hero: Entity) -> Vec<(u32, u32, f32, f32)> {
    world.get::<Effects>(hero).map_or_else(Vec::new, |effects| {
        effects
            .timed()
            .iter()
            .map(|timed| {
                (
                    timed.effect.id,
                    timed.effect.art,
                    timed.effect.value,
                    timed.left,
                )
            })
            .collect()
    })
}

#[test]
fn set_32_keeps_the_mages_spring_going_until_a_piece_is_taken_off() {
    use bevy::ecs::system::RunSystemOnce;
    use opensacred_rules::set_bonuses::SPRING_FLAG;
    let (mut world, hero) = spring_world(3, SPRING_FLAG);
    world.run_system_once(set_spring).unwrap();
    // The marker for a second and the spring at level 1 (unlearnt clamped to 1..=100), held at 10 s.
    assert_eq!(
        springs(&world, hero),
        [(40, 31, 0.0, 1.0), (11, 31, 1.0, 10.0)]
    );
    assert!(world.get::<SpringKept>(hero).is_some());
    // Its sight's loop at the hero (docs/re/sound.md, "Spells and arts").
    assert_eq!(hums_at(&mut world, hero), [2028]);
    // Held at every frame, given no second time.
    let mut effects = world.get_mut::<Effects>(hero).unwrap();
    effects.hold_last(40, 31, 0.2);
    effects.hold_last(11, 31, 3.0);
    world.run_system_once(set_spring).unwrap();
    assert_eq!(
        springs(&world, hero),
        [(40, 31, 0.0, 1.0), (11, 31, 1.0, 10.0)]
    );
    assert_eq!(hums_at(&mut world, hero), [2028]);
    // A piece taken off ends the marker, the spring and the loop at once.
    world
        .get_mut::<fight::Holding>(hero)
        .unwrap()
        .0
        .sets
        .creature_flags = 0;
    world.run_system_once(set_spring).unwrap();
    assert_eq!(springs(&world, hero), []);
    assert!(world.get::<SpringKept>(hero).is_none());
    assert!(hums_at(&mut world, hero).is_empty());
}

#[test]
fn set_32_caps_the_mages_spring_at_level_100() {
    use bevy::ecs::system::RunSystemOnce;
    use opensacred_rules::arts::{Context, Shortening, Table};
    use opensacred_rules::set_bonuses::SPRING_FLAG;
    let (mut world, hero) = spring_world(3, SPRING_FLAG);
    // Teach spell 31 at base 120 (`95 + 5*100 = 595` -> `5.95`, not `6.95`).
    let shortening = Shortening::default();
    let mut hero_arts = world.resource_mut::<crate::arts::HeroArts>();
    let tables = hero_arts.tables.clone();
    hero_arts.arts.teach(
        Table::Spells,
        SPRING,
        120,
        &Context {
            tables: &tables,
            kind: 3,
            skills: &[],
            shortening: &shortening,
        },
    );
    world.run_system_once(set_spring).unwrap();
    assert_eq!(
        springs(&world, hero),
        [(40, 31, 0.0, 1.0), (11, 31, 5.95, 10.0)]
    );
}

#[test]
fn set_32_keeps_a_cast_spring_going_rather_than_doubling_it() {
    use bevy::ecs::system::RunSystemOnce;
    use opensacred_rules::set_bonuses::SPRING_FLAG;
    let (mut world, hero) = spring_world(3, SPRING_FLAG);
    let mut cast = Effects::default();
    cast.add(
        Effect {
            art: 31,
            ..Effect::new(11, 1.2)
        },
        80.0,
    );
    world.entity_mut(hero).insert(cast);
    world.run_system_once(set_spring).unwrap();
    // The cast's held at 10 s for the set, no second spring beside it (#3723).
    assert_eq!(
        springs(&world, hero),
        [(11, 31, 1.2, 10.0), (40, 31, 0.0, 1.0)]
    );
    // A piece taken off ends the spring.
    world
        .get_mut::<fight::Holding>(hero)
        .unwrap()
        .0
        .sets
        .creature_flags = 0;
    world.run_system_once(set_spring).unwrap();
    assert_eq!(springs(&world, hero), []);
}

#[test]
fn set_32_keeps_no_spring_for_another_type_nor_for_six_pieces() {
    use bevy::ecs::system::RunSystemOnce;
    use opensacred_rules::set_bonuses::SPRING_FLAG;
    for (kind, flags) in [(1, SPRING_FLAG), (3, 0)] {
        let (mut world, hero) = spring_world(kind, flags);
        world.run_system_once(set_spring).unwrap();
        assert_eq!(springs(&world, hero), []);
        assert!(world.get::<SpringKept>(hero).is_none());
    }
}

#[test]
fn a_changed_creature_saved_is_changed_again_with_its_animal_by_name() {
    use crate::doings::Doings;
    use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, mapped};
    let way = InTheWay {
        stands: ways::InTheWay {
            stops: true,
            hostile: true,
            creature: true,
        },
        level: None,
    };
    let goblin = || ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [10.0, 20.0], (1, 10));
    let mut saved = App::new();
    saved.add_plugins(NamesPlugin);
    let original = saved
        .world_mut()
        .spawn((
            Named(Id::Placed(12)),
            Changed {
                mind: Box::new(goblin()),
                way,
            },
            Visibility::Hidden,
        ))
        .id();
    saved.world_mut().spawn((
        Named(Id::Born(3)),
        goblin(),
        Changeling {
            original,
            left: 7.5,
        },
    ));
    let mut refs = Refs::default();
    let doings = crate::doings::gather(saved.world_mut(), &mut refs);
    assert_eq!(
        doings.owners().collect::<Vec<_>>(),
        [Id::Placed(12), Id::Born(3)]
    );
    let text = crate::saves::text_of(&(&refs, &doings)).unwrap();
    let (refs, doings): (Refs, Doings) = ron::from_str(&text).unwrap();
    // The load makes the creature anew by its placement, as it stood, and its animal under
    // its name, at other slots.
    let mut loaded = App::new();
    loaded.add_plugins(NamesPlugin);
    loaded.world_mut().spawn_batch((0..6).map(|_| ()));
    let again = loaded
        .world_mut()
        .spawn((Named(Id::Placed(12)), goblin(), way, Visibility::Inherited))
        .id();
    let animal = loaded
        .world_mut()
        .spawn((Named(Id::Born(3)), goblin()))
        .id();
    let doings = mapped(
        doings,
        &mut Loading {
            refs: &refs,
            names: loaded.world().resource::<Names>(),
            lost: 0,
        },
    );
    assert_eq!(crate::doings::give(loaded.world_mut(), doings), (2, 0));
    let world = loaded.world();
    // Hidden, its mind and its place in the way kept for its change back.
    assert!(world.get::<ai::Mind>(again).is_none());
    assert!(world.get::<InTheWay>(again).is_none());
    assert_eq!(world.get::<Visibility>(again), Some(&Visibility::Hidden));
    assert_eq!(
        world.get::<Changed>(again).map(|changed| changed.way),
        Some(way)
    );
    assert_eq!(
        world.get::<Changeling>(animal),
        Some(&Changeling {
            original: again,
            left: 7.5,
        })
    );
}

#[test]
fn a_spells_object_saved_goes_on_with_its_areas_classes_by_its_key() {
    use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
    let mut saved = App::new();
    saved.add_plugins(NamesPlugin);
    let mage = saved.world_mut().spawn(Named(Id::Hero)).id();
    let goblin = saved.world_mut().spawn(Named(Id::Born(2))).id();
    let gone = saved.world_mut().spawn_empty().id();
    let area = spells::area(spells::LIGHT).unwrap();
    let aura = Aura {
        caster: mage,
        follows: None,
        reach: area.reach,
        classes: area.classes,
        damages: Some([1.0; 4]),
        gives: Vec::new(),
        key: spells::LIGHT,
        level: None,
        left: 4.0,
        cooldown: 0.5,
        strikes: Strikes::About,
    };
    let at = Vec3::new(3.0, 0.0, 4.0);
    saved.world_mut().spawn((
        aura.clone(),
        Transform::from_translation(at),
        Visibility::Inherited,
        crate::hums::Hum(2031),
    ));
    let chain = Chain {
        caster: mage,
        last: goblin,
        first: None,
        left: 2,
        damages: [2.0; 4],
        level: None,
        leaps: 0.1,
        impact: Some(Vec3::new(5.0, 60.0, 6.0)),
    };
    saved.world_mut().spawn(chain.clone());
    // A meteor of a caster that no save names, which the load leaves out.
    saved.world_mut().spawn((
        Meteor {
            caster: gone,
            at,
            damages: [0.0; 4],
            level: None,
            lands: 1.0,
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
    let (refs, objects): (Refs, Vec<SavedSpellObject>) = ron::from_str(&text).unwrap();
    let mut loaded = App::new();
    loaded.add_plugins(NamesPlugin);
    loaded.world_mut().spawn_batch((0..4).map(|_| ()));
    let mage = loaded.world_mut().spawn(Named(Id::Hero)).id();
    let goblin = loaded.world_mut().spawn(Named(Id::Born(2))).id();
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
    let auras: Vec<_> = world
        .query::<(&Aura, &Transform, &crate::hums::Hum)>()
        .iter(world)
        .map(|(aura, place, hum)| (aura.clone(), place.translation, hum.0))
        .collect();
    assert_eq!(
        auras,
        [(
            Aura {
                caster: mage,
                ..aura
            },
            at,
            2031
        )]
    );
    let chains: Vec<Chain> = world.query::<&Chain>().iter(world).cloned().collect();
    assert_eq!(
        chains,
        [Chain {
            caster: mage,
            last: goblin,
            ..chain
        }]
    );
    assert_eq!(world.query::<&Meteor>().iter(world).count(), 0);
}

#[test]
fn a_traps_ball_and_a_thorns_aura_saved_go_on_by_their_casters_name() {
    use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
    let mut saved = App::new();
    saved.add_plugins(NamesPlugin);
    let elf = saved.world_mut().spawn(Named(Id::Hero)).id();
    let ball = Ball {
        caster: elf,
        art: 1050,
        spell_level: 4,
        multipliers: [1.0; 4],
        factor: 1.2,
        from: Vec3::ZERO,
        to: Vec3::X * 300.0,
        level: None,
        s: 0.4,
        shown: true,
    };
    saved.world_mut().spawn((
        ball.clone(),
        Transform::from_xyz(120.0, 40.0, 0.0),
        Visibility::Inherited,
    ));
    let thorn = Thorn {
        stands: 2.5,
        hero: true,
    };
    saved.world_mut().spawn((
        Aura {
            caster: elf,
            follows: None,
            reach: spells::THORNS_REACH,
            classes: &[],
            damages: Some([1.0; 4]),
            gives: Vec::new(),
            key: spells::THORNS,
            level: None,
            left: 3.0,
            cooldown: 0.0,
            strikes: Strikes::About,
        },
        thorn,
        Transform::default(),
        Visibility::Inherited,
    ));
    saved.world_mut().spawn(Fog {
        cell: (10, 12),
        level: None,
        spell_level: 2,
        left: 5.0,
    });
    let mut refs = Refs::default();
    let objects = mapped(
        saved_objects(saved.world_mut()),
        &mut Saving {
            world: saved.world(),
            refs: &mut refs,
        },
    );
    let text = crate::saves::text_of(&(&refs, &objects)).unwrap();
    let (refs, objects): (Refs, Vec<SavedSpellObject>) = ron::from_str(&text).unwrap();
    let mut loaded = App::new();
    loaded.add_plugins(NamesPlugin);
    loaded.world_mut().spawn_batch((0..3).map(|_| ()));
    let elf = loaded.world_mut().spawn(Named(Id::Hero)).id();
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
    let balls: Vec<(Ball, Vec3)> = world
        .query::<(&Ball, &Transform)>()
        .iter(world)
        .map(|(ball, at)| (ball.clone(), at.translation))
        .collect();
    assert_eq!(
        balls,
        [(
            Ball {
                caster: elf,
                ..ball
            },
            Vec3::new(120.0, 40.0, 0.0)
        )]
    );
    let thorns: Vec<(Thorn, Entity)> = world
        .query::<(&Thorn, &Aura)>()
        .iter(world)
        .map(|(thorn, aura)| (*thorn, aura.caster))
        .collect();
    assert_eq!(thorns, [(thorn, elf)]);
    assert_eq!(world.query::<&Fog>().iter(world).count(), 1);
}

#[test]
fn the_daemons_and_the_dwarfs_objects_saved_go_on() {
    use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
    let mut saved = App::new();
    saved.add_plugins(NamesPlugin);
    let hero = saved.world_mut().spawn(Named(Id::Hero)).id();
    let disk = Disk {
        caster: hero,
        target: None,
        last: None,
        damages: [1.0; 4],
        level: None,
        left: 6.0,
        cooldown: 0.0,
        speed: spells::DISK_SPEED,
        reach: spells::DISK_REACH,
        all: false,
        flight: Flight::HellDisk { heading: Vec3::Y },
    };
    saved.world_mut().spawn((
        disk.clone(),
        HellDisk,
        Transform::default(),
        Visibility::Inherited,
    ));
    let fire = DemonFire { times: (2.0, 3.0) };
    saved.world_mut().spawn((
        fire,
        Fades(2.5),
        Transform::default(),
        Visibility::Inherited,
    ));
    let sign = MineSign {
        caster: hero,
        left: 3,
        total: 5,
        cooldown: 0.2,
        damages: [4.0; 4],
        level: None,
    };
    saved
        .world_mut()
        .spawn((sign.clone(), Transform::default()));
    let mut refs = Refs::default();
    let objects = mapped(
        saved_objects(saved.world_mut()),
        &mut Saving {
            world: saved.world(),
            refs: &mut refs,
        },
    );
    let text = crate::saves::text_of(&(&refs, &objects)).unwrap();
    let (refs, objects): (Refs, Vec<SavedSpellObject>) = ron::from_str(&text).unwrap();
    let mut loaded = App::new();
    loaded.add_plugins(NamesPlugin);
    loaded.world_mut().spawn_batch((0..2).map(|_| ()));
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
    let disks: Vec<Disk> = world
        .query_filtered::<&Disk, With<HellDisk>>()
        .iter(world)
        .cloned()
        .collect();
    assert_eq!(
        disks,
        [Disk {
            caster: hero,
            ..disk
        }]
    );
    let fires: Vec<(DemonFire, f32)> = world
        .query::<(&DemonFire, &Fades)>()
        .iter(world)
        .map(|(fire, fades)| (*fire, fades.0))
        .collect();
    assert_eq!(fires, [(fire, 2.5)]);
    let signs: Vec<MineSign> = world.query::<&MineSign>().iter(world).cloned().collect();
    assert_eq!(
        signs,
        [MineSign {
            caster: hero,
            ..sign
        }]
    );
}

#[test]
fn an_auras_look_saved_goes_with_its_aura() {
    use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
    let mut app = App::new();
    app.add_plugins(NamesPlugin);
    let seraphim = app.world_mut().spawn(Named(Id::Hero)).id();
    let area = spells::area(spells::HOLY_LIGHT).unwrap();
    let aura = Aura {
        caster: seraphim,
        follows: None,
        reach: area.reach,
        classes: area.classes,
        damages: Some([1.0; 4]),
        gives: Vec::new(),
        key: spells::HOLY_LIGHT,
        level: None,
        left: 6.0,
        cooldown: 0.0,
        strikes: Strikes::About,
    };
    app.world_mut().spawn((
        aura,
        crate::holy_lights::Look(8.0),
        Transform::default(),
        Visibility::Inherited,
    ));
    let mut refs = Refs::default();
    let objects = mapped(
        saved_objects(app.world_mut()),
        &mut Saving {
            world: app.world(),
            refs: &mut refs,
        },
    );
    let text = crate::saves::text_of(&(&refs, &objects)).unwrap();
    let (refs, objects): (Refs, Vec<SavedSpellObject>) = ron::from_str(&text).unwrap();
    let mut loaded = App::new();
    loaded.add_plugins(NamesPlugin);
    loaded.world_mut().spawn(Named(Id::Hero));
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
    let looks: Vec<f32> = world
        .query_filtered::<&crate::holy_lights::Look, With<Aura>>()
        .iter(world)
        .map(|look| look.0)
        .collect();
    assert_eq!(looks, [8.0]);
}

#[test]
fn a_changelings_animal_stands_in_for_its_creature_as_the_heros_foe_once() {
    let mut app = App::new();
    app.add_systems(Update, stand_in);
    let way = InTheWay {
        stands: ways::InTheWay::object(),
        level: None,
    };
    // A goblin hidden, changed into a chicken (#4057).
    let goblin = ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [10.0, 20.0], (76, 8));
    let side = goblin.side;
    let original = app
        .world_mut()
        .spawn((
            Changed {
                mind: Box::new(goblin),
                way,
            },
            fight::Worth([20, 7]),
        ))
        .id();
    let chicken = ai::Mind::new(
        Vec3::ZERO,
        0x10,
        (false, true),
        None,
        [10.0, 20.0],
        (544, 6),
    );
    let animal = app
        .world_mut()
        .spawn((
            Changeling {
                original,
                left: 10.0,
            },
            chicken,
            fight::Worth([1, 0]),
        ))
        .id();
    app.update();
    let world = app.world();
    let mind = world.get::<ai::Mind>(animal).expect("its mind");
    assert!(mind.hostile());
    assert_eq!((mind.side, mind.creature), (side, 544));
    assert_eq!(
        world.get::<fight::Worth>(animal),
        Some(&fight::Worth([20, 7]))
    );
    let own = world
        .get::<StandsIn>(animal)
        .and_then(|stands_in| stands_in.own);
    assert_eq!(own, Some(fight::Worth([1, 0])));
    // Once: what the play makes of its mind after stays.
    let mut mind = app
        .world_mut()
        .get_mut::<ai::Mind>(animal)
        .expect("its mind");
    mind.thinks.flags = 0x21;
    app.update();
    let mind = app.world().get::<ai::Mind>(animal).expect("its mind");
    assert_eq!(mind.flags, 0x21);
}

#[test]
fn the_mines_sign_locks_its_spell_on_its_caster_until_it_goes() {
    // docs/re/arts.md, "The effects", 35: the sign's marker keyed by 56 (`0x5A5848`), taken off
    // as it goes (`0x5FBDB0` at `0x5FBE91`), so that the order's test refuses 56 meanwhile.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<fight::Hit>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .add_systems(Update, mine);
    let lock = Effect {
        id: BORNE,
        whole: 0,
        value: 0.0,
        art: u32::from(spells::MINES),
        level: 0,
    };
    let mut effects = Effects::default();
    effects.add(lock, spells::MINES_LOCK);
    effects.add(Effect::new(opensacred_rules::fight::TIME, 1.2), 5.0);
    let dwarf = app
        .world_mut()
        .spawn((Body::standing(), GlobalTransform::default(), effects))
        .id();
    let sign = |left| MineSign {
        caster: dwarf,
        left,
        total: 2,
        cooldown: 0.0,
        damages: [1.0; 4],
        level: None,
    };
    let carrying = app.world_mut().spawn((sign(2), Transform::default())).id();
    app.update();
    // Its first mine laid, it carries one more and the lock holds.
    let world = app.world();
    assert!(world.get::<MineSign>(carrying).is_some());
    let held = world.get::<Effects>(dwarf).unwrap();
    assert!(held.holds_any(&[spells::MINES]));
    // The last one laid, the sign goes and takes the lock alone off.
    let world = app.world_mut();
    let laid: Vec<Entity> = world
        .query_filtered::<Entity, With<Mine>>()
        .iter(world)
        .collect();
    assert_eq!(laid.len(), 1);
    for mine in laid {
        world.despawn(mine);
    }
    world.get_mut::<MineSign>(carrying).unwrap().cooldown = 0.0;
    app.update();
    let world = app.world();
    assert!(world.get_entity(carrying).is_err());
    let left = world.get::<Effects>(dwarf).unwrap();
    assert!(!left.holds_any(&[spells::MINES]));
    assert!(left.holds(opensacred_rules::fight::TIME));
}

#[test]
fn a_blast_strikes_once_the_foes_of_the_first_frame_of_its_burn_that_finds_any() {
    // docs/re/arts.md, "The objects' hits", the row of 794: the creatures gathered in the first
    // frame of its 0.8 s that gathers any, each once; none that comes after, nor any where none
    // came within its burn.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .init_resource::<Struck>()
        .add_message::<fight::Hit>()
        .add_systems(Update, (blasts, collect).chain());
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let way = InTheWay {
        stands: ways::InTheWay {
            stops: true,
            hostile: true,
            creature: true,
        },
        level: None,
    };
    let goblin = || ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [10.0, 20.0], (1, 10));
    let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
    let dwarf = app
        .world_mut()
        .spawn((at(0.0), Body::standing(), health))
        .id();
    let blast = |app: &mut App, x: f32| {
        app.world_mut()
            .spawn((
                Blast::new(dwarf, [1.0; 4], 1.0, None),
                Transform::from_translation(Vec3::new(x, 0.0, 0.0)),
            ))
            .id()
    };
    let struck = |app: &App| {
        let mut struck = app.world().resource::<Struck>().0.clone();
        struck.sort();
        struck
    };
    // A blast 1000 off the Dwarf, its goblins 300 off it: none struck while they stay out.
    let first = blast(&mut app, 1000.0);
    let goblins =
        [1300.0, 700.0].map(|x| app.world_mut().spawn((at(x), goblin(), way, health)).id());
    for _ in 0..3 {
        app.update();
    }
    assert!(struck(&app).is_empty());
    assert!(app.world().get_entity(first).is_ok());
    // Both come within 80 and their size: struck at once, each once, and the blast gone.
    for (goblin, x) in goblins.into_iter().zip([1100.0, 940.0]) {
        *app.world_mut().get_mut::<GlobalTransform>(goblin).unwrap() = at(x);
    }
    app.update();
    let mut both = goblins.to_vec();
    both.sort();
    assert_eq!(struck(&app), both);
    assert!(app.world().get_entity(first).is_err());
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(struck(&app), both);
    // A blast that finds none in its burn goes unstruck, and a goblin coming after is spared.
    let second = blast(&mut app, 3000.0);
    for _ in 0..10 {
        app.update();
    }
    assert!(app.world().get_entity(second).is_err());
    *app.world_mut()
        .get_mut::<GlobalTransform>(goblins[0])
        .unwrap() = at(3000.0);
    app.update();
    assert_eq!(struck(&app), both);
    // One that a goblin comes within late in its burn strikes it then.
    let third = blast(&mut app, 5000.0);
    for _ in 0..6 {
        app.update();
    }
    *app.world_mut()
        .get_mut::<GlobalTransform>(goblins[1])
        .unwrap() = at(5000.0);
    app.update();
    assert!(app.world().get_entity(third).is_err());
    assert_eq!(app.world().resource::<Struck>().0.last(), Some(&goblins[1]));
    assert_eq!(app.world().resource::<Struck>().0.len(), 3);
}

/// A fire spiral's record of 25 s.
fn spiral_record() -> opensacred_data::tables::Spell {
    opensacred_data::tables::Spell {
        id: spells::SPIRAL,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 5,
        regeneration: [0, 0],
        effects: [[0, 0]; 13],
        values: [[25, 0], [0, 0], [0, 0]],
        caps: [0; 3],
        element: 0,
        classes: 0,
        flags: 0,
    }
}

#[test]
fn a_creatures_fire_spiral_strikes_the_hero_and_its_follower_and_the_heros_the_monsters() {
    let record = spiral_record();
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let way = InTheWay {
        stands: ways::InTheWay {
            stops: true,
            hostile: true,
            creature: true,
        },
        level: None,
    };
    let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
    for hero_casts in [false, true] {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<fight::Hit>()
            .init_resource::<Struck>()
            .add_systems(Update, (spiral, collect).chain());
        // A priest of the monsters' side between the hero and another monster, and the hero's
        // hired follower beside it, each within the flames' reach as they start at the centre.
        let mut mind = ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [10.0, 20.0],
            (312, 10),
        );
        mind.side = 2;
        let priest = app
            .world_mut()
            .spawn((at(0.0), mind.clone(), way, health))
            .id();
        let hero = app
            .world_mut()
            .spawn((at(-20.0), crate::hero::Body::standing(), health))
            .id();
        let mut hired = mind.clone();
        hired.side = crate::followers::HIRED_SIDE;
        let follower = app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(Vec3::new(0.0, 0.0, 20.0)),
                hired,
                way,
                health,
            ))
            .id();
        let monster = app.world_mut().spawn((at(20.0), mind, way, health)).id();
        let caster = if hero_casts { hero } else { priest };
        let mut commands = app.world_mut().commands();
        spiral_flames(
            &mut commands,
            hero_casts,
            (&record, 1),
            (caster, Vec3::ZERO, None),
            [1.0; 4],
        );
        app.world_mut().flush();
        app.update();
        let struck = &app.world().resource::<Struck>().0;
        // Each of the five flames strikes its caster's foes once, the hero's the two monsters, a
        // creature's the hero and its follower.
        let foes = if hero_casts {
            [priest, monster]
        } else {
            [hero, follower]
        };
        assert_eq!(struck.len(), 2 * usize::from(spells::SPIRAL_FLAMES));
        assert!(foes.iter().all(|foe| struck.contains(foe)));
        assert!(struck.iter().all(|t| foes.contains(t)));
    }
}

#[test]
fn a_creatures_fire_spiral_burns_3_s_whatever_its_value_and_ends_with_its_last_flame() {
    use crate::fire_skins::Look;
    let record = spiral_record();
    for hero_casts in [false, true] {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                250,
            )))
            .add_message::<fight::Hit>()
            .add_systems(Update, spiral);
        let caster = if hero_casts {
            let health = Health {
                current: 50,
                most: 50,
                level: 1,
            };
            app.world_mut()
                .spawn((
                    GlobalTransform::IDENTITY,
                    crate::hero::Body::standing(),
                    health,
                ))
                .id()
        } else {
            let mind = ai::Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [10.0, 20.0],
                (312, 10),
            );
            app.world_mut().spawn(mind).id()
        };
        let mut commands = app.world_mut().commands();
        spiral_flames(
            &mut commands,
            hero_casts,
            (&record, 1),
            (caster, Vec3::ZERO, None),
            [1.0; 4],
        );
        app.world_mut().flush();
        // The flames, and those that still leave flames of their look, a creature's blue.
        let burning = |app: &mut App| {
            let world = app.world_mut();
            let mut flames = world.query::<(&Flame, Option<&Look>)>();
            let looks: Vec<Option<Look>> =
                flames.iter(world).map(|(_, look)| look.copied()).collect();
            assert!(looks.iter().flatten().all(|look| matches!(
                look,
                Look::Spiral { creature } if *creature == !hero_casts
            )));
            (looks.len(), looks.iter().flatten().count())
        };
        let flames = usize::from(spells::SPIRAL_FLAMES);
        // The first frame takes no time, each after it a quarter of a second.
        app.update();
        assert_eq!(burning(&mut app), (flames, flames));
        for _ in 0..11 {
            app.update();
        }
        assert_eq!(burning(&mut app), (flames, flames), "at 2.75 s");
        app.update();
        if hero_casts {
            // The hero's leaves its flames for its value.
            assert!(fight_seconds(spells::value(&record, 0, 1)) > 4.0);
            for _ in 0..4 {
                app.update();
            }
            assert_eq!(burning(&mut app), (flames, flames), "at 4 s");
            continue;
        }
        // A creature's leaves none from 3 s on, and lives on while its last burn out, 0.73 s.
        assert_eq!(burning(&mut app), (flames, 0), "at 3 s");
        app.update();
        app.update();
        assert_eq!(burning(&mut app), (flames, 0), "at 3.5 s");
        app.update();
        assert_eq!(burning(&mut app), (0, 0), "at 3.75 s");
    }
}

#[test]
fn set_43_keeps_the_gladiators_1015_until_a_piece_is_taken_off() {
    use bevy::ecs::system::RunSystemOnce;
    use opensacred_rules::set_bonuses::KEEPS_BOON;
    let record = opensacred_data::tables::WeaponArt {
        id: 1015,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        value_3c: 0,
        regeneration: [0.0; 2],
        distance: 0,
        launch: 0,
        factor: [0.25, 0.5],
        value_58: [0.0; 2],
        value_60: [0; 2],
        value_68: [0; 2],
        classes: 2,
        flags: 0,
    };
    let world_of = |kind| {
        let mut world = World::new();
        world.insert_resource(crate::arts::HeroArts {
            kind,
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: Vec::new(),
                weapon_arts: vec![record.clone()],
            }),
            ..default()
        });
        world.init_resource::<fight::Experience>();
        let holding = fight::Holding(opensacred_rules::fight::Holds {
            sets: opensacred_rules::set_bonuses::Stats {
                flags: KEEPS_BOON,
                ..default()
            },
            ..default()
        });
        let hero = world.spawn((Body::standing(), holding)).id();
        (world, hero)
    };
    let (mut world, hero) = world_of(2);
    world.run_system_once(set_boon).unwrap();
    // Not learnt: the level 1's bonus, held for a second, and 1015's rings kept under him.
    assert_eq!(springs(&world, hero), [(40, 1015, 0.75, 1.0)]);
    let mut rings = world.query::<&crate::glad_rings::Rings>();
    let kept: Vec<(Entity, u16, bool)> = rings
        .iter(&world)
        .map(|rings| (rings.bearer, rings.art, rings.kept))
        .collect();
    assert_eq!(kept, [(hero, 1015, true)]);
    // Held at every frame, given no second time.
    world
        .get_mut::<Effects>(hero)
        .unwrap()
        .hold_last(40, 1015, 0.2);
    world.run_system_once(set_boon).unwrap();
    assert_eq!(springs(&world, hero), [(40, 1015, 0.75, 1.0)]);
    assert_eq!(rings.iter(&world).count(), 1);
    // A load keeps no set's rings and no marker: they are made again (beside the first here).
    world.entity_mut(hero).remove::<RingsKept>();
    world.run_system_once(set_boon).unwrap();
    assert_eq!(rings.iter(&world).count(), 2);
    // A piece taken off ends it, and the rings go with it (`glad_rings`).
    world.get_mut::<fight::Holding>(hero).unwrap().0.sets.flags = 0;
    world.run_system_once(set_boon).unwrap();
    assert_eq!(springs(&world, hero), []);
    assert!(world.get::<RingsKept>(hero).is_none());
    // Another class keeps none.
    let (mut world, hero) = world_of(3);
    world.run_system_once(set_boon).unwrap();
    assert_eq!(springs(&world, hero), []);
}

#[test]
fn set_61_shoots_a_fireball_from_the_hero_at_the_struck_one() {
    use bevy::ecs::message::Messages;
    use bevy::ecs::system::RunSystemOnce;
    use opensacred_rules::set_bonuses::FIREBALLS;
    let mut fireball = opensacred_data::tables::Spell {
        id: FIREBALL,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 1,
        regeneration: [10, 2],
        effects: [[0, 0]; 13],
        values: [[0, 0]; 3],
        caps: [0; 3],
        element: 1,
        classes: 4,
        flags: 0,
    };
    fireball.effects[1] = [10, 2];
    let shoot = |flags| {
        let mut world = World::new();
        world.insert_resource(crate::arts::HeroArts {
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: vec![fireball.clone()],
                weapon_arts: Vec::new(),
            }),
            ..default()
        });
        world.insert_resource(Dice(crate::spawning::Rng::of(0, 0, 0)));
        world.init_resource::<Messages<fight::SetBlow>>();
        world.init_resource::<Messages<crate::bolts::Launch>>();
        // A factor past any roll, so that every blow makes one.
        let holding = fight::Holding(opensacred_rules::fight::Holds {
            sets: opensacred_rules::set_bonuses::Stats {
                flags,
                factor: 7.0,
                ..default()
            },
            ..default()
        });
        let hero = world.spawn((holding, GlobalTransform::IDENTITY)).id();
        let target = world
            .spawn(GlobalTransform::from_translation(Vec3::new(0.0, 0.0, 30.0)))
            .id();
        world
            .resource_mut::<Messages<fight::SetBlow>>()
            .write(fight::SetBlow {
                attacker: hero,
                target,
                level: 10,
                multipliers: [1.0, 2.0, 1.0, 1.0],
                daemon_magic: 1.0,
                object: false,
            });
        world.run_system_once(set_fireballs).unwrap();
        let launched: Vec<crate::bolts::Launch> = world
            .resource_mut::<Messages<crate::bolts::Launch>>()
            .drain()
            .collect();
        (hero, launched)
    };
    // At the level 3 of the struck one's 10, its fire `(10 + 2·3)·2` by its multiplier.
    let (hero, launched) = shoot(FIREBALLS);
    assert_eq!(
        launched,
        [crate::bolts::Launch {
            shooter: hero,
            direction: Vec2::new(0.0, 1.0),
            course: crate::bolts::Course::fireball(3, true),
            damages: [0.0, 32.0, 0.0, 0.0],
            wait: 0.0,
        }]
    );
    // Without the flag, none.
    assert!(shoot(0).1.is_empty());
}

#[test]
fn set_64_fans_the_daemons_bolts_at_the_struck_one_by_1103s_count_and_damages_at_the_blows_level() {
    use bevy::ecs::message::Messages;
    use bevy::ecs::system::RunSystemOnce;
    use opensacred_rules::set_bonuses::{BOLTS, BOLTS_ART, FIREBALLS};
    // `n = ⌊L/3⌋` on each side; the magic `10 + 10·L`, the physical 0.
    let record = opensacred_data::tables::WeaponArt {
        id: BOLTS_ART,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        value_3c: 0,
        regeneration: [0.0; 2],
        distance: 0,
        launch: 0,
        factor: [0.0; 2],
        value_58: [10.0, 10.0],
        value_60: [0, 1],
        value_68: [3, 0],
        classes: 0,
        flags: 0,
    };
    // The struck one along the world's x from the hero.
    let toward = Vec3::new(200.0, 0.0, 0.0);
    let make = |flags, level, daemon_magic, object| {
        let mut world = World::new();
        world.insert_resource(crate::arts::HeroArts {
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: Vec::new(),
                weapon_arts: vec![record.clone()],
            }),
            ..default()
        });
        world.insert_resource(Dice(crate::spawning::Rng::of(0, 0, 0)));
        world.init_resource::<Messages<fight::SetBlow>>();
        world.init_resource::<Messages<crate::bolts::Launch>>();
        // A factor past any roll, so that every blow makes them.
        let holding = fight::Holding(opensacred_rules::fight::Holds {
            sets: opensacred_rules::set_bonuses::Stats {
                flags,
                factor: 7.0,
                ..default()
            },
            ..default()
        });
        let hero = world.spawn((holding, GlobalTransform::IDENTITY)).id();
        let target = world.spawn(GlobalTransform::from_translation(toward)).id();
        world
            .resource_mut::<Messages<fight::SetBlow>>()
            .write(fight::SetBlow {
                attacker: hero,
                target,
                level,
                multipliers: [1.0; 4],
                daemon_magic,
                object,
            });
        world.run_system_once(set_bolts).unwrap();
        let launched: Vec<crate::bolts::Launch> = world
            .resource_mut::<Messages<crate::bolts::Launch>>()
            .drain()
            .collect();
        (hero, launched)
    };
    let along = toward.xz().normalize();
    let fanned = |hero, launched: &[crate::bolts::Launch], magic| {
        let middle = launched.len() / 2;
        for (i, launch) in launched.iter().enumerate() {
            assert_eq!(launch.shooter, hero);
            assert_eq!(launch.course, crate::bolts::Course::emperor());
            assert_eq!(launch.damages, [0.0, 0.0, magic, 0.0]);
            assert!((launch.direction.length() - 1.0).abs() < 1e-4);
            // About the line to the struck one, the middle bolt along it, its neighbours turned
            // aside each way, evenly in the effects' frame and in their order on the ground.
            let turn = along.angle_to(launch.direction);
            let mirror = along.angle_to(launched[launched.len() - 1 - i].direction);
            assert_eq!(turn.abs() < 1e-3, i == middle, "{i}: {turn}");
            if i != middle {
                assert!(turn * mirror < 0.0, "{turn} against {mirror}");
            }
            if let Some(next) = launched.get(i + 1) {
                assert!(along.angle_to(next.direction) > turn, "{i}: {turn}");
            }
        }
    };
    // The struck one's level 10 gives the level 3: one on each side and the middle one, 40 magic.
    let (hero, launched) = make(BOLTS, 10, 1.0, false);
    assert_eq!(launched.len(), 3);
    fanned(hero, &launched, 40.0);
    // Struck Daemon's `0x4D22B0` magic multiplier (`2.5`) scales `fan_magic` to `40 * 2.5 = 100`.
    let (hero, scaled) = make(BOLTS, 10, 2.5, false);
    assert_eq!(scaled.len(), 3);
    fanned(hero, &scaled, 100.0);
    // Its level 31 the level 10: three on each side, 110 magic.
    let (hero, launched) = make(BOLTS, 31, 1.0, false);
    assert_eq!(launched.len(), 7);
    fanned(hero, &launched, 110.0);
    // An effect's object's strike, the bolts' own, makes none, nor set 61's flag alone, nor none.
    assert!(make(BOLTS, 10, 1.0, true).1.is_empty());
    assert!(make(FIREBALLS, 10, 1.0, false).1.is_empty());
    assert!(make(0, 10, 1.0, false).1.is_empty());
}

#[test]
fn the_fears_objects_strike_on_through_the_fade_of_their_look() {
    #[derive(Resource, Default)]
    struct Gifts(Vec<f32>);
    fn gifts(time: Res<Time>, mut read: MessageReader<fight::Gift>, mut gifts: ResMut<Gifts>) {
        let at = time.elapsed_secs();
        gifts.0.extend(read.read().map(|_| at));
    }
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        // A step that a beat holds whole, so that the beats fall on frames.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            125,
        )))
        .insert_resource(ground(None))
        .insert_resource(Dice(crate::seed::dice(64)))
        .init_resource::<Gifts>()
        .add_message::<fight::Hit>()
        .add_message::<fight::Gift>()
        .add_systems(Update, (strike, gifts).chain());
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let daemon = app
        .world_mut()
        .spawn((GlobalTransform::IDENTITY, Body::standing(), health))
        .id();
    // A monster 100 beyond the first object, within its reach alone.
    let mut mind = ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [10.0, 20.0],
        (312, 10),
    );
    mind.side = 2;
    let way = InTheWay {
        stands: ways::InTheWay {
            stops: true,
            hostile: true,
            creature: true,
        },
        level: None,
    };
    let out = spells::FEAR_FROM + 100.0;
    let at = Vec3::new(spells::FEAR_ANGLE.cos(), 0.0, spells::FEAR_ANGLE.sin()) * out;
    app.world_mut()
        .spawn((GlobalTransform::from_translation(at), mind, way, health));
    let gives = vec![(
        Effect {
            id: 1,
            whole: 0,
            value: -0.5,
            art: u32::from(spells::FEAR),
            level: 0,
        },
        spells::FEAR_HOLDS,
    )];
    let mut commands = app.world_mut().commands();
    fear_objects(&mut commands, (daemon, Vec3::ZERO, None), gives);
    app.world_mut().flush();
    let auras = |app: &mut App| app.world_mut().query::<&Aura>().iter(app.world()).count();
    let mut last = 0;
    while app.world().resource::<Time>().elapsed_secs() < 30.0 {
        app.update();
        let now = app.world().resource::<Time>().elapsed_secs();
        if now < spells::FEAR_LIFE + spells::FEAR_FADES - 0.25 {
            assert_eq!(auras(&mut app), 5, "at {now}");
        }
        last = auras(&mut app);
    }
    // It struck once a second through its life and its look's fade, the last at 28 s, and went.
    let struck = &app.world().resource::<Gifts>().0;
    assert_eq!(struck.len(), 29, "{struck:?}");
    assert_eq!(
        struck.iter().filter(|&&t| t >= spells::FEAR_LIFE).count(),
        4,
        "{struck:?}"
    );
    assert_eq!(last, 0);
}

#[test]
fn an_objects_loop_lives_as_long_as_its_object() {
    // docs/re/effects.md, "The holy shield, the shield wall, the mana's spring and the
    // regeneration": the shield wall's loop goes a second past its seconds, as it is unbuilt; the
    // holy shield's and the spring's at their seconds.
    let wall = opensacred_rules::particles::ShieldWall::life(2.0);
    assert_eq!(object_life(SHIELD_WALL, 2.0), wall);
    assert_eq!(object_life(HOLY_SHIELD, 2.0), 2.0);
    assert_eq!(object_life(SPRING, 2.0), 2.0);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .add_systems(Update, fade);
    let hum = app
        .world_mut()
        .spawn((crate::hums::Hum(2022), Fades(wall)))
        .id();
    // At its seconds and half a second more it plays; past the wall's life it is gone.
    for _ in 0..25 {
        app.update();
    }
    assert!(app.world().get_entity(hum).is_ok());
    for _ in 0..7 {
        app.update();
    }
    assert!(app.world().get_entity(hum).is_err());
}

#[test]
fn a_creatures_objects_end_at_once_with_their_caster_gone_and_the_heros_go_on() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .insert_resource(ground(None))
        .insert_resource(Dice(crate::seed::dice(64)))
        .add_message::<fight::Hit>()
        .add_message::<fight::Gift>()
        .add_message::<crate::sfx::Play>()
        .add_systems(Update, (strike, disk, spiral));
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let hero = app
        .world_mut()
        .spawn((GlobalTransform::IDENTITY, Body::standing(), health))
        .id();
    let mut mind = ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [10.0, 20.0],
        (312, 10),
    );
    mind.side = 2;
    let priest = app
        .world_mut()
        .spawn((
            GlobalTransform::from_translation(Vec3::new(500.0, 0.0, 0.0)),
            mind,
            health,
        ))
        .id();
    // Each caster's aura on the ground, purgatory and fire spiral, lasting 30 s; a meteor heeds
    // its caster as it lands alone (`a_meteor_falls_on_with_its_caster_gone_and_strikes_none`).
    let record = spiral_record();
    for (caster, hero_casts) in [(hero, true), (priest, false)] {
        app.world_mut().spawn((
            Aura {
                caster,
                follows: None,
                reach: 50.0,
                classes: &[],
                damages: Some([1.0; 4]),
                gives: Vec::new(),
                key: 0,
                level: None,
                left: 30.0,
                cooldown: 0.0,
                strikes: Strikes::About,
            },
            Transform::IDENTITY,
        ));
        app.world_mut().spawn((
            Disk {
                caster,
                target: None,
                last: None,
                damages: [1.0; 4],
                level: None,
                left: 30.0,
                cooldown: 0.0,
                speed: spells::PURGATORY_SPEED,
                reach: spells::DISK_REACH,
                all: true,
                flight: Flight::Homes,
            },
            Transform::IDENTITY,
        ));
        let mut commands = app.world_mut().commands();
        spiral_flames(
            &mut commands,
            hero_casts,
            (&record, 1),
            (caster, Vec3::ZERO, None),
            [1.0; 4],
        );
        app.world_mut().flush();
    }
    // The casters of each kind's objects left.
    let casters = |app: &mut App| {
        let world = app.world_mut();
        let mut casters: Vec<Entity> = world
            .query::<&Aura>()
            .iter(world)
            .map(|o| o.caster)
            .collect();
        casters.extend(world.query::<&Disk>().iter(world).map(|o| o.caster));
        casters.extend(world.query::<&Flame>().iter(world).map(|o| o.caster));
        casters.sort();
        casters
    };
    let flames = usize::from(spells::SPIRAL_FLAMES);
    app.update();
    let both = casters(&mut app);
    assert_eq!(both.iter().filter(|&&c| c == hero).count(), 2 + flames);
    assert_eq!(both.iter().filter(|&&c| c == priest).count(), 2 + flames);
    // The priest gone from the world, its objects end in the next frame; the hero's go on.
    app.world_mut().entity_mut(priest).despawn();
    app.update();
    assert_eq!(casters(&mut app), vec![hero; 2 + flames]);
}

/// A meteor heeds its caster as it lands alone (docs/re/effects.md, "Its landing's frames"): its
/// caster gone while it falls, it falls on and lands striking none, where another's strikes.
#[test]
fn a_meteor_falls_on_with_its_caster_gone_and_strikes_none() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .insert_resource(Dice(crate::seed::dice(64)))
        .init_resource::<Struck>()
        .add_message::<fight::Hit>()
        .add_message::<crate::sfx::Play>()
        .add_systems(Update, (meteor, collect).chain());
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let hero = app
        .world_mut()
        .spawn((GlobalTransform::IDENTITY, Body::standing(), health))
        .id();
    let priests: Vec<Entity> = (0..2)
        .map(|_| {
            let mut mind = ai::Mind::new(
                Vec3::ZERO,
                0x1,
                (false, false),
                None,
                [10.0, 20.0],
                (312, 10),
            );
            mind.side = 2;
            app.world_mut()
                .spawn((
                    GlobalTransform::from_translation(Vec3::new(500.0, 0.0, 0.0)),
                    mind,
                    health,
                ))
                .id()
        })
        .collect();
    for &caster in &priests {
        app.world_mut().spawn((
            Meteor {
                caster,
                at: Vec3::ZERO,
                damages: [1.0; 4],
                level: None,
                lands: 0.25,
            },
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
    }
    let meteors = |app: &mut App| {
        let world = app.world_mut();
        world.query::<&Meteor>().iter(world).count()
    };
    // The first priest gone as both fall: its meteor falls on.
    app.update();
    app.world_mut().entity_mut(priests[0]).despawn();
    app.update();
    assert_eq!(meteors(&mut app), 2);
    assert!(app.world().resource::<Struck>().0.is_empty());
    // Both land: the other priest's strikes the hero, the first's none.
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(meteors(&mut app), 0);
    assert_eq!(app.world().resource::<Struck>().0, vec![hero]);
}

#[test]
fn an_aura_that_follows_nothing_ends_idle_and_one_that_follows_its_bearer_not() {
    // docs/re/spawning.md, "The sectors' functions": the exit spares an effect whose system
    // follows (`0x1200`); docs/decisions/spawning.md, "Following effects go with their bearers".
    let mut world = World::new();
    let bearer = world.spawn_empty().id();
    let area = spells::area(spells::LIGHT).unwrap();
    let aura = |follows| Aura {
        caster: bearer,
        follows,
        reach: area.reach,
        classes: area.classes,
        damages: Some([1.0; 4]),
        gives: Vec::new(),
        key: spells::LIGHT,
        level: None,
        left: 4.0,
        cooldown: 0.5,
        strikes: Strikes::About,
    };
    let standing = world.spawn(aura(None)).id();
    let following = world.spawn(aura(Some(bearer))).id();
    world.flush();
    assert!(world.get::<crate::sectors::EndsIdle>(standing).is_some());
    assert!(world.get::<crate::sectors::EndsIdle>(following).is_none());
    // A pentagram ends idle by its kind.
    let pentagram = world
        .spawn(Pentagram {
            caster: bearer,
            damages: [1.0; 4],
            factor: 1.0,
            level: None,
            arms: 2.0,
            left: 30.0,
            slays: 0,
        })
        .id();
    assert!(world.get::<crate::sectors::EndsIdle>(pentagram).is_some());
}

#[test]
fn an_aura_of_a_bearer_off_the_timer_strikes_nothing_its_time_running_on() {
    // docs/re/effects.md, "The set-up: one system per type": a following effect stands off the
    // timer with its bearer's sector, its time running on, and strikes at once as it runs
    // again where its cooldown ran out.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .insert_resource(ground(None))
        .insert_resource(Dice(crate::seed::dice(64)))
        .init_resource::<Struck>()
        .add_message::<fight::Hit>()
        .add_message::<fight::Gift>()
        .add_systems(Update, (strike, collect).chain());
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let way = InTheWay {
        stands: ways::InTheWay {
            stops: true,
            hostile: true,
            creature: true,
        },
        level: None,
    };
    let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
    let hero = app
        .world_mut()
        .spawn((at(0.0), crate::hero::Body::standing(), health))
        .id();
    let goblin = ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [10.0, 20.0], (1, 10));
    let bearer = app
        .world_mut()
        .spawn((at(30.0), goblin, way, health, crate::sectors::OffTimer))
        .id();
    let area = spells::area(spells::LIGHT).unwrap();
    let aura = app
        .world_mut()
        .spawn((
            Aura {
                caster: bearer,
                follows: Some(bearer),
                reach: area.reach,
                classes: area.classes,
                damages: Some([1.0; 4]),
                gives: Vec::new(),
                key: spells::LIGHT,
                level: None,
                left: 30.0,
                cooldown: 0.0,
                strikes: Strikes::About,
            },
            Transform::default(),
        ))
        .id();
    for _ in 0..12 {
        app.update();
    }
    let left = |app: &App| app.world().get::<Aura>(aura).map(|aura| aura.left);
    assert!(app.world().resource::<Struck>().0.is_empty());
    assert!(
        left(&app).is_some_and(|left| left < 29.0),
        "{:?}",
        left(&app)
    );
    // Its bearer back on the timer, it strikes the hero at once.
    app.world_mut()
        .entity_mut(bearer)
        .remove::<crate::sectors::OffTimer>();
    app.update();
    assert_eq!(app.world().resource::<Struck>().0, [hero]);
}

#[test]
fn a_creatures_venom_strikes_the_hero_at_its_trap_factor() {
    // docs/re/arts.md, "The Dark Elf's"; docs/re/ai.md, "The dispatch and the common ground":
    // the ground's poison of 1052 strikes from its caster at the factor of the trap's throw
    // (`0x5AC6E9`), a creature's as the hero's.
    #[derive(Resource, Default)]
    struct Shares(Vec<(Entity, f32)>);
    fn shares(mut hits: MessageReader<fight::Hit>, mut shares: ResMut<Shares>) {
        shares
            .0
            .extend(hits.read().map(|hit| (hit.target, hit.share)));
    }
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .insert_resource(ground(None))
        .insert_resource(Dice(crate::seed::dice(64)))
        .init_resource::<Shares>()
        .add_message::<fight::Hit>()
        .add_message::<fight::Gift>()
        .add_systems(Update, (strike, shares).chain());
    let health = Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 0.0, 0.0));
    let hero = app
        .world_mut()
        .spawn((at(0.0), crate::hero::Body::standing(), health))
        .id();
    let lich = app
        .world_mut()
        .spawn((
            at(300.0),
            ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [10.0, 20.0], (1, 10)),
            health,
        ))
        .id();
    app.world_mut().spawn((
        Aura {
            caster: lich,
            follows: None,
            reach: opensacred_rules::arts::POISON_REACH,
            classes: &[],
            damages: Some([0.0, 0.0, 0.0, 5.0]),
            gives: Vec::new(),
            key: 1052,
            level: None,
            left: 10.0,
            cooldown: 0.0,
            strikes: Strikes::About,
        },
        TrapFactor(1.4),
        Transform::default(),
    ));
    app.update();
    assert_eq!(app.world().resource::<Shares>().0, [(hero, 1.4)]);
}

/// A hostile goblin's components at `at` with the health `current`, as the skulls and the disks
/// take their targets.
fn foe(at: Vec3, current: u32) -> impl Bundle {
    (
        Transform::from_translation(at),
        GlobalTransform::from_translation(at),
        InTheWay {
            stands: ways::InTheWay {
                stops: true,
                hostile: true,
                creature: true,
            },
            level: None,
        },
        ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [10.0, 20.0], (1, 10)),
        Health {
            current,
            most: 50,
            level: 1,
        },
    )
}

#[test]
fn a_skull_whose_target_is_taken_out_of_the_world_ends_and_one_whose_target_dies_flies_on() {
    // docs/re/effects.md, "Shaddar's slaves": the homing flight of the flag `0x10000` ends its
    // system at once at its target's stamp that differs, and drops a target that dies.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            33,
        )))
        .insert_resource(ground(None))
        .insert_resource(Dice(crate::spawning::Rng::of(0, 0, 0)))
        .add_systems(Update, skulls);
    let her = Vec3::new(500.0, 0.0, 500.0);
    let caster = app
        .world_mut()
        .spawn((
            Transform::from_translation(her),
            crate::hero::Body::standing(),
        ))
        .id();
    let [gone, stays] = [500.0, 900.0].map(|z| {
        app.world_mut()
            .spawn(foe(Vec3::new(2_000.0, 0.0, z), 50))
            .id()
    });
    let dead = app
        .world_mut()
        .spawn(foe(Vec3::new(2_000.0, 0.0, 1_300.0), 0))
        .id();
    let skull = |app: &mut App, target| {
        app.world_mut()
            .spawn((
                Skull {
                    caster,
                    target: Some(target),
                    direction: Vec3::Y,
                    curse: 1.0,
                    bleeds: 1.0,
                    left: 5.0,
                    level: None,
                },
                Transform::from_translation(her + Vec3::Y * 60.0),
            ))
            .id()
    };
    let skulls = [gone, stays, dead].map(|target| skull(&mut app, target));
    app.update();
    app.world_mut().despawn(gone);
    app.update();
    let lives = skulls.map(|skull| app.world().get_entity(skull).is_ok());
    assert_eq!(lives, [false, true, true]);
    // Without its caster, a skull flying at a living target ends too (docs/re/arts.md, "The
    // Vampiress's", 1033).
    app.world_mut().despawn(caster);
    app.update();
    let lives = skulls.map(|skull| app.world().get_entity(skull).is_ok());
    assert_eq!(lives, [false, false, false]);
}

#[test]
fn a_soul_and_a_hell_disk_whose_target_is_taken_out_of_the_world_end_and_a_purgatory_flies_on() {
    // docs/re/effects.md, "Shaddar's slaves": the homing flight of the flag `0x10000` ends its
    // system at once at its target's stamp that differs; the purgatory's way to its target (the
    // flag `0x20`) is not that flight.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            33,
        )))
        .insert_resource(ground(None))
        .insert_resource(Dice(crate::spawning::Rng::of(0, 0, 0)))
        .add_message::<fight::Hit>()
        .add_systems(Update, disk);
    let her = Vec3::new(500.0, 0.0, 500.0);
    let caster = app
        .world_mut()
        .spawn((
            GlobalTransform::from_translation(her),
            crate::hero::Body::standing(),
            Health {
                current: 50,
                most: 50,
                level: 1,
            },
        ))
        .id();
    let [gone, stays] = [500.0, 900.0].map(|z| {
        app.world_mut()
            .spawn(foe(Vec3::new(2_000.0, 0.0, z), 50))
            .id()
    });
    let disk = |app: &mut App, target, flight| {
        app.world_mut()
            .spawn((
                Disk {
                    caster,
                    target: Some(target),
                    last: None,
                    damages: [1.0; 4],
                    level: None,
                    left: 5.0,
                    cooldown: 0.0,
                    speed: spells::DISK_SPEED,
                    reach: spells::DISK_REACH,
                    all: false,
                    flight,
                },
                Transform::from_translation(her + Vec3::Y * 60.0),
            ))
            .id()
    };
    let soul = Flight::Soul {
        heading: Vec3::Y,
        turn: spells::SOULS_TURN,
    };
    let hell = Flight::HellDisk { heading: Vec3::Y };
    let disks = [
        (gone, soul),
        (gone, hell),
        (gone, Flight::Homes),
        (stays, soul),
        (stays, hell),
    ]
    .map(|(target, flight)| disk(&mut app, target, flight));
    app.update();
    app.world_mut().despawn(gone);
    app.update();
    let lives = disks.map(|disk| app.world().get_entity(disk).is_ok());
    assert_eq!(lives, [false, false, true, true, true]);
}

#[test]
fn a_banishing_circle_takes_at_its_cast_and_its_steps_only_the_creatures_on_its_floor() {
    // docs/decisions/arts.md, "Spells' zones on their caster's floor": `inside` is the test of
    // the circle's cast (`acting::act`) and of a creature's step onto a cell (`banish`).
    let floor = |n: u16| Some((7, 9, n));
    let zone = Banishing {
        centre: Vec3::ZERO,
        cell: crate::paths::cell_of(0.0, 0.0),
        level: floor(1),
        left: 10.0,
    };
    let near = Vec3::new(crate::iso::CELL, 0.0, 0.0);
    assert!(inside(&zone, near, floor(1)));
    assert!(!inside(&zone, near, floor(2)));
    assert!(!inside(&zone, near, None));
    assert!(!inside(
        &zone,
        Vec3::new(10.0 * crate::iso::CELL, 0.0, 0.0),
        floor(1)
    ));
}

/// A hostile goblin's components at `at` of the level `level`, as [`foe`]'s, for the spells that
/// weigh a creature's level.
fn foe_of_level(at: Vec3, level: u32) -> impl Bundle {
    let mut mind = ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [10.0, 20.0], (1, 10));
    mind.level = level;
    (
        Transform::from_translation(at),
        GlobalTransform::from_translation(at),
        InTheWay {
            stands: ways::InTheWay {
                stops: true,
                hostile: true,
                creature: true,
            },
            level: None,
        },
        mind,
        Health {
            current: 50,
            most: 50,
            level,
        },
    )
}

/// The middle of global cell `(x, y)` on the ground.
fn cell_middle(x: f32, y: f32) -> Vec3 {
    Vec3::new(
        (x + 0.5) * crate::iso::CELL,
        0.0,
        (y + 0.5) * crate::iso::CELL,
    )
}

/// An app of frames of a tenth of a second on the ground of [`ground`], with the spells' dice.
fn tenths() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .insert_resource(ground(None))
        .insert_resource(Dice(crate::seed::dice(64)));
    app
}

/// The timed effects of `id` on `creature`: their whole values, values, keys and seconds left.
fn timed_of(app: &App, creature: Entity, id: u32) -> Vec<(i32, f32, u32, f32)> {
    app.world()
        .get::<Effects>(creature)
        .map(|effects| {
            effects
                .timed()
                .iter()
                .filter(|timed| timed.effect.id == id)
                .map(|timed| {
                    (
                        timed.effect.whole,
                        timed.effect.value,
                        timed.effect.art,
                        timed.left,
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Effects holding `effect` for `seconds`.
fn holding(effect: Effect, seconds: f32) -> Effects {
    let mut effects = Effects::default();
    effects.add(effect, seconds);
    effects
}

#[test]
fn a_confusion_gives_each_hostile_in_its_reach_the_effect_14_or_13_of_its_casters_level_once_a_second()
 {
    // docs/re/arts.md, "The Dark Elf's", 1051: once a second each target within
    // `arts::CONFUSION_REACH` and its size, no boss nor champion, without the effect 13 or 14, takes by a coin the effect 14 or
    // 13 of the whole value the caster's level, keyed by no art, for `3·min(1, 5·L/M)` s, `M` the
    // target's level, and is stopped.
    use opensacred_rules::arts::{CONFUSION_REACH, DOMINATED, confusion_seconds};
    use opensacred_rules::spells::CONVERTED;
    let mut app = tenths();
    app.add_systems(Update, confusions);
    let x = |x: f32| Vec3::new(x, 0.0, 0.0);
    let world = app.world_mut();
    world.spawn((
        Confusion {
            spell_level: 2,
            caster_level: 7,
            level: None,
            left: 30.0,
            cooldown: 0.0,
        },
        Transform::default(),
    ));
    // Twelve walking within its reach, of the levels 4 and 20.
    let near: Vec<(Entity, u32)> = (0..12u8)
        .map(|k| {
            let level = if k % 2 == 0 { 4 } else { 20 };
            let at = Vec3::new(f32::from(k) * 10.0, 0.0, 50.0);
            let walk = crate::npcs::Walk::to(Vec3::X, None, 100.0);
            (world.spawn((foe_of_level(at, level), walk)).id(), level)
        })
        .collect();
    let sized = world
        .spawn((
            foe_of_level(x(CONFUSION_REACH + 30.0), 4),
            arrows::Size(50.0),
        ))
        .id();
    let beyond = world
        .spawn(foe_of_level(x(CONFUSION_REACH + arrows::size(0) + 10.0), 4))
        .id();
    let ranked = |rank| (foe_of_level(x(20.0), 4), fight::Ranked(rank));
    let boss = world.spawn(ranked(fight::Rank::Boss)).id();
    let champion = world.spawn(ranked(fight::Rank::Champion)).id();
    let under = |id| {
        (
            foe_of_level(x(30.0), 4),
            holding(Effect::new(id, 0.0), 20.0),
        )
    };
    let held = world.spawn(under(DOMINATED)).id();
    let turned = world.spawn(under(CONVERTED)).id();
    let friend = world.spawn(foe_of_level(x(40.0), 4)).id();
    if let Some(mut mind) = world.get_mut::<ai::Mind>(friend) {
        mind.side = 3;
    }
    app.update();
    let confused = |app: &App, creature| {
        [CONVERTED, DOMINATED]
            .into_iter()
            .flat_map(|id| {
                timed_of(app, creature, id)
                    .into_iter()
                    .map(move |(whole, _, art, left)| (id, whole, art, left))
            })
            .collect::<Vec<_>>()
    };
    let mut given = Vec::new();
    for &(creature, level) in &near {
        let effects = confused(&app, creature);
        assert_eq!(effects.len(), 1, "{effects:?}");
        let (id, whole, art, left) = effects[0];
        assert_eq!((whole, art), (7, 0));
        assert!((left - confusion_seconds(2, level)).abs() < 1e-6, "{left}");
        assert!(app.world().get::<crate::npcs::Walk>(creature).is_none());
        given.push(id);
    }
    // The coin gives either.
    assert!(given.contains(&CONVERTED) && given.contains(&DOMINATED));
    // The higher target's level, the shorter.
    assert!(confusion_seconds(2, 20) < confusion_seconds(2, 4));
    assert_eq!(confused(&app, sized).len(), 1);
    for creature in [beyond, boss, champion, friend] {
        assert!(confused(&app, creature).is_empty(), "{creature}");
    }
    for creature in [held, turned] {
        assert_eq!(confused(&app, creature).len(), 1, "{creature}");
    }
    // One that comes within its reach waits for its next second.
    let late = app.world_mut().spawn(foe_of_level(x(60.0), 4)).id();
    for _ in 0..5 {
        app.update();
    }
    assert!(confused(&app, late).is_empty());
    for _ in 0..7 {
        app.update();
    }
    assert_eq!(confused(&app, late).len(), 1);
}

#[test]
fn a_fogs_zone_holds_each_hostile_in_it_up_to_the_level_5l_plus_3_under_the_effect_13_while_it_stays()
 {
    // docs/re/arts.md, "The Dark Elf's", 1053: each creature hostile to the hero within the zone,
    // 4 cells along each axis about its cell, of a level up to `5·L + 3`, no boss nor champion,
    // takes the effect 13 for 1 s keyed by no art, again while it stays.
    use opensacred_rules::arts::DOMINATED;
    let mut app = tenths();
    app.add_systems(Update, fogs);
    let world = app.world_mut();
    world.spawn(Fog {
        cell: (10, 10),
        level: None,
        spell_level: 2,
        left: 30.0,
    });
    let bound = 5 * 2 + 3;
    let weak = world
        .spawn(foe_of_level(cell_middle(14.0, 10.0), bound))
        .id();
    let strong = world
        .spawn(foe_of_level(cell_middle(10.0, 10.0), bound + 1))
        .id();
    let outside = world.spawn(foe_of_level(cell_middle(15.0, 10.0), 1)).id();
    let ranked = |rank| {
        (
            foe_of_level(cell_middle(10.0, 12.0), 1),
            fight::Ranked(rank),
        )
    };
    let boss = world.spawn(ranked(fight::Rank::Boss)).id();
    let champion = world.spawn(ranked(fight::Rank::Champion)).id();
    let friend = world.spawn(foe_of_level(cell_middle(9.0, 9.0), 1)).id();
    if let Some(mut mind) = world.get_mut::<ai::Mind>(friend) {
        mind.side = 3;
    }
    // One whose effect is about to go and one whose effect holds on.
    let fog = Effect::new(DOMINATED, 0.0);
    let going = world
        .spawn((foe_of_level(cell_middle(6.0, 6.0), 1), holding(fog, 0.4)))
        .id();
    let staying = world
        .spawn((foe_of_level(cell_middle(6.0, 14.0), 1), holding(fog, 0.6)))
        .id();
    app.update();
    assert_eq!(timed_of(&app, weak, DOMINATED), [(0, 0.0, 0, 1.0)]);
    for creature in [strong, outside, boss, champion, friend] {
        assert!(timed_of(&app, creature, DOMINATED).is_empty(), "{creature}");
    }
    // Given again before it goes, while it stays.
    let again = timed_of(&app, going, DOMINATED);
    assert!(again.iter().any(|&(.., left)| left == 1.0), "{again:?}");
    assert_eq!(timed_of(&app, staying, DOMINATED), [(0, 0.0, 0, 0.6)]);
}

#[test]
fn a_banishing_circle_sends_away_a_hostile_that_steps_within_it_whatever_its_level_and_rank() {
    // docs/re/arts.md, "The Mage's other spells", the banishing circle: a creature hostile to the
    // hero that steps onto another cell within the zone runs again, its level and its rank not
    // tested, and the fear's symbol comes at it; docs/decisions/arts.md, "Banished run away from
    // the circle's centre".
    let mut app = tenths();
    app.add_systems(Update, banish);
    let centre = cell_middle(10.0, 10.0);
    let world = app.world_mut();
    world.spawn(Banishing {
        centre,
        cell: crate::paths::cell_of(centre.x, centre.z),
        level: None,
        left: 30.0,
    });
    let boss = world
        .spawn((
            foe_of_level(cell_middle(12.0, 10.0), 90),
            fight::Ranked(fight::Rank::Boss),
        ))
        .id();
    let stands = world.spawn(foe_of_level(cell_middle(8.0, 10.0), 1)).id();
    let friend = world.spawn(foe_of_level(cell_middle(12.0, 11.0), 1)).id();
    if let Some(mut mind) = world.get_mut::<ai::Mind>(friend) {
        mind.side = 3;
    }
    let outside = world.spawn(foe_of_level(cell_middle(16.0, 10.0), 1)).id();
    // The first frame sees their cells; then three step onto others.
    app.update();
    for (creature, to) in [
        (boss, cell_middle(13.0, 10.0)),
        (friend, cell_middle(13.0, 11.0)),
        (outside, cell_middle(17.0, 10.0)),
    ] {
        if let Some(mut at) = app.world_mut().get_mut::<Transform>(creature) {
            at.translation = to;
        }
    }
    app.update();
    app.update();
    let here = cell_middle(13.0, 10.0);
    let [x, z] = spells::banished_to([here.x, here.z], [centre.x, centre.z]);
    let target = |creature| {
        app.world()
            .get::<crate::npcs::Walk>(creature)
            .map(crate::npcs::Walk::target)
    };
    assert_eq!(target(boss), Some(Vec3::new(x, here.y, z)));
    for creature in [stands, friend, outside] {
        assert_eq!(target(creature), None, "{creature}");
    }
    let mut feared = app
        .world_mut()
        .query::<&crate::dark_sights::Sight>()
        .iter(app.world())
        .map(|sight| sight.bearer)
        .collect::<Vec<_>>();
    feared.dedup();
    assert_eq!(feared, [boss]);
}

#[test]
fn a_ring_of_frosts_zone_slows_each_hostile_in_it_for_1_s_again_doubled_for_a_boss_and_a_dragon() {
    // docs/re/arts.md, "The Mage's other spells", the ring of frost: in its zone of the kind 3
    // each creature hostile to the hero takes the effect 15 of `clamp(M/(15·L), 0.3, 0.8)` for
    // `spells::FROST_SLOWS_FOR`, again while it stays, doubled for a boss and again for the types
    // of the class 10.
    use opensacred_rules::fight::TIME;
    let mut app = tenths();
    app.add_systems(Update, frost);
    let world = app.world_mut();
    world.spawn(Frosting {
        cell: (10, 10),
        level: None,
        spell: 2,
        left: spells::FROST_LIFE,
    });
    let mut of_class = |at: Vec3, class: u8, boss: bool| {
        let creature = world.spawn(foe_of_level(at, 12)).id();
        if let Some(mut mind) = world.get_mut::<ai::Mind>(creature) {
            mind.class = class;
        }
        if boss {
            world
                .entity_mut(creature)
                .insert(fight::Ranked(fight::Rank::Boss));
        }
        creature
    };
    let goblin = of_class(cell_middle(13.0, 7.0), 0, false);
    let boss = of_class(cell_middle(10.0, 10.0), 0, true);
    let dragon = of_class(cell_middle(7.0, 13.0), 10, false);
    let outside = of_class(cell_middle(10.0, 15.0), 0, false);
    let friend = of_class(cell_middle(11.0, 11.0), 0, false);
    if let Some(mut mind) = world.get_mut::<ai::Mind>(friend) {
        mind.side = 3;
    }
    app.update();
    let key = u32::from(spells::FROST_RING);
    let slowed = spells::frost_slow(2, 12, false, false);
    let held = spells::FROST_SLOWS_FOR;
    assert!((slowed - 12.0 / 30.0).abs() < 1e-6, "{slowed}");
    assert_eq!(timed_of(&app, goblin, TIME), [(0, slowed, key, held)]);
    for creature in [boss, dragon] {
        assert_eq!(
            timed_of(&app, creature, TIME),
            [(0, 2.0 * slowed, key, held)]
        );
    }
    for creature in [outside, friend] {
        assert!(timed_of(&app, creature, TIME).is_empty(), "{creature}");
    }
    // While its slow holds, none more; once it is gone, it is given again.
    app.update();
    assert_eq!(timed_of(&app, goblin, TIME).len(), 1);
    app.world_mut().entity_mut(goblin).remove::<Effects>();
    app.update();
    assert_eq!(timed_of(&app, goblin, TIME), [(0, slowed, key, held)]);
}

/// The first table's record of the spell `id`, of the values `values` and no damage.
fn spell_record(id: u16, values: [[u16; 2]; 3]) -> opensacred_data::tables::Spell {
    opensacred_data::tables::Spell {
        id,
        name: 0,
        description: 0,
        short_description: 0,
        icon: String::new(),
        sprites: [0; 3],
        launch: 5,
        regeneration: [10, 2],
        effects: [[0, 0]; 13],
        values,
        caps: [0; 3],
        element: 0,
        classes: 0,
        flags: 0,
    }
}

/// An app of [`tenths`] that carries out the hero's spells of the first table's `record`, its
/// hero standing at the origin: the app and the hero.
fn acting(record: opensacred_data::tables::Spell) -> (App, Entity) {
    let mut app = tenths();
    app.insert_resource(crate::arts::HeroArts {
        tables: std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: vec![record],
            weapon_arts: Vec::new(),
        }),
        ..default()
    })
    .init_resource::<crate::fight::Rules>()
    .init_resource::<fight::Experience>()
    .add_message::<Acts>()
    .add_message::<crate::bolts::Launch>()
    .add_message::<crate::sfx::Play>()
    .add_message::<crate::sfx::PlayAt>()
    .add_message::<fight::Hit>()
    .add_systems(Update, act);
    let hero = app
        .world_mut()
        .spawn((
            Transform::default(),
            GlobalTransform::default(),
            Body::standing(),
        ))
        .id();
    (app, hero)
}

/// The spell `spell` of the level 1 that `hero` makes on itself, carried out at a frame of `app`.
fn cast(app: &mut App, hero: Entity, spell: u16) {
    app.world_mut().write_message(Acts {
        caster: hero,
        spell,
        target: hero,
        point: Vec3::ZERO,
        level: 1,
    });
    app.update();
}

/// The creatures that the auras in `app` follow, sorted.
fn followed(app: &mut App) -> Vec<Entity> {
    let mut followed: Vec<Entity> = app
        .world_mut()
        .query::<&Aura>()
        .iter(app.world())
        .filter_map(|aura| aura.follows)
        .collect();
    followed.sort_unstable();
    followed
}

#[test]
fn a_banishing_circles_cast_sends_off_those_in_it_up_to_5l_plus_3_and_marks_each_hostile_in_it() {
    // docs/re/arts.md, "The Mage's other spells", the banishing circle: at its cast each creature
    // within the zone of a level up to `5·L + 3`, no boss nor champion, runs; each that the zone
    // takes, hostile to the hero, gets the fear's symbol at its place, whether it runs or not.
    let (mut app, hero) = acting(spell_record(spells::BANISHING, [[23, 2], [0, 0], [0, 0]]));
    let bound = 5 + 3;
    let world = app.world_mut();
    let near = |x: f32| cell_middle(x, 0.0);
    let weak = world.spawn(foe_of_level(near(2.0), bound)).id();
    let strong = world.spawn(foe_of_level(near(3.0), bound + 1)).id();
    let champion = world
        .spawn((
            foe_of_level(near(1.0), 1),
            fight::Ranked(fight::Rank::Champion),
        ))
        .id();
    let outside = world.spawn(foe_of_level(near(6.0), 1)).id();
    let friend = world.spawn(foe_of_level(near(2.0), 1)).id();
    if let Some(mut mind) = world.get_mut::<ai::Mind>(friend) {
        mind.side = 3;
    }
    cast(&mut app, hero, spells::BANISHING);
    let banished = |creature| app.world().get::<Banished>(creature).is_some();
    assert!(banished(weak));
    for creature in [strong, champion, outside, friend] {
        assert!(!banished(creature), "{creature}");
    }
    let mut feared = app
        .world_mut()
        .query::<&crate::dark_sights::Sight>()
        .iter(app.world())
        .map(|sight| sight.bearer)
        .collect::<Vec<_>>();
    feared.sort_unstable();
    let mut marked = vec![weak, strong, champion];
    marked.sort_unstable();
    assert_eq!(feared, marked);
}

#[test]
fn the_choir_takes_the_living_hostiles_in_its_reach_of_no_big_type_and_not_under_it() {
    // docs/re/arts.md, "The Daemon's spells", 66: of the creatures alive and hostile within
    // `spells::CHOIR_REACH` of her, those of no big type and without its effect each take the effect 35 keyed by
    // 66, an object following it, and the effect 15 of `clamp(2M/(15·L), 0.5, 1)`.
    use opensacred_rules::fight::TIME;
    let (mut app, hero) = acting(spell_record(spells::CHOIR, [[19, 1], [0, 0], [0, 0]]));
    let x = |x: f32| Vec3::new(x, 0.0, 0.0);
    let world = app.world_mut();
    let taken = world.spawn(foe_of_level(x(100.0), 5)).id();
    let big = world.spawn(foe_of_level(x(50.0), 5)).id();
    if let Some(mut mind) = world.get_mut::<ai::Mind>(big) {
        mind.big = true;
    }
    let key = u32::from(spells::CHOIR);
    let under = world
        .spawn((
            foe_of_level(x(60.0), 5),
            holding(
                Effect {
                    art: key,
                    ..Effect::new(BORNE, 0.0)
                },
                10.0,
            ),
        ))
        .id();
    let dead = world.spawn(foe_of_level(x(70.0), 5)).id();
    if let Some(mut health) = world.get_mut::<Health>(dead) {
        health.current = 0;
    }
    let far = world
        .spawn(foe_of_level(x(spells::CHOIR_REACH + 1.0), 5))
        .id();
    let friend = world.spawn(foe_of_level(x(80.0), 5)).id();
    if let Some(mut mind) = world.get_mut::<ai::Mind>(friend) {
        mind.side = 3;
    }
    let other_floor = world.spawn(foe_of_level(x(100.0), 5)).id();
    if let Some(mut way) = world.get_mut::<InTheWay>(other_floor) {
        way.level = Some((0, 0, 1));
    }
    cast(&mut app, hero, spells::CHOIR);
    assert_eq!(followed(&mut app), [taken]);
    let seconds = fight_seconds(20);
    assert_eq!(timed_of(&app, taken, BORNE), [(0, 0.0, key, seconds)]);
    let slows = spells::choir_slows(5, false, 1);
    assert_eq!(timed_of(&app, taken, TIME), [(0, slows, key, seconds)]);
    for creature in [big, dead, far, friend, other_floor] {
        assert!(timed_of(&app, creature, BORNE).is_empty(), "{creature}");
    }
    assert_eq!(timed_of(&app, under, BORNE).len(), 1);
}

#[test]
fn the_choir_takes_the_20_nearest_her_of_those_it_may_take() {
    let (mut app, hero) = acting(spell_record(spells::CHOIR, [[19, 1], [0, 0], [0, 0]]));
    let world = app.world_mut();
    let mut taken: Vec<Entity> = (0..25u8)
        .rev()
        .map(|k| {
            let at = Vec3::new(20.0 + 5.0 * f32::from(k), 0.0, 0.0);
            (k, world.spawn(foe_of_level(at, 5)).id())
        })
        .filter(|&(k, _)| usize::from(k) < spells::CHOIR_MOST)
        .map(|(_, creature)| creature)
        .collect();
    taken.sort_unstable();
    cast(&mut app, hero, spells::CHOIR);
    assert_eq!(followed(&mut app), taken);
}

#[test]
fn changeling_gathers_hostiles_on_the_casters_floor_alone() {
    // docs/re/arts.md, "The Wood Elf's spells", 36 (#5401): the changeling takes living hostiles
    // on the caster's floor alone (`0x525C8C`), passing over those on another floor within reach.
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    let floor = Some((0, 0, 1));
    let same = world.spawn(foe_of_level(Vec3::X * 100.0, 5)).id();
    world.get_mut::<InTheWay>(same).unwrap().level = floor;
    let below = world.spawn(foe_of_level(Vec3::X * 50.0, 5)).id();
    let dead = world.spawn(foe_of_level(Vec3::X * 60.0, 5)).id();
    world.get_mut::<InTheWay>(dead).unwrap().level = floor;
    world.get_mut::<Health>(dead).unwrap().current = 0;
    type Hearers<'w, 's> = Query<
        'w,
        's,
        (
            Entity,
            &'static GlobalTransform,
            &'static ai::Mind,
            Option<&'static Effects>,
            Option<&'static arrows::Size>,
        ),
        (Without<Body>, Without<Dies>),
    >;
    let found = world
        .run_system_once(
            move |hearers: Hearers<'_, '_>,
                  sent: Query<(&GlobalTransform, &crate::crowd::InTheWay, Option<&Combat>)>,
                  targets: Query<(&mut Health, Option<&ai::Mind>, Option<&fight::Ranked>)>,
                  animals: Query<(), With<Changeling>>| {
                acting::changeling_candidates(
                    Vec3::ZERO,
                    floor,
                    &hearers,
                    &sent,
                    &targets,
                    &animals,
                )
            },
        )
        .unwrap();
    let ids: Vec<Entity> = found.into_iter().map(|c| c.id).collect();
    assert_eq!(ids, [same]);
    assert!(!ids.contains(&below));
}

#[test]
fn a_kill_raises_the_calls_value_and_a_tentacle_at_the_tentacles_level_and_a_creatures_kill_neither()
 {
    // docs/re/arts.md, "The Daemon's spells": each of her kills raises the call of death's value
    // by `(w − 1000·(value − 1))/3000` (62); under the tentacles each raises a tentacle at the
    // corpse, which takes for its level the whole value of her effect 41, its seconds `v₁` at it
    // and its sink, its damages the record's at it (65); the kill's block asks for her kill.
    let doom = spell_record(spells::DOOM, [[24, 1], [840, 60], [56, 4]]);
    let mut tentacles = spell_record(spells::TENTACLES, [[44, 1], [10, 0], [0, 0]]);
    tentacles.effects[2] = [2, 1];
    tentacles.effects[3] = [4, 3];
    let mut world = World::new();
    world.insert_resource(crate::arts::HeroArts {
        tables: std::sync::Arc::new(opensacred_data::tables::Arts {
            spells: vec![doom.clone(), tentacles.clone()],
            weapon_arts: Vec::new(),
        }),
        ..default()
    });
    world.init_resource::<Messages<crate::sfx::PlayAt>>();
    world.add_observer(killed);
    let mut effects = Effects::default();
    for (effect, seconds) in spells::daemons(&doom, 2)
        .into_iter()
        .chain(spells::daemons(&tentacles, 3))
    {
        effects.add(effect, seconds);
    }
    let hero = world.spawn((Body::standing(), effects)).id();
    let doomed = |world: &World| {
        world
            .get::<Effects>(hero)
            .and_then(|effects| {
                effects
                    .timed()
                    .iter()
                    .find(|timed| timed.effect.id == spells::DOOMED)
            })
            .map(|timed| timed.effect.value)
    };
    let word = u16::try_from(spells::value(&doom, 1, 2)).unwrap();
    let corpse = Vec3::new(300.0, 0.0, 200.0);
    let victim = world.spawn(GlobalTransform::from_translation(corpse)).id();
    world.entity_mut(victim).insert(Dies::default());
    world.flush();
    assert_eq!(doomed(&world), Some(spells::doom_kills(1.0, word)));
    let sounds: Vec<(Option<u32>, Vec3)> = world
        .resource::<Messages<crate::sfx::PlayAt>>()
        .iter_current_update_messages()
        .map(|play| match play.sound {
            crate::sfx::Of::Id(id) => (Some(id), play.point),
            _ => (None, play.point),
        })
        .collect();
    assert_eq!(sounds, [(Some(DOOM_KILL_SOUND), corpse)]);
    let raised: Vec<(Aura, Tentacle, Vec3)> = world
        .query::<(&Aura, &Tentacle, &Transform)>()
        .iter(&world)
        .map(|(aura, tentacle, at)| (aura.clone(), *tentacle, at.translation))
        .collect();
    assert_eq!(raised.len(), 1);
    let (aura, tentacle, at) = &raised[0];
    assert_eq!(*at, corpse);
    assert_eq!(aura.caster, hero);
    assert_eq!(aura.reach, spells::TENTACLE_REACH);
    assert_eq!(aura.damages, Some(bolt_damages(&tentacles, 3, [1.0; 4])));
    assert_eq!(aura.left, spells::tentacle_seconds(&tentacles, 3));
    assert_eq!(
        tentacle.stands,
        fight_seconds(spells::value(&tentacles, 1, 3))
    );
    // A creature's kill raises neither.
    let by_creature = world.spawn(GlobalTransform::default()).id();
    let mut dies = Dies::default();
    dies.by_creature = true;
    world.entity_mut(by_creature).insert(dies);
    world.flush();
    assert_eq!(doomed(&world), Some(spells::doom_kills(1.0, word)));
    assert_eq!(world.query::<&Tentacle>().iter(&world).count(), 1);
}

#[test]
fn a_gust_cast_on_a_follower_strikes_from_the_follower() {
    // docs/re/arts.md, "The objects' hits", 826 (#5397): the gust strikes from its bearer,
    // whereas other following auras such as fire skin strike from their caster.
    let mut app = tenths();
    app.insert_resource(crate::terrain::Heights::default())
        .insert_resource(Dice(crate::seed::dice(0)))
        .add_message::<fight::Hit>()
        .add_message::<fight::Gift>()
        .add_systems(Update, strike);
    let world = app.world_mut();
    let hero = world
        .spawn((
            GlobalTransform::default(),
            Body::standing(),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    let follower_at = Vec3::new(300.0, 0.0, 0.0);
    let follower = world
        .spawn(GlobalTransform::from_translation(follower_at))
        .id();
    let foe = world
        .spawn(foe_of_level(follower_at + Vec3::X * 20.0, 1))
        .id();
    let spawn_aura = |world: &mut World, key: u16| {
        let area = spells::area(key).expect("area spell");
        world.spawn((
            Aura {
                caster: hero,
                follows: Some(follower),
                reach: area.reach,
                classes: area.classes,
                damages: Some([10.0, 0.0, 0.0, 0.0]),
                gives: Vec::new(),
                key,
                level: None,
                left: 10.0,
                cooldown: 0.0,
                strikes: Strikes::About,
            },
            Transform::from_translation(follower_at),
        ));
    };
    spawn_aura(world, spells::GUST);
    spawn_aura(world, FIRE_SKIN);
    app.update();
    let hits: Vec<(Entity, Entity)> = app
        .world_mut()
        .resource_mut::<Messages<fight::Hit>>()
        .drain()
        .map(|hit| (hit.attacker, hit.target))
        .collect();
    assert_eq!(hits.len(), 2);
    assert!(hits.contains(&(follower, foe)));
    assert!(hits.contains(&(hero, foe)));
}

#[test]
fn a_hellfire_strikes_none_with_no_hostile_near_the_hero() {
    // docs/re/arts.md, "The Daemon's spells", 64 (`0x5AFF86`, `0x5A870F`): with no hostile within
    // 800 of the hero and 1,300 of the hellfire, the update hands an empty list and it strikes no
    // creature, even one within 300 of its point.
    let mut app = tenths();
    app.insert_resource(crate::terrain::Heights::default())
        .insert_resource(Dice(crate::seed::dice(0)))
        .add_message::<fight::Hit>()
        .add_message::<fight::Gift>()
        .add_systems(Update, strike);
    let world = app.world_mut();
    let hero = world
        .spawn((
            GlobalTransform::from_translation(Vec3::ZERO),
            Body::standing(),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    let fire_at = Vec3::new(900.0, 0.0, 0.0);
    // 100 from the hellfire's point, 1,000 from the hero (outside HELLFIRE_HERO = 800).
    let _far_foe = world
        .spawn(foe_of_level(Vec3::new(1_000.0, 0.0, 0.0), 1))
        .id();
    world.spawn((
        Aura {
            caster: hero,
            follows: None,
            reach: 0.0,
            classes: &[],
            damages: Some([10.0, 10.0, 0.0, 0.0]),
            gives: Vec::new(),
            key: spells::HELLFIRE,
            level: None,
            left: 20.0,
            cooldown: 0.0,
            strikes: Strikes::OneAtRandom,
        },
        Transform::from_translation(fire_at),
    ));
    // Run over three beats of 1 s (35 tenths).
    for _ in 0..35 {
        app.update();
    }
    let hits: Vec<fight::Hit> = app
        .world_mut()
        .resource_mut::<Messages<fight::Hit>>()
        .drain()
        .collect();
    assert!(hits.is_empty());
}

#[test]
fn irritation_and_conversion_show_their_sight_on_bosses_and_champions_without_holding_them() {
    // docs/re/arts.md, "The Seraphim's spells" (`0x524196`, `0x5242D3`): irritation (18) and
    // conversion (19) spawn their sights on bosses and champions while withholding the action 7
    // effect; conversion refuses big creatures whole.
    use opensacred_rules::arts::DOMINATED;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(crate::arts::HeroArts {
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: vec![
                    spell_record(IRRITATION, [[14, 1], [0, 0], [0, 0]]),
                    spell_record(CONVERSION, [[14, 1], [0, 0], [0, 0]]),
                ],
                weapon_arts: Vec::new(),
            }),
            ..default()
        })
        .init_resource::<fight::Rules>()
        .init_resource::<fight::Experience>()
        .insert_resource(Dice(crate::seed::dice(1)))
        .insert_resource(crate::terrain::Heights::row(&[0x40; 4]))
        .add_message::<Acts>()
        .add_message::<crate::bolts::Launch>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .add_message::<fight::Hit>()
        .add_systems(Update, act);
    let world = app.world_mut();
    let caster = world.spawn((Transform::default(), Body::standing())).id();
    let boss = world
        .spawn((
            foe_of_level(Vec3::X * 50.0, 5),
            fight::Ranked(fight::Rank::Boss),
        ))
        .id();
    let champion = world
        .spawn((
            foe_of_level(Vec3::X * 60.0, 5),
            fight::Ranked(fight::Rank::Champion),
        ))
        .id();
    let big = world.spawn(foe_of_level(Vec3::X * 70.0, 5)).id();
    world.get_mut::<ai::Mind>(big).unwrap().big = true;
    let common = world.spawn(foe_of_level(Vec3::X * 80.0, 5)).id();
    for (spell, target) in [
        (IRRITATION, boss),
        (CONVERSION, champion),
        (CONVERSION, big),
        (IRRITATION, common),
    ] {
        world.write_message(Acts {
            caster,
            target,
            spell,
            level: 1,
            point: Vec3::ZERO,
        });
    }
    app.update();
    // Boss gets burning sight (816) for v0 * f = 15 / (5 - 1) = 3.75 s and no effect 13.
    assert!(timed_of(&app, boss, DOMINATED).is_empty());
    // Champion gets conversion sight (806) for 15 s and no effect 14.
    assert!(timed_of(&app, champion, spells::CONVERTED).is_empty());
    // Big creature gets neither sight nor effect 14 from conversion.
    assert!(timed_of(&app, big, spells::CONVERTED).is_empty());
    // Common hostile gets both sight and effect 13.
    assert!(!timed_of(&app, common, DOMINATED).is_empty());
    let sights = crate::holding_sights::unmade(app.world_mut());
    assert!(sights.iter().any(|&(burning, target, secs)| {
        burning && target == boss && (secs - 3.75).abs() < 1e-5
    }));
    assert!(sights.iter().any(|&(burning, target, secs)| {
        !burning && target == champion && (secs - 15.0).abs() < 1e-5
    }));
    assert!(!sights.iter().any(|&(_, target, _)| target == big));
    assert!(
        sights
            .iter()
            .any(|&(burning, target, _)| burning && target == common)
    );
}

#[test]
fn frost_and_fog_zones_skip_creatures_off_the_timer() {
    // docs/re/arts.md, "The Mage's other spells" / "The Dark Elf's": a creature off the timer in
    // an idle sector takes no zone effect from ring of frost or fog.
    use opensacred_rules::arts::DOMINATED;
    use opensacred_rules::fight::TIME;
    let mut app = tenths();
    app.add_systems(Update, (frost, fogs));
    let world = app.world_mut();
    world.spawn(Frosting {
        cell: (10, 10),
        level: None,
        spell: 2,
        left: spells::FROST_LIFE,
    });
    world.spawn(Fog {
        cell: (10, 10),
        level: None,
        spell_level: 2,
        left: 30.0,
    });
    let idle = world
        .spawn((
            foe_of_level(cell_middle(10.0, 10.0), 5),
            crate::sectors::OffTimer,
        ))
        .id();
    let active = world.spawn(foe_of_level(cell_middle(10.0, 10.0), 5)).id();
    app.update();
    assert!(timed_of(&app, idle, TIME).is_empty());
    assert!(timed_of(&app, idle, DOMINATED).is_empty());
    assert!(!timed_of(&app, active, TIME).is_empty());
    assert!(!timed_of(&app, active, DOMINATED).is_empty());
}

#[test]
fn the_teleport_emits_base_triggers_for_cells_along_its_line() {
    // docs/re/arts.md, "The Mage's other spells" (`0x522742`, message `0x45`): for the local hero
    // each point tested along the teleport line triggers its cell's base triggers.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(crate::arts::HeroArts {
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: vec![spell_record(spells::TELEPORT, [[80, 10], [0, 0], [0, 0]])],
                weapon_arts: Vec::new(),
            }),
            ..default()
        })
        .init_resource::<fight::Rules>()
        .init_resource::<fight::Experience>()
        .insert_resource(Dice(crate::seed::dice(1)))
        .insert_resource(crate::terrain::Heights::row(&[0x40; 8]))
        .add_message::<Acts>()
        .add_message::<crate::bolts::Launch>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .add_message::<fight::Hit>()
        .add_message::<crate::scripts::CellTrigger>()
        .add_systems(Update, act);
    let world = app.world_mut();
    let start = cell_middle(1.0, 0.0);
    let end = cell_middle(5.0, 0.0);
    let hero = world
        .spawn((Transform::from_translation(start), Body::standing()))
        .id();
    world.write_message(Acts {
        caster: hero,
        target: hero,
        spell: spells::TELEPORT,
        level: 1,
        point: end,
    });
    app.update();
    let triggered: Vec<(i32, i32)> = app
        .world_mut()
        .resource_mut::<Messages<crate::scripts::CellTrigger>>()
        .drain()
        .map(|trigger| trigger.cell)
        .collect();
    assert!(triggered.contains(&(1, 0)), "{triggered:?}");
    assert!(triggered.contains(&(3, 0)), "{triggered:?}");
    assert!(triggered.contains(&(5, 0)), "{triggered:?}");
}

#[test]
fn a_fire_spiral_flame_stops_at_a_stair_and_turns_on_over_water() {
    // docs/re/arts.md, "The Mage's other spells" (`0x636D70`, `0x636D20`, `0x775A70`): a flame
    // carried onto a cell of ground `0x46` strikes that frame's creature and then no more, its
    // place fixed; one over `0x42` turns on.
    use crate::fire_skins::Look;
    use opensacred_data::world::{Cell, SIDE, Sector};
    let make_heights = |ground: u8| {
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
        let mut heights = crate::terrain::Heights::default();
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
    let run = |ground: u8| {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                250,
            )))
            .insert_resource(make_heights(ground))
            .add_message::<fight::Hit>()
            .add_systems(Update, spiral);
        let centre = cell_middle(10.0, 10.0);
        let caster = app
            .world_mut()
            .spawn((
                GlobalTransform::from_translation(centre),
                Body::standing(),
                Health {
                    current: 50,
                    most: 50,
                    level: 1,
                },
            ))
            .id();
        let flame = app
            .world_mut()
            .spawn((
                Flame {
                    caster,
                    centre,
                    index: 0,
                    angle: 0.0,
                    grows: 0.0,
                    damages: [10.0, 0.0, 0.0, 0.0],
                    level: None,
                    left: 10.0,
                    cooldown: 0.0,
                    stopped: false,
                },
                Transform::from_translation(centre),
                Look::Spiral { creature: false },
            ))
            .id();
        // Frame 0 (MinimalPlugins dt = 0) places the flame at `centre`; put one hostile right
        // there to catch tick 0's strike before the cell check stops it on `0x46`.
        app.world_mut().spawn(foe_of_level(centre, 1));
        app.update();
        let first_hits = app
            .world_mut()
            .resource_mut::<Messages<fight::Hit>>()
            .drain()
            .count();
        let pos_after_first = app.world().get::<Transform>(flame).unwrap().translation;
        let look_after_first = app.world().get::<Look>(flame).is_some();
        // One step later (0.25 s < FIRE_CIRCLE_LIVES): a stopped flame stays alive at its fixed
        // place while its last particles burn out; an unstopped one moves on.
        app.update();
        let pos_after_step = app.world().get::<Transform>(flame).unwrap().translation;
        let mut later_hits = app
            .world_mut()
            .resource_mut::<Messages<fight::Hit>>()
            .drain()
            .count();
        // Advance 2 more seconds (past BEAT and FIRE_CIRCLE_LIVES).
        for _ in 0..8 {
            app.update();
            later_hits += app
                .world_mut()
                .resource_mut::<Messages<fight::Hit>>()
                .drain()
                .count();
        }
        let pos_after_later = app
            .world()
            .get::<Transform>(flame)
            .map(|transform| transform.translation);
        (
            first_hits,
            look_after_first,
            pos_after_first,
            pos_after_step,
            later_hits,
            pos_after_later,
        )
    };
    // On `0x46` (stair): strikes on the frame it lands, loses `Look`, stays fixed while burning
    // out, strikes no more, and despawns after `FIRE_CIRCLE_LIVES`.
    let (stair_hits, stair_look, stair_pos, stair_step_pos, stair_later_hits, stair_later_pos) =
        run(0x46);
    assert_eq!(stair_hits, 1);
    assert!(!stair_look);
    assert_eq!(stair_step_pos, stair_pos);
    assert_eq!(stair_later_hits, 0);
    assert!(stair_later_pos.is_none());
    // On `0x42` (water): keeps `Look`, keeps turning to a new position, and stays alive.
    let (water_hits, water_look, water_pos, water_step_pos, _water_later_hits, water_later_pos) =
        run(0x42);
    assert_eq!(water_hits, 1);
    assert!(water_look);
    assert!((water_step_pos - water_pos).length() > 1.0);
    let water_later_pos = water_later_pos.expect("water flame stays alive");
    assert!((water_later_pos - water_pos).length() > 1.0);
}

#[test]
fn teleport_spell_preserves_caster_floor_two_through_arrival() {
    let floor2 = Some((0, 0, 2));
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            200,
        )))
        .insert_resource(crate::arts::HeroArts {
            tables: std::sync::Arc::new(opensacred_data::tables::Arts {
                spells: vec![spell_record(spells::TELEPORT, [[400, 10], [0, 0], [0, 0]])],
                weapon_arts: Vec::new(),
            }),
            ..default()
        })
        .init_resource::<fight::Rules>()
        .init_resource::<fight::Experience>()
        .insert_resource(Dice(crate::seed::dice(1)))
        .insert_resource(crate::terrain::tests::two_floors())
        .add_message::<Acts>()
        .add_message::<crate::bolts::Launch>()
        .add_message::<crate::sfx::Play>()
        .add_message::<crate::sfx::PlayAt>()
        .add_message::<fight::Hit>()
        .add_message::<crate::teleports::Arrives>()
        .add_systems(Update, (act, teleport).chain());
    let start = cell_middle(4.0, 5.0);
    let end = cell_middle(6.0, 5.0);
    let hero = app
        .world_mut()
        .spawn((
            Transform::from_translation(start),
            Body::standing_on(floor2),
        ))
        .id();
    app.world_mut().write_message(Acts {
        caster: hero,
        target: hero,
        spell: spells::TELEPORT,
        level: 1,
        point: end,
    });
    app.update();
    assert_eq!(
        app.world().get::<Teleporting>(hero).map(|tp| tp.level),
        Some(floor2)
    );
    app.world_mut()
        .write_message(crate::teleports::Arrives(hero));
    app.update();
    assert!(app.world().get::<Teleporting>(hero).is_none());
    let body = app.world().get::<Body>(hero).unwrap();
    assert_eq!(body.level(), floor2);
    assert!(!body.just_placed());
}
