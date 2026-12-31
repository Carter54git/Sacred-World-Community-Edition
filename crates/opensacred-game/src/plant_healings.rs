//! The Wood Elf's plants' healing's sight (42, 851, `cParticleSystem_naturehealing`; #1092;
//! docs/re/effects.md, "The Wood Elf's sights"): for 3 s a cloud of tiny butterflies of every
//! colour flutters up from about the bearer's feet and stays in the world where each was born,
//! each opaque for its second and a half with a faint grey glow, drifting with the renderer's wind
//! of the minute it starts (`daynight::Clock::wind`, #3154); untinted by the night
//! (`opensacred_rules::particles::NatureHealing`).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{
    NATURE_HEALING_GLOW, NATURE_HEALING_GRID, NATURE_HEALING_TEXTURES, NatureHealing,
};

use crate::bolt_looks::{models, world};
use crate::frame::{Playing, Unpaused};
use crate::fx::{
    Effect, InOrder, Orders, Quads, empty, particle_material, particle_texture, whole_material,
};
use crate::game::{AppState, Data};
use crate::iso;
use crate::spawning::Rng;

/// A sight to make: its bearer.
#[derive(Component)]
struct Unmade(Entity);

/// A sight that shows: its bearer, where its root was last and the depth of its place in the
/// order of drawing then (`fx::Orders`, #2178), its look and its meshes, the butterflies' and
/// their glows'.
#[derive(Component)]
struct Shown {
    bearer: Entity,
    before: Option<Vec3>,
    order: Option<InOrder>,
    look: NatureHealing,
    parts: [Handle<Mesh>; 2],
}

/// The sights' materials: the butterflies laid over by their alpha, their glows added whole; none
/// where a texture is missing.
#[derive(Resource, Default)]
struct Looks(Option<[Option<Handle<Effect>>; 2]>);

/// The sights' dice (`rand()`).
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x851))
    }
}

/// Shows the plants' healing's butterflies about `bearer` (`0x526806`).
pub(crate) fn show(commands: &mut Commands, bearer: Entity) {
    commands.spawn((Unmade(bearer), DespawnOnExit(AppState::InGame)));
}

/// A nature's healing as a save keeps it (#3776): its bearer by its name and its look; a load
/// makes it again on its bearer, going on as it went.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedHealing {
    #[serde(with = "crate::names::required")]
    bearer: Entity,
    look: NatureHealing,
}

impl bevy::ecs::entity::MapEntities for SavedHealing {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.bearer = mapper.get_mapped(self.bearer);
    }
}

/// The nature's healings in `world` as a save keeps them (#3776).
pub(crate) fn saved(world: &mut World) -> Vec<SavedHealing> {
    let mut shown = world.query::<&Shown>();
    shown
        .iter(world)
        .map(|shown| SavedHealing {
            bearer: shown.bearer,
            look: shown.look.clone(),
        })
        .collect()
}

/// Makes a loaded save's nature's healings again (#3776); one whose bearer the load finds not is
/// left out.
pub(crate) fn again(world: &mut World, healings: Vec<SavedHealing>) {
    for saved in healings {
        if crate::names::found(Some(saved.bearer)).is_none() {
            continue;
        }
        world.spawn((
            Unmade(saved.bearer),
            crate::fx::Resumes(saved.look),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

/// Gives each new sight its meshes and its materials (`0x79BE50`, `0x79C1D0`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn make(
    mut commands: Commands,
    (unmade, clock): (
        Query<(Entity, &Unmade, Option<&crate::fx::Resumes<NatureHealing>>)>,
        Option<Res<crate::daynight::Clock>>,
    ),
    (data, assets, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    for (entity, &Unmade(bearer), resumed) in &unmade {
        let materials = looks
            .0
            .get_or_insert_with(|| {
                let [butterfly, glow] = NATURE_HEALING_TEXTURES;
                let mut material = |name: &str, whole: bool| {
                    let image = data
                        .as_ref()
                        .and_then(|data| particle_texture(&data.0.assets, &assets, name));
                    if image.is_none() {
                        warn!("plant healings: no texture {name}; its part is not drawn");
                    }
                    image.map(|image| {
                        effects.add(if whole {
                            whole_material(image)
                        } else {
                            particle_material(image, AlphaMode::Blend)
                        })
                    })
                };
                [material(butterfly, false), material(glow, true)]
            })
            .clone();
        let parts: [Handle<Mesh>; 2] = std::array::from_fn(|_| meshes.add(empty()));
        let mut made = commands.entity(entity);
        made.remove::<(Unmade, crate::fx::Resumes<NatureHealing>)>()
            .insert((
                Shown {
                    bearer,
                    before: None,
                    order: None,
                    // A loaded healing goes on as it went (#3776).
                    look: resumed.map_or_else(
                        || NatureHealing {
                            wind: clock
                                .as_deref()
                                .map_or([0.0; 3], crate::daynight::Clock::wind),
                            ..NatureHealing::default()
                        },
                        |crate::fx::Resumes(look)| look.clone(),
                    ),
                    parts: parts.clone(),
                },
                Transform::IDENTITY,
                Visibility::default(),
            ));
        for (mesh, material) in parts.into_iter().zip(materials) {
            if let Some(material) = material {
                made.with_child((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                ));
            }
        }
    }
}

/// Runs each sight a frame on (`0x79BEF0`) and draws it (`0x79BF60`): its butterflies laid along
/// its bearer's way while it lays them, each facing the camera at its place in the world, of its
/// frame of the grid by its age and its colour, opaque at every life, then its glow of the
/// same half side in the grey of 80, all drawn at its bearer's place in the order, each quad at
/// its own depth from the root, as the original draws the system after the creature it follows
/// (#3458), at its bearer's last place once the bearer is gone; it goes with its last butterfly.
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut sights: Query<(Entity, &mut Shown)>,
    places: Query<&GlobalTransform>,
    (mut meshes, mut dice): (ResMut<Assets<Mesh>>, ResMut<Dice>),
    orders: Orders,
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    let side = 1.0 / f32::from(NATURE_HEALING_GRID);
    for (entity, mut shown) in &mut sights {
        let shown = &mut *shown;
        let bearer = places
            .get(shown.bearer)
            .map(GlobalTransform::translation)
            .ok();
        if bearer.is_some() {
            shown.order = orders.borne_by(shown.bearer);
        }
        let place = bearer.or(shown.before);
        let Some(place) = place else {
            commands.entity(entity).despawn();
            continue;
        };
        shown.look.update(dt, models(place), &mut dice.0);
        shown.before = Some(place);
        if shown.look.done() {
            commands.entity(entity).despawn();
            continue;
        }
        let (mut butterflies, mut glows) = (Quads::default(), Quads::default());
        for butterfly in &shown.look.system.particles {
            let (frame, colour) = NatureHealing::butterfly(butterfly);
            let grid = NATURE_HEALING_GRID;
            let corner = Vec2::new(f32::from(frame % grid), f32::from(frame / grid)) * side;
            let at = world(butterfly.place);
            let half = butterfly.size * s;
            butterflies.push(at, half, 0.0, (corner, side), colour);
            glows.push(at, half, 0.0, (Vec2::ZERO, 1.0), NATURE_HEALING_GLOW);
        }
        for (handle, mut part) in shown.parts.iter().zip([butterflies, glows]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(shown.order, Vec3::ZERO);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// The plants' healing's butterflies.
pub struct PlantHealingsPlugin;

impl Plugin for PlantHealingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_systems(
                Update,
                make.in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                run.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}
