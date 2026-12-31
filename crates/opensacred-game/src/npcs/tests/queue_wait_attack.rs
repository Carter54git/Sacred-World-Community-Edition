//! Tests of `ScriptQueue` `Wait` `deaf`/target/combat/completion (`#6025`), queued `0x66` walks
//! and `SetCinemaMode` `Act::Halt` (`#6026`), `Attack` signed-key target filtering (`#6027`),
//! `SetCV` sector/horse/big level caps (`#6065`), and queued `Attack` art target liveness/hostility
//! and `CPOS:` place-target handling (`#6076`).

use bevy::asset::AssetApp;
use bevy::prelude::{AssetPlugin, Messages, MinimalPlugins, World};

use super::*;

fn empty_streamer() -> Streamer {
    Streamer::empty(std::sync::Arc::new(crate::sectors::Shared {
        assets: std::path::PathBuf::new(),
        world: opensacred_data::world::World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: Vec::new(),
            assembled_from: Vec::new(),
        },
        sprites: opensacred_data::world::Sprites {
            sprites: Vec::new(),
        },
        tables: crate::tables::Tables::new(&std::path::PathBuf::new()),
        shadows: None,
    }))
}

#[test]
fn wait_0x5f_keeps_deaf_until_end_and_non_wait_or_0x58_queues_keep_deaf() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps)
        .add_observer(hear_again);

    let emerging_mind = || {
        let mut mind = ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 140.0],
            (76, 2),
        );
        mind.thinks.emerges();
        mind
    };
    let now = app
        .world()
        .resource::<Time<bevy::time::Real>>()
        .elapsed_secs_f64();

    // (1) Emerging deaf creature on `Wait 0x5F` keeps `deaf` while waiting, clears it on end.
    let timed = app
        .world_mut()
        .spawn((
            Transform::default(),
            emerging_mind(),
            ScriptQueue(
                [Queued::Wait {
                    other: None,
                    until: Until::Time(now + 100.0),
                }]
                .into(),
            ),
        ))
        .id();
    // (2) Emerging deaf creature on a non-`Wait` queue keeps `deaf` after queue completion.
    let non_wait = app
        .world_mut()
        .spawn((
            Transform::default(),
            emerging_mind(),
            ScriptQueue([Queued::Sound(1)].into()),
        ))
        .id();
    // (3) Emerging deaf creature on `Wait 0x58` (`Until::Mode`) keeps `deaf` on end.
    let mode_wait = app
        .world_mut()
        .spawn((
            Transform::default(),
            emerging_mind(),
            ScriptQueue(
                [Queued::Wait {
                    other: None,
                    until: Until::Mode,
                }]
                .into(),
            ),
        ))
        .id();

    app.update();
    assert!(app.world().get::<ai::Mind>(timed).unwrap().thinks.deaf());
    assert!(app.world().get::<ScriptQueue>(timed).is_some());
    assert!(app.world().get::<ai::Mind>(non_wait).unwrap().thinks.deaf());
    assert!(app.world().get::<ScriptQueue>(non_wait).is_none());
    assert!(
        app.world()
            .get::<ai::Mind>(mode_wait)
            .unwrap()
            .thinks
            .deaf()
    );
    assert!(app.world().get::<ScriptQueue>(mode_wait).is_none());

    // Advance timed deadline into the past: `Wait 0x5F` ends and clears `deaf`.
    app.world_mut().get_mut::<ScriptQueue>(timed).unwrap().0[0] = Queued::Wait {
        other: None,
        until: Until::Time(now - 1.0),
    };
    app.update();
    assert!(!app.world().get::<ai::Mind>(timed).unwrap().thinks.deaf());
    assert!(app.world().get::<ScriptQueue>(timed).is_none());
}

