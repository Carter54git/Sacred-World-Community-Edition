use std::f32::consts::FRAC_PI_2;
use std::fs;

use bevy::animation::{ActiveAnimation, RepeatAnimation};
use bevy::prelude::Vec2;
use opensacred_data::netscript::{Function, Operand};

use super::*;

mod arming;
mod hunting;
mod posing;
mod regrouping;
mod standing;
mod walking;

#[test]
fn a_left_hands_weapon_of_no_ranged_kind_moves_right_where_its_model_lacks_the_socket() {
    // docs/re/equipment.md, "The move into the right hand": a `Weapon.pak` record's type of no
    // ranged kind; a bow, a crossbow, a gun or a type of no record stays.
    for kind in [0, 1, 3, 4, 10] {
        assert!(moves_right(Some(kind)), "{kind}");
    }
    for kind in [BOW, CROSSBOW, GUNS[0], GUNS[1]] {
        assert!(!moves_right(Some(kind)), "{kind}");
    }
    assert!(!moves_right(None));
}

#[test]
fn a_states_butterflies_are_its_last_0x7f_above_0() {
    use opensacred_data::netscript::Operand;
    let op = |tag, value| Operand { tag, value };
    assert_eq!(butterflies(&[op(0x7F, Value::I32(20))]), Some(20));
    assert_eq!(
        butterflies(&[op(0x7F, Value::U16(5)), op(0x7F, Value::U8(3))]),
        Some(3)
    );
    assert_eq!(butterflies(&[op(0x7F, Value::I32(0))]), None);
    assert_eq!(butterflies(&[op(0x7F, Value::I32(-4))]), None);
    assert_eq!(butterflies(&[op(0x80, Value::I32(20))]), None);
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
            ..opensacred_rules::fight::Effect::new(opensacred_rules::arts::SOULCATCHER, 1.0)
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
        stand: Some("STAND".to_owned()),
        walk: Some("WALK".to_owned()),
        run: Some("RUN".to_owned()),
        attacks: vec!["ATTACK".to_owned()],
        dying: vec![(173, "DIE".to_owned())],
        attack_slot: 79,
        ..ClipNames::default()
    };
    let spider = names.clone().of_creature(SMALL_SPIDER);
    let walk = Some("WALK".to_owned());
    assert_eq!(
        (&spider.stand, &spider.run, &spider.stance),
        (&walk, &walk, &walk)
    );
    assert_eq!(
        (spider.attacks, spider.dying),
        (vec!["WALK".to_owned()], vec![(173, "WALK".to_owned())])
    );
    assert_eq!((spider.attack_slot, spider.defend), (27, Some(27)));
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
    assert_eq!(armed.attacks.len(), 3);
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
            (1, &rules, &templates),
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
fn items_go_in_the_hands_the_client_gives_them() {
    use Hand::{Left, Right};
    // A soldier's sword and shield, a crossbow, a dark elf's two blades, a third blade.
    assert_eq!(
        hands(&[(WEAPON, Some(1)), (SHIELD, Some(0))]),
        [Some(Right), Some(Left)]
    );
    assert_eq!(hands(&[(WEAPON, Some(CROSSBOW))]), [Some(Left)]);
    assert_eq!(
        hands(&[(WEAPON, Some(BOW)), (WEAPON, Some(1))]),
        [Some(Left), Some(Right)]
    );
    assert_eq!(
        hands(&[(WEAPON, Some(0)), (WEAPON, None), (WEAPON, Some(10))]),
        [Some(Right), Some(Left), None]
    );
    // A second shield finds its hand taken; a ring goes in no hand.
    assert_eq!(
        hands(&[(SHIELD, None), (SHIELD, None), (8, None)]),
        [Some(Left), None, None]
    );
}

#[test]
fn a_bow_a_crossbow_or_a_musket_in_a_hand_is_a_ranged_weapon() {
    assert!(ranged(&[(WEAPON, Some(BOW))]));
    assert!(ranged(&[(WEAPON, Some(1)), (WEAPON, Some(CROSSBOW))]));
    assert!(ranged(&[(WEAPON, Some(14))]));
    // A sword and a shield; a bow whose hand a first one took; arrows are no weapon.
    assert!(!ranged(&[(WEAPON, Some(1)), (SHIELD, Some(0))]));
    assert!(!ranged(&[(SHIELD, None), (WEAPON, Some(BOW))]));
    assert!(!ranged(&[(27, Some(BOW))]));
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
fn a_models_heading_is_read_back_from_its_rotation() {
    // Each heading as the turned model faces it, within (−180, 180].
    for turned in [0.0_f32, 20.0, 45.0, 135.0, 200.0, 330.0] {
        let rotation = hero::facing(heading(turned));
        let back = heading_of(rotation);
        let apart = (back - turned).rem_euclid(360.0);
        assert!(apart.min(360.0 - apart) < 1e-3, "{turned}: {back}");
        assert!(back > -180.0 && back <= 180.0, "{turned}: {back}");
    }
}

#[test]
fn a_creature_comes_back_facing_as_it_faced() {
    let centre = paths::centre((5617, 2258));
    let at =
        Transform::from_xyz(centre.x, 0.0, centre.y).with_rotation(hero::facing(heading(200.0)));
    let health = fight::Health {
        current: 40,
        most: 72,
        level: 3,
    };
    let stood = stood_of((&at, None), Some(&health), (false, false), None).unwrap();
    assert!((stood.heading - -160.0).abs() < 1e-3, "{}", stood.heading);
}

#[test]
fn an_object_without_a_heading_faces_its_items_angle() {
    // `chest.grn`'s −30: without a heading, or with 0, which `CreateObj` leaves alone.
    assert_eq!(facing_degrees(true, None, -30.0), -30.0);
    assert_eq!(facing_degrees(true, Some(0.0), -30.0), -30.0);
    assert_eq!(facing_degrees(true, Some(20.0), -30.0), 20.0);
    // An NPC takes its heading, 0 without one.
    assert_eq!(facing_degrees(false, Some(45.0), 90.0), 45.0);
    assert_eq!(facing_degrees(false, None, 90.0), 0.0);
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
    let named = HashMap::from([(
        "novizin1".to_owned(),
        quests::Place::of(&[3237, 2514]).unwrap(),
    )]);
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
    // Its level alone restates nothing of a creature made before.
    let level = State::of(&[op(LEVEL, Value::I32(7))], &[]);
    assert!(!level.restates());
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
    // The Seraphim's starting sword 7901, of the parent 1724, the sword's profile 500; a
    // type with a slot and a profile of its own keeps them.
    let (sword, own) = (item(1724, 500), item(1712, 501));
    let items = HashMap::from([(1724, &sword), (1712, &own)]);
    let weapons = [weapon(7901, 1724), weapon(1724, 0), weapon(1712, 1724)];
    let gear = gear_table(
        &items,
        &weapons,
        &HashMap::new(),
        (&HashMap::new(), &HashMap::new()),
        &[7901, 1712],
    );
    assert_eq!(gear[&7901].sound, 500);
    assert_eq!(gear[&1712].sound, 501);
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
    // `0x481D80`: before each item, a weapon in a hand of the kinds 2, 3, 4, 7 or 12, or of
    // the types 4067 to 4072, is taken out (`0x5CECD0`, #2756); the item goes after the others.
    assert_eq!(makers.equipped(&[1726], &[1729]), [1729]);
    assert_eq!(makers.equipped(&[1733], &[1729]), [1729]);
    assert_eq!(makers.equipped(&[4067], &[1729]), [1729]);
    // A one-handed weapon, a shield and an armour stay.
    assert_eq!(makers.equipped(&[1729], &[1200]), [1729, 1200]);
    assert_eq!(makers.equipped(&[3852, 1726], &[1729]), [3852, 1729]);
    // Each item in turn: the bow given first goes as the shield comes, and as the sword does.
    assert_eq!(makers.equipped(&[1729], &[1733, 1200]), [1729, 1200]);
    assert_eq!(makers.equipped(&[], &[1733, 1729]), [1729]);
    assert!(!taken_out(1729, WEAPON, Some(1)) && !taken_out(1200, SHIELD, None));
    assert!(taken_out(4072, WEAPON, None) && !taken_out(4073, WEAPON, None));
    assert!(taken_out(1, WEAPON, Some(12)) && !taken_out(1, WEAPON, Some(5)));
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
                (&HashMap::new(), &HashMap::new()),
                &mut slots,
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
    // Without `0x8E` it is no quest's item lying, whose taking runs its function all the
    // same (quest 10254's note, #2891), and a chest, which nobody picks up, none either.
    let note = made(6001, std::slice::from_ref(&take));
    assert_eq!(note.quest, None);
    assert!(note.lies);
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
    assert!(made(6001, &[]).lies);
    assert!(!takeable(&signpost));
    let sign = made(4993, &[]);
    assert!(sign.object && !sign.lies && sign.quest.is_none());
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
                    started: false,
                    region: None,
                },
                (&HashMap::new(), &HashMap::new()),
                &mut slots.clone(),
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
            (&HashMap::new(), &HashMap::new()),
            &mut slots,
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
    assert_eq!(named.len(), 3);
    assert_eq!(named["hauptmann3"].cell, (3349, 2534));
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
fn a_saved_follower_holds_again_what_it_held() {
    let values = fight::ItemValues::default();
    let bow = InHand {
        item: 1732,
        category: WEAPON,
        kind: Some(BOW),
        hand: Hand::Left,
    };
    // Holding what it was made with, it changes nothing.
    let hands = [(1732, Hand::Left, Some(values))];
    assert_eq!(rearms_for(&hands, &[bow]), None);
    // A sword given into its right hand: that hand takes it, with its values.
    let given = [(1732, Hand::Left, None), (1753, Hand::Right, Some(values))];
    let rearms = rearms_for(&given, &[bow]).unwrap();
    assert_eq!(rearms.away, [Hand::Right]);
    assert_eq!(rearms.takes, [(1753, Hand::Right, Some(values))]);
    // Its bow taken back: the left hand emptied.
    let rearms = rearms_for(&[], &[bow]).unwrap();
    assert_eq!((rearms.away, rearms.takes), (vec![Hand::Left], Vec::new()));
    // Its save reads back as written.
    let following = Following {
        made: Made::Filled(
            (51, 39),
            Box::new(Placement {
                model: "thief".to_owned(),
                holding: vec![bow],
                ..Placement::default()
            }),
        ),
        stood: Stood {
            marked: false,
            cell: (3300, 2518),
            layer: 1,
            heading: 0.0,
            health: fight::Health {
                current: 30,
                most: 50,
                level: 4,
            },
        },
        flags: minds::FOLLOWS,
        side: 3,
        stands: ways::InTheWay {
            stops: true,
            hostile: false,
            creature: true,
        },
        escorted: true,
        listed: true,
        hands: given.to_vec(),
        given: Some(crate::mercenaries::Given::default()),
        effects: None,
        rises: true,
        lain: Some(7.5),
        live_talk: None,
        queue: SavedQueue(vec![Queued::Sound(7), Queued::Call("sprich_15".into())]),
    };
    let text = crate::saves::text_of(&following).unwrap();
    assert_eq!(ron::from_str::<Following>(&text).unwrap(), following);
    let summoned = Made::Roams {
        creature: 1026,
        rank: fight::Rank::Common,
        born: Some(41),
    };
    let text = crate::saves::text_of(&summoned).unwrap();
    assert_eq!(ron::from_str::<Made>(&text).unwrap(), summoned);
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
    // None for the hero, the smith's window or no slot.
    assert!(played(PLAY_ANIM, &[name("HERO"), slot(53)], true, 0.0).is_none());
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
        Some(("res:17273".into(), Act::Wait(None, Until::Busy)))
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
        Some(Act::Wait(None, Until::Time(15.0)))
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
    let places = HashMap::from([(
        "pos_teleport15031".to_owned(),
        quests::Place::of(&[3100, 2200]).unwrap(),
    )]);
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
    let places = HashMap::from([(
        "pos_trigarea_eck1_10252".to_owned(),
        quests::Place::of(&[1509, 1216]).unwrap(),
    )]);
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

#[test]
fn a_morph_acts_at_once_its_level_reset_or_stated_or_in_its_turn_its_level_kept() {
    let op = |tag, value| Operand { tag, value };
    let morph = |name: &str, creature: i32| Record {
        kind: MORPH,
        body: Body::Operands(vec![
            op(0x01, Value::Str(name.into())),
            op(0x02, Value::I32(creature)),
        ]),
    };
    let mode = |kind| Record {
        kind,
        body: Body::Operands(Vec::new()),
    };
    let stated = Record {
        kind: SET_NPC_STATE,
        body: Body::Operands(vec![
            op(0x01, Value::Str("res:17127".into())),
            op(LEVEL, Value::I32(1000)),
        ]),
    };
    // Quest 1112's `postchange1112`: a `SetNPCState` of a level after it; `fettes`' drake none;
    // the hero and no type nothing; under the mode its turn ([`played`]).
    let records = [
        morph("res:17127", 307),
        stated,
        morph("res:17482", 52),
        morph("HERO", 33),
        morph("res:17482", 0),
        mode(SET_ANIM_MODE),
        morph("res:22008", 309),
        mode(SET_PLAY_MODE),
    ];
    assert_eq!(
        morphs(&records),
        [
            Morph {
                name: "res:17127".into(),
                creature: 307,
                level: Morphed::Stated,
                stated: vec![vec![
                    op(0x01, Value::Str("res:17127".into())),
                    op(LEVEL, Value::I32(1000)),
                ]],
            },
            Morph {
                name: "res:17482".into(),
                creature: 52,
                level: Morphed::Reset,
                stated: Vec::new(),
            },
        ]
    );
    let Body::Operands(ops) = &records[6].body else {
        unreachable!()
    };
    let turn = played(MORPH, ops, true, 0.0).unwrap();
    assert_eq!(
        (turn.name.as_str(), turn.act),
        ("res:22008", Act::Morph(309))
    );
    assert!(played(MORPH, ops, false, 0.0).is_none());
    // At its turn, handed back with its mark: its level kept.
    let mut turned = ops.clone();
    turned.push(op(QUEUED_MORPH, Value::Marker));
    let back = [
        mode(SET_ANIM_MODE),
        Record {
            kind: MORPH,
            body: Body::Operands(turned),
        },
    ];
    assert_eq!(morphs(&back)[0].level, Morphed::Kept);
}

#[test]
fn a_door_placed_with_its_trigger_open_stands_open_at_once() {
    let mut app = App::new();
    app.add_message::<sfx::Play>()
        .add_systems(Update, stand_open);
    let door = |clips, player| Door {
        kind: 5700,
        gltf: Handle::default(),
        clips,
        player,
        open: false,
        trigger: Some("tor".into()),
        along: Vec2::X,
    };
    // Its model not yet in: open, its swing done, no sound.
    let waiting = app
        .world_mut()
        .spawn((door(None, None), Swing::placed_open()))
        .id();
    // Its clips given: the opening's played at once to its end.
    let opening = AnimationNodeIndex::new(1);
    let player = app
        .world_mut()
        .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
        .id();
    let given = app
        .world_mut()
        .spawn((
            door(Some((opening, AnimationNodeIndex::new(2))), Some(player)),
            Swing::placed_open(),
        ))
        .id();
    // Any other swing is `swing`'s.
    let scripted = app
        .world_mut()
        .spawn((door(None, None), Swing::by_script(true)))
        .id();
    app.update();
    for placed in [waiting, given] {
        assert!(app.world().get::<Door>(placed).unwrap().open);
        assert!(app.world().get::<Swing>(placed).is_none());
    }
    let played = app.world().get::<AnimationPlayer>(player).unwrap();
    assert_eq!(played.animation(opening).map(|a| a.speed()), Some(AT_ONCE));
    assert!(!app.world().get::<Door>(scripted).unwrap().open);
    assert!(app.world().get::<Swing>(scripted).is_some());
    assert!(
        app.world()
            .resource::<bevy::ecs::message::Messages<sfx::Play>>()
            .is_empty()
    );
}

#[test]
fn an_act_obj_opens_or_closes_its_objects_door_at_once_or_in_its_turn() {
    let op = |tag, value| Operand { tag, value };
    let name = |n: &str| op(0x01, Value::Str(n.into()));
    // Quest 1602's killer opens the door in its turn, under the mode; opening is the default.
    let door = [name("res:17201"), name("R16NQ02_Tür_1")];
    let opens = played(ACT_OBJ, &door, true, 0.0).unwrap();
    assert_eq!(
        (opens.name.as_str(), opens.act, opens.queued),
        (
            "res:17201",
            Act::Obj {
                object: "r16nq02_tür_1".into(),
                open: true
            },
            true
        )
    );
    // Outside the mode at once; the last of its tags counts.
    let closes = played(
        ACT_OBJ,
        &[
            name("HERO"),
            name("tor"),
            op(0x0F, Value::Marker),
            op(0x27, Value::Marker),
        ],
        false,
        0.0,
    )
    .unwrap();
    assert_eq!(
        (closes.name.as_str(), closes.act, closes.queued),
        (
            HERO,
            Act::Obj {
                object: "tor".into(),
                open: false
            },
            false
        )
    );
    // Both names needed.
    assert!(played(ACT_OBJ, &[name("res:17201")], true, 0.0).is_none());
    assert!(played(ACT_OBJ, &[name("res:17201"), name("")], true, 0.0).is_none());
    // Opening unbars its trigger; closing leaves the bar.
    assert_eq!(act_on("tor", true).barred, Some(false));
    assert_eq!(act_on("tor", false).barred, None);
}

#[test]
fn a_queued_object_is_made_and_a_queued_sound_plays_each_at_its_turn() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .init_resource::<crate::scripts::WorldRecords>()
        .init_resource::<crate::scripts::ObjStates>()
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);
    let object = Record {
        kind: CREATE_OBJ,
        body: Body::Operands(vec![Operand {
            tag: 0x01,
            value: Value::Str("Res:18301".into()),
        }]),
    };
    let steps = [
        Queued::Make(Box::new(object.clone())),
        Queued::Sound(7),
        Queued::Obj {
            object: "tor".into(),
            open: true,
        },
    ];
    let smith = app
        .world_mut()
        .spawn((Transform::default(), ScriptQueue(steps.into())))
        .id();
    let sounds = |app: &App| {
        app.world()
            .resource::<bevy::ecs::message::Messages<sfx::Play>>()
            .iter_current_update_messages()
            .filter(|play| matches!(play.sound, sfx::Of::Id(7)) && play.at.is_none())
            .count()
    };
    // One step a tick: the object handed to the world's records, made as they are.
    app.update();
    assert_eq!(
        app.world().resource::<crate::scripts::WorldRecords>().0,
        [object]
    );
    assert_eq!(sounds(&app), 0);
    // Then the sound, in the middle.
    app.update();
    assert_eq!(sounds(&app), 1);
    assert!(
        app.world()
            .resource::<crate::scripts::ObjStates>()
            .0
            .is_empty()
    );
    // Then the door, its trigger's state handed on as a `SetObjState`'s, and the queue goes.
    app.update();
    assert_eq!(
        app.world().resource::<crate::scripts::ObjStates>().0,
        [act_on("tor", true)]
    );
    app.update();
    assert!(app.world().get::<ScriptQueue>(smith).is_none());
}

