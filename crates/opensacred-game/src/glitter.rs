//! The glitter over the items lying on the ground and flying as they are thrown (#1382, #1477;
//! docs/re/items.md, "The glitter"; docs/re/drawing.md, "The liquid cells", "Buildings: masks and
//! layers"): every visible item of a type that glitters (`drops::Tables::glitters`) draws, as the
//! objects' draw calls `sdk_GLOW` (`0x408B70`), its sparks wandering about it
//! (`opensacred_rules::particles::glitter`): each a camera-facing square of `PARTICLE_SPARK04` in
//! a hue that turns, and over it a grey one of `PARTICLE_SPARK07`, both added to the frame and
//! not tinted by the night, except for items sunk under a liquid surface (`models::Sunk`), whose
//! sparks draw on the world camera in [`crate::blended::Layer::UnderLiquids`] at
//! [`crate::statics::UNDER_LIQUIDS_BACK`] depth so opaque water covers them (`0x62E410`,
//! `0x44B230`). The sparks of the options' detail (`settings::detail`: 3, 5 or 8 of them), and
//! each item's time its object's phase, a hundred milliseconds a step of its entity's index
//! (**hypothesis**: the original's object's id).
//!
//! The mouse events that neither hide nor blink (the cursed gold, #1587) draw the same squares
//! by `0x409D00` (`opensacred_rules::particles::event_sparks`): at their cell's centre on its
//! ground (docs/decisions/drawing.md, "Stash blinks and event sparks at cell ground height"),
//! brought toward the camera as a stash's blink is, with no phase, paused with the game
//! (docs/decisions/drawing.md, "Stash blinks and event sparks pause with the game").
//!
//! Each item's sparks lie at its place in the original's order of drawing, as its object draws
//! them (`fx::Orders::at` or `fx::Orders::sunk_at`, #2220), in the one mesh of all of them; an
//! event's at its cell's last place, after the cell's statics and objects, as its entry of the
//! kind `0x20` lies in the row walk (`0x62CF12`, `fx::Orders::after_statics`).

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::prelude::*;
use opensacred_rules::particles::{GLITTER_SPARKS, SPARK_GREY, SPARK_HALF, event_sparks, glitter};
use opensacred_rules::quests::Look;

use crate::blended::Layer;
use crate::drops::{Lying, Tables};
use crate::frame::Playing;
use crate::fx::{Orders, Quads, empty, layered, particle_material, particle_texture};
use crate::game::{AppState, Data};
use crate::iso;
use crate::models::Sunk;
use crate::stashes::Stash;

/// The textures of a spark's two squares.
const COLOURED: &str = "particle_spark04";
const GREY: &str = "particle_spark07";
/// The glitter's time runs at half the paused virtual clock's seconds
/// (docs/decisions/drawing.md, "Stash blinks and event sparks pause with the game"), each object's
/// ahead by its phase.
const RATE: f32 = 0.5;
const PHASE: f32 = 0.1 * RATE;
/// The world's units of a unit of the glitter's space, into which the draw halves the object's
/// point (`0x890670`, 0.5; seen: the sparks of this size and spread beside the original's).
const SPACE: f32 = 2.0;

/// A spark's offset `[across, along, up]` of the glitter's frame in the world: along the effects'
/// axes on the ground (`iso::fx_axes`) and up, at the glitter's scale (#2072).
fn space([across, along, up]: [f32; 3]) -> Vec3 {
    let (x, y) = iso::fx_axes();
    (x * across + y * along + Vec3::Y * up) * SPACE
}

/// The meshes of the sparks' coloured squares and of their grey ones: one untinted pair for dry
/// items and stashes, and one world-camera pair in [`Layer::UnderLiquids`] for items sunk under a
/// liquid surface (`0x62E410`, `0x44B230`; docs/re/drawing.md, "The liquid cells").
#[derive(Resource)]
struct Meshes {
    untinted: [Handle<Mesh>; 2],
    under_liquids: [Handle<Mesh>; 2],
}