#[test]
fn wait_distinguishes_missing_target_from_hero_and_tracks_hero_and_npc_combat() {
    let op = |tag, value| Operand { tag, value };
    // Parser distinguishes missing second `0x01` (`None`) from `"HERO"` (`Some("hero")`).
    let missing = played(
        WAIT,
        &[op(0x01, Value::Str("w".into())), op(0x59, Value::Marker)],
        true,
        0.0,
    )
    .unwrap();
    assert_eq!(missing.act, Act::Wait(None, Until::Fights));
    let on_hero = played(
        WAIT,
        &[
            op(0x01, Value::Str("w".into())),
            op(0x01, Value::Str("HERO".into())),
            op(0x59, Value::Marker),
        ],
        true,
        0.0,
    )
    .unwrap();
    assert_eq!(on_hero.act, Act::Wait(Some("hero".into()), Until::Fights));

    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);

    let hero = app
        .world_mut()
        .spawn((
            hero::Body::standing(),
            crate::attack::Attack::ordered(Entity::PLACEHOLDER),
        ))
        .id();
    let npc_maker = app
        .world_mut()
        .spawn((
            ScriptName("caster".into()),
            Transform::default(),
            crate::creature_arts::Makes::for_test(10, hero, false),
        ))
        .id();
    let wait_missing = app
        .world_mut()
        .spawn((
            Transform::default(),
            ScriptQueue(
                [Queued::Wait {
                    other: None,
                    until: Until::Fights,
                }]
                .into(),
            ),
        ))
        .id();
    let wait_hero = app
        .world_mut()
        .spawn((
            Transform::default(),
            ScriptQueue(
                [Queued::Wait {
                    other: Some("hero".into()),
                    until: Until::Fights,
                }]
                .into(),
            ),
        ))
        .id();
    let wait_npc = app
        .world_mut()
        .spawn((
            Transform::default(),
            ScriptQueue(
                [Queued::Wait {
                    other: Some("caster".into()),
                    until: Until::Fights,
                }]
                .into(),
            ),
        ))
        .id();

    app.update();
    // Missing second name ends immediately even while hero attacks.
    assert!(app.world().get::<ScriptQueue>(wait_missing).is_none());
    // `Wait 0x59 HERO` holds while hero attacks, and `Wait 0x59 caster` holds while `Makes`.
    assert!(app.world().get::<ScriptQueue>(wait_hero).is_some());
    assert!(app.world().get::<ScriptQueue>(wait_npc).is_some());

    // End hero attack and NPC `Makes`: both waits now end.
    app.world_mut()
        .entity_mut(hero)
        .remove::<crate::attack::Attack>();
    app.world_mut()
        .entity_mut(npc_maker)
        .remove::<crate::creature_arts::Makes>();
    app.update();
    assert!(app.world().get::<ScriptQueue>(wait_hero).is_none());
    assert!(app.world().get::<ScriptQueue>(wait_npc).is_none());
}

#[test]
fn queue_step_completion_spares_makes_clears_active_and_clears_hero_attack() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, (take_steps, take_hero_steps));

    let hero = app
        .world_mut()
        .spawn((
            hero::Body::standing(),
            Transform::default(),
            crate::attack::Attack::ordered(Entity::PLACEHOLDER),
            ScriptQueue([Queued::Sound(1), Queued::Sound(2)].into()),
        ))
        .id();

    // Creature with `Makes` (AI state 11): queue completion spares its fight/AI state.
    let mut making_mind = ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [70.0, 140.0],
        (76, 2),
    );
    assert!(making_mind.send_at_hero());
    let maker = app
        .world_mut()
        .spawn((
            Transform::default(),
            making_mind,
            crate::creature_arts::Makes::for_test(10, hero, false),
            ScriptQueue([Queued::Sound(1), Queued::Sound(2)].into()),
        ))
        .id();

    // Creature in AI state 2 (`active`): queue completion clears `active`.
    let mut active_mind = ai::Mind::new(
        Vec3::ZERO,
        0x8,
        (false, false),
        None,
        [70.0, 140.0],
        (76, 3),
    );
    active_mind.active = true;
    let active = app
        .world_mut()
        .spawn((
            Transform::default(),
            active_mind,
            ScriptQueue([Queued::Sound(1), Queued::Sound(2)].into()),
        ))
        .id();

    app.update();
    assert!(app.world().get::<crate::attack::Attack>(hero).is_none());
    assert!(app.world().get::<ai::Mind>(maker).unwrap().fighting());
    assert!(!app.world().get::<ai::Mind>(active).unwrap().active);
    assert!(app.world().get::<ai::Mind>(active).unwrap().idle());
}