#[test]
fn a_queued_entry_done_with_more_waiting_ends_its_creatures_fight() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);
    let mut mind = ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [70.0, 140.0], (76, 2));
    assert!(mind.sent_at());
    let steps = [Queued::Sound(7), Queued::Sound(8), Queued::Sound(9)];
    let guard = app
        .world_mut()
        .spawn((Transform::default(), mind, ScriptQueue(steps.into())))
        .id();
    let fights = |app: &App| app.world().get::<ai::Mind>(guard).unwrap().fighting();
    // A sound waits for no fight; done with two more waiting, the fight ends.
    app.update();
    assert!(!fights(&app));
    // The last entry done leaves the state as it is.
    app.update();
    app.world_mut()
        .get_mut::<ai::Mind>(guard)
        .unwrap()
        .sent_at();
    app.update();
    assert!(fights(&app));
    assert!(app.world().get::<ScriptQueue>(guard).is_none());
}

#[test]
fn a_creature_off_the_timer_takes_no_step_of_its_queue_until_it_runs_again() {
    // docs/re/movement.md, "The active sectors": the update that takes its queue's steps stands.
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);
    let steps = [Queued::Sound(7), Queued::Sound(8)];
    let creature = app
        .world_mut()
        .spawn((
            Transform::default(),
            ScriptQueue(steps.into()),
            crate::sectors::OffTimer,
        ))
        .id();
    let left = |app: &App| {
        app.world()
            .get::<ScriptQueue>(creature)
            .map(|queue| queue.0.len())
    };
    for _ in 0..5 {
        app.update();
    }
    assert_eq!(left(&app), Some(2));
    app.world_mut()
        .entity_mut(creature)
        .remove::<crate::sectors::OffTimer>();
    app.update();
    assert_eq!(left(&app), Some(1));
}

/// A creature waiting on a `Wait` while another lives (#3253): it leaves its fight, and is deaf
/// to its foes from its next tick until the wait ends.
#[test]
fn a_creature_waiting_in_its_queue_is_deaf_until_its_wait_ends() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps)
        .add_observer(hear_again);
    let mind = || {
        ai::Mind::new(
            Vec3::ZERO,
            0x1,
            (false, false),
            None,
            [70.0, 140.0],
            (76, 2),
        )
    };
    let mona = app
        .world_mut()
        .spawn((Transform::default(), ScriptName("mona".into()), mind()))
        .id();
    let mut fighter = mind();
    assert!(fighter.send_at_hero());
    let wait = Queued::Wait {
        other: Some("mona".into()),
        until: Until::Lives,
    };
    let waiter = app
        .world_mut()
        .spawn((Transform::default(), fighter, ScriptQueue([wait].into())))
        .id();
    app.update();
    let thinks = |app: &App| app.world().get::<ai::Mind>(waiter).unwrap().thinks.clone();
    // Its first tick stops its fight, the stop leaving it to hear; the next finds it idle.
    assert!(!thinks(&app).deaf() && !thinks(&app).fighting());
    app.update();
    assert!(thinks(&app).deaf() && !thinks(&app).fighting());
    // Mona gone, the wait ends, and it hears its foes again.
    app.world_mut().despawn(mona);
    app.update();
    assert!(!thinks(&app).deaf());
    assert!(app.world().get::<ScriptQueue>(waiter).is_none());
}

#[test]
fn a_clip_outside_the_mode_moves_shaddar_alone() {
    assert!(clip_outside_the_mode(SHADDAR));
    assert!(!clip_outside_the_mode(76));
    assert!(!clip_outside_the_mode(183));
}

/// Anducar dead, his queue of `QIS_OnEnter56` (#2477): the dead one's walk goes nowhere, its
/// `PlayAnim` lifts it out of its death and plays, and its queue runs on.
#[test]
fn a_dead_creatures_queued_clip_lifts_it_and_its_queue_runs_on() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);
    let mind = ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [70.0, 140.0],
        (76, 2),
    );
    let stashed = Stashed {
        mind,
        way: crowd::InTheWay::of(0, 0, None),
        lain: 0.0,
    };
    let walk = Queued::Walk {
        to: Vec3::new(2000.0, 0.0, 0.0),
        onto: None,
        orders: 0,
        noted: Vec3::ZERO,
    };
    let steps = [walk, Queued::Clip { slot: 144 }, Queued::Sound(7)];
    let anducar = app
        .world_mut()
        .spawn((
            Transform::default(),
            ScriptQueue(steps.into()),
            Dies::default(),
            stashed,
        ))
        .id();
    // Its walk is dropped where it lies.
    app.update();
    assert!(app.world().get::<Walk>(anducar).is_none());
    assert!(app.world().get::<Dies>(anducar).is_some());
    // Its clip lifts it.
    app.update();
    assert!(app.world().get::<Dies>(anducar).is_none());
    assert!(app.world().get::<Stashed>(anducar).is_none());
    assert!(app.world().get::<ai::Mind>(anducar).is_some());
    assert!(app.world().get::<crowd::InTheWay>(anducar).is_some());
    assert!(app.world().get::<ScriptClip>(anducar).is_some());
    // The rest runs on as a living one's does.
    app.update();
    assert!(app.world().get::<ScriptQueue>(anducar).is_none());
    // One that kept nothing to stand with stays dead, its queue running on.
    let body = app
        .world_mut()
        .spawn((
            Transform::default(),
            ScriptQueue([Queued::Clip { slot: 144 }, Queued::Sound(7)].into()),
            Dies::default(),
        ))
        .id();
    app.update();
    assert!(app.world().get::<Dies>(body).is_some());
    assert!(app.world().get::<ScriptClip>(body).is_none());
    app.update();
    assert!(app.world().get::<ScriptQueue>(body).is_none());
}

