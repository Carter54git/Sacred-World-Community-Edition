use bevy::ecs::system::RunSystemOnce;
use opensacred_data::world::{Cell, SIDE, Sector};

use super::*;

#[test]
fn the_heros_first_attack_clip_plays_four_times_in_five_by_the_clients_rolls() {
    // docs/re/motions.md, "The heroes' own cases": a roll of `rand()/32767`, the first clip
    // above 0.2, one of the others by a second roll at or below it.
    let mut dice = opensacred_rules::spawning::Rng::of(3, 5, 7);
    let rolls: Vec<f32> = (0..50_000).map(|_| dice.unit()).collect();
    assert!(rolls.iter().all(|roll| (0.0..=1.0).contains(roll)));
    assert!(rolls.iter().any(|&roll| roll < 0.001));
    assert!(rolls.iter().any(|&roll| roll > 0.999));
    let firsts = (0..10_000)
        .filter(|_| {
            let first = dice.unit();
            minds::hero_attack(5, first, || dice.unit()) == 0
        })
        .count();
    assert!((7_800..8_200).contains(&firsts), "{firsts}");
}

#[test]
fn a_ctrl_click_on_the_ground_alone_strikes_the_air_with_no_tick_of_a_decision() {
    // docs/re/fight.md, "The hero's attack": the click's first tick takes the attack action.
    let attack = |target: Option<Entity>, at_once| Attack {
        target,
        point: Vec3::ZERO,
        at_once,
        ends: false,
        held: true,
        asked: true,
        spoke: false,
        phase: Phase::Ordered,
        special: None,
        goes_on: false,
    };
    assert!(attack(None, true).in_the_air());
    // A Ctrl click on a creature, and a click with no Ctrl, decide first.
    assert!(!attack(Some(Entity::from_raw_u32(7).unwrap()), true).in_the_air());
    assert!(!attack(None, false).in_the_air());
}

/// Sector (0, 0) walked on, but for the column of cells 3.
fn walled() -> crate::terrain::Heights {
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
    heights
}

/// The centre of the cell `(x, y)` on the ground.
fn at_cell(x: f32, y: f32) -> Vec3 {
    crate::iso::ground(x + 0.5, y + 0.5)
}

/// The strike of the hero's gun's shot from the cell (5, 5) at `target` standing at `at`, its
/// model's muzzle a bone of it where `muzzle`, the terrain [`walled`] where `terrain`.
fn gun_struck(
    muzzle: bool,
    terrain: bool,
    (target, at): (bool, Option<Vec3>),
) -> Option<(fight::Hit, Entity, Entity)> {
    let mut world = World::new();
    if terrain {
        world.insert_resource(walled());
    }
    let hero = world.spawn(GlobalTransform::default()).id();
    let arm = world.spawn(ChildOf(hero)).id();
    if muzzle {
        world.spawn((
            Name::new("Canon_fx01"),
            GlobalTransform::from_translation(Vec3::Y * 100.0),
            ChildOf(arm),
        ));
    }
    let foe = world.spawn_empty().id();
    let shot = world
        .run_system_once(move |sight: GunSight| {
            gun_strike(
                hero,
                (at_cell(5.0, 5.0), None),
                (target.then_some(foe), at),
                1.0,
                &sight,
            )
        })
        .ok()??;
    Some((shot, hero, foe))
}

#[test]
fn a_guns_shot_strikes_its_target_in_its_line_of_sight_where_its_model_has_the_muzzle() {
    // docs/re/fight.md, "The archers", "A gun's shot": the attack action's plain hit at its
    // target, at range, where the gun's model has its muzzle and a line of sight or flight
    // leads to the target; nothing flies.
    let (hit, hero, foe) =
        gun_struck(true, true, (true, Some(at_cell(9.0, 5.0)))).expect("it strikes");
    assert_eq!(
        hit,
        fight::Hit {
            attacker: hero,
            target: foe,
            share: 1.0,
            ranged: true,
            art: None,
            fixed: None,
            kind: fight::Kind::Plain,
            word: fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
        }
    );
    // A target beyond the wall, a model without the muzzle's bone, or a shot at no creature,
    // a Ctrl click on the ground's: no strike.
    assert!(gun_struck(true, true, (true, Some(at_cell(1.0, 5.0)))).is_none());
    assert!(gun_struck(false, true, (true, Some(at_cell(9.0, 5.0)))).is_none());
    assert!(gun_struck(true, true, (false, Some(at_cell(9.0, 5.0)))).is_none());
    assert!(gun_struck(true, true, (true, None)).is_none());
    // No terrain read, no line to ask: none either.
    assert!(gun_struck(true, false, (true, Some(at_cell(9.0, 5.0)))).is_none());
}

/// A shot's strike of the node 5 whose action is over where `over`.
fn shot(over: bool) -> Striking {
    Striking {
        node: AnimationNodeIndex::new(5),
        length: 1.0,
        factor: 1.0,
        fractions: [0.5, 0.0],
        release: None,
        struck: 1,
        loosed: true,
        bolt: None,
        rate: 1.0,
        resume: false,
        after: Some(2),
        over,
    }
}