#[test]
fn queued_0x66_walk_stays_walk_across_6_plus_orders_and_cinema_halt_clears_hero_attack() {
    let op = |tag, value| Operand { tag, value };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_resource::<Heights>()
        .init_resource::<AreaChanges>()
        .init_resource::<Morphs>()
        .init_resource::<ScriptAttacks>()
        .init_resource::<crate::creature_casts::PendingCasts>()
        .init_resource::<fight::Experience>()
        .init_resource::<crate::scripts::WorldRecords>()
        .init_resource::<WorldTick>()
        .insert_resource(hero::Hero::new(
            String::new(),
            [String::new(), String::new(), String::new()],
            Vec3::ZERO,
        ))
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::scripts::Partikel>()
        .add_message::<crate::cast_sights::ScriptSights>()
        .add_message::<crate::pickup::Taken>()
        .add_message::<sfx::Play>()
        .insert_resource(empty_streamer())
        .insert_resource(bare_npcs())
        .add_systems(
            Update,
            (
                script_records,
                take_steps.after(script_records),
                take_hero_steps.after(script_records),
            ),
        );

    let npc = app
        .world_mut()
        .spawn((
            ScriptName("walker".into()),
            Transform::from_translation(Vec3::ZERO),
            ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 3)),
        ))
        .id();
    let hero_ent = app
        .world_mut()
        .spawn((
            hero::Body::standing(),
            Transform::from_translation(Vec3::ZERO),
            crate::attack::Attack::ordered(Entity::PLACEHOLDER),
        ))
        .id();

    // 1. `SetCinemaMode` (`Act::Halt`) clears `Attack` when hero's queue is empty, and queued
    // `0x66` walks stay at walk gait on hero (`Gait::Walk`) and NPC across 6+ orders.
    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0 = vec![
        Record {
            kind: SET_CINEMA_MODE,
            body: Body::Operands(Vec::new()),
        },
        // Prior walk on NPC to (10, 0) followed by `0x66` walk to (500, 0).
        Record {
            kind: NPC_GOTO,
            body: Body::Operands(vec![
                op(0x01, Value::Str("walker".into())),
                op(0x04, Value::I32x3([10, 0, 0])),
            ]),
        },
        Record {
            kind: NPC_GOTO,
            body: Body::Operands(vec![
                op(0x01, Value::Str("walker".into())),
                op(0x04, Value::I32x3([500, 0, 0])),
                op(0x66, Value::Marker),
            ]),
        },
        // Hero `0x66` walk to (500, 0).
        Record {
            kind: NPC_GOTO,
            body: Body::Operands(vec![
                op(0x01, Value::Str("HERO".into())),
                op(0x04, Value::I32x3([500, 0, 0])),
                op(0x66, Value::Marker),
            ]),
        },
        Record {
            kind: SET_PLAY_MODE,
            body: Body::Operands(Vec::new()),
        },
    ];
    app.world_mut().resource_mut::<WorldTick>().seconds = None;
    app.update();
    // `SetCinemaMode` halted the hero and removed `Attack` before the hero's walk queued.
    assert!(app.world().get::<crate::attack::Attack>(hero_ent).is_none());

    // Simulate NPC arriving at the first walk's destination so the second (`0x66`) walk begins
    // far from where it was queued.
    let first_target = iso::ground(10.5, 0.5);
    app.world_mut()
        .get_mut::<Transform>(npc)
        .unwrap()
        .translation = first_target;
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    // Hero's `0x66` walk sets `Gait::Walk`.
    assert_eq!(app.world().resource::<hero::Hero>().gait, hero::Gait::Walk);

    // Run 8 standing orders of the NPC's `0x66` walk while advancing 2 units each tick so
    // `counted` resets `orders` past 6 without dropping: every order must stay at walk speed.
    for step in 1..=8 {
        app.world_mut().entity_mut(npc).remove::<Walk>();
        app.world_mut()
            .get_mut::<Transform>(npc)
            .unwrap()
            .translation = first_target + Vec3::X * (step as f32 * 2.0);
        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
        app.update();
        let walk = app
            .world()
            .get::<Walk>(npc)
            .expect("0x66 walk still active after moving");
        assert!(!walk.runs(), "order {step} flipped 0x66 walk to run");
        assert!((walk.speed - 70.0).abs() < 1e-4);
    }
}