/// Makes the glitter's meshes and their materials as a game starts; none where a texture is
/// missing.
fn begin(
    mut commands: Commands,
    data: Option<Res<Data>>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<crate::fx::Effect>>,
) {
    let Some(data) = data else {
        return;
    };
    let mut untinted = [Handle::default(), Handle::default()];
    let mut under_liquids = [Handle::default(), Handle::default()];
    for (slot, name) in [COLOURED, GREY].into_iter().enumerate() {
        let dry_mesh = meshes.add(empty());
        let sunk_mesh = meshes.add(empty());
        match particle_texture(&data.0.assets, &assets, name) {
            Some(image) => {
                commands.spawn((
                    Mesh3d(dry_mesh.clone()),
                    MeshMaterial3d(materials.add(particle_material(image.clone(), AlphaMode::Add))),
                    Transform::default(),
                    NoFrustumCulling,
                    RenderLayers::layer(iso::UNTINTED),
                    DespawnOnExit(AppState::InGame),
                ));
                commands.spawn((
                    Mesh3d(sunk_mesh.clone()),
                    MeshMaterial3d(materials.add(layered(
                        particle_material(image, AlphaMode::Add),
                        Layer::UnderLiquids,
                    ))),
                    Transform::default(),
                    NoFrustumCulling,
                    DespawnOnExit(AppState::InGame),
                ));
            }
            None => warn!("glitter: no texture {name}; the items do not glitter"),
        }
        untinted[slot] = dry_mesh;
        under_liquids[slot] = sunk_mesh;
    }
    commands.insert_resource(Meshes {
        untinted,
        under_liquids,
    });
}

/// Lays each visible glittering item's sparks out at the frame's time, and each mouse event's of
/// the sparks (`0x62AE90`, `0x62E410`, `0x44B230`).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system takes its queries as arguments"
)]
fn glitters(
    time: Res<Time>,
    handles: Option<Res<Meshes>>,
    tables: Option<Res<Tables>>,
    (mut meshes, orders): (ResMut<Assets<Mesh>>, Orders),
    (items, stashes): (
        Query<(
            Entity,
            &GlobalTransform,
            &Lying,
            Option<&InheritedVisibility>,
            Has<Sunk>,
        )>,
        Query<(&Stash, &Transform)>,
    ),
    settings: Option<Res<crate::settings::Settings>>,
) {
    let (Some(handles), Some(tables)) = (handles, tables) else {
        return;
    };
    // The sparks of the options' detail, 3, 5 or 8 (`0x408E06`, `0x409F96`).
    let sparks = GLITTER_SPARKS[usize::from(crate::settings::detail(settings.as_deref()))];
    let (mut coloured, mut grey) = (Quads::default(), Quads::default());
    let (mut under_coloured, mut under_grey) = (Quads::default(), Quads::default());
    let whole = (Vec2::ZERO, 1.0);
    // An item flying as it is thrown glitters too, an object drawn in the air (#1477).
    for (item, at, lying, visibility, sunk) in &items {
        if visibility.is_some_and(|visibility| !visibility.get()) {
            continue;
        }
        if !tables.glitters(lying.dropped.item) {
            continue;
        }
        let phase = f32::from(u16::try_from(item.index_u32() % 1000).unwrap_or(0)) * PHASE;
        let point = at.translation();
        let (mut own_coloured, mut own_grey) = (Quads::default(), Quads::default());
        for spark in glitter(time.elapsed_secs() * RATE + phase, sparks) {
            // The glitter's frame, its third coordinate up, at the world's scale.
            let centre = point + space(spark.offset);
            let [r, g, b] = spark.colour;
            own_coloured.push(centre, SPARK_HALF * SPACE, 0.0, whole, [r, g, b, 1.0]);
            own_grey.push(
                centre,
                spark.half * SPACE,
                0.0,
                whole,
                [SPARK_GREY, SPARK_GREY, SPARK_GREY, 1.0],
            );
        }
        // At the item's place in the order, the mesh's origin the world's (#2220); sunk items lie
        // under the liquid surface at `UNDER_LIQUIDS_BACK` on the world camera (`0x62E410`).
        let (order, dst_coloured, dst_grey) = if sunk {
            (orders.sunk_at(point), &mut under_coloured, &mut under_grey)
        } else {
            (orders.at(point), &mut coloured, &mut grey)
        };
        for (own, all) in [(own_coloured, dst_coloured), (own_grey, dst_grey)] {
            let mut own = own;
            own.in_order(order, Vec3::ZERO);
            all.append(own);
        }
    }
    let events = event_sparks(time.elapsed_secs() * RATE, sparks);
    // An event on a floor or without a function sparks not (`0x62CF12`, `0x62CF4C`).
    for (_, at) in stashes
        .iter()
        .filter(|(stash, _)| stash.has_function && stash.look == Look::Sparks && stash.floor == 0)
    {
        let point = crate::stashes::drawn_at(at);
        let (mut own_coloured, mut own_grey) = (Quads::default(), Quads::default());
        for spark in &events {
            let centre = point + space(spark.offset);
            let [r, g, b] = spark.colour;
            own_coloured.push(centre, SPARK_HALF * SPACE, 0.0, whole, [r, g, b, 1.0]);
            own_grey.push(
                centre,
                spark.half * SPACE,
                0.0,
                whole,
                [SPARK_GREY, SPARK_GREY, SPARK_GREY, 1.0],
            );
        }
        let order = orders.after_statics(at.translation);
        for (own, all) in [(own_coloured, &mut coloured), (own_grey, &mut grey)] {
            let mut own = own;
            own.in_order(order, Vec3::ZERO);
            all.append(own);
        }
    }
    for (handle, quads) in handles.untinted.iter().zip([coloured, grey]).chain(
        handles
            .under_liquids
            .iter()
            .zip([under_coloured, under_grey]),
    ) {
        quads.lay(&mut meshes, handle);
    }
}

