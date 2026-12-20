//! The look of a meteor of the hail of meteors (#1092; docs/re/effects.md, "The hail of
//! meteors"): where it lands (`spells`), `cParticleSystem_meteor` (823, `0x786AC0`) waits, then
//! its rock (`GIBS01.GRN` in `C_LAVA00`, lit as the world's models are) falls from the side with
//! a glow at it and a trail of fire added by its alpha and smoke laid over by its alpha, drawn as
//! one mesh in the order of their particles' births (`fx::mixed_material`, `0x761B00`)
//! (`opensacred_rules::particles::Meteor`); at the ground a quake and a burst of fire and smoke,
//! and its crater laid over the ground, darkened by the night as the ground is, which lies and
//! fades. The fire, the smoke and the glow are untinted by the night. One whose caster is gone
//! goes the frame after its landing's, its crater and its burst with it (docs/re/effects.md,
//! "Its landing's frames").

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{self, Meteor};
use opensacred_rules::spawning::Rng;

use crate::frame::Playing;
use crate::fx::{
    Effect, Quads, empty, mixed_material, particle_material, particle_texture, texture_path,
    whole_material,
};
use crate::game::{AppState, Data};
use crate::npcs::Retexture;
use crate::terrain::{Heights, Level};
use crate::{ai, fight, iso, models, npcs};

/// A meteor to make at its entity's place on its level, falling after its wait in seconds, and
/// its caster, none for one of a save that keeps none.
#[derive(Component)]
struct Unmade {
    level: Level,
    wait: f32,
    caster: Option<Entity>,
}

/// A meteor's look as a save keeps it (#3775): its place, its level, its wait as it was asked,
/// its system with its dice, none for one not made yet, and its caster by its name; a load makes
/// it again there, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedMeteor {
    at: Vec3,
    level: Level,
    wait: f32,
    meteor: Option<(Meteor, Rng)>,
    // A save of the version 128 or older keeps no caster: its meteor lands as with its caster
    // there.
    #[serde(default, with = "crate::names::optional")]
    caster: Option<Entity>,
}

impl bevy::ecs::entity::MapEntities for SavedMeteor {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.caster = self.caster.map(|caster| mapper.get_mapped(caster));
    }
}

/// The meteors' looks in `world` as a save keeps them (#3775).
pub(crate) fn saved(world: &mut World) -> Vec<SavedMeteor> {
    let mut shown = world.query::<(&Shown, &Transform)>();
    let mut saved: Vec<SavedMeteor> = shown
        .iter(world)
        .map(|(shown, at)| SavedMeteor {
            at: at.translation,
            level: None,
            wait: 0.0,
            meteor: Some((shown.meteor.clone(), shown.dice.clone())),
            caster: shown.caster,
        })
        .collect();
    let mut unmade = world.query::<(&Unmade, &Transform)>();
    saved.extend(unmade.iter(world).map(|(unmade, at)| SavedMeteor {
        at: at.translation,
        level: unmade.level,
        wait: unmade.wait,
        meteor: None,
        caster: unmade.caster,
    }));
    saved
}

