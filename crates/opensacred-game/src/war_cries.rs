//! The look of the Dwarf's war cry (1089, 1023, `cParticleSystem_kriegsschrei`; #1092;
//! docs/re/effects.md, "The Dwarf's war cry"): as the art starts, at his casts' speed over 100
//! (1.2), a blue glow flat at his feet growing; three dwarf ghosts (`fx_dwar_ghost`) rising one after another over
//! him, facing as he does, growing, glowing up dark blue and dark again; a burst of sparks leaping
//! and bouncing where he stood, white through blue to black; the glow shrinking after it. Added
//! and unlit, untinted by the night, and drawn after his model as the original draws its system
//! after the creatures of his cell: the ghosts at his place, depth tested against the models and
//! writing no depth, so that they lie over him where they are nearer and behind him where they
//! are farther (`models::Pass::Added`, #4038), the glow and the sparks at their own depths from
//! his root (`fx::Orders::borne_by`) (`opensacred_rules::particles::WarCry`).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::prelude::*;
use opensacred_rules::particles::{WAR_CRY_GLOW, WAR_CRY_MODEL, WAR_CRY_TEXTURES, WarCry};

use crate::blended::Layer;
use crate::bolt_looks::world;
use crate::frame::{Playing, Step, Unpaused};
use crate::fx::{
    BoneMesh, BoneMeshes, Effect, LaidApart, Orders, Quads, empty, particle_texture, whole_material,
};
use crate::game::{AppState, Data};
use crate::iso;
use crate::making::Making;
use crate::models::{self as model_looks, Anchors, ModelMaterial, Pass, in_order};
use crate::spawning::Rng;

/// The cries' model, relative to the asset directory, the ghosts' texture, and the glow's and the
/// sparks' materials, found at the first cry.
#[derive(Resource, Default)]
struct Looks {
    made: bool,
    model: Option<String>,
    ghost: Option<Handle<Image>>,
    materials: [Option<Handle<Effect>>; 2],
}

/// The cries' dice (`rand()`).
#[derive(Resource)]
struct Dice(Rng);

impl Default for Dice {
    fn default() -> Self {
        Self(crate::seed::dice(0x1023))
    }
}

/// Marker on a war cry's rising ghost model entity so [`run`] can mutate it disjointly from the
/// bearer's transform query.
#[derive(Component)]
struct GhostModel;

/// A ghost of a cry: its model, its material, and whether its meshes wear it.
struct Ghost {
    model: Entity,
    material: Handle<ModelMaterial>,
    dressed: bool,
}

/// A cry that shows: its bearer, its look, the way he faced as it started, its ghosts, where its
/// burst lies, and the meshes of its glow and its sparks.
#[derive(Component)]
struct Shown {
    bearer: Entity,
    look: WarCry,
    facing: Quat,
    ghosts: Vec<Ghost>,
    burst_at: Option<Vec3>,
    meshes: [Handle<Mesh>; 2],
}

/// A war cry as a save keeps it (#3777): its bearer by its name, its look, its facing and where it
/// burst; a load gives it to its bearer, whose art its doing gives back, and it goes on as it
/// went, its ghosts made anew.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedCry {
    #[serde(with = "crate::names::required")]
    bearer: Entity,
    look: WarCry,
    facing: Quat,
    burst_at: Option<Vec3>,
}

impl bevy::ecs::entity::MapEntities for SavedCry {
    fn map_entities<E: bevy::ecs::entity::EntityMapper>(&mut self, mapper: &mut E) {
        self.bearer = mapper.get_mapped(self.bearer);
    }
}

/// The war cries in `world` as a save keeps them (#3777).
pub(crate) fn saved(world: &mut World) -> Vec<SavedCry> {
    let mut shown = world.query::<&Shown>();
    shown
        .iter(world)
        .map(|shown| SavedCry {
            bearer: shown.bearer,
            look: shown.look.clone(),
            facing: shown.facing,
            burst_at: shown.burst_at,
        })
        .collect()
}