#[test]
fn attack_and_cast_by_ignore_signed_negative_target_keys() {
    let op = |tag, value| Operand { tag, value };
    assert!(!attack_finds("res:endgegner_10252_a"));
    assert!(attack_finds("res:17001"));

    let plain_bad_target = Record {
        kind: ATTACK,
        body: Body::Operands(vec![
            op(0x01, Value::Str("res:17001".into())),
            op(0x01, Value::Str("res:ENDGEGNER_10252_A".into())),
        ]),
    };
    assert!(script_attacks(&[plain_bad_target]).is_empty());

    let cast_bad_target = [
        op(0x01, Value::Str("res:17001".into())),
        op(0x01, Value::Str("res:ENDGEGNER_10252_A".into())),
        op(ART, Value::Str("ECS_METEOR".into())),
    ];
    assert_eq!(cast_by(&cast_bad_target, &Places::default()), None);
}

#[test]
fn set_cv_caps_sector_highest_horse_250_and_spares_big_boss() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let mut npcs = bare_npcs();
    // Sector (0, 0) cap: highest = 20 (Bronze `LevelKap = 0`).
    npcs.values.insert(
        (0, 0),
        spawning::SpawnValues {
            density: 0,
            lowest: 1,
            highest: 20,
        },
    );
    app.insert_resource(npcs);

    let spawn_one = |app: &mut App, name: &str, class: u8, big: bool, rank: fight::Rank, lvl| {
        let mut mind = ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, true),
            None,
            [70.0, 180.0],
            (76, class),
        );
        mind.big = big;
        let health = fight::Health {
            current: 100,
            most: 100,
            level: lvl,
        };
        app.world_mut()
            .spawn((
                ScriptName(name.into()),
                Transform::from_translation(iso::ground(5.0, 5.0)),
                mind,
                health,
                fight::Combat(opensacred_rules::fight::Combat {
                    attack: 10.0,
                    defence: 10.0,
                    damage: [[1.0, 2.0], [0.0; 2], [0.0; 2], [0.0; 2]],
                    resistance: [0.0; 4],
                    damping: [0; 4],
                    speed: 100.0,
                    pace: 100.0,
                    multipliers: [1.0; 4],
                    resistance_factors: [1.0; 4],
                    spells: [1.0; 4],
                    cast: opensacred_rules::fight::CAST_SPEED,
                    attributes: [0.0; 6],
                    attribute_blue: 0,
                    attack_factor: 1.0,
                    defence_factor: 1.0,
                    attack_base: 10.0,
                    defence_base: 10.0,
                }),
                Arms {
                    base: fight::Base::default(),
                    plain: false,
                    model: String::new(),
                    holding: Vec::new(),
                    worn: Vec::new(),
                    mounted: false,
                },
                Npc {
                    gltf: Handle::default(),
                    model: String::new(),
                    names: ClipNames::default(),
                    graph: None,
                    player: None,
                    hands_empty: true,
                    instrument: None,
                    hits: Hits {
                        class: 0,
                        share: 1.0,
                    },
                    pace: 1.0,
                    time: 1.0,
                    stilled: None,
                },
                fight::Ranked(rank),
            ))
            .id()
    };

    let common = spawn_one(&mut app, "common", 2, false, fight::Rank::Common, 50);
    let horse = spawn_one(
        &mut app,
        "horse",
        opensacred_rules::horses::CLASS,
        false,
        fight::Rank::Common,
        280,
    );
    let big_boss = spawn_one(&mut app, "big_boss", 2, true, fight::Rank::Boss, 80);

    set_values(
        app.world_mut(),
        &[
            ("common".into(), 0, 10),
            ("horse".into(), 0, 10),
            ("big_boss".into(), 0, 10),
        ],
    );

    assert_eq!(app.world().get::<fight::Health>(common).unwrap().level, 20);
    assert_eq!(app.world().get::<fight::Health>(horse).unwrap().level, 250);
    assert_eq!(
        app.world().get::<fight::Health>(big_boss).unwrap().level,
        80
    );
}

