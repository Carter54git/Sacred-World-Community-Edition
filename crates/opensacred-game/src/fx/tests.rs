use super::*;
use crate::statics::tests::{ORDER, shader_constant};

/// An app for the tests of the looks' systems, run by `run_system_once`: the asset server with no
/// assets read, the meshes and the effects' materials, the orders' anchors with no camera, so
/// that every order is `None` and each quad stays where its look laid it, and a clock.
pub(crate) fn looks_app() -> App {
    let mut app = App::new();
    app.add_plugins(bevy::asset::AssetPlugin::default())
        .init_asset::<Mesh>()
        .init_asset::<Effect>()
        .init_asset::<bevy::render::storage::ShaderBuffer>()
        .init_resource::<crate::models::Anchors>()
        .init_resource::<Time>();
    app
}

/// Runs the clock of `world` on by `seconds`, a frame's time.
pub(crate) fn tick(world: &mut World, seconds: f32) {
    world
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(seconds));
}

/// A quad of a look's mesh: its four corners and their colours.
pub(crate) type Drawn = ([Vec3; 4], [[f32; 4]; 4]);

/// The quads of `mesh` in `world` ([`mesh_quads`]); none where it is not there.
pub(crate) fn quads_of(world: &World, mesh: &Handle<Mesh>) -> Vec<Drawn> {
    world
        .resource::<Assets<Mesh>>()
        .get(mesh)
        .map_or_else(Vec::new, mesh_quads)
}

/// The quads of `mesh`, each its four corners and their colours in the order its look pushed
/// them; none for a mesh that its look left empty ([`Quads::into_mesh`]).
pub(crate) fn mesh_quads(mesh: &Mesh) -> Vec<Drawn> {
    use bevy::mesh::VertexAttributeValues;
    let (
        Some(VertexAttributeValues::Float32x3(positions)),
        Some(VertexAttributeValues::Float32x4(colours)),
    ) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_COLOR),
    )
    else {
        return Vec::new();
    };
    let quads: Vec<Drawn> = positions
        .as_chunks::<4>()
        .0
        .iter()
        .zip(colours.as_chunks::<4>().0)
        .map(|(corners, colours)| (corners.map(Vec3::from_array), *colours))
        .collect();
    // An empty mesh keeps one quad of no size and no colour.
    match quads.as_slice() {
        [(corners, colours)]
            if corners.iter().all(|&corner| corner == corners[0])
                && colours.iter().all(|&colour| colour == [0.0; 4]) =>
        {
            Vec::new()
        }
        _ => quads,
    }
}

/// The centre of a quad of [`quads_of`], the mean of its corners.
pub(crate) fn centre(corners: &[Vec3; 4]) -> Vec3 {
    corners.iter().sum::<Vec3>() * 0.25
}

#[test]
fn a_growing_angle_turns_a_facing_quad_clockwise_on_the_screen() {
    // Turned a quarter, its `x` points to the screen's foot, and its corner of the texture's
    // bottom right (`r − u`) lies at the screen's bottom left, as `0x653790` turns it.
    let mut quads = Quads::default();
    quads.push(
        Vec3::ZERO,
        1.0,
        std::f32::consts::FRAC_PI_2,
        (Vec2::ZERO, 1.0),
        [1.0; 4],
    );
    let corner = Vec3::from_array(quads.positions[1]);
    assert!(
        corner.distance(-(iso::up() + iso::right())) < 1e-4,
        "{corner}"
    );
    // Unturned, that corner lies at the bottom right.
    let mut quads = Quads::default();
    quads.push(Vec3::ZERO, 1.0, 0.0, (Vec2::ZERO, 1.0), [1.0; 4]);
    let corner = Vec3::from_array(quads.positions[1]);
    assert!(corner.distance(iso::right() - iso::up()) < 1e-4, "{corner}");
}

#[test]
fn a_loads_first_frame_runs_the_fixed_systems_on_for_six_seconds_first() {
    let own: Vec<(f32, bool)> = Preroll(false).steps(0.02).collect();
    assert_eq!(own, [(0.02, true)]);
    let steps: Vec<(f32, bool)> = Preroll(true).steps(0.02).collect();
    assert_eq!(steps.last(), Some(&(0.02, true)));
    let before: Vec<f32> = steps[..steps.len() - 1]
        .iter()
        .map(|&(dt, own)| {
            assert!(!own);
            dt
        })
        .collect();
    assert!((before.iter().sum::<f32>() - 6.0).abs() < 1e-3);
    let mut world = World::new();
    world.insert_resource(Preroll(true));
    bevy::ecs::system::RunSystemOnce::run_system_once(&mut world, end_preroll).unwrap();
    assert!(!world.resource::<Preroll>().0);
}

#[test]
fn a_fires_flames_and_smoke_go_into_one_mesh_in_their_slots_order() {
    let flame = |layer: u8, life: f32| Particle {
        place: [0.0; 3],
        velocity: [0.0; 3],
        buoyancy: 0.0,
        size: 4.0,
        life,
        angle: 0.0,
        spin: 0.0,
        layer,
        frame: 0,
        colour: [1.0; 3],
    };
    let Some(fire) = fire(10) else {
        panic!("the fire 10 is made");
    };
    // The fires' flames added, their smoke laid over: one mesh.
    assert!(mixes(&fire));
    assert!(!mixes(&Fire {
        blends: vec![Blend::Over],
        layers: fire.layers[..1].to_vec(),
        ..fire.clone()
    }));
    assert!(!mixes(&Fire {
        blends: vec![Blend::Whole, Blend::Over],
        ..fire.clone()
    }));
    let mut system = System::new(3);
    system.particles = vec![flame(1, 200.0), flame(0, 200.0), flame(1, 100.0)];
    let quads = mixed_quads(&fire, &system);
    // Four corners a particle, in the slots' order: the smoke laid by its alpha, the flame's
    // alpha negative as an added one's.
    let alphas: Vec<f32> = quads.colours.iter().step_by(4).map(|c| c[3]).collect();
    assert_eq!(alphas.len(), 3);
    assert!(
        alphas[0] > 0.0 && alphas[1] < 0.0 && alphas[2] > 0.0,
        "{alphas:?}"
    );
    assert_eq!(alphas[1], -fire.ramps[0].at(200.0)[3]);
    assert_eq!(drawn_quads(&fire, &system, 1).len(), 1);
    // Two meshes take a layer each.
    let apart = drawn_quads(&fire, &system, 2);
    assert_eq!(
        apart.iter().map(|q| q.colours.len()).collect::<Vec<_>>(),
        [4, 8]
    );
}

/// The targets that a small fire at the world's origin of the caster `caster` of the world
/// `world`, its object at `object` where that is not its place, strikes at its first second.
fn struck_by(world: &mut World, caster: Option<Entity>, object: Option<Vec2>) -> Vec<Entity> {
    world.spawn((
        StepFire {
            fire: Arc::new(small_fire()),
            system: System::new(1),
            dice: Rng::of(1, 2, 3),
            meshes: Vec::new(),
            ground: None,
            top_detail: false,
            level: None,
            caster,
            object,
            cooldown: 0.0,
        },
        Transform::default(),
    ));
    world.run_system_cached(scorch).unwrap();
    let mut hits = world.resource_mut::<Messages<crate::fight::Hit>>();
    let mut struck: Vec<Entity> = hits.drain().map(|hit| hit.target).collect();
    struck.sort();
    struck
}