/// Makes a loaded save's meteors' looks again (#3775).
pub(crate) fn again(world: &mut World, meteors: Vec<SavedMeteor>) {
    for saved in meteors {
        let mut made = world.spawn((
            Unmade {
                level: saved.level,
                wait: saved.wait,
                caster: saved.caster,
            },
            Transform::from_translation(saved.at),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(meteor) = saved.meteor {
            made.insert(crate::fx::Resumes(meteor));
        }
    }
}

/// A meteor of `caster` that lands at `at` on `level` after `wait` seconds and its fall
/// (`spells`).
pub(crate) fn fall(commands: &mut Commands, at: Vec3, level: Level, wait: f32, caster: Entity) {
    commands.spawn((
        Unmade {
            level,
            wait,
            caster: Some(caster),
        },
        Transform::from_translation(at),
        DespawnOnExit(AppState::InGame),
    ));
}

/// A meteor's look: its system, its dice, its rock while it falls, its parts' meshes, the
/// fire's, the smoke's, the glow's and the crater's, its caster, and whether it heeds its caster
/// in this frame, the one after its landing's.
#[derive(Component)]
struct Shown {
    meteor: Meteor,
    dice: Rng,
    rock: Option<Entity>,
    parts: [Handle<Mesh>; 3],
    caster: Option<Entity>,
    heeds: bool,
}

/// The rock's model and texture, relative to the asset directory, and the materials: the trail's,
/// its fire and smoke in one ([`mixed_material`]), the glow's and the two craters'; made as the
/// first meteor shows, none where a texture is missing.
#[derive(Resource, Default)]
struct Looks {
    made: bool,
    model: Option<String>,
    texture: Option<String>,
    materials: [Option<Handle<Effect>>; 4],
}

/// The seed of the meteors' `rand()` (**estimate**: any).
const SEED: usize = 0x337;

/// Makes each meteor asked for (`0x786390`, `0x786EF0`): on the ground under its place, its parts
/// in their layers.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources as arguments"
)]
fn make(
    mut commands: Commands,
    unmade: Query<(
        Entity,
        &Unmade,
        &Transform,
        Option<&crate::fx::Resumes<(Meteor, Rng)>>,
    )>,
    heights: Res<Heights>,
    (data, assets, mut looks, mut materials, mut meshes): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
    ),
) {
    for (entity, unmade, transform, resumed) in &unmade {
        commands.entity(entity).despawn();
        let Some(data) = data.as_deref() else {
            continue;
        };
        if !looks.made {
            let shared = &data.0;
            looks.made = true;
            looks.model = npcs::model_files(&shared.assets)
                .ok()
                .and_then(|files| files.get(particles::METEOR_MODEL).cloned());
            looks.texture = texture_path(&shared.assets, particles::METEOR_TEXTURE);
            if looks.model.is_none() {
                warn!(
                    "meteors: no {}; its rock is not drawn",
                    particles::METEOR_MODEL
                );
            }
            let mut load = |name: &str| {
                let image = particle_texture(&shared.assets, &assets, name);
                if image.is_none() {
                    warn!("meteors: no texture {name}; its part is not drawn");
                }
                image
            };
            let smoke = load(particles::METEOR_PARTICLES);
            let glow = load(particles::METEOR_GLOW_TEXTURE);
            let [even, odd] = particles::METEOR_CRATERS.map(&mut load);
            looks.materials = [
                smoke.map(|image| materials.add(mixed_material(image))),
                glow.map(|image| materials.add(whole_material(image))),
                even.map(|image| materials.add(particle_material(image, AlphaMode::Blend))),
                odd.map(|image| materials.add(particle_material(image, AlphaMode::Blend))),
            ];
        }
        let at = transform.translation;
        let ground = heights.standing(at.x, at.z, unmade.level).unwrap_or(at.y);
        let index = usize::try_from(entity.index_u32()).unwrap_or(0);
        // A loaded meteor goes on as it went, where it was (#3775).
        let (meteor, dice) = match resumed {
            Some(crate::fx::Resumes((meteor, dice))) => (meteor.clone(), dice.clone()),
            None => {
                let mut dice = crate::seed::dice(SEED ^ index);
                (Meteor::new(unmade.wait, &mut dice), dice)
            }
        };
        let ground = if resumed.is_some() { at.y } else { ground };
        let shown = commands
            .spawn((
                Transform::from_translation(at.with_y(ground)),
                Visibility::default(),
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        let parts: [Handle<Mesh>; 3] = std::array::from_fn(|_| meshes.add(empty()));
        let [trail, glow, even, odd] = looks.materials.clone();
        let crater = if meteor.crater == 0 { even } else { odd };
        for (k, (mesh, material)) in parts.iter().zip([trail, glow, crater]).enumerate() {
            let Some(material) = material else {
                continue;
            };
            let mut part = commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                NoFrustumCulling,
                ChildOf(shown),
            ));
            // The crater takes the light at it (`+0xA0`), as the ground does; the rest is untinted.
            if k < 2 {
                part.insert(RenderLayers::layer(iso::UNTINTED));
            }
        }
        let rock = looks.model.as_ref().map(|model| {
            let mut rock = commands.spawn((
                models::scene(&assets, model),
                Transform::from_scale(Vec3::ZERO),
                models::Ordered::default(),
                DespawnOnExit(AppState::InGame),
            ));
            if let Some(texture) = &looks.texture {
                rock.insert(Retexture::load(&assets, texture));
            }
            rock.id()
        });
        commands.entity(shown).insert(Shown {
            meteor,
            dice,
            rock,
            parts,
            caster: unmade.caster,
            heeds: false,
        });
    }
}

/// A point of the meteor's frame about its place, its x along the screen's horizontal on the
/// ground (docs/re/effects.md, "Their flight"), at the world's scale.
fn frame([x, y, z]: [f32; 3]) -> Vec3 {
    let (across, depth) = iso::fx_axes();
    (across * x + depth * y + Vec3::Y * z) * iso::MODEL_SCALE
}

/// The quads of a meteor's trail in the order of its particles' births, its fire and smoke mixed
/// as the original sends them to the device (`0x761B00`; docs/re/effects.md, "The billboards";
/// docs/decisions/drawing.md, "A system's particles drawn in the order of their births"): each in
/// its layer's ramp's colour at its life, the fire's alpha negative as an added layer's
/// ([`mixed_material`]).
fn trail_quads(meteor: &Meteor) -> Quads {
    let [ramp_fire, ramp_smoke] = Meteor::ramps();
    let mut quads = Quads::default();
    for particle in &meteor.system.particles {
        let [r, g, b, a] = if particle.layer == 0 {
            let [r, g, b, a] = ramp_fire.at(particle.life);
            [r, g, b, -a]
        } else {
            ramp_smoke.at(particle.life)
        };
        quads.push(
            frame(particle.place),
            particle.size * iso::MODEL_SCALE,
            particle.angle,
            (Vec2::ZERO, 1.0),
            [r, g, b, a],
        );
    }
    quads
}