#[test]
fn queued_cast_checks_target_liveness_and_hostility_and_cpos_casts_as_place() {
    let op = |tag, value| Operand { tag, value };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_resource::<Heights>()
        .init_resource::<AreaChanges>()
        .init_resource::<Morphs>()
        .init_resource::<ScriptAttacks>()
        .init_resource::<crate::creature_casts::PendingCasts>()
        .init_resource::<fight::Experience>()
        .init_resource::<crate::scripts::WorldRecords>()
        .init_resource::<WorldTick>()
        .add_message::<crate::scripts::ScriptLine>()
        .add_message::<crate::scripts::Partikel>()
        .add_message::<crate::cast_sights::ScriptSights>()
        .add_message::<crate::pickup::Taken>()
        .add_message::<sfx::Play>()
        .insert_resource(empty_streamer())
        .insert_resource(bare_npcs())
        .add_systems(Update, (script_records, take_steps.after(script_records)));

    let make_mind = |side: u8| {
        let mut mind = ai::Mind::new(Vec3::ZERO, 0x1, (false, true), None, [70.0, 180.0], (76, 2));
        mind.side = side;
        mind
    };

    // Peaceful target (side 3), dead hostile target (side 2 + Dies), living hostile target (side 2).
    let peaceful = app
        .world_mut()
        .spawn((
            ScriptName("friend".into()),
            Transform::from_translation(Vec3::new(100.0, 0.0, 0.0)),
            make_mind(3),
            fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
        ))
        .id();
    let dead_foe = app
        .world_mut()
        .spawn((
            ScriptName("dead_foe".into()),
            Transform::from_translation(Vec3::new(120.0, 0.0, 0.0)),
            make_mind(2),
            Dies::fallen(),
            fight::Health {
                current: 0,
                most: 50,
                level: 1,
            },
        ))
        .id();
    let live_foe = app
        .world_mut()
        .spawn((
            ScriptName("live_foe".into()),
            Transform::from_translation(Vec3::new(140.0, 0.0, 0.0)),
            make_mind(2),
            fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
        ))
        .id();

    let caster_peaceful = app
        .world_mut()
        .spawn((
            ScriptName("c_peace".into()),
            Transform::default(),
            make_mind(3),
            ScriptQueue(
                [Queued::Cast {
                    cast: crate::creature_casts::ScriptCast::new(
                        26,
                        peaceful,
                        Vec3::new(100.0, 0.0, 0.0),
                    ),
                    begun: false,
                }]
                .into(),
            ),
        ))
        .id();
    let caster_dead = app
        .world_mut()
        .spawn((
            ScriptName("c_dead".into()),
            Transform::default(),
            make_mind(3),
            ScriptQueue(
                [Queued::Cast {
                    cast: crate::creature_casts::ScriptCast::new(
                        26,
                        dead_foe,
                        Vec3::new(120.0, 0.0, 0.0),
                    ),
                    begun: false,
                }]
                .into(),
            ),
        ))
        .id();
    let caster_hostile = app
        .world_mut()
        .spawn((
            ScriptName("c_hostile".into()),
            Transform::default(),
            make_mind(3),
            ScriptQueue(
                [Queued::Cast {
                    cast: crate::creature_casts::ScriptCast::new(
                        26,
                        live_foe,
                        Vec3::new(140.0, 0.0, 0.0),
                    ),
                    begun: false,
                }]
                .into(),
            ),
        ))
        .id();
    let caster_cpos = app
        .world_mut()
        .spawn((
            ScriptName("c_cpos".into()),
            Transform::default(),
            make_mind(3),
        ))
        .id();

    // `0x04 = CPOS:friend` under anim mode queues a place-targeted `ScriptCast`
    // (`target == Entity::PLACEHOLDER`) that runs even though `friend` is peaceful.
    app.world_mut()
        .resource_mut::<crate::scripts::WorldRecords>()
        .0 = vec![
        Record {
            kind: SET_ANIM_MODE,
            body: Body::Operands(Vec::new()),
        },
        Record {
            kind: ATTACK,
            body: Body::Operands(vec![
                op(0x01, Value::Str("c_cpos".into())),
                op(0x04, Value::Name("CPOS:friend".into())),
                op(ART, Value::Str("ECS_METEOR".into())),
            ]),
        },
        Record {
            kind: SET_PLAY_MODE,
            body: Body::Operands(Vec::new()),
        },
    ];

    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();

    // Peaceful and dead targets dropped without inserting `ScriptCast`.
    assert!(
        app.world()
            .get::<crate::creature_casts::ScriptCast>(caster_peaceful)
            .is_none()
    );
    assert!(app.world().get::<ScriptQueue>(caster_peaceful).is_none());
    assert!(
        app.world()
            .get::<crate::creature_casts::ScriptCast>(caster_dead)
            .is_none()
    );
    assert!(app.world().get::<ScriptQueue>(caster_dead).is_none());
    // Living hostile target inserted `ScriptCast`.
    let hostile_cast = app
        .world()
        .get::<crate::creature_casts::ScriptCast>(caster_hostile)
        .expect("living hostile target casts");
    assert_eq!(hostile_cast.target, live_foe);
    // `CPOS:friend` cast inserted `ScriptCast` with `Entity::PLACEHOLDER` at `friend`'s position.
    let cpos_cast = app
        .world()
        .get::<crate::creature_casts::ScriptCast>(caster_cpos)
        .expect("CPOS place cast runs on peaceful creature position");
    assert_eq!(cpos_cast.target, Entity::PLACEHOLDER);
    assert_eq!(
        crate::paths::cell_of(cpos_cast.point.x, cpos_cast.point.z),
        crate::paths::cell_of(100.0, 0.0)
    );
}

