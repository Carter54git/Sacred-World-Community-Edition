use std::f32::consts::FRAC_PI_2;
use std::fs;

use bevy::animation::{ActiveAnimation, RepeatAnimation};
use bevy::prelude::Vec2;
use opensacred_data::netscript::{Function, Operand};

use super::*;

mod arming;
mod clips_triggers;
mod cpos;
mod health;
mod horses;
mod hunting;
mod pace;
mod posing;
mod preload;
mod queue_wait_attack;
mod queues_and_morph;
mod region_and_state;
mod regrouping;
mod restating;
mod saves;
mod spawns_and_orders;
mod standing;
mod teleport_morph;
mod walking;

#[test]
fn a_left_hands_weapon_of_no_ranged_kind_moves_right_where_its_model_lacks_the_socket() {
    // docs/re/equipment.md, "The move into the right hand": a `Weapon.pak` record's type of no
    // ranged kind; a bow, a crossbow, a gun or a type of no record stays.
    for kind in [0, 1, 3, 4, 10] {
        assert!(moves_right(Some(kind), false), "{kind}");
    }
    for kind in [BOW, CROSSBOW, GUNS[0], GUNS[1]] {
        assert!(!moves_right(Some(kind), false), "{kind}");
    }
    assert!(!moves_right(Some(0), true));
    assert!(!moves_right(None, false));
}

#[test]
fn a_states_butterflies_and_releases_share_one_word_with_last_tag_winning() {
    use opensacred_data::netscript::Operand;
    let op = |tag, value| Operand { tag, value };
    assert_eq!(
        State::of(&[op(0x7F, Value::I32(20))], &[]).butterflies,
        Some(20)
    );
    assert_eq!(
        State::of(&[op(0x7F, Value::U16(5)), op(0x7F, Value::U8(3))], &[]).butterflies,
        Some(3)
    );
    assert_eq!(State::of(&[op(0x7F, Value::I32(0))], &[]).butterflies, None);
    assert_eq!(
        State::of(&[op(0x7F, Value::I32(-4))], &[]).butterflies,
        None
    );
    let released = State::of(&[op(0x7F, Value::I32(20)), op(0x80, Value::Marker)], &[]);
    assert!(released.releases && released.butterflies.is_none());
    let overruled = State::of(&[op(0x80, Value::Marker), op(0x7F, Value::I32(20))], &[]);
    assert!(!overruled.releases && overruled.butterflies == Some(20));
}

#[test]
fn a_creature_that_dies_in_a_dying_clip_it_plays_is_asked_none() {
    // `0x53EF2A` (#4397): a swoop's fall or a throw in 173, a knock-down's fall in 228, plays on,
    // nothing waiting for a dying clip's end; a hit's clip, or a 173 not begun, is no such clip.
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .init_resource::<hero::GameSpeed>()
        .init_resource::<DyingDice>()
        .add_systems(Update, die);
    let dying = |app: &mut App, slot: u16, begun: bool| {
        let clip = ScriptClip {
            playing: begun.then(|| (AnimationNodeIndex::new(1), Handle::default())),
            ..ScriptClip::fidget(slot)
        };
        app.world_mut()
            .spawn((
                Transform::default(),
                Npc::with_player(Entity::PLACEHOLDER),
                Dies::default(),
                ai::Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2)),
                crowd::InTheWay::of(0, 0, None),
                clip,
            ))
            .id()
    };
    let swoop = dying(&mut app, 173, true);
    let knocked = dying(&mut app, 228, true);
    let hit = dying(&mut app, 175, true);
    let asked = dying(&mut app, 173, false);
    app.update();
    let clipless = |entity| app.world().get::<Dies>(entity).map(|dies| dies.clipless);
    assert_eq!(clipless(swoop), Some(true));
    assert_eq!(clipless(knocked), Some(true));
    assert_eq!(clipless(hit), Some(false));
    assert_eq!(clipless(asked), Some(false));
}

#[test]
fn a_model_without_the_dying_slot_rolled_plays_none() {
    // `0x53F2C3`–`0x53F2D5` (#4397): a 173 rolled of a model with 174 alone plays nothing; a
    // rider takes its 168 where it has it, else its 173, none where it has neither (#4518).
    let mut dice = crate::spawning::Rng::of(0, 0, 0x228);
    let choices: Vec<Option<u32>> = (0..40)
        .map(|_| dying_choice(76, &[174], false, &mut dice))
        .collect();
    assert!(choices.contains(&None) && choices.contains(&Some(0)));
    assert!((0..40).all(|_| dying_choice(76, &[173, 174], false, &mut dice).is_some()));
    assert!((0..40).all(|_| dying_choice(76, &[174, 168], true, &mut dice) == Some(1)));
    assert!((0..40).all(|_| dying_choice(76, &[174, 173], true, &mut dice) == Some(1)));
    assert_eq!(dying_choice(76, &[174], true, &mut dice), None);
}

#[test]
fn a_death_beside_a_soulcatcher_on_its_level_puts_its_stamp_back() {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .init_resource::<hero::GameSpeed>()
        .init_resource::<DyingDice>()
        .add_systems(Update, die);
    let mut effects = crate::effects::Effects::default();
    // The Dark Elf's 1044 (`souls::catches`).
    effects.add(
        opensacred_rules::fight::Effect {
            art: 1044,
            ..opensacred_rules::fight::Effect::new(opensacred_rules::spells::BORNE, 1.0)
        },
        40.0,
    );
    app.world_mut()
        .spawn((Transform::default(), hero::Body::standing(), effects));
    let dying = |app: &mut App, x: f32, level: Level| {
        app.world_mut()
            .spawn((
                Transform::from_xyz(x, 0.0, 0.0),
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
                Dies::default(),
                ai::Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2)),
                crowd::InTheWay::of(0, 0, level),
            ))
            .id()
    };
    // A goblin warrior of the size 50 within 550 of him, one beyond, one on another level.
    let near = dying(&mut app, 540.0, None);
    let far = dying(&mut app, 560.0, None);
    let upstairs = dying(&mut app, 100.0, Some((0, 0, 1)));
    app.update();
    let back = |entity| {
        app.world()
            .get::<crate::bodies::PutBack>(entity)
            .map(|back| back.0)
    };
    assert_eq!(back(near), Some(18.0));
    assert_eq!(back(far), None);
    assert_eq!(back(upstairs), None);
}

#[test]
fn the_small_spider_plays_its_walk_for_every_action() {
    let names = ClipNames {
        stand: Some("SMSP_IDLE_BH".to_owned()),
        walk: Some("SMSP_WALK_BH".to_owned()),
        run: Some("RUN".to_owned()),
        talk: Some("TALK".to_owned()),
        fun: [Some("FUN0".to_owned()), None, None, None],
        fun_slots: 1,
        attacks: vec!["SMSP_ATTACK_BH_A".to_owned()],
        dying: vec![(173, "SMSP_DYING_A".to_owned())],
        attack_slot: 79,
        ..ClipNames::default()
    };
    let spider = names.clone().of_creature(SMALL_SPIDER);
    let walk = Some("SMSP_WALK_BH".to_owned());
    assert_eq!(
        (&spider.stand, &spider.walk, &spider.run, &spider.stance),
        (&walk, &walk, &walk, &walk)
    );
    assert_eq!(spider.attacks, vec!["SMSP_WALK_BH".to_owned()]);
    assert!(!spider.stand_in);
    assert_eq!((spider.attack_slot, spider.defend), (27, Some(27)));
    assert_eq!(
        minds::parry(false, true, || true, || 1, spider.defend),
        None
    );
    // Paths outside `0x5467A0` keep their own slots: dying (`173`), talk, and fun slots (#6772).
    assert_eq!(spider.dying, vec![(173, "SMSP_DYING_A".to_owned())]);
    assert_eq!(spider.talk.as_deref(), Some("TALK"));
    assert_eq!(spider.fun[0].as_deref(), Some("FUN0"));
    assert_eq!(spider.fun_slots, 1);
    // Any other creature's as they are.
    assert_eq!(names.clone().of_creature(70).stand, names.stand);
}

#[test]
fn some_types_strike_by_their_fixed_slots_clip_or_its_stand_in() {
    // A model with the slots 79 and 84 and the class 1's 84 to 86.
    let slots = motions::Slots::of([(79, "BH_A"), (84, "1H_A"), (85, "1H_B"), (86, "1H_C")]);
    // The fire ghoul strikes by its 79 whatever it holds.
    let ghoul = ClipNames::of(&slots, 1).of_creature(73);
    assert_eq!(
        (ghoul.attacks, ghoul.stand_in),
        (vec!["BH_A".to_owned()], false)
    );
    assert_eq!(ghoul.attack_slot, 79);
    // A dragon by its 80, which the model lacks: the getter's stand-in, 84.
    let dragon = ClipNames::of(&slots, 0).of_creature(52);
    assert_eq!(
        (dragon.attacks, dragon.stand_in),
        (vec!["1H_A".to_owned()], true)
    );
    assert_eq!(dragon.attack_slot, 80);
    // A barbarian by its 84 bare-handed, by its class's holding the class 1.
    let bare = ClipNames::of(&slots, 0).of_creature(315);
    assert_eq!(
        (bare.attacks, bare.attack_slot),
        (vec!["1H_A".to_owned()], 84)
    );
    let armed = ClipNames::of(&slots, 1).of_creature(315);
    assert_eq!(armed.attacks, ["1H_A"]);
    assert_eq!(armed.attack_slot, 84);
    // Another type by its class's own; a rider by its own, the rider's case first.
    assert_eq!(ClipNames::of(&slots, 0).of_creature(70).attacks, ["BH_A"]);
    let mounted = motions::Slots::of([(79, "BH_A"), (194, "RIDE_A")]);
    let rider = ClipNames::riding(&mounted, 0).of_creature(73);
    assert_eq!(rider.attacks, ["RIDE_A"]);
    // None of its model's clips stands in: none.
    let bare = ClipNames::of(&motions::Slots::default(), 0).of_creature(73);
    assert!(bare.attacks.is_empty() && bare.stand_in);
}

#[test]
fn two_weapons_halve_the_hits_and_hit_twice() {
    // A weapon in each hand, the left no shield, halves the hits' share (`0x4EA3F0`, #2748)
    // and is the class 8, by which a clip of one hit point hits twice (`0x4EA1F0`).
    let held = |hand, category, kind| InHand {
        item: 1,
        category,
        kind: Some(kind),
        hand,
    };
    let blades = [held(Hand::Left, WEAPON, 1), held(Hand::Right, WEAPON, 1)];
    assert_eq!(
        class_of(&blades),
        opensacred_rules::fight::TWO_WEAPONS_CLASS
    );
    assert!(two_weapons_of(&blades, class_of(&blades)));
    let shielded = [held(Hand::Left, SHIELD, 0), held(Hand::Right, WEAPON, 1)];
    assert!(!two_weapons_of(&shielded, class_of(&shielded)));
    let one = [held(Hand::Right, WEAPON, 1)];
    assert!(!two_weapons_of(&one, class_of(&one)));
    let left = [held(Hand::Left, WEAPON, 1)];
    assert!(!two_weapons_of(&left, class_of(&left)));
    // Two items of no class are the class 0, yet two weapons.
    let plain = [held(Hand::Left, WEAPON, 0), held(Hand::Right, WEAPON, 0)];
    assert_eq!(class_of(&plain), 0);
    assert!(two_weapons_of(&plain, 0));
}

#[test]
fn a_creatures_hands_give_their_own_items_values_left_first() {
    let held = |hand| InHand {
        item: 1,
        category: WEAPON,
        kind: Some(1),
        hand,
    };
    let bow = fight::ItemValues {
        family: 7,
        ..fight::ItemValues::default()
    };
    assert_eq!(
        hands_of(&[(held(Hand::Right), None), (held(Hand::Left), Some(bow))]),
        [Some(bow), None]
    );
    assert_eq!(
        hands_of(&[(held(Hand::Right), Some(bow))]),
        [None, Some(bow)]
    );
}

#[test]
fn a_placed_objects_height_raises_it_as_the_originals_view_does() {
    // The wall torch's flame over the stairs of 58,1: its record's point, 120 high (#2728).
    let spot = Vec2::new(199_840.0, 6_155.0);
    let placed = raised(spot, 120.0);
    // On its record's point, not moved along the line of sight.
    assert_eq!((placed.x, placed.z), (spot.x, spot.y));
    // 1.7173 pixels a unit at zoom 1: a world unit up spans cos 30° of the ground's pixels.
    let pixels = placed.y * iso::PIXELS_PER_UNIT * (std::f32::consts::FRAC_PI_6).cos();
    assert!((pixels - 120.0 * 1.717_300_2).abs() < 1e-2, "{pixels}");
}

#[test]
fn a_stargate_and_an_element_stone_stand_at_their_records_height_not_on_the_ground() {
    use bevy::ecs::system::SystemState;
    use opensacred_data::world::{Cell, SIDE, Sector};
    // Sector (0, 0) of ground 5 units high.
    let cell = Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [5; 4],
        light: [255; 4],
        heights2: [5; 4],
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
    app.add_plugins((bevy::MinimalPlugins, bevy::asset::AssetPlugin::default()));
    let world = app.world_mut();
    let (rules, templates) = (fight::Rules::default(), fight::Templates::default());
    let centre = iso::ground(10.5, 20.5);
    assert!(
        heights
            .standing(centre.x, centre.z, None)
            .is_some_and(|ground| ground > 0.0)
    );
    let drawn = Vec2::new(centre.x + 3.0, centre.z - 2.0);
    // A gate 802 at its cell's centre and a stone 827 at its record's `0x20`, 40 high.
    for (kind, (spot, drawn), height) in [
        (802, (centre.xz(), None), 0.0),
        (827, (drawn, Some(drawn)), 40.0),
    ] {
        let placement = Placement {
            cell: (10, 20),
            drawn,
            object: true,
            fx_loop: Some((crate::fx_loops::sound_of(kind).unwrap_or(0), kind)),
            fx_loop_height: height,
            ..Placement::default()
        };
        let mut state = SystemState::<(Commands, Res<AssetServer>)>::new(world);
        let (mut commands, assets) = state.get_mut(world).expect("the spawn's state");
        let made = spawn(
            &mut commands,
            &placement,
            &heights,
            &buildings::Buildings::default(),
            &assets,
            (
                1,
                &rules,
                (&templates, &opensacred_rules::drops::Sockets::default()),
                &[],
            ),
        );
        state.apply(world);
        let at = world.get::<Transform>(made).map(|t| t.translation);
        assert_eq!(at, Some(raised(spot, height)), "{kind}");
    }
}