/// `refresh_a`'s `SetHP` 100 on Anducar dead (#2477): a share above 0 lifts a dead creature
/// of the name at that health, one below 2 leaves it dead, and 0 leaves it as it is; one lifted
/// dies again at a later 0 of the same run.
#[test]
fn a_set_hp_above_0_raises_a_dead_creature_of_its_name() {
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .init_resource::<crate::scripts::Healths>()
        .add_systems(Update, script_healths);
    let mind = ai::Mind::new(
        Vec3::ZERO,
        0x1,
        (false, false),
        None,
        [70.0, 140.0],
        (76, 2),
    );
    let dead = |app: &mut App, name: &str, most: u32| {
        app.world_mut()
            .spawn((
                ScriptName(name.into()),
                fight::Health {
                    current: 0,
                    most,
                    level: 40,
                },
                Dies::default(),
                Stashed {
                    mind: mind.clone(),
                    way: crowd::InTheWay::of(0, 0, None),
                    lain: 0.0,
                },
            ))
            .id()
    };
    let anducar = dead(&mut app, "res:17810", 900);
    let faint = dead(&mut app, "faint", 100);
    let kept = dead(&mut app, "kept", 100);
    let set = |name: &str, share| crate::scripts::SetHealth {
        name: Some(name.into()),
        share,
    };
    let vilya = dead(&mut app, "res:17790", 3524);
    app.world_mut().resource_mut::<crate::scripts::Healths>().0 = vec![
        set("res:17810", 100),
        set("faint", 1),
        set("kept", 0),
        set("res:17790", 1),
        set("res:17790", 0),
    ];
    app.update();
    let health = |app: &App, entity| app.world().get::<fight::Health>(entity).unwrap().current;
    assert_eq!(health(&app, anducar), 900);
    assert!(app.world().get::<Dies>(anducar).is_none());
    assert!(app.world().get::<ai::Mind>(anducar).is_some());
    assert_eq!(health(&app, faint), 1);
    assert!(app.world().get::<Dies>(faint).is_some());
    assert_eq!(health(&app, kept), 0);
    assert!(app.world().get::<Dies>(kept).is_some());
    // Lifted and laid down again by one run, as `the_end_of_uw` does to Vilya.
    assert_eq!(health(&app, vilya), 0);
    assert!(app.world().get::<Dies>(vilya).is_some());
    assert!(app.world().get::<ai::Mind>(vilya).is_some());
}

#[test]
fn a_queued_walk_is_dropped_at_its_sixth_order_standing_where_its_count_began() {
    // docs/re/netscript.md, "The anim mode and the creatures' queues": the sixth order is given,
    // then the walk is dropped where the walker stands on the place noted, else counted anew.
    let (noted, there) = (Vec3::new(100.0, 0.0, 50.0), Vec3::new(160.0, 0.0, 50.0));
    let mut orders = 0;
    let given: Vec<bool> = (0..6)
        .map(|_| counted(&mut orders, noted, noted + Vec3::X * 0.5))
        .collect();
    assert_eq!(given, [false, false, false, false, false, true]);
    assert_eq!(orders, 0);
    // Moved off the place noted, its sixth order counts anew.
    let given: Vec<bool> = (0..6).map(|_| counted(&mut orders, noted, there)).collect();
    assert_eq!(given, [false; 6]);
    assert_eq!(orders, 0);
    // `NPC_Goto`'s of the tag `0x66`, counted from 1, is dropped at its fifth (#1892).
    let mut orders = 1;
    let given: Vec<bool> = (0..5).map(|_| counted(&mut orders, noted, noted)).collect();
    assert_eq!(given, [false, false, false, false, true]);
}

#[test]
fn a_queued_walk_runs_at_its_first_order_and_one_of_the_tag_0x66_walks() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(Heights::house())
        .add_message::<sfx::Play>()
        .add_systems(Update, take_steps);
    let walker = |app: &mut App, orders| {
        let mind = ai::Mind::new(Vec3::ZERO, 0x1, (true, false), None, [70.0, 140.0], (76, 2));
        let walk = Queued::Walk {
            to: Vec3::new(2000.0, 0.0, 0.0),
            onto: None,
            orders,
            noted: Vec3::ZERO,
        };
        app.world_mut()
            .spawn((Transform::default(), mind, ScriptQueue([walk].into())))
            .id()
    };
    let runs = walker(&mut app, 0);
    // `NPC_Goto`'s of the tag `0x66` counts its orders from 1 (#1892).
    let strolls = walker(&mut app, 1);
    app.update();
    let walk = |entity| app.world().get::<Walk>(entity).unwrap();
    assert!(walk(runs).runs());
    assert!(!walk(strolls).runs());
}

#[test]
fn the_cinema_stops_the_hero_at_each_tick_while_its_queue_is_empty() {
    let mut tick = WorldTick::default();
    tick.gather(0.2);
    let mut app = App::new();
    app.add_plugins(bevy::prelude::MinimalPlugins)
        .insert_resource(tick)
        .insert_resource(crate::scripts::Mode {
            anim: true,
            cinema: true,
        })
        .add_systems(Update, cinema_holds);
    let sent = || {
        let mut body = hero::Body::standing();
        body.send(Vec3::new(500.0, 0.0, 0.0));
        body
    };
    let hero = app
        .world_mut()
        .spawn((sent(), crate::attack::Attack::ordered(Entity::PLACEHOLDER)))
        .id();
    // One that takes its queue's steps keeps them.
    let queued = app
        .world_mut()
        .spawn((sent(), ScriptQueue([Queued::Sound(7)].into())))
        .id();
    app.update();
    assert!(!app.world().get::<hero::Body>(hero).unwrap().ordered());
    assert!(app.world().get::<crate::attack::Attack>(hero).is_none());
    assert!(app.world().get::<hero::Body>(queued).unwrap().ordered());
    // Outside the cinema it goes where it is sent.
    app.world_mut()
        .resource_mut::<crate::scripts::Mode>()
        .cinema = false;
    *app.world_mut().get_mut::<hero::Body>(hero).unwrap() = sent();
    app.update();
    assert!(app.world().get::<hero::Body>(hero).unwrap().ordered());
}

#[test]
fn an_npc_goto_walks_its_last_name_and_a_teleport_of_none_puts_the_hero_in_its_turn() {
    let op = |tag, value| Operand { tag, value };
    let name = |n: &str| op(0x01, Value::Str(n.into()));
    let cell = op(0x04, Value::I32x3([3986, 1813, 0]));
    // `btn_Deamonstart`'s walk names the hero and then Anducar: Anducar's, of no cell.
    let start = [name("HERO"), name("res:Anducar01"), op(0x66, Value::Marker)];
    assert_eq!(
        mover(NPC_GOTO, &start, true).as_deref(),
        Some("res:anducar01")
    );
    // `annehmen2003`'s: the hero's, under the mode or not; none without a name.
    assert_eq!(
        mover(NPC_GOTO, &[name("HERO"), cell.clone()], true).as_deref(),
        Some(HERO)
    );
    assert_eq!(
        mover(NPC_GOTO, &[name("HERO"), cell.clone()], false).as_deref(),
        Some(HERO)
    );
    assert_eq!(mover(NPC_GOTO, std::slice::from_ref(&cell), true), None);
    // A teleport of no creature or of the hero is the hero's in its queue, the scripts'
    // outside the mode; another creature's either way.
    assert_eq!(
        mover(TELEPORT, std::slice::from_ref(&cell), true).as_deref(),
        Some(HERO)
    );
    assert_eq!(mover(TELEPORT, std::slice::from_ref(&cell), false), None);
    assert_eq!(mover(TELEPORT, &[name("hero"), cell.clone()], false), None);
    assert_eq!(
        mover(TELEPORT, &[name("res:18103"), cell], false).as_deref(),
        Some("res:18103")
    );
    assert_eq!(mover(PLAY_ANIM, &[name("HERO")], true), None);
}

#[test]
fn a_wait_holds_while_its_condition_holds() {
    // Until the other stands idle: while it walks or fights, and done where it is gone.
    assert!(Until::Busy.holds(Some((false, false)), 0.0));
    assert!(!Until::Busy.holds(Some((false, true)), 0.0));
    assert!(!Until::Busy.holds(None, 0.0));
    assert!(Until::Fights.holds(Some((true, false)), 0.0));
    assert!(Until::Lives.holds(Some((false, true)), 0.0));
    assert!(!Until::Lives.holds(None, 0.0));
    // A time: three seconds from the record's whole second; hundredths where negative.
    let time = Until::of(0x5F, 3, 12.7).unwrap();
    assert!(time.holds(None, 14.9) && !time.holds(None, 15.0));
    let hundredths = Until::of(0x5F, -50, 12.731).unwrap();
    assert!(hundredths.holds(None, 13.22) && !hundredths.holds(None, 13.23));
    // The mode, which no span keeps past its run, and the variables' bits hold nothing.
    assert!(!Until::Mode.holds(None, 0.0));
    assert!(!Until::Bit.holds(None, 0.0));
    assert!(Until::Busy.stops() && !time.stops());
}

#[test]
fn a_disarmed_creature_throws_down_its_right_hands_weapon_first() {
    let held = |item, hand| {
        (
            InHand {
                item,
                category: WEAPON,
                kind: Some(1),
                hand,
            },
            None,
        )
    };
    let arms = || Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: vec![held(3001, Hand::Left), held(3002, Hand::Right)],
        worn: Vec::new(),
        mounted: false,
    };
    let mut world = bevy::prelude::World::new();
    let living = world.spawn((arms(), GlobalTransform::default())).id();
    let dying = world
        .spawn((arms(), GlobalTransform::default(), Dies::default()))
        .id();
    let follower = world.spawn((arms(), GlobalTransform::default())).id();
    crate::followers::rehire(&mut world, follower, living, (false, true));
    // One that the scripts keep to rise again keeps its arms (`+0x2B7` bit 8, #3088).
    let rises = world
        .spawn((arms(), GlobalTransform::default(), RisesAgain))
        .id();
    // The drops' tables are not read here: the weapons are not thrown, the hands empty all
    // the same.
    disarm(&mut world, living);
    disarm(&mut world, dying);
    disarm(&mut world, follower);
    disarm(&mut world, rises);
    assert!(world.get::<Rearms>(rises).is_none());
    assert_eq!(world.get::<Arms>(rises).unwrap().holding.len(), 2);
    let rearms = world.get::<Rearms>(living).unwrap();
    assert!(rearms.disarmed && rearms.away == [Hand::Right] && rearms.takes.is_empty());
    let kept: Vec<u32> = world
        .get::<Arms>(dying)
        .unwrap()
        .holding
        .iter()
        .map(|(held, _)| held.item)
        .collect();
    assert_eq!(kept, [3001]);
    assert!(world.get::<Rearms>(dying).is_none() && world.get::<Rearms>(follower).is_none());
}

#[test]
fn a_skeleton_warrior_lets_its_lost_arms_item_go_and_keeps_the_others() {
    let held = |item, hand| {
        (
            InHand {
                item,
                category: WEAPON,
                kind: Some(1),
                hand,
            },
            None,
        )
    };
    let mut world = bevy::prelude::World::new();
    let warrior = world
        .spawn((
            Arms {
                base: fight::Base::default(),
                plain: false,
                model: String::new(),
                holding: vec![held(3001, Hand::Left), held(3002, Hand::Right)],
                worn: Vec::new(),
                mounted: false,
            },
            GlobalTransform::default(),
            Dies::default(),
        ))
        .id();
    // Its right arm lost: the right hand's item goes, the left's stays (the drops' tables
    // are not read here, nothing is thrown).
    throw_hand(&mut world, warrior, 13);
    let kept = KeptItems::of(&mut world, warrior);
    assert_eq!(
        kept.held.iter().map(|&(item, ..)| item).collect::<Vec<_>>(),
        [3001]
    );
    // A hand of no slot of a hand throws nothing.
    throw_hand(&mut world, warrior, 1);
    assert_eq!(world.get::<Arms>(warrior).unwrap().holding.len(), 1);
    // The creature made in its place takes what it kept into its hands.
    let made = world.spawn_empty().id();
    kept.give(&mut world, made);
    let rearms = world.get::<Rearms>(made).unwrap();
    assert_eq!(rearms.takes, [(3001, Hand::Left, None)]);
    assert_eq!(rearms.away, [Hand::Left, Hand::Right]);
    // Kept nothing, the one made holds and wears nothing of its type's.
    KeptItems::default().give(&mut world, warrior);
    let rearms = world.get::<Rearms>(warrior).unwrap();
    assert!(rearms.takes.is_empty() && rearms.wears.is_empty());
    assert!(world.get::<Arms>(warrior).unwrap().holding.is_empty());
}