fn strike_app() -> (
    App,
    Handle<AnimationGraph>,
    AnimationNodeIndex,
    Handle<AnimationClip>,
) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<AnimationClip>()
        .init_asset::<AnimationGraph>()
        .init_asset::<Gltf>()
        .insert_resource(WorldTick::default())
        .insert_resource(hero::GameSpeed(1.0))
        .insert_resource(crate::motions::Factors::default())
        .insert_resource(crate::motions::Releases::default())
        .insert_resource(Npcs::bare(&[]))
        .add_message::<fight::Hit>()
        .add_message::<arrows::Loose>()
        .add_message::<crate::bolts::Fire>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::sfx::Gunfire>()
        .add_message::<crate::voices::Speak>();
    let mut clip = AnimationClip::default();
    clip.set_duration(1.0);
    let clip_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip);
    let mut graph = AnimationGraph::new();
    let attack_node = graph.add_clip(clip_handle.clone(), 1.0, graph.root);
    let graph_handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    (app, graph_handle, attack_node, clip_handle)
}

fn striking_npc(
    app: &mut App,
    graph: Handle<AnimationGraph>,
    node: AnimationNodeIndex,
    clip: Handle<AnimationClip>,
    strikes: Strikes,
    arms: Option<Arms>,
    level: crate::terrain::Level,
) -> (Entity, Entity) {
    let mut player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions.play(&mut player, node, Duration::ZERO);
    let player_entity = app
        .world_mut()
        .spawn((player, transitions, AnimationGraphHandle(graph.clone())))
        .id();
    let npc = Npc {
        graph: Some(Clips {
            graph,
            idle: node,
            walk: None,
            run: None,
            fly: None,
            stance: None,
            idle_again: node,
            stance_again: None,
            talk: None,
            fun: [None; 4],
            attacks: vec![(node, clip, [0.5, 0.0])],
            dying: Vec::new(),
            scripted: HashMap::new(),
            layered: None,
        }),
        ..Npc::with_player(player_entity)
    };
    let mut entity = app.world_mut().spawn((
        npc,
        strikes,
        GlobalTransform::default(),
        crowd::InTheWay::of(0, 0, level),
        ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 180.0],
            (76, 1),
        ),
    ));
    if let Some(arms) = arms {
        entity.insert(arms);
    }
    (entity.id(), player_entity)
}