#[test]
fn a_shot_whose_action_is_over_goes_with_its_clips_end_once_its_attack_has_ended() {
    // docs/re/fight.md, "The archers", "2, the end": the shot ends at the second tick after
    // its arrow, whatever is left of its clip, which plays out.
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_systems(Update, play_out);
    let world = app.world_mut();
    let player = world
        .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
        .id();
    let foe = world.spawn_empty().id();
    let ended = world.spawn(shot(true)).id();
    let shooting = world.spawn(shot(false)).id();
    let attacking = world.spawn((shot(true), Attack::ordered(foe))).id();
    // No player: its clip is over.
    app.update();
    let striking = |app: &App, hero| app.world().get::<Striking>(hero).is_some();
    assert!(!striking(&app, ended));
    assert!(striking(&app, shooting));
    assert!(striking(&app, attacking));
    // Its clip still playing, it stays.
    let world = app.world_mut();
    world.insert_resource(crate::hero::Clips::played_by(player));
    world
        .get_mut::<AnimationPlayer>(player)
        .unwrap()
        .start(AnimationNodeIndex::new(5));
    let playing = world.spawn(shot(true)).id();
    app.update();
    assert!(striking(&app, playing));
}

/// The hero standing with its attack ordered at a hostile creature `distance` away, its chain
/// raised to 1.5, its one attack clip of the fraction 0.5 at the node 5: the app, the hero, the
/// creature and the model's player.
fn ordered_at(distance: f32) -> (App, Entity, Entity, Entity) {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<WorldTick>()
        .insert_resource(Dice(Rng::of(1, 2, 3)))
        .insert_resource(GameSpeed(1.25))
        .init_resource::<Assets<AnimationClip>>()
        .init_resource::<crate::motions::Factors>()
        .init_resource::<crate::motions::Releases>()
        .init_resource::<crate::under_cursor::UnderCursor>()
        .init_resource::<crate::crowd::Nearest>()
        .add_message::<fight::Hit>()
        .add_message::<crate::arrows::Loose>()
        .add_message::<crate::bolts::Fire>()
        .add_message::<crate::ai::Push>()
        .add_message::<crate::voices::Speak>()
        .add_message::<crate::sfx::Blow>()
        .add_message::<crate::sfx::Gunfire>()
        .add_systems(Update, engage);
    let world = app.world_mut();
    let player = world
        .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
        .id();
    let mut clips = Clips::played_by(player);
    clips.attacks = vec![(AnimationNodeIndex::new(5), Handle::default(), [0.5, 0.0])];
    world.insert_resource(clips);
    let mut mind = Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
    mind.side = 2;
    assert!(mind.hostile());
    let foe = world
        .spawn((
            GlobalTransform::from_translation(Vec3::X * distance),
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
            mind,
        ))
        .id();
    let hero = world
        .spawn((
            Transform::default(),
            Body::standing(),
            Attack::ordered(foe),
            ShotChain(1.5),
        ))
        .id();
    (app, hero, foe, player)
}

/// The reach of the hero and the creature of [`ordered_at`].
fn reach() -> f32 {
    let mind = Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
    minds::reach_f32(minds::SIZE, mind.size())
}

/// One frame of `app`, a tick of the world's in it where `ticked`, and the messages of `M` that
/// it wrote.
fn frame<M: Message>(app: &mut App, ticked: bool) -> Vec<M> {
    app.world_mut().resource_mut::<WorldTick>().seconds = ticked.then_some(0.1);
    app.update();
    app.world_mut()
        .resource_mut::<Messages<M>>()
        .drain()
        .collect()
}

#[test]
fn a_click_on_a_foe_in_the_band_strikes_at_the_second_tick_after_the_order_and_speaks() {
    // docs/re/fight.md, "The hero's attack": with the target in the band, the AI's state 4 at
    // the click's tick, its sub-state 2 at the next, the strike at the one after; the attack's
    // first strike speaks; the melee's decision sets the chain back to 1.0 before the strike
    // ("The shots' chain", "What resets it").
    let (mut app, hero, _, _) = ordered_at(reach());
    let striking = |app: &App| app.world().get::<Striking>(hero).is_some();
    assert!(frame::<crate::voices::Speak>(&mut app, true).is_empty());
    assert!(!striking(&app));
    // Between the ticks the attack waits.
    assert!(frame::<crate::voices::Speak>(&mut app, false).is_empty());
    assert!(frame::<crate::voices::Speak>(&mut app, true).is_empty());
    assert!(!striking(&app));
    assert!((app.world().get::<ShotChain>(hero).unwrap().0 - 1.5).abs() < 1e-6);
    let spoken = frame::<crate::voices::Speak>(&mut app, true);
    assert!(striking(&app));
    assert_eq!(spoken.len(), 1);
    assert_eq!(spoken[0].speaker, hero);
    assert_eq!(spoken[0].group, crate::voices::ATTACK);
    assert!((app.world().get::<ShotChain>(hero).unwrap().0 - 1.0).abs() < 1e-6);
}

