//! The models' shadow dots (`0x407960`, #2377; docs/re/drawing.md, "The shadow dots", "The liquid
//! cells"): at the options' detail 0, where the original draws no model's shadow, `cObject3D`'s
//! draw (`0x44B230`, `0x44B776`) lays five dots of `SHADOWDOT.TGA` flat on the ground under each
//! creature that casts one, just behind its model in `blended::Layer::Shadows` (and in
//! `blended::Layer::UnderLiquids` for `models::Sunk`): one at its root (`__Root`), one halfway
//! from the root to each foot (`Bip01 R Foot`, `Bip01 L Foot`) and one at each foot, of half sides
//! 0.6, 0.4 and 0.27 times the type's size for the arrows' hits (`items.pak +0x14`, 50 for 0,
//! `0x428CE0`), black at an alpha of 80 (the vertices' colour `0x50000000`) times the texture's. A
//! dot at a foot that the model lacks lies at its root. Only creatures (`hero::Body` and
//! `npcs::Npc` without `npcs::Object`) receive dots; chests (`0x5C97B0`), arrows (`0x5BAF00`),
//! fliers (`0x41F7F0`) and effects' models draw none.

use bevy::camera::visibility::{NoFrustumCulling, VisibilitySystems};
use bevy::prelude::*;

use crate::arrows::Size;
use crate::blended::Layer;
use crate::frame::Playing;
use crate::fx::{Effect, LaidApart, Quads, empty, layered, particle_material, particle_texture};
use crate::game::{AppState, Data};
use crate::iso;
use crate::shadows::{Casts, Plane};

/// The dots' texture, `SHADOWDOT.TGA`.
const TEXTURE: &str = "SHADOWDOT";
/// The dots' alpha, the vertices' `0x50` of 255.
const ALPHA: f32 = 80.0 / 255.0;
/// The root's dot's half side, a share of the type's size, and how much smaller each next pair's
/// is.
const HALF: f32 = 0.6;
const SMALLER: f32 = 2.0 / 3.0;
/// The bones the dots lie under: the root and the right and the left foot.
const ROOT: &str = "__Root";
const FEET: [&str; 2] = ["Bip01 R Foot", "Bip01 L Foot"];

/// A caster's dots: the entity of their mesh, and the mesh.
#[derive(Component)]
struct Dots {
    entity: Entity,
    mesh: Handle<Mesh>,
}

/// The mesh of a caster's dots.
#[derive(Component)]
struct DotsMesh;

/// The dots' materials for dry (`Layer::Shadows`) and sunk (`Layer::UnderLiquids`) creatures.
#[derive(Clone)]
struct Materials {
    dry: Handle<Effect>,
    wet: Handle<Effect>,
}

impl Materials {
    /// The material for a creature that is `sunk` under a liquid's surface or dry.
    fn of(&self, sunk: bool) -> &Handle<Effect> {
        if sunk { &self.wet } else { &self.dry }
    }
}

/// The dots' materials, none where the texture is missing, made as first asked.
#[derive(Resource, Default)]
struct Look(Option<Option<Materials>>);

/// Whether the options' detail is the lowest, at which the dots stand for the shadows.
fn lowest(settings: Option<&crate::settings::Settings>) -> bool {
    crate::settings::detail(settings) == 0
}

/// Gives each creature that casts a shadow its dots at the lowest detail (`0x44B776`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their filters"
)]
fn make(
    mut commands: Commands,
    casters: Query<
        (Entity, Has<crate::models::Sunk>),
        (
            With<Casts>,
            Without<Dots>,
            Without<crate::npcs::Object>,
            Or<(With<crate::hero::Body>, With<crate::npcs::Npc>)>,
        ),
    >,
    settings: Option<Res<crate::settings::Settings>>,
    (data, assets, mut look): (Option<Res<Data>>, Res<AssetServer>, ResMut<Look>),
    (mut effects, mut meshes): (ResMut<Assets<Effect>>, ResMut<Assets<Mesh>>),
) {
    if !lowest(settings.as_deref()) || casters.is_empty() {
        return;
    }
    let materials = look
        .0
        .get_or_insert_with(|| {
            let image = data
                .as_ref()
                .and_then(|data| particle_texture(&data.0.assets, &assets, TEXTURE));
            if image.is_none() {
                warn!("shadow dots: no texture {TEXTURE}; the dots are not drawn");
            }
            image.map(|image| Materials {
                dry: effects.add(layered(
                    particle_material(image.clone(), AlphaMode::Blend),
                    Layer::Shadows,
                )),
                wet: effects.add(layered(
                    particle_material(image, AlphaMode::Blend),
                    Layer::UnderLiquids,
                )),
            })
        })
        .clone();
    let Some(materials) = materials else {
        return;
    };
    for (caster, sunk) in &casters {
        let mesh = meshes.add(empty());
        let entity = commands
            .spawn((
                DotsMesh,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(materials.of(sunk).clone()),
                Transform::default(),
                Visibility::Hidden,
                NoFrustumCulling,
                DespawnOnExit(AppState::InGame),
            ))
            .id();
        commands.entity(caster).insert(Dots { entity, mesh });
    }
}