/// The items' glitter.
pub struct GlitterPlugin;

impl Plugin for GlitterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), begin)
            .add_systems(Update, glitters.in_set(Playing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    use opensacred_rules::drops::{Dropped, Kind};

    fn dropped(item: u32) -> Dropped {
        Dropped {
            kind: Kind::Other,
            item,
            level: 1,
            key: 0,
            quality: 0,
            amount: 1,
            values: None,
            named: None,
            socketed: Vec::new(),
            name_key: 0,
            script: None,
        }
    }

    fn positions(meshes: &Assets<Mesh>, handle: &Handle<Mesh>) -> Vec<[f32; 3]> {
        match meshes
            .get(handle)
            .and_then(|mesh| mesh.attribute(Mesh::ATTRIBUTE_POSITION))
        {
            Some(VertexAttributeValues::Float32x3(points)) => points.clone(),
            _ => Vec::new(),
        }
    }

    #[test]
    fn hidden_items_emit_no_glitter_and_sunk_items_route_under_liquids() {
        // docs/re/drawing.md, "The liquid cells" & "Buildings: masks and layers" (`0x62E410`,
        // `0x44B230`, `0x62AE90`): hidden items emit no quads, while sunk items emit into the
        // under-liquids mesh pair shifted back by `UNDER_LIQUIDS_BACK`.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<bevy::render::storage::ShaderBuffer>()
            .init_resource::<crate::models::Anchors>()
            .insert_resource(Tables::of_items(&[]).with_glittering([100]))
            .add_systems(Update, glitters);

        let handles = {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            Meshes {
                untinted: [meshes.add(empty()), meshes.add(empty())],
                under_liquids: [meshes.add(empty()), meshes.add(empty())],
            }
        };
        let dry_coloured = handles.untinted[0].clone();
        let dry_grey = handles.untinted[1].clone();
        let sunk_coloured = handles.under_liquids[0].clone();
        let sunk_grey = handles.under_liquids[1].clone();
        app.insert_resource(handles);

        let point = Vec3::new(100.0, 0.0, 100.0);
        // Camera looking at `point`.
        app.world_mut().spawn((
            Camera3d::default(),
            GlobalTransform::from_translation(point - iso::forward() * iso::DISTANCE),
        ));

        // Hidden glittering item: must emit zero real quads (only `Quads::into_mesh`'s
        // zero-size placeholder quad at the origin).
        app.world_mut().spawn((
            GlobalTransform::from_translation(point),
            Lying {
                dropped: dropped(100),
                resting: true,
                level: None,
            },
            InheritedVisibility::HIDDEN,
        ));
        app.update();
        let meshes = app.world().resource::<Assets<Mesh>>();
        let placeholder = vec![[0.0; 3]; 4];
        assert_eq!(positions(meshes, &dry_coloured), placeholder);
        assert_eq!(positions(meshes, &dry_grey), placeholder);
        assert_eq!(positions(meshes, &sunk_coloured), placeholder);
        assert_eq!(positions(meshes, &sunk_grey), placeholder);

        // Spawn one visible dry item and one visible sunk item at the same point.
        app.world_mut().spawn((
            GlobalTransform::from_translation(point),
            Lying {
                dropped: dropped(100),
                resting: true,
                level: None,
            },
            InheritedVisibility::VISIBLE,
        ));
        app.world_mut().spawn((
            GlobalTransform::from_translation(point),
            Lying {
                dropped: dropped(100),
                resting: true,
                level: None,
            },
            InheritedVisibility::VISIBLE,
            Sunk,
        ));
        app.update();

        let meshes = app.world().resource::<Assets<Mesh>>();
        let expected_verts =
            usize::from(GLITTER_SPARKS[usize::from(crate::settings::detail(None))]) * 4;
        let dry_pts = positions(meshes, &dry_coloured);
        let sunk_pts = positions(meshes, &sunk_coloured);
        assert_eq!(dry_pts.len(), expected_verts);
        assert_eq!(positions(meshes, &dry_grey).len(), expected_verts);
        assert_eq!(sunk_pts.len(), expected_verts);
        assert_eq!(positions(meshes, &sunk_grey).len(), expected_verts);

        // Sunk quads are shifted further along `iso::forward()` by `UNDER_LIQUIDS_BACK` relative
        // to the dry item's quads at the same cell.
        let mean_depth = |pts: &[[f32; 3]]| {
            pts.iter()
                .map(|&p| Vec3::from_array(p).dot(iso::forward()))
                .sum::<f32>()
                / pts.len() as f32
        };
        let delta = mean_depth(&sunk_pts) - mean_depth(&dry_pts);
        assert!(
            (delta - crate::statics::UNDER_LIQUIDS_BACK).abs() < 100.0,
            "expected sunk depth shift near {}, got {delta}",
            crate::statics::UNDER_LIQUIDS_BACK
        );
    }

    #[test]
    fn text_only_stashes_emit_no_event_sparks() {
        // `0x62CF12` (#6793): a floor-0 `Look::Sparks` event with `has_function = false` emits
        // only `Quads::into_mesh`'s 4-vertex zero placeholder, while a functional one emits sparks.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<bevy::render::storage::ShaderBuffer>()
            .init_resource::<crate::models::Anchors>()
            .insert_resource(Tables::of_items(&[]))
            .add_systems(Update, glitters);

        let handles = {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            Meshes {
                untinted: [meshes.add(empty()), meshes.add(empty())],
                under_liquids: [meshes.add(empty()), meshes.add(empty())],
            }
        };
        let dry_coloured = handles.untinted[0].clone();
        let dry_grey = handles.untinted[1].clone();
        app.insert_resource(handles);

        let point = Vec3::new(100.0, 0.0, 100.0);
        app.world_mut().spawn((
            Camera3d::default(),
            GlobalTransform::from_translation(point - iso::forward() * iso::DISTANCE),
        ));
        app.world_mut().spawn((
            Stash {
                cell: (2, 2),
                floor: 0,
                has_function: false,
                text: "SIGN".into(),
                look: Look::Sparks,
                boxed: None,
            },
            Transform::from_xyz(point.x, 0.0, point.z),
        ));
        app.update();

        let placeholder = vec![[0.0; 3]; 4];
        let meshes = app.world().resource::<Assets<Mesh>>();
        assert_eq!(positions(meshes, &dry_coloured), placeholder);
        assert_eq!(positions(meshes, &dry_grey), placeholder);

        app.world_mut().spawn((
            Stash {
                cell: (3, 3),
                floor: 0,
                has_function: true,
                text: "GOLD".into(),
                look: Look::Sparks,
                boxed: None,
            },
            Transform::from_xyz(point.x, 0.0, point.z),
        ));
        app.update();
        let expected_verts =
            usize::from(GLITTER_SPARKS[usize::from(crate::settings::detail(None))]) * 4;
        let meshes = app.world().resource::<Assets<Mesh>>();
        assert_eq!(positions(meshes, &dry_coloured).len(), expected_verts);
        assert_eq!(positions(meshes, &dry_grey).len(), expected_verts);
    }
}