#[test]
fn an_undead_made_again_wears_what_it_wore_and_none_of_its_types() {
    let piece = |item| Piece {
        item,
        model: format!("models/{item}.glb"),
        texture: None,
        hand: Hand::Right,
        mount: Mount::Worn,
    };
    let values = fight::ItemValues::default();
    let arms = |worn: Vec<(u32, u8, Option<fight::ItemValues>)>| Arms {
        base: fight::Base::default(),
        plain: false,
        model: String::new(),
        holding: Vec::new(),
        worn,
        mounted: false,
    };
    let mut world = bevy::prelude::World::new();
    let old = world
        .spawn(arms(vec![(5001, 1, Some(values)), (5002, 0, None)]))
        .id();
    let model = world.spawn((WornBy(old), piece(5001))).id();
    // A worn model of another's and one of a hand's are not its.
    let other = world.spawn_empty().id();
    world.spawn((WornBy(other), piece(5002)));
    world.spawn((
        WornBy(old),
        Piece {
            mount: Mount::held(WEAPON),
            ..piece(5002)
        },
    ));
    let kept = KeptItems::of(&mut world, old);
    assert_eq!(
        kept.worn,
        [
            (5001, 1, Some(Held::of_piece(&piece(5001))), Some(values)),
            (5002, 0, None, None)
        ]
    );
    assert!(kept.held.is_empty());
    // The one made in its place wore its type's own helmet, whose model goes.
    let made = world.spawn(arms(vec![(6001, 0, None)])).id();
    let its_own = world.spawn((WornBy(made), piece(6001))).id();
    kept.give(&mut world, made);
    assert!(world.get_entity(its_own).is_err());
    assert!(world.get_entity(model).is_ok());
    assert!(world.get::<Arms>(made).unwrap().worn.is_empty());
    let rearms = world.get::<Rearms>(made).unwrap();
    assert_eq!(rearms.wears, kept.worn);
}

#[test]
fn a_walk_shows_its_clip_once_it_has_stepped() {
    let node = AnimationNodeIndex::new;
    let clips = Clips {
        graph: Handle::default(),
        idle: node(0),
        walk: Some(node(1)),
        run: Some(node(2)),
        fly: Some(node(3)),
        stance: Some(node(4)),
        idle_again: node(5),
        stance_again: Some(node(6)),
        talk: None,
        fun: [None; 4],
        attacks: Vec::new(),
        dying: Vec::new(),
        scripted: HashMap::new(),
        layered: None,
    };
    // A shot's end starts a standing clip anew in its other node, the same clip.
    assert_eq!(clips.again(node(0)), Some(node(5)));
    assert_eq!(clips.again(node(5)), Some(node(0)));
    assert_eq!(clips.again(node(4)), Some(node(6)));
    assert_eq!(clips.again(node(6)), Some(node(4)));
    assert_eq!(clips.again(node(1)), None);
    assert!(clips.same(node(6), node(4)) && clips.same(node(4), node(4)));
    assert!(!clips.same(node(1), node(4)) && !clips.same(node(5), node(4)));
    let mut walk = Walk::to(Vec3::ZERO, None, 70.0);
    // Not yet stepped, as a walk whose first step is blocked: it stands in its idle.
    assert_eq!(clips.moving(&walk), None);
    walk.moved = true;
    assert_eq!(clips.moving(&walk), Some(node(1)));
    let mut run = Walk::run(Vec3::ZERO, None, 140.0);
    run.moved = true;
    assert_eq!(clips.moving(&run), Some(node(2)));
    // A flyer aloft plays its flight's clip, the slot 179 (#2250).
    let mut flight = Walk::fly(Vec3::ZERO, None, 200.0);
    flight.moved = true;
    assert_eq!(clips.moving(&flight), Some(node(3)));
}

#[test]
fn an_npc_picks_its_clips_by_what_it_holds() {
    // A soldier's sword (1) and kite shield; a crossbow (12); a thief's dagger (5); a dark
    // elf's two blades; a weapon without a `Weapon.pak` record; a ring alone.
    assert_eq!(held_class(&[(WEAPON, Some(1)), (SHIELD, Some(0))]), 1);
    assert_eq!(held_class(&[(WEAPON, Some(CROSSBOW))]), 12);
    assert_eq!(held_class(&[(WEAPON, Some(5))]), 5);
    assert_eq!(held_class(&[(WEAPON, Some(9)), (WEAPON, Some(9))]), 8);
    assert_eq!(held_class(&[(WEAPON, None)]), 0);
    assert_eq!(held_class(&[(8, None)]), 0);
}

#[test]
fn an_archer_that_rearms_holds_its_new_weapon_in_the_other_hand() {
    // A bow and a sword, a ring between: the bow in the left hand, the sword in the right.
    let holding = InHand::of([
        (1733, WEAPON, Some(BOW)),
        (900, 8, None),
        (1753, WEAPON, Some(1)),
    ]);
    let hands: Vec<(u32, Hand)> = holding.iter().map(|h| (h.item, h.hand)).collect();
    assert_eq!(hands, [(1733, Hand::Left), (1753, Hand::Right)]);
    assert_eq!(
        class_of(&holding),
        held_class(&[(WEAPON, Some(BOW)), (WEAPON, Some(1))])
    );
    assert!(ranged_of(&holding));
    // The switch to melee puts away the left hand's bow for the right's new weapon; the
    // bow-taking the right hand's weapon for the left's bow.
    let to_melee = Rearms::to_melee(Some(1753));
    assert_eq!(to_melee.away, [Hand::Left, Hand::Right]);
    assert_eq!(to_melee.takes, [(1753, Hand::Right, None)]);
    let bow = Rearms::bow(1732);
    assert_eq!(bow.away, [Hand::Right, Hand::Left]);
    assert_eq!(bow.takes, [(1732, Hand::Left, None)]);
    // A hireling's sword for its bow: the bow off the left hand, the sword into the right.
    let values = fight::ItemValues::default();
    let handing = Rearms::handing(&[12], Some((1753, 13, values)));
    assert_eq!(handing.away, [Hand::Left, Hand::Right]);
    assert_eq!(handing.takes, [(1753, Hand::Right, Some(values))]);
    let sword = InHand::of([(1753, WEAPON, Some(1))]);
    assert_eq!(class_of(&sword), 1);
    assert!(!ranged_of(&sword));
}

#[test]
fn a_search_sets_the_standing_clip_in_play_to_its_pace_once_its_blend_is_over() {
    use bevy::time::TimeUpdateStrategy;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::animation::AnimationPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )))
    .insert_resource(hero::GameSpeed(1.25))
    .add_systems(Update, paced);
    let mut stance_clip = AnimationClip::default();
    stance_clip.set_duration(0.82);
    let clip = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(stance_clip);
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let [idle, stance, idle_again, stance_again] =
        [(); 4].map(|()| graph.add_clip(clip.clone(), 1.0, root));
    let graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    // The shot's end starts the stance anew at the rate 1.0.
    let mut player = AnimationPlayer::default();
    let mut transitions = AnimationTransitions::new();
    transitions
        .play(&mut player, stance, Duration::ZERO)
        .repeat()
        .set_speed(1.25);
    let player = app
        .world_mut()
        .spawn((player, transitions, AnimationGraphHandle(graph.clone())))
        .id();
    let clips = Clips {
        graph,
        idle,
        walk: None,
        run: None,
        fly: None,
        stance: Some(stance),
        idle_again,
        stance_again: Some(stance_again),
        talk: None,
        fun: [None; 4],
        attacks: Vec::new(),
        dying: Vec::new(),
        scripted: HashMap::new(),
        layered: None,
    };
    let npc = app
        .world_mut()
        .spawn(Npc {
            gltf: Handle::default(),
            model: String::new(),
            names: ClipNames::default(),
            graph: Some(clips),
            player: Some(player),
            hands_empty: true,
            instrument: None,
            hits: Hits {
                class: 0,
                share: 1.0,
            },
            pace: 1.3,
            stilled: None,
        })
        .id();
    let speed = |app: &App| {
        app.world()
            .get::<AnimationPlayer>(player)
            .and_then(|player| player.animation(stance))
            .map(|active| (active.speed(), active.seek_time()))
    };
    // A search 0.1 s after its start, in its blend: the stance plays on at 1.0.
    for _ in 0..3 {
        app.update();
    }
    app.world_mut().entity_mut(npc).insert(SearchesWay);
    app.update();
    assert_eq!(speed(&app).map(|(speed, _)| speed), Some(1.25));
    assert!(app.world().get::<SearchesWay>(npc).is_none());
    // One 0.3 s after it: the pace's rate from its place on.
    for _ in 0..2 {
        app.update();
    }
    let before = speed(&app).map_or(0.0, |(_, place)| place);
    app.world_mut().entity_mut(npc).insert(SearchesWay);
    app.update();
    let (paced, place) = speed(&app).unwrap_or_default();
    assert!((paced - 1.625).abs() < 1e-5, "{paced}");
    assert!(place > before && place - before < 0.1, "{before} {place}");
}

#[test]
fn a_creature_stilled_by_a_pace_of_0_walks_again_as_its_pace_comes_back() {
    let mut mind = ai::Mind::new(Vec3::ZERO, 1, (false, false), None, [70.0, 180.0], (76, 2));
    mind.fly = 90.0;
    let mut npc = Npc {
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
        stilled: None,
    };
    let near = |mind: &ai::Mind, want: [f32; 3]| {
        [mind.speed, mind.run, mind.fly]
            .iter()
            .zip(want)
            .all(|(speed, want)| (speed - want).abs() < 1e-3)
    };
    repace(&mut mind, &mut npc, 1.3);
    assert!(near(&mind, [91.0, 234.0, 117.0]));
    // The effect 58's pace of 0, given again at each refit while it lasts (#4113).
    repace(&mut mind, &mut npc, 0.0);
    repace(&mut mind, &mut npc, 0.0);
    assert!(near(&mind, [0.0; 3]));
    repace(&mut mind, &mut npc, 1.3);
    assert!(near(&mind, [91.0, 234.0, 117.0]));
    repace(&mut mind, &mut npc, 1.0);
    assert!(near(&mind, [70.0, 180.0, 90.0]));
}

#[test]
fn a_graph_made_anew_starts_without_the_old_ones_clips() {
    // A thief's graph with its bow loops its stance at the node 4; with a sword it has no
    // stance, and the node 4 is its dying clip (#1538).
    let (idle, node_4) = (AnimationNodeIndex::new(1), AnimationNodeIndex::new(4));
    let mut player = AnimationPlayer::default();
    player.start(idle).repeat();
    player.start(node_4).repeat();
    let mut transitions = first_clip(&mut player, idle, 1.0);
    assert!(player.animation(node_4).is_none());
    let main = player.animation(idle).map(ActiveAnimation::repeat_mode);
    assert_eq!(main, Some(RepeatAnimation::Forever));
    // Its death plays the dying clip once.
    let dying = transitions.play(&mut player, node_4, BLEND);
    assert_eq!(dying.repeat_mode(), RepeatAnimation::Never);
}