#[test]
fn an_item_goes_onto_its_holders_own_bone_not_an_items_socket() {
    use bevy::ecs::system::SystemState;
    use bevy::ecs::world::World;
    let mut world = World::new();
    let piece = Piece {
        item: 7905,
        model: "shield.glb".into(),
        texture: None,
        hand: Hand::Left,
        mount: Mount::Forearm,
    };
    // The Vampiress: no socket of her own, her shield's under her left forearm.
    let holder = world.spawn(Name::new("vlady_d")).id();
    let hand = world
        .spawn((Name::new("Bip01 R Hand"), ChildOf(holder)))
        .id();
    let forearm = world
        .spawn((Name::new("Bip01 L Forearm"), ChildOf(holder)))
        .id();
    let shield = world.spawn((piece, ChildOf(forearm))).id();
    world.spawn((Name::new("Bone_weapon_01"), ChildOf(shield)));
    type Bones = (
        Query<'static, 'static, &'static Children>,
        Query<'static, 'static, &'static Name>,
        Query<'static, 'static, (), With<Piece>>,
    );
    let mut state: SystemState<Bones> = SystemState::new(&mut world);
    let (children, names, pieces) = state.get(&world).expect("the queries");
    let bone = |wanted| own_bone(holder, wanted, (&children, &names, &pieces));
    assert_eq!(bone("Bone_weapon_01"), None);
    assert_eq!(bone("Bip01 R Hand"), Some(hand));
    // A hero's own socket under its hand is found before the shield's.
    let own = world
        .spawn((Name::new("Bone_weapon_01"), ChildOf(hand)))
        .id();
    let (children, names, pieces) = state.get(&world).expect("the queries");
    assert_eq!(
        own_bone(holder, "Bone_weapon_01", (&children, &names, &pieces)),
        Some(own)
    );
}

#[test]
fn a_queue_steers_a_walk_short_of_its_target_only() {
    let (far, leg) = (Vec3::new(5000.0, 0.0, 0.0), Vec3::new(1400.0, 0.0, 0.0));
    let mut walk = Walk::run(far, None, 276.0);
    let planned =
        |to: Vec3| paths::Planned::new(to, to, paths::Course::Straight(Vec2::ZERO), Vec3::ZERO);
    walk.course = Some(planned(leg));
    walk.steer();
    assert!(walk.course.is_none());
    walk.course = Some(planned(far));
    walk.steer();
    assert!(walk.course.is_some());
}

#[test]
fn a_piece_carried_already_is_taken_out_of_the_equipment_once() {
    let piece = |model: &str, hand| Piece {
        item: 0,
        model: model.into(),
        texture: None,
        hand,
        mount: Mount::Worn,
    };
    let equip = |piece| Equip {
        piece,
        gltf: Handle::default(),
        texture: None,
        ready: true,
        waits: 0,
    };
    let helmet = piece("helmet.glb", Hand::Right);
    let mut equipment = Equipment(vec![
        equip(helmet.clone()),
        equip(piece("sword.glb", Hand::Right)),
    ]);
    assert!(equipment.take(&helmet));
    assert!(!equipment.take(&helmet));
    // Another hand is another piece.
    assert!(!equipment.take(&piece("sword.glb", Hand::Left)));
    assert_eq!(equipment.0.len(), 1);
}

#[test]
fn an_item_taken_before_its_holders_scene_spawns_waits_for_it() {
    use bevy::asset::AssetApp;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<Gltf>()
    .init_asset::<GltfNode>()
    .init_asset::<WorldAsset>()
    .init_asset::<Image>()
    .add_systems(Update, equip);
    let assets = app.world().resource::<AssetServer>().clone();
    let sword = Piece {
        item: 1753,
        model: "sword.glb".into(),
        texture: None,
        hand: Hand::Right,
        mount: Mount::Hand,
    };
    // A holder whose scene is in takes it at once; one whose scene is still to spawn, an
    // undead changed into a type whose model is still loading, waits for it (#4329).
    let at_once = Equip::taken(sword.clone(), &assets, true);
    assert!(at_once.ready);
    assert_eq!(at_once.waits, 0);
    let later = Equip::taken(sword, &assets, false);
    assert!(!later.ready);
    assert_eq!(later.waits, SETTLES);
    // Its holder has no bones yet, and the item stays to attach.
    let holder = app.world_mut().spawn(Equipment(vec![later])).id();
    app.update();
    let equipment = app.world().get::<Equipment>(holder);
    assert_eq!(equipment.map(|equipment| equipment.0.len()), Some(1));
}

#[test]
fn a_createnpc_of_the_tag_0x11_joins_its_group_apart_from_the_fills_packs() {
    let op = |tag, value| Operand { tag, value };
    // The start's bears by the boss 689, of one group (#669).
    let bear = [
        op(0x08, Value::Marker),
        op(GROUP, Value::I32(815)),
        op(0x46, Value::Marker),
    ];
    assert_eq!(script_group(&bear), Some(SCRIPT_GROUP | 815));
    assert_eq!(script_group(&[op(GROUP, Value::I32(0))]), None);
    assert_eq!(script_group(&[op(0x08, Value::Marker)]), None);
    // The last counts; a pack's number, below 10,000,000, never meets a script's.
    let twice = [op(GROUP, Value::I32(3)), op(GROUP, Value::I32(4))];
    assert_eq!(script_group(&twice), Some(SCRIPT_GROUP | 4));
    const { assert!(SCRIPT_GROUP > 99 * 100_000 + 99 * 1000 + 999) };
}

#[test]
fn textures_are_found_by_their_record_number() {
    let assets =
        std::env::temp_dir().join(format!("opensacred-game-textures-{}", std::process::id()));
    let dir = assets.join("textures").join("texture");
    fs::create_dir_all(&dir).unwrap();
    for name in [
        "07442-chest02.ktx2",
        "00001-cab.ktx2",
        "notes.txt",
        "x-y.ktx2",
    ] {
        fs::write(dir.join(name), b"").unwrap();
    }
    let files = texture_files(&assets).unwrap();
    fs::remove_dir_all(&assets).unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(files[&7442], "textures/texture/07442-chest02.ktx2");
    assert_eq!(files[&1], "textures/texture/00001-cab.ktx2");
}

#[test]
fn a_socket_is_placed_by_the_scales_above_it_and_posed_without_them() {
    let close = |a: Vec3, b: Vec3| (a - b).length() < 1e-5;
    // A dagger's socket under a node of scale 0.4 (#814): its translation counts 0.4 of
    // itself, turned by the node; the pose keeps the rotations and no scale.
    let blade = Transform::from_xyz(0.0, -2.0, 0.0)
        .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
        .with_scale(Vec3::splat(0.4));
    let socket = Transform::from_xyz(7.0, 0.5, 1.0)
        .with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
        .with_scale(Vec3::splat(0.25));
    let pose = Chain::ROOT.then(&blade).then(&socket).pose();
    assert!(close(pose.translation, Vec3::new(-0.2, 0.8, 0.4)));
    let turned = blade.rotation * socket.rotation;
    assert!(pose.rotation.abs_diff_eq(turned, 1e-6));
    assert_eq!(pose.scale, Vec3::ONE);
    // A bone of a general scale/shear `R · U · diag(s) · Uᵀ`, which the converter writes as
    // an outer node turned by `R · U` and scaled, and an inner one turned by `Uᵀ`: the pose
    // turns by `R`, the bone's own rotation, and its child lies where the matrix puts it.
    let r = Quat::from_rotation_y(0.7);
    let u = Quat::from_rotation_x(0.3);
    let outer = Transform::from_xyz(1.0, 2.0, 3.0)
        .with_rotation(r * u)
        .with_scale(Vec3::new(0.5, 2.0, 1.0));
    let inner = Transform::from_rotation(u.inverse());
    let child = Transform::from_xyz(0.0, 1.0, 0.0);
    let sheared = Chain::ROOT.then(&outer).then(&inner);
    assert!(sheared.pose().rotation.abs_diff_eq(r, 1e-6));
    let matrix = outer.to_matrix() * inner.to_matrix();
    let expected = matrix.transform_point3(Vec3::Y);
    assert!(close(sheared.then(&child).pose().translation, expected));
}

#[test]
fn a_heading_is_an_angle_on_the_screen() {
    let close = |a: Vec3, b: Vec3| (a - b).length() < 1e-6;
    // To the right on the screen, between the grid's x and its −y; down, between x and y.
    assert!(close(heading(0.0), Vec3::new(1.0, 0.0, -1.0).normalize()));
    assert!(close(heading(90.0), Vec3::new(1.0, 0.0, 1.0).normalize()));
    // At its angle on the screen, clockwise from the right: a chest of heading 20 shows its
    // long side almost level, one of 330 up and to the right.
    for degrees in [0.0_f32, 20.0, 45.0, 135.0, 200.0, 330.0] {
        let direction = heading(degrees);
        let on_screen = Vec2::new(direction.dot(iso::right()), -direction.dot(iso::up()));
        let (sin, cos) = degrees.to_radians().sin_cos();
        assert!(
            (on_screen.normalize() - Vec2::new(cos, sin)).length() < 1e-5,
            "{degrees}: {on_screen}"
        );
    }
}

#[test]
fn an_objects_model_shows_where_its_world_position_does() {
    use opensacred_data::world::{Cell, Sector};
    let op = |tag, value| Operand { tag, value };
    // A door of cell (10, 20) whose world position lies three cells along x off its centre.
    let ops = [
        op(0x02, Value::I32(5650)),
        op(0x04, Value::I32x3([10, 20, 0])),
        op(WORLD_POSITION, Value::I32x3([724, 1100, 0])),
        op(TRIGGER, Value::Str("door_1".into())),
    ];
    let drawn = drawn_at(&ops);
    assert_eq!(drawn, Some(Vec2::new(724.0, 1100.0)));
    assert_eq!(drawn_at(&ops[..2]), None);
    // Without its cell, it stands in the cell under its world position (#2069).
    assert_eq!(world_cell(&ops), Some((13, 20, 0)));
    assert_eq!(world_cell(&ops[..2]), None);
    // The ground a creature stands on rises from the cells' column 12 on.
    let cell = |raised: bool| Cell {
        tile: 0,
        overlays: Vec::new(),
        heights: [0; 4],
        light: [255; 4],
        heights2: [if raised { 8 } else { 0 }; 4],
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
        cells: (0..SIDE * SIDE).map(|i| cell(i % SIDE >= 12)).collect(),
        statics: Vec::new(),
        layers: Vec::new(),
        buildings: Vec::new(),
    });
    let centre = iso::ground(10.5, 20.5);
    let at = centre.with_y(heights.standing(centre.x, centre.z, None).unwrap());
    // Where the screen shows its world position at height 0, at its cell's height, its cell's
    // centre staying its logical position: the ground raised at the world position is not
    // read, as the client reads none there.
    let close = |a: Vec3, b: Vec3| (a - b).length() < 1e-2;
    assert!(heights.standing(724.0, 1100.0, None).unwrap() > at.y);
    assert_eq!(at.y, 0.0);
    assert!(close(
        model_position(at, drawn),
        Vec3::new(724.0, 0.0, 1100.0)
    ));
    // A door on a building's upper storey, 263 units up, whose world position lies on the
    // ground in front of the building, as the editor took it: its leaf stands on the floor,
    // √(3/2) units along X and Z for a unit of the floor's height, the client's 1.92 world
    // units for a unit of the models' height (`0x485C10`).
    let floor = at.with_y(263.0);
    let along = 263.0 * 1.5_f32.sqrt();
    assert!(close(
        model_position(floor, Some(Vec2::new(300.0, 400.0))),
        Vec3::new(300.0 + along, 263.0, 400.0 + along)
    ));
    // Without a world position at its cell's centre.
    assert_eq!(model_position(at, None), at);
    assert_eq!(model_position(floor, None), floor);
}

#[test]
fn an_equip_npc_puts_its_items_on_the_creature_made_before_it() {
    let op = |tag, value| Operand { tag, value };
    let named = |kind, name: &str, rest: &[Operand]| {
        let mut ops = vec![op(0x01, Value::Str(name.into()))];
        ops.extend_from_slice(rest);
        Record {
            kind,
            body: Body::Operands(ops),
        }
    };
    let items = |items: &[i32]| -> Vec<Operand> {
        items.iter().map(|&i| op(0x02, Value::I32(i))).collect()
    };
    // The Daemon's quest 209's captive and the abbess of `help47`, her name cased otherwise
    // than her `EquipNPC`s' (`0x481D80`, #2752); an `EquipNPC` before its creature, or of a
    // creature made by no record here, puts nothing.
    let records = [
        named(EQUIP_NPC, "res:17436", &items(&[4010])),
        named(CREATE_NPC, "res:17436", &items(&[132])),
        named(EQUIP_NPC, "res:17436", &items(&[4015])),
        named(EQUIP_NPC, "res:17436", &items(&[4011, 4013])),
        named(CREATE_NPC, "Res:18245", &items(&[132])),
        named(EQUIP_NPC, "res:18245", &items(&[4017])),
        named(EQUIP_NPC, "res:1", &items(&[4012])),
    ];
    let records: Vec<&Record> = records.iter().collect();
    let made: HashMap<*const Record, usize> = [(1, 0), (4, 1)]
        .iter()
        .map(|&(r, index)| (std::ptr::from_ref(records[r]), index))
        .collect();
    let mut placements = vec![Placement::default(); 2];
    let equips = set_states(&records, &made, &mut placements, &[]);
    assert_eq!(
        equips,
        [(0, vec![4015]), (0, vec![4011, 4013]), (1, vec![4017])]
    );
}

