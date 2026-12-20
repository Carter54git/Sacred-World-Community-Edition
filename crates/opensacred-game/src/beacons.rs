//! The gold arrows that a script's `Partikel` of the variant 3 sets over a place (#1846;
//! docs/re/effects.md, "The generic system's flashes"): `ARROW2.GRN` in `ARROW2_GOLD`, turning and
//! bobbing, with a helix of `FX_HELIX01` in the record's colour about it, added by its alpha, which
//! climbs and fades in and out, and a light that pulses (`opensacred_rules::particles::Beacon`).
//! The arrow is lit as the world's models are, the helix untinted by the night; neither ends. A
//! save keeps each arrow's place and colour, which its load sets again in place of those its start
//! made (#3456), as the original's save writes every live particle system and its load rebuilds
//! each (`0x7CC3B0`; docs/re/effects.md, "Through a save").

use bevy::prelude::*;
use opensacred_rules::particles::{self, Beacon};
use opensacred_rules::spawning::Rng;

use crate::frame::{Playing, Unpaused};
use crate::fx::{Quads, empty, particle_material, particle_texture, texture_path};
use crate::game::{AppState, Data};
use crate::npcs::Retexture;
use crate::{daynight, iso, models, npcs};

/// The seed of the helices' angles (**estimate**: any).
const SEED: usize = 0x1846;

/// A gold arrow to set at its entity's place, its helix of the colour `0xAARRGGBB`.
#[derive(Component)]
struct Unset(u32);

/// Sets a gold arrow at `at`, its helix of the colour `colour`.
pub fn spawn(commands: &mut Commands, at: Vec3, colour: u32) {
    commands.spawn((
        Unset(colour),
        Transform::from_translation(at),
        Visibility::default(),
        DespawnOnExit(AppState::InGame),
    ));
}

/// The arrows' model and texture, relative to the asset directory, the helices' material, and
/// the dice.
#[derive(Resource)]
struct Looks {
    model: Option<String>,
    texture: Option<String>,
    helix: Option<Handle<crate::fx::Effect>>,
    dice: Rng,
}

/// A gold arrow that stands: its beacon, its helix's colour and the record's word of it, its
/// arrow's model and its helix's mesh.
#[derive(Component)]
struct Set {
    beacon: Beacon,
    colour: [f32; 3],
    word: u32,
    arrow: Option<Entity>,
    helix: Handle<Mesh>,
}

/// The arrows as they stand, to save (#3456): each one's place and its helix's colour
/// (`0xAARRGGBB`), not their motion (docs/decisions/drawing.md, "A beacon's motion starts again
/// at a load").
pub(crate) fn saved(world: &mut World) -> Vec<(Vec3, u32)> {
    let mut unset = world.query::<(&Transform, &Unset)>();
    let mut arrows: Vec<(Vec3, u32)> = unset
        .iter(world)
        .map(|(at, &Unset(colour))| (at.translation, colour))
        .collect();
    let mut set = world.query::<(&Transform, &Set)>();
    arrows.extend(set.iter(world).map(|(at, set)| (at.translation, set.word)));
    arrows
}