#[test]
fn npc_bow_speaks_attack_on_arrow_release_while_gun_and_bolt_speak_none() {
    let (mut app, graph, node, clip) = strike_app();
    let target = app.world_mut().spawn(GlobalTransform::default()).id();
    let gun_arms = Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: vec![(
            InHand {
                hand: Hand::Right,
                item: 7999,
                category: WEAPON,
                kind: Some(GUNS[0]),
            },
            None,
        )],
        worn: Vec::new(),
        mounted: false,
    };

    let (bow_npc, bow_player) = striking_npc(
        &mut app,
        graph.clone(),
        node,
        clip.clone(),
        Strikes::shot(target, 0, 1.0),
        Some(Arms::holding_bow(1234)),
        None,
    );
    let (_, gun_player) = striking_npc(
        &mut app,
        graph.clone(),
        node,
        clip.clone(),
        Strikes::shot(target, 0, 1.0),
        Some(gun_arms),
        None,
    );
    let (_, bolt_player) = striking_npc(
        &mut app,
        graph,
        node,
        clip,
        Strikes::shot(target, 0, 1.0)
            .bolts(Some(opensacred_rules::arts::Bolt::Railgun))
            .firing(Some(opensacred_rules::arts::Bolt::Railgun)),
        None,
        None,
    );

    // First frame begins clips; no ATTACK voice yet.
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.world_mut().run_system_cached(striking::strike).unwrap();
    let speaks: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<crate::voices::Speak>>()
        .drain()
        .collect();
    assert!(speaks.is_empty(), "{speaks:?}");

    // Advance all three past release fraction 0.5: only the bow NPC speaks ATTACK.
    for player in [bow_player, gun_player, bolt_player] {
        if let Some(active) = app
            .world_mut()
            .get_mut::<AnimationPlayer>(player)
            .unwrap()
            .animation_mut(node)
        {
            active.seek_to(0.6);
        }
    }
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.world_mut().run_system_cached(striking::strike).unwrap();
    let speaks: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<crate::voices::Speak>>()
        .drain()
        .collect();
    assert_eq!(
        speaks,
        [crate::voices::Speak {
            speaker: bow_npc,
            group: crate::voices::ATTACK,
        }]
    );
}

#[test]
fn npc_melee_swing_and_hit_suppressed_for_dead_or_other_floor_target() {
    let run_case = |spawn_target: fn(&mut World) -> Entity| -> (usize, usize) {
        let (mut app, graph, node, clip) = strike_app();
        let target = spawn_target(app.world_mut());
        let (_, player) = striking_npc(
            &mut app,
            graph,
            node,
            clip,
            Strikes::at(target, 0),
            None,
            None,
        );
        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
        app.world_mut().run_system_cached(striking::strike).unwrap();
        app.world_mut()
            .get_mut::<AnimationPlayer>(player)
            .unwrap()
            .animation_mut(node)
            .unwrap()
            .seek_to(0.6);
        app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
        app.world_mut().run_system_cached(striking::strike).unwrap();
        let blows = app
            .world_mut()
            .resource_mut::<Messages<crate::sfx::Blow>>()
            .drain()
            .count();
        let hits = app
            .world_mut()
            .resource_mut::<Messages<fight::Hit>>()
            .drain()
            .count();
        (blows, hits)
    };

    // Living target on same floor gets both Blow::Swing and fight::Hit.
    assert_eq!(
        run_case(|world| {
            world
                .spawn((
                    GlobalTransform::default(),
                    fight::Health {
                        current: 50,
                        most: 50,
                        level: 1,
                    },
                    crowd::InTheWay::of(0, 0, None),
                ))
                .id()
        }),
        (1, 1)
    );
    // Target with `Dies` emits neither.
    assert_eq!(
        run_case(|world| {
            world
                .spawn((
                    GlobalTransform::default(),
                    fight::Health {
                        current: 50,
                        most: 50,
                        level: 1,
                    },
                    Dies::default(),
                    crowd::InTheWay::of(0, 0, None),
                ))
                .id()
        }),
        (0, 0)
    );
    // Target with zero health emits neither.
    assert_eq!(
        run_case(|world| {
            world
                .spawn((
                    GlobalTransform::default(),
                    fight::Health {
                        current: 0,
                        most: 50,
                        level: 1,
                    },
                    crowd::InTheWay::of(0, 0, None),
                ))
                .id()
        }),
        (0, 0)
    );
    // Target on another floor emits neither.
    assert_eq!(
        run_case(|world| {
            world
                .spawn((
                    GlobalTransform::default(),
                    fight::Health {
                        current: 50,
                        most: 50,
                        level: 1,
                    },
                    crowd::InTheWay::of(0, 0, Some((0, 0, 1))),
                ))
                .id()
        }),
        (0, 0)
    );
    // Hero target on another floor emits neither.
    assert_eq!(
        run_case(|world| {
            world
                .spawn((
                    GlobalTransform::default(),
                    fight::Health {
                        current: 50,
                        most: 50,
                        level: 1,
                    },
                    hero::Body::standing_on(Some((0, 0, 1))),
                ))
                .id()
        }),
        (0, 0)
    );
}