#[test]
fn a_set_npc_state_gives_the_creature_it_names_its_level_or_makes_it_a_boss() {
    let op = |tag, value| Operand { tag, value };
    let named = |kind, name: &str, rest: &[Operand]| {
        let mut ops = vec![op(0x01, Value::Str(name.into()))];
        ops.extend_from_slice(rest);
        Record {
            kind,
            body: Body::Operands(ops),
        }
    };
    let level = |n| op(LEVEL, Value::I32(n));
    let trader = op(0x63, Value::Str("res:17321".into()));
    // The stable of 64,41: the trader, a horse whose `SetNPCState` gives it 13 in place of
    // the level its `CreateNPC` gave it (a `SetNPCState` before it names none yet), and one
    // whose `SetNPCState` gives none.
    let records = [
        named(CREATE_NPC, "res:17321", &[op(0x02, Value::I32(656))]),
        named(SET_NPC_STATE, "res:17421", &[level(7), trader.clone()]),
        named(
            CREATE_NPC,
            "Res:17421",
            &[op(0x02, Value::I32(551)), op(0x90, Value::I32(4))],
        ),
        named(SET_NPC_STATE, "res:17421", &[level(13), trader.clone()]),
        named(CREATE_NPC, "res:17424", &[op(0x02, Value::I32(551))]),
        named(SET_NPC_STATE, "res:17424", &[trader]),
        // A boss of a quest's, and a creature that made no placement.
        named(CREATE_NPC, "res:17190", &[op(0x02, Value::I32(76))]),
        named(
            SET_NPC_STATE,
            "res:17190",
            &[op(0x08, Value::Marker), level(1000)],
        ),
        named(CREATE_NPC, "res:17999", &[op(0x02, Value::I32(76))]),
        named(SET_NPC_STATE, "res:17999", &[level(9)]),
    ];
    let records: Vec<&Record> = records.iter().collect();
    let made: HashMap<*const Record, usize> = [0, 2, 4, 6]
        .iter()
        .enumerate()
        .map(|(index, &r)| (std::ptr::from_ref(records[r]), index))
        .collect();
    let mut placements = vec![Placement::default(); 4];
    placements[1].tag = 4;
    set_states(&records, &made, &mut placements, &[]);
    let levels: Vec<(u32, fight::Rank)> = placements.iter().map(|p| (p.tag, p.rank)).collect();
    assert_eq!(
        levels,
        [
            (0, fight::Rank::Common),
            (13, fight::Rank::Common),
            (0, fight::Rank::Common),
            (1000, fight::Rank::Boss),
        ]
    );
}

#[test]
fn a_boss_or_a_champion_not_hostile_to_the_hero_is_made_at_the_marker_level() {
    // docs/re/fight.md, "Bosses and champions" (#4366): one not hostile to the hero waits at the
    // marker level 1 for its first fight, whose opponent's level it then takes; one hostile to
    // it is made at the hero's level and more.
    let rules = fight::Rules::default();
    let values = spawning::SpawnValues {
        density: 0,
        lowest: 1,
        highest: 30,
    };
    let hero = (30, fight::Played::default());
    let peaceful = Placement {
        rank: fight::Rank::Champion,
        side: 7,
        creature: (203, 0, 0),
        ..Placement::default()
    };
    assert!(peaceful.unfought());
    assert_eq!(peaceful.made_level(1, hero, &values, &rules), 1);
    // Struck by a bear of level 11, it takes 13 (`npcs::first_fight`).
    let bear = (11, fight::Played::default());
    assert_eq!(
        fight::Rank::Champion.level(1, bear, &values, false, &rules),
        13
    );
    let hostile = Placement {
        side: 2,
        ..peaceful.clone()
    };
    assert!(!hostile.unfought());
    assert_eq!(hostile.made_level(1, hero, &values, &rules), 32);
    // A common creature keeps the level asked for, whatever its side.
    let common = Placement {
        rank: fight::Rank::Common,
        ..peaceful
    };
    assert!(!common.unfought());
    assert_eq!(common.made_level(9, hero, &values, &rules), 9);
}

#[test]
fn a_goto_or_a_teleport_sends_its_creature_to_a_cell_a_place_or_a_creature() {
    let op = |tag, value| Operand { tag, value };
    let named = positions(&[Record {
        kind: DEF_POS,
        body: Body::Operands(vec![
            op(0x01, Value::Str("Novizin1".into())),
            op(0x0B, Value::I32(3237)),
            op(0x0B, Value::I32(2514)),
        ]),
    }]);
    assert_eq!(
        whither(&[op(0x04, Value::I32x3([3237, 2519, 1]))], 0x04, &named),
        Some(Whither::Cell((3237, 2519, 1)))
    );
    assert_eq!(
        whither(&[op(0x04, Value::Name("Novizin1".into()))], 0x04, &named),
        Some(Whither::Cell((3237, 2514, 0)))
    );
    assert_eq!(
        whither(&[op(0x04, Value::Str("CPOS:HERO".into()))], 0x04, &named),
        Some(Whither::Creature(None))
    );
    assert_eq!(
        whither(
            &[op(0x04, Value::Str("CPOS:res:17190".into()))],
            0x04,
            &named
        ),
        Some(Whither::Creature(Some("res:17190".into())))
    );
    assert_eq!(
        whither(&[op(0x04, Value::Name("nowhere".into()))], 0x04, &named),
        None
    );
    assert_eq!(
        whither(&[op(0x0C, Value::I32x3([1, 2, 0]))], 0x04, &named),
        None
    );
}

#[test]
fn a_set_npc_state_turns_the_creature_groups_it_and_stocks_a_horse() {
    let op = |tag, value| Operand { tag, value };
    let mut placement = Placement {
        dialogue: true,
        heading: 10.0,
        ..Placement::default()
    };
    let state = State::of(
        &[
            op(0x01, Value::Str("Res:18104".into())),
            op(0x03, Value::U16(45)),
            op(GROUP, Value::I32(2404)),
            op(STOCK, Value::Str("res:17466".into())),
        ],
        &[],
    );
    assert!(state.restates());
    state.apply(&mut placement);
    assert_eq!(placement.heading, 45.0);
    assert_eq!(placement.group, Some(SCRIPT_GROUP | 2404));
    assert!(!placement.dialogue);
    // Its level (`0x1F`) restates a creature made before (`0x461540` at `0x46213D`).
    let level = State::of(&[op(LEVEL, Value::I32(7))], &[]);
    assert!(level.restates());
    // Its hostility does (#1841): quest 1703's noble turned hostile, his side as his
    // placement's would be.
    let hostile = State::of(
        &[
            op(0x01, Value::Str("res:17219".into())),
            op(0x08, Value::Marker),
            op(0x12, Value::Marker),
        ],
        &[],
    );
    assert!(hostile.restates() && hostile.hostile == Some(true));
    assert!(minds::hostile_to_heroes(
        minds::stated_side(3, 667, hostile.word, true),
        667
    ));
}

#[test]
fn a_set_npc_state_gives_a_creature_made_before_its_flags_word() {
    let op = |tag, value| Operand { tag, value };
    // The arena's dark gladiator (#2426): made hostile, then `0x08` and `0x12` as the hero
    // steps into the arena, the flags' bit 1 by which the hero's look wakes it to fight.
    let attack = State::of(
        &[
            op(0x01, Value::Str("res:17087".into())),
            op(0x08, Value::Marker),
            op(0x12, Value::Marker),
        ],
        &[],
    );
    let mut placement = Placement {
        creature: (689, 2, 0x2000),
        side: 2,
        ..Placement::default()
    };
    attack.restate_flags(&mut placement);
    assert_eq!(placement.creature.2, 0x2001);
    assert_eq!(placement.side, 2);
    // A record of its flags alone restates a creature too.
    assert!(State::of(&[op(0x12, Value::Marker)], &[]).restates());
    // A trader's `0x800` takes its trades, its word as it was, rather than standing in it.
    let leave = State::of(&[op(0x43, Value::Marker)], &[]);
    assert_eq!(leave.flags_of(0x1, 4), (0x1, 0x0, true));
    assert_eq!(leave.flags_of(0x1, 0), (0x800, 0x800, false));
}

#[test]
fn set_icon_changes_the_first_entry_of_its_dialogue() {
    let op = |tag, value| Operand { tag, value };
    let dialog = |name: &str, icon| Record {
        kind: 40,
        body: Body::Dialog {
            name: name.into(),
            values: [11547, icon],
        },
    };
    let set_icon = |ops: Vec<Operand>| Record {
        kind: SET_ICON,
        body: Body::Operands(ops),
    };
    let records = [
        dialog("first", 10),
        dialog("auftrag10", 0),
        dialog("auftrag10", 11),
        // The second `auftrag10` keeps its own; one of no name changes nothing here.
        set_icon(vec![
            op(0x01, Value::Str("AUFTRAG10".into())),
            op(0x0B, Value::I32(13)),
        ]),
        set_icon(vec![op(0x0B, Value::I32(8))]),
        set_icon(vec![
            op(0x01, Value::Str("nowhere".into())),
            op(0x0B, Value::I32(1)),
        ]),
    ];
    let refs: Vec<&Record> = records.iter().collect();
    let (dialogues, mut icons) = dialogue_table(&refs);
    assert_eq!(icons, [10, 10, 0, 11]);
    reicon(&dialogues, &mut icons, set_icons(&records));
    assert_eq!(icons, [10, 10, 13, 11]);
    assert_eq!(dialogues[2], "auftrag10");
    // The first entry twice, its first copy's name cleared, so that it is the index 1.
    assert_eq!(dialogues[..2], [String::new(), "first".to_owned()]);
}

#[test]
fn the_hires_tags_add_up() {
    use crate::followers::Hire;
    let op = |tag| Operand {
        tag,
        value: Value::I32(0),
    };
    let marker = |tag| Operand {
        tag,
        value: Value::Marker,
    };
    assert_eq!(hire_of(&[op(0x01)]), None);
    assert_eq!(hire_of(&[op(0x4B)]), Some(Hire::Fights));
    assert_eq!(hire_of(&[op(0x37)]), Some(Hire::Escorts));
    assert_eq!(hire_of(&[op(0x71)]), Some(Hire::Escorts));
    // A `0x37` with a `0x4B` hires as `0x4B`; a `0x65` after a `0x37` leaves the hire.
    assert_eq!(hire_of(&[op(0x37), op(0x4B)]), Some(Hire::Fights));
    assert_eq!(hire_of(&[op(0x37), marker(0x65)]), Some(Hire::Escorts));
    assert_eq!(hire_of(&[marker(0x39)]), Some(Hire::LetsGo));
    assert_eq!(hire_of(&[op(0x4B), marker(0x39)]), Some(Hire::LetsGo));
    // A `SetNPCState` of a hire restates a creature made before it.
    assert!(State::of(&[op(0x37)], &[]).restates());
    // Its `0x6B` sets `+0x2B7` bit 8 above 0 and clears it for 0, on its placement too
    // (#2459): quest 59 hires Shareefa with `0x4B` 0 and `0x6B` 1.
    let rise = |value| Operand {
        tag: RISES,
        value: Value::I32(value),
    };
    let hires = State::of(&[op(0x0A), op(0x4B), rise(1)], &[]);
    assert_eq!(hires.rises, Some(true));
    assert_eq!(State::of(&[rise(0)], &[]).rises, Some(false));
    assert_eq!(State::of(&[op(0x4B)], &[]).rises, None);
    let mut placement = Placement::default();
    hires.restate_placement(&mut placement);
    assert!(placement.rises);
    State::of(&[rise(0)], &[]).restate_placement(&mut placement);
    assert!(!placement.rises);
}

#[test]
fn a_set_npc_states_0xa1_marks_its_creature_a_vision_for_good() {
    // Quest 56's `Game_over` marks Vilya, of the type 224, a vision (#3064), both her
    // placement and, made before, the creature in the world.
    let marker = |tag| Operand {
        tag,
        value: Value::Marker,
    };
    let marks = State::of(&[marker(VISION)], &[]);
    assert!(marks.vision && marks.restates());
    let mut placement = Placement::default();
    marks.apply(&mut placement);
    assert!(placement.vision);
    // A state with no `0xA1` leaves the mark.
    let hostile = State::of(&[marker(0x08)], &[]);
    assert!(!hostile.vision);
    hostile.restate_placement(&mut placement);
    assert!(placement.vision);
}

#[test]
fn a_derived_weapon_sounds_as_its_parent() {
    let item = |slot, sound| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: "sword.grn".into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, sound, 0, 0, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let weapon = |id, parent| opensacred_data::tables::Weapon {
        id,
        parent,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84: Vec::new(),
    };
    // The Seraphim's starting sword 7901 (parent 1724) and an occupied child slot 1713
    // (parent 1724) both take parent 1724's profile 500 (`0x4257A0` overwrites occupied child
    // slots); a base type 1712 (`parent == 0`) keeps its own profile 501.
    let (sword, own, overridden) = (item(1724, 500), item(1712, 501), item(1713, 502));
    let items = HashMap::from([(1724, &sword), (1712, &own), (1713, &overridden)]);
    let weapons = [
        weapon(7901, 1724),
        weapon(1724, 0),
        weapon(1712, 0),
        weapon(1713, 1724),
    ];
    let gear = gear_table(
        &items,
        &weapons,
        &HashMap::new(),
        &[],
        (&HashMap::new(), &HashMap::new()),
        &[7901, 1712, 1713],
    );
    assert_eq!(gear[&7901].sound, 500);
    assert_eq!(gear[&1712].sound, 501);
    assert_eq!(gear[&1713].sound, 500);
}

#[test]
fn a_weapon_of_no_profile_sounds_as_a_weapon_of_its_family() {
    let item = |slot, sound| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: "sword.grn".into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, sound, 0, 0, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let weapon = |id, family: u16| opensacred_data::tables::Weapon {
        id,
        parent: 0,
        name: String::new(),
        floats_00: [0.0; 5],
        bytes_14: [0; 4],
        float_18: 0.0,
        bytes_1c: [0; 8],
        words_84: vec![family << 8],
    };
    // The C library's first draw after `srand(1242)`: 4094, the fifth of the swords' 1729;
    // after `srand(1711)`, 5626, the second, 1725.
    assert_eq!([first_rand(1242), first_rand(1711)], [4094, 5626]);
    let (daemons, other, quiet) = (item(1242, 0), item(1711, 0), item(1999, 0));
    let (fifth, second) = (item(1729, 505), item(1725, 502));
    let items = HashMap::from([
        (1242, &daemons),
        (1711, &other),
        (1999, &quiet),
        (1729, &fifth),
        (1725, &second),
    ]);
    let weapons = [weapon(1242, 0), weapon(1711, 0), weapon(1999, 3)];
    let gear = gear_table(
        &items,
        &weapons,
        &HashMap::new(),
        &[],
        (&HashMap::new(), &HashMap::new()),
        &[1242, 1711, 1999],
    );
    assert_eq!(gear[&1242].sound, 505);
    assert_eq!(gear[&1711].sound, 502);
    // A family of no list stays silent.
    assert_eq!(gear[&1999].sound, 0);
}