/// Seeks the hero's strike's clip of the node 5 to `share` of its length 1.0.
fn seek(app: &mut App, player: Entity, share: f32) {
    app.world_mut()
        .get_mut::<AnimationPlayer>(player)
        .unwrap()
        .animation_mut(AnimationNodeIndex::new(5))
        .unwrap()
        .seek_to(share);
}

/// The hero of [`ordered_at`] striking, its button held where `held`, at a creature
/// `distance` away, three ticks after its order.
fn striking_at(distance: f32, held: bool) -> (App, Entity, Entity, Entity) {
    let (mut app, hero, foe, player) = ordered_at(distance);
    for _ in 0..3 {
        frame::<crate::voices::Speak>(&mut app, true);
    }
    assert!(app.world().get::<Striking>(hero).is_some());
    app.world_mut().get_mut::<Attack>(hero).unwrap().held = held;
    (app, hero, foe, player)
}

#[test]
fn a_strike_hits_once_at_the_first_tick_past_its_fraction_within_1_5_times_its_band() {
    // docs/re/fight.md, "Melee: the AI's state 4" and "The hero's attack": its hit at the
    // action's step past the clip's fraction, landing on the target within 1.5 times its band's
    // upper bound, the reach and 45, the attack action's plain hit of its share.
    let (mut app, hero, foe, player) = striking_at(reach(), false);
    seek(&mut app, player, 0.4);
    assert!(frame::<fight::Hit>(&mut app, true).is_empty());
    seek(&mut app, player, 0.6);
    // Past the fraction, between the ticks: not yet.
    assert!(frame::<fight::Hit>(&mut app, false).is_empty());
    let hits = frame::<fight::Hit>(&mut app, true);
    assert_eq!(
        hits,
        [fight::Hit {
            attacker: hero,
            target: foe,
            share: 1.0,
            ranged: false,
            art: None,
            fixed: None,
            kind: fight::Kind::Plain,
            word: fight::Word::None,
            ward: false,
            object: false,
            weapon: None,
        }]
    );
    // One hit a swing of one weapon.
    seek(&mut app, player, 0.7);
    assert!(frame::<fight::Hit>(&mut app, true).is_empty());
    // A target beyond 1.5 times the band's upper bound at the hit's step: nothing lands.
    let (mut app, _, foe, player) = striking_at(reach(), false);
    app.world_mut()
        .entity_mut(foe)
        .insert(GlobalTransform::from_translation(
            Vec3::X * (minds::HERO_HITS_WITHIN * (reach() + 45.0) + 1.0),
        ));
    seek(&mut app, player, 0.6);
    assert!(frame::<fight::Hit>(&mut app, true).is_empty());
}

#[test]
fn a_guns_shot_within_the_reach_strikes_no_melee_hit_at_its_fraction() {
    // docs/re/fight.md, "A gun's shot": the shot strikes once, as its clip begins, near and far
    // (#5806); its clip's fraction takes no swing's hit, whatever the distance.
    let (mut app, hero, _, player) = ordered_at(reach());
    app.world_mut()
        .entity_mut(hero)
        .insert(crate::fight::Holding(opensacred_rules::fight::Holds {
            weapon: true,
            ranged: true,
            gun: true,
            ..Default::default()
        }));
    for _ in 0..3 {
        frame::<crate::voices::Speak>(&mut app, true);
    }
    assert!(app.world().get::<Striking>(hero).is_some());
    frame::<crate::sfx::Blow>(&mut app, false);
    seek(&mut app, player, 0.6);
    let world = app.world_mut();
    world.resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    let world = app.world_mut();
    let hits: Vec<fight::Hit> = world
        .resource_mut::<Messages<fight::Hit>>()
        .drain()
        .collect();
    let blows: Vec<crate::sfx::Blow> = world
        .resource_mut::<Messages<crate::sfx::Blow>>()
        .drain()
        .collect();
    assert!(hits.is_empty(), "{hits:?}");
    assert!(blows.is_empty(), "{blows:?}");
    // Its strikes counted on, by which a held shot goes on at its clip's end.
    assert_eq!(app.world().get::<Striking>(hero).map(|s| s.struck), Some(1));
}

#[test]
fn a_held_button_chains_the_next_strike_as_the_clip_has_its_turn_left_with_no_line() {
    // docs/re/fight.md, "The hero's attack": held, the next strike starts as the current one's
    // hits are struck and its clip has the turn to the next left, at any frame; the strikes it
    // chains do not speak.
    let (mut app, hero, _, player) = striking_at(reach(), true);
    seek(&mut app, player, 0.6);
    assert_eq!(frame::<fight::Hit>(&mut app, true).len(), 1);
    // More than the turn left: it plays on.
    seek(&mut app, player, 0.6);
    frame::<crate::voices::Speak>(&mut app, false);
    let struck = |app: &App| app.world().get::<Striking>(hero).map(|s| s.struck);
    assert_eq!(struck(&app), Some(1));
    // Its turn left, between the ticks: the next strike, its hits to come, and no line.
    seek(&mut app, player, 0.99);
    assert!(frame::<crate::voices::Speak>(&mut app, false).is_empty());
    assert_eq!(struck(&app), Some(0));
    let played = app.world().get::<AnimationPlayer>(player).unwrap();
    assert!(
        played
            .animation(AnimationNodeIndex::new(5))
            .is_some_and(|active| active.seek_time() < 0.01)
    );
}