/// Runs each meteor a frame on (`0x7866C0`, `0x786AC0`): its rock and its glow at its head while
/// it falls, its fire and smoke, its quake as it lands and its crater after; once its crater has
/// faded it goes, and at once in the frame after its landing's where its caster is gone from the
/// world ([`fight::caster_here`]), as the original's first gathering of its targets ends its
/// system, the first that heeds its caster (`0x5AB508`; docs/re/effects.md, "Its landing's
/// frames").
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut Shown, &Transform)>,
    mut rocks: Query<&mut Transform, Without<Shown>>,
    (heroes, minds): (Query<(), With<crate::hero::Body>>, Query<&ai::Mind>),
    (mut meshes, orders): (ResMut<Assets<Mesh>>, crate::fx::Orders),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    for (entity, mut look, place) in &mut shown {
        let look = &mut *look;
        let place = place.translation;
        if std::mem::take(&mut look.heeds)
            && let Some(caster) = look.caster
            && !fight::caster_here((
                heroes.contains(caster),
                minds.get(caster).ok().map(|mind| &mind.thinks),
            ))
        {
            if let Some(rock) = look.rock {
                commands.entity(rock).despawn();
            }
            commands.entity(entity).despawn();
            continue;
        }
        if look.meteor.update(dt, &mut look.dice) {
            look.heeds = true;
            commands.queue(|world: &mut World| {
                if let Some(mut weather) = world.get_resource_mut::<crate::weather::Weather>() {
                    weather.set(opensacred_rules::weather::Event::Quake(
                        particles::METEOR_QUAKE,
                    ));
                }
            });
        }
        if look.meteor.done() {
            if let Some(rock) = look.rock {
                commands.entity(rock).despawn();
            }
            commands.entity(entity).despawn();
            continue;
        }
        let head = frame(look.meteor.head);
        let falling = look.meteor.falling_now();
        if let Some(mut rock) = look.rock.and_then(|rock| rocks.get_mut(rock).ok()) {
            let [a, b] = look.meteor.turns;
            *rock = Transform::from_translation(place + head)
                .with_rotation(Quat::from_rotation_z(b) * Quat::from_rotation_x(a))
                .with_scale(Vec3::splat(if falling {
                    particles::METEOR_SCALE * s
                } else {
                    0.0
                }));
        }
        let mut quads: [Quads; 3] = [
            trail_quads(&look.meteor),
            Quads::default(),
            Quads::default(),
        ];
        if falling {
            quads[1].push(
                head,
                particles::METEOR_GLOW_HALF * s,
                0.0,
                (Vec2::ZERO, 1.0),
                particles::METEOR_GLOW_COLOUR,
            );
        }
        if let Some(alpha) = look.meteor.crater_alpha() {
            let (across, depth) = iso::fx_axes();
            let half = particles::METEOR_CRATER_HALF * s;
            let ground = Vec3::Y * crate::iso::GROUND_LIFT;
            quads[2].push_corners(
                [
                    ground + (-across - depth) * half,
                    ground + (across - depth) * half,
                    ground + (across + depth) * half,
                    ground + (-across + depth) * half,
                ],
                [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
                [1.0, 1.0, 1.0, alpha],
            );
        }
        // At its object's place in the order, as the original draws the system (#2188).
        let order = orders.at(place);
        for (handle, mut part) in look.parts.iter().zip(quads) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(order, place);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// The meteors' looks.
pub struct MeteorsPlugin;

impl Plugin for MeteorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>().add_systems(
            Update,
            (make, run)
                .chain()
                .in_set(Playing)
                .run_if(in_state(AppState::InGame)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_meteors_fire_and_smoke_draw_as_one_mesh_in_their_slots_order() {
        let mut dice = crate::seed::dice(SEED);
        let mut meteor = Meteor::new(0.0, &mut dice);
        let particle = |layer, life| particles::Particle {
            place: [0.0; 3],
            velocity: [0.0; 3],
            buoyancy: 0.0,
            size: 10.0,
            life,
            angle: 0.0,
            spin: 0.0,
            layer,
            frame: 0,
            colour: [1.0; 3],
        };
        meteor.system.particles = vec![particle(1, 200.0), particle(0, 200.0), particle(1, 150.0)];
        let [fire, smoke] = Meteor::ramps();
        assert!(fire.at(200.0)[3] > 0.0 && smoke.at(200.0)[3] > 0.0);
        // Four corners a particle, in the births' order: the smoke laid by its alpha, the fire's
        // alpha negative as an added one's.
        let alphas: Vec<f32> = trail_quads(&meteor)
            .colours()
            .iter()
            .step_by(4)
            .map(|colour| colour[3])
            .collect();
        assert_eq!(
            alphas,
            [smoke.at(200.0)[3], -fire.at(200.0)[3], smoke.at(150.0)[3]]
        );
    }
}
