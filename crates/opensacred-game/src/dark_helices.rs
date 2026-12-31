//! The Dark Elf's casts' helices (#1092; docs/re/effects.md, "The Dark Elf's casts"): as the clip
//! of his testosterone (1047) or his adrenaline (1048) starts, `cParticleSystem_dark_sm_cast` (865)
//! goes with his root, and 3 s on a coil of `FX_HELIX01` of radius 20 winds up from it, red for
//! the testosterone and yellow for the adrenaline, spinning and stretching as it rises, fading in
//! and out over 1.67 s, added by its alpha, untinted by the night and drawn after his model at
//! its own depths from his root, as the original draws the system after the creature it follows,
//! depth tested (`fx::Orders::borne_by`) (`opensacred_rules::particles::DarkHelix`). Its
//! `DELF_CAST` is `art_sounds`'.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{DarkHelix, HELIX_TEXTURE};

use crate::frame::{Playing as Running, Unpaused};
use crate::fx::{
    BoneMesh, BoneMeshes, Effect, LaidApart, Orders, Quads, empty, particle_material,
    particle_texture,
};
use crate::game::{AppState, Data};
use crate::iso;
use crate::making::{Making, Playing};
use crate::spawning::Rng;

/// The helices' dice, for their first steps' angles (`rand()`).
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x865))
    }
}

/// The helices' material, made as the first asks, `None` within where its texture is missing:
/// added by its alpha (`SRCALPHA`, `ONE`).
#[derive(Resource, Default)]
struct Looks(Option<Option<Handle<Effect>>>);

/// A helix that shows: its Dark Elf, its look and its mesh.
#[derive(Component)]
struct Helix {
    caster: Entity,
    look: DarkHelix,
    mesh: Handle<Mesh>,
}

/// A helix as a save keeps it (#3776): its caster by its name and its look; a load gives it to
/// its caster, whose art its doing gives back, and it goes on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedHelix {
    #[serde(with = "crate::names::required")]
    caster: Entity,
    look: DarkHelix,
}

impl bevy::ecs::entity::MapEntities for SavedHelix {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.caster = mapper.get_mapped(self.caster);
    }
}

/// The helices in `world` as a save keeps them (#3776).
pub(crate) fn saved(world: &mut World) -> Vec<SavedHelix> {
    let mut helices = world.query::<&Helix>();
    helices
        .iter(world)
        .map(|helix| SavedHelix {
            caster: helix.caster,
            look: helix.look,
        })
        .collect()
}

/// Gives a loaded save's helices to their casters (#3776).
pub(crate) fn again(world: &mut World, helices: Vec<SavedHelix>) {
    for saved in helices {
        let Some(caster) = crate::names::found(Some(saved.caster)) else {
            continue;
        };
        if let Ok(mut caster) = world.get_entity_mut(caster) {
            caster.insert(crate::fx::Resumes(saved.look));
        }
    }
}

/// Makes the helix of each testosterone and adrenaline whose clip starts (`0x50A986`, `0x50AA4A`:
/// the event `0x58` at his root).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn start(
    mut commands: Commands,
    started: Query<
        (
            Entity,
            &Making,
            &GlobalTransform,
            Option<&crate::fx::Resumes<DarkHelix>>,
        ),
        Added<Playing>,
    >,
    (data, assets, mut looks, mut dice): (
        Option<Res<Data>>,
        Res<AssetServer>,
        ResMut<Looks>,
        ResMut<Dice>,
    ),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (caster, making, at, resumed) in &started {
        // A loaded helix goes on as it went (#3776).
        let look = match resumed {
            Some(crate::fx::Resumes(look)) => {
                commands
                    .entity(caster)
                    .remove::<crate::fx::Resumes<DarkHelix>>();
                *look
            }
            None => {
                let roll = dice.0.unit();
                let Some(look) = DarkHelix::new(making.art, roll * std::f32::consts::TAU) else {
                    continue;
                };
                look
            }
        };
        let material = looks
            .0
            .get_or_insert_with(|| {
                let image = data
                    .as_deref()
                    .and_then(|data| particle_texture(&data.0.assets, &assets, HELIX_TEXTURE));
                if image.is_none() {
                    warn!("dark helices: no texture {HELIX_TEXTURE}; the helices are not drawn");
                }
                image.map(|image| effects.add(particle_material(image, AlphaMode::Add)))
            })
            .clone();
        let mesh = meshes.add(empty());
        let mut helix = commands.spawn((
            Transform::from_translation(at.translation()),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
        if let Some(material) = material {
            helix.with_child((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::IDENTITY,
                NoFrustumCulling,
                RenderLayers::layer(iso::UNTINTED),
                BoneMesh,
            ));
        }
        helix.insert(Helix { caster, look, mesh });
    }
}

/// Runs each helix a frame on (`0x793E50`) and draws it (`0x793FD0`, `0x762C30`): at its Dark
/// Elf's root, its two ribbons in its colour once it shows; it goes once its phase is done, or
/// with him.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut helices: Query<
        (
            Entity,
            &mut Helix,
            (&mut Transform, &mut GlobalTransform),
            Option<&Children>,
        ),
        LaidApart,
    >,
    places: Query<&GlobalTransform, (Without<Helix>, Without<BoneMesh>)>,
    (mut meshes, orders, mut laid): (ResMut<Assets<Mesh>>, Orders, BoneMeshes),
) {
    let dt = time.delta_secs();
    for (entity, mut helix, (mut transform, mut global), parts) in &mut helices {
        let Ok(root) = places.get(helix.caster).map(GlobalTransform::translation) else {
            commands.entity(entity).despawn();
            continue;
        };
        helix.look.update(dt);
        if helix.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        crate::fx::lay(root, (&mut transform, &mut global), parts, &mut laid);
        let mut quads = Quads::default();
        if helix.look.shows() {
            crate::beacons::ribbon_quads(&mut quads, &helix.look.ribbons(), helix.look.colour());
        }
        if let Some(mut mesh) = meshes.get_mut(&helix.mesh) {
            quads.in_order(orders.borne_by(helix.caster), root);
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The Dark Elf's casts' helices.
pub struct DarkHelicesPlugin;

impl Plugin for DarkHelicesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_systems(
                Update,
                start
                    .in_set(Running)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                run.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Running)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}