/// What two soldiers' types are made of: 279 of the class 3, holding the shield 1211, and 276
/// of the class 7, with the shields 1211 and 1209, and their models' clips.
fn soldiers() -> (Makers, HashMap<String, motions::Slots>) {
    let item = |slot, name: &str, category: u8| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: name.into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    let makers = Makers {
        assets: std::path::PathBuf::new(),
        switches: Vec::new(),
        parents: HashMap::new(),
        resolved: None,
        items: HashMap::from([
            (279, item(279, "soldier.grn", 0)),
            (276, item(276, "renegade.grn", 0)),
            (1211, item(1211, "shield_a.grn", SHIELD)),
            (1209, item(1209, "shield_b.grn", SHIELD)),
        ]),
        kinds: HashMap::new(),
        models: HashMap::from([
            ("SOLDIER.GRN".to_owned(), "models/soldier.glb".to_owned()),
            ("RENEGADE.GRN".to_owned(), "models/renegade.glb".to_owned()),
            ("SHIELD_A.GRN".to_owned(), "models/shield_a.glb".to_owned()),
            ("SHIELD_B.GRN".to_owned(), "models/shield_b.glb".to_owned()),
        ]),
        textures: HashMap::new(),
        speeds: HashMap::from([(279, [100, 200]), (276, [110, 220])]),
        classes: HashMap::from([(279, 3), (276, 7)]),
        bases: HashMap::new(),
        record_flags: HashMap::new(),
        shadowless: HashSet::new(),
    };
    let slots = HashMap::from([
        ("models/soldier.glb".to_owned(), motions::Slots::default()),
        ("models/renegade.glb".to_owned(), motions::Slots::default()),
    ]);
    (makers, slots)
}