#[test]
fn the_start_places_the_npcs_of_the_quests_sections_it_ran() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    // The start as the scripts ran it (`scripts::run`): quest 15004's giver of its `OnSetUp`
    // after its set-up, quest 1's novice of its `OnEnter`, sent to the chapel's benches.
    let start = vec![
        record(
            DEF_POS,
            vec![
                op(0x01, Value::Str("POS_AUFTRAG_15004".into())),
                op(0x0B, Value::I32(3370)),
                op(0x0B, Value::I32(2524)),
            ],
        ),
        record(21, vec![op(0x0B, Value::I32(15004))]),
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("res:AUFTRAGGEBER_15004".into())),
                op(0x02, Value::I32(288)),
                op(0x04, Value::Name("POS_AUFTRAG_15004".into())),
                op(0x0E, Value::Marker),
            ],
        ),
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("res:17095".into())),
                op(0x02, Value::I32(679)),
                op(0x04, Value::Name("novizin1".into())),
            ],
        ),
        record(
            NPC_GOTO,
            vec![
                op(0x01, Value::Str("Res:17095".into())),
                op(0x04, Value::I32x3([3237, 2514, 0])),
            ],
        ),
    ];
    let sector = Function {
        name: "Sector5039Enter".into(),
        quest: -1,
        region: 0,
        records: vec![record(SPAWN_VALUES, vec![op(0x0B, Value::I32(50))])],
    };
    let tree = Tree {
        start,
        quest: Vec::new(),
        functions: vec![sector],
        quests: Vec::new(),
        regions: Vec::new(),
    };
    let records = start_records(&tree);
    let kinds: Vec<u16> = records.iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        [DEF_POS, 21, CREATE_NPC, CREATE_NPC, NPC_GOTO, SPAWN_VALUES]
    );
    // The giver where its `DefPos` puts it; the novice where the quest sends her, whatever
    // the case of her name.
    let Body::Operands(ops) = &records[2].body else {
        panic!("the giver has operands");
    };
    let named = positions(records.iter().copied());
    assert_eq!(position(ops, &named), Some(((3370, 2524, 0), 0)));
    let targets = goto_targets(&records);
    assert_eq!(targets["res:17095"], (3237, 2514, 0));
    // A record of two names sends the creature of its last (`0x49E210`, #3240).
    let twice = Record {
        kind: NPC_GOTO,
        body: Body::Operands(vec![
            Operand {
                tag: 0x01,
                value: Value::Str("HERO".into()),
            },
            Operand {
                tag: 0x01,
                value: Value::Str("Anducar".into()),
            },
            Operand {
                tag: 0x04,
                value: Value::I32x3([10, 20, 0]),
            },
        ]),
    };
    let targets = goto_targets(&[&twice]);
    assert_eq!(
        (targets.get("anducar"), targets.get("hero")),
        (Some(&(10, 20, 0)), None)
    );
}

#[test]
fn a_createnpc_and_its_setnpcstates_give_the_creature_its_deaths_functions() {
    let op = |tag, value| Operand { tag, value };
    let text = |tag, name: &str| op(tag, Value::Str(name.into()));
    // `CreateNPC`'s `0x05` and `0x60`, each added in its order.
    let mut functions = death_functions(&[
        text(0x01, "res:17260"),
        text(ON_DEATH, "tot2203"),
        text(ON_SIGHT, "schmuggler1402"),
    ]);
    let mut copy = functions.clone();
    assert_eq!(copy.take().as_deref(), Some("tot2203"));
    // A `SetNPCState`'s `0x05` replaces them, its `0x60` adds one after.
    let state = State::of(
        &[
            text(0x01, "res:17260"),
            text(ON_DEATH, "lose670"),
            text(ON_SIGHT, "od_5002"),
        ],
        &[],
    );
    state.restate(&mut functions);
    assert_eq!(functions.take().as_deref(), Some("lose670"));
    assert!(functions.is_empty());
}

#[test]
fn the_start_position_gives_its_cell_and_its_floor_where_it_names_one() {
    let op = |tag, value| Operand { tag, value };
    let tree = |ops: Vec<Operand>| Tree {
        start: vec![Record {
            kind: START_POSITION,
            body: Body::Operands(ops),
        }],
        quest: Vec::new(),
        functions: Vec::new(),
        quests: Vec::new(),
        regions: Vec::new(),
    };
    let cell = |v| op(0x0B, Value::I32(v));
    // The Vampiress's, on floor 2; the Gladiator's, of no floor.
    let vampiress = tree(vec![cell(3500), cell(2477), cell(2)]);
    assert_eq!(start_position(&vampiress), Some(((3500, 2477), Some(2))));
    let gladiator = tree(vec![cell(3790), cell(349)]);
    assert_eq!(start_position(&gladiator), Some(((3790, 349), None)));
}

#[test]
fn a_set_cv_sets_its_creatures_base_attribute() {
    // The Mage's test's troll (#3873): its `b3` to 50 and its `b0` to 5, one of an index
    // past 5 that writes nothing and one of a value past 100 held to it.
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    let set = |name: &str, attribute, value| {
        record(
            SET_CV,
            vec![
                op(0x01, Value::Str(name.into())),
                op(0x0B, Value::I32(attribute)),
                op(0x0B, Value::I32(value)),
            ],
        )
    };
    let records = [
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("res:17310".into())),
                op(0x02, Value::I32(50)),
            ],
        ),
        set("res:17310", 3, 50),
        set("res:17310", 0, 5),
        set("res:17310", 6, 7),
        set("res:17310", 2, 1000),
        set("other", 1, 9),
    ];
    let made = HashMap::from([(std::ptr::from_ref(&records[0]), 0)]);
    let records: Vec<&Record> = records.iter().collect();
    let mut placements = vec![Placement::default(), Placement::default()];
    placements[0].base.0.attributes = [33, 34, 24, 43, 0, 50];
    set_states(&records, &made, &mut placements, &[]);
    assert_eq!(placements[0].base.0.attributes, [5, 34, 100, 50, 0, 50]);
    assert_eq!(placements[1].base.0.attributes, [0; 6]);
    // Short of its value, it sets nothing.
    assert_eq!(set_value(&[op(0x0B, Value::I32(3))]), None);
}

#[test]
fn a_set_cv_of_the_play_sets_the_placements_made_before() {
    // #3873: a later run's `SetCV` on a creature that an earlier one made, which a load's
    // records give again.
    let op = |tag, value| Operand { tag, value };
    let records = [Record {
        kind: SET_CV,
        body: Body::Operands(vec![
            op(0x01, Value::Str("Res:18204".into())),
            op(0x0B, Value::I32(3)),
            op(0x0B, Value::I32(50)),
        ]),
    }];
    let mut placement = Placement {
        name: Some("res:18204".into()),
        ..Placement::default()
    };
    placement.base.0.attributes = [10, 10, 10, 10, 10, 10];
    let mut placements = vec![placement, Placement::default()];
    let values = revalued(&records, &mut placements);
    assert_eq!(values, [("res:18204".to_owned(), 3, 50)]);
    assert_eq!(placements[0].base.0.attributes, [10, 10, 10, 50, 10, 10]);
    assert_eq!(placements[1].base.0.attributes, [0; 6]);
}

#[test]
fn a_set_cv_keeps_the_health_s_share_in_whole_per_cent() {
    // `⌊m'·⌊100·h/m⌋/100⌋` (docs/re/netscript.md, "`SetCV`"): the troll's 190 of 190 to its
    // new 219, and a creature at 2 of 3 (66 %) of a new 100.
    assert_eq!(kept_share(190, 190, 219), 219);
    assert_eq!(kept_share(2, 3, 100), 66);
    assert_eq!(kept_share(0, 50, 80), 0);
    assert_eq!(kept_share(5, 0, 80), 80);
}

#[test]
fn a_set_hp_gives_its_creature_a_share_of_its_most_health() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    // Quest 201's horse in `Region2Init` (#1001), and a share past 100 held to it.
    let records = [
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("Res:18007".into())),
                op(0x02, Value::I32(551)),
            ],
        ),
        record(
            SET_HP,
            vec![
                op(0x01, Value::Str("res:18007".into())),
                op(0x0B, Value::I32(50)),
            ],
        ),
        record(
            CREATE_NPC,
            vec![
                op(0x01, Value::Str("strong".into())),
                op(0x02, Value::I32(551)),
            ],
        ),
        record(
            SET_HP,
            vec![
                op(0x01, Value::Str("strong".into())),
                op(0x0B, Value::I32(250)),
            ],
        ),
    ];
    let made = HashMap::from([
        (std::ptr::from_ref(&records[0]), 0),
        (std::ptr::from_ref(&records[2]), 1),
    ]);
    let records: Vec<&Record> = records.iter().collect();
    let mut placements = vec![Placement::default(), Placement::default()];
    set_states(&records, &made, &mut placements, &[]);
    assert_eq!(placements[0].health_share, Some(50));
    assert_eq!(placements[1].health_share, Some(100));
}

#[test]
fn the_cells_patched_under_a_closed_trigger_are_closed() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    let name = |name: &str| op(0x01, Value::Str(name.into()));
    let create = |trigger: &str, tags: &[u8]| {
        let mut ops = vec![name(trigger), op(0x28, Value::I32(0))];
        ops.extend(tags.iter().map(|&tag| op(tag, Value::Marker)));
        record(CREATE_TRIGGER, ops)
    };
    let patch = |trigger: &str, cells: &[[i32; 3]]| {
        let mut ops = vec![name(trigger)];
        ops.extend(cells.iter().map(|&cell| op(0x2A, Value::I32x3(cell))));
        record(TRIGGER_PATCH, ops)
    };
    let records = [
        // The chests' trigger, closed; a door's, closed then opened; one of neither, which the
        // client does not make; a locked door's, closed (#1006); an unlocked one's, open.
        create("chestTrigger", &[CLOSED]),
        create("door", &[CLOSED, OPEN]),
        create("plain", &[]),
        create("R24NQ11_Tuer", &[LOCKED]),
        create("unlocked", &[OPEN, LOCKED, UNLOCKED, OPEN]),
        // A wide chest's three cells on floor 1, and a patch of each other trigger.
        patch(
            "chestTrigger",
            &[[3341, 2512, 1], [3342, 2512, 1], [3343, 2512, 1]],
        ),
        patch("door", &[[3300, 2500, 0]]),
        patch("plain", &[[3301, 2500, 0]]),
        patch("CHESTTRIGGER", &[[3200, 2490, 0]]),
        patch("R24NQ11_Tuer", &[[2400, 3000, 0]]),
        patch("unlocked", &[[2401, 3000, 0]]),
    ];
    let records: Vec<&Record> = records.iter().collect();
    let chest = |x, y, floor| ("chesttrigger".to_owned(), (x, y, floor));
    let states = trigger_states(&records);
    let closed: Vec<(String, Spot)> = trigger_cells(&records)
        .into_iter()
        .filter(|(name, _)| !states[name].0)
        .collect();
    assert_eq!(
        closed,
        [
            chest(3341, 2512, 1),
            chest(3342, 2512, 1),
            chest(3343, 2512, 1),
            chest(3200, 2490, 0),
            ("r24nq11_tuer".to_owned(), (2400, 3000, 0)),
        ]
    );
    assert_eq!(states["r24nq11_tuer"], (false, true));
    assert_eq!(states["unlocked"], (true, false));
    assert_eq!(states["door"], (true, false));
    assert!(!states.contains_key("plain"));
}

#[test]
fn a_createnpc_level_rolls_by_its_cell_and_the_games_seed() {
    // #3875: the hero's level or one more, `rand() % 2`, over many cells.
    let coins = |game: crate::seed::Game| {
        (0..64)
            .map(|i| level_dice((3289 + i, 2490), game).below(2))
            .collect::<Vec<_>>()
    };
    // A game without a seed rolls by the cell alone.
    let alone = (0..64)
        .map(|i| spawning::Rng::of(3289 + i, 2490, LEVEL_ROLL).below(2))
        .collect::<Vec<_>>();
    assert_eq!(coins(crate::seed::Game(0)), alone);
    // One game rolls the same each time, another otherwise.
    let game = crate::seed::Game(0x5EED);
    assert_eq!(coins(game), coins(game));
    assert_ne!(coins(game), alone);
    assert_ne!(coins(crate::seed::Game(0x5EEE)), coins(game));
}

#[test]
fn a_trigger_that_a_run_makes_closes_its_cells_and_a_later_run_patches_it() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    let name = |name: &str| op(0x01, Value::Str(name.into()));
    let patch = |trigger: &str, cell: [i32; 3]| {
        record(
            TRIGGER_PATCH,
            vec![name(trigger), op(0x2A, Value::I32x3(cell))],
        )
    };
    // The Mage's test's cage, made closed and patched by one run (#3867).
    let first = [
        record(
            CREATE_TRIGGER,
            vec![name("trigger2_10"), op(CLOSED, Value::Marker)],
        ),
        patch("trigger2_10", [3288, 2491, 0]),
        patch("trigger2_10", [3288, 2490, 0]),
        patch("unknown", [1, 1, 0]),
    ];
    let (mut triggers, mut closed, mut locked) = (HashMap::new(), HashMap::new(), HashSet::new());
    let mut take = |records: &[Record]| {
        let records: Vec<&Record> = records.iter().collect();
        take_triggers(&records, 64, (&mut triggers, &mut closed, &mut locked))
    };
    assert_eq!(take(&first), [("trigger2_10".to_owned(), false)]);
    // A later run's patch of it counts, a cell patched twice once; a barred one is barred.
    let later = [
        patch("trigger2_10", [3289, 2489, 0]),
        patch("trigger2_10", [3288, 2490, 0]),
        record(
            CREATE_TRIGGER,
            vec![name("gate"), op(LOCKED, Value::Marker)],
        ),
    ];
    assert_eq!(take(&later), [("gate".to_owned(), false)]);
    assert_eq!(
        triggers["trigger2_10"],
        [(3288, 2491, 0), (3288, 2490, 0), (3289, 2489, 0)]
    );
    assert!(!triggers.contains_key("unknown"));
    assert_eq!(closed[&(51, 38)].len(), 3);
    assert!(locked.contains("gate"));
}