#[test]
fn a_creatures_small_fire_strikes_those_hostile_to_it() {
    let combat = crate::fight::Combat(opensacred_rules::fight::Combat {
        attack: 100.0,
        defence: 10.0,
        damage: [[10.0, 20.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes: [100.0; 6],
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 100.0,
        defence_base: 10.0,
    });
    let health = crate::fight::Health {
        current: 50,
        most: 50,
        level: 1,
    };
    let mut world = World::new();
    world.init_resource::<Time>();
    world.init_resource::<Messages<crate::fight::Hit>>();
    let creature = |world: &mut World, kind: u32, x: f32| {
        let mind = crate::ai::Mind::new(
            Vec3::ZERO,
            opensacred_rules::ways::HOSTILE,
            (false, true),
            None,
            [70.0, 180.0],
            (kind, 1),
        );
        world
            .spawn((
                Transform::from_xyz(x, 0.0, 0.0),
                health,
                mind,
                combat,
                crate::crowd::InTheWay::of(0, 0, None),
            ))
            .id()
    };
    // A Big Demon, a goblin beside it and the hero, all within the fire's reach.
    let demon = creature(&mut world, 53, 0.0);
    let goblin = creature(&mut world, 76, 10.0);
    let hero = world
        .spawn((
            Transform::from_xyz(-10.0, 0.0, 0.0),
            crate::hero::Body::standing(),
            health,
            combat,
        ))
        .id();
    // The demon's strikes the hero alone, its fellow and itself spared; the hero's the goblin
    // and the demon, never the hero; a fire of no caster strikes nothing.
    assert_eq!(struck_by(&mut world, Some(demon), None), vec![hero]);
    let mut foes = vec![demon, goblin];
    foes.sort();
    assert_eq!(struck_by(&mut world, Some(hero), None), foes);
    assert!(struck_by(&mut world, None, None).is_empty());
    // A step's fire strikes about its object, its walker's place, not about its own: one whose
    // object stands far off strikes none of them (docs/re/effects.md, "The steps' small fire (878, `cParticleSystem_smallfire`)").
    assert!(struck_by(&mut world, Some(hero), Some(Vec2::new(1_000.0, 0.0))).is_empty());
}

#[test]
fn a_small_fire_goes_out_as_its_casters_body_goes_its_cooldown_running_or_not() {
    // `0x5AB4ED`–`0x5AB508`: at each gathering, a caster's stamp that differs ends the system.
    let mut world = World::new();
    world.init_resource::<Time>();
    world.init_resource::<Messages<crate::fight::Hit>>();
    let demon = world
        .spawn(crate::ai::Mind::new(
            Vec3::ZERO,
            opensacred_rules::ways::HOSTILE,
            (false, true),
            None,
            [70.0, 180.0],
            (53, 1),
        ))
        .id();
    let hero = world.spawn(crate::hero::Body::standing()).id();
    let fire = |world: &mut World, caster| {
        world
            .spawn((
                StepFire {
                    fire: Arc::new(small_fire()),
                    system: System::new(1),
                    dice: Rng::of(1, 2, 3),
                    meshes: Vec::new(),
                    ground: None,
                    top_detail: false,
                    level: None,
                    caster: Some(caster),
                    object: None,
                    cooldown: 0.5,
                },
                Transform::default(),
            ))
            .id()
    };
    let demons = fire(&mut world, demon);
    let heros = fire(&mut world, hero);
    world.run_system_cached(scorch).unwrap();
    assert!(world.get_entity(demons).is_ok() && world.get_entity(heros).is_ok());
    world.despawn(demon);
    world.run_system_cached(scorch).unwrap();
    assert!(
        world.get_entity(demons).is_err(),
        "it went out with the demon's body"
    );
    assert!(world.get_entity(heros).is_ok());
}

#[test]
fn a_demons_small_fire_burns_where_it_is_asked_and_strikes_nothing() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .add_message::<crate::sound::HeroStep>()
        .add_message::<SmallFire>()
        .insert_resource(StepFires {
            fire: Arc::new(small_fire()),
            breath: Arc::new(breath_small_fire()),
            layers: Vec::new(),
            ground: Some(Handle::default()),
        })
        .add_systems(Update, kindle);
    let at = Vec3::new(100.0, 0.0, 200.0);
    let object = Vec3::new(90.0, 0.0, 200.0);
    app.world_mut().write_message(SmallFire {
        at,
        object: Some(object),
        level: None,
        caster: None,
        breath: false,
    });
    app.update();
    let mut fires = app.world_mut().query::<(&StepFire, &Transform)>();
    let (fire, place) = fires.single(app.world()).unwrap();
    // It burns at its point, its object where it was asked.
    assert_eq!(place.translation, at);
    assert_eq!(fire.object, Some(object.xz()));
    assert!(fire.caster.is_none() && fire.level.is_none());
    assert_eq!(fire.fire.light, small_fire().light);
    assert!(fire.ground.is_some());
    // No hero, no steps' fire.
    app.world_mut().write_message(crate::sound::HeroStep {
        at: Vec3::ZERO,
        point: Vec3::ZERO,
    });
    app.update();
    assert_eq!(fires.iter(app.world()).count(), 1);
    // A breath's bounce's of the variant 1, its light 100 (#3301).
    app.world_mut().write_message(SmallFire {
        at: Vec3::ZERO,
        object: None,
        level: None,
        caster: None,
        breath: true,
    });
    app.update();
    let mut lights = app
        .world_mut()
        .query::<(&StepFire, &daynight::Light, &Transform)>();
    let (bounce, light, _) = lights
        .iter(app.world())
        .find(|(.., place)| place.translation == Vec3::ZERO)
        .unwrap();
    assert_eq!(bounce.fire.light, 100.0);
    assert_eq!(light.0, 100.0);
    // With no burnt ground under it (#4221).
    assert!(bounce.ground.is_none());
}

#[test]
fn the_fires_loop_by_their_types_the_magic_fire_too() {
    assert_eq!(crackle_volume(4), Some(0.3));
    assert_eq!(crackle_volume(11), Some(0.4));
    assert_eq!(crackle_volume(13), Some(0.4));
    assert_eq!(crackle_volume(12), Some(0.6));
    assert_eq!(crackle_volume(0), None);
}

#[test]
fn the_order_of_drawing_is_the_shaders() {
    assert_eq!(ACROSS, shader_constant(ORDER, "ACROSS"));
    assert_eq!(CHAIN, shader_constant(ORDER, "CHAIN"));
    assert_eq!(
        SQUEEZE,
        shader_constant(include_str!("../models.wesl"), "SQUEEZE")
    );
    assert_eq!(
        ON_FLOOR_SQUEEZE,
        shader_constant(include_str!("../models.wesl"), "ON_FLOOR_SQUEEZE")
    );
}

#[test]
fn a_system_on_a_floor_lies_no_further_back_than_its_plane() {
    let back = -iso::forward();
    let looked = iso::ground(10.0, 10.0);
    // A bearer on a floor 120 units high, at its cell's centre; what stands on the floor
    // lies 40 units behind the ground point under the plane's point.
    let anchor = iso::ground(12.5, 12.5).extend(crate::models::PLACE);
    let root = anchor.xyz() + Vec3::Y * 120.0;
    let mut order = InOrder::of(anchor, 0.0, root, looked, BODY);
    let ground = order;
    order.floor = Some(OnFloor::new(
        Vec4::new(120.0, 40.0, 0.0, 1.0),
        anchor,
        root,
        looked,
        BODY,
    ));
    // A flame on the floor 60 units in front of it, where the plane lies nearer than its
    // place, brought far nearer the camera than either depth.
    let flame = Vec3::new(back.x, 0.0, back.z).normalize() * 60.0 + back * 500.0;
    let laid = root + order.no_nearer(flame, root);
    let on_ground = root + ground.no_nearer(flame, root);
    // Along its line of sight, where it showed.
    let moved = laid - (root + flame);
    assert!(moved.cross(back).length() < 1e-2, "{moved}");
    // At the floor's depth where it shows, the shader's `on_floor`: nearer than its
    // place's on the ground, which the floor's plane would hide.
    let plane = laid + back * ((120.0 - laid.y) / back.y);
    let under = Vec3::new(plane.x, 0.0, plane.z) - back * 40.0;
    let own = (root - anchor.xyz()).with_y(0.0).dot(back);
    let expected = (under - looked).dot(back)
        + ACROSS * (under - looked).dot(iso::right())
        + ON_FLOOR_SQUEEZE * (own - BODY);
    assert!(((laid - looked).dot(back) - expected).abs() < 1e-2);
    assert!((laid - looked).dot(back) > (on_ground - looked).dot(back));
}

#[test]
fn a_system_in_order_shows_where_it_did_just_behind_its_bearers_model() {
    let back = -iso::forward();
    // `order.wesl`'s order beyond the point looked at, in world units toward the camera: of a
    // place `anchor` and a part `own` of its own depth, as a model's vertex takes it, or of a
    // point of the world at its true depth.
    let looked = iso::ground(10.0, 10.0);
    let in_order = |anchor: Vec4, own: f32| {
        let place = Vec3::new(anchor.x, 0.0, anchor.z);
        (place - looked).dot(back)
            + ACROSS * (place - looked).dot(iso::right())
            + CHAIN * anchor.w
            + SQUEEZE * own
    };
    let true_depth = |point: Vec3| (point - looked).dot(back);
    // A bearer standing off its cell's centre, a little toward the camera, its anchor its
    // cell's centre at the cell's height 12; near the world's origin, where a point's
    // rounding is a thousandth of a unit and less.
    let root = iso::ground(22.7, 13.6) + Vec3::Y * 12.0;
    let anchor = iso::ground(22.5, 13.5)
        .with_y(12.0)
        .extend(crate::models::PLACE);
    let order = InOrder::of(anchor, 0.0, root, looked, BODY);
    // Flames about it, up to its head, laid out about a mesh's origin at its root.
    let mut quads = Quads::default();
    for (x, y, z) in [(-20.0, 0.0, 5.0), (15.0, 60.0, -10.0), (0.0, 110.0, 25.0)] {
        quads.push(Vec3::new(x, y, z), 8.0, 0.3, (Vec2::ZERO, 1.0), [1.0; 4]);
    }
    let before: Vec<Vec3> = quads.positions.iter().copied().map(Vec3::from).collect();
    quads.in_order(Some(order), root);
    // The model's texels, from 15 units behind its root to its head before it.
    let own = |point: Vec3| (point - anchor.xyz()).dot(back);
    let nearest_behind = in_order(anchor, own(root - back * 15.0));
    for (was, &now) in before.iter().zip(&quads.positions) {
        let (was, now) = (root + *was, root + Vec3::from(now));
        // Where it shows on screen, it shows still.
        assert!((now - was).dot(iso::right()).abs() < 1e-3, "{was} {now}");
        assert!((now - was).dot(iso::up()).abs() < 1e-3, "{was} {now}");
        // At its system's depth: just behind the back of the bearer's body, a few hundredths
        // of a unit, and not a tenth of a unit further.
        let depth = true_depth(now);
        assert!(
            (depth - in_order(anchor, own(root) - BODY)).abs() < 0.02,
            "{depth}"
        );
        assert!(depth < nearest_behind && depth > nearest_behind - 0.1);
    }
    // A model a row of cells further back, drawn before the bearer, lies behind the system;
    // one a row nearer, drawn after it, in front of it.
    let row = iso::CELL * Vec3::X.dot(back);
    let farther = in_order(anchor - Vec4::new(iso::CELL, 0.0, 0.0, 0.0), 40.0);
    let nearer = in_order(anchor + Vec4::new(iso::CELL, 0.0, 0.0, 0.0), -40.0);
    let system = true_depth(root + Vec3::from(quads.positions[0]));
    assert!(row > 1.0 && farther < system && system < nearer);
    // A part of the system far behind its place, a ring's on the ground rows back, keeps its
    // own depth, which a creature drawn before it in front of it hides (#2188).
    let mut ring = Quads::default();
    ring.push(-back * 100.0, 8.0, 0.0, (Vec2::ZERO, 1.0), [1.0; 4]);
    let was = ring.positions.clone();
    ring.in_order(Some(order), root);
    assert_eq!(ring.positions, was);
}

#[test]
fn a_quad_of_list_4_comes_ahead_where_it_shows() {
    use crate::statics::LIST_4_FORWARD;
    let mut quads = Quads::default();
    quads.push(
        Vec3::new(5.0, 80.0, -3.0),
        8.0,
        0.3,
        (Vec2::ZERO, 1.0),
        [1.0; 4],
    );
    let before = quads.positions.clone();
    quads.ahead(LIST_4_FORWARD);
    for (was, now) in before.iter().zip(&quads.positions) {
        let (was, now) = (Vec3::from(*was), Vec3::from(*now));
        // Where it shows on screen, it shows still, that much nearer the camera.
        assert!((now - was).dot(iso::right()).abs() < 1e-3, "{was} {now}");
        assert!((now - was).dot(iso::up()).abs() < 1e-3, "{was} {now}");
        assert!(((now - was).dot(-iso::forward()) - LIST_4_FORWARD).abs() < 1e-2);
    }
}

#[test]
fn a_mark_of_list_0_lies_among_its_sprites_under_the_other_lists() {
    use crate::statics::{LIST_0_BACK, LIST_1_BACK, LIST_2_BACK};
    let back = -iso::forward();
    let looked = iso::ground(10.0, 10.0);
    // `order.wesl`'s order of a sprite of the cell `(cx, cy)`, `behind` units back along the
    // line of sight, at the place `chain` of its cell's chain, as `statics::Spot` lays it.
    let sprite = |cx: f32, cy: f32, behind: f32, chain: f32| {
        let at = iso::ground(cx, cy) + iso::forward() * behind;
        (at - looked).dot(back) + ACROSS * (at - looked).dot(iso::right()) + CHAIN * chain
    };
    let true_depth = |point: Vec3| (point - looked).dot(back);
    // A puddle in the cell (22, 13), off its centre, flat on the ground at height 12.
    let origin = iso::ground(22.3, 13.8) + Vec3::Y * 12.0;
    let (across, depth) = iso::fx_axes();
    let mut quads = Quads::default();
    quads.push_corners(
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| (across * x + depth * y) * 30.0),
        [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
        [1.0; 4],
    );
    let before = quads.positions.clone();
    quads.at_order(Some(InOrder::in_list_0(origin, looked)), origin);
    for (was, now) in before.iter().zip(&quads.positions) {
        let (was, now) = (origin + Vec3::from(*was), origin + Vec3::from(*now));
        // Where it shows on screen, it shows still.
        assert!((now - was).dot(iso::right()).abs() < 1e-3, "{was} {now}");
        assert!((now - was).dot(iso::up()).abs() < 1e-3, "{was} {now}");
        let depth = true_depth(now);
        // In list 0 after its cell's sprites there, before those of the next row.
        assert!(depth > sprite(22.5, 13.5, LIST_0_BACK, 32.0), "{depth}");
        assert!(depth < sprite(23.5, 13.5, LIST_0_BACK, 0.0), "{depth}");
        // Under its cell's shadows of list 1 and underlays of list 2, and under the sprites
        // of list 3 of its cell and of rows behind it.
        assert!(depth < sprite(22.5, 13.5, LIST_1_BACK, 0.0));
        assert!(depth < sprite(22.5, 13.5, LIST_2_BACK, 0.0));
        assert!(depth < sprite(22.5, 13.5, 0.0, 0.0));
        assert!(depth < sprite(20.5, 12.5, 0.0, 0.0));
    }
}

#[test]
fn a_system_drawn_over_its_bearer_lies_just_before_its_models_texels() {
    let back = -iso::forward();
    let looked = iso::ground(10.0, 10.0);
    // `order.wesl`'s order of a model's texel of the place `anchor` and its own depth `own`,
    // and a point's true depth, as above.
    let texel = |anchor: Vec4, own: f32| {
        let place = Vec3::new(anchor.x, 0.0, anchor.z);
        (place - looked).dot(back)
            + ACROSS * (place - looked).dot(iso::right())
            + CHAIN * anchor.w
            + SQUEEZE * own
    };
    let true_depth = |point: Vec3| (point - looked).dot(back);
    // A bearer off its cell's centre, standing 3 units above the cell's height 12.
    let root = iso::ground(22.7, 13.6) + Vec3::Y * 15.0;
    let anchor = iso::ground(22.5, 13.5)
        .with_y(12.0)
        .extend(crate::models::PLACE);
    // `Orders::over`'s order.
    let rise = (root.y - anchor.y) * back.y;
    let order = InOrder::of(anchor, 0.0, root, looked, -rise);
    let own = |point: Vec3| (point - anchor.xyz()).dot(back);
    // Sparks at points of its model before its root, behind it and up at its head.
    for point in [
        back * 10.0 + Vec3::Y * 50.0,
        -back * 12.0 + Vec3::Y * 30.0,
        Vec3::Y * 110.0,
    ] {
        let spark = root + order.drawn(point, root);
        let was = root + point;
        // The same from a mesh whose vertices lie in the world, its origin the world's start.
        assert!(
            (order.drawn(was, Vec3::ZERO) - spark).length() < 1e-2,
            "{spark} {}",
            order.drawn(was, Vec3::ZERO)
        );
        // Where it shows on screen, it shows still.
        assert!(
            (spark - was).dot(iso::right()).abs() < 1e-3,
            "{was} {spark}"
        );
        assert!((spark - was).dot(iso::up()).abs() < 1e-3, "{was} {spark}");
        // At the model's texel there: over the texels behind it, under those before it.
        let depth = true_depth(spark) - texel(anchor, own(was));
        assert!(depth.abs() < 2e-3, "{depth}");
    }
}

#[test]
fn a_system_tested_against_its_cells_creatures_lies_where_their_texels_would() {
    use bevy::ecs::system::RunSystemOnce;

    let back = -iso::forward();
    let looked = iso::ground(10.0, 10.0);
    // `order.wesl`'s order of a model's texel of the place `anchor` and its own depth `own`,
    // and a point's true depth, as above.
    let texel = |anchor: Vec4, own: f32| {
        let place = Vec3::new(anchor.x, 0.0, anchor.z);
        (place - looked).dot(back)
            + ACROSS * (place - looked).dot(iso::right())
            + CHAIN * anchor.w
            + SQUEEZE * own
    };
    let true_depth = |point: Vec3| (point - looked).dot(back);
    let mut world = World::new();
    world.init_resource::<Assets<bevy::render::storage::ShaderBuffer>>();
    world.init_resource::<crate::models::Anchors>();
    world.spawn((
        Camera3d::default(),
        GlobalTransform::from_translation(looked - iso::forward() * iso::DISTANCE),
    ));
    // An object off its cell's centre at the height 12, the world of no heights: a model
    // rooted there takes its cell's centre at that height for its anchor.
    let origin = iso::ground(22.7, 13.6) + Vec3::Y * 12.0;
    let anchor = iso::ground(22.5, 13.5)
        .with_y(12.0)
        .extend(crate::models::PLACE);
    let own = |point: Vec3| (point - anchor.xyz()).dot(back);
    // A column's quads before the object, behind it and up; a flame of the spiral in the
    // cell a row nearer.
    let points = [
        back * 10.0 + Vec3::Y * 50.0,
        -back * 12.0 + Vec3::Y * 30.0,
        Vec3::Y * 110.0,
    ];
    let next = iso::ground(23.5, 13.5)
        .with_y(12.0)
        .extend(crate::models::PLACE);
    let nearer = next.xyz() - origin;
    let quads = move |flame: bool| {
        let mut quads = Quads::default();
        for point in points {
            quads.push(point, 8.0, 0.3, (Vec2::ZERO, 1.0), [1.0; 4]);
        }
        if flame {
            quads.push(
                nearer + Vec3::Y * 20.0,
                8.0,
                0.0,
                (Vec2::ZERO, 1.0),
                [1.0; 4],
            );
        }
        quads
    };
    let was = quads(true).positions;
    let (drawn, flames, before) = world
        .run_system_once(move |orders: Orders| {
            let (mut quads, mut flames) = (quads(false), quads(true));
            quads.in_order(orders.drawn_at(origin), origin);
            flames.in_cells(origin, |centre| orders.drawn_at(centre.with_y(12.0)));
            (quads, flames, orders.before_at(origin))
        })
        .expect("the orders");
    for (index, (was, now)) in was.iter().zip(&flames.positions).enumerate() {
        let (was, now) = (origin + Vec3::from(*was), origin + Vec3::from(*now));
        // Where it shows on screen, it shows still.
        assert!((now - was).dot(iso::right()).abs() < 1e-3, "{was} {now}");
        assert!((now - was).dot(iso::up()).abs() < 1e-3, "{was} {now}");
        // At the depth of a model's texel there in the cell under its quad's centre: under
        // a creature's texels before it, over those behind it.
        let cell = if index < 12 { anchor } else { next };
        let own = (was - cell.xyz()).dot(back);
        assert!((true_depth(now) - texel(cell, own)).abs() < 2e-3, "{index}");
        // The quads of the object's cell laid alike by its order whole.
        if let Some(&laid) = drawn.positions.get(index) {
            assert!((Vec3::from(laid) - Vec3::from(flames.positions[index])).length() < 1e-3);
        }
    }
    // Of no depth test: at one depth before every texel of a model rooted at the object,
    // whose own depth spreads less than 300 units either way, and behind the texels of a
    // model in the cell a row nearer, which the order draws after it.
    let mut strike = quads(false);
    strike.at_order(before, origin);
    let a_row_nearer = texel(next, -40.0);
    for now in &strike.positions {
        let depth = true_depth(origin + Vec3::from(*now));
        assert!((depth - texel(anchor, own(origin) + BEFORE)).abs() < 2e-3);
        assert!(texel(anchor, own(origin) + 300.0) < depth && depth < a_row_nearer);
    }
}

#[test]
fn a_layered_effect_takes_its_layers_order_and_keeps_the_rest() {
    let added = whole_material(Handle::default());
    let rings = layered(added.clone(), crate::blended::Layer::Rings);
    assert_eq!(rings.base.depth_bias, crate::blended::Layer::Rings.bias());
    assert!(rings.extension.layered && rings.extension.whole);
    assert_eq!(rings.base.alpha_mode, added.base.alpha_mode);
    assert!(!added.extension.layered);
}

#[test]
fn a_steps_small_fire_draws_its_flames_and_smoke_at_the_top_detail_alone_the_breaths_at_every_one()
{
    // `0x79F7D0` (docs/re/effects.md, "The steps' small fire (878, `cParticleSystem_smallfire`)",
    // "The draw by the variant"): the variant 2's particles at `DETAILLEVEL` 2 alone, the
    // breath's variant 1's at every detail.
    for (detail, top_detail, drawn) in [
        (0, true, false),
        (1, true, false),
        (2, true, true),
        (0, false, true),
        (1, false, true),
        (2, false, true),
    ] {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Assets<Mesh>>();
        let mut settings = crate::settings::Settings::default();
        settings.graphics.detail = detail;
        world.insert_resource(settings);
        let fire = Arc::new(small_fire());
        let mut system = System::new(1);
        let mut dice = Rng::of(1, 2, 3);
        system.emit(&fire.blocks, &fire.layers, fire.count, &mut dice);
        assert!(!system.particles.is_empty());
        let mesh = world.resource_mut::<Assets<Mesh>>().add(Mesh::new(
            bevy::mesh::PrimitiveTopology::TriangleList,
            bevy::asset::RenderAssetUsages::default(),
        ));
        world.spawn(StepFire {
            fire,
            system,
            dice,
            meshes: vec![mesh.clone()],
            ground: None,
            top_detail,
            level: None,
            caster: None,
            object: None,
            cooldown: 0.0,
        });
        world.run_system_cached(smoulder).unwrap();
        let meshes = world.resource::<Assets<Mesh>>();
        // An empty mesh keeps one degenerate quad, its corners at the origin.
        let laid = meshes
            .get(&mesh)
            .and_then(|mesh| mesh.attribute(Mesh::ATTRIBUTE_POSITION))
            .and_then(|positions| positions.as_float3())
            .is_some_and(|positions| positions.iter().any(|&p| p != [0.0; 3]));
        assert_eq!(laid, drawn, "detail {detail}, top {top_detail}");
    }
}

#[test]
fn a_steps_small_fire_lays_its_burnt_ground_at_every_detail_and_goes_with_it() {
    // `0x79F7D0`
    // (docs/re/effects.md, "The steps' small fire (878, `cParticleSystem_smallfire`)"): the
    // burnt ground of the variant 2 drawn at every detail, its particles at the detail 2 alone;
    // none after the ninth second; the system lives on until its last particle dies.
    let laid = |mesh: &Mesh| {
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|positions| positions.as_float3())
            .is_some_and(|positions| positions.iter().any(|&p| p != [0.0; 3]))
    };
    for detail in [0, 1, 2] {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Assets<Mesh>>();
        let mut settings = crate::settings::Settings::default();
        settings.graphics.detail = detail;
        world.insert_resource(settings);
        let ground = world.resource_mut::<Assets<Mesh>>().add(empty());
        let fire = |clock: f32| {
            let mut system = System::new(1);
            system.clock = clock;
            StepFire {
                fire: Arc::new(small_fire()),
                system,
                dice: Rng::of(1, 2, 3),
                meshes: Vec::new(),
                ground: Some(ground.clone()),
                top_detail: true,
                level: None,
                caster: None,
                object: None,
                cooldown: 0.0,
            }
        };
        // Its emission over, its particles gone, its ground still shrinking at 8.5 s: it stays.
        for clock in [0.0, 8.5] {
            let lit = world.spawn(fire(clock)).id();
            world.run_system_cached(smoulder).unwrap();
            assert!(world.get_entity(lit).is_ok(), "detail {detail}, {clock} s");
            let meshes = world.resource::<Assets<Mesh>>();
            assert!(
                laid(meshes.get(&ground).unwrap()),
                "detail {detail}, {clock} s"
            );
            world.despawn(lit);
        }
        // Past its ground's last frame, at 9.5 s, it goes.
        let out = world.spawn(fire(9.5)).id();
        world.run_system_cached(smoulder).unwrap();
        assert!(world.get_entity(out).is_err(), "detail {detail}");
    }
}