#[test]
fn an_equip_npc_takes_a_two_handed_or_ranged_weapon_out_of_the_hands_first() {
    let (mut makers, _) = soldiers();
    let item = |slot, name: &str, category: u8| Item {
        slot,
        kind: 2,
        class: 0,
        subclass: 0,
        name: name.into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    for (slot, name, category, kind) in [
        (1729, "sword.grn", WEAPON, Some(1)),
        (1726, "sword_2handed.grn", WEAPON, Some(2)),
        (1733, "bow_long.grn", WEAPON, Some(BOW)),
        (4067, "special.grn", WEAPON, Some(1)),
        (1200, "shield_kite.grn", SHIELD, None),
        (3852, "gladiator_metal_02.grn", 6, None),
    ] {
        makers.items.insert(slot, item(slot, name, category));
        if let Some(kind) = kind {
            makers.kinds.insert(slot, kind);
        }
    }
    // A derived fist weapon (2865 to 2894): kind 0, parent among 4067 to 4072 (#5799).
    makers.parents.insert(2865, 4067);
    makers.kinds.insert(2865, 0);
    // `0x481D80`: before each item, a weapon in a hand of the kinds 2, 3, 4, 7 or 12, or of
    // the types 4067 to 4072 (directly or by parent), is taken out (`0x5CECD0`, #2756, #5799);
    // the item goes after the others.
    assert_eq!(makers.equipped(&[1726], &[1729]), [1729]);
    assert_eq!(makers.equipped(&[1733], &[1729]), [1729]);
    assert_eq!(makers.equipped(&[4067], &[1729]), [1729]);
    assert_eq!(makers.equipped(&[2865], &[1729]), [1729]);
    // A one-handed weapon, a shield and an armour stay.
    assert_eq!(makers.equipped(&[1729], &[1200]), [1729, 1200]);
    assert_eq!(makers.equipped(&[3852, 1726], &[1729]), [3852, 1729]);
    // Each item in turn: the bow given first goes as the shield comes, and as the sword does.
    assert_eq!(makers.equipped(&[1729], &[1733, 1200]), [1729, 1200]);
    assert_eq!(makers.equipped(&[], &[1733, 1729]), [1729]);
    assert!(!taken_out(1729, 0, WEAPON, Some(1)) && !taken_out(1200, 0, SHIELD, None));
    assert!(taken_out(4072, 0, WEAPON, None) && !taken_out(4073, 0, WEAPON, None));
    assert!(taken_out(2865, 4067, WEAPON, Some(0)) && !taken_out(2865, 0, WEAPON, Some(0)));
    assert!(taken_out(1, 0, WEAPON, Some(12)) && !taken_out(1, 0, WEAPON, Some(5)));
    assert!(taken_out(1853, 0, WEAPON, Some(14)));
}

#[test]
fn a_create_obj_of_a_quest_item_lays_it_to_be_picked_up() {
    let (mut makers, mut slots) = soldiers();
    let item = |slot, name: &str, category: u8| Item {
        slot,
        kind: 34,
        class: 1,
        subclass: 8,
        name: name.into(),
        texture: 0,
        sprite: 0,
        byte_03: 0,
        words_08: [0; 2],
        words_14: [0, 0, 0, 0, 0, 0, u32::from(category) << 16, 0],
        bytes_34: [0; 3],
        byte_57: 0,
        words_58: [0; 10],
    };
    makers.items.insert(6001, item(6001, "bush01.grn", 15));
    makers.items.insert(5218, item(5218, "chest.grn", CHEST));
    // Both of a `Weapon.pak` record, which `0x434070` passes (#3065).
    makers.kinds.insert(6001, 0);
    makers.kinds.insert(5218, 0);
    let signpost = Item {
        subclass: UNTAKEABLE,
        ..item(4993, "wegweiser_01.grn", 15)
    };
    makers.items.insert(4993, signpost.clone());
    makers.models.insert(
        "WEGWEISER_01.GRN".to_owned(),
        "models/wegweiser_01.glb".to_owned(),
    );
    makers
        .models
        .insert("BUSH01.GRN".to_owned(), "models/bush01.glb".to_owned());
    makers
        .models
        .insert("CHEST.GRN".to_owned(), "models/chest.glb".to_owned());
    let op = |tag, value| Operand { tag, value };
    let mut made = |kind: u32, rest: &[Operand]| {
        let mut ops = vec![
            op(0x01, Value::Str("res:ZIELOBJEKT_15001".into())),
            op(0x02, Value::I32(i32::try_from(kind).expect("a type"))),
            op(0x04, Value::I32x3([3252, 2546, 0])),
        ];
        ops.extend_from_slice(rest);
        let record = Record {
            kind: CREATE_OBJ,
            body: Body::Operands(ops.clone()),
        };
        makers
            .placement(
                &record,
                &ops,
                Origin::default(),
                (&Places::default(), &HashMap::new()),
                (&mut slots, &mut spawning::Rng::of(0, 0, 0x48_2510)),
            )
            .expect("made")
            .expect("placed")
    };
    // Quest 15001's plant: `0x41` `od_15001`, `0x61` and `0x8E` (#1256).
    let take = op(ON_TAKE, Value::Str("od_15001".into()));
    let plant = made(
        6001,
        &[
            take.clone(),
            op(0x61, Value::Marker),
            op(QUEST_ITEM, Value::Marker),
        ],
    );
    assert!(plant.object);
    assert_eq!(plant.quest, Some(Some("od_15001".to_owned())));
    assert!(!plant.special);
    // Without `0x8E` it is no quest's item lying, whose taking runs its function all the
    // same (quest 10254's note, #2891), and a chest, which nobody picks up, none either.
    let note = made(6001, std::slice::from_ref(&take));
    assert_eq!(note.quest, None);
    assert!(note.lies);
    assert!(!note.special);
    assert_eq!(note.taking.as_deref(), Some("od_15001"));
    assert_eq!(made(6001, &[]).taking, None);
    assert_eq!(
        made(5218, &[take, op(QUEST_ITEM, Value::Marker)]).quest,
        None
    );
    let of = |category| item(1, "item.grn", category);
    assert!(takeable(&of(5)) && takeable(&of(15)) && takeable(&of(33)));
    assert!(!takeable(&of(4)) && !takeable(&of(10)) && !takeable(&of(12)));
    assert!(!takeable(&of(26)));
    // A plain item of a `CreateObj` lies to be picked up, a signpost not (#1476).
    let plain = made(6001, &[]);
    assert!(plain.lies && !plain.special);
    assert!(!takeable(&signpost));
    let sign = made(4993, &[]);
    assert!(sign.object && !sign.lies && sign.quest.is_none() && sign.special);
    // An item's type sinks under a liquid's surface, a chest's not, nor a type of no
    // `Weapon.pak` record (`0x62AE90`, #3065).
    assert!(made(6001, &[]).sinks);
    assert!(!made(5218, &[]).sinks);
    assert!(!sign.sinks);
    // The tag `0x3F` gives a lying item straight into the backpack (#3543); without it, or
    // on a signpost, none goes.
    let given = made(6001, &[op(TO_PACK, Value::Marker)]);
    assert!(given.lies && given.to_pack);
    assert!(!made(6001, &[]).to_pack);
    let posted = made(4993, &[op(TO_PACK, Value::Marker)]);
    assert!(posted.to_pack && !posted.lies);
}

#[test]
fn a_create_npc_of_a_turned_area_makes_the_lists_type() {
    let (makers, slots) = soldiers();
    let op = |tag, value| Operand { tag, value };
    let made = |rest: &[Operand]| {
        let mut ops = vec![
            op(0x01, Value::Str("NON_UNIQUE".into())),
            op(0x02, Value::I32(279)),
            op(0x04, Value::I32x3([3200, 2500, 0])),
        ];
        ops.extend_from_slice(rest);
        let record = Record {
            kind: CREATE_NPC,
            body: Body::Operands(ops.clone()),
        };
        makers
            .placement(
                &record,
                &ops,
                Origin {
                    enter: true,
                    ..Origin::default()
                },
                (&Places::default(), &HashMap::new()),
                (&mut slots.clone(), &mut spawning::Rng::of(0, 0, 0x48_2510)),
            )
            .expect("made")
            .expect("placed")
    };
    // Its last spell's name: a spell, the chooser's 255 for a name not known, or its mark
    // cleared by `ECS_NOSPELL` (`0x483D01`).
    let spelled = |name: &str| made(&[op(ART, Value::Str(name.into()))]);
    let meteor = spelled("ECS_METEOR");
    assert_eq!((meteor.spell, meteor.unmarked), (26, false));
    let hellfire = spelled("ECS_HELLFIRE");
    assert_eq!((hellfire.spell, hellfire.unmarked), (255, false));
    let none = spelled("ECS_NOSPELL");
    assert_eq!((none.spell, none.unmarked), (0, true));
    let plain = made(&[]);
    assert_eq!((plain.spell, plain.unmarked), (0, false));
    // An `Enter`'s soldier in the guards' mode (`_46`), peaceful, keeps its type: its record
    // has no `0x6B`, as the original's soldiers came again after `GoodToBad` (#1102).
    assert!(!made(&[op(0x46, Value::Marker)]).turns());
    // `0x8D` makes it peaceful though `0x08` comes before, and emerges (#2461), quest 74's
    // Sakkara demon's tags.
    let hostile = made(&[op(0x08, Value::Marker)]);
    let emerging = made(&[
        op(0x08, Value::Marker),
        op(0x12, Value::Marker),
        op(EMERGES, Value::Marker),
    ]);
    assert!(!hostile.emerges);
    assert!(emerging.emerges);
    assert_eq!(emerging.hostility, Some(false));
    assert_eq!(hostile.hostility, Some(true));
    // One of a `0x6B` of 0 takes `GoodToBad`'s pair of area 4, which turns it into 276 in the
    // mode of `0x12`, hostile.
    let soldier = made(&[op(0x46, Value::Marker), op(RISES, Value::I32(0))]);
    assert!(soldier.turns());
    assert!(!minds::hostile_to_heroes(soldier.side, 279));
    let mut lists = quests::AreaTypes::default();
    lists.add(
        4,
        &[279, 276],
        quests::region_change_word([0x08, 0x12]),
        false,
    );
    let turn = lists.turn(4, soldier.creature.0).expect("a pair of 279");
    let turned = makers
        .retype(&soldier, turn, &mut slots.clone())
        .expect("its clips")
        .expect("its model");
    assert_eq!(turned.model, "models/renegade.glb");
    assert_eq!(turned.creature.0, 276);
    assert_eq!(turned.creature.2, 0x1);
    assert_eq!(turned.speed, [110.0, 220.0]);
    assert_eq!(turned.cell, soldier.cell);
    // Its record's hostility none and its new mode 1, it takes the class 7, a friend of the
    // heroes.
    assert_eq!(turned.side, 7);
    assert!(!minds::hostile_to_heroes(turned.side, 276));
    // A trader, and one of a `0x6B` above 0, keep their types.
    assert!(!made(&[op(0x24, Value::Marker), op(RISES, Value::I32(0))]).turns());
    assert!(!made(&[op(RISES, Value::I32(1))]).turns());
    assert!(made(&[op(RISES, Value::I32(0))]).turns());
    // A play's `CreateNPC` takes the pair of its cell's area that `scripts` marked it with.
    let marked = [
        op(0x02, Value::I32(279)),
        op(AREA_TURN, Value::I32x3([4, 276, 1])),
        op(AREA_TURN, Value::I32x3([5, 296, 0])),
    ];
    assert_eq!(
        area_turn(&marked, 4),
        Some(quests::Turn {
            from: 279,
            to: 276,
            flags: 1
        })
    );
    assert_eq!(area_turn(&marked, 5).map(|turn| turn.to), Some(296));
    assert_eq!(area_turn(&marked, 6), None);
}

#[test]
fn a_region_change_makes_its_areas_soldier_hostile_of_the_new_type_with_its_items() {
    let (makers, mut slots) = soldiers();
    let op = |tag, value| Operand { tag, value };
    let ops = vec![
        op(0x01, Value::Str("NON_UNIQUE".into())),
        op(0x02, Value::I32(279)),
        op(0x02, Value::I32(1211)),
        op(0x04, Value::I32x3([3200, 2500, 0])),
        op(0x46, Value::Marker),
    ];
    let record = Record {
        kind: CREATE_NPC,
        body: Body::Operands(ops.clone()),
    };
    let soldier = makers
        .placement(
            &record,
            &ops,
            Origin::default(),
            (&Places::default(), &HashMap::new()),
            (&mut slots, &mut spawning::Rng::of(0, 0, 0x48_2510)),
        )
        .expect("made")
        .expect("placed");
    assert_eq!(soldier.items, [1211]);
    assert_eq!(soldier.equipment[0].model, "models/shield_a.glb");
    assert!(soldier.changes());
    // `GoodToBad`'s record of area 4: the soldier, its shield, its word and its side.
    let change = quests::AreaChange {
        area: 4,
        types: vec![279, 276, 1211, 1209],
        word: quests::region_change_word([0x08, 0x12]),
        hostile: Some(true),
    };
    let changed = makers
        .change(&soldier, &change, &mut slots)
        .expect("its clips")
        .expect("turned");
    assert_eq!(changed.creature.0, 276);
    assert_eq!(changed.model, "models/renegade.glb");
    assert_eq!(changed.items, [1209]);
    assert_eq!(changed.equipment[0].model, "models/shield_b.glb");
    assert_eq!(changed.creature.2, 0x1);
    assert_eq!(changed.side, 2);
    assert!(minds::hostile_to_heroes(changed.side, 276));
    // A type of none of its pairs, and a trader, are not changed.
    assert!(
        makers
            .change(&changed, &change, &mut slots)
            .expect("read")
            .is_none()
    );
    let trader = Placement {
        trades: quests::MERCHANT,
        ..soldier.clone()
    };
    assert!(!trader.changes());
    // A creature's health keeps its share as its most is made anew.
    let rules = fight::Rules::default();
    let kept = health_kept(
        fight::Health {
            current: 50,
            most: 200,
            level: 5,
        },
        &changed,
        &rules,
    );
    assert_eq!(kept.level, 5);
    assert_eq!(kept.current, kept.most / 4);
}

#[test]
fn a_creature_or_an_object_made_at_a_creature_takes_its_place() {
    let op = |tag, value| Operand { tag, value };
    let made = |kind, at: &str| Record {
        kind,
        body: Body::Operands(vec![
            op(0x02, Value::I32(697)),
            op(0x04, Value::Name(at.into())),
        ]),
    };
    let mut records = [
        made(CREATE_NPC, "CPOS:HERO"),
        made(CREATE_OBJ, "CPOS:RES:17190"),
        made(CREATE_NPC, "CPOS:res:404"),
        made(CREATE_NPC, "posAhnen"),
    ];
    locate(&mut records, |name| match name {
        None => Some((3218, 2514, 1)),
        Some("res:17190") => Some((3240, 2520, 0)),
        Some(_) => None,
    });
    let at = |record: &Record| match &record.body {
        Body::Operands(ops) => ops[1].value.clone(),
        _ => unreachable!("made with operands"),
    };
    assert_eq!(at(&records[0]), Value::I32x3([3218, 2514, 1]));
    assert_eq!(at(&records[1]), Value::I32x3([3240, 2520, 0]));
    // A creature gone, and a `DefPos`'s name, keep theirs.
    assert_eq!(at(&records[2]), Value::Name("CPOS:res:404".into()));
    assert_eq!(at(&records[3]), Value::Name("posAhnen".into()));
}

#[test]
fn a_set_npc_state_gives_the_creature_its_dialogue_side_flags_home_and_trade() {
    let op = |tag, value| Operand { tag, value };
    let marker = |tag| op(tag, Value::Marker);
    let named = |kind, name: &str, rest: &[Operand]| {
        let mut ops = vec![op(0x01, Value::Str(name.into()))];
        ops.extend_from_slice(rest);
        Record {
            kind,
            body: Body::Operands(ops),
        }
    };
    let dialog = |name: &str| Record {
        kind: 40,
        body: Body::Dialog {
            name: name.into(),
            values: [0, 0],
        },
    };
    let talk = |name: &str| op(DIALOGUE, Value::Str(name.into()));
    let records = [
        // The captain of 52,39 (`0E 46 13`), then the table's first entry.
        named(
            CREATE_NPC,
            "Res:17085",
            &[marker(0x0E), marker(0x46), marker(0x13)],
        ),
        dialog("MP_Romata_99"),
        // A dialogue named before its entry is found, as the first entry is (#5478).
        named(SET_NPC_STATE, "res:17085", &[talk("auftrag22")]),
        named(SET_NPC_STATE, "res:17085", &[talk("mp_romata_99")]),
        dialog("auftrag22"),
        named(SET_NPC_STATE, "res:17085", &[talk("AUFTRAG22")]),
        // A townsperson made hostile with a guard's mode, sent to another home.
        named(CREATE_NPC, "res:640", &[marker(0x2B)]),
        named(
            SET_NPC_STATE,
            "res:640",
            &[
                marker(0x08),
                marker(0x46),
                op(HOME, Value::I32x3([3230, 2766, 0])),
            ],
        ),
        // A trader whose mode `0x800` takes its trade away, its dialogue by number with it;
        // another made one with its dialogue stamped.
        named(CREATE_NPC, "res:656", &[marker(0x24), talk("auftrag22")]),
        named(
            SET_NPC_STATE,
            "res:656",
            &[marker(0x43), op(DIALOGUE_NUMBER, Value::I32(0))],
        ),
        named(CREATE_NPC, "res:657", &[marker(0x42)]),
        named(SET_NPC_STATE, "res:657", &[marker(0x64)]),
    ];
    let records: Vec<&Record> = records.iter().collect();
    let made: HashMap<*const Record, usize> = [0, 6, 8, 10]
        .iter()
        .enumerate()
        .map(|(index, &r)| (std::ptr::from_ref(records[r]), index))
        .collect();
    let mut placements = vec![Placement::default(); 4];
    placements[0].creature = (297, 0, ways::flags_word([0x0E, 0x46, 0x13]));
    placements[0].side = 7;
    placements[1].creature = (640, 0, ways::flags_word([0x2B]));
    placements[1].side = 3;
    placements[2].trades = quests::MERCHANT;
    placements[2].dialogue = true;
    placements[2].creature.2 = ways::flags_word([0x24]);
    placements[3].creature.2 = ways::flags_word([0x42]);
    // The captain's dialogue at each `SetNPCState`, in the table as the tree's load fills it,
    // the last its own; a name the table does not hold, or the cleared first copy's, takes it
    // away.
    let (table, _) = dialogue_table(&records);
    let mut captain = placements[0].clone();
    let state = |ops: &Record| {
        let Body::Operands(ops) = &ops.body else {
            unreachable!("a SetNPCState has operands");
        };
        State::of(ops, &table)
    };
    state(records[2]).apply(&mut captain);
    assert!(captain.dialogue);
    assert_eq!(captain.talk.as_deref(), Some("auftrag22"));
    state(records[3]).apply(&mut captain);
    assert_eq!(captain.talk.as_deref(), Some("MP_Romata_99"));
    for gone in ["nowhere", ""] {
        let mut taken = captain.clone();
        State::of(&[talk(gone)], &table).apply(&mut taken);
        assert!(!taken.dialogue && taken.talk.is_none(), "{gone:?}");
    }
    set_states(&records, &made, &mut placements, &table);
    assert!(placements[0].dialogue);
    assert_eq!(placements[0].talk.as_deref(), Some("auftrag22"));
    assert_eq!(placements[0].side, 7);
    assert_eq!(placements[0].creature.2, 0x2);
    // The townsperson on the side 14, a guard, at home at 3230,2766.
    assert_eq!(placements[1].side, 14);
    assert_eq!(placements[1].creature.2, 0x4000);
    assert_eq!(placements[1].home, Some((3230, 2766)));
    // The trader no more, its mode as it was, its dialogue gone; the other a trader that
    // talks.
    assert_eq!(placements[2].trades, 0);
    assert!(!placements[2].dialogue);
    assert_eq!(placements[2].creature.2, ways::flags_word([0x24]));
    assert_eq!(placements[3].trades, quests::TRADER);
    assert!(placements[3].dialogue);
    assert_eq!(placements[3].creature.2, 0x400);
}

#[test]
fn a_create_npc_names_its_quests_weapon_by_its_last_tag_0x9d() {
    let op = |tag, value| Operand { tag, value };
    let named = |names: &[&str]| {
        let mut ops = vec![op(0x02, Value::I32(312))];
        ops.extend(
            names
                .iter()
                .map(|&name| op(QUEST_WEAPON, Value::Str(name.into()))),
        );
        quest_weapon(&ops)
    };
    assert_eq!(named(&[]), None);
    assert_eq!(named(&[""]), None);
    assert_eq!(named(&["SAM3_WAFFE"]).as_deref(), Some("sam3_waffe"));
    assert_eq!(named(&["x", "17684"]).as_deref(), Some("17684"));
}

#[test]
fn a_create_npc_takes_the_last_of_its_level_tags() {
    let op = |tag, value| Operand { tag, value };
    let creature = op(0x02, Value::I32(32));
    let tagged = |tags: &[Value]| {
        let mut ops = vec![creature.clone()];
        ops.extend(tags.iter().map(|value| op(LEVEL, value.clone())));
        ops.push(op(0x08, Value::Marker));
        level_tag(&ops)
    };
    assert_eq!(tagged(&[]), 0);
    assert_eq!(tagged(&[Value::I32(5)]), 5);
    // The bosses of a fight that names their level twice (`bosskampf1_9011`).
    assert_eq!(tagged(&[Value::I32(1000), Value::I32(1000)]), 1000);
    assert_eq!(tagged(&[Value::I32(1000), Value::I32(6)]), 6);
    assert_eq!(tagged(&[Value::I32(-3)]), 0);
    assert_eq!(
        tagged(&[Value::I32(5), Value::Variable("dq_num".into())]),
        0
    );
    assert_eq!(
        fight::Rank::of_tag(tagged(&[Value::I32(1000)])),
        fight::Rank::Boss
    );
}

#[test]
fn creatures_made_at_a_place_of_a_radius_take_cells_of_their_own_about_it() {
    let soldier = Placement {
        cell: (1321, 2254),
        spread: 6,
        ..Placement::default()
    };
    // No sector loaded: every cell drawn is free, the first draw kept, within the radius.
    let heights = Heights::default();
    let mut drawn = HashSet::new();
    let mut cells = Vec::new();
    for index in 0..5 {
        let cell = spread_cell(&soldier, index, (&heights, None), &drawn).unwrap();
        assert!(
            (cell.0 - 1321).abs() <= 6 && (cell.1 - 2254).abs() <= 6,
            "{cell:?}"
        );
        drawn.insert(cell);
        cells.push(cell);
    }
    // The same record at the same cell each time; the five records at five cells.
    assert_eq!(
        spread_cell(&soldier, 0, (&heights, None), &HashSet::new()),
        Some(cells[0])
    );
    assert_eq!(cells.iter().collect::<HashSet<_>>().len(), 5);
    // No radius: none drawn, its record's cell kept.
    let captain = Placement {
        spread: 0,
        ..soldier.clone()
    };
    assert_eq!(spread_cell(&captain, 0, (&heights, None), &drawn), None);
}

#[test]
fn def_pos_records_name_global_cells() {
    let op = |tag, value| Operand { tag, value };
    let records = vec![
        Record {
            kind: DEF_POS,
            body: Body::Operands(vec![
                op(0x01, Value::Str("Hauptmann3".into())),
                op(0x0B, Value::I32(3349)),
                op(0x0B, Value::I32(2534)),
            ]),
        },
        Record {
            kind: CREATE_NPC,
            body: Body::Operands(vec![op(0x02, Value::I32(297))]),
        },
        Record {
            kind: DEF_POS,
            body: Body::Operands(vec![
                op(0x01, Value::Str("posSoldatenDMG".into())),
                op(0x0B, Value::I32(1321)),
                op(0x0B, Value::I32(2254)),
                op(0x0B, Value::I32(6)),
            ]),
        },
        Record {
            kind: DEF_POS,
            body: Body::Operands(vec![
                op(0x01, Value::Str("posOrkChampion".into())),
                op(0x0B, Value::I32(2872)),
                op(0x0B, Value::I32(3181)),
                op(0x0B, Value::I32(0)),
                op(0x0B, Value::I32(1)),
            ]),
        },
    ];
    let named = positions(&records);
    assert_eq!(named.places().count(), 3);
    assert_eq!(named.place("hauptmann3").unwrap().cell, (3349, 2534));
    // A name is on its fourth number's level, about it the radius of its third (#2442); a
    // cell carries its layer.
    let at = |value| position(&[op(0x02, Value::I32(5207)), op(0x04, value)], &named);
    assert_eq!(
        at(Value::Name("HAUPTMANN3".into())),
        Some(((3349, 2534, 0), 0))
    );
    assert_eq!(
        at(Value::Name("possoldatendmg".into())),
        Some(((1321, 2254, 0), 6))
    );
    assert_eq!(
        at(Value::Name("posOrkChampion".into())),
        Some(((2872, 3181, 1), 0))
    );
    assert_eq!(
        at(Value::I32x3([3259, 2569, 1])),
        Some(((3259, 2569, 1), 0))
    );
    assert_eq!(at(Value::Name("elsewhere".into())), None);
}

#[test]
fn the_creatures_that_went_with_their_sectors_come_back_as_they_were() {
    let health = |current| fight::Health {
        current,
        most: 72,
        level: 3,
    };
    let stood = |x, current| Stood {
        marked: false,
        cell: (x, 2518),
        layer: 0,
        heading: 0.0,
        health: health(current),
    };
    let mut kept = Kept::default();
    // A kept placement: anew at first, not again while it lives somewhere, where it stood
    // once it went living, never once killed.
    let goblin = Placed {
        at: (51, 39),
        source: Source::Kept(7),
    };
    assert_eq!(kept.again(7), Again::Anew);
    // Away from the world (#2406): at its own cell where its maker made it already (the
    // start or the play), not for a sector's `Init` that waits to come near.
    let own = (3349, 2534);
    assert_eq!(kept.away(7, own, true), Some(own));
    assert_eq!(kept.away(7, own, false), None);
    kept.spawned(&goblin);
    assert_eq!(kept.again(7), Again::Not);
    assert_eq!(kept.away(7, own, true), None);
    kept.gone(&goblin, Some(stood(3300, 40)));
    assert_eq!(kept.again(7), Again::AtStood(stood(3300, 40)));
    assert_eq!(kept.away(7, own, true), Some((3300, 2518)));
    assert_eq!(kept.away(7, own, false), Some((3300, 2518)));
    kept.spawned(&goblin);
    kept.gone(&goblin, None);
    assert_eq!(kept.again(7), Again::Not);
    assert_eq!(kept.away(7, own, true), None);
}

#[test]
fn a_body_that_its_dialogue_holds_lies_again_where_it_fell() {
    let health = fight::Health {
        current: 539,
        most: 539,
        level: 11,
    };
    let centre = paths::centre((5617, 2258));
    let at = Transform::from_xyz(centre.x, 0.0, centre.y);
    let stood = |dying, held| stood_of((&at, None), Some(&health), (dying, held), None);
    // Living, it stands with its health; dead, its body lies with none where its dialogue
    // holds it, and is killed for good where none does (#2457).
    let lying = Stood {
        marked: false,
        cell: (5617, 2258),
        layer: 0,
        heading: heading_of(Quat::IDENTITY),
        health: fight::Health {
            current: 0,
            ..health
        },
    };
    assert_eq!(stood(false, true), Some(Stood { health, ..lying }));
    assert_eq!(stood(true, true), Some(lying));
    assert_eq!(stood(true, false), None);
    assert!(lying.lies());
    // A kept one's body comes back lying with its sector, lives nowhere away from the world
    // and lies away from it; once its sector placed it again, it lies there.
    let shareefa = Placed {
        at: (2, 67),
        source: Source::Kept(5),
    };
    let mut kept = Kept::default();
    kept.spawned(&shareefa);
    kept.gone(&shareefa, Some(lying));
    assert_eq!(kept.again(5), Again::AtStood(lying));
    assert_eq!(kept.away(5, (142, 4303), true), None);
    assert_eq!(kept.lies(5), Some((5617, 2258)));
    kept.spawned(&shareefa);
    assert_eq!(kept.lies(5), None);
    // Through a save's bytes, as a load puts it back.
    kept.gone(&shareefa, Some(lying));
    let text = crate::saves::text_of(&kept).unwrap();
    let loaded: Kept = ron::from_str(&text).unwrap();
    assert_eq!(loaded.again(5), Again::AtStood(lying));
    // A fill's body is not kept with its sector.
    let wolf = Placed {
        at: (87, 35),
        source: Source::Filled(Box::default()),
    };
    kept.gone(&wolf, Some(lying));
    assert!(kept.filled.is_empty());
}

#[test]
fn a_fills_creature_that_walked_out_is_kept_by_the_sector_it_stood_in() {
    let rabbit = Placed {
        at: (49, 39),
        source: Source::Filled(Box::new(Placement {
            model: "rabbit".to_owned(),
            ..Placement::default()
        })),
    };
    // It walked from 49,39 into 50,39, and went with that one.
    let stood = Stood {
        marked: false,
        cell: (3205, 2518),
        layer: 0,
        heading: 0.0,
        health: fight::Health {
            current: 30,
            most: 30,
            level: 2,
        },
    };
    let mut kept = Kept::default();
    assert!(kept.enter((49, 39), Some(2), 0.0, |_| 2).fill);
    kept.gone(&rabbit, Some(stood));
    // The sector that filled it kept no time, and fills anew; the one it stood in puts it back
    // and fills nothing.
    let filled = kept.enter((49, 39), Some(2), 0.0, |_| 2);
    assert!(filled.fill && filled.back.is_empty());
    let stood_in = kept.enter((50, 39), Some(2), 0.0, |_| 2);
    assert!(!stood_in.fill);
    assert_eq!(stood_in.back.len(), 1);
    assert_eq!(stood_in.back[0].1, stood);
    // A dryad ghost's dummy is kept by no sector, which fills anew.
    let dummy = Placed {
        at: (49, 39),
        source: Source::Filled(Box::new(Placement {
            creature: (opensacred_rules::undead::DUMMY, 0, 0),
            ..Placement::default()
        })),
    };
    assert_eq!(stood_kept(&rabbit, Some(stood)), Some(stood));
    assert_eq!(stood_kept(&dummy, Some(stood)), None);
}

#[test]
fn a_sector_fills_anew_once_another_area_filled() {
    let stood = |x| Stood {
        marked: false,
        cell: (x, 2518),
        layer: 0,
        heading: 0.0,
        health: fight::Health {
            current: 30,
            most: 30,
            level: 2,
        },
    };
    let rabbit = |at| Placed {
        at,
        source: Source::Filled(Box::new(Placement {
            model: "rabbit".to_owned(),
            ..Placement::default()
        })),
    };
    // The sectors of x 49 and more are of the area 2, the others of the area 3.
    let area_of = |(x, _): (u32, u32)| if x >= 49 { 2 } else { 3 };
    // How many creatures come back, and whether the sector fills anew.
    let enter = |kept: &mut Kept, at: (u32, u32)| {
        let entered = kept.enter(at, Some(area_of(at)), 0.0, area_of);
        (entered.back.len(), entered.fill)
    };
    let (here, there) = ((49, 39), (47, 39));
    let mut kept = Kept::default();
    // Filled at first; a sector of no fills fills nothing.
    assert_eq!(enter(&mut kept, here), (0, true));
    assert!(!kept.enter((50, 39), None, 0.0, area_of).fill);
    // One of its fills went living: it comes back where it stood, and the sector fills
    // nothing.
    kept.gone(&rabbit(here), Some(stood(3150)));
    let entered = kept.enter(here, Some(2), 0.0, area_of);
    assert!(!entered.fill);
    assert_eq!(entered.back.len(), 1);
    assert_eq!(entered.back[0].1, stood(3150));
    // Killed: the sector stays without its fills while its area filled last.
    kept.gone(&rabbit(here), None);
    assert_eq!(enter(&mut kept, here), (0, false));
    assert_eq!(enter(&mut kept, here), (0, false));
    // Another area's sector fills, dropping what the area 2 kept and its time; back in
    // the area 2, the sector fills anew, and so does one whose creature had been kept.
    let near = (50, 39);
    kept.gone(&rabbit(near), Some(stood(3205)));
    assert_eq!(enter(&mut kept, there), (0, true));
    assert_eq!(enter(&mut kept, here), (0, true));
    assert_eq!(enter(&mut kept, near), (0, true));
    // A sector of the area filled last that never kept a time fills anew at each coming;
    // one of the area 3 that kept a creature while the area 2 filled last fills anew as
    // it comes back, dropping it.
    kept.gone(&rabbit(there), Some(stood(3010)));
    assert_eq!(enter(&mut kept, (49, 41)), (0, true));
    assert_eq!(enter(&mut kept, (49, 41)), (0, true));
    assert_eq!(enter(&mut kept, there), (0, true));
}

#[test]
fn a_save_keeps_the_creatures_of_the_sectors_in_the_world_as_they_would_go() {
    let stood = |x, current| Stood {
        marked: false,
        cell: (x, 2518),
        layer: 0,
        heading: 0.0,
        health: fight::Health {
            current,
            most: 72,
            level: 3,
        },
    };
    let kept_one = |index| Placed {
        at: (51, 39),
        source: Source::Kept(index),
    };
    let (goblin, killed, follower) = (kept_one(7), kept_one(8), kept_one(9));
    let rabbit = Placed {
        at: (51, 39),
        source: Source::Filled(Box::new(Placement {
            model: "rabbit".to_owned(),
            ..Placement::default()
        })),
    };
    // The sector came in and filled; its creatures stand in the world.
    let mut kept = Kept::default();
    assert!(kept.enter((51, 39), Some(2), 0.0, |_| 2).fill);
    for placed in [&goblin, &killed, &follower, &rabbit] {
        kept.spawned(placed);
    }
    // Saved: the goblin and the rabbit stand, the other was killed, and the follower goes
    // with the hero; the game goes on with its own.
    let saved = kept.with_gone([
        (&goblin, Some(stood(3300, 40))),
        (&killed, None),
        (&rabbit, Some(stood(3310, 12))),
    ]);
    assert_eq!(kept.again(7), Again::Not);
    let goblin_made = Placement {
        model: "goblin".to_owned(),
        on_death: DeathFunctions::default(),
        ..Placement::default()
    };
    // The goblin walked under the anim mode, then waited 3 s more (#2890).
    let walk = Queued::Walk {
        to: Vec3::new(10.0, 0.0, 20.0),
        onto: None,
        orders: 1,
        noted: Vec3::ZERO,
        strolls: false,
    };
    let waits = Queued::Wait {
        other: None,
        until: Until::Time(3.0),
    };
    let creatures = Creatures {
        kept: saved,
        placements: vec![(7, goblin_made)],
        queues: vec![(7, SavedQueue(vec![walk.clone(), waits]))],
        left: Vec::new(),
        entered: Vec::new(),
    };
    // Through the save's bytes, as a load puts them back.
    let text = crate::saves::text_of(&creatures).unwrap();
    let mut loaded: Creatures = ron::from_str(&text).unwrap();
    assert_eq!(loaded, creatures);
    // Its queue on the clock of the run that loads it: the wait's 3 s left from then.
    let (index, queue) = loaded.queues[0].clone();
    assert_eq!(index, 7);
    let queue = queue.loaded(500.0);
    assert_eq!(queue.0[0], walk);
    assert_eq!(
        queue.0[1],
        Queued::Wait {
            other: None,
            until: Until::Time(503.0)
        }
    );
    // A deadline of the run that saves, 10 s in, kept as the seconds left; a cast begun and
    // a `Partikel`'s caster of that run left out.
    let running = ScriptQueue(
        [
            Queued::Wait {
                other: Some("mona".into()),
                until: Until::Time(14.0),
            },
            Queued::Cast {
                cast: crate::creature_casts::ScriptCast::new(9, Entity::from_bits(42), Vec3::X),
                begun: true,
            },
            Queued::Partikel {
                at: "mona".into(),
                caster: Some(Entity::from_bits(42)),
                numbers: vec![1],
            },
        ]
        .into(),
    );
    let text = crate::saves::text_of(&running.saved(10.0)).unwrap();
    let back = ron::from_str::<SavedQueue>(&text).unwrap().0;
    assert_eq!(
        back[0],
        Queued::Wait {
            other: Some("mona".into()),
            until: Until::Time(4.0)
        }
    );
    assert_eq!(
        back[1],
        Queued::Cast {
            cast: crate::creature_casts::ScriptCast::new(9, Entity::PLACEHOLDER, Vec3::X),
            begun: false,
        }
    );
    assert!(matches!(&back[2], Queued::Partikel { caster: None, .. }));
    let kept = &mut loaded.kept;
    assert_eq!(kept.again(7), Again::AtStood(stood(3300, 40)));
    assert_eq!(kept.again(8), Again::Not);
    // The follower stays out of its sector: the save puts it beside the hero.
    assert_eq!(kept.again(9), Again::Not);
    // The rabbit comes back with its sector, which fills nothing then.
    let entered = kept.enter((51, 39), Some(2), 0.0, |_| 2);
    assert!(!entered.fill);
    assert_eq!(entered.back.len(), 1);
    assert_eq!(entered.back[0].0.model, "rabbit");
    assert_eq!(entered.back[0].1, stood(3310, 12));
}

#[test]
fn a_save_keeps_a_creature_emerging_to_emerge_again() {
    // Quest 74's big demon saved in its clip of the slot 154 comes back emerging, to turn
    // hostile as the clip ends (#3075); one turned keeps the mark no more.
    let emerging = Placement {
        creature: (BIG_DEMON, 0, 0),
        side: 3,
        emerges: true,
        ..Placement::default()
    };
    let text = crate::saves::text_of(&emerging).expect("saved");
    let loaded: Placement = ron::from_str(&text).expect("loaded");
    assert!(loaded.emerges);
    assert_eq!(loaded, emerging);
}

#[test]
fn a_save_keeps_a_follower_lying_to_rise_with_the_time_it_has_lain() {
    let mut world = bevy::prelude::World::new();
    let hero = world.spawn(hero::Body::standing()).id();
    let mind = ai::Mind::new(
        Vec3::ZERO,
        minds::FOLLOWS,
        (false, true),
        None,
        [70.0, 180.0],
        (697, 3),
    );
    let way = crowd::InTheWay::of(0, 0, None);
    let health = |current| fight::Health {
        current,
        most: 539,
        level: 11,
    };
    let follower = |world: &mut bevy::prelude::World, current| {
        let arms = Arms {
            base: fight::Base::default(),
            plain: false,
            model: String::new(),
            holding: Vec::new(),
            worn: Vec::new(),
            mounted: false,
        };
        let at = Transform::from_xyz(1_000.0, 0.0, 1_000.0);
        let entity = world
            .spawn((arms, at, mind.clone(), way, health(current)))
            .id();
        crate::followers::rehire(world, entity, hero, (false, true));
        entity
    };
    let lay = |world: &mut bevy::prelude::World, entity: Entity, rises: bool| {
        let mut dead = world.entity_mut(entity);
        dead.remove::<(ai::Mind, crowd::InTheWay)>();
        dead.insert((
            Dies::default(),
            Stashed {
                mind: mind.clone(),
                way,
                lain: 7.5,
            },
        ));
        if rises {
            dead.insert(RisesAgain);
        }
    };
    follower(&mut world, 300);
    let lying = follower(&mut world, 0);
    lay(&mut world, lying, true);
    // One dead for good is no follower of the save.
    let gone = follower(&mut world, 0);
    lay(&mut world, gone, false);
    let saved = following(&mut world);
    assert_eq!(saved.len(), 2);
    let (living, dead) = (&saved[0], &saved[1]);
    assert_eq!((living.rises, living.lain), (false, None));
    assert_eq!(living.stood.health.current, 300);
    // The lying one at its most health, kept to rise, 7.5 s lain.
    assert_eq!((dead.rises, dead.lain), (true, Some(7.5)));
    assert_eq!(dead.stood.health, health(539));
    assert_eq!(dead.flags, mind.flags);
    // A load lays it down again with the time it had lain.
    assert!((Dies::lying(7.5).lain - 7.5).abs() < f32::EPSILON);
    assert!(Dies::lying(7.5).fallen && !Dies::lying(7.5).killed);
}

#[test]
fn a_strike_saved_keeps_its_hits_and_plays_its_clip_again_at_its_target_by_name() {
    use crate::doings::{Moment, Saves};
    use crate::names::{Id, Loading, Named, Names, NamesPlugin, Refs, Saving, mapped};
    let mut saved = App::new();
    saved.add_plugins(NamesPlugin);
    let hero = saved.world_mut().spawn(Named(Id::Hero)).id();
    let mut strikes = Strikes::at(hero, 2);
    strikes.struck = 1;
    strikes.opens = true;
    let mut refs = Refs::default();
    let kept = mapped(
        strikes.saved(&Moment::default()).unwrap(),
        &mut Saving {
            world: saved.world(),
            refs: &mut refs,
        },
    );
    let text = crate::saves::text_of(&(&refs, &kept)).unwrap();
    let (refs, kept): (Refs, SavedStrikes) = ron::from_str(&text).unwrap();
    let mut loaded = App::new();
    loaded.add_plugins(NamesPlugin);
    loaded.world_mut().spawn_batch((0..3).map(|_| ()));
    let hero = loaded.world_mut().spawn(Named(Id::Hero)).id();
    let names = loaded.world().resource::<Names>();
    let back = Strikes::again(
        mapped(
            kept,
            &mut Loading {
                refs: &refs,
                names,
                lost: 0,
            },
        ),
        &Moment::default(),
    )
    .unwrap();
    assert_eq!((back.target, back.choice, back.struck), (hero, 2, 1));
    assert!(back.opens && back.resumed && back.playing.is_none());
    // Its target not back, the strike ends.
    let empty = Names::default();
    let lost = mapped(
        kept,
        &mut Loading {
            refs: &refs,
            names: &empty,
            lost: 0,
        },
    );
    assert!(Strikes::again(lost, &Moment::default()).is_none());
}

#[test]
fn a_save_keeps_a_body_as_it_lies_but_a_dialogues_held_one_and_a_followers() {
    use crate::names::{Id, Named};
    let mut world = bevy::prelude::World::new();
    let centre = paths::centre((3236, 2511));
    let corpse = Corpse {
        creature: 313,
        class: 2,
        dialogue: false,
        level: None,
        hostile: true,
        flags: 1,
        spell: 0,
    };
    let health = fight::Health {
        current: 0,
        most: 42,
        level: 2,
    };
    let goblin = world
        .spawn((
            Named(Id::Born(12)),
            Placed {
                at: (50, 39),
                source: Source::Filled(Box::new(Placement {
                    born: Some(12),
                    ..Placement::default()
                })),
            },
            Transform::from_xyz(centre.x, 0.0, centre.y),
            corpse,
            Dies {
                choice: 2,
                ..Dies::by_creature()
            },
            health,
            Stashed {
                mind: ai::Mind::new(Vec3::ZERO, 1, (true, false), None, [70.0, 180.0], (313, 2)),
                way: crowd::InTheWay::of(0, 0, None),
                lain: 0.0,
            },
        ))
        .id();
    let blood = crate::blood_fountains::SavedBlood {
        part: Some(2),
        bled: Some(2),
    };
    crate::blood_fountains::blood_again(&mut world.entity_mut(goblin), Some(blood));
    // A kept placement's body that its dialogue holds goes with its sector.
    world.spawn((
        Named(Id::Placed(5)),
        Placed {
            at: (50, 39),
            source: Source::Kept(5),
        },
        Transform::from_xyz(centre.x, 0.0, centre.y),
        corpse,
        Dies::default(),
        health,
        Talk("res:giver".into()),
    ));
    let saved = bodies(&mut world);
    assert_eq!(saved.len(), 1);
    let body = &saved[0];
    assert!(matches!(&body.made, Made::Filled(_, placement) if placement.born == Some(12)));
    assert!(body.stood.lies());
    assert_eq!(
        (body.choice, body.by_creature, body.killed),
        (2, true, true)
    );
    assert_eq!(body.corpse, corpse);
    assert_eq!(body.blood, Some(blood));
    let text = crate::saves::text_of(&saved).unwrap();
    assert_eq!(ron::from_str::<Vec<SavedBody>>(&text).unwrap(), saved);
    assert!(world.get_entity(goblin).is_ok());
}

#[test]
fn an_enter_creature_comes_back_as_it_stood_or_not_once_after_a_load() {
    let stood = Stood {
        cell: (3236, 2511),
        layer: 0,
        heading: 45.0,
        health: fight::Health {
            current: 12,
            most: 30,
            level: 2,
        },
        marked: false,
    };
    let mut entered: HashMap<usize, Option<Stood>> = [(7, Some(stood)), (8, None)].into();
    assert_eq!(entered_again(&mut entered, 7), Again::AtStood(stood));
    assert_eq!(entered_again(&mut entered, 8), Again::Not);
    assert_eq!(entered_again(&mut entered, 9), Again::Anew);
    // At its next coming its `Enter` makes it anew.
    assert_eq!(entered_again(&mut entered, 7), Again::Anew);
    assert_eq!(entered_again(&mut entered, 8), Again::Anew);
}

#[test]
fn a_walk_goes_on_to_its_target_after_a_load_its_course_found_anew() {
    use crate::doings::{Moment, Saves};
    let mut walk = Walk::to(Vec3::new(10.0, 0.0, 20.0), Some((50, 39, 2)), 70.0);
    walk.runs = true;
    walk.comes_on = true;
    walk.within = 40.0;
    walk.onto = Some(None);
    let saved = walk.saved(&Moment::default()).unwrap();
    let text = crate::saves::text_of(&saved).unwrap();
    let back = Walk::again(ron::from_str(&text).unwrap(), &Moment::default()).unwrap();
    assert_eq!(back.saved(&Moment::default()), Some(saved));
    assert!(back.course.is_none());
}

#[test]
fn a_sector_fills_anew_no_sooner_than_its_respawns_bound_after_its_gate_passed() {
    let area_of = |(x, _): (u32, u32)| if x < 60 { 1 } else { 2 };
    let wolf = Placed {
        at: (50, 39),
        source: Source::Filled(Box::default()),
    };
    let stood = Stood {
        cell: (3236, 2511),
        layer: 0,
        heading: 0.0,
        health: fight::Health {
            current: 20,
            most: 30,
            level: 2,
        },
        marked: false,
    };
    let mut kept = Kept::default();
    // Its first coming fills it, its gate passing at 0.
    assert!(kept.enter((50, 39), Some(1), 300.0, area_of).fill);
    // Cleared and back within the bound: nothing made, nothing kept.
    kept.clock = 120.0;
    let early = kept.enter((50, 39), Some(1), 300.0, area_of);
    assert!(!early.fill && early.back.is_empty());
    // A living one kept comes back within the bound, its gate left as it was.
    kept.gone(&wolf, Some(stood));
    kept.clock = 250.0;
    let back = kept.enter((50, 39), Some(1), 300.0, area_of);
    assert_eq!((back.fill, back.back.len()), (false, 1));
    // A sector that stood in the world at a save puts back what it kept at its first coming
    // after the load, whatever the gate and the area, and is as any after.
    kept.standing.insert((50, 39));
    kept.gone(&wolf, Some(stood));
    let first = kept.enter((50, 39), Some(1), 300.0, area_of);
    assert_eq!((first.fill, first.back.len()), (false, 1));
    assert!(kept.standing.is_empty());
    // Past the bound it passes: kept a time, its area the last, nothing anew.
    kept.clock = 301.0;
    assert!(!kept.enter((50, 39), Some(1), 300.0, area_of).fill);
    // Another area's fill drops this area's passes too: back at once, it fills anew.
    kept.clock = 320.0;
    assert!(kept.enter((70, 39), Some(2), 300.0, area_of).fill);
    kept.clock = 330.0;
    assert!(kept.enter((50, 39), Some(1), 300.0, area_of).fill);
    // A save keeps the passes and the clock.
    let text = crate::saves::text_of(&kept).unwrap();
    let loaded: Kept = ron::from_str(&text).unwrap();
    assert_eq!(loaded, kept);
}

#[test]
fn a_fills_creature_keeps_its_serial_through_its_sectors_going_and_coming() {
    let mut kept = Kept::default();
    let (first, second) = (kept.mint(), kept.mint());
    assert_eq!((first, second, kept.born), (0, 1, 2));
    let wolf = Placed {
        at: (50, 39),
        source: Source::Filled(Box::new(Placement {
            born: Some(second),
            ..Placement::default()
        })),
    };
    let stood = Stood {
        cell: (3236, 2511),
        layer: 0,
        heading: 0.0,
        health: fight::Health {
            current: 20,
            most: 30,
            level: 2,
        },
        marked: false,
    };
    kept.gone(&wolf, Some(stood));
    // A save keeps the count and the serial.
    let text = crate::saves::text_of(&kept).unwrap();
    let mut kept: Kept = ron::from_str(&text).unwrap();
    assert_eq!(kept.born, 2);
    let back = kept.enter((50, 39), None, 0.0, |_| 0).back;
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].0.born, Some(second));
    assert_eq!(kept.mint(), 2);
}