#[test]
fn a_script_name_of_the_prefix_res_alone_is_a_text_name() {
    let of = |key| TextName::of(key).map(|name| name.0);
    assert_eq!(
        of("res:zielobjekt_15001").as_deref(),
        Some("zielobjekt_15001")
    );
    assert_eq!(of("RES:17640").as_deref(), Some("17640"));
    assert_eq!(of("non_unique"), None);
    assert_eq!(of("gitter1_107"), None);
    assert_eq!(of("rés"), None);
}

#[test]
fn the_sectors_functions_are_named_by_their_sectors() {
    assert_eq!(sector_function("Sector50039Init"), Some((50, 39)));
    assert_eq!(sector_function("Sector51039Enter"), Some((51, 39)));
    assert_eq!(sector_function("Sector0028Enter"), Some((0, 28)));
    assert_eq!(sector_function("Sector5001Init"), Some((5, 1)));
    // Not the engine's names: two digits only, another ending, another function.
    assert_eq!(sector_function("Sector28Enter"), None);
    assert_eq!(sector_function("Sector50039Exit"), None);
    assert_eq!(sector_function("QIS_OnEnter1"), None);
    // The regions' `Init` functions run with the sectors' (#585).
    assert!(of_sectors("Sector50039Enter") && of_sectors("Region2Init"));
    assert!(of_sectors("Region111Init"));
    assert!(!of_sectors("Region2Enter") && !of_sectors("RegionInit"));
    assert!(!of_sectors("QIS_OnEnter1"));
}

#[test]
fn every_sector_keeps_its_values_with_fills_or_without() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    let spawn_values = |lowest| {
        let numbers = [50, lowest, lowest + 3];
        record(
            SPAWN_VALUES,
            numbers.map(|n| op(0x0B, Value::I32(n))).to_vec(),
        )
    };
    let fill = record(
        FILL_SECTOR,
        vec![
            op(0x35, Value::I32x3([4, 4, 4096])),
            op(0x19, Value::I32x3([568, 25, 1])),
        ],
    );
    let function = |name: &str, records| Function {
        name: name.into(),
        quest: -1,
        region: 0,
        records,
    };
    // The wolves' sector by the blacksmith's, whose plateau has no fill (#530).
    let tree = Tree {
        start: Vec::new(),
        quest: Vec::new(),
        functions: vec![
            function("Sector49044Init", vec![spawn_values(4)]),
            function("Sector49044Enter", vec![spawn_values(4), fill]),
            function("Sector50044Init", vec![spawn_values(4)]),
            function("Sector50044Enter", vec![spawn_values(4)]),
            function("Sector52044Enter", vec![spawn_values(1)]),
        ],
        quests: Vec::new(),
        regions: Vec::new(),
    };
    let Sectors { values, fills } = sectors(&tree);
    let levels = |at| values.get(&at).map(|v| (v.lowest, v.highest));
    assert_eq!(levels((49, 44)), Some((4, 7)));
    assert_eq!(levels((50, 44)), Some((4, 7)));
    assert_eq!(levels((52, 44)), Some((1, 4)));
    assert_eq!(levels((51, 44)), None);
    assert_eq!(fills.keys().collect::<Vec<_>>(), [&(49, 44)]);
}

#[test]
fn a_weapon_sets_halves_hold_their_items_in_their_hands() {
    let gear = |category, kind| Gear {
        category,
        kind: Some(kind),
        parent: 0,
        model: Some("item.glb".to_owned()),
        texture: None,
        counts: true,
        sound: 0,
        size: 50.0,
        group: 0,
        ogre: false,
    };
    // The Dwarf's heavy hammer of the kind 3, a sword of the kind 1 and a shield.
    let gear: HashMap<u32, Gear> = [
        (1848, gear(WEAPON, 3)),
        (1729, gear(WEAPON, 1)),
        (3096, gear(SHIELD, 0)),
    ]
    .into_iter()
    .collect();
    let worn = |item, half| Worn {
        id: 0,
        item,
        words: Vec::new(),
        socketed: Vec::new(),
        name: 0,
        half,
    };
    let hands = |worn: &[Worn]| {
        in_halves(worn, &gear)
            .iter()
            .map(|held| (held.item, held.hand))
            .collect::<Vec<_>>()
    };
    // The hammer alone in the half 0 goes in the left hand, where an NPC holds it in the right.
    assert_eq!(hands(&[worn(1848, Some(0))]), [(1848, Hand::Left)]);
    assert_eq!(
        InHand::of([(1848, WEAPON, Some(3))])
            .iter()
            .map(|held| held.hand)
            .collect::<Vec<_>>(),
        [Hand::Right]
    );
    // Two swords: the half 0's in the left, the half 1's in the right, whatever their order.
    assert_eq!(
        hands(&[worn(1729, Some(1)), worn(1729, Some(0))]),
        [(1729, Hand::Right), (1729, Hand::Left)]
    );
    assert_eq!(
        hands(&[worn(3096, Some(0)), worn(1729, Some(1))]),
        [(3096, Hand::Left), (1729, Hand::Right)]
    );
    // A template's item names no half, and goes by its kind; an item of no gear goes nowhere.
    assert!(hands(&[worn(1848, None)]).is_empty());
    assert!(hands(&[worn(9999, Some(1))]).is_empty());
}

#[test]
fn a_hero_wears_what_it_neither_holds_nor_carries_on_a_bone() {
    let gear = |category, model: &str| Gear {
        category,
        kind: None,
        parent: 0,
        model: Some(model.to_owned()),
        texture: None,
        counts: false,
        sound: 0,
        size: 50.0,
        group: 0,
        ogre: false,
    };
    // A sword in the hand, a hood, a ring and wings for the back.
    let gear: HashMap<u32, Gear> = [
        (7904, gear(WEAPON, "staff.glb")),
        (3219, gear(17, "cowl.glb")),
        (1001, gear(8, "ring.glb")),
        (4006, gear(25, "wings.glb")),
    ]
    .into_iter()
    .collect();
    let worn: Vec<Worn> = [7904, 3219, 1001, 4006]
        .into_iter()
        .map(|item| Worn {
            id: 0,
            item,
            words: Vec::new(),
            socketed: Vec::new(),
            name: 0,
            half: None,
        })
        .collect();
    let holding = InHand::of([(7904, WEAPON, None)]);
    let wears = worn_gear(&gear, &worn, &holding);
    assert_eq!(
        wears
            .iter()
            .map(|held| held.model.as_str())
            .collect::<Vec<_>>(),
        ["cowl.glb"]
    );
    assert_eq!(wears[0].mount, Mount::Worn);
}

#[test]
fn a_figure_shows_its_items_by_their_slots() {
    let gear = |category, kind, model: &str| Gear {
        category,
        kind,
        parent: 0,
        model: Some(model.to_owned()),
        texture: None,
        counts: false,
        sound: 0,
        size: 50.0,
        group: 0,
        ogre: false,
    };
    let gear: HashMap<u32, Gear> = [
        (1242, gear(WEAPON, Some(1), "sword.glb")),
        (1246, gear(SHIELD, None, "shield.glb")),
        (1220, gear(17, None, "armour.glb")),
        (4006, gear(25, None, "wings.glb")),
        (1001, gear(8, None, "ring.glb")),
    ]
    .into_iter()
    .collect();
    // The sword in the right hand, the shield on the left forearm, the armour worn, the wings
    // on the back; a ring's slot 9 is none of the figure's, and 4054 has no gear.
    let (class, held) = showcase(
        &gear,
        &[
            (13, 1242),
            (12, 1246),
            (1, 1220),
            (17, 4006),
            (9, 1001),
            (2, 4054),
        ],
    );
    let shown: Vec<(&str, Hand, Mount)> = held
        .iter()
        .map(|held| (held.model.as_str(), held.hand, held.mount))
        .collect();
    assert_eq!(
        shown,
        [
            ("sword.glb", Hand::Right, Mount::Hand),
            ("shield.glb", Hand::Left, Mount::Forearm),
            ("armour.glb", Hand::Right, Mount::Worn),
            ("wings.glb", Hand::Right, Mount::Back),
        ]
    );
    assert_eq!(class, motions::class(Some((true, 0)), Some(1)));
}

#[test]
fn a_filled_magician_takes_one_of_its_rules_spells() {
    let rule = |types: Vec<u32>, spells: Vec<i32>| Rule {
        types,
        items: [(-1, 0), (0, 0), (-1, 0)],
        spells,
        name: None,
    };
    let rules = [rule(vec![258, 262], vec![5, 43]), rule(vec![258], vec![34])];
    let mut rng = spawning::Rng::of(48, 39, 0);
    let taken: HashSet<Given> = (0..50)
        .filter_map(|_| spell_of(&rules, 258, &mut rng))
        .collect();
    // By the first rule that names it, either of its spells.
    assert_eq!(taken, HashSet::from([Given::Spell(5), Given::Spell(43)]));
    assert_eq!(spell_of(&rules, 999, &mut rng), None);
    assert_eq!(
        spell_of(&[rule(vec![311], Vec::new())], 311, &mut rng),
        None
    );
    // A rule's name not known, as 265's `ECS_SHIELDED`, clears its mark; its `ECS_NOSPELL`, as
    // 311's, leaves the chooser's 255.
    let unknown = rule(vec![265], vec![script_spell("ECS_SHIELDED")]);
    assert_eq!(spell_of(&[unknown], 265, &mut rng), Some(Given::Unmarked));
    let none = rule(vec![311], vec![script_spell("ECS_NOSPELL")]);
    assert_eq!(spell_of(&[none], 311, &mut rng), Some(Given::Spell(255)));
}

#[test]
fn the_spawned_creatures_take_their_items_by_the_first_rule_that_names_them() {
    let op = |tag, value| Operand { tag, value };
    let record = |kind, ops| Record {
        kind,
        body: Body::Operands(ops),
    };
    // Pool 125 of two bows, the second twice; pool 134 of one sword; a shield's pool 50.
    let pool = |pool, item| {
        record(
            WEAPON_POOL,
            vec![op(0x0B, Value::I32(pool)), op(0x02, Value::I32(item))],
        )
    };
    let records = [
        pool(125, 1811),
        pool(125, 1812),
        pool(125, 1812),
        pool(134, 1729),
        pool(50, 1203),
        pool(124, 1731),
    ];
    let records: Vec<&Record> = records.iter().collect();
    let pools = pools(&records);
    assert_eq!(pools[&125], [1811, 1812, 1812]);
    // Thieves: always a bow from 125, a shield never after a bow; a sword's wielder 304
    // takes the shield by its chance; 307 a crossbow from 124.
    let rule = |types: Vec<u32>, items| Rule {
        types,
        items,
        spells: Vec::new(),
        name: None,
    };
    let rules = [
        rule(vec![306, 313], [(125, 100), (50, 100), (-1, 0)]),
        rule(vec![304], [(134, 100), (50, 100), (-1, 0)]),
        rule(vec![306], [(134, 100), (0, 0), (-1, 0)]),
        rule(vec![307], [(124, 100), (50, 100), (-1, 0)]),
    ];
    let gear = |category, kind| Gear {
        category,
        kind,
        parent: 0,
        model: Some("m.glb".into()),
        texture: None,
        counts: true,
        sound: 0,
        size: 50.0,
        group: 0,
        ogre: false,
    };
    let gear: HashMap<u32, Gear> = [
        (1811, gear(WEAPON, Some(BOW))),
        (1812, gear(WEAPON, Some(BOW))),
        (1729, gear(WEAPON, Some(1))),
        (1203, gear(SHIELD, None)),
        (1731, gear(WEAPON, Some(CROSSBOW))),
    ]
    .into();
    let mut rng = spawning::Rng::of(48, 39, 0);
    let kinds = |items: Vec<(u32, &Gear)>| {
        items
            .iter()
            .map(|&(item, g)| (item, g.category, g.kind))
            .collect::<Vec<_>>()
    };
    let shots = |crossbow, bow| spawning::Shots { crossbow, bow };
    // The weapons' choice: the bow 1812 or the sword 1729 by the kind asked.
    let chosen = |kind, _: &mut spawning::Rng| match kind {
        spawning::BOW => Some(1812),
        _ => Some(1729),
    };
    let mut items = |creature, shots, weapon: fn(u8, &mut spawning::Rng) -> Option<u32>| {
        kinds(gear_of(
            &rules,
            creature,
            (&pools, &gear),
            (shots, weapon),
            &mut rng,
        ))
    };
    // The first rule that names 306 wins: a bow alone, of the pool's at random.
    assert_eq!(
        items(306, shots(true, true), chosen),
        [(1812, WEAPON, Some(BOW))]
    );
    assert_eq!(
        items(304, shots(true, true), chosen),
        [(1729, WEAPON, Some(1)), (1203, SHIELD, None)]
    );
    // A type no rule names takes nothing.
    assert!(items(516, shots(true, true), chosen).is_empty());
    // A crossbow (#1217): kept by a model that shoots it; a thief's model, which shoots a bow
    // alone, takes a bow and so no shield; a model that shoots neither takes a sword, and the
    // shield after it; none chosen, nothing.
    assert_eq!(
        items(307, shots(true, true), chosen),
        [(1731, WEAPON, Some(CROSSBOW))]
    );
    assert_eq!(
        items(307, shots(false, true), chosen),
        [(1812, WEAPON, Some(BOW))]
    );
    assert_eq!(
        items(307, shots(false, false), chosen),
        [(1729, WEAPON, Some(1)), (1203, SHIELD, None)]
    );
    assert!(items(307, shots(false, true), |_, _| None).is_empty());
}