/// The app of [`aim`]: a camera over the ground, the cursor at the screen's middle, a creature
/// under it, hostile where `hostile`, and the hero standing: the app, the hero and the creature.
fn aiming(hostile: bool) -> (App, Entity, Entity) {
    use bevy::camera::CameraProjection;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Aim>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(crate::hud::Pointer(Some(Vec2::new(400.0, 300.0))))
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
    let mut mind = Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
    mind.side = if hostile { 2 } else { minds::HEROES };
    let creature = world
        .spawn((
            mind,
            Health {
                current: 100,
                most: 100,
                level: 1,
            },
        ))
        .id();
    world.insert_resource(crate::under_cursor::UnderCursor(Some(creature)));
    let hero = world.spawn((Transform::default(), Body::standing())).id();
    (app, hero, creature)
}

/// A frame of `app` with the left button pressed in it where `press`, released where `release`.
fn click(app: &mut App, press: bool, release: bool) {
    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    buttons.clear();
    if press {
        buttons.press(MouseButton::Left);
    }
    if release {
        buttons.release(MouseButton::Left);
    }
    app.update();
}

#[test]
fn a_left_click_on_a_hostile_creature_sends_the_hero_at_it_while_the_button_is_held() {
    // docs/re/fight.md, "The hero's attack": a left click on a creature alive and hostile to the
    // hero takes the state 4 at it; one click strikes once, a held button strikes on.
    let (mut app, hero, foe) = aiming(true);
    click(&mut app, true, false);
    let attack = |app: &App| {
        let attack = app.world().get::<Attack>(hero)?;
        Some((attack.target, attack.held, attack.at_once, attack.ends))
    };
    assert_eq!(attack(&app), Some((Some(foe), true, false, false)));
    assert!(app.world().resource::<Aim>().0);
    assert_eq!(
        app.world().get::<Attack>(hero).unwrap().phase,
        Phase::Ordered
    );
    // Held, then released: it goes on, its button no longer held.
    click(&mut app, false, false);
    assert_eq!(attack(&app), Some((Some(foe), true, false, false)));
    click(&mut app, false, true);
    assert_eq!(attack(&app), Some((Some(foe), false, false, false)));
    assert!(!app.world().resource::<Aim>().0);
    // A click on the same target goes on with its attack, which spoke at its first strike.
    app.world_mut().get_mut::<Attack>(hero).unwrap().spoke = true;
    click(&mut app, true, true);
    assert!(app.world().get::<Attack>(hero).unwrap().spoke);
    // A click on no creature ends it once its strike ends.
    app.world_mut()
        .insert_resource(crate::under_cursor::UnderCursor(None));
    click(&mut app, true, true);
    assert_eq!(attack(&app), Some((Some(foe), false, false, true)));
    // A creature that is no foe takes no attack.
    let (mut app, hero, _) = aiming(false);
    click(&mut app, true, false);
    assert!(app.world().get::<Attack>(hero).is_none());
    assert!(!app.world().resource::<Aim>().0);
}

#[test]
fn a_hero_holding_the_bit_0x10_loses_its_click_on_a_foe() {
    // docs/re/ai.md, "The bit `0x10` of `+0x200`": the event 7 is dropped, not kept.
    let (mut app, hero, foe) = aiming(true);
    app.world_mut().entity_mut(hero).insert(crate::hero::Deaf);
    click(&mut app, true, true);
    assert!(app.world().get::<Attack>(hero).is_none());
    // The press went to no walk either.
    assert!(app.world().resource::<Aim>().0);
    // An attack under way keeps on, its target the same: a press on the ground ends it no more.
    app.world_mut()
        .entity_mut(hero)
        .remove::<crate::hero::Deaf>();
    click(&mut app, true, true);
    app.world_mut().entity_mut(hero).insert(crate::hero::Deaf);
    app.world_mut()
        .insert_resource(crate::under_cursor::UnderCursor(None));
    click(&mut app, true, true);
    let attack = app.world().get::<Attack>(hero).expect("its attack");
    assert_eq!((attack.target, attack.ends), (Some(foe), false));
}

#[test]
fn the_heros_melee_comes_on_at_a_foe_on_another_level_and_strikes_on_its_level() {
    // docs/re/fight.md, "Across a building's levels": the melee strikes on its target's layer and
    // floor alone, else it comes on, its walk onto the target's level, through the door (#4379).
    let floor = Some((0, 0, 1));
    let (mut app, hero, foe, _) = ordered_at(reach());
    app.world_mut()
        .entity_mut(foe)
        .insert(crate::crowd::InTheWay::of(0, 0, floor));
    let striking = |app: &App| app.world().get::<Striking>(hero).is_some();
    // The hero on the ground, its foe on the floor 1 above within its band in the plane: at its
    // decision it comes on onto the foe's floor, and strikes not.
    for _ in 0..3 {
        frame::<crate::voices::Speak>(&mut app, true);
        assert!(!striking(&app));
    }
    assert!(app.world().get::<Body>(hero).unwrap().ordered());
    assert_eq!(
        app.world().get::<Attack>(hero).unwrap().phase,
        Phase::ComesOn
    );
    // Between the ticks its way does not stop at the band.
    frame::<crate::voices::Speak>(&mut app, false);
    assert!(app.world().get::<Body>(hero).unwrap().ordered());
    // Once it stands on that floor, already in sub-state 2 (`Phase::ComesOn`), it strikes at the
    // very next tick (`0x4E4536`–`0x4E46C0`, `0x4E4953`).
    app.world_mut()
        .entity_mut(hero)
        .insert(Body::standing_on(floor));
    let ticks = (1..=3)
        .find(|_| {
            frame::<crate::voices::Speak>(&mut app, true);
            striking(&app)
        })
        .unwrap();
    assert_eq!(ticks, 1);
}