#[test]
fn a_play_anim_names_its_creature_and_slot_and_the_others_take_their_turns() {
    let op = |tag, value| Operand { tag, value };
    let name = |n: &str| op(0x01, Value::Str(n.into()));
    let slot = |n| op(0x0B, Value::I32(n));
    // `OMO-1malorka_dance`'s first, under the anim mode.
    let clip = played(PLAY_ANIM, &[name("res:17532"), slot(53)], true, 0.0).unwrap();
    assert_eq!(clip.name, "res:17532");
    assert_eq!(clip.act, Act::Clip { slot: 53, loops: 1 });
    assert!(clip.queued);
    // A second `0x0B` its count; the name taken case aside.
    let twice = played(PLAY_ANIM, &[name("Malorka"), slot(89), slot(2)], false, 0.0).unwrap();
    assert_eq!(
        (twice.name.as_str(), twice.act),
        ("malorka", Act::Clip { slot: 89, loops: 2 })
    );
    // `HERO` is accepted (`0x4A2550`); none for the smith's window or no slot.
    assert_eq!(
        played(PLAY_ANIM, &[name("HERO"), slot(53)], true, 0.0),
        Some(Moved {
            name: "hero".into(),
            act: Act::Clip { slot: 53, loops: 1 },
            queued: true,
        })
    );
    assert!(played(PLAY_ANIM, &[name("schmiede"), slot(53)], true, 0.0).is_none());
    assert!(played(PLAY_ANIM, &[name("res:17532"), slot(0)], true, 0.0).is_none());
    // `nimm_vilya_1`'s 255 under the mode carries its second name (#3959); its 79 plays the
    // demon's clip alone, its second name nothing; outside the mode, or with no second name,
    // the 255 is a clip of its slot as any other.
    let carry = played(
        PLAY_ANIM,
        &[name("res:17801"), name("res:17790"), slot(255)],
        true,
        0.0,
    )
    .unwrap();
    assert_eq!(
        (carry.name.as_str(), carry.act, carry.queued),
        (
            "res:17801",
            Act::Carry {
                other: "res:17790".into()
            },
            true
        )
    );
    let grab = played(
        PLAY_ANIM,
        &[name("res:17801"), name("res:17790"), slot(79)],
        true,
        0.0,
    );
    assert_eq!(grab.unwrap().act, Act::Clip { slot: 79, loops: 1 });
    let outside = played(
        PLAY_ANIM,
        &[name("res:17801"), name("res:17790"), slot(255)],
        false,
        0.0,
    );
    assert_eq!(
        outside.unwrap().act,
        Act::Clip {
            slot: 255,
            loops: 1
        }
    );
    let alone = played(PLAY_ANIM, &[name("res:17801"), slot(255)], true, 0.0);
    assert_eq!(
        alone.unwrap().act,
        Act::Clip {
            slot: 255,
            loops: 1
        }
    );
    // A `CallFunktion` that the scripts deferred names its function first and its creature
    // second, and always waits its turn (#1278).
    let call = [name("sprich_15"), name("res:17532")];
    let turn = played(22, &call, false, 0.0).unwrap();
    assert_eq!(
        (turn.name.as_str(), turn.act, turn.queued),
        ("res:17532", Act::Call("sprich_15".into()), true)
    );
    // A `Wait` waits its turn only under the mode: on another creature or the hero, or
    // for a time of the real clock from the record's whole second.
    let until = op(0x5C, Value::Marker);
    let wait = played(
        90,
        &[name("res:17273"), name("HERO"), until.clone()],
        true,
        0.0,
    );
    assert_eq!(
        wait.map(|wait| (wait.name, wait.act)),
        Some((
            "res:17273".into(),
            Act::Wait(Some("hero".into()), Until::Busy)
        ))
    );
    assert!(played(90, &[name("res:17273"), name("HERO"), until], false, 0.0).is_none());
    let seconds = played(
        90,
        &[name("res:17276"), op(0x5F, Value::I32(3))],
        true,
        12.7,
    );
    assert_eq!(
        seconds.map(|wait| wait.act),
        Some(Act::Wait(None, Until::Time(16.0)))
    );
}