#[test]
fn a_created_creature_takes_weapons_its_model_shoots() {
    // The crossbow 1731, the bow 1812, the sword 1729 and a shield 1203 of no kind.
    let kinds: HashMap<u32, u8> = [(1731, CROSSBOW), (1812, BOW), (1729, 1)].into();
    let shots = |crossbow, bow| spawning::Shots { crossbow, bow };
    let chosen = |kind| Some(if kind == spawning::BOW { 1812 } else { 1729 });
    // A thief of 54,39 (`create_npc { _02 = { 260, 1730 } }`): its crossbow becomes a bow.
    assert_eq!(
        shootable(&[1731, 1203], &kinds, shots(false, true), chosen),
        [1812, 1203]
    );
    // A model that shoots neither: the crossbow a bow, the bow a sword; a bow alone too.
    assert_eq!(
        shootable(&[1731], &kinds, shots(false, false), chosen),
        [1729]
    );
    assert_eq!(
        shootable(&[1812], &kinds, shots(false, false), chosen),
        [1729]
    );
    // A soldier's model shoots both: kept.
    assert_eq!(
        shootable(&[1731, 1812], &kinds, shots(true, true), chosen),
        [1731, 1812]
    );
    // None chosen: the item is left out.
    assert_eq!(
        shootable(&[1731, 1203], &kinds, shots(false, true), |_| None),
        [1203]
    );
}

#[test]
fn a_save_keeps_the_doings_of_the_creatures_that_the_loads_sectors_bring_back() {
    use crate::names::{Id, Named, Refs};
    let mind = || crate::ai::Mind::new(Vec3::ZERO, 0, (false, false), None, [70.0, 180.0], (76, 2));
    // A sector's side in world units; the hero stands in the sector 0,0.
    let side = crate::iso::CELL * 64.0;
    let near = Transform::from_xyz(500.0, 0.0, 500.0);
    let beyond = Transform::from_xyz(2.5 * side, 0.0, 500.0);
    let mut world = bevy::prelude::World::new();
    world.spawn((
        Named(Id::Hero),
        crate::hero::Body::standing(),
        crate::fight::KnockMarks(crate::fight::KnockMarks::SECOND),
        Transform::default(),
    ));
    let filled = |at| Placed {
        at,
        source: Source::Filled(Box::default()),
    };
    // A fill's creature come near from a sector beyond the load's, which comes back with the
    // sector it stands in, and an `Enter`'s, which its own sector brings back as it comes in.
    world.spawn((Named(Id::Born(1)), mind(), filled((5, 5)), near));
    let entered = Placement {
        cell: (5 * 64 + 3, 7),
        ..Placement::default()
    };
    world.spawn((
        Named(Id::Placed(2)),
        mind(),
        Remakes(Box::new(entered)),
        near,
    ));
    // A kept one, which comes back where it stood, and a fill's of the hero's sector that walked
    // beyond the load's sectors, which comes back with the sector it stands in there.
    world.spawn((
        Named(Id::Placed(3)),
        mind(),
        Placed {
            at: (5, 5),
            source: Source::Kept(3),
        },
        near,
    ));
    world.spawn((Named(Id::Born(4)), mind(), filled((0, 0)), beyond));
    world.spawn((Named(Id::Born(5)), mind(), beyond));
    let doings = crate::doings::gather(&mut world, &mut Refs::default());
    assert_eq!(
        doings.owners().collect::<Vec<_>>(),
        [Id::Hero, Id::Placed(3), Id::Born(1)]
    );
}

#[test]
fn an_art_on_the_dead_is_refused_at_a_corpse_on_another_level() {
    let floor: Level = Some((1, 2, 3));
    let corpse = Corpse {
        creature: 1,
        class: 0,
        dialogue: false,
        level: floor,
        hostile: true,
        flags: 0,
    };
    // Its place in the way gone at its death, a corpse lies on the level it fell on.
    let lies_on = level_of(None, None, Some(&corpse));
    assert_eq!(lies_on, Some(floor));
    assert!(opensacred_rules::arts::launch_refused(4, None, lies_on));
    assert!(!opensacred_rules::arts::launch_refused(4, floor, lies_on));
}

/// The creatures' tables of no placement, no record and no item, the sector (0, 0)'s levels 1 to
/// 30 and the fight's rules the original's defaults, for the systems that read them.
pub(super) fn bare_npcs() -> Npcs {
    Npcs {
        placements: Vec::new(),
        by_sector: HashMap::new(),
        closed: HashMap::new(),
        triggers: HashMap::new(),
        opened: HashSet::new(),
        marked: HashSet::new(),
        locked: HashSet::new(),
        named: HashMap::new(),
        makers: Makers {
            assets: std::path::PathBuf::new(),
            switches: Vec::new(),
            items: HashMap::new(),
            kinds: HashMap::new(),
            parents: HashMap::new(),
            models: HashMap::new(),
            textures: HashMap::new(),
            speeds: HashMap::new(),
            classes: HashMap::new(),
            bases: HashMap::new(),
            record_flags: HashMap::new(),
            shadowless: HashSet::new(),
        },
        horses: Vec::new(),
        places: HashMap::new(),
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
        templates: HashMap::new(),
        types: HashMap::new(),
        classes: HashMap::new(),
        factors: factors(None),
        respawns: respawns(None),
        fight: fight::Rules::default(),
        items: fight::Templates::default(),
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
        game: crate::seed::Game::default(),
    }
}

/// The app of [`first_fight`], the hero of the level `level` at the survival counter's
/// `survived` seconds where some.
fn first_fights(level: u32, survived: Option<f32>) -> App {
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
            attack_factor: 1.0,
            defence_factor: 1.0,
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
    }
}

/// The level and the health of `creature` in `app`.
fn level_and_health(app: &App, creature: Entity) -> (u32, (u32, u32)) {
    let health = app.world().get::<fight::Health>(creature).unwrap();
    (health.level, (health.current, health.most))
}

#[test]
fn a_champion_unfought_takes_its_first_opponents_level_and_its_whole_health_at_its_first_hit() {
    // docs/re/fight.md, "Bosses and champions": at its first strike or hit, its opponent's level
    // plus `LevelUpChamp` (2), held within its sector's levels plus the same unless big, its
    // health refilled.
    let mut app = first_fights(11, None);
    let world = app.world_mut();
    let hero = world
        .spawn((
            hero::Body::standing(),
            fight::Holding(fight::Holds::default()),
        ))
        .id();
    let champion = ranked(world, fight::Rank::Champion, Some(false));
    world.write_message(hit(hero, champion));
    app.update();
    let (level, (current, most)) = level_and_health(&app, champion);
    assert_eq!(level, 13);
    assert!(most > 0 && current == most, "{current} of {most}");
    let world = app.world();
    assert_eq!(world.get::<ai::Mind>(champion).unwrap().level, 13);
    assert!(world.get::<fight::Unfought>(champion).is_none());
    assert!(world.get::<fight::Points>(champion).is_none());
    assert!(world.get::<fight::Regenerates>(champion).is_some());
    // Levelled once: a later hit by a stronger opponent leaves it.
    let bear = app
        .world_mut()
        .spawn(fight::Health {
            current: 50,
            most: 50,
            level: 25,
        })
        .id();
    app.world_mut().write_message(hit(bear, champion));
    app.update();
    assert_eq!(level_and_health(&app, champion).0, 13);
}

#[test]
fn an_unfought_one_is_levelled_by_the_creature_it_strikes_and_by_the_first_of_two_hits() {
    let mut app = first_fights(30, None);
    let world = app.world_mut();
    let bear = world
        .spawn(fight::Health {
            current: 50,
            most: 50,
            level: 11,
        })
        .id();
    let wolf = world
        .spawn(fight::Health {
            current: 50,
            most: 50,
            level: 20,
        })
        .id();
    // Its first strike levels it as its first hit does, by its opponent's level.
    let striking = ranked(world, fight::Rank::Champion, Some(false));
    world.write_message(hit(striking, bear));
    // Two hits in one frame: the first's opponent.
    let struck = ranked(world, fight::Rank::Levelled, Some(false));
    world.write_message(hit(bear, struck));
    world.write_message(hit(wolf, struck));
    // A common creature, or one levelled before: as they are.
    let common = ranked(world, fight::Rank::Common, None);
    let fought = ranked(world, fight::Rank::Champion, None);
    world.write_message(hit(wolf, common));
    world.write_message(hit(wolf, fought));
    app.update();
    assert_eq!(level_and_health(&app, striking).0, 13);
    assert_eq!(level_and_health(&app, struck).0, 13);
    for creature in [common, fought] {
        assert_eq!(level_and_health(&app, creature), (1, (3, 10)));
    }
}

#[test]
fn a_first_fight_makes_the_worn_items_again_at_the_new_level() {
    // docs/re/fight.md, "Bosses and champions": its worn items made again at the new level. A
    // template of the scale 100 whose physical resistance is always its `p`, `⌊100·f/100 +
    // 0.5⌋` of the level's `f = 25 + 2.5·L`: 28 at 1, 58 at 13.
    const ARMOUR: u32 = 900;
    let mut words = vec![0; 53];
    words[0] = ARMOUR;
    words[5] = 1;
    words[6] = 100;
    words[20] = 100;
    let modifiers = [opensacred_data::tables::WeaponModifier {
        words,
        entries: Vec::new(),
    }];
    let mut app = first_fights(11, None);
    app.world_mut().resource_mut::<Npcs>().items = fight::Templates::new(&modifiers, &[]);
    let world = app.world_mut();
    let hero = world
        .spawn((
            hero::Body::standing(),
            fight::Holding(fight::Holds::default()),
        ))
        .id();
    let champion = ranked(world, fight::Rank::Champion, Some(false));
    let made = fight::Templates::new(&modifiers, &[]).make(
        ARMOUR,
        1,
        (fight::Rules::default().difficulty(), 0),
        &mut spawning::Rng::of(0, 0, 0),
    );
    assert_eq!(made.map(|values| values.resistance[0]), Some(28.0));
    world.get_mut::<Arms>(champion).unwrap().worn = vec![(ARMOUR, 0, made)];
    world.write_message(hit(hero, champion));
    app.update();
    let world = app.world();
    assert_eq!(level_and_health(&app, champion).0, 13);
    let worn = &world.get::<Arms>(champion).unwrap().worn;
    assert_eq!(worn[0].2.map(|values| values.resistance[0]), Some(58.0));
}