#[test]
fn melee_come_on_keeps_running_through_outer_band_between_ticks_and_strikes_at_once_on_tick() {
    // docs/re/fight.md, "Where a creature that comes on stops" (`0x4E207D`, `0x5987E8`,
    // `0x4E4536`–`0x4E46C0`): coming on keeps running between ticks inside `R..=R+45` (stopping
    // only strictly nearer than `R` while keeping its gait clip), and strikes at once on the
    // first world tick within `R + 45` with no extra `InBand` wait tick.
    let r = reach();
    let (mut app, hero, foe, _) = ordered_at(r + 60.0);
    app.world_mut().get_mut::<Attack>(hero).unwrap().phase = Phase::ComesOn;
    let mut body = Body::moving_with(hero::Gait::Run);
    body.send(Vec3::X * (r + 60.0));
    app.world_mut().entity_mut(hero).insert(body);
    app.world_mut().run_system_once(hero::take_orders).unwrap();
    assert!(app.world().get::<Body>(hero).unwrap().target().is_some());

    // Between ticks at `R + 40` (just inside `R + 45`, still `>= R`): walk does NOT stop.
    *app.world_mut().get_mut::<GlobalTransform>(foe).unwrap() =
        GlobalTransform::from_translation(Vec3::X * (r + 40.0));
    frame::<crate::voices::Speak>(&mut app, false);
    assert!(app.world().get::<Body>(hero).unwrap().target().is_some());
    assert!(!app.world().get::<Body>(hero).unwrap().is_stopping());
    assert!(app.world().get::<Striking>(hero).is_none());

    // Even at exact `R` between ticks: strict `< R` does not stop it yet.
    *app.world_mut().get_mut::<GlobalTransform>(foe).unwrap() =
        GlobalTransform::from_translation(Vec3::X * r);
    frame::<crate::voices::Speak>(&mut app, false);
    assert!(app.world().get::<Body>(hero).unwrap().target().is_some());
    assert!(!app.world().get::<Body>(hero).unwrap().is_stopping());

    // At the world tick, even if the retreating archer moved back out to `R + 44` (`<= R + 45`),
    // the hero strikes immediately in that tick without waiting in `Phase::InBand`.
    *app.world_mut().get_mut::<GlobalTransform>(foe).unwrap() =
        GlobalTransform::from_translation(Vec3::X * (r + 44.0));
    let spoken = frame::<crate::voices::Speak>(&mut app, true);
    assert!(app.world().get::<Striking>(hero).is_some());
    assert_eq!(spoken.len(), 1);
}

#[test]
fn melee_come_on_stopping_nearer_than_reach_keeps_gait_clip_and_pushes_on_tick() {
    // `0x5987E8`–`0x5989C1`: arriving strictly nearer than `R` between ticks stops advancing
    // (`target = None`) while keeping the gait clip (`stopping = Some`), so `body.moving()`
    // stays `Some` for `hero_pushes` and the next tick strikes at once.
    let r = reach();
    let (mut app, hero, foe, _) = ordered_at(r - 20.0);
    app.world_mut().get_mut::<Attack>(hero).unwrap().phase = Phase::ComesOn;
    let mut body = Body::moving_with(hero::Gait::Run);
    body.send(Vec3::X * (r - 20.0));
    app.world_mut().entity_mut(hero).insert(body);
    app.world_mut().run_system_once(hero::take_orders).unwrap();

    // Non-tick frame at `R - 20 < R`: clears `target`, sets `stopping`, keeps `moving`.
    frame::<crate::ai::Push>(&mut app, false);
    let body = app.world().get::<Body>(hero).unwrap();
    assert!(body.target().is_none());
    assert!(body.is_stopping());
    assert!(body.moving().is_some());
    assert!(app.world().get::<Striking>(hero).is_none());

    // Next world tick: pushes foe back to `R - 15` and strikes immediately.
    let pushes = frame::<crate::ai::Push>(&mut app, true);
    assert_eq!(pushes.len(), 1);
    assert_eq!(pushes[0].creature, foe);
    assert!(app.world().get::<Striking>(hero).is_some());
}