#[test]
fn a_queued_partikel_makes_its_casts_sights_or_its_system_at_its_turn() {
    let op = |tag, value| Operand { tag, value };
    let name = |n: &str| op(0x01, Value::Str(n.into()));
    let number = |n| op(0x0B, Value::I32(n));
    // The ritual's: under the mode alone, in the second name's queue (#1890).
    let ritual = [
        name("res:17791"),
        name("res:17791"),
        number(-2),
        number(-5),
        number(16_711_680),
        number(1),
    ];
    let partikel = played(PARTIKEL, &ritual, true, 0.0).unwrap();
    assert_eq!(
        (partikel.name.as_str(), partikel.act),
        (
            "res:17791",
            Act::Partikel {
                at: "res:17791".into(),
                numbers: vec![-2, -5, 16_711_680, 1]
            }
        )
    );
    assert!(played(PARTIKEL, &ritual, false, 0.0).is_none());
    assert!(played(PARTIKEL, &[name("res:17791"), number(1)], true, 0.0).is_none());
    // At its turn: of `n0` −2 the sights of its code at the creature, else the generic
    // system at its first name's creature.
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_message::<ArtHit>()
        .add_message::<crate::scripts::Partikel>()
        .add_message::<crate::cast_sights::ScriptSights>()
        .add_systems(Update, take_steps);
    let mage = app.world_mut().spawn(Transform::default()).id();
    let steps = [
        Queued::Partikel {
            at: "res:17791".into(),
            caster: Some(mage),
            numbers: vec![-2, -5, 16_711_680, 1],
        },
        Queued::Partikel {
            at: "res:17791".into(),
            caster: Some(mage),
            numbers: vec![-1, -1, 16_711_680, 1],
        },
    ];
    app.world_mut()
        .entity_mut(mage)
        .insert(ScriptQueue(steps.into()));
    app.update();
    let sights: Vec<crate::cast_sights::ScriptSights> = app
        .world()
        .resource::<bevy::ecs::message::Messages<crate::cast_sights::ScriptSights>>()
        .iter_current_update_messages()
        .copied()
        .collect();
    assert_eq!(
        sights,
        [crate::cast_sights::ScriptSights {
            caster: mage,
            code: -5
        }]
    );
    app.update();
    let systems: Vec<(Option<String>, u8)> = app
        .world()
        .resource::<bevy::ecs::message::Messages<crate::scripts::Partikel>>()
        .iter_current_update_messages()
        .map(|partikel| (partikel.at.clone(), partikel.variant))
        .collect();
    assert_eq!(systems, [(Some("res:17791".to_owned()), 1)]);
}

#[test]
fn a_creatures_sound_and_object_wait_its_turn_under_the_anim_mode() {
    let op = |tag, value| Operand { tag, value };
    let name = |n: &str| op(0x01, Value::Str(n.into()));
    // `grab_uw`'s thunder at its creature waits its turn under the mode alone; one of an
    // empty name or of none plays at once (`scripts`).
    let thunder = [name("SOUND_FX_THUNDER01"), name("res:18800")];
    let sound = played(PLAY_SOUND, &thunder, true, 0.0).unwrap();
    assert_eq!(
        (sound.name.as_str(), sound.act),
        ("res:18800", Act::Sound("sound_fx_thunder01".into()))
    );
    assert!(played(PLAY_SOUND, &thunder, false, 0.0).is_none());
    assert!(played(PLAY_SOUND, &[name("line"), name("")], true, 0.0).is_none());
    assert!(played(PLAY_SOUND, &[name("line")], true, 0.0).is_none());
    // Quest 72's objects of the smithy name their smith second; under the mode those of a
    // creature in the world wait its turns, the others are made at once.
    let object = |creature: &str| Record {
        kind: CREATE_OBJ,
        body: Body::Operands(vec![name("Res:18301"), name(creature)]),
    };
    let mode = |kind| Record {
        kind,
        body: Body::Operands(Vec::new()),
    };
    assert_eq!(maker(&object("Res:18237")).as_deref(), Some("res:18237"));
    assert_eq!(maker(&object("HERO")), None);
    let records = [
        object("Res:18237"),
        mode(SET_ANIM_MODE),
        object("Res:18237"),
        object("res:gone"),
        mode(SET_PLAY_MODE),
        object("Res:18237"),
    ];
    assert_eq!(
        deferred_objects(&records, |name| name == "res:18237"),
        HashSet::from([2])
    );
}