#[test]
fn an_archers_decision_at_range_levels_it_by_the_hero_before_its_shot_at_a_creature() {
    // docs/re/fight.md, "Bosses and champions": the state 8 levels a boss or a champion at its
    // decision by the local hero whatever its target; its shot's hit levels it then no more.
    let mut app = first_fights(11, None);
    let world = app.world_mut();
    let hero = world
        .spawn((
            hero::Body::standing(),
            fight::Holding(fight::Holds::default()),
        ))
        .id();
    let wolf = world
        .spawn(fight::Health {
            current: 50,
            most: 50,
            level: 25,
        })
        .id();
    let archer = ranked(world, fight::Rank::Champion, Some(false));
    world.write_message(fight::DecidesAtRange {
        creature: archer,
        hero,
    });
    app.update();
    assert_eq!(level_and_health(&app, archer).0, 13);
    app.world_mut().write_message(hit(archer, wolf));
    app.update();
    assert_eq!(level_and_health(&app, archer).0, 13);
}

#[test]
fn a_boss_is_held_within_its_sectors_highest_level_unless_big() {
    // docs/re/fight.md, "Bosses and champions": at most `LevelKap` (0) plus the sector's highest
    // (30) plus `LevelUpBoss` (2), unless its type is big.
    let mut app = first_fights(40, None);
    let world = app.world_mut();
    let hero = world.spawn(hero::Body::standing()).id();
    let held = ranked(world, fight::Rank::Boss, Some(false));
    let big = ranked(world, fight::Rank::Boss, Some(true));
    world.write_message(hit(hero, held));
    world.write_message(hit(big, hero));
    app.update();
    assert_eq!(level_and_health(&app, held).0, 32);
    assert_eq!(level_and_health(&app, big).0, 42);
}

#[test]
fn the_survival_counter_raises_the_level_of_a_first_fight_against_the_hero_alone() {
    // docs/re/fight.md, "Bosses and champions": the difficulty's scaling of the levels with the
    // survival counter where the opponent is a player, else none.
    let survived = 3.0 * 3_600.0;
    let mut app = first_fights(11, Some(survived));
    let world = app.world_mut();
    let hero = world.spawn(hero::Body::standing()).id();
    let bear = world
        .spawn(fight::Health {
            current: 50,
            most: 50,
            level: 11,
        })
        .id();
    let by_hero = ranked(world, fight::Rank::Champion, Some(false));
    let by_bear = ranked(world, fight::Rank::Champion, Some(false));
    world.write_message(hit(hero, by_hero));
    world.write_message(hit(bear, by_bear));
    app.update();
    let values = spawning::SpawnValues {
        density: 0,
        lowest: 1,
        highest: 30,
    };
    let raised = fight::Rank::Champion.level(
        1,
        (11, drops::Survival::of(survived).time(None)),
        &values,
        false,
        &fight::Rules::default(),
    );
    assert!(raised > 13, "{raised}");
    assert_eq!(level_and_health(&app, by_hero).0, raised);
    assert_eq!(level_and_health(&app, by_bear).0, 13);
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

#[test]
fn a_ridden_horses_kill_goes_to_the_horse_at_its_level_and_to_its_rider_the_same() {
    let mut app = earning();
    let world = app.world_mut();
    let hero = world.spawn(hero::Body::standing()).id();
    let horse = horse_of_30(world);
    world
        .entity_mut(horse)
        .insert(crate::riding::Ridden::by(hero, None));
    world.write_message(kill_by(horse));
    app.update();
    let earned = u64::from(fight::experience_with(
        [100, 10],
        1,
        30,
        &bare_npcs().fight,
        (0.0, 0.0),
        fight::Rank::Common,
    ));
    let world = app.world();
    assert_eq!(
        world.get::<fight::Points>(horse).unwrap().0,
        fight::level_start(30) + earned
    );
    assert_eq!(world.resource::<fight::Experience>().points, earned);
}

#[test]
fn a_heros_kill_gives_its_killer_its_fixed_amount_as_it_is() {
    let mut app = earning();
    let world = app.world_mut();
    let killer = horse_of_30(world);
    world.write_message(fight::Kill {
        fixed: Some(1_466),
        ..kill_by(killer)
    });
    app.update();
    assert_eq!(
        app.world().get::<fight::Points>(killer).unwrap().0,
        fight::level_start(30) + 1_466
    );
}

#[test]
fn a_riders_kill_goes_to_its_mount_the_same() {
    let mut app = earning();
    let world = app.world_mut();
    let horse = horse_of_30(world);
    let rider = ranked(world, fight::Rank::Common, None);
    world.entity_mut(rider).insert(crate::riding::Seat::Riding {
        horse,
        speeds: [1.0; 2],
        offset: Vec3::ZERO,
    });
    world.write_message(kill_by(rider));
    app.update();
    let earned = u64::from(fight::experience_with(
        [100, 10],
        1,
        1,
        &bare_npcs().fight,
        (0.0, 0.0),
        fight::Rank::Common,
    ));
    let world = app.world();
    assert_eq!(world.get::<fight::Points>(rider).unwrap().0, 5 + earned);
    assert_eq!(
        world.get::<fight::Points>(horse).unwrap().0,
        fight::level_start(30) + earned
    );
    // No hero rides: the hero takes nothing.
    assert_eq!(world.resource::<fight::Experience>().points, 0);
}

#[test]
fn a_shot_of_bolts_plays_at_its_bolts_rate_by_its_chained_attack_speed() {
    use opensacred_rules::arts::Bolt;
    let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
    // The BFG's 1.5 times the attack speed 1.4 times the chain: 2.73 at 1.3, 2.1 at 1.0.
    assert!(near(clip_rate(1.4, 1.3, 1.0, Some(Bolt::Bfg)), 2.73));
    assert!(near(clip_rate(1.4, 1.0, 1.0, Some(Bolt::Bfg)), 2.1));
    // The railgun's at 1.0 whatever its chain; an arrow's at the attack speed, chain and share.
    assert!(near(clip_rate(1.4, 1.3, 1.0, Some(Bolt::Railgun)), 1.0));
    assert!(near(clip_rate(1.4, 1.3, 0.5, None), 0.91));
}

#[test]
fn a_right_hand_holds_a_weapon_by_its_own_socket_but_the_ogres_and_the_guards_by_theirs() {
    // A weapon by its holder's own socket, an ogres' weapon by the hand, as a Fetzer holds them.
    assert_eq!(
        right_bone(1824, Some(WEAPON), false, Some(202)),
        Some(RightBone::Own)
    );
    assert_eq!(
        right_bone(1800, Some(WEAPON), true, Some(202)),
        Some(RightBone::Hand)
    );
    // The princes' guards' weapons by its own socket whatever it has, but on the creature 207.
    assert_eq!(
        right_bone(3651, Some(WEAPON), false, Some(187)),
        Some(RightBone::Forced)
    );
    assert_eq!(
        right_bone(3657, Some(WEAPON), false, None),
        Some(RightBone::Forced)
    );
    assert_eq!(
        right_bone(3655, Some(WEAPON), false, Some(GUARDS_BY_HAND)),
        Some(RightBone::Own)
    );
    // An instrument by the hand; an item of another category not at all.
    assert_eq!(right_bone(0, None, false, Some(82)), Some(RightBone::Hand));
    assert_eq!(
        right_bone(5110, Some(HELD), false, None),
        Some(RightBone::Hand)
    );
    assert_eq!(right_bone(42, Some(8), false, None), None);
    // The bones of each.
    let right = |bone| bones(Hand::Right, Mount::Hand, bone);
    assert_eq!(
        right(Some(RightBone::Hand)),
        Some(("Bone_weapon_01", None, "Bip01 R Hand"))
    );
    assert_eq!(
        right(Some(RightBone::Own)),
        Some(("Bone_weapon_01", Some("Bone_weapon_01"), "Bip01 R Hand"))
    );
    assert_eq!(
        right(Some(RightBone::Forced)),
        Some(("Bone_weapon_01", Some("Bone_weapon_01"), ROOT_BONE))
    );
    assert_eq!(right(None), None);
    // The forearm, the left hand and the back know no such rule.
    assert_eq!(
        bones(Hand::Right, Mount::Forearm, None),
        Some(("Bone_weapon_01", None, "Bip01 R Forearm"))
    );
    assert!(bones(Hand::Left, Mount::Hand, None).is_some());
    assert!(bones(Hand::Left, Mount::Back, None).is_some());
}

#[test]
fn a_standing_actions_clip_starts_and_ends_at_the_worlds_ticks_alone() {
    // The emerging clip, a script's `PlayAnim`, a parry and a fidget, in the standing action's
    // sub-states `0x65` and `0x66`; a creature's art's clip in any frame.
    let mut tick = WorldTick::default();
    let emerging = ScriptClip::emerging();
    let standing = [
        ScriptClip::emerging(),
        ScriptClip::played(150, 2),
        ScriptClip::parry(53),
        ScriptClip::fidget(80),
    ];
    let art = ScriptClip::art(84, false, None);
    assert!(standing.iter().all(|clip| !clip.turns(&tick)) && art.turns(&tick));
    tick.seconds = Some(0.1);
    assert!(standing.iter().all(|clip| clip.turns(&tick)) && art.turns(&tick));
    // A save keeps it to the ticks; an older save's clip has none.
    let moment = crate::doings::Moment::default();
    let saved = crate::doings::Saves::saved(&emerging, &moment).expect("its saved form");
    let again = <ScriptClip as crate::doings::Saves>::again(saved, &moment);
    assert!(again.is_some_and(|clip| clip.ticks));
    let older: SavedScriptClip = ron::from_str(
        "(slot: 154, loops: 1, acts_at: None, rate: Some(1.0), parry: false, hits: None, \
         half: false, passed: 0)",
    )
    .expect("an older save's clip");
    assert!(!older.ticks);
}

/// A risen undead's lying pose, held at its dying clip's end, fades into its standing clip over
/// [`RISE_FADE`] through its transitions, and then stops (`0x541E8D`, #4411).
#[test]
fn a_risen_undeads_lying_pose_fades_into_its_stance_over_a_fifth_of_a_second() {
    use bevy::animation::transition::{advance_transitions, expire_completed_transitions};
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::World;
    let (stance, lying) = (AnimationNodeIndex::new(1), AnimationNodeIndex::new(2));
    let mut world = World::new();
    world.insert_resource(Time::<()>::default());
    let mut player = AnimationPlayer::default();
    let transitions = rise_from(&mut player, (lying, 1.5), stance, 1.25);
    assert_eq!(transitions.get_main_animation(), Some(stance));
    let held = player.animation(lying);
    assert_eq!(
        held.map(|held| (held.seek_time(), held.is_paused(), held.is_finished())),
        Some((1.5, false, false)),
        "at its end, to play on past it"
    );
    assert_eq!(
        player.animation(stance).map(ActiveAnimation::speed),
        Some(1.25)
    );
    let player = world.spawn((player, transitions)).id();
    let weights = |world: &World| {
        let player = world.get::<AnimationPlayer>(player);
        let weight = |node| {
            player
                .and_then(|player| player.animation(node))
                .map(ActiveAnimation::weight)
        };
        (weight(lying), weight(stance))
    };
    let step = |world: &mut World, ms| {
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(ms));
        world.run_system_once(advance_transitions).ok();
        world.run_system_once(expire_completed_transitions).ok();
    };
    step(&mut world, 50);
    let (Some(lay), Some(stand)) = weights(&world) else {
        panic!("both clips play");
    };
    assert!(
        (lay - 0.75).abs() < 1e-4 && (stand - 0.25).abs() < 1e-4,
        "{lay} {stand}"
    );
    step(&mut world, 100);
    step(&mut world, 60);
    assert_eq!(weights(&world), (None, Some(1.0)));
}

/// A rider that a door gets off its horse stands at its dismount's point by the horse, turned
/// across it, and plays its dismount once at its own rate (`0x59A3E0`, `0x551E40`, #4405).
#[test]
fn a_rider_that_a_door_gets_off_stands_at_its_dismounts_point_and_plays_it() {
    let horse = Transform::from_xyz(100.0, 3.0, 200.0);
    let spot = dismount_spot(&horse, 256, "models/6651-blackrider.glb");
    assert!((spot.translation - Vec3::new(95.0, 3.0, 200.0)).length() < 1e-4);
    assert!((spot.rotation * Vec3::X - hero::facing(Vec3::Z) * Vec3::X).length() < 1e-4);
    // Turned by the horse's heading, the point turns with it.
    let turned = Transform::from_xyz(0.0, 0.0, 0.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2));
    let spot = dismount_spot(&turned, 256, "models/6651-blackrider.glb");
    let facing = turned.rotation * Vec3::X;
    assert!((spot.translation - facing * -5.0).length() < 1e-4);
    let clip = ScriptClip::dismount();
    assert_eq!(clip.slot, opensacred_rules::horses::DISMOUNT);
    assert_eq!((clip.loops, clip.rate), (1, Some(1.0)));
}