/// Takes the dots away above the lowest detail.
fn unmake(
    mut commands: Commands,
    casters: Query<Entity, With<Dots>>,
    settings: Option<Res<crate::settings::Settings>>,
) {
    if lowest(settings.as_deref()) {
        return;
    }
    for caster in &casters {
        commands.entity(caster).remove::<Dots>();
    }
}

/// Despawns the mesh of the dots that a caster loses, or loses with it.
fn gone(removed: On<Remove<Dots>>, dots: Query<&Dots>, mut commands: Commands) {
    if let Ok(dots) = dots.get(removed.entity) {
        commands.entity(dots.entity).try_despawn();
    }
}

/// The dots' centres about a root at `root`, its feet at `feet`, flat on the ground, and their
/// half sides for the root's `half`: the root's, the two halfway to the feet, the feet's.
fn laid(root: Vec3, feet: [Vec3; 2], half: f32) -> [(Vec3, f32); 5] {
    let [right, left] = feet;
    let middle = half * SMALLER;
    let small = middle * SMALLER;
    [
        (root, half),
        (root + (right - root) * 0.5, middle),
        (root + (left - root) * 0.5, middle),
        (right, small),
        (left, small),
    ]
}

/// Lays each caster's dots under its root and its feet at its model's place in the order, just
/// behind the model, as the original draws them right before it (`0x44B776`, `0x407C3D`); hidden
/// with the caster, and moved to `Layer::UnderLiquids` while the caster is [`crate::models::Sunk`].
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn run(
    casters: Query<
        (
            Entity,
            &Dots,
            &GlobalTransform,
            &InheritedVisibility,
            Option<&Size>,
            Option<&Plane>,
            Has<crate::models::Sunk>,
        ),
        Without<DotsMesh>,
    >,
    mut placed: Query<
        (
            &mut Transform,
            &mut GlobalTransform,
            &mut Visibility,
            &mut MeshMaterial3d<Effect>,
        ),
        (With<DotsMesh>, LaidApart),
    >,
    (children, bones, worn): (
        Query<&Children>,
        Query<(&Name, &GlobalTransform)>,
        crate::making::Worn,
    ),
    look: Res<Look>,
    mut meshes: ResMut<Assets<Mesh>>,
    orders: crate::fx::Orders,
) {
    let s = iso::MODEL_SCALE;
    let (across, depth) = iso::fx_axes();
    let materials = look.0.as_ref().and_then(Option::as_ref);
    for (caster, dots, at, shown, size, plane, sunk) in &casters {
        let Ok((mut transform, mut global, mut visibility, mut material)) =
            placed.get_mut(dots.entity)
        else {
            continue;
        };
        visibility.set_if_neq(if shown.get() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(materials) = materials {
            let wanted = materials.of(sunk);
            if material.0 != *wanted {
                material.0 = wanted.clone();
            }
        }
        let origin = at.translation();
        // On the ground under a flyer aloft (`0x407C3D`), at its root's height otherwise.
        let place = plane.map_or(origin, |plane| origin.with_y(plane.0));
        // Flat on the ground at the dots' plane, about its place.
        let flat = |point: Vec3| Vec3::new(point.x - origin.x, 0.0, point.z - origin.z);
        let bone = |name: &str| crate::making::bone(caster, &[name], &children, (&bones, &worn));
        let root = bone(ROOT).map_or(Vec3::ZERO, flat);
        let feet = FEET.map(|foot| bone(foot).map_or(root, flat));
        let half = HALF * size.map_or(crate::arrows::size(0), |size| size.0) * s;
        let mut quads = Quads::default();
        for (centre, half) in laid(root, feet, half) {
            let (a, d) = (across * half, depth * half);
            quads.push_corners(
                [
                    centre - a - d,
                    centre + a - d,
                    centre + a + d,
                    centre - a + d,
                ],
                [Vec2::Y, Vec2::ONE, Vec2::X, Vec2::ZERO],
                [0.0, 0.0, 0.0, ALPHA],
            );
        }
        let fallback = || {
            if sunk {
                orders.sunk_at(place)
            } else {
                orders.at(place)
            }
        };
        quads.at_order(orders.under(caster).or_else(fallback), place);
        transform.translation = place;
        *global = GlobalTransform::from_translation(place);
        if let Some(mut mesh) = meshes.get_mut(&dots.mesh) {
            quads.into_mesh(&mut mesh);
        }
    }
}

/// The models' shadow dots at the lowest detail.
pub struct ShadowDotsPlugin;

impl Plugin for ShadowDotsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Look>()
            .add_observer(gone)
            .add_systems(
                Update,
                (make, unmake)
                    .chain()
                    .after(crate::frame::Step::Models)
                    .in_set(Playing)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(
                PostUpdate,
                run.after(TransformSystems::Propagate)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .in_set(Playing)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dots_lie_at_the_root_halfway_to_the_feet_and_at_the_feet() {
        let root = Vec3::ZERO;
        let feet = [Vec3::new(6.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -6.0)];
        let dots = laid(root, feet, 30.0);
        let centres = dots.map(|(centre, _)| centre);
        assert_eq!(
            centres,
            [
                root,
                Vec3::new(3.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, -3.0),
                feet[0],
                feet[1],
            ]
        );
        let halves = dots.map(|(_, half)| half);
        assert!((halves[0] - 30.0).abs() < 1e-5);
        assert!((halves[1] - 20.0).abs() < 1e-5 && (halves[2] - 20.0).abs() < 1e-5);
        assert!((halves[3] - 40.0 / 3.0).abs() < 1e-4);
    }

    #[test]
    fn make_gives_dots_only_to_creatures_and_not_stuck_arrows_or_effects() {
        use bevy::asset::AssetApp;
        use bevy::render::storage::ShaderBuffer;

        // docs/re/drawing.md, "The shadow dots" (`0x44B776`, `0x407960`): at detail 0 only
        // creatures (`hero::Body` and `npcs::Npc` without `npcs::Object`, alive or dead) receive
        // dots; objects, stuck arrows, weather fliers, and effect models never do.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<Effect>()
            .init_asset::<ShaderBuffer>()
            .insert_resource(crate::settings::Settings {
                graphics: crate::settings::Graphics {
                    detail: 0,
                    ..default()
                },
                ..default()
            })
            .add_systems(Update, make);
        let (dry, wet) = {
            let mut effects = app.world_mut().resource_mut::<Assets<Effect>>();
            (
                effects.add(layered(
                    particle_material(Handle::default(), AlphaMode::Blend),
                    Layer::Shadows,
                )),
                effects.add(layered(
                    particle_material(Handle::default(), AlphaMode::Blend),
                    Layer::UnderLiquids,
                )),
            )
        };
        app.insert_resource(Look(Some(Some(Materials { dry, wet }))));

        let hero = app
            .world_mut()
            .spawn((Casts, crate::hero::Body::standing()))
            .id();
        let npc = app
            .world_mut()
            .spawn((Casts, crate::npcs::Npc::for_test()))
            .id();
        let chest = app
            .world_mut()
            .spawn((
                Casts,
                crate::npcs::Npc::for_test(),
                crate::npcs::Object {
                    at: Vec3::ZERO,
                    level: None,
                },
            ))
            .id();
        let stuck_arrow = app
            .world_mut()
            .spawn((Casts, crate::arrows::Stuck::for_test()))
            .id();
        let effect_model = app.world_mut().spawn(Casts).id();

        app.update();
        assert!(app.world().get::<Dots>(hero).is_some());
        assert!(app.world().get::<Dots>(npc).is_some());
        assert!(app.world().get::<Dots>(chest).is_none());
        assert!(app.world().get::<Dots>(stuck_arrow).is_none());
        assert!(app.world().get::<Dots>(effect_model).is_none());
    }

    #[test]
    fn dots_use_shadow_and_under_liquid_layers_stay_behind_model_and_ignore_flyer_altitude_shift() {
        use bevy::asset::AssetApp;
        use bevy::mesh::VertexAttributeValues;
        use bevy::render::storage::ShaderBuffer;

        // docs/re/drawing.md, "The shadow dots" & "The liquid cells" (`0x44B776`, `0x407C3D`,
        // `0x62E410`): dry dots draw in `Layer::Shadows`, sunk dots in `Layer::UnderLiquids`,
        // depth stays strictly behind the model's front texels, and airborne flyers with
        // `Plane(0.0)` order at `origin.with_y(0.0)` without a backward altitude shift.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<Effect>()
            .init_asset::<ShaderBuffer>()
            .init_resource::<crate::models::Anchors>()
            .insert_resource(crate::settings::Settings {
                graphics: crate::settings::Graphics {
                    detail: 0,
                    ..default()
                },
                ..default()
            })
            .add_systems(Update, (make, run).chain());
        let (dry, wet) = {
            let mut effects = app.world_mut().resource_mut::<Assets<Effect>>();
            (
                effects.add(layered(
                    particle_material(Handle::default(), AlphaMode::Blend),
                    Layer::Shadows,
                )),
                effects.add(layered(
                    particle_material(Handle::default(), AlphaMode::Blend),
                    Layer::UnderLiquids,
                )),
            )
        };
        app.insert_resource(Look(Some(Some(Materials {
            dry: dry.clone(),
            wet: wet.clone(),
        }))));

        let pos = iso::ground(5.5, 5.5);
        let anchor = crate::models::place_of(pos);
        let (slot_dry, slot_sunk, slot_flyer) = {
            let mut anchors = app.world_mut().resource_mut::<crate::models::Anchors>();
            (
                anchors.set_test_slot(anchor, Vec4::ZERO),
                anchors.set_test_slot(
                    anchor,
                    Vec4::new(0.0, 0.0, crate::statics::UNDER_LIQUIDS_BACK, 0.0),
                ),
                anchors.set_test_slot(anchor, Vec4::ZERO),
            )
        };
        app.world_mut().spawn((
            Camera3d::default(),
            GlobalTransform::from_translation(pos - iso::forward() * iso::DISTANCE),
        ));

        let dry_npc = app
            .world_mut()
            .spawn((
                Casts,
                crate::npcs::Npc::for_test(),
                crate::models::Ordered::with_slot(slot_dry),
                GlobalTransform::from_translation(pos),
                InheritedVisibility::VISIBLE,
            ))
            .id();
        let sunk_npc = app
            .world_mut()
            .spawn((
                Casts,
                crate::npcs::Npc::for_test(),
                crate::models::Sunk,
                crate::models::Ordered::with_slot(slot_sunk),
                GlobalTransform::from_translation(pos),
                InheritedVisibility::VISIBLE,
            ))
            .id();
        let flyer = app
            .world_mut()
            .spawn((
                Casts,
                crate::npcs::Npc::for_test(),
                Plane(pos.y),
                crate::models::Ordered::with_slot(slot_flyer),
                GlobalTransform::from_translation(pos + Vec3::Y * 120.0),
                InheritedVisibility::VISIBLE,
            ))
            .id();

        app.update();
        let back = -iso::forward();
        let dot_info = |entity: Entity| {
            let dots = app.world().get::<Dots>(entity).expect("Dots");
            let mat = app
                .world()
                .get::<MeshMaterial3d<Effect>>(dots.entity)
                .expect("material")
                .0
                .clone();
            let tr = app
                .world()
                .get::<Transform>(dots.entity)
                .expect("transform")
                .translation;
            let mesh = app
                .world()
                .resource::<Assets<Mesh>>()
                .get(&dots.mesh)
                .unwrap();
            let Some(VertexAttributeValues::Float32x3(verts)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("missing positions");
            };
            let max_depth = verts
                .iter()
                .map(|v| (tr + Vec3::from_array(*v) - pos).dot(back))
                .fold(f32::NEG_INFINITY, f32::max);
            (mat, tr, max_depth)
        };

        let (dry_mat, dry_tr, dry_depth) = dot_info(dry_npc);
        let (sunk_mat, _, sunk_depth) = dot_info(sunk_npc);
        let (flyer_mat, flyer_tr, flyer_depth) = dot_info(flyer);
        assert_eq!(dry_mat, dry);
        assert_eq!(sunk_mat, wet);
        assert_eq!(flyer_mat, dry);
        assert_eq!(dry_tr, pos);
        assert_eq!(flyer_tr, pos);
        // Dot depth lies strictly behind the model's front texels at its cell place
        // (`CHAIN * PLACE = 0.0045 * 32.0 = 0.144`, shifted behind by `SQUEEZE * BODY = 0.20`).
        let model_sole_depth = 0.0045 * anchor.w;
        assert!(
            dry_depth < model_sole_depth - 0.15,
            "dry dots ({dry_depth}) must stay strictly behind model soles ({model_sole_depth})"
        );
        assert!(
            sunk_depth < dry_depth - 4000.0,
            "sunk dots ({sunk_depth}) must stay under liquids behind dry dots ({dry_depth})"
        );
        // Flyer at y = 120 with Plane(0.0) must match grounded creature depth without a 60-unit
        // backward shift.
        assert!(
            (flyer_depth - dry_depth).abs() < 1e-3,
            "flyer dots ({flyer_depth}) must match ground dots ({dry_depth}) with no altitude shift"
        );
    }
}