#[test]
fn an_attack_of_ecs_teleport_teleports_its_creature_to_its_place() {
    let op = |tag, value| Operand { tag, value };
    let mut places = Places::default();
    places.define("pos_teleport15031", &[3100, 2200]);
    let teleport = |place: Value| {
        vec![
            op(0x01, Value::Str("Res:17019".into())),
            op(0x04, place),
            op(ART, Value::Str("ECS_TELEPORT".into())),
        ]
    };
    // Quest 1503's `DefPos`, quest 1002's cell of negative numbers.
    assert_eq!(
        phased(&teleport(Value::Str("pos_teleport15031".into())), &places),
        Some(("res:17019".into(), Whither::Cell((3100, 2200, 0))))
    );
    assert_eq!(
        phased(&teleport(Value::I32x3([-1655, -2409, 0])), &places),
        Some(("res:17019".into(), Whither::Cell((-1655, -2409, 0))))
    );
    // Another art, no art or no place: none.
    let meteor = [
        op(0x01, Value::Str("res:1".into())),
        op(0x04, Value::I32x3([1, 2, 0])),
        op(ART, Value::Str("ECS_METEOR".into())),
    ];
    assert_eq!(phased(&meteor, &places), None);
    assert_eq!(
        phased(&[op(0x01, Value::Str("res:1".into()))], &places),
        None
    );
}

#[test]
fn an_attack_of_a_spells_art_orders_its_creatures_cast_at_its_target() {
    let op = |tag, value| Operand { tag, value };
    let name = |n: &str| op(0x01, Value::Str(n.into()));
    let art = |a: &str| op(ART, Value::Str(a.into()));
    // At the hero, named or not; at a creature.
    let mut places = Places::default();
    places.define("pos_trigarea_eck1_10252", &[1509, 1216]);
    let cast = |ops: &[Operand]| cast_by(ops, &places);
    assert_eq!(
        cast(&[name("Res:1"), name("HERO"), art("ECS_METEOR")]),
        Some(("res:1".into(), 26, CastAt::Hero))
    );
    assert_eq!(
        cast(&[name("res:1"), art("ecs_firestrike")]),
        Some(("res:1".into(), 5, CastAt::Hero))
    );
    assert_eq!(
        cast(&[name("res:1"), name("res:2"), art("ECS_FLASH")]),
        Some(("res:1".into(), 33, CastAt::Named("res:2".into())))
    );
    // Quest 74's demon at a group, quest 10252's boss at a `DefPos`.
    assert_eq!(
        cast(&[name("res:1"), op(0x11, Value::I32(73)), art("ECS_METEOR")]),
        Some(("res:1".into(), 26, CastAt::Group(73)))
    );
    assert_eq!(
        cast(&[
            name("res:1"),
            op(0x04, Value::Str("pos_TrigArea_Eck1_10252".into())),
            art("ECS_METEOR")
        ]),
        Some((
            "res:1".into(),
            26,
            CastAt::Place(Whither::Cell((1509, 1216, 0)))
        ))
    );
    // Quest 10252's own boss, whose name's key is negative, is never found: none.
    assert_eq!(
        cast(&[
            name("res:ENDGEGNER_10252_A"),
            op(0x04, Value::Str("pos_TrigArea_Eck1_10252".into())),
            art("ECS_METEOR")
        ]),
        None
    );
    // The teleport, no art or the hero as the caster: none.
    assert_eq!(cast(&[name("res:1"), art("ECS_TELEPORT")]), None);
    assert_eq!(cast(&[name("res:1"), name("res:2")]), None);
    assert_eq!(cast(&[name("HERO"), art("ECS_WINDSTRIKE")]), None);
}

#[test]
fn a_createnpcs_spell_is_the_readers_number_of_its_name() {
    // Quest 13's priests and black magician, `undweiter`'s priests, quest 6's dark elf.
    assert_eq!(script_spell("ECS_FIRESTRIKE"), 5);
    assert_eq!(script_spell("ECS_METEOR"), 26);
    assert_eq!(script_spell("ecs_firecircle"), 11);
    assert_eq!(script_spell("ECS_ICEBULLETS"), 34);
    assert_eq!(script_spell("ECS_FIRESKIN"), 24);
    // The summon by its first letters, a type after it.
    assert_eq!(script_spell("ECS_BIGSUMMON"), 3);
    assert_eq!(script_spell("ECS_BIGSUMMON 264"), 3);
    // A name the reader does not know, the black magician 08's hellfire, and none.
    assert_eq!(script_spell("ECS_HELLFIRE"), 255);
    assert_eq!(script_spell("ECS_NOSPELL"), -1);
}

#[test]
fn the_two_values_of_no_spell_clear_the_mark_the_other_way_round_in_a_createnpc_and_a_rule() {
    let (none, unknown) = (script_spell("ECS_NOSPELL"), script_spell("ECS_SHIELDED"));
    // `CreateNPC`'s `ECS_NOSPELL` clears the mark, its name not known is the chooser's 255.
    assert_eq!(created_spell(none), Given::Unmarked);
    assert_eq!(created_spell(unknown), Given::Spell(255));
    // A rule's name not known clears the mark, its `ECS_NOSPELL` is the chooser's 255.
    assert_eq!(ruled_spell(unknown), Given::Unmarked);
    assert_eq!(ruled_spell(none), Given::Spell(255));
    // A spell is its number in both.
    assert_eq!(created_spell(26), Given::Spell(26));
    assert_eq!(ruled_spell(26), Given::Spell(26));
}

#[test]
fn an_attack_finds_a_name_of_a_positive_key_alone() {
    // A number's key is the number; a word's its hash, of the top bit set for these two.
    assert!(attack_finds("res:17810"));
    assert!(attack_finds("res:endgegner1") == attack_finds("res:ENDGEGNER1"));
    assert!(!attack_finds("res:endgegner_10252_a"));
    assert!(!attack_finds("res:endgegner1"));
    assert!(attack_finds("machet1703"));
    // `bum`'s boss at the hero by meteors: none; no `Attack` without an art by it either.
    let op = |tag, value| Operand { tag, value };
    let ops = [
        op(0x01, Value::Str("res:ENDGEGNER1".into())),
        op(0x01, Value::Str("res:17217".into())),
    ];
    assert!(
        script_attacks(&[Record {
            kind: ATTACK,
            body: Body::Operands(ops.to_vec()),
        }])
        .is_empty()
    );
}

#[test]
fn an_attacks_attacker_and_target_follow_their_operands_order() {
    let op = |tag, value| Operand { tag, value };
    let name = |n: &str| op(0x01, Value::Str(n.into()));
    let group = |n| op(0x11, Value::I32(n));
    let attack = |ops| Record {
        kind: ATTACK,
        body: Body::Operands(ops),
    };
    let records = [
        // `malorka_ok`'s group against the hero, quest 1112's creature against a group and
        // a group against it, region 3's groups, quest 20's two creatures.
        attack(vec![group(60000), name("HERO")]),
        attack(vec![name("res:17127"), group(11121)]),
        attack(vec![group(11121), name("res:17127")]),
        attack(vec![group(6000), group(6001)]),
        attack(vec![name("res:17090"), name("res:17089")]),
        // An art's is #1831's, `ECS_NOSPELL` none; a record of one party nothing.
        attack(vec![
            name("res:17038"),
            op(0x04, Value::I32x3([-1655, -2409, 0])),
            op(ART, Value::Str("ECS_TELEPORT".into())),
        ]),
        attack(vec![
            name("res:17309"),
            name("res:17310"),
            op(ART, Value::Str("ECS_NOSPELL".into())),
        ]),
        attack(vec![name("res:1")]),
        // Under the mode, quest 1602's waits its turn.
        Record {
            kind: SET_ANIM_MODE,
            body: Body::Operands(Vec::new()),
        },
        attack(vec![name("res:17201"), name("res:17205")]),
    ];
    let named = |n: &str| Party::Named(n.into());
    let pair = |attacker, target| ScriptAttack { attacker, target };
    assert_eq!(
        script_attacks(&records),
        [
            pair(Party::Group(60000), Party::Hero),
            pair(named("res:17127"), Party::Group(11121)),
            pair(Party::Group(11121), named("res:17127")),
            pair(Party::Group(6000), Party::Group(6001)),
            pair(named("res:17090"), named("res:17089")),
            pair(named("res:17309"), named("res:17310")),
        ]
    );
}

/// The creatures' tables of no placement, no record and no item, the sector (0, 0)'s levels 1 to
/// 30 and the fight's rules the original's defaults, for the systems that read them.
pub(super) fn bare_npcs() -> Npcs {
    Npcs {
        placements: Vec::new(),
        by_sector: HashMap::new(),
        closed: HashMap::new(),
        triggers: HashMap::new(),
        loaded_patches: HashMap::new(),
        opened: HashSet::new(),
        marked: HashSet::new(),
        locked: HashSet::new(),
        latching: HashSet::new(),
        latched: HashMap::new(),
        registered: HashSet::new(),
        named: HashMap::new(),
        pending_obj_states: HashMap::new(),
        makers: Makers {
            assets: std::path::PathBuf::new(),
            switches: Vec::new(),
            items: HashMap::new(),
            kinds: HashMap::new(),
            parents: HashMap::new(),
            resolved: None,
            models: HashMap::new(),
            textures: HashMap::new(),
            speeds: HashMap::new(),
            classes: HashMap::new(),
            bases: HashMap::new(),
            record_flags: HashMap::new(),
            shadowless: HashSet::new(),
        },
        horses: Vec::new(),
        places: Places::default(),
        pending: Vec::new(),
        played: HashSet::new(),
        near: HashMap::new(),
        records: Vec::new(),
        taken: HashSet::new(),
        removed: HashSet::new(),
        laid: HashMap::new(),
        emptied: HashSet::new(),
        dialogues: Vec::new(),
        icons: Vec::new(),
        region_talks: HashMap::new(),
        values: HashMap::from([(
            (0, 0),
            spawning::SpawnValues {
                density: 0,
                lowest: 1,
                highest: 30,
            },
        )]),
        fills: HashMap::new(),
        region_fills: Vec::new(),
        region_fills_done: HashSet::new(),
        pending_fills: Vec::new(),
        region_fill_runs: 0,
        templates: HashMap::new(),
        types: HashMap::new(),
        classes: HashMap::new(),
        type_names: HashMap::new(),
        factors: factors(None),
        respawns: respawns(None),
        fight: fight::Rules::default(),
        items: fight::Templates::default(),
        sockets: opensacred_rules::drops::Sockets::default(),
        pools: HashMap::new(),
        rules: HashMap::new(),
        gear: HashMap::new(),
        slots: HashMap::new(),
        instruments: Vec::new(),
        arrows: HashMap::new(),
        hits: HashMap::new(),
        points: HashMap::new(),
        spawned: HashSet::new(),
        last_enter: None,
        kept: Kept::default(),
        left: HashMap::new(),
        queues: HashMap::new(),
        entered: HashMap::new(),
        waters: Vec::new(),
        drawn: HashSet::new(),
        riding: 0,
        start_hero: default_start_hero(),
        pending_start_hero: false,
        game: crate::seed::Game::default(),
        headings: spawning::Rng::of(0, 0, 0x48_2510),
    }
}

/// The app of [`first_fight`], the hero of the level `level` at the survival counter's
/// `survived` seconds where some.
fn first_fights(level: u32, survived: Option<f64>) -> App {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .add_message::<fight::Hit>()
        .add_message::<fight::DecidesAtRange>()
        .insert_resource(bare_npcs())
        .init_resource::<fight::Experience>()
        .add_systems(Update, first_fight);
    app.world_mut().resource_mut::<fight::Experience>().level = level;
    if let Some(seconds) = survived {
        app.insert_resource(drops::Survival::of(seconds));
    }
    app
}

/// A creature of the type 76 of the rank `rank` in the sector (0, 0), at the marker level 1, its
/// health 3 of 10, its levelling waiting for its first fight where `unfought` (of a big type
/// where `big`).
fn ranked(world: &mut bevy::prelude::World, rank: fight::Rank, unfought: Option<bool>) -> Entity {
    let mind = ai::Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
    let mut creature = world.spawn((
        fight::Ranked(rank),
        Transform::from_translation(crate::iso::ground(10.5, 10.5)),
        mind,
        fight::Health {
            current: 3,
            most: 10,
            level: 1,
        },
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
        fight::Points(5),
    ));
    if let Some(big) = unfought {
        creature.insert(fight::Unfought { big });
    }
    creature.id()
}

/// A hit of `attacker` at `target`.
fn hit(attacker: Entity, target: Entity) -> fight::Hit {
    fight::Hit {
        attacker,
        target,
        share: 1.0,
        ranged: false,
        art: None,
        fixed: None,
        kind: fight::Kind::Plain,
        word: fight::Word::None,
        ward: false,
        object: false,
        weapon: None,
    }
}

/// The level and the health of `creature` in `app`.
fn level_and_health(app: &App, creature: Entity) -> (u32, (u32, u32)) {
    let health = app.world().get::<fight::Health>(creature).unwrap();
    (health.level, (health.current, health.most))
}

/// The app of [`earn`], with the hero's experience.
fn earning() -> App {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .add_message::<fight::Kill>()
        .insert_resource(bare_npcs())
        .init_resource::<fight::Experience>()
        .add_systems(Update, earn);
    app
}

/// A kill by `killer` of a victim of level 1 worth `[100, 10]`, which earns it.
fn kill_by(killer: Entity) -> fight::Kill {
    fight::Kill {
        killer,
        victim: Entity::PLACEHOLDER,
        worth: fight::Worth([100, 10]),
        level: 1,
        rank: fight::Rank::Common,
        earns: true,
        fixed: None,
    }
}

/// A creature of `ranked`'s made a horse of the level 30 at its level's start.
fn horse_of_30(world: &mut bevy::prelude::World) -> Entity {
    let horse = ranked(world, fight::Rank::Common, None);
    let mut entity = world.entity_mut(horse);
    entity.insert((
        crate::riding::Horse { class: 1 },
        fight::Points(fight::level_start(30)),
    ));
    entity.get_mut::<fight::Health>().unwrap().level = 30;
    horse
}

mod levelling;