#[test]
fn clicking_a_foe_while_chasing_preserves_comes_on_phase() {
    // `0x52FD8F`–`0x52FDE3`: re-clicking a hostile target while already in AI state 4 updates
    // the target without resetting sub-state back to `Phase::Ordered`.
    let (mut app, hero, foe) = aiming(true);
    click(&mut app, true, true);
    app.world_mut().get_mut::<Attack>(hero).unwrap().phase = Phase::ComesOn;
    click(&mut app, true, true);
    let attack = app.world().get::<Attack>(hero).unwrap();
    assert_eq!(attack.target, Some(foe));
    assert_eq!(attack.phase, Phase::ComesOn);
}

/// The hero of [`ordered_at`] at a creature `distance` away, holding the Seraphim's effects
/// `effects`, its shots' clips the railgun's at the node 6 and the BFG's at the node 7, each of
/// the fractions 0.3 and 0.6, shooting three ticks after its order; and the node its clip plays.
fn shooting_at(distance: f32, effects: &[u32]) -> (App, Entity, Entity, AnimationNodeIndex) {
    let (mut app, hero, _, player) = ordered_at(distance);
    let node = AnimationNodeIndex::new;
    app.world_mut().resource_mut::<Clips>().bolts = [
        Some((node(6), Handle::default(), [0.3, 0.6])),
        Some((node(7), Handle::default(), [0.3, 0.6])),
    ];
    let mut held = crate::effects::Effects::default();
    for &effect in effects {
        held.add(opensacred_rules::fight::Effect::new(effect, 1.0), 30.0);
    }
    app.world_mut().entity_mut(hero).insert(held);
    for _ in 0..3 {
        frame::<crate::voices::Speak>(&mut app, true);
    }
    let main = app
        .world()
        .get::<AnimationTransitions>(player)
        .and_then(AnimationTransitions::get_main_animation)
        .unwrap_or(node(0));
    (app, hero, player, main)
}

#[test]
fn with_both_bolts_effects_her_shot_plays_the_staffs_clip_and_looses_the_railguns_two_bolts() {
    // docs/re/arts.md, "Her shots with 1018's and 1019's effects" (#5373): the clip the effect
    // 16's, the bolts the effect 17's, at any distance.
    for distance in [100.0, 300.0] {
        let (mut app, hero, player, main) = shooting_at(distance, &[BFG, RAILGUN]);
        let striking = app
            .world()
            .get::<Striking>(hero)
            .map(|striking| striking.bolt);
        assert_eq!(striking, Some(Some(Bolt::Bfg)), "{distance}");
        assert_eq!(main, AnimationNodeIndex::new(7), "{distance}");
        app.world_mut()
            .get_mut::<AnimationPlayer>(player)
            .unwrap()
            .animation_mut(main)
            .unwrap()
            .seek_to(0.35);
        let fired = frame::<crate::bolts::Fire>(&mut app, true);
        assert_eq!(
            fired
                .iter()
                .map(|fire| (fire.bolt, fire.only))
                .collect::<Vec<_>>(),
            [(Bolt::Railgun, Some(0))],
            "{distance}"
        );
    }
    // With the effect 16 alone and no staff in her hand, beyond 200 her shot looses nothing.
    let (mut app, hero, player, main) = shooting_at(300.0, &[BFG]);
    assert_eq!(
        app.world()
            .get::<Striking>(hero)
            .map(|striking| striking.bolt),
        Some(Some(Bolt::Bfg))
    );
    app.world_mut()
        .get_mut::<AnimationPlayer>(player)
        .unwrap()
        .animation_mut(main)
        .unwrap()
        .seek_to(0.35);
    assert!(frame::<crate::bolts::Fire>(&mut app, true).is_empty());
}

#[test]
fn a_combat_arts_shot_ends_with_the_combos_runners_call_and_an_attack_without() {
    // docs/re/arts.md, "A step's ends" (#5622): the order's sub-state 1 calls the runner at the
    // shot's end (`0x4FDAC8`).
    let mut world = World::new();
    let special = crate::arrows::Special {
        art: 1061,
        level: 1,
        factor: 1.0,
        seconds: None,
        count: 3,
    };
    let [shooter, striker] =
        std::array::from_fn(|_| world.spawn(Attack::ordered(Entity::PLACEHOLDER)).id());
    world
        .run_system_once(move |mut commands: Commands| {
            ended(
                &mut commands,
                shooter,
                &Attack::shot(Entity::PLACEHOLDER, special),
            );
            ended(
                &mut commands,
                striker,
                &Attack::ordered(Entity::PLACEHOLDER),
            );
        })
        .unwrap();
    let called = |hero| world.get::<crate::making::Called>(hero).is_some();
    assert!(called(shooter) && !called(striker));
    assert!(world.get::<Attack>(shooter).is_none() && world.get::<Attack>(striker).is_none());
}