/// Gives a loaded save's war cries to their bearers (#3777).
pub(crate) fn again(world: &mut World, cries: Vec<SavedCry>) {
    for saved in cries {
        let Some(bearer) = crate::names::found(Some(saved.bearer)) else {
            continue;
        };
        if let Ok(mut bearer) = world.get_entity_mut(bearer) {
            bearer.insert(crate::fx::Resumes((
                saved.look,
                saved.facing,
                saved.burst_at,
            )));
        }
    }
}

/// Makes the war cry's look as the art starts (`0x518ABA`, `0x7B7DD0`, `0x7B8300`): at the
/// Dwarf, at the rate of his casts' speed over 100 whatever his clip's, facing as he does (#4085).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments, grouped"
)]
fn start(
    mut commands: Commands,
    started: Query<
        (
            Entity,
            &Making,
            &GlobalTransform,
            Option<&crate::fight::Combat>,
            Option<&crate::fx::Resumes<(WarCry, Quat, Option<Vec3>)>>,
        ),
        Added<crate::making::Playing>,
    >,
    (data, assets, mut looks): (Option<Res<Data>>, Res<AssetServer>, ResMut<Looks>),
    (mut effects, mut meshes, anchors, mut materials): (
        ResMut<Assets<Effect>>,
        ResMut<Assets<Mesh>>,
        Res<Anchors>,
        ResMut<Assets<ModelMaterial>>,
    ),
) {
    for (bearer, making, at, combat, resumed) in &started {
        if making.art != opensacred_rules::arts::WAR_CRY {
            continue;
        }
        if !looks.made {
            looks.made = true;
            if let Some(data) = data.as_deref() {
                looks.model = crate::npcs::model_files(&data.0.assets)
                    .ok()
                    .and_then(|files| files.get(WAR_CRY_MODEL).cloned());
                if looks.model.is_none() {
                    warn!("war cries: no {WAR_CRY_MODEL}; their ghosts are not drawn");
                }
                let [ghost, spark, glow] = WAR_CRY_TEXTURES.map(|name| {
                    let image = particle_texture(&data.0.assets, &assets, name);
                    if image.is_none() {
                        warn!("war cries: no texture {name}; its part is not drawn");
                    }
                    image
                });
                looks.ghost = ghost;
                looks.materials = [glow, spark]
                    .map(|image| image.map(|image| effects.add(whole_material(image))));
            }
        }
        let place = at.translation();
        let facing = at.rotation();
        let ghosts = looks
            .model
            .as_ref()
            .map(|model| {
                (0..3)
                    .map(|_| Ghost {
                        model: commands
                            .spawn((
                                model_looks::scene(&assets, model),
                                Transform::from_translation(place).with_rotation(facing),
                                Visibility::Hidden,
                                model_looks::Ordered::default(),
                                GhostModel,
                                DespawnOnExit(AppState::InGame),
                            ))
                            .id(),
                        material: materials.add(in_order(
                            StandardMaterial {
                                base_color: Color::BLACK,
                                base_color_texture: looks.ghost.clone(),
                                unlit: true,
                                ..default()
                            },
                            &anchors,
                            Pass::Added(Layer::Objects),
                        )),
                        dressed: false,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let parts: [Handle<Mesh>; 2] = std::array::from_fn(|_| meshes.add(empty()));
        let mut shown = commands.spawn((
            Shown {
                bearer,
                // A loaded cry goes on as it went (#3777).
                look: resumed.map_or_else(
                    || {
                        WarCry::new(opensacred_rules::arts::cast_rate(
                            combat.map_or(opensacred_rules::fight::CAST_SPEED, |combat| {
                                combat.0.cast
                            }),
                        ))
                    },
                    |crate::fx::Resumes((look, _, _))| look.clone(),
                ),
                facing: resumed.map_or(facing, |crate::fx::Resumes((_, facing, _))| *facing),
                ghosts,
                burst_at: resumed.and_then(|crate::fx::Resumes((_, _, burst_at))| *burst_at),
                meshes: parts.clone(),
            },
            Transform::from_translation(place),
            Visibility::default(),
            DespawnOnExit(AppState::InGame),
        ));
        for (mesh, material) in parts.into_iter().zip(looks.materials.clone()) {
            if let Some(material) = material {
                shown.with_child((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    BoneMesh,
                ));
            }
        }
    }
}

/// Dresses each ghost's meshes in its material once they are there (`0x40D310`: unlit, added,
/// its depth tested and not written).
fn dress(
    mut commands: Commands,
    mut shown: Query<&mut Shown>,
    (children, meshes): (
        Query<&Children>,
        Query<Entity, With<MeshMaterial3d<ModelMaterial>>>,
    ),
) {
    for mut cry in &mut shown {
        for ghost in cry.ghosts.iter_mut().filter(|ghost| !ghost.dressed) {
            let own: Vec<Entity> = children
                .iter_descendants(ghost.model)
                .filter(|&entity| meshes.contains(entity))
                .collect();
            if own.is_empty() {
                continue;
            }
            ghost.dressed = true;
            for entity in own {
                commands.entity(entity).insert((
                    MeshMaterial3d(ghost.material.clone()),
                    RenderLayers::layer(iso::UNTINTED),
                ));
            }
        }
    }
}

/// Runs each cry a frame on (`0x7B7F10`) and places its rising ghosts over its bearer's root:
/// its rising ghosts at their heights over him, at their scales, facing as he faced, in their
/// colours; it goes, with its ghosts, once its glow is gone, or with its bearer.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn run(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut Shown)>,
    places: Query<&Transform, (Without<Shown>, Without<GhostModel>)>,
    mut models: Query<(&mut Transform, &mut Visibility), (With<GhostModel>, Without<Shown>)>,
    (mut materials, mut dice): (ResMut<Assets<ModelMaterial>>, ResMut<Dice>),
) {
    let dt = time.delta_secs().min(0.1);
    let s = iso::MODEL_SCALE;
    for (entity, mut cry) in &mut shown {
        let cry = &mut *cry;
        let place = places.get(cry.bearer).map(|at| at.translation).ok();
        cry.look.update(dt, &mut dice.0);
        let Some(place) = place.filter(|_| !cry.look.done()) else {
            for ghost in &cry.ghosts {
                commands.entity(ghost.model).try_despawn();
            }
            commands.entity(entity).despawn();
            continue;
        };
        if cry.look.burst() && cry.burst_at.is_none() {
            cry.burst_at = Some(place);
        }
        let rising = cry.look.ghosts();
        for (i, ghost) in cry.ghosts.iter().enumerate() {
            let Ok((mut at, mut visible)) = models.get_mut(ghost.model) else {
                continue;
            };
            let Some(&(_, height, scale, colour)) = rising.iter().find(|g| g.0 == i) else {
                *visible = Visibility::Hidden;
                continue;
            };
            *visible = Visibility::Inherited;
            *at = Transform::from_translation(place + Vec3::Y * height * s)
                .with_rotation(cry.facing)
                .with_scale(Vec3::splat(scale * s));
            if let Some(mut material) = materials.get_mut(&ghost.material) {
                let [r, g, b] = colour;
                material.base.base_color = Color::srgb(r, g, b);
            }
        }
    }
}

/// Lays each cry's ground glow and sparks (`0x7B80F0`) after transform propagation at its bearer's
/// root (`fx::lay`, `fx::Orders::borne_by`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its resources and queries as arguments"
)]
fn draw(
    mut shown: Query<
        (
            &Shown,
            (&mut Transform, &mut GlobalTransform),
            Option<&Children>,
        ),
        LaidApart,
    >,
    places: Query<&GlobalTransform, (Without<Shown>, Without<BoneMesh>)>,
    (mut meshes, orders, mut laid): (ResMut<Assets<Mesh>>, Orders, BoneMeshes),
) {
    let s = iso::MODEL_SCALE;
    let whole = (Vec2::ZERO, 1.0);
    for (cry, (mut transform, mut global), parts) in &mut shown {
        let Ok(place) = places.get(cry.bearer).map(GlobalTransform::translation) else {
            continue;
        };
        crate::fx::lay(place, (&mut transform, &mut global), parts, &mut laid);
        let half = cry.look.glow_half();
        let [r, g, b] = WAR_CRY_GLOW;
        let mut glow = Quads::default();
        glow.push_corners(
            [
                world([-half, -half, crate::iso::GROUND_LIFT]),
                world([half, -half, crate::iso::GROUND_LIFT]),
                world([half, half, crate::iso::GROUND_LIFT]),
                world([-half, half, crate::iso::GROUND_LIFT]),
            ],
            [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
            [r, g, b, 1.0],
        );
        // Its sparks stay where it burst.
        let shift = cry.burst_at.map_or(Vec3::ZERO, |at| at - place);
        let mut sparks = Quads::default();
        for spark in &cry.look.sparks.particles {
            sparks.push(
                world(spark.place) + shift,
                spark.size * s,
                0.0,
                whole,
                cry.look.colour(spark.life),
            );
        }
        let order = orders.borne_by(cry.bearer);
        for (handle, mut part) in cry.meshes.iter().zip([glow, sparks]) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                part.in_order(order, place);
                part.into_mesh(&mut mesh);
            }
        }
    }
}