#[test]
fn npc_gun_fires_immediate_hit_without_blow_shot_or_arrow() {
    let (mut app, graph, node, clip) = strike_app();
    let target = app.world_mut().spawn(GlobalTransform::default()).id();
    let gun_arms = Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: vec![(
            InHand {
                hand: Hand::Right,
                item: 7999,
                category: WEAPON,
                kind: Some(GUNS[0]),
            },
            None,
        )],
        worn: Vec::new(),
        mounted: false,
    };
    let (gun_npc, gun_player) = striking_npc(
        &mut app,
        graph,
        node,
        clip,
        Strikes::shot(target, 0, 1.0),
        Some(gun_arms),
        None,
    );

    // Clip start emits Gunfire and an immediate ranged Hit (`0x4DD331`), with no arrow release.
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.world_mut().run_system_cached(striking::strike).unwrap();
    let fires: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<crate::sfx::Gunfire>>()
        .drain()
        .collect();
    assert_eq!(fires.len(), 1);
    assert_eq!(fires[0].shooter, gun_npc);
    let hits: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<fight::Hit>>()
        .drain()
        .collect();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].attacker, gun_npc);
    assert_eq!(hits[0].target, target);
    assert!(hits[0].ranged);
    assert!(
        app.world()
            .get::<Strikes>(gun_npc)
            .unwrap()
            .release
            .is_none()
    );

    // Advance past clip release fraction 0.5: neither Blow::Shot nor arrows::Loose is emitted.
    if let Some(active) = app
        .world_mut()
        .get_mut::<AnimationPlayer>(gun_player)
        .unwrap()
        .animation_mut(node)
    {
        active.seek_to(0.6);
    }
    app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
    app.world_mut().run_system_cached(striking::strike).unwrap();
    let blows: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<crate::sfx::Blow>>()
        .drain()
        .collect();
    assert!(
        !blows
            .iter()
            .any(|b| matches!(*b, crate::sfx::Blow::Shot { .. })),
        "{blows:?}"
    );
    let shots: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<arrows::Loose>>()
        .drain()
        .collect();
    assert!(shots.is_empty(), "{shots:?}");
}

#[test]
fn mounted_striker_updates_mount_facing_across_ticks_as_target_moves() {
    // docs/re/horses.md, "Fighting from horseback" (`0x4E65D5`, `0x4DD645`): while `Strikes`
    // plays, a mounted NPC turns its mount by `mount_facing` on each tick as the target moves.
    use opensacred_rules::horses::MountTurn;

    for ranged in [false, true] {
        let (mut app, graph, node, clip) = strike_app();
        let target = app
            .world_mut()
            .spawn(GlobalTransform::from_xyz(100.0, 0.0, 0.0))
            .id();
        let horse = app
            .world_mut()
            .spawn((
                GlobalTransform::default(),
                ai::Mind::new(
                    Vec3::ZERO,
                    0,
                    (false, false),
                    None,
                    [100.0, 200.0],
                    (minds::BLACK_HORSE, 4),
                ),
            ))
            .id();
        let strikes = if ranged {
            Strikes::shot(target, 0, 1.0)
        } else {
            Strikes::at(target, 0)
        };
        let (rider, _) = striking_npc(&mut app, graph, node, clip, strikes, None, None);
        let mut rider_mind = ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (ranged, false),
            None,
            [100.0, 200.0],
            (minds::BLACK_RIDER, 2),
        );
        rider_mind.thinks.rides = true;
        app.world_mut().entity_mut(rider).insert((
            Transform::default(),
            rider_mind,
            crate::riding::Seat::Riding {
                horse,
                speeds: [100.0, 200.0],
                offset: Vec3::ZERO,
            },
        ));
        let turn = if ranged {
            MountTurn::Shot
        } else {
            MountTurn::Strike
        };
        for moved in [Vec3::new(0.0, 0.0, 120.0), Vec3::new(-90.0, 0.0, 60.0)] {
            *app.world_mut().get_mut::<GlobalTransform>(target).unwrap() =
                GlobalTransform::from_translation(moved);
            app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
            app.world_mut().run_system_cached(striking::strike).unwrap();
            let expected =
                crate::riding::mount_facing(moved, turn, (minds::BLACK_RIDER, minds::BLACK_HORSE))
                    .unwrap();
            let actual = app.world().get::<Transform>(rider).unwrap().rotation;
            assert!(
                actual.dot(expected).abs() > 0.999,
                "ranged={ranged} moved={moved:?} actual={actual:?} expected={expected:?}"
            );
        }
    }
}