/// Sets again the arrows that a loaded save kept (#3456), in place of every arrow that the load's
/// start made.
pub(crate) fn again(world: &mut World, arrows: Vec<(Vec3, u32)>) {
    let mut unset = world.query_filtered::<Entity, With<Unset>>();
    let mut gone: Vec<Entity> = unset.iter(world).collect();
    let mut set = world.query::<(Entity, &Set)>();
    for (entity, set) in set.iter(world) {
        gone.push(entity);
        gone.extend(set.arrow);
    }
    for entity in gone {
        world.despawn(entity);
    }
    for (at, colour) in arrows {
        world.spawn((
            Unset(colour),
            Transform::from_translation(at),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// The arrows' looks of a new game.
fn begin(
    mut commands: Commands,
    data: Option<Res<Data>>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<crate::fx::Effect>>,
) {
    let Some(data) = data else {
        return;
    };
    let shared = &data.0;
    let model = npcs::model_files(&shared.assets)
        .ok()
        .and_then(|models| models.get(particles::ARROW_MODEL).cloned());
    let texture = texture_path(&shared.assets, particles::ARROW_TEXTURE);
    let helix = particle_texture(&shared.assets, &assets, particles::HELIX_TEXTURE)
        .map(|image| materials.add(particle_material(image, AlphaMode::Add)));
    if model.is_none() || helix.is_none() {
        warn!(
            "beacons: no {} or {}",
            particles::ARROW_MODEL,
            particles::HELIX_TEXTURE
        );
    }
    commands.insert_resource(Looks {
        model,
        texture,
        helix,
        dice: crate::seed::dice(SEED),
    });
}

/// Sets each new arrow: its model an entity of its own, scaled to the world, and its helix's
/// mesh a child of it in the camera that draws after the night's pass (#1191).
fn set(
    mut commands: Commands,
    unset: Query<(Entity, &Unset)>,
    looks: Option<ResMut<Looks>>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(mut looks) = looks else {
        return;
    };
    for (entity, &Unset(colour)) in &unset {
        let [_, r, g, b] = colour.to_be_bytes().map(|c| f32::from(c) / 255.0);
        let helix = meshes.add(empty());
        let arrow = looks.model.as_ref().map(|model| {
            let mut arrow = commands.spawn((
                models::scene(&assets, model),
                Transform::from_scale(Vec3::splat(iso::MODEL_SCALE)),
                models::Ordered::default(),
                // Drawn with the device's specular highlights (`0x405C90`, #3169).
                models::Specular,
                DespawnOnExit(AppState::InGame),
            ));
            if let Some(texture) = &looks.texture {
                arrow.insert(Retexture::load(&assets, texture));
            }
            arrow.id()
        });
        let beacon = Beacon::new(&mut looks.dice);
        let mut set = commands.entity(entity);
        set.remove::<Unset>().insert((
            Set {
                beacon,
                colour: [r, g, b],
                word: colour,
                arrow,
                helix: helix.clone(),
            },
            daynight::Light(beacon.light()),
        ));
        if let Some(material) = looks.helix.clone() {
            set.with_child((
                Mesh3d(helix),
                MeshMaterial3d(material),
                Transform::default(),
                bevy::camera::visibility::NoFrustumCulling,
                bevy::camera::visibility::RenderLayers::layer(iso::UNTINTED),
            ));
        }
    }
}

/// Runs each arrow a frame on: its model turned and bobbing over its place, its light, and its
/// helix's ribbons as quads, the texture along each from end to end.
fn run(
    time: Res<Time>,
    looks: Option<ResMut<Looks>>,
    mut set: Query<(&mut Set, &Transform, &mut daynight::Light)>,
    mut arrows: Query<&mut Transform, Without<Set>>,
    (mut meshes, orders): (ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let Some(mut looks) = looks else {
        return;
    };
    let dt = time.delta_secs().min(0.1);
    for (mut set, at, mut light) in &mut set {
        set.beacon.update(dt, &mut looks.dice);
        light.0 = set.beacon.light();
        let (turn, height) = set.beacon.arrow();
        if let Some(mut arrow) = set.arrow.and_then(|arrow| arrows.get_mut(arrow).ok()) {
            // Turned as the original's model by its turn (`0x653790` at `0x796843`), anticlockwise
            // as seen from above while the turn grows.
            arrow.translation = at.translation + Vec3::Y * height * iso::MODEL_SCALE;
            arrow.rotation = iso::model_turn(turn);
        }
        let Some(mut mesh) = meshes.get_mut(&set.helix) else {
            continue;
        };
        let [r, g, b] = set.colour;
        let colour = [r, g, b, set.beacon.alpha()];
        let mut quads = Quads::default();
        ribbon_quads(&mut quads, &set.beacon.helix(), colour);
        // At its object's place in the order, as the original draws the system (#2220).
        quads.in_order(orders.at(at.translation), at.translation);
        quads.into_mesh(&mut mesh);
    }
}

/// Lays a helix's ribbons (`opensacred_rules::particles::helix_ribbons`, `0x762C30`) into
/// `quads` in `colour`, each a strip of quads between its points' pairs from the models' frame
/// about its entity, the texture's `u` along it from 0 to 1 and its `v` across.
pub(crate) fn ribbon_quads(
    quads: &mut Quads,
    ribbons: &[opensacred_rules::particles::Ribbon],
    colour: [f32; 4],
) {
    let world = crate::bolt_looks::world;
    for ribbon in ribbons {
        let last = f32::from(u16::try_from(ribbon.len().saturating_sub(1).max(1)).unwrap_or(1));
        for (k, pair) in (0_u16..).zip(ribbon.windows(2)) {
            let (u0, u1) = (f32::from(k) / last, f32::from(k + 1) / last);
            let ([a0, b0], [a1, b1]) = (pair[0], pair[1]);
            quads.push_corners(
                [world(a0), world(b0), world(b1), world(a1)],
                [
                    Vec2::new(u0, 0.0),
                    Vec2::new(u0, 1.0),
                    Vec2::new(u1, 1.0),
                    Vec2::new(u1, 0.0),
                ],
                colour,
            );
        }
    }
}

/// The scripts' gold arrows.
pub struct BeaconsPlugin;

impl Plugin for BeaconsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(
                Update,
                (set, run)
                    .chain()
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_keeps_the_arrows_and_a_load_sets_them_in_place_of_the_starts() {
        let mut world = World::new();
        let here = Vec3::new(10.0, 2.0, 30.0);
        world.spawn((Unset(0xFFC0_8020), Transform::from_translation(here)));
        let model = world.spawn_empty().id();
        let there = Vec3::new(500.0, 0.0, 40.0);
        world.spawn((
            Set {
                beacon: Beacon::new(&mut crate::seed::dice(1)),
                colour: [1.0, 0.5, 0.25],
                word: 0xFF20_4080,
                arrow: Some(model),
                helix: Handle::default(),
            },
            Transform::from_translation(there),
        ));
        let mut kept = saved(&mut world);
        kept.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        assert_eq!(kept, [(here, 0xFFC0_8020), (there, 0xFF20_4080)]);
        // A load's start made an arrow of its own: the save's alone stand, to be set.
        again(&mut world, vec![(there, 0xFF20_4080)]);
        assert!(world.get_entity(model).is_err());
        let mut set = world.query::<&Set>();
        assert_eq!(set.iter(&world).count(), 0);
        let mut unset = world.query::<(&Transform, &Unset)>();
        let unset: Vec<(Vec3, u32)> = unset
            .iter(&world)
            .map(|(at, &Unset(colour))| (at.translation, colour))
            .collect();
        assert_eq!(unset, [(there, 0xFF20_4080)]);
    }

    #[test]
    fn a_gold_arrow_bobs_and_turns_over_its_place_its_light_pulsing_its_helix_fading_in() {
        // `0x796E10`'s case 3, `0x7962F0` (docs/re/effects.md, "The generic system's flashes",
        // the variant 3): the arrow 45 over the place bobbing by 10 at 7.5 radians a second and
        // turning about the upright at 2 radians a second; the light `100 + 75 sin 5t`; the
        // helix in the event's colour at the alpha `sin(πs)`, its cycle `s` running by 0.3 a
        // second.
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<bevy::render::storage::ShaderBuffer>>();
        world.init_resource::<crate::models::Anchors>();
        world.insert_resource(Looks {
            model: None,
            texture: None,
            helix: None,
            dice: crate::seed::dice(1),
        });
        let helix = world.resource_mut::<Assets<Mesh>>().add(empty());
        let arrow = world.spawn(Transform::default()).id();
        let place = Vec3::new(500.0, 10.0, 40.0);
        let colour = [1.0, 0.5, 0.25];
        world.spawn((
            Set {
                beacon: Beacon::new(&mut crate::seed::dice(2)),
                colour,
                word: 0xFFFF_8040,
                arrow: Some(arrow),
                helix: helix.clone(),
            },
            Transform::from_translation(place),
            daynight::Light(0.0),
        ));
        let mut turns = Vec::new();
        for _ in 0..10 {
            world
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(50));
            world.run_system_cached(run).unwrap();
            turns.push(world.get::<Transform>(arrow).unwrap().rotation);
        }
        let t: f32 = 0.5;
        let height = 45.0 + 10.0 * (7.5 * t).sin();
        let at = world.get::<Transform>(arrow).unwrap().translation;
        assert!(
            (at - (place + Vec3::Y * height * iso::MODEL_SCALE)).length() < 1e-3,
            "{at}"
        );
        // About the upright, 0.1 radians a frame of 0.05 s, anticlockwise as seen from above as
        // `0x653790` turns a model by a growing angle (docs/re/effects.md, "The turns about the
        // upright and the quads' sides").
        for pair in turns.windows(2) {
            assert!((pair[1] * Vec3::Y - Vec3::Y).length() < 1e-5);
            let step = pair[1] * pair[0].inverse() * Vec3::X;
            let want = iso::model_turn(0.1) * iso::model_turn(0.0).inverse() * Vec3::X;
            assert!((step - want).length() < 1e-4, "{step} {want}");
        }
        let mut lights = world.query::<&daynight::Light>();
        let light = lights.single(&world).unwrap().0;
        assert_eq!(light, (100.0 + 75.0 * (5.0 * t).sin()).trunc());
        let alpha = ((std::f32::consts::PI * 0.3 * t).sin() * 255.0).trunc() / 255.0;
        let meshes = world.resource::<Assets<Mesh>>();
        let Some(bevy::mesh::VertexAttributeValues::Float32x4(colours)) =
            meshes.get(&helix).unwrap().attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("the helix has no colours");
        };
        // Its two ribbons of 49 quads each.
        assert_eq!(colours.len(), 2 * 49 * 4);
        let [r, g, b] = colour;
        assert!(
            colours.iter().all(|&c| c == [r, g, b, alpha]),
            "{:?}",
            colours[0]
        );
    }
}