#[test]
fn bow_speaks_attack_on_every_arrow_release_while_guns_and_bolts_speak_none() {
    // Bow: no ATTACK voice at shot clip start; speaks on every arrow release, including chained.
    let (mut app, hero, _, player) = ordered_at(reach());
    app.world_mut()
        .entity_mut(hero)
        .insert(crate::fight::Holding(opensacred_rules::fight::Holds {
            weapon: true,
            ranged: true,
            gun: false,
            ..Default::default()
        }));
    app.world_mut().get_mut::<Attack>(hero).unwrap().held = true;
    let mut start_speaks = Vec::new();
    for _ in 0..3 {
        start_speaks.extend(frame::<crate::voices::Speak>(&mut app, true));
    }
    assert!(app.world().get::<Striking>(hero).is_some());
    assert!(start_speaks.is_empty(), "{start_speaks:?}");

    // First arrow release emits ATTACK and Blow::Shot.
    seek(&mut app, player, 0.6);
    let speaks = frame::<crate::voices::Speak>(&mut app, true);
    assert_eq!(
        speaks,
        [crate::voices::Speak {
            speaker: hero,
            group: crate::voices::ATTACK,
        }]
    );
    // Advance past shot end ticks to chain second held bow shot.
    seek(&mut app, player, 0.99);
    for _ in 0..3 {
        assert!(frame::<crate::voices::Speak>(&mut app, true).is_empty());
    }
    // Second chained bow release speaks ATTACK again.
    seek(&mut app, player, 0.6);
    let chained = frame::<crate::voices::Speak>(&mut app, true);
    assert_eq!(
        chained,
        [crate::voices::Speak {
            speaker: hero,
            group: crate::voices::ATTACK,
        }]
    );

    // Gun: never speaks ATTACK at start or across clip fraction.
    let (mut app, hero, _, player) = ordered_at(reach());
    app.world_mut()
        .entity_mut(hero)
        .insert(crate::fight::Holding(opensacred_rules::fight::Holds {
            weapon: true,
            ranged: true,
            gun: true,
            ..Default::default()
        }));
    for _ in 0..3 {
        assert!(frame::<crate::voices::Speak>(&mut app, true).is_empty());
    }
    seek(&mut app, player, 0.6);
    assert!(frame::<crate::voices::Speak>(&mut app, true).is_empty());

    // Bolts: never speaks ATTACK at start or bolt launch.
    let (mut app, _, player, main) = shooting_at(300.0, &[RAILGUN]);
    assert!(frame::<crate::voices::Speak>(&mut app, false).is_empty());
    app.world_mut()
        .get_mut::<AnimationPlayer>(player)
        .unwrap()
        .animation_mut(main)
        .unwrap()
        .seek_to(0.35);
    assert!(frame::<crate::voices::Speak>(&mut app, true).is_empty());
}

#[test]
fn melee_swing_and_hit_suppressed_when_target_changes_floor_mid_swing() {
    let (mut app, _, foe, player) = striking_at(reach(), false);
    // Target moves to another floor mid-swing before the hit fraction.
    app.world_mut()
        .entity_mut(foe)
        .insert(crate::crowd::InTheWay::of(0, 0, Some((0, 0, 1))));
    seek(&mut app, player, 0.6);
    let world = app.world_mut();
    world.resource_mut::<WorldTick>().seconds = Some(0.1);
    app.update();
    let world = app.world_mut();
    let blows: Vec<crate::sfx::Blow> = world
        .resource_mut::<Messages<crate::sfx::Blow>>()
        .drain()
        .collect();
    let hits: Vec<fight::Hit> = world
        .resource_mut::<Messages<fight::Hit>>()
        .drain()
        .collect();
    assert!(blows.is_empty(), "{blows:?}");
    assert!(hits.is_empty(), "{hits:?}");
}

#[test]
fn mounted_melee_and_ranged_strikes_turn_mount_on_each_tick() {
    for ranged in [false, true] {
        let (mut app, hero, foe, _) = striking_at(reach(), false);
        if ranged {
            app.world_mut()
                .entity_mut(hero)
                .insert(crate::fight::Holding(opensacred_rules::fight::Holds {
                    weapon: true,
                    ranged: true,
                    ..Default::default()
                }));
        }
        let horse = app
            .world_mut()
            .spawn((
                GlobalTransform::default(),
                Health {
                    current: 100,
                    most: 100,
                    level: 1,
                },
                Mind::new(
                    Vec3::ZERO,
                    0,
                    (false, false),
                    None,
                    [100.0, 200.0],
                    (550, 4),
                ),
            ))
            .id();
        app.world_mut()
            .entity_mut(hero)
            .insert(crate::riding::Seat::Riding {
                horse,
                speeds: [100.0, 200.0],
                offset: Vec3::ZERO,
            });
        // Move target across ticks while `Striking` plays (`0x4E65D5`, `0x4DD7CC`).
        for moved in [Vec3::new(0.0, 0.0, 80.0), Vec3::new(-80.0, 0.0, 40.0)] {
            *app.world_mut().get_mut::<GlobalTransform>(foe).unwrap() =
                GlobalTransform::from_translation(moved);
            app.world_mut().resource_mut::<WorldTick>().seconds = Some(0.1);
            app.update();
            let turn = if ranged {
                opensacred_rules::horses::MountTurn::Shot
            } else {
                opensacred_rules::horses::MountTurn::Strike
            };
            let expected = crate::riding::mount_facing(moved, turn, (0, 550)).unwrap();
            let actual = app.world().get::<Transform>(hero).unwrap().rotation;
            assert!(
                actual.dot(expected).abs() > 0.999,
                "ranged={ranged} moved={moved:?} actual={actual:?} expected={expected:?}"
            );
        }
    }
}