#[test]
fn a_heros_small_fire_strikes_those_within_its_reach_on_its_level_once_a_second() {
    // `0x5AB490`, `0x5AE436`
    // (docs/re/effects.md, "The steps' small fire (878, `cParticleSystem_smallfire`)"): at most
    // once a second, each living creature hostile to the hero within 30 and its size (50 for
    // none) on the fire's level, of `⌊min(0.2·S·m_p, 1000)⌋` and `⌊0.2·min(D·m_f, 1000)⌋`.
    let mut attributes = [0.0; 6];
    attributes[0] = 100.0;
    attributes[2] = 50.0;
    let combat = crate::fight::Combat(opensacred_rules::fight::Combat {
        attack: 100.0,
        defence: 10.0,
        damage: [[10.0, 20.0], [0.0; 2], [0.0; 2], [0.0; 2]],
        resistance: [0.0; 4],
        damping: [0; 4],
        speed: 140.0,
        pace: 130.0,
        multipliers: [1.0; 4],
        resistance_factors: [1.0; 4],
        spells: [1.0; 4],
        cast: opensacred_rules::fight::CAST_SPEED,
        attributes,
        attribute_blue: 0,
        attack_factor: 1.0,
        defence_factor: 1.0,
        attack_base: 100.0,
        defence_base: 10.0,
    });
    let mut world = World::new();
    world.init_resource::<Time>();
    world.init_resource::<Messages<crate::fight::Hit>>();
    let hero = world
        .spawn((
            Transform::from_xyz(0.0, 0.0, -500.0),
            crate::hero::Body::standing(),
            crate::fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
            combat,
        ))
        .id();
    let creature = |world: &mut World,
                    x: f32,
                    size: Option<f32>,
                    (alive, level): (bool, crate::terrain::Level)| {
        let mind = crate::ai::Mind::new(
            Vec3::ZERO,
            opensacred_rules::ways::HOSTILE,
            (false, true),
            None,
            [70.0, 180.0],
            (76, 1),
        );
        let mut creature = world.spawn((
            Transform::from_xyz(x, 0.0, 0.0),
            crate::fight::Health {
                current: if alive { 50 } else { 0 },
                most: 50,
                level: 1,
            },
            mind,
            crate::crowd::InTheWay::of(0, 0, level),
        ));
        if let Some(size) = size {
            creature.insert(crate::arrows::Size(size));
        }
        creature.id()
    };
    let here = (true, None);
    let within = creature(&mut world, 79.0, None, here);
    creature(&mut world, 81.0, None, here);
    let small = creature(&mut world, -39.0, Some(10.0), here);
    creature(&mut world, -41.0, Some(10.0), here);
    creature(&mut world, 0.0, None, (false, None));
    creature(&mut world, 0.0, None, (true, Some((0, 0, 1))));
    world.spawn((
        StepFire {
            fire: Arc::new(small_fire()),
            system: System::new(1),
            dice: Rng::of(1, 2, 3),
            meshes: Vec::new(),
            ground: None,
            top_detail: false,
            level: None,
            caster: Some(hero),
            object: None,
            cooldown: 0.0,
        },
        Transform::default(),
    ));
    let strike = |world: &mut World, seconds: f32| {
        world
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(seconds));
        world.run_system_cached(scorch).unwrap();
        let mut hits = world.resource_mut::<Messages<crate::fight::Hit>>();
        let mut struck: Vec<(Entity, Option<[f32; 4]>)> =
            hits.drain().map(|hit| (hit.target, hit.fixed)).collect();
        struck.sort_by_key(|&(target, _)| target);
        struck
    };
    let damages = Some([20.0, 10.0, 0.0, 0.0]);
    let mut first = vec![(within, damages), (small, damages)];
    first.sort_by_key(|&(target, _)| target);
    assert_eq!(strike(&mut world, 0.0), first);
    // Not again within its second.
    assert!(strike(&mut world, 0.5).is_empty());
    assert!(strike(&mut world, 0.25).is_empty());
    assert_eq!(strike(&mut world, 0.25), first);
}