/// The Dwarf's war cries' looks.
pub struct WarCriesPlugin;

impl Plugin for WarCriesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Looks>()
            .init_resource::<Dice>()
            .add_systems(
                Update,
                (start, dress, run)
                    .chain()
                    .after(Step::Models)
                    .in_set(Playing)
                    .in_set(Unpaused)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                draw.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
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
    fn war_cry_ghost_meshes_receive_untinted_render_layer() {
        // docs/re/drawing.md, "The models" (`0x40D310`, `0x7B80F0`): war cry ghosts are unlit
        // and added (`ONE`, `ONE`) so `dress` puts them on `iso::UNTINTED` above `night.wesl`.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<bevy::render::storage::ShaderBuffer>()
            .init_asset::<ModelMaterial>()
            .init_resource::<Anchors>()
            .add_systems(Update, dress);
        let (ghost_mat, plain_mat) =
            app.world_mut()
                .resource_scope(|world, anchors: Mut<Anchors>| {
                    let mut mats = world.resource_mut::<Assets<ModelMaterial>>();
                    (
                        mats.add(in_order(
                            StandardMaterial::default(),
                            &anchors,
                            Pass::Added(Layer::Objects),
                        )),
                        mats.add(in_order(
                            StandardMaterial::default(),
                            &anchors,
                            Pass::Added(Layer::Objects),
                        )),
                    )
                });
        let ghost_root = app.world_mut().spawn_empty().id();
        let ghost_mesh = app
            .world_mut()
            .spawn((ChildOf(ghost_root), MeshMaterial3d(plain_mat)))
            .id();
        app.world_mut().spawn(Shown {
            bearer: ghost_root,
            look: WarCry::new(1.0),
            facing: Quat::IDENTITY,
            ghosts: vec![Ghost {
                model: ghost_root,
                material: ghost_mat.clone(),
                dressed: false,
            }],
            burst_at: None,
            meshes: [Handle::default(), Handle::default()],
        });

        app.update();
        assert_eq!(
            app.world().get::<RenderLayers>(ghost_mesh),
            Some(&RenderLayers::layer(iso::UNTINTED))
        );
        assert_eq!(
            app.world()
                .get::<MeshMaterial3d<ModelMaterial>>(ghost_mesh)
                .map(|m| &m.0),
            Some(&ghost_mat)
        );
    }
}