#[test]
fn mounted_hero_melee_reach_uses_hero_size_not_horse_size() {
    // docs/re/horses.md, "Fighting from horseback" (`0x4DBC60`): melee reach from horseback uses
    // the rider's own size (`hero::Size`), never `horses::SIZE` (`130`).
    let (mut app, hero, foe, _) = ordered_at(145.0);
    // Mounted Wood Elf (`size = 70`) against a foe of size `100` (goblin 76 -> 100): real strike
    // band upper bound is `(70 + 100) / 2 + 45 = 130`, whereas horse size 130 would wrongly reach
    // `(130 + 100) / 2 + 45 = 160`.
    let horse = app.world_mut().spawn_empty().id();
    app.world_mut().entity_mut(hero).insert((
        crate::hero::Size(70),
        crate::riding::Seat::Riding {
            horse,
            speeds: [100.0, 200.0],
            offset: Vec3::ZERO,
        },
    ));
    app.world_mut().get_mut::<Attack>(hero).unwrap().phase = Phase::Deciding;
    app.world_mut().get_mut::<Mind>(foe).unwrap().creature = 1;
    assert_eq!(app.world().get::<Mind>(foe).unwrap().size(), 100);
    frame::<crate::voices::Speak>(&mut app, true);
    assert_eq!(
        app.world().get::<Attack>(hero).unwrap().phase,
        Phase::ComesOn
    );
    assert!(app.world().get::<Striking>(hero).is_none());
}

#[test]
fn dwarf_opening_class_2_strike_uses_active_speed_for_chain_timing() {
    // Dwarf (creature 8) holding class 2 plays his opening strike at `strike_clip_share = 0.65`
    // (`0x4E5229`). With `GameSpeed(1.25)` and `rate = 1.0`, `active.speed() = 0.8125`.
    // At `length = 1.18` and `seek_time = 1.18 - 0.25 * 0.8125 = 0.976875`, true remaining time is
    // `0.25 s` (> `0.2 s` blend), whereas dividing by `speed.0 * rate * factor = 1.25` wrongly
    // gave `0.1625 s` (< `0.2 s`) and chained early (#6756).
    let (mut app, hero, foe, player) = ordered_at(reach() - 10.0);
    app.world_mut().entity_mut(hero).insert((
        crate::fight::Holding(opensacred_rules::fight::Holds {
            class: 2,
            weapon: true,
            ..Default::default()
        }),
        Attack {
            target: Some(foe),
            point: Vec3::ZERO,
            at_once: false,
            ends: false,
            held: true,
            asked: true,
            spoke: false,
            phase: Phase::InBand,
            special: None,
            goes_on: false,
        },
        Striking {
            node: AnimationNodeIndex::new(5),
            length: 1.18,
            factor: 1.0,
            fractions: [0.5, 0.0],
            release: None,
            struck: 1,
            loosed: false,
            bolt: None,
            rate: 0.8125,
            resume: false,
            after: None,
            over: false,
        },
    ));
    let mut anim = app.world_mut().get_mut::<AnimationPlayer>(player).unwrap();
    let active = anim.start(AnimationNodeIndex::new(5));
    active.set_speed(0.8125);
    active.seek_to(1.18 - 0.25 * 0.8125);
    frame::<fight::Hit>(&mut app, true);
    // True `left = 0.25 s > 0.2 s`: must NOT chain early (stays on same `Striking`, `struck == 1`).
    assert_eq!(app.world().get::<Striking>(hero).unwrap().struck, 1);

    // Once true remaining time drops to `0.15 s <= 0.2 s`, the next strike chains cleanly (`struck == 0`).
    app.world_mut()
        .get_mut::<AnimationPlayer>(player)
        .unwrap()
        .animation_mut(AnimationNodeIndex::new(5))
        .unwrap()
        .seek_to(1.18 - 0.15 * 0.8125);
    frame::<fight::Hit>(&mut app, true);
    assert_eq!(app.world().get::<Striking>(hero).unwrap().struck, 0);
}

#[test]
fn clicking_a_mounted_foes_horse_redirects_attack_to_its_rider_and_ignores_hero_mount() {
    use bevy::camera::CameraProjection as _;

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<crate::hud::Pointer>()
        .init_resource::<crate::under_cursor::UnderCursor>()
        .init_resource::<Aim>()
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
    let hero = world.spawn((Transform::default(), Body::standing())).id();
    let mut hostile = Mind::new(Vec3::ZERO, 0, (true, false), None, [70.0, 180.0], (279, 0));
    hostile.provoked = true;
    let rider = world
        .spawn((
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
        .press(MouseButton::Left);
    app.update();
    assert_eq!(
        app.world().get::<Attack>(hero).and_then(|a| a.target),
        Some(rider)
    );

    // Clicking the hero's own ridden horse does not target the hero.
    app.world_mut().entity_mut(hero).remove::<Attack>();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .reset_all();
    app.world_mut()
        .resource_mut::<crate::under_cursor::UnderCursor>()
        .0 = Some(hero_horse);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    assert!(app.world().get::<Attack>(hero).is_none());
}