#[test]
fn crackle_starts_at_most_one_loop_per_fire_across_four_nearest_fires() {
    use std::collections::HashSet;
    let mut app = App::new();
    app.add_plugins((
        bevy::prelude::MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<bevy_kira_audio::AudioSource>()
    .init_asset::<bevy_kira_audio::AudioInstance>()
    .init_resource::<bevy_kira_audio::Audio>()
    .init_resource::<crate::events::Played>()
    .init_resource::<Crackles>()
    .insert_resource(crate::sfx::Listener::default())
    .insert_resource(crate::sfx::Sfx::new(&opensacred_data::sound::Sound {
        samples: vec![FIRE_LOOP],
        profiles: Vec::new(),
        music: Vec::new(),
        names: Vec::new(),
    }));

    app.world_mut()
        .spawn((crate::hero::Body::standing(), GlobalTransform::default()));

    let spawn_fire = |world: &mut World, x: f32| {
        world
            .spawn((
                StepFire {
                    fire: Arc::new(small_fire()),
                    system: System::new(1),
                    dice: Rng::of(1, 2, 3),
                    meshes: Vec::new(),
                    ground: None,
                    top_detail: false,
                    level: None,
                    caster: None,
                    object: None,
                    cooldown: 0.0,
                },
                GlobalTransform::from_xyz(x, 0.0, 0.0),
            ))
            .id()
    };

    // 1 fire within 300 over 5 ticks starts only 1 loop.
    let f1 = spawn_fire(app.world_mut(), 50.0);
    for _ in 0..5 {
        app.world_mut().run_system_cached(crackle).unwrap();
    }
    let loops = &app.world().resource::<Crackles>().0;
    assert_eq!(loops.len(), 1);
    assert_eq!(loops[0].0, f1);

    // 4 more fires (total 5 within 300): at most 4 distinct nearest fires play, excluding farthest.
    let f2 = spawn_fire(app.world_mut(), 20.0);
    let f3 = spawn_fire(app.world_mut(), 40.0);
    let f4 = spawn_fire(app.world_mut(), 80.0);
    let farthest = spawn_fire(app.world_mut(), 200.0);
    for _ in 0..5 {
        app.world_mut().run_system_cached(crackle).unwrap();
    }
    let tracked: Vec<Entity> = app
        .world()
        .resource::<Crackles>()
        .0
        .iter()
        .map(|(fire, ..)| *fire)
        .collect();
    assert_eq!(tracked.len(), 4);
    let unique: HashSet<Entity> = tracked.iter().copied().collect();
    assert_eq!(unique, HashSet::from([f1, f2, f3, f4]));
    assert!(!unique.contains(&farthest));
}

#[test]
fn a_mesh_is_laid_out_near_a_view_alone() {
    let eye = GlobalTransform::from(iso::view_of(Vec3::ZERO));
    let half = 200.0;
    let mut projection = Projection::Orthographic(OrthographicProjection {
        near: 0.5 * iso::DISTANCE,
        far: 1.5 * iso::DISTANCE,
        scaling_mode: bevy::camera::ScalingMode::Fixed {
            width: 2.0 * half,
            height: 2.0 * half,
        },
        ..OrthographicProjection::default_3d()
    });
    projection.update(2.0 * half, 2.0 * half);
    let frustum = projection.compute_frustum(&eye);
    let mut quads = Quads::default();
    quads.push(Vec3::ZERO, 5.0, 0.0, (Vec2::ZERO, 1.0), [1.0; 4]);
    let bounds = quads.bounds();
    let seen = |right: f32| {
        let at = GlobalTransform::from_translation(iso::right() * right);
        near(&frustum, &bounds, &at.affine())
    };
    assert!(seen(0.0));
    // Past the view's side, but within the margin that the camera may move by.
    assert!(seen(half + NEAR_VIEW * 0.9));
    assert!(!seen(half + NEAR_VIEW * 1.2));
    assert!(!seen(-half - NEAR_VIEW * 1.2));
    assert_eq!(Quads::default().bounds(), Aabb::default());
}

#[test]
fn quads_already_in_a_mesh_are_not_laid_again() {
    let mut app = looks_app();
    let handle = app.world_mut().resource_mut::<Assets<Mesh>>().add(empty());
    let one = |x: f32| {
        let mut quads = Quads::default();
        quads.push(Vec3::X * x, 5.0, 0.0, (Vec2::ZERO, 1.0), [1.0; 4]);
        quads
    };
    let mut changes = |quads: Quads| {
        let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
        quads.lay(&mut meshes, &handle);
        app.update();
        app.world_mut()
            .resource_mut::<Messages<AssetEvent<Mesh>>>()
            .drain()
            .filter(|event| matches!(event, AssetEvent::Modified { .. }))
            .count()
    };
    assert_eq!(changes(Quads::default()), 0);
    assert_eq!(changes(one(1.0)), 1);
    assert_eq!(changes(one(1.0)), 0);
    assert_eq!(changes(one(2.0)), 1);
}

#[test]
fn a_texture_is_found_by_its_name_whatever_its_case_the_first_of_a_name() {
    let assets = std::env::temp_dir().join(format!("opensacred-names-{}", std::process::id()));
    let dir = assets.join("textures").join("texture");
    std::fs::create_dir_all(&dir).unwrap();
    for file in [
        "0007-FX_a-b.ktx2",
        "0009-fx_A-B.ktx2",
        "0008-GLOW.x.ktx2",
        "none.ktx2",
    ] {
        std::fs::write(dir.join(file), []).unwrap();
    }
    let found = |name| texture_path(&assets, name);
    let expected = Some("textures/texture/0007-FX_a-b.ktx2".to_owned());
    assert_eq!(found("fx_A-b"), expected);
    assert_eq!(
        found("glow.X").as_deref(),
        Some("textures/texture/0008-GLOW.x.ktx2")
    );
    assert_eq!(found("none"), None);
    std::fs::remove_dir_all(&assets).unwrap();
    assert_eq!(found("fx_a-b"), None);
}

#[test]
fn small_fire_event_on_building_floor_attaches_layered_and_starts_hidden_when_outside() {
    use bevy::asset::AssetApp;

    // docs/re/drawing.md, "Buildings: masks and layers" (`0x62AE90`): `SmallFire` events on a
    // building's floor 1 attach `buildings::Layered` at `object.unwrap_or(at)` and start hidden
    // while the building is `OUTSIDE`.
    let heights = crate::terrain::Heights::built_house();
    let floor1 = heights
        .on_floor((5, 5), 1)
        .expect("built_house has floor 1 at (5, 5)");
    let at = iso::ground(5.5, 5.5);

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .add_message::<crate::sound::HeroStep>()
        .add_message::<SmallFire>()
        .insert_resource(heights)
        .init_resource::<crate::buildings::Buildings>()
        .insert_resource(StepFires {
            fire: Arc::new(small_fire()),
            breath: Arc::new(small_fire()),
            layers: Vec::new(),
            ground: None,
        })
        .add_systems(Update, kindle);

    app.world_mut().write_message(SmallFire {
        at,
        object: None,
        level: Some(floor1),
        caster: None,
        breath: false,
    });
    app.update();

    let mut query = app
        .world_mut()
        .query_filtered::<(&crate::buildings::Layered, &Visibility), With<StepFire>>();
    let (layered, vis) = query.single(app.world()).expect("spawned StepFire");
    assert_eq!(layered.building, Some((4, 4)));
    assert_eq!(layered.layer, 1);
    assert_eq!(*vis, Visibility::Hidden);
}

#[test]
fn step_fires_end_and_burning_fires_do_not_scald_outside_the_active_3_by_3() {
    use std::time::Duration;
    let size = iso::CELL * opensacred_data::world::SIDE as f32;
    let at = |x: f32, y: f32| Vec3::new((x + 0.5) * size, 0.0, (y + 0.5) * size);
    let hero_pos = at(50.0, 50.0);
    let far_pos = at(52.0, 50.0);

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .add_message::<crate::fight::Burn>()
        .add_systems(Update, (crate::sectors::end_idle, scald).chain());
    app.world_mut().spawn((
        Transform::from_translation(hero_pos),
        crate::hero::Body::standing(),
    ));
    let far_step = app
        .world_mut()
        .spawn((
            Transform::from_translation(far_pos),
            StepFire {
                fire: Arc::new(small_fire()),
                system: System::new(4),
                dice: Rng::of(1, 2, 3),
                meshes: Vec::new(),
                ground: None,
                top_detail: false,
                level: None,
                caster: None,
                object: None,
                cooldown: 0.0,
            },
        ))
        .id();
    let near_step = app
        .world_mut()
        .spawn((
            Transform::from_translation(hero_pos),
            StepFire {
                fire: Arc::new(small_fire()),
                system: System::new(4),
                dice: Rng::of(1, 2, 3),
                meshes: Vec::new(),
                ground: None,
                top_detail: false,
                level: None,
                caster: None,
                object: None,
                cooldown: 0.0,
            },
        ))
        .id();
    let far_fire = app
        .world_mut()
        .spawn((
            Transform::from_translation(far_pos),
            GlobalTransform::from_translation(far_pos),
            Burning {
                variant: 5,
                fire: Arc::new(small_fire()),
                system: System::new(4),
                dice: Rng::of(1, 2, 3),
                layers: Vec::new(),
                geyser: None,
                level: None,
                cooldown: 0.0,
                over: false,
            },
        ))
        .id();
    // An off-timer creature standing right on the burning fire outside the 3 × 3.
    app.world_mut().spawn((
        Transform::from_translation(far_pos),
        crate::crowd::InTheWay {
            stands: opensacred_rules::ways::InTheWay {
                stops: true,
                hostile: false,
                creature: true,
            },
            level: None,
        },
        crate::fight::Health {
            current: 50,
            most: 50,
            level: 1,
        },
        crate::sectors::OffTimer,
    ));
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(50));
    app.update();
    assert!(app.world().get_entity(far_step).is_err());
    assert!(app.world().get_entity(near_step).is_ok());
    assert!(app.world().get_entity(far_fire).is_ok());
    assert_eq!(
        app.world().resource::<Messages<crate::fight::Burn>>().len(),
        0
    );

    // A scalding fire inside the 3 × 3 still burns a living creature standing on it.
    let near_target = app
        .world_mut()
        .spawn((
            Transform::from_translation(hero_pos),
            crate::crowd::InTheWay {
                stands: opensacred_rules::ways::InTheWay {
                    stops: true,
                    hostile: false,
                    creature: true,
                },
                level: None,
            },
            crate::fight::Health {
                current: 50,
                most: 50,
                level: 1,
            },
        ))
        .id();
    app.world_mut().spawn((
        Transform::from_translation(hero_pos),
        GlobalTransform::from_translation(hero_pos),
        Burning {
            variant: 5,
            fire: Arc::new(small_fire()),
            system: System::new(4),
            dice: Rng::of(1, 2, 3),
            layers: Vec::new(),
            geyser: None,
            level: None,
            cooldown: 0.0,
            over: false,
        },
    ));
    app.update();
    let burns: Vec<Entity> = app
        .world_mut()
        .resource_mut::<Messages<crate::fight::Burn>>()
        .drain()
        .map(|b| b.target)
        .collect();
    assert!(burns.contains(&near_target));
}

#[test]
fn all_bearer_ordered_effect_plugins_run_in_post_update_without_conflicts_or_cell_pop() {
    use bevy::asset::AssetApp;
    use bevy::camera::visibility::VisibilitySystems;
    use bevy::gltf::Gltf;
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    use crate::frame::{FramePlugin, Playing, Step, Unpaused};
    use crate::game::AppState;
    use crate::models::{Anchors, ModelMaterial, Ordered};
    use crate::pause::{Halt, PausePlugin, Play};

    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::transform::TransformPlugin,
        StatesPlugin,
        bevy::asset::AssetPlugin::default(),
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        16,
    )))
    .init_asset::<Mesh>()
    .init_asset::<Image>()
    .init_asset::<Effect>()
    .init_asset::<ModelMaterial>()
    .init_asset::<Gltf>()
    .init_asset::<AnimationGraph>()
    .init_asset::<bevy::render::storage::ShaderBuffer>()
    .insert_state(AppState::InGame)
    .init_resource::<ButtonInput<KeyCode>>()
    .init_resource::<Anchors>()
    .init_resource::<Preroll>()
    .init_resource::<crate::terrain::Heights>()
    .init_resource::<crate::fight::Rules>()
    .insert_resource(crate::spells::Dice(Rng::of(1, 2, 3)))
    .insert_resource(crate::drops::Dice(Rng::of(1, 2, 3)))
    .add_message::<crate::sfx::Play>()
    .add_message::<crate::sfx::PlayAt>()
    .add_message::<crate::fight::Struck>()
    .add_message::<crate::fight::Burn>()
    .add_plugins((
        FramePlugin,
        PausePlugin,
        crate::fx_lights::FxLightsPlugin,
        crate::arrow_elements::ArrowElementsPlugin,
        crate::bite_sights::BiteSightsPlugin,
        crate::blow_sights::BlowSightsPlugin,
        crate::bolt_looks::BoltLooksPlugin,
        crate::burning_bones::BurningBonesPlugin,
        crate::cast_sights::CastSightsPlugin,
        crate::dark_helices::DarkHelicesPlugin,
        crate::dark_sights::DarkSightsPlugin,
        crate::demon_forms::DemonFormsPlugin,
        crate::dwarf_armours::DwarfArmoursPlugin,
        crate::dwarf_berserks::DwarfBerserksPlugin,
        crate::dwarf_burrows::DwarfBurrowsPlugin,
    ))
    .add_plugins((
        crate::dwarf_fires::DwarfFiresPlugin,
        crate::dwarf_greeds::DwarfGreedsPlugin,
        crate::elf_sights::ElfSightsPlugin,
        crate::fire_skins::FireSkinsPlugin,
        crate::glad_rings::GladRingsPlugin,
        crate::glad_sights::GladSightsPlugin,
        crate::hell_forces::HellForcesPlugin,
        crate::holding_sights::HoldingSightsPlugin,
        crate::killer_plants::KillerPlantsPlugin,
        crate::knockouts::KnockoutsPlugin,
        crate::light_strikes::LightStrikesPlugin,
        crate::lightning_strikes::LightningStrikesPlugin,
        crate::magic_lights::MagicLightsPlugin,
        crate::plant_cages::PlantCagesPlugin,
        crate::plant_healings::PlantHealingsPlugin,
    ))
    .add_plugins((
        crate::puffs::PuffsPlugin,
        crate::sera_sights::SeraSightsPlugin,
        crate::shaddar_slaves::ShaddarSlavesPlugin,
        crate::shadow_dots::ShadowDotsPlugin,
        crate::shields::ShieldsPlugin,
        crate::soulcatchers::SoulcatchersPlugin,
        crate::speed_sights::SpeedSightsPlugin,
        crate::teleports::TeleportsPlugin,
    ))
    .add_plugins((
        crate::tentacles::TentaclesPlugin,
        crate::torches::TorchesPlugin,
        crate::twisters::TwistersPlugin,
        crate::vamp_casts::VampCastsPlugin,
        crate::vamp_sights::VampSightsPlugin,
        crate::war_cries::WarCriesPlugin,
        crate::war_cry_signs::WarCrySignsPlugin,
        crate::weapon_streaks::WeaponStreaksPlugin,
    ));

    #[derive(Resource, Default)]
    struct PostTicks {
        unpaused: u32,
        always: u32,
    }
    #[derive(Resource, Default)]
    struct MoveBearer(Option<(Entity, Vec3)>);

    app.init_resource::<PostTicks>()
        .init_resource::<MoveBearer>()
        .add_systems(
            Update,
            (
                |mut move_req: ResMut<MoveBearer>, mut transforms: Query<&mut Transform>| {
                    if let Some((bearer, to)) = move_req.0.take()
                        && let Ok(mut transform) = transforms.get_mut(bearer)
                    {
                        transform.translation = to;
                    }
                },
            )
                .in_set(Step::HeroMove),
        )
        .add_systems(
            Update,
            (|mut anchors: ResMut<Anchors>, roots: Query<(&Ordered, &Transform)>| {
                for (ordered, at) in &roots {
                    if let Some(slot) = ordered.slot() {
                        let anchor =
                            crate::models::place_of(at.translation).with_y(at.translation.y);
                        anchors.update_test_slot(slot, anchor, Vec4::ZERO);
                    }
                }
            })
            .in_set(Step::Models),
        )
        .add_systems(
            PostUpdate,
            (
                (|mut ticks: ResMut<PostTicks>| ticks.unpaused += 1)
                    .after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing)
                    .in_set(Unpaused),
                (|mut ticks: ResMut<PostTicks>| ticks.always += 1)
                    .after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing),
            ),
        );

    // Camera + bearer with an active `shields` effect (which uses `fx::lay` + `orders.borne_by`).
    let start = crate::iso::ground(5.5, 5.5);
    let next_cell = crate::iso::ground(6.5, 6.5);
    app.world_mut().spawn((
        Camera3d::default(),
        Transform::from_translation(start - crate::iso::forward() * 100.0)
            .looking_at(start, Vec3::Y),
    ));
    let slot = app.world_mut().resource_mut::<Anchors>().claim_slot();
    let bearer = app
        .world_mut()
        .spawn((Transform::from_translation(start), Ordered::with_slot(slot)))
        .id();
    app.world_mut().commands().queue(move |world: &mut World| {
        crate::shields::show(
            &mut world.commands(),
            crate::shields::Kind::Holy,
            bearer,
            5.0,
        );
    });
    app.world_mut().flush();
    // Frame 1: runs every single one of the 43 plugins' `Update` and `PostUpdate` systems without
    // any Bevy `B0001` query conflict panic, and creates the shield at `start`.
    app.update();
    // Frame 2: move the bearer across a cell boundary in `Step::HeroMove`; `Step::Models` updates
    // its anchor and `PostUpdate`'s `TransformSystems::Propagate` updates its `GlobalTransform`
    // before `shields::run` lays the shield on the very same frame.
    app.world_mut().resource_mut::<MoveBearer>().0 = Some((bearer, next_cell));
    app.update();

    let shield_places: Vec<(Vec3, Vec3)> = app
        .world_mut()
        .query_filtered::<(&Transform, &GlobalTransform), With<crate::daynight::Light>>()
        .iter(app.world())
        .map(|(t, g)| (t.translation, g.translation()))
        .collect();
    assert_eq!(
        shield_places,
        vec![(next_cell, next_cell)],
        "bearer-ordered shield must update both Transform and GlobalTransform on the same frame the bearer crosses a cell boundary"
    );

    // Verify `PostUpdate` `Unpaused` respects `Play::Paused` and `Halt` while `Playing` keeps
    // running.
    let before = {
        let ticks = app.world().resource::<PostTicks>();
        (ticks.unpaused, ticks.always)
    };
    assert!(before.0 > 0 && before.1 > 0);
    app.world_mut()
        .resource_mut::<NextState<Play>>()
        .set(Play::Paused);
    app.update();
    app.update();
    let paused = {
        let ticks = app.world().resource::<PostTicks>();
        (ticks.unpaused, ticks.always)
    };
    app.update();
    let still_paused = {
        let ticks = app.world().resource::<PostTicks>();
        (ticks.unpaused, ticks.always)
    };
    assert_eq!(still_paused.0, paused.0);
    assert!(still_paused.1 > paused.1);
    app.world_mut()
        .resource_mut::<NextState<Play>>()
        .set(Play::Running);
    app.update();
    app.update();
    app.world_mut().resource_mut::<Halt>().asked = Some(false);
    app.update();
    app.update();
    let halted = {
        let ticks = app.world().resource::<PostTicks>();
        (ticks.unpaused, ticks.always)
    };
    app.update();
    let still_halted = {
        let ticks = app.world().resource::<PostTicks>();
        (ticks.unpaused, ticks.always)
    };
    assert_eq!(still_halted.0, halted.0);
    assert!(still_halted.1 > halted.1);
}
