//! The static objects of a sector (docs/02 §6.1): each object's sprite, its image as the converter
//! assembled it from pieces of atlases (#838), drawn with its top-left corner at the object's
//! screen position. The sector's sprites are read once when it is built and packed into pages, so
//! that filtering runs across the pieces' edges as within them.
//!
//! The original draws the ground, then the objects back to front. Here a sprite is a quad in the
//! plane of the screen, as flat as the original's, set at the depth of the centre of its cell at
//! height 0, so that the depth buffer orders the sprites and the hero among themselves as the
//! original orders them, by their cells whatever their heights; the ground lies behind all of
//! them (`terrain`), and the miniatures of the liquid cells between it and the liquids' surfaces
//! (`liquids`). Sprites at the same depth, those of one cell and those of the cells of one
//! diagonal, would fight; the shader brings each a little forward in the original's order of
//! drawing (`sprites.wesl`). An upper storey's floor lies in its plane, as the original's does,
//! and what its building's part draws after it stays in front of it ([`Standing`]), as do the
//! models standing on it ([`Floor`]). The sprites of one page share one mesh.
//! Miniatures (flag 0x20) are squares cut from their type's atlas, the miniatures of one atlas
//! one mesh; animated ones (flag 0x40) step via [`animate_miniatures`] and animated regular
//! sprites (`Items.pak +0x2C/+0x30`, docs/re/drawing.md, "Animated sprites") via
//! [`animate_sprites`], both on virtual time (docs/decisions/drawing.md, "Animated static sprites
//! pause with the game").
//!
//! The original blends a sprite by its alpha, after an alpha test (docs/re/drawing.md,
//! "Blending"). A mesh is drawn twice here (docs/decisions/drawing.md, "Sprites' opaque and
//! translucent texels apart"): its opaque texels through the depth buffer, then the others blended
//! over what lies behind them, with the blended things of its layer (`blended`), its quads far to
//! near; a sprite of a fading type's translucent texels a mesh of its own, ordered by its place
//! ([`sprite_mesh`], #3866). A light source's miniature (type flag `0x20000`, the lamps) carries a glow, a quad of
//! `PARTICLE_GLOW01` three times its size about it, which `daynight` shows by night (`0x62FF60`,
//! docs/re/daynight.md).
//!
//! A static of a type that casts a shadow has a quad of a cell of the shadow atlas
//! (`SHADOW_TREE00`) at its foot, in list 1 or right before its sprite (docs/re/drawing.md, "The
//! statics' shadows"): blended, through the materials of [`StaticShadows`], which the night fades.
//!
//! The trees and the walls of type 25, the sprites of a type of bit [`FADES`], fade about the
//! hero and the creatures about it when they are drawn after them, as the original's do
//! ([`Fade`], `fade_points`, `sprites.wesl`).

use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result};
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::RenderLayers;
use bevy::core_pipeline::core_3d::{Transparent3d, TransparentSortingInfo3d};
use bevy::math::DVec3;
use bevy::mesh::{
    Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology, VertexFormat,
};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin};
use bevy::prelude::{
    Added, AlphaMode, App, Asset, AssetServer, Assets, ChildOf, Commands, Entity, FromWorld,
    Handle, Image, IntoScheduleConfigs, Mesh, Mesh3d, MeshMaterial3d, Plugin, Query,
    RemovedComponents, Res, ResMut, Resource, Startup, Time, Transform, TypePath, Update, Vec2,
    Vec3, Vec4, Visibility,
};
use bevy::render::render_phase::{PhaseItem as _, ViewSortedRenderPhases, sort_phase_system};
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, CompareFunction,
    Extent3d, RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureDimension,
    TextureFormat,
};
#[cfg(any(test, not(feature = "webgl")))]
use bevy::render::storage::ShaderBuffer;
use bevy::render::sync_world::MainEntity;
use bevy::render::view::ExtractedView;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::shader::ShaderRef;
use opensacred_data::texture;
use opensacred_data::world::{
    SIDE, SPRITE_ALIGN, SPRITE_LEVELS, Sector, Shadow, Sprite, SpriteAnimation, Sprites,
    StaticObject, World, sprite_image,
};

use crate::blended::{self, Layer};
use crate::fixed_step::LoadTracked as _;
use crate::parallel::{self, Spread};
use crate::sectors::Staged;
use crate::slots::Records;
use crate::{buildings, files, iso, liquids};

/// The texture of a batch: an atlas, relative to the asset directory, a page of the sector's
/// sprites, or the shadow atlas, whose materials [`StaticShadows`] holds.
#[derive(Clone)]
enum BatchTexture {
    Atlas(String),
    Page(usize),
    Shadows,
}

/// The quads of one atlas or page in one layer of the blended things.
struct Batch {
    texture: BatchTexture,
    /// Parts of a building's: the building and their mask (see [`part_of`]).
    part: Option<(buildings::Anchor, u8)>,
    layer: Layer,
    /// Drain-state gating for miniatures on material-13 liquid cells (`liquids::DRAINED`):
    /// `Some(false)` is the wet underwater batch (`liquids::Drains`), `Some(true)` is the dry
    /// list-0 batch (`liquids::Drained`), and `None` is unconditional.
    drain: Option<bool>,
    /// Animation parameters for flag-`0x40` miniature batches, or `None` for still batches.
    anim: Option<MiniatureAnim>,
    /// Pixel dimensions of the batch's texture, used to shift animated miniature UVs.
    atlas_size: Vec2,
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    anchors: Vec<[f32; 4]>,
    sources: Vec<[f32; 4]>,
    screens: Vec<[f32; 2]>,
    fades: Vec<f32>,
    floors: Vec<[f32; 4]>,
    footprints: Vec<[f32; 2]>,
    /// Whether a quad of the batch stands on an upper storey's floor ([`Standing`]).
    on_floor: bool,
    /// Each quad's [`nearness`], first vertex and whether its sprite is of a fading type, until
    /// the indices take their order.
    quads: Vec<(f64, u32, bool)>,
    indices: Vec<u32>,
    /// The quads of the sprites of no fading type, which the translucent pass draws as one mesh.
    fringe: Vec<u32>,
    /// The first vertices of each sprite's quads of a fading type, far to near, each sprite's
    /// translucent texels a mesh of its own ([`sprite_mesh`], #3866).
    sprites: Vec<Vec<u32>>,
    /// Its sprites of a fading type, for the points' first ([`Fading`]).
    fading: Vec<Faded>,
}

/// What places a vertex's sprite in depth (`sprites.wesl`): the centre of its cell at height 0
/// and its draw list's depth, and its object's place in the cell's chain.
pub const ATTRIBUTE_ANCHOR: MeshVertexAttribute = MeshVertexAttribute::new(
    "SpriteAnchor",
    0x5350_5249_5445_4143,
    VertexFormat::Float32x4,
);

/// The texels of the atlas that a vertex's piece may sample: its first column and row, and its
/// last (`sprites.wesl`).
pub const ATTRIBUTE_SOURCE: MeshVertexAttribute = MeshVertexAttribute::new(
    "SpriteSource",
    0x5350_5249_5445_5352,
    VertexFormat::Float32x4,
);

/// Where a vertex lies on the original's screen, in its pixels at zoom 1 (`48 (cx − cy)`,
/// `24 (cx + cy)` less the height): the shader places the vertex on screen from it, so that two
/// sprites whose edges meet at one pixel of the original meet on screen too (`sprites.wesl`).
/// The world position, worked out from the sprite's own cell, rounds apart from its neighbour's
/// by a sixteenth of a unit at the world's coordinates, and a column of pixels between two
/// abutting floors could fall in neither (#113).
pub const ATTRIBUTE_SCREEN: MeshVertexAttribute = MeshVertexAttribute::new(
    "SpriteScreen",
    0x5350_5249_5445_5343,
    VertexFormat::Float32x2,
);

/// Whether a vertex's sprite fades about the hero, 1 or 0: a sprite of a type of bit [`FADES`]
/// (`sprites.wesl`, [`Fade`]).
pub const ATTRIBUTE_FADE: MeshVertexAttribute =
    MeshVertexAttribute::new("SpriteFade", 0x5350_5249_5445_4644, VertexFormat::Float32);

/// For a sprite standing on an upper storey's floor ([`Standing`]), the place of the floor's
/// plane at the vertex's point, brought a little forward: the sprite lies no further back than
/// that over the floor (`sprites.wesl`). A vertex's own anchor for any other sprite.
pub const ATTRIBUTE_FLOOR: MeshVertexAttribute = MeshVertexAttribute::new(
    "SpriteFloor",
    0x5350_5249_5445_464C,
    VertexFormat::Float32x4,
);

/// For a sprite standing on an upper storey's floor, where the ground point under the floor's
/// point at the vertex lies in the cells of the floor's part, from 0 to 1 along each axis inside
/// them (`sprites.wesl`); −1 for any other sprite.
pub const ATTRIBUTE_FOOTPRINT: MeshVertexAttribute = MeshVertexAttribute::new(
    "SpriteFootprint",
    0x5350_5249_5445_4650,
    VertexFormat::Float32x2,
);

/// The shader of [`SpriteMaterial`], embedded in the binary.
const SHADER: &str = "embedded://opensacred_game/sprites.wesl";

/// The material of the sprites of one atlas or page in one of their two passes: unlit, each
/// sprite brought a little forward in the original's order of drawing (`sprites.wesl`).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(SpriteKey)]
pub struct SpriteMaterial {
    #[texture(0)]
    pub atlas: Handle<Image>,
    /// What the texels are multiplied by: white, but for the statics' shadows, whose alpha the
    /// night takes away (`daynight::shadows`).
    #[uniform(1)]
    pub tint: Vec4,
    /// What the sprites of the types of bit [`FADES`] fade about ([`Fade`]), shared.
    #[cfg_attr(not(feature = "webgl"), storage(2, read_only))]
    #[cfg_attr(
        feature = "webgl",
        texture(2, sample_type = "float", filterable = false)
    )]
    pub fade: Handle<Records>,
    /// Resolved per-pixel dry shadow coverage (`shadows::FRINGE_COVERAGE`, `Rg8Unorm`), read by
    /// [`Pass::Fringe`] in [`Layer::Objects`] (#6198).
    #[texture(3, filterable = false)]
    pub shadow_coverage: Handle<Image>,
    /// Single-sampled `Depth32Float` depth of the nearest dry shadow (`shadows::FRINGE_DEPTH`),
    /// compared against each [`Pass::Fringe`] fragment's depth (#6198).
    #[cfg_attr(not(feature = "webgl"), texture(4, sample_type = "depth"))]
    #[cfg_attr(
        feature = "webgl",
        texture(4, sample_type = "float", filterable = false)
    )]
    pub shadow_depth: Handle<Image>,
    /// Frame UV and texel shift `(du_uv, dv_uv, du_px, dv_px)` for flag-`0x40` animated miniatures
    /// ([`animate_miniatures`]), or zero for still sprites and miniatures.
    #[uniform(5)]
    pub frame_offset: Vec4,
    pub pass: Pass,
    /// Whether the texels go through the original's alpha test first: a sprite's do, a
    /// miniature's do not (docs/re/drawing.md, "Blending").
    pub alpha_test: bool,
    /// Whether some of the sprites stand on an upper storey's floor ([`Standing`]): their
    /// fragments then take their depth from the shader, which keeps them in front of the floor.
    pub on_floor: bool,
    /// Whether it draws the statics' shadows ([`StaticShadows`]), whose black keeps the frame's
    /// alpha as it is (#3693).
    pub shadow: bool,
}

/// The texels of its sprites that a [`SpriteMaterial`] draws.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pass {
    /// The opaque ones, through the depth buffer.
    Body,
    /// The others, blended by their alpha over what lies behind them, in their layer of the
    /// blended things.
    Fringe(Layer),
    /// Those of the fading sprites that a point fades and [`Pass::Fringe`] draws, into the veil
    /// over the untinted effects (`veil`, #3851): the nearest one's place toward the camera at
    /// each texel, the greatest, and the product of what each lets through.
    Veil,
}

/// What the pipeline of a [`SpriteMaterial`] depends on.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpriteKey {
    fringe: bool,
    fringe_shadow: bool,
    veil: bool,
    alpha_test: bool,
    on_floor: bool,
    shadow: bool,
}

impl From<&SpriteMaterial> for SpriteKey {
    fn from(material: &SpriteMaterial) -> Self {
        Self {
            fringe: matches!(material.pass, Pass::Fringe(_)),
            fringe_shadow: matches!(material.pass, Pass::Fringe(Layer::Objects))
                && !material.shadow,
            veil: material.pass == Pass::Veil,
            alpha_test: material.alpha_test,
            on_floor: material.on_floor,
            shadow: material.shadow,
        }
    }
}

impl Material for SpriteMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        match self.pass {
            Pass::Body => AlphaMode::Opaque,
            Pass::Fringe(_) | Pass::Veil => AlphaMode::Blend,
        }
    }

    fn depth_bias(&self) -> f32 {
        match self.pass {
            Pass::Body | Pass::Veil => 0.0,
            Pass::Fringe(layer) => layer.bias(),
        }
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
            ATTRIBUTE_ANCHOR.at_shader_location(2),
            ATTRIBUTE_SOURCE.at_shader_location(3),
            ATTRIBUTE_SCREEN.at_shader_location(4),
            ATTRIBUTE_FADE.at_shader_location(5),
            ATTRIBUTE_FLOOR.at_shader_location(6),
            ATTRIBUTE_FOOTPRINT.at_shader_location(7),
        ])?];
        descriptor.primitive.cull_mode = None;
        let SpriteKey {
            fringe,
            fringe_shadow,
            veil,
            alpha_test,
            on_floor,
            shadow,
        } = key.bind_group_data;
        if let Some(fragment) = descriptor.fragment.as_mut() {
            if shadow {
                blended::keep_alpha(fragment);
            }
            // In both passes, which take the texels that the test leaves.
            if alpha_test {
                fragment.shader_defs.push("ALPHA_TEST".into());
            }
            if fringe {
                fragment.shader_defs.push("FRINGE".into());
            }
            if fringe_shadow {
                fragment.shader_defs.push("FRINGE_SHADOW".into());
            }
            // Writing the depth turns the early depth test off: only for the sprites that need it.
            let entry = if veil {
                "fragment_veil"
            } else if on_floor {
                "fragment_on_floor"
            } else {
                "fragment"
            };
            fragment.entry_point = Some(entry.into());
            // The veil keeps the greatest place toward the camera, the nearest texel's, and the
            // product of what each lets through.
            if veil && let Some(Some(target)) = fragment.targets.first_mut() {
                target.blend = Some(BlendState {
                    color: BlendComponent {
                        src_factor: BlendFactor::One,
                        dst_factor: BlendFactor::One,
                        operation: BlendOperation::Max,
                    },
                    alpha: BlendComponent {
                        src_factor: BlendFactor::Zero,
                        dst_factor: BlendFactor::SrcAlpha,
                        operation: BlendOperation::Add,
                    },
                });
            }
        }
        if veil && let Some(depth) = descriptor.depth_stencil.as_mut() {
            // Every faded texel, whatever lies before it: the blends do not depend on the order.
            depth.depth_compare = Some(CompareFunction::Always);
            depth.depth_write_enabled = Some(false);
        }
        if fringe {
            // Only nearer than the depth there: the sprite's own opaque texels, which the first
            // pass drew at the same depth, are passed over before the shader runs.
            if let Some(depth) = descriptor.depth_stencil.as_mut() {
                depth.depth_compare = Some(CompareFunction::Greater);
            }
        }
        Ok(())
    }
}

/// The anchor of a fading sprite's own translucent mesh ([`sprite_mesh`]), by which
/// [`sort_fading`] orders its [`Transparent3d`] item in the shader's exact draw order
/// (`order.wesl`).
#[derive(bevy::prelude::Component, Clone, Copy, Debug)]
struct SpriteOrder {
    /// The sprite's anchor (`ATTRIBUTE_ANCHOR`): cell centre at height 0 and list depth, plus its
    /// chain place in `w`.
    anchor: [f32; 4],
}

/// The anchors of live fading sprites' translucent meshes in the render world, keyed by their
/// main-world entity.
#[derive(Resource, Default)]
struct SpriteOrders(HashMap<MainEntity, [f32; 4]>);

/// Syncs added and despawned [`SpriteOrder`] components into [`SpriteOrders`] in the render world.
fn extract_sprite_orders(
    mut orders: ResMut<SpriteOrders>,
    added: Extract<Query<(Entity, &SpriteOrder), Added<SpriteOrder>>>,
    mut removed: Extract<RemovedComponents<SpriteOrder>>,
) {
    for entity in removed.read() {
        orders.0.remove(&MainEntity::from(entity));
    }
    for (entity, order) in &added {
        orders.0.insert(MainEntity::from(entity), order.anchor);
    }
}

/// Total-order wrapper for `f64` phase sort keys (`f64::total_cmp`).
#[derive(Clone, Copy)]
struct SortKey(f64);

impl PartialEq for SortKey {
    fn eq(&self, other: &Self) -> bool {
        self.0.total_cmp(&other.0).is_eq()
    }
}

impl Eq for SortKey {}

impl PartialOrd for SortKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SortKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

/// The `f64` back-to-front sort key of a [`Transparent3d`] item for a view at `cam_pos` with
/// screen-space `back` (`-forward`) and `right` axes: a fading sprite (`anchor`) uses the exact
/// `order::toward` formula (`order.wesl`, [`ACROSS`] and [`CHAIN`]) without sector-boundary jumps
/// or `f32` quantisation at `Layer::Objects.bias()`; any other item keeps `depth_bias` plus its
/// `mesh_center`'s view-space depth in `f64`.
fn sort_key(
    sorting_info: TransparentSortingInfo3d,
    anchor: Option<[f32; 4]>,
    cam_pos: DVec3,
    back: DVec3,
    right: DVec3,
) -> f64 {
    match sorting_info {
        TransparentSortingInfo3d::AlwaysOnTop => f64::NEG_INFINITY,
        TransparentSortingInfo3d::Sorted {
            mesh_center,
            depth_bias,
        } => {
            let depth = match anchor {
                Some([x, y, z, chain]) => {
                    let looked_at = cam_pos - back * f64::from(iso::DISTANCE);
                    let relative = DVec3::new(f64::from(x), f64::from(y), f64::from(z)) - looked_at;
                    -f64::from(iso::DISTANCE)
                        + relative.dot(back)
                        + ACROSS * relative.dot(right)
                        + CHAIN * f64::from(chain)
                }
                None => (mesh_center.as_dvec3() - cam_pos).dot(back),
            };
            f64::from(depth_bias) + depth
        }
    }
}

/// Re-sorts each view's [`Transparent3d`] phase that holds fading sprites in `f64` by [`sort_key`]
/// so [`Pass::Fringe`] agrees with [`Pass::Body`]'s depth order (`order.wesl`) across sector
/// boundaries, diagonals and cell chains.
fn sort_fading(
    views: Query<&ExtractedView>,
    orders: Res<SpriteOrders>,
    mut phases: ResMut<ViewSortedRenderPhases<Transparent3d>>,
) {
    if orders.0.is_empty() {
        return;
    }
    for view in &views {
        let Some(phase) = phases.get_mut(&view.retained_view_entity) else {
            continue;
        };
        if phase.items.len() <= 1
            || !phase
                .items
                .values()
                .any(|item| orders.0.contains_key(&item.main_entity()))
        {
            continue;
        }
        let cam_pos = view.world_from_view.translation().as_dvec3();
        let back = view.world_from_view.back().as_dvec3();
        let right = view.world_from_view.right().as_dvec3();
        phase.items.sort_by_cached_key(|_, item| {
            let anchor = orders.0.get(&item.main_entity()).copied();
            SortKey(sort_key(item.sorting_info, anchor, cam_pos, back, right))
        });
    }
}

/// Frame index of an animated regular static sprite at `ms` milliseconds (`0x630290`,
/// `0x62E672`; docs/re/drawing.md, "Animated sprites"): each frame holds for `delay * 10` ms,
/// looping over `frames` consecutive `mixed.pak` sprites. Driven from the game's virtual time so
/// pausing stops the animation (docs/decisions/drawing.md, "Animated static sprites pause with
/// the game").
fn sprite_frame(ms: u128, frames: u16, delay: u8) -> Option<u16> {
    if frames <= 1 || delay == 0 {
        return None;
    }
    let step_ms = u128::from(delay) * 10;
    u16::try_from((ms / step_ms) % u128::from(frames)).ok()
}

/// One pre-baked frame quad of an animated regular static sprite inside an [`AnimatedBatch`].
#[derive(Clone, Copy, Debug)]
struct AnimatedSlot {
    /// Place in the draw order ([`nearness`]), sorted far to near at build time.
    near: f64,
    /// First vertex index of this quad in the batch's mesh (`first..first + 4`).
    first: u32,
    /// Index into [`AnimatedSprites::cycles`].
    cycle: u16,
    /// Frame index (`0..frames`) at which this quad is shown.
    frame: u16,
}

/// One batch of animated regular static sprites sharing a sprite page, building part, layer and
/// drain state: every frame's vertices live in `batch` once, and [`animate_sprites`] rewrites the
/// shared mesh's triangle indices whenever a cycle advances.
struct AnimatedBatch {
    batch: Batch,
    slots: Vec<AnimatedSlot>,
    /// Distinct `(frames, delay)` cycles referenced by `slots`.
    cycles: Vec<(u16, u8)>,
}

/// Drives one spawned [`AnimatedBatch`]'s shared mesh (`Pass::Body` and `Pass::Fringe`), rewriting
/// its triangle indices only when a cycle's active frame changes on the game's virtual time
/// (docs/decisions/drawing.md, "Animated static sprites pause with the game").
#[derive(bevy::prelude::Component)]
struct AnimatedSprites {
    mesh: Handle<Mesh>,
    slots: Vec<AnimatedSlot>,
    cycles: Vec<(u16, u8)>,
    /// Last frame shown per entry in `cycles`; empty until synced on the first frame.
    shown: Vec<u16>,
}

/// Triangle indices of the animated quads active for `shown` (one frame per cycle), in far-to-near
/// order; a single degenerate triangle when none is active on this page so the renderer never sees
/// an empty index buffer (#1203).
fn active_indices(slots: &[AnimatedSlot], shown: &[u16]) -> Vec<u32> {
    let mut indices = Vec::new();
    for slot in slots {
        if shown.get(usize::from(slot.cycle)).copied() == Some(slot.frame) {
            let first = slot.first;
            indices.extend([first, first + 2, first + 1, first, first + 3, first + 2]);
        }
    }
    if indices.is_empty() {
        indices.extend([0, 0, 0]);
    }
    indices
}

/// Advances animated regular static sprites on the game's virtual time (`0x630290`, `0x62E672`;
/// docs/decisions/drawing.md, "Animated static sprites pause with the game").
fn animate_sprites(
    time: Res<Time>,
    mut animated: Query<&mut AnimatedSprites>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let ms = time.elapsed().as_millis();
    for mut group in &mut animated {
        let up_to_date = group.shown.len() == group.cycles.len()
            && group
                .cycles
                .iter()
                .enumerate()
                .all(|(i, &(frames, delay))| {
                    group.shown[i] == sprite_frame(ms, frames, delay).unwrap_or(0)
                });
        if up_to_date {
            continue;
        }
        let AnimatedSprites {
            mesh,
            slots,
            cycles,
            shown,
        } = &mut *group;
        shown.clear();
        for &(frames, delay) in cycles.iter() {
            shown.push(sprite_frame(ms, frames, delay).unwrap_or(0));
        }
        let Some(mut mesh) = meshes.get_mut(&*mesh) else {
            continue;
        };
        mesh.insert_indices(Indices::U32(active_indices(slots, shown)));
    }
}

/// The sprites' material and its shader.
pub struct StaticsPlugin;

impl Plugin for StaticsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "sprites.wesl");
        app.add_plugins(MaterialPlugin::<SpriteMaterial>::default())
            .init_resource::<Fade>()
            .add_systems(Startup, make_shadows)
            .add_systems(
                Update,
                (
                    animate_miniatures,
                    animate_sprites.after(crate::frame::Step::Sectors),
                )
                    .in_set(crate::frame::Playing),
            );
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .init_resource::<SpriteOrders>()
                .add_systems(ExtractSchedule, extract_sprite_orders)
                .add_systems(
                    Render,
                    sort_fading
                        .after(sort_phase_system::<Transparent3d>)
                        .in_set(RenderSystems::PhaseSort),
                );
        }
    }
}

/// The sprite meshes of a sector, built on the CPU, and the pages of its sprites.
#[derive(Default)]
pub struct Statics {
    batches: Vec<Batch>,
    animated: Vec<AnimatedBatch>,
    pages: Vec<Staged>,
    /// The floors that the quads of the buildings' parts stand on, for the models.
    floors: Vec<Floor>,
    /// The glows over the light sources' miniatures, for [`spawn_glows`].
    pub glows: Vec<Glows>,
    pub objects: usize,
    pub drawn: usize,
}

impl Statics {
    /// Its sprites' pages, which may go to the render world ahead of it (`sectors`).
    pub fn staged(&mut self) -> impl Iterator<Item = &mut Staged> {
        self.pages.iter_mut()
    }
}

/// The glows over the light sources' miniatures of a building's part, or of none.
pub struct Glows {
    part: Option<(buildings::Anchor, u8)>,
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

/// The glows' material, one for all (`daynight::glow` keeps its colour by the night).
#[derive(Resource)]
pub struct Glow(pub Handle<blended::Veiled>);

/// The type flag of the light sources (`items.pak +0x00`), whose miniatures glow.
const LIGHT: u32 = 0x2_0000;
/// How far forward a glow comes, in world units, past the sprites of its cell (`sprites.wesl`
/// brings them forward a few units at most; docs/decisions/drawing.md, "Effects dimmed by the
/// faded sprites before them"): over its own lamp, under the next diagonal's.
const GLOW_FORWARD: f32 = 8.0;

/// `dir/relative` with `..` resolved, relative to `root`, with `/` separators.
fn asset_path(root: &Path, dir: &Path, relative: &str) -> Result<String> {
    let mut path = PathBuf::new();
    for component in dir.join(relative).components() {
        match component {
            Component::ParentDir => {
                path.pop();
            }
            other => path.push(other),
        }
    }
    let relative = path
        .strip_prefix(root)
        .with_context(|| format!("{} lies outside {}", path.display(), root.display()))?;
    Ok(relative.to_string_lossy().replace('\\', "/"))
}

/// Width and height of a texture, from its header.
fn texture_size(path: &Path) -> Result<(f32, f32)> {
    let mut file = files::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut header = [0; texture::HEADER];
    file.read_exact(&mut header)
        .with_context(|| format!("reading {}", path.display()))?;
    let (width, height) =
        texture::size(&header).with_context(|| format!("reading {}", path.display()))?;
    Ok((width as f32, height as f32))
}

/// The objects and their children, depth first.
fn flatten<'a>(objects: &'a [StaticObject], out: &mut Vec<&'a StaticObject>) {
    for object in objects {
        out.push(object);
        flatten(&object.children, out);
    }
}

/// Reads the sprite table, `world/sprites.bin`.
pub fn read_sprites(assets: &Path) -> Result<Sprites> {
    let table = assets
        .join("world")
        .join(opensacred_data::world::SPRITES_FILE);
    let data = files::read(&table).with_context(|| format!("reading {}", table.display()))?;
    Sprites::decode(&data).with_context(|| format!("decoding {}", table.display()))
}

/// Flags of objects the original does not draw with the world's art (`0x0062AE90`, openheilig).
pub(crate) const HIDDEN: u32 = 0x290;
/// The object flag of a building's parts of list 3 that the building's state chooses by their
/// mask (docs/re/drawing.md).
const BUILDING_PART: u32 = 0x8;

/// The building and the mask of `object`, if it is a part of a building: in a building's cell,
/// an object flagged [`BUILDING_PART`] or of a type of lists 0, 2 and 4 ([`UNDERLAY`],
/// [`OVERLAY`]), whatever its flags. The client draws it only while its building's state is its
/// mask (`0x62AE90`): the shells have mask 1, the rooms cut open and their furniture the masks
/// above, and the miniatures under a building mask 0, which no state shows.
pub(crate) fn part_of(object: &StaticObject, sector: &Sector) -> Option<(buildings::Anchor, u8)> {
    if object.flags & BUILDING_PART == 0 && object.type_flags & (UNDERLAY | OVERLAY) == 0 {
        return None;
    }
    buildings::anchor(sector, usize::from(object.cell)).map(|building| (building, object.mask))
}
/// A miniature: a square of its type's atlas instead of a sprite.
pub(crate) const MINIATURE: u32 = 0x20;
/// An animated miniature: a grid of frames, rotated.
pub(crate) const ANIMATED: u32 = 0x40;
/// The side of a miniature atlas, fixed in the original (openheilig).
pub(crate) const MINIATURE_ATLAS: f32 = 256.0;
/// The bits of an object type's flags (its `items.pak` record `+0x00` as a u32) that put its
/// objects in the original's draw lists other than 3 (LGP `sub_80E0E96`, openheilig): `0x4`
/// under the ordinary sprites, in list 0 for a miniature or an object of mask 1, in list 2 for
/// the rest; `0x800000` in list 4, over them.
const UNDERLAY: u32 = 0x4;
const OVERLAY: u32 = 0x80_0000;
/// How far back along the line of sight the objects of lists 0, 1 (the statics' shadows) and 2
/// go (docs/decisions/drawing.md, "Sprites ordered through the depth buffer"): under the sprites
/// of list 3 and the hero, above the ground, their order within a list unchanged, each list a
/// thousand units (30 diagonals) from the next.
pub const LIST_0_BACK: f32 = 4_000.0;
pub const LIST_1_BACK: f32 = 3_000.0;
pub const LIST_2_BACK: f32 = 2_000.0;
const _: () = assert!(LIST_2_BACK < LIST_1_BACK && LIST_1_BACK < LIST_0_BACK);
/// How far back the miniatures of list 0 in a liquid cell go: the original draws them before
/// the liquids' surfaces (`0x62E410`, docs/re/drawing.md), so they lie between the ground and the
/// surfaces (`liquids::BACK`), their order among themselves that of list 0. A quad stands in the
/// plane of the screen while the bed and the surface slope away under it, a unit and a third
/// nearer per pixel down the screen: the margins hold for the tallest of these miniatures, from
/// 68 pixels above their cell's centre to 139 below, over a bed up to 61 pixels off their cell's
/// height, their cells from 67.5 pixels below height 0, where the anchors lie, to 25 above: a
/// pixel of its cell's height takes a quad 0.46 units further back (counted on the sector files
/// 2026-10-18).
pub const UNDER_LIQUIDS_BACK: f32 = 4_600.0;
/// How far forward the objects of list 4 come: over the sprites of list 3 around them and the
/// characters among them, as the original's list 4 always covers the hero (docs/re/drawing.md,
/// "The trees about the heroes"), and the FX objects of list 4 (`fx`, #3286).
pub const LIST_4_FORWARD: f32 = 1_000.0;

/// The original's order of drawing as the sprites' shader has it (`order.wesl`): how far forward
/// a place comes per world unit its cell lies right, and per place in its cell's chain.
const ACROSS: f64 = 0.002;
const CHAIN: f64 = 0.0045;

/// How near the camera the place `anchor` lies in the order, as the sprites' shader puts it up to
/// a constant (`order.wesl`): a batch's quads go far to near, so that each one's blended texels
/// lie over those behind them.
pub(crate) fn nearness(anchor: [f32; 4]) -> f64 {
    let [x, y, z, chain] = anchor.map(f64::from);
    let at = DVec3::new(x, y, z);
    at.dot(-iso::forward().as_dvec3()) + ACROSS * at.dot(iso::right().as_dvec3()) + CHAIN * chain
}

/// The width of a page of a sector's sprites, and the most it grows to before another begins.
const PAGE: usize = 2048;
const _: () = assert!(PAGE.is_multiple_of(SPRITE_ALIGN));

/// Where a quad's texels come from: a miniature's atlas, a page of the sector's sprites, or the
/// shadow atlas.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Texture {
    Atlas(u32),
    Page(usize),
    Shadows,
}

/// Animation parameters of a flag-`0x40` miniature (`Static.PAK +0x2E..+0x32`, `0x62FF60`,
/// `0x62E410`; docs/re/drawing.md, "The miniatures"): grid columns and rows over the 256 × 256
/// atlas, timing multiplier, and frame count.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct MiniatureAnim {
    /// Grid columns across the 256 × 256 atlas (`+0x2E`).
    pub cols: u8,
    /// Grid rows down the 256 × 256 atlas (`+0x2F`).
    pub rows: u8,
    /// Timing multiplier (`+0x31`): full loop period is `250 * timing * cols` ms.
    pub timing: u8,
    /// Number of frames (`+0x32`).
    pub frames: u8,
}

impl MiniatureAnim {
    /// Frame index at `ms` milliseconds (`0x630B8E`–`0x630BF8`, `0x62EF61`–`0x62EFC3`):
    /// `step = (ms * 4) / (timing * cols)`, `frame = ((step % 1000) * frames) / 1000`.
    pub(crate) fn frame_at(self, ms: u128) -> u32 {
        if self.cols == 0 || self.timing == 0 || self.frames <= 1 {
            return 0;
        }
        let denom = u128::from(self.timing) * u128::from(self.cols);
        let phase = (ms.wrapping_mul(4) / denom) % 1000;
        u32::try_from((phase * u128::from(self.frames)) / 1000).unwrap_or(0)
    }

    /// Shader `(du_uv, dv_uv, du_px, dv_px)` shift from frame 0 to `frame` on an atlas of
    /// `atlas_size` pixels, indexed row-major (`col = frame % cols`, `row = frame / cols`).
    pub(crate) fn offset(self, frame: u32, atlas_size: Vec2) -> Vec4 {
        if self.cols == 0 || self.rows == 0 || atlas_size.x <= 0.0 || atlas_size.y <= 0.0 {
            return Vec4::ZERO;
        }
        let cols = u32::from(self.cols);
        let col = frame % cols;
        let row = frame / cols;
        let cell_w = MINIATURE_ATLAS / f32::from(self.cols);
        let cell_h = MINIATURE_ATLAS / f32::from(self.rows);
        let du = f32::from(u16::try_from(col).unwrap_or(0)) * cell_w;
        let dv = f32::from(u16::try_from(row).unwrap_or(0)) * cell_h;
        Vec4::new(du / atlas_size.x, dv / atlas_size.y, du, dv)
    }
}

/// Attached to each spawned mesh pass of an animated flag-`0x40` miniature batch so
/// [`animate_miniatures`] updates its material's [`SpriteMaterial::frame_offset`] as game time
/// advances.
#[derive(bevy::prelude::Component, Clone, Copy, Debug)]
pub(crate) struct AnimatedMiniature {
    /// Grid and cycle timing parameters shared by every quad in the batch.
    anim: MiniatureAnim,
    /// Pixel dimensions of the batch's atlas texture.
    atlas_size: Vec2,
    /// Last frame index written to the material, or `None` before its first update.
    last_frame: Option<u32>,
}

/// Advances flag-`0x40` animated miniature batches by virtual game time (`Time`), shifting each
/// batch material's [`SpriteMaterial::frame_offset`] whenever its frame changes (`0x62FF60`,
/// `0x62E410`; docs/re/drawing.md, "The miniatures"; docs/decisions/drawing.md, "Animated
/// miniatures pause with the game").
pub fn animate_miniatures(
    time: Res<Time>,
    mut animated: Query<(&mut AnimatedMiniature, &MeshMaterial3d<SpriteMaterial>)>,
    mut materials: ResMut<Assets<SpriteMaterial>>,
) {
    let ms = time.elapsed().as_millis();
    for (mut miniature, handle) in &mut animated {
        let frame = miniature.anim.frame_at(ms);
        if miniature.last_frame == Some(frame) {
            continue;
        }
        if let Some(mut material) = materials.get_mut(&handle.0) {
            material.frame_offset = miniature.anim.offset(frame, miniature.atlas_size);
            miniature.last_frame = Some(frame);
        }
    }
}

/// What the quads of a batch share: their texture, their building's part, their layer, whether
/// they are gated on `liquids::DRAINED` (`None`, `Some(false)` wet, `Some(true)` dry), and their
/// flag-`0x40` miniature animation parameters.
type BatchKey = (
    Texture,
    Option<(buildings::Anchor, u8)>,
    Layer,
    Option<bool>,
    Option<MiniatureAnim>,
);

/// A quad to draw: its texture, the corners on screen (top-left, top-right, bottom-right,
/// bottom-left) relative to the object's position, and the rectangle of the texture in pixels.
struct Quad {
    texture: Texture,
    corners: [Vec2; 4],
    source: [f32; 4],
    /// A miniature's size across on screen, by which its glow reaches past it.
    size: Option<f32>,
    /// Whether it fades about the hero: a sprite of a type of bit [`FADES`].
    fades: bool,
    /// Animation parameters when this quad is an animated flag-`0x40` miniature.
    anim: Option<MiniatureAnim>,
}

/// A sprite's image over its rectangle, which the converter assembled from its pieces one to one
/// (`world/sprites/<record>.ktx2`, #838; docs/decisions/drawing.md, "Linear filter at every
/// zoom"): so that filtering blends the texels on either side of a piece's edge as it does inside
/// a piece. The rectangle is the sprite's size from its pieces' smallest corner (docs/02 §3.3,
/// #35). The image's edge texels go on at its right and bottom to whole multiples of
/// [`SPRITE_ALIGN`], its stride, and it has [`SPRITE_LEVELS`] levels (#839).
struct Assembled {
    /// The rectangle in the sprite's pixels: `x0, y0, x1, y1`.
    rect: [i32; 4],
    width: usize,
    height: usize,
    /// The image's size, the rectangle's to whole multiples of [`SPRITE_ALIGN`].
    stride: (usize, usize),
    /// The image's levels, the largest first, each half the one before.
    levels: Vec<Vec<u8>>,
}

/// The image of sprite `id` of the world directory `dir`, as large as its rectangle to whole
/// multiples of [`SPRITE_ALIGN`], with its [`SPRITE_LEVELS`] levels.
fn read_sprite(dir: &Path, id: u32, sprite: &Sprite) -> Result<Assembled> {
    let path = dir.join(sprite_image(id, texture::EXTENSION));
    let data = files::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let levels =
        texture::read_levels(&data).with_context(|| format!("decoding {}", path.display()))?;
    let rect = sprite.rect.map(i32::from);
    let width = usize::try_from(rect[2] - rect[0])?;
    let height = usize::try_from(rect[3] - rect[1])?;
    let stride = (
        width.next_multiple_of(SPRITE_ALIGN),
        height.next_multiple_of(SPRITE_ALIGN),
    );
    let first = levels
        .first()
        .map_or((0, 0), |level| (level.width, level.height));
    anyhow::ensure!(
        first == stride && levels.len() == SPRITE_LEVELS,
        "{}: {} × {} texels of {} levels for a rectangle of {width} × {height}",
        path.display(),
        first.0,
        first.1,
        levels.len()
    );
    Ok(Assembled {
        rect,
        width,
        height,
        stride,
        levels: levels.into_iter().map(|level| level.pixels).collect(),
    })
}

/// The file of a sprite's image of `width` × `height` texels `rgba`, as the converter writes it
/// (#839): its last column and row repeated to whole multiples of [`SPRITE_ALIGN`], then its
/// [`SPRITE_LEVELS`] levels, each texel the mean of the four under it.
#[cfg(test)]
pub(crate) fn sprite_file(width: usize, height: usize, rgba: &[u8]) -> Vec<u8> {
    let (wide, tall) = (
        width.next_multiple_of(SPRITE_ALIGN),
        height.next_multiple_of(SPRITE_ALIGN),
    );
    let first: Vec<u8> = (0..tall)
        .flat_map(|y| {
            (0..wide).flat_map(move |x| {
                let at = 4 * (y.min(height - 1) * width + x.min(width - 1));
                rgba[at..at + 4].iter().copied()
            })
        })
        .collect();
    let mut levels = vec![first];
    for n in 1..SPRITE_LEVELS {
        let (w, h) = (wide >> n, tall >> n);
        let above = &levels[n - 1];
        let next: Vec<u8> = (0..h)
            .flat_map(|y| {
                (0..w).flat_map(move |x| {
                    (0..4).map(move |c| {
                        let sum: u32 = [(0, 0), (1, 0), (0, 1), (1, 1)]
                            .iter()
                            .map(|&(dx, dy)| {
                                u32::from(above[4 * ((2 * y + dy) * 2 * w + 2 * x + dx) + c])
                            })
                            .sum();
                        u8::try_from(sum / 4).unwrap()
                    })
                })
            })
            .collect();
        levels.push(next);
    }
    let side = |n: usize| u32::try_from(n).unwrap();
    texture::write(texture::Encoding::Rgba8, side(wide), side(tall), &levels).unwrap()
}

/// Where each sprite went on the pages: its page and the top-left corner of its image there.
type Placed = HashMap<u32, (usize, usize, usize)>;

/// A page of a sector's sprites: their images side by side in rows, each at multiples of
/// [`SPRITE_ALIGN`], and its [`SPRITE_LEVELS`] mip levels packed back to back in [`Self::pixels`],
/// each half the one before, of the sprites' own levels (#839). The shader keeps its samples
/// within each sprite's rectangle.
struct Page {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

#[cfg(test)]
impl Page {
    /// The texels of mip level `n` inside [`Self::pixels`].
    fn level(&self, n: usize) -> &[u8] {
        let offset: usize = (0..n)
            .map(|k| 4 * (self.width >> k) * (self.height >> k))
            .sum();
        let len = 4 * (self.width >> n) * (self.height >> n);
        &self.pixels[offset..offset + len]
    }
}

/// A page's height and its sprites, each by its id with its place on the page.
type PagePlan = (usize, Vec<(u32, usize, usize)>);

/// The same layout is used for immediate builds and incremental browser builds.
fn layout_pages(sprites: &BTreeMap<u32, Assembled>) -> (Vec<PagePlan>, Placed) {
    let mut order: Vec<(&u32, &Assembled)> = sprites.iter().collect();
    order.sort_by_key(|(id, s)| (std::cmp::Reverse(s.stride.1), **id));
    let mut placed = HashMap::new();
    // The pages' heights so far, and the row being filled: its top, its height, its next x.
    let mut heights: Vec<usize> = Vec::new();
    let (mut top, mut row, mut x) = (0, 0, 0);
    for (&id, sprite) in order {
        let (w, h) = sprite.stride;
        if heights.is_empty() || x + w > PAGE {
            top += row;
            x = 0;
            row = 0;
        }
        if heights.is_empty() || top + h > PAGE {
            heights.push(0);
            top = 0;
            x = 0;
            row = 0;
        }
        let page = heights.len() - 1;
        placed.insert(id, (page, x, top));
        x += w;
        row = row.max(h);
        heights[page] = heights[page].max(top + row);
    }
    let mut on: Vec<Vec<(u32, usize, usize)>> = vec![Vec::new(); heights.len()];
    for (&id, &(page, x, y)) in &placed {
        on[page].push((id, x, y));
    }
    (heights.into_iter().zip(on).collect(), placed)
}

fn fill_page(sprites: &BTreeMap<u32, Assembled>, plan: &PagePlan) -> Page {
    let (height, on) = (plan.0, &plan.1);
    let height = height.max(1).next_multiple_of(SPRITE_ALIGN);
    let mut total = 0;
    let offsets: [usize; SPRITE_LEVELS] = std::array::from_fn(|n| {
        let start = total;
        total += 4 * (PAGE >> n) * (height >> n);
        start
    });
    let mut pixels = vec![0; total];
    for &(id, x, y) in on {
        let sprite = &sprites[&id];
        for (n, image) in sprite.levels.iter().enumerate() {
            let (width, rows) = (sprite.stride.0 >> n, sprite.stride.1 >> n);
            let (x, y) = (x >> n, y >> n);
            for row in 0..rows {
                let from = 4 * row * width;
                let at = offsets[n] + 4 * ((y + row) * (PAGE >> n) + x);
                pixels[at..at + 4 * width].copy_from_slice(&image[from..from + 4 * width]);
            }
        }
    }
    Page {
        width: PAGE,
        height,
        pixels,
    }
}

fn pack(sprites: &BTreeMap<u32, Assembled>, spread: Spread) -> (Vec<Page>, Placed) {
    let (plans, placed) = layout_pages(sprites);
    (
        parallel::map(plans, spread, |plan| fill_page(sprites, &plan)),
        placed,
    )
}

/// The animation of a drawn regular static sprite, if it has 2 or more frames and a non-zero
/// delay (`Items.pak +0x2C`, `+0x30`; `0x630290`, `0x62E672`).
fn animation_of(object: &StaticObject) -> Option<SpriteAnimation> {
    if object.flags & (HIDDEN | MINIATURE) != 0 || object.sprite == 0 {
        return None;
    }
    object
        .animation
        .filter(|animation| animation.frames > 1 && animation.delay > 0)
}

/// Every sprite of `object` that has an image and is drawn as a sprite: one for a still sprite,
/// or every frame of an animated regular static sprite (`0x630290`, `0x62E672`).
fn sprites_of<'a>(
    object: &StaticObject,
    sprites: &'a Sprites,
) -> impl Iterator<Item = (u32, &'a Sprite)> {
    let (base, frames) = if object.flags & (HIDDEN | MINIATURE) != 0 || object.sprite == 0 {
        (0, 0)
    } else {
        (
            object.sprite,
            animation_of(object).map_or(1u32, |animation| u32::from(animation.frames)),
        )
    };
    (0..frames).filter_map(move |offset| {
        let id = base.checked_add(offset)?;
        let sprite = sprites.sprites.get(usize::try_from(id).ok()?)?.as_ref()?;
        Some((id, sprite))
    })
}

/// The quad of sprite `sprite_id` on its packed page, if assembled.
fn sprite_quad(
    sprite_id: u32,
    fades: bool,
    assembled: &BTreeMap<u32, Assembled>,
    placed: &Placed,
) -> Option<Quad> {
    let sprite = assembled.get(&sprite_id)?;
    let &(page, x, y) = placed.get(&sprite_id)?;
    let [x0, y0, x1, y1] = sprite.rect.map(|v| v as f32);
    let (u0, v0) = (x as f32, y as f32);
    Some(Quad {
        texture: Texture::Page(page),
        corners: [
            Vec2::new(x0, y0),
            Vec2::new(x1, y0),
            Vec2::new(x1, y1),
            Vec2::new(x0, y1),
        ],
        source: [u0, v0, u0 + sprite.width as f32, v0 + sprite.height as f32],
        size: None,
        fades,
        anim: None,
    })
}

/// The quad of a non-animated object: its assembled sprite on its page, or its miniature's
/// square; none when the object has neither or is not drawn.
fn quad(
    object: &StaticObject,
    assembled: &BTreeMap<u32, Assembled>,
    placed: &Placed,
) -> Option<Quad> {
    if object.flags & HIDDEN != 0 {
        return None;
    }
    if object.flags & MINIATURE != 0 {
        let mini = object.miniature?;
        let [cols, rows, rot, timing, frames] = mini.params;
        let [a, b, c, _, _] = mini.params.map(f32::from);
        let (size, source, angle, anim) = if object.flags & ANIMATED != 0 {
            // Columns and rows of frames, a rotation in 1/256 turns, timing and frames (`0x62FF60`,
            // `0x62E410`; docs/re/drawing.md, "The miniatures"): frame 0 is laid in the mesh and
            // `animate_miniatures` shifts the material's `frame_offset` to the active frame.
            if cols == 0 || rows == 0 {
                return None;
            }
            let size = Vec2::new(MINIATURE_ATLAS / a, MINIATURE_ATLAS / b);
            let anim = (timing > 0 && frames > 1).then_some(MiniatureAnim {
                cols,
                rows,
                timing,
                frames,
            });
            (
                size,
                [0.0, 0.0, size.x, size.y],
                f32::from(rot) * std::f32::consts::TAU / 256.0,
                anim,
            )
        } else {
            (Vec2::splat(c), [a, b, a + c, b + c], 0.0, None)
        };
        // Rotated about the position, screen y down.
        let (sin, cos) = angle.sin_cos();
        let turn = |p: Vec2| Vec2::new(p.x * cos + p.y * sin, p.y * cos - p.x * sin);
        let corners = [
            Vec2::ZERO,
            Vec2::new(size.x, 0.0),
            size,
            Vec2::new(0.0, size.y),
        ]
        .map(turn);
        return Some(Quad {
            texture: Texture::Atlas(mini.atlas),
            corners,
            source,
            size: Some(size.x),
            // Miniatures take `0x630F2C` and do not fade (`0x62FF60`, `0x630400`;
            // docs/re/drawing.md, "Blending", "The trees about the heroes").
            fades: false,
            anim,
        });
    }
    sprite_quad(
        object.sprite,
        object.type_flags & FADES != 0,
        assembled,
        placed,
    )
}

/// The bit of a type's flags whose statics cast a shadow, and the static's flag that takes it
/// away (`0x62AE90`).
const CASTS_SHADOW: u32 = 0x1_0000;
const NO_SHADOW: u32 = 0x800;
/// The shadow atlas's cells a side, and their side in texels (`SHADOW_TREE00`).
const SHADOW_CELLS: u16 = 16;
const SHADOW_CELL: f32 = 32.0;

/// Where the original draws a static's shadow (`0x62AE90`, `0x62FF60`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Entry {
    /// An entry of kind 8 in list 1, for a static of mask 1, whether it is drawn or not.
    List1,
    /// With its sprite, right before it, in the sprite's list (an entry of kind `0x11`), for a
    /// sprite of mask 2 or more: the buildings' furniture.
    WithSprite,
}

/// The shadow quad of `object` and where it goes, for an object of a type that casts one, without
/// flag `0x800`, of mask 1, or of mask 2 or more drawn as a sprite (`is_sprite`); built
/// unconditionally and hidden at `detail == 0` by `daynight::shadows` (`0x62BA03`). A shadow of
/// size 0 draws nothing.
fn shadow_of(object: &StaticObject, is_sprite: bool) -> Option<(Quad, Entry)> {
    let shadow = object.shadow?;
    if object.type_flags & CASTS_SHADOW == 0
        || object.flags & (NO_SHADOW | HIDDEN) != 0
        || shadow.size == 0
    {
        return None;
    }
    let entry = match object.mask {
        1 => Entry::List1,
        2.. if is_sprite => Entry::WithSprite,
        _ => return None,
    };
    Some((shadow_quad(&shadow), entry))
}

/// The quad of `shadow` relative to its static's position (`0x631EB0`): `2s` wide and `s` tall
/// for a size `s`, its bottom edge on the foot's line and centred on the foot, its top edge too
/// for a rectangle, shifted right by `s` for a shadow that leans; the whole of its cell of the
/// atlas over it, whose texels alone the shader takes (docs/decisions/drawing.md, "Statics'
/// shadows within their atlas cells").
fn shadow_quad(shadow: &Shadow) -> Quad {
    let s = f32::from(shadow.size);
    let foot = Vec2::new(shadow.foot[0] as f32, shadow.foot[1] as f32);
    let top = if shadow.leaning { foot.x } else { foot.x - s };
    let (row, column) = (shadow.cell / SHADOW_CELLS, shadow.cell % SHADOW_CELLS);
    let (u, v) = (
        f32::from(column) * SHADOW_CELL,
        f32::from(row) * SHADOW_CELL,
    );
    Quad {
        texture: Texture::Shadows,
        corners: [
            Vec2::new(top, foot.y - s),
            Vec2::new(top + 2.0 * s, foot.y - s),
            Vec2::new(foot.x + s, foot.y),
            Vec2::new(foot.x - s, foot.y),
        ],
        source: [u, v, u + SHADOW_CELL, v + SHADOW_CELL],
        size: None,
        fades: false,
        anim: None,
    }
}

/// How far behind the ground point under it an upper storey's floor lies, along the line of
/// sight: a cell's depth from its centre to its front corner (33 units), the half unit that a
/// model spreads about its place (`models.wesl`) and the room of the quads that stand on the
/// floor ([`ON_FLOOR`], [`FLOOR_ROOM`]), so that what stands anywhere on a cell of the floor, at
/// its cell's place, lies in front of the floor under it and of the quads standing on it.
const FLOOR_BEHIND: f32 = 37.0;

/// How far in front of an upper storey's floor the quads standing on it lie at least
/// ([`Standing`]): past the floor's own place in its cell's chain, 32 places of [`CHAIN`] at most,
/// 0.14 units.
const ON_FLOOR: f32 = 0.5;
/// The room over which the quads standing on a floor come forward from [`ON_FLOOR`], in their
/// order of drawing.
const FLOOR_ROOM: f32 = 2.5;
const _: () = assert!(FLOOR_BEHIND > 33.0 + 0.5 + ON_FLOOR + FLOOR_ROOM);

/// How far in front of a floor's plane what stands on it lies, at rank `rank` of the `count`
/// quads standing on it in the order of drawing: a quad at the middle of its step, `rank` whole,
/// and a model drawn after `rank` of them at the bound between two steps ([`Floor`]).
fn raise(rank: f32, count: usize) -> f32 {
    ON_FLOOR + FLOOR_ROOM * rank / count.max(1) as f32
}

/// The floor that a quad stands on: the first upper storey's floor in the order of drawing of
/// the quad's building's part, which the original draws through the depth buffer before the
/// quad, and then the quad over it whole, without the depth test (`0x62FF60`, docs/re/drawing.md,
/// "Depth"). Over the floor's part the quad lies at least `raise` in front of the floor's plane,
/// in the shader (`sprites.wesl`).
#[derive(Clone, Copy)]
struct Standing {
    /// The height of the floor's plane in pixels, and its list's depth.
    height: f32,
    back: f32,
    /// How far in front of the floor's plane: from [`ON_FLOOR`], a little further for each quad
    /// that the original draws after another on the floor.
    raise: f32,
    /// The cells of the floor's part, over which the floor lies: the first column and row, and
    /// those past the last.
    cells: [f32; 4],
}

/// The floor that the quads of a building's part stand on ([`Standing`]), for the models that
/// stand on it (`models::place`): the original draws a model on the floor after the floor, which
/// tests the depth in its plane, and the model above the plane shows whole (docs/re/drawing.md,
/// "Depth"). A model lies no further back than the floor's plane over its whole extent, among the
/// quads standing on the floor in its order of drawing (`models.wesl`). An entity of its sector.
#[derive(bevy::prelude::Component, Clone, Debug)]
pub struct Floor {
    /// The building and the part's mask.
    pub part: (buildings::Anchor, u8),
    /// The height of the floor's plane in pixels, and its list's depth.
    height: f32,
    back: f32,
    /// The [`nearness`] of each quad standing on the floor, far to near.
    places: Vec<f64>,
}

impl Floor {
    /// For a model whose place in the order is `place` (`models::place_of`), as the models'
    /// shader takes it (`models.wesl`): the height of the floor's plane in world units, how far
    /// behind the ground point under a point of the plane the model lies at most, in its order
    /// among the quads standing on the floor, and 1.
    pub fn under(&self, place: Vec4) -> Vec4 {
        let near = nearness(place.to_array());
        let before = self.places.partition_point(|&p| p < near);
        let raise = raise(before as f32, self.places.len());
        Vec4::new(
            iso::height(self.height),
            self.back + FLOOR_BEHIND - raise,
            0.0,
            1.0,
        )
    }
}

/// A quad's place: the centre of its cell at height 0, at its list's depth, with its place in
/// the cell, and that centre on the original's screen and in cells; for an upper storey's floor,
/// the height of its plane in pixels; for a quad standing on one, that floor.
struct Spot {
    anchor: Vec3,
    back: f32,
    chain: f32,
    screen: Vec2,
    cell: Vec2,
    floor: Option<f32>,
    standing: Option<Standing>,
}

/// The ground point, in cells, under the point at `screen` of a plane `height` pixels high, both
/// on the original's screen at zoom 1: `48 (cx − cy)`, `24 (cx + cy)`.
fn under(screen: Vec2, height: f32) -> Vec2 {
    let (across, down) = (screen.x / 48.0, (screen.y + height) / 24.0);
    Vec2::new((down + across) / 2.0, (down - across) / 2.0)
}

impl Spot {
    /// The spot of cell centre `(cx, cy)`, `back` units back along the line of sight, at place
    /// `chain` of the cell.
    fn new(cx: f32, cy: f32, back: f32, chain: f32) -> Self {
        Self {
            anchor: iso::ground(cx, cy) + iso::forward() * back,
            back,
            chain,
            screen: Vec2::new(48.0 * (cx - cy), 24.0 * (cx + cy)),
            cell: Vec2::new(cx, cy),
            floor: None,
            standing: None,
        }
    }

    /// The spot of an upper storey's floor whose plane lies `floor` units of the models' height
    /// high, if any.
    fn on_floor(self, floor: Option<u16>) -> Self {
        Self {
            floor: floor.map(|units| f32::from(units) * iso::PIXELS_PER_MODEL_HEIGHT),
            ..self
        }
    }

    /// The anchor as the shader takes it, its place in the cell last.
    fn placed(&self) -> [f32; 4] {
        [self.anchor.x, self.anchor.y, self.anchor.z, self.chain]
    }

    /// The anchor of the quad's corner at `screen`, a point of the original's screen at zoom 1:
    /// the quad's own, but for an upper storey's floor, which the original draws through the
    /// depth buffer in a horizontal plane at its height (`0x62FF60`, `0x6288A0`). Each corner of
    /// a floor takes the place of the ground point under the floor's point there, `FLOOR_BEHIND`
    /// further back: what stands on the floor, at its cell's place, lies in front of the floor
    /// wherever it stands, and the floor's points further up the screen, further back on the
    /// floor, lie behind what stands before them.
    fn anchor_at(&self, screen: Vec2) -> [f32; 4] {
        let Some(height) = self.floor else {
            return self.placed();
        };
        let cell = under(screen, height);
        let ground = iso::ground(cell.x, cell.y) + iso::forward() * (self.back + FLOOR_BEHIND);
        [ground.x, ground.y, ground.z, self.chain]
    }

    /// For a quad standing on a floor, at its corner at `screen`: the place of the floor's
    /// plane there, `raise` forward, at the first place of the cell's chain, whose depth the
    /// shader keeps the quad in front of over the floor's part; and where the ground point under
    /// that point lies in the part's cells, from 0 to 1 along each axis inside them. For any other
    /// quad its own place, and outside.
    fn floor_at(&self, screen: Vec2) -> ([f32; 4], [f32; 2]) {
        let Some(on) = self.standing else {
            return (self.placed(), [-1.0; 2]);
        };
        let cell = under(screen, on.height);
        let plane =
            iso::ground(cell.x, cell.y) + iso::forward() * (on.back + FLOOR_BEHIND - on.raise);
        let [x0, y0, x1, y1] = on.cells;
        (
            [plane.x, plane.y, plane.z, 0.0],
            [(cell.x - x0) / (x1 - x0), (cell.y - y0) / (y1 - y0)],
        )
    }

    /// The point of the world in the plane of the screen through the anchor that shows at
    /// `screen`, a point of the original's screen at zoom 1.
    fn at(&self, screen: Vec2) -> [f32; 3] {
        let p = self.anchor
            + iso::right() * ((screen.x - self.screen.x) / iso::PIXELS_PER_UNIT)
            + iso::up() * ((self.screen.y - screen.y) / iso::PIXELS_PER_UNIT);
        p.to_array()
    }
}

/// A quad of an object on its way to its batch `key` (of `texture`, `size` texels across and
/// down), at `spot`, once the floors that the quads of its building's part stand on are known
/// ([`stand_on_floors`]).
struct Pending {
    key: BatchKey,
    texture: BatchTexture,
    size: (f32, f32),
    quad: Quad,
    /// The object's position.
    position: Vec2,
    spot: Spot,
    /// For a frame of an animated regular static sprite: its cycle and frame index (`0..frames`).
    animation: Option<(SpriteAnimation, u16)>,
}

/// Stands the quads of each building's part on its first upper storey's floor in the order of
/// drawing, if it has one: those that the original draws after it ([`Standing`]), the floor's
/// own pieces aside. They lie in front of the floor's plane over the cells of the part, each a
/// little further forward than the one before, so that they keep their order there. Returns the
/// floors, for the models standing on them.
fn stand_on_floors(pending: &mut [Pending]) -> Vec<Floor> {
    /// A part's first floor, at its place, height and list's depth, and the cells of its quads.
    struct Part {
        first: Option<(f64, f32, f32)>,
        cells: [f32; 4],
    }
    let mut parts: HashMap<(buildings::Anchor, u8), Part> = HashMap::new();
    for quad in pending.iter() {
        let Some(part) = quad.key.1 else {
            continue;
        };
        let Part { first, cells } = parts.entry(part).or_insert(Part {
            first: None,
            cells: [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
        });
        let c = quad.spot.cell;
        *cells = [
            cells[0].min(c.x - 0.5),
            cells[1].min(c.y - 0.5),
            cells[2].max(c.x + 0.5),
            cells[3].max(c.y + 0.5),
        ];
        if let Some(height) = quad.spot.floor {
            let place = nearness(quad.spot.placed());
            if first.is_none_or(|(before, _, _)| place < before) {
                *first = Some((place, height, quad.spot.back));
            }
        }
    }
    let mut floors = Vec::new();
    for (part, Part { first, cells }) in parts {
        let Some((floor, height, back)) = first else {
            continue;
        };
        let mut on: Vec<(f64, usize)> = pending
            .iter()
            .enumerate()
            .filter(|(_, q)| q.key.1 == Some(part) && q.spot.floor.is_none())
            .map(|(i, q)| (nearness(q.spot.placed()), i))
            .filter(|&(place, _)| place > floor)
            .collect();
        on.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Frames of one animated sprite share a `place`, so rank unique places once.
        let mut places: Vec<f64> = on.iter().map(|&(place, _)| place).collect();
        places.dedup_by(|a, b| a.to_bits() == b.to_bits());
        let count = places.len();
        let mut rank = 0usize;
        let mut prev: Option<u64> = None;
        for &(place, i) in &on {
            if prev.is_some_and(|bits| bits != place.to_bits()) {
                rank += 1;
            }
            prev = Some(place.to_bits());
            pending[i].spot.standing = Some(Standing {
                height,
                back,
                raise: raise(rank as f32 + 0.5, count),
                cells,
            });
        }
        floors.push(Floor {
            part,
            height,
            back,
            places,
        });
    }
    floors
}

/// An empty [`Batch`] for `key`, `texture`, and `size`.
fn empty_batch(key: BatchKey, texture: BatchTexture, size: (f32, f32)) -> Batch {
    let (_, part, layer, drain, anim) = key;
    Batch {
        texture,
        part,
        layer,
        drain,
        anim,
        atlas_size: Vec2::new(size.0, size.1),
        positions: Vec::new(),
        uvs: Vec::new(),
        anchors: Vec::new(),
        sources: Vec::new(),
        screens: Vec::new(),
        fades: Vec::new(),
        floors: Vec::new(),
        footprints: Vec::new(),
        on_floor: false,
        quads: Vec::new(),
        indices: Vec::new(),
        fringe: Vec::new(),
        sprites: Vec::new(),
        fading: Vec::new(),
    }
}

/// Pushes one quad's four vertices into `batch`, returning its first vertex index, its placed
/// anchor, and its four screen corners.
fn push_quad(
    batch: &mut Batch,
    size: (f32, f32),
    quad: &Quad,
    position: Vec2,
    spot: &Spot,
) -> Result<(u32, [f32; 4], [Vec2; 4])> {
    // The texels map onto the quad one to one; the shader samples only the texels whose centres
    // lie within the quad's source, where filtering would blend in the texels around them.
    let [u0, v0, u1, v1] = quad.source;
    let first = u32::try_from(batch.positions.len())?;
    let screens = quad.corners.map(|corner| position + corner);
    batch
        .positions
        .extend(screens.map(|screen| spot.at(screen)));
    // Whole pixels for a sprite, exact in an `f32` across the world's 307,200 of them.
    batch
        .screens
        .extend(screens.map(|screen| screen.to_array()));
    batch.fades.extend([f32::from(u8::from(quad.fades)); 4]);
    let placed = spot.placed();
    batch
        .anchors
        .extend(screens.map(|screen| spot.anchor_at(screen)));
    for screen in screens {
        let (floor, footprint) = spot.floor_at(screen);
        batch.floors.push(floor);
        batch.footprints.push(footprint);
    }
    batch.on_floor |= spot.standing.is_some();
    let (w, h) = size;
    batch.uvs.extend([
        [u0 / w, v0 / h],
        [u1 / w, v0 / h],
        [u1 / w, v1 / h],
        [u0 / w, v1 / h],
    ]);
    let texels = [
        (u0 + 0.5).floor(),
        (v0 + 0.5).floor(),
        (u1 - 0.5).floor(),
        (v1 - 0.5).floor(),
    ];
    batch.sources.extend([texels; 4]);
    Ok((first, placed, screens))
}

/// Adds the quad of `pending` to its static batch.
fn add_quad(batches: &mut BTreeMap<BatchKey, Batch>, pending: Pending) -> Result<()> {
    let Pending {
        key,
        texture,
        size,
        quad,
        position,
        spot,
        animation: _,
    } = pending;
    let batch = batches
        .entry(key)
        .or_insert_with(|| empty_batch(key, texture, size));
    let (first, placed, screens) = push_quad(batch, size, &quad, position, &spot)?;
    batch.quads.push((nearness(placed), first, quad.fades));
    // A fading sprite at the place the shader takes, its first corner's.
    if quad.fades && matches!(quad.texture, Texture::Page(_)) {
        let anchor = spot.anchor_at(screens[0]);
        let low = screens.into_iter().reduce(Vec2::min).unwrap_or_default();
        let high = screens.into_iter().reduce(Vec2::max).unwrap_or_default();
        batch.fading.push(Faded {
            near: nearness(anchor),
            anchor,
            rect: [low.x, low.y, high.x, high.y],
        });
    }
    Ok(())
}

/// Adds one animated frame quad of `pending` to its animated batch.
fn add_animated_quad(
    animated: &mut BTreeMap<BatchKey, AnimatedBatch>,
    pending: Pending,
    animation: SpriteAnimation,
    frame: u16,
) -> Result<()> {
    let Pending {
        key,
        texture,
        size,
        quad,
        position,
        spot,
        animation: _,
    } = pending;
    let group = animated.entry(key).or_insert_with(|| AnimatedBatch {
        batch: empty_batch(key, texture, size),
        slots: Vec::new(),
        cycles: Vec::new(),
    });
    let (first, placed, _) = push_quad(&mut group.batch, size, &quad, position, &spot)?;
    let cycle_key = (animation.frames, animation.delay);
    let cycle_index = match group.cycles.iter().position(|&c| c == cycle_key) {
        Some(index) => index,
        None => {
            group.cycles.push(cycle_key);
            group.cycles.len() - 1
        }
    };
    group.slots.push(AnimatedSlot {
        near: nearness(placed),
        first,
        cycle: u16::try_from(cycle_index)?,
        frame,
    });
    Ok(())
}

/// Builds the sprite and miniature quads of `sector`, the shadows of its statics over `shadows`,
/// the shadow atlas relative to `assets` (none without it), and the pages of its sprites, its
/// sprites read spread as `spread` says ([`parallel::map`]): the 300 to 350 of a town's sector
/// took one thread some 70 to 80 ms.
pub fn build(
    assets: &Path,
    world: &World,
    sprites: &Sprites,
    shadows: Option<&str>,
    sector: &Sector,
    spread: Spread,
) -> Result<Statics> {
    let dir = assets.join("world");
    let mut objects = Vec::new();
    flatten(&sector.statics, &mut objects);
    // Each sprite of the sector read once, then packed into pages (every frame for animated ones).
    let wanted: BTreeMap<u32, &Sprite> = objects
        .iter()
        .flat_map(|object| sprites_of(object, sprites))
        .collect();
    let assembled: BTreeMap<u32, Assembled> =
        parallel::map(wanted.into_iter().collect(), spread, |(id, sprite)| {
            Ok((id, read_sprite(&dir, id, sprite)?))
        })
        .into_iter()
        .collect::<Result<_>>()?;
    let packed = pack(&assembled, spread);
    finish_build(assets, world, shadows, sector, packed, assembled)
}

#[cfg(target_arch = "wasm32")]
#[path = "web_atlas.rs"]
mod web_atlas;

/// How a step of a sector's sprites went ([`WebSprites::step`]).
#[cfg(target_arch = "wasm32")]
pub(crate) enum Stepped {
    /// They wait for their files or for the worker.
    Waiting,
    /// They came on.
    On,
    /// They are all in their pages.
    Done,
}

#[cfg(target_arch = "wasm32")]
pub(crate) struct WebSprites {
    atlas: Option<web_atlas::Job>,
    todo: Vec<u32>,
    pending: Option<std::vec::IntoIter<PagePlan>>,
    packed: (Vec<Page>, Placed),
    assembled: BTreeMap<u32, Assembled>,
}

#[cfg(target_arch = "wasm32")]
impl WebSprites {
    pub fn new(at: (u32, u32), sector: &Sector, sprites: &Sprites) -> Self {
        let mut objects = Vec::new();
        flatten(&sector.statics, &mut objects);
        let mut todo: Vec<_> = objects
            .into_iter()
            .flat_map(|object| sprites_of(object, sprites).map(|(id, _)| id))
            .collect();
        todo.sort_unstable();
        todo.dedup();
        Self {
            atlas: web_atlas::Job::new(at, &todo, sprites),
            todo,
            assembled: BTreeMap::new(),
            pending: None,
            packed: Default::default(),
        }
    }

    pub fn step(&mut self, dir: &Path, sprites: &Sprites, urgent: bool) -> Result<Stepped> {
        if let Some(mut job) = self.atlas.take() {
            match job.step(urgent) {
                Some(stepped @ (Stepped::Waiting | Stepped::On)) => {
                    self.atlas = Some(job);
                    return Ok(stepped);
                }
                Some(Stepped::Done) => {
                    self.assembled = std::mem::take(&mut job.assembled);
                    self.packed = std::mem::take(&mut job.packed);
                    return Ok(Stepped::Done);
                }
                None => {} // Untouched todo list permits normal decoding.
            }
        }
        // All asked for at once, and none decoded before all have come.
        if !urgent
            && !self.todo.iter().fold(true, |ready, &id| {
                files::ready(dir.join(sprite_image(id, texture::EXTENSION))) && ready
            })
        {
            return Ok(Stepped::Waiting);
        }
        let start = web_time::Instant::now();
        while let Some(id) = self.todo.pop() {
            let sprite = sprites.sprites[usize::try_from(id)?]
                .as_ref()
                .context("missing sprite")?;
            self.assembled.insert(id, read_sprite(dir, id, sprite)?);
            if start.elapsed().as_millis() >= 2 {
                return Ok(Stepped::On);
            }
        }
        if self.pending.is_none() {
            let (plans, placed) = layout_pages(&self.assembled);
            self.pending = Some(plans.into_iter());
            self.packed.1 = placed;
            return Ok(Stepped::On);
        }
        // Leave the next atlas and mesh construction for separate browser frames.
        if let Some(plan) = self.pending.as_mut().and_then(Iterator::next) {
            let pixels = fill_page(&self.assembled, &plan);
            // Placement is unique. The quad builder only needs the metadata,
            // so release source mipmaps before allocating another atlas.
            for (id, _, _) in plan.1 {
                if let Some(sprite) = self.assembled.get_mut(&id) {
                    sprite.levels.clear();
                }
            }
            self.packed.0.push(pixels);
            return Ok(Stepped::On);
        }
        Ok(Stepped::Done)
    }

    pub fn finish(self, shared: &crate::sectors::Shared, sector: &Sector) -> Result<Statics> {
        finish_build(
            &shared.assets,
            &shared.world,
            shared.shadows.as_deref(),
            sector,
            self.packed,
            self.assembled,
        )
    }
}

fn finish_build(
    assets: &Path,
    world: &World,
    shadows: Option<&str>,
    sector: &Sector,
    packed: (Vec<Page>, Placed),
    assembled: BTreeMap<u32, Assembled>,
) -> Result<Statics> {
    let dir = assets.join("world");
    let mut objects = Vec::new();
    flatten(&sector.statics, &mut objects);
    let (pages, placed) = packed;
    let shadow_size = shadows
        .map(|path| texture_size(&assets.join(path)))
        .transpose()?;
    let mut batches: BTreeMap<BatchKey, Batch> = BTreeMap::new();
    let mut animated: BTreeMap<BatchKey, AnimatedBatch> = BTreeMap::new();
    let mut glows: BTreeMap<Option<(buildings::Anchor, u8)>, Glows> = BTreeMap::new();
    let mut sizes: BTreeMap<u32, (f32, f32)> = BTreeMap::new();
    // The size of a quad's texture and the batch's texture.
    let mut texture_of = |texture: Texture| -> Result<((f32, f32), BatchTexture)> {
        Ok(match texture {
            Texture::Atlas(atlas) => {
                let name = world
                    .atlases
                    .get(usize::try_from(atlas)?)
                    .with_context(|| format!("no atlas {atlas}"))?;
                let size = match sizes.get(&atlas) {
                    Some(&size) => size,
                    None => {
                        let size = texture_size(&dir.join(name))?;
                        sizes.insert(atlas, size);
                        size
                    }
                };
                (size, BatchTexture::Atlas(asset_path(assets, &dir, name)?))
            }
            Texture::Page(page) => {
                let p = &pages[page];
                ((p.width as f32, p.height as f32), BatchTexture::Page(page))
            }
            Texture::Shadows => (
                shadow_size.context("no shadow atlas")?,
                BatchTexture::Shadows,
            ),
        })
    };
    // The places taken in each cell's chain, by the objects drawn.
    let mut chains: HashMap<u16, u16> = HashMap::new();
    let mut pending = Vec::new();
    let mut drawn = 0;
    for object in &objects {
        let animation = animation_of(object);
        let animated_frames: Vec<(u16, Quad)> = if let Some(animation) = animation {
            let fades = object.type_flags & FADES != 0;
            (0..animation.frames)
                .filter_map(|frame| {
                    let id = object.sprite.checked_add(u32::from(frame))?;
                    Some((frame, sprite_quad(id, fades, &assembled, &placed)?))
                })
                .collect()
        } else {
            Vec::new()
        };
        let static_quad = animation
            .is_none()
            .then(|| quad(object, &assembled, &placed))
            .flatten();
        let has_quad = !animated_frames.is_empty() || static_quad.is_some();
        let is_sprite = !animated_frames.is_empty()
            || static_quad
                .as_ref()
                .is_some_and(|q| matches!(q.texture, Texture::Page(_)));
        let shadow = shadows.and_then(|_| shadow_of(object, is_sprite));
        if !has_quad && shadow.is_none() {
            continue;
        }
        let place = chains.entry(object.cell).or_default();
        let chain = f32::from(*place);
        if has_quad {
            *place = place.saturating_add(1);
        }
        let cell = &sector.cells[usize::from(object.cell)];
        let (row, column) = (
            usize::from(object.cell) / SIDE,
            usize::from(object.cell) % SIDE,
        );
        let cx = (sector.x as usize * SIDE + column) as f32 + 0.5;
        let cy = (sector.y as usize * SIDE + row) as f32 + 0.5;
        // The centre of the cell in the world and on screen, at height 0 whatever the cell's
        // height: the original orders a list's objects by their cells alone (#112); the depth of
        // the object's draw list, and its layer of the blended things.
        let drainable = object.type_flags & OVERLAY == 0
            && object.type_flags & UNDERLAY != 0
            && object.flags & MINIATURE != 0
            && liquids::drains_material(sector, cell);
        let (back, layer) = if object.type_flags & OVERLAY != 0 {
            (-LIST_4_FORWARD, Layer::Overlays)
        } else if object.type_flags & UNDERLAY != 0 {
            // A liquid cell's miniatures go under the surface (`0x62AE90`); drainable material-13
            // miniatures emit both wet and dry batches so live draining flips them immediately.
            if object.flags & MINIATURE != 0 && liquids::liquid(cell) {
                (UNDER_LIQUIDS_BACK, Layer::UnderLiquids)
            } else if object.flags & MINIATURE != 0 || object.mask == 1 {
                (LIST_0_BACK, Layer::Underlays)
            } else {
                (LIST_2_BACK, Layer::LateUnderlays)
            }
        } else {
            (0.0, Layer::Objects)
        };
        let position = Vec2::new(object.x as f32, object.y as f32);
        let part = part_of(object, sector);
        // The shadow: list 1's under list 2, or one drawn right before its sprite in the sprite's
        // list and with its building's part, half a place behind it (`0x62FF60`).
        if let Some((shadow, entry)) = shadow {
            let (spot, shadow_part, shadow_layer) = match entry {
                Entry::List1 => (
                    Spot::new(cx, cy, LIST_1_BACK, chain),
                    None,
                    Layer::StaticShadows,
                ),
                Entry::WithSprite => {
                    let shadow_layer = match layer {
                        Layer::LateUnderlays => Layer::LateUnderlayShadows,
                        Layer::Overlays => Layer::OverlayShadows,
                        _ => Layer::Shadows,
                    };
                    (Spot::new(cx, cy, back, chain - 0.5), part, shadow_layer)
                }
            };
            let (size, texture) = texture_of(Texture::Shadows)?;
            pending.push(Pending {
                key: (Texture::Shadows, shadow_part, shadow_layer, None, None),
                texture,
                size,
                quad: shadow,
                position,
                spot,
                animation: None,
            });
        }
        if let Some(animation) = animation {
            if animated_frames.is_empty() {
                continue;
            }
            for (frame, frame_quad) in animated_frames {
                let (size, source) = texture_of(frame_quad.texture)?;
                pending.push(Pending {
                    key: (frame_quad.texture, part, layer, None, None),
                    texture: source,
                    size,
                    quad: frame_quad,
                    position,
                    spot: Spot::new(cx, cy, back, chain).on_floor(object.floor),
                    animation: Some((animation, frame)),
                });
            }
            drawn += 1;
            continue;
        }
        let Some(quad) = static_quad else {
            continue;
        };
        let spot = Spot::new(cx, cy, back, chain).on_floor(object.floor);
        let (size, source) = texture_of(quad.texture)?;
        // A lamp's glow: each corner of its miniature moved out by its size, so three times it
        // across and down, the whole texture over it (`0x62FF60`; docs/decisions/drawing.md,
        // "Effects dimmed by the faded sprites before them").
        if object.type_flags & LIGHT != 0
            && let Some(size) = quad.size
        {
            let glow = glows.entry(part).or_insert(Glows {
                part,
                positions: Vec::new(),
                uvs: Vec::new(),
                indices: Vec::new(),
            });
            let first = u32::try_from(glow.positions.len())?;
            let out = [
                Vec2::new(-size, -size),
                Vec2::new(size, -size),
                Vec2::new(size, size),
                Vec2::new(-size, size),
            ];
            for (corner, out) in quad.corners.iter().zip(out) {
                let p =
                    Vec3::from(spot.at(position + *corner + out)) - iso::forward() * GLOW_FORWARD;
                glow.positions.push(p.to_array());
            }
            glow.uvs
                .extend([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
            glow.indices
                .extend([first, first + 2, first + 1, first, first + 3, first + 2]);
        }
        if drainable {
            let dry_spot = Spot::new(cx, cy, LIST_0_BACK, chain).on_floor(object.floor);
            pending.push(Pending {
                key: (quad.texture, part, Layer::Underlays, Some(true), quad.anim),
                texture: source.clone(),
                size,
                quad: Quad {
                    texture: quad.texture,
                    corners: quad.corners,
                    source: quad.source,
                    size: quad.size,
                    fades: quad.fades,
                    anim: quad.anim,
                },
                position,
                spot: dry_spot,
                animation: None,
            });
        }
        pending.push(Pending {
            key: (
                quad.texture,
                part,
                layer,
                drainable.then_some(false),
                quad.anim,
            ),
            texture: source,
            size,
            quad,
            position,
            spot,
            animation: None,
        });
        drawn += 1;
    }
    let floors = stand_on_floors(&mut pending);
    for quad in pending {
        if let Some((animation, frame)) = quad.animation {
            add_animated_quad(&mut animated, quad, animation, frame)?;
        } else {
            add_quad(&mut batches, quad)?;
        }
    }
    for group in animated.values_mut() {
        group.slots.sort_by(|a, b| a.near.total_cmp(&b.near));
        let initial = vec![0u16; group.cycles.len()];
        group.batch.indices = active_indices(&group.slots, &initial);
    }
    for batch in batches.values_mut() {
        batch.fading.sort_by(|a, b| a.near.total_cmp(&b.near));
        batch.quads.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut last: Option<f64> = None;
        for &(near, first, fades) in &batch.quads {
            let quad = [first, first + 2, first + 1, first, first + 3, first + 2];
            batch.indices.extend(quad);
            if !fades {
                batch.fringe.extend(quad);
                continue;
            }
            // A sprite's quads share its place, its nearness, and lie together in the order.
            match batch.sprites.last_mut() {
                Some(sprite) if last == Some(near) => sprite.push(first),
                _ => batch.sprites.push(vec![first]),
            }
            last = Some(near);
        }
    }
    let pages = pages
        .into_iter()
        .map(|page| -> Result<Staged> {
            let size = Extent3d {
                width: u32::try_from(page.width)?,
                height: u32::try_from(page.height)?,
                depth_or_array_layers: 1,
            };
            let mut image = Image::new_uninit(
                size,
                TextureDimension::D2,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::RENDER_WORLD,
            );
            // The page's levels, which the shader takes by the zoom (#839).
            image.texture_descriptor.mip_level_count = u32::try_from(SPRITE_LEVELS)?;
            image.data = Some(page.pixels);
            Ok(Staged::Waiting(image))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Statics {
        batches: batches.into_values().collect(),
        animated: animated.into_values().collect(),
        pages,
        floors,
        glows: glows.into_values().collect(),
        objects: objects.len(),
        drawn,
    })
}

/// Spawns the glows of a sector, a mesh per building's part and one for the rest, of the
/// glows' material; returns the entities.
pub fn spawn_glows(
    commands: &mut Commands,
    glows: Vec<Glows>,
    meshes: &mut Assets<Mesh>,
    material: &Handle<blended::Veiled>,
) -> Vec<Entity> {
    glows
        .into_iter()
        .map(|glow| {
            let mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, glow.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, glow.uvs)
            .with_inserted_indices(Indices::U32(glow.indices));
            let mut entity =
                commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material.clone())));
            if let Some((building, mask)) = glow.part {
                let visibility = if mask == buildings::OUTSIDE {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                entity.insert((buildings::Part { building, mask }, visibility));
            }
            entity.id()
        })
        .collect()
}

/// The bit of a type's flags whose sprites fade about the hero, drawn after it: the trees and
/// the walls of type 25, the floors of type 29 (`0x62FF60`, docs/re/drawing.md, "The trees about
/// the heroes").
const FADES: u32 = 0x10;

/// How far about the hero a sprite fades and how opaque it is there: the balance variables
/// `TransSize` and `TransValu` (`0xAD4DF0`, `0xAD4DF4`), 190 pixels at zoom 1 and 50 out of
/// 255 (docs/02 §6.3), by name in `balance.ron`.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct TreeFade {
    pub radius: f32,
    pub alpha: f32,
}

impl TreeFade {
    /// Reads `TransSize` and `TransValu` from `tables/balance.ron`.
    pub fn read(tables: &crate::tables::Tables) -> Result<Self> {
        let path = tables.path(opensacred_data::tables::BALANCE);
        let balance = tables.balance()?;
        let variable = |name: &str| -> Result<f32> {
            let value = balance
                .f32(name)
                .with_context(|| format!("no {name} in {}", path.display()))?;
            anyhow::ensure!(value.is_finite(), "{name} of {}: {value}", path.display());
            Ok(value)
        };
        Ok(Self {
            radius: variable("TransSize")?,
            alpha: variable("TransValu")?,
        })
    }

    /// The alpha out of 1 that a sprite takes at `offset` from the point it fades about, in the
    /// original's pixels at zoom 1, the point's `k` 0 or [`FADE_DEEPER`]: within the radius
    /// across and down, `G·(1 − k) + (255 − G)·t` out of 255, `t` the distance over the radius
    /// held at 1, `k`'s part fading out over the box's outermost [`FADE_EDGE`] pixels; else 1
    /// (`0x62FF60`; docs/decisions/drawing.md, "Trees' deeper fade from the second on"). As
    /// `sprites.wesl` has it, for the tests.
    #[cfg(test)]
    fn at(&self, offset: Vec2, k: f32) -> f32 {
        if self.radius <= 0.0 || offset.x.abs() >= self.radius || offset.y.abs() >= self.radius {
            return 1.0;
        }
        let t = (offset.length() / self.radius).min(1.0);
        let edge = ((self.radius - offset.x.abs().max(offset.y.abs())) / FADE_EDGE).clamp(0.0, 1.0);
        (self.alpha * (1.0 - k * edge) + (255.0 - self.alpha) * t) / 255.0
    }

    /// The alpha out of 1 that a sprite drawn at the place `order` takes at `at` from `points`,
    /// each a point, its place and the place of its first fading sprite, in their order of
    /// drawing: the least of the points drawn before the sprite whose radius holds `at` across
    /// and down, each of `k` [`FADE_DEEPER`] past its first sprite, else 1 (`0x62FF60`, which
    /// takes the last point's; docs/decisions/drawing.md, "Trees' fade holes merged"). As
    /// `sprites.wesl` has it, for the tests.
    #[cfg(test)]
    fn about(&self, points: &[(Vec2, f64, Option<f64>)], order: f64, at: Vec2) -> f32 {
        let mut alpha: f32 = 1.0;
        for &(point, place, first) in points {
            let offset = at - point;
            if order > place && offset.x.abs() < self.radius && offset.y.abs() < self.radius {
                let deeper = first.is_some_and(|first| order > first);
                alpha = alpha.min(self.at(offset, if deeper { FADE_DEEPER } else { 0.0 }));
            }
        }
        alpha
    }

    /// The alpha out of 1 that a sprite's texel of alpha `texel` shows faded to `faded`: none
    /// where the alpha test drops it, at [`CUTOFF`] or less, else coming in from nothing over
    /// [`FADE_IN`] above the cutoff, or over the texel's own part above it where that is less
    /// (docs/decisions/drawing.md, "Trees' fade hole's soft edge"). As `sprites.wesl`'s `texel`
    /// has it, for the tests.
    #[cfg(test)]
    fn shown(texel: f32, faded: f32) -> f32 {
        let alpha = texel * faded;
        if alpha <= CUTOFF {
            return 0.0;
        }
        alpha * ((alpha - CUTOFF) / FADE_IN.min(texel - CUTOFF)).clamp(0.0, 1.0)
    }
}

/// The original's alpha test of the sprites, which drops their texels of alpha 64 or less:
/// `sprites.wesl`'s, for the tests.
#[cfg(test)]
const CUTOFF: f32 = 64.0 / 255.0;

/// The alpha above [`CUTOFF`] over which a faded texel comes in from nothing: `sprites.wesl`'s,
/// for the tests.
#[cfg(test)]
const FADE_IN: f32 = 32.0 / 255.0;

/// The `k` of a point once a fading sprite has faded about it, the cap of its rise (the float
/// at `0x890820`): the sprites drawn after its first fade to a fifth of `TransValu` at the point
/// (docs/re/drawing.md, "The trees about the heroes").
pub const FADE_DEEPER: f32 = 0.8;

/// The pixels of the box's edge over which a point's `k` fades out, where the original's piece
/// of 64 pixels straddling the box's edge blends its corners' alphas: `sprites.wesl`'s, for the
/// tests.
#[cfg(test)]
const FADE_EDGE: f32 = 64.0;

/// A fading sprite of a batch ([`Fading`]): its [`nearness`], its anchor as the shader takes it
/// (its first corner's), and its rectangle on the original's screen in its pixels at zoom 1,
/// `x0, y0, x1, y1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Faded {
    near: f64,
    anchor: [f32; 4],
    rect: [f32; 4],
}

/// The sprites of a fading type of a batch of a sector's sprites in their order of drawing, and
/// the rectangle that holds them all, among which each point's first is sought
/// ([`first_fading`], #3292).
#[derive(bevy::prelude::Component, Clone, Debug, PartialEq)]
pub struct Fading {
    sprites: Vec<Faded>,
    bounds: [f32; 4],
}

impl Fading {
    /// The fading sprites `sprites`, in their order of drawing; none for none.
    fn of(sprites: Vec<Faded>) -> Option<Self> {
        let bounds = sprites.iter().map(|sprite| sprite.rect).reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })?;
        Some(Self { sprites, bounds })
    }
}

/// The first sprite of a fading type drawn after a point at the place `after` in the order whose
/// rectangle meets the box of `radius` across and down about the point at `point` on the
/// original's screen, among `batches`: its anchor, its place in the cell raised by half a place,
/// so that the shader fades it and those drawn before it to `TransValu` about the point and those
/// after it to a fifth of it (`0x6307BB`, `0x6309B5`; docs/decisions/drawing.md, "Trees' deeper
/// fade from the second on").
pub fn first_fading<'a>(
    after: f64,
    point: Vec2,
    radius: f32,
    batches: impl IntoIterator<Item = &'a Fading>,
) -> Option<[f32; 4]> {
    let meets = |rect: [f32; 4]| {
        rect[0] < point.x + radius
            && rect[2] > point.x - radius
            && rect[1] < point.y + radius
            && rect[3] > point.y - radius
    };
    let mut first: Option<&Faded> = None;
    for batch in batches {
        if !meets(batch.bounds) {
            continue;
        }
        let start = batch.sprites.partition_point(|sprite| sprite.near <= after);
        for sprite in &batch.sprites[start..] {
            if first.is_some_and(|first| sprite.near >= first.near) {
                break;
            }
            if meets(sprite.rect) {
                first = Some(sprite);
                break;
            }
        }
    }
    first.map(|sprite| {
        let [x, y, z, chain] = sprite.anchor;
        [x, y, z, chain + 0.5]
    })
}

/// How many points the sprites fade about at most (`0x62FF60`'s list at `+0x96B3C`, whose count
/// stops at 99, `0x631665`; docs/decisions/drawing.md, "Fade points the nearest 99").
pub const FADE_POINTS: usize = 99;

/// What the sprites fade about, for the sprites' shader (`sprites.wesl`): [`TreeFade`]'s radius
/// and alpha, the count of the points and [`FADE_DEEPER`], then each point on the original's
/// screen with whether it has a first fading sprite, its place in the order of drawing, which only
/// the sprites drawn after it fade about, and its first fading sprite's place ([`first_fading`]),
/// in their order of drawing (`fade_points`). One buffer that every sprite material shares.
#[derive(Resource)]
pub struct Fade {
    pub buffer: Handle<Records>,
    last: Vec<[f32; 4]>,
}

/// Fixed byte capacity of [`Fade::buffer`]: header plus [`FADE_POINTS`] points of three `vec4`
/// slots each, kept constant so changing the point count never reallocates the GPU buffer or
/// invalidates every `SpriteMaterial` bind group (#6113).
#[cfg(not(feature = "webgl"))]
fn fade_buffer(data: Vec<[f32; 4]>) -> Records {
    let entries = 1 + 3 * FADE_POINTS;
    let bytes = u64::try_from(entries * size_of::<[f32; 4]>()).unwrap_or(0);
    let mut buffer = ShaderBuffer::new(data, RenderAssetUsages::default());
    buffer.resize_buffer(bytes);
    buffer
}

/// The texture of [`Fade::buffer`].
#[cfg(feature = "webgl")]
fn fade_buffer(data: Vec<[f32; 4]>) -> Records {
    crate::slots::texture([data.as_slice()])
}

impl FromWorld for Fade {
    fn from_world(world: &mut bevy::prelude::World) -> Self {
        let last = vec![[0.0; 4]];
        let buffer = world
            .resource_mut::<Assets<Records>>()
            .add(fade_buffer(last.clone()));
        Self { buffer, last }
    }
}

impl Fade {
    /// The buffer's data of `size` and `points`, each a point on the original's screen, its
    /// place and its first fading sprite's, up to [`FADE_POINTS`] of them.
    fn data(size: TreeFade, points: &[(Vec2, Vec4, Option<[f32; 4]>)]) -> Vec<[f32; 4]> {
        let points = &points[..points.len().min(FADE_POINTS)];
        let count = u16::try_from(points.len()).map_or(0.0, f32::from);
        let mut data = vec![[size.radius, size.alpha, count, FADE_DEEPER]];
        for (point, place, first) in points {
            let has_first = if first.is_some() { 1.0 } else { 0.0 };
            data.push([point.x, point.y, has_first, 0.0]);
            data.push(place.to_array());
            data.push(first.unwrap_or_default());
        }
        data
    }

    /// Whether some sprite fades about a point: a point with a first fading sprite after it
    /// ([`first_fading`]), which the veil needs (`veil`).
    pub fn fades(&self) -> bool {
        self.last
            .iter()
            .skip(1)
            .step_by(3)
            .any(|point| point[2] > 0.5)
    }

    /// Keeps `points` and `size` in the buffer, where they changed.
    pub fn keep(
        &mut self,
        size: TreeFade,
        points: &[(Vec2, Vec4, Option<[f32; 4]>)],
        buffers: &mut Assets<Records>,
    ) {
        let data = Self::data(size, points);
        if data == self.last {
            return;
        }
        self.last.clone_from(&data);
        if let Some(mut buffer) = buffers.get_mut(&self.buffer) {
            *buffer = fade_buffer(data);
        }
    }

    /// Number of fade points currently stored in the buffer, for tests.
    #[cfg(test)]
    pub(crate) fn point_count(&self) -> usize {
        self.last.len().saturating_sub(1) / 3
    }
}

/// What every sector's sprite materials share: the fade's buffer, and the statics' shadows'
/// materials, when there is a shadow atlas.
#[derive(Clone, Copy)]
pub struct Common<'a> {
    pub fade: &'a Fade,
    pub shadows: Option<&'a StaticShadows>,
}

/// The shadow atlas, relative to the asset directory (`SHADOW_TREE00`).
#[derive(Resource)]
pub struct ShadowAtlas(pub String);

/// The materials of the statics' shadows, which every sector's share, so that the night fades
/// them all (`daynight::shadows`): list 1's, and those drawn right before their sprites in lists
/// 2, 3, and 4 (entries of kind `0x11`, `0x62FF60`; docs/re/drawing.md, "The statics' shadows").
/// The original draws them blended by their alpha, filtered linearly, without the alpha test
/// (`0x631EB0`). Those of the sprites on an upper storey's floor have materials of their own
/// ([`Standing`]).
#[derive(Resource)]
pub struct StaticShadows {
    /// List 1 shadows (`Layer::StaticShadows`).
    pub list1: Handle<SpriteMaterial>,
    /// List 2 kind-`0x11` shadows (`Layer::LateUnderlayShadows`, `[flat, on_floor]`).
    pub late_underlays: [Handle<SpriteMaterial>; 2],
    /// List 3 kind-`0x11` shadows (`Layer::Shadows`, `[flat, on_floor]`).
    pub with_sprites: [Handle<SpriteMaterial>; 2],
    /// List 4 kind-`0x11` shadows (`Layer::OverlayShadows`, `[flat, on_floor]`).
    pub overlays: [Handle<SpriteMaterial>; 2],
}

impl StaticShadows {
    /// Selects the shadow material matching `layer` and `on_floor`.
    pub fn material(&self, layer: Layer, on_floor: bool) -> Handle<SpriteMaterial> {
        let idx = usize::from(on_floor);
        match layer {
            Layer::StaticShadows => self.list1.clone(),
            Layer::LateUnderlayShadows => self.late_underlays[idx].clone(),
            Layer::OverlayShadows => self.overlays[idx].clone(),
            _ => self.with_sprites[idx].clone(),
        }
    }

    /// Iterates every static-shadow material handle so `daynight::shadows` updates all of them.
    pub fn all(&self) -> impl Iterator<Item = &Handle<SpriteMaterial>> {
        std::iter::once(&self.list1)
            .chain(&self.late_underlays)
            .chain(&self.with_sprites)
            .chain(&self.overlays)
    }
}

/// Makes the shadows' materials, when the converted textures have the shadow atlas, and ensures
/// the fringe-shadow placeholder images exist even in scenes without `ShadowsPlugin` (#6198).
fn make_shadows(
    mut commands: Commands,
    atlas: Option<Res<ShadowAtlas>>,
    assets: Res<AssetServer>,
    fade: Res<Fade>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<SpriteMaterial>>,
) {
    crate::shadows::ensure_fringe_images(&mut images);
    let Some(atlas) = atlas else {
        return;
    };
    let texture: Handle<Image> = assets.load_tracked(atlas.0.clone());
    let mut material = |layer, on_floor| {
        materials.add(SpriteMaterial {
            atlas: texture.clone(),
            tint: Vec4::ONE,
            fade: fade.buffer.clone(),
            shadow_coverage: crate::shadows::FRINGE_COVERAGE,
            shadow_depth: crate::shadows::FRINGE_DEPTH,
            frame_offset: Vec4::ZERO,
            pass: Pass::Fringe(layer),
            alpha_test: false,
            on_floor,
            shadow: true,
        })
    };
    commands.insert_resource(StaticShadows {
        list1: material(Layer::StaticShadows, false),
        late_underlays: [
            material(Layer::LateUnderlayShadows, false),
            material(Layer::LateUnderlayShadows, true),
        ],
        with_sprites: [
            material(Layer::Shadows, false),
            material(Layer::Shadows, true),
        ],
        overlays: [
            material(Layer::OverlayShadows, false),
            material(Layer::OverlayShadows, true),
        ],
    });
}

/// Spawns a mesh per atlas and per page and layer, unlit, in its two passes, the shadows' meshes
/// in their one with `shadows`' materials, and the floors that the parts stand on; returns the
/// entities.
pub fn spawn(
    commands: &mut Commands,
    statics: Statics,
    assets: &AssetServer,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<SpriteMaterial>,
    Common { shadows, fade }: Common<'_>,
) -> Vec<Entity> {
    let pages: Vec<Handle<Image>> = statics
        .pages
        .into_iter()
        .map(|page| page.handle(images))
        .collect();
    let mut entities: Vec<Entity> = statics
        .floors
        .into_iter()
        .map(|floor| commands.spawn(floor).id())
        .collect();
    for mut batch in statics.batches {
        let fading = Fading::of(std::mem::take(&mut batch.fading));
        // The sprites are tested against the original's reference, the miniatures are not
        // (docs/re/drawing.md, "Blending"); a shadow's texels are all translucent.
        // The fading batch's texels that the points fade also go into the veil (`veil`, #3851).
        let fades = fading.is_some();
        let (passes, veil): (Vec<Handle<SpriteMaterial>>, _) = match batch.texture.clone() {
            BatchTexture::Shadows => match shadows {
                Some(shadows) => (vec![shadows.material(batch.layer, batch.on_floor)], None),
                None => continue,
            },
            BatchTexture::Atlas(path) => {
                let atlas: Handle<Image> = assets.load_tracked(path);
                (
                    sprite_passes(materials, atlas, fade, batch.layer, false, batch.on_floor),
                    None,
                )
            }
            BatchTexture::Page(page) => {
                let page = pages[page].clone();
                let veil =
                    fades.then(|| veil_pass(materials, page.clone(), fade, true, batch.on_floor));
                (
                    sprite_passes(materials, page, fade, batch.layer, true, batch.on_floor),
                    veil,
                )
            }
        };
        // A sprite batch with sprites of a fading type draws their translucent texels each as a
        // mesh of its own, ordered among the blended things by its place (#3866): the opaque pass
        // and the veil keep the whole batch.
        let split = passes.len() == 2 && !batch.sprites.is_empty();
        let sprites: Vec<(Handle<Mesh>, Option<[f32; 4]>)> = if split {
            batch
                .sprites
                .iter()
                .map(|firsts| {
                    let anchor = firsts
                        .first()
                        .and_then(|&first| usize::try_from(first).ok())
                        .and_then(|first| batch.anchors.get(first).copied());
                    (meshes.add(sprite_mesh(&batch, firsts)), anchor)
                })
                .collect()
        } else {
            Vec::new()
        };
        let fringe = (split && !batch.fringe.is_empty()).then(|| {
            meshes.add(batch_mesh(
                &batch,
                batch.fringe.clone(),
                RenderAssetUsages::RENDER_WORLD,
            ))
        });
        let indices = std::mem::take(&mut batch.indices);
        let mesh = meshes.add(batch_mesh(&batch, indices, RenderAssetUsages::RENDER_WORLD));
        let veil =
            veil.map(|material| (material, Some(RenderLayers::layer(crate::veil::VEIL_LAYER))));
        let fringe_material = passes.get(1).cloned();
        let passes = passes
            .into_iter()
            .enumerate()
            .filter_map(|(pass, material)| {
                // The translucent pass of a split batch: its sprites of no fading type alone.
                let mesh = match (pass, split) {
                    (1, true) => fringe.clone()?,
                    _ => mesh.clone(),
                };
                Some((mesh, material, None, None))
            });
        let sprites = sprites
            .into_iter()
            .filter_map(|(sprite, anchor)| Some((sprite, fringe_material.clone()?, None, anchor)));
        let veil = veil.map(|(material, layers)| (mesh.clone(), material, layers, None));
        for (pass, (mesh, material, layers, order)) in passes.chain(veil).chain(sprites).enumerate()
        {
            let mut entity = commands.spawn((Mesh3d(mesh), MeshMaterial3d(material)));
            if let Some(anim) = batch.anim {
                entity.insert(AnimatedMiniature {
                    anim,
                    atlas_size: batch.atlas_size,
                    last_frame: None,
                });
            }
            if let Some(layers) = layers {
                entity.insert(layers);
            }
            if let Some(anchor) = order {
                entity.insert(SpriteOrder { anchor });
            }
            // The body's pass keeps the batch's fading sprites, once.
            if pass == 0
                && let Some(fading) = fading.clone()
            {
                entity.insert(fading);
            }
            let mesh_id = entity.id();
            entities.push(gate_entity(commands, mesh_id, batch.part, batch.drain));
        }
    }
    for mut group in statics.animated {
        let passes = match group.batch.texture.clone() {
            BatchTexture::Page(page) => sprite_passes(
                materials,
                pages[page].clone(),
                fade,
                group.batch.layer,
                true,
                group.batch.on_floor,
            ),
            BatchTexture::Atlas(path) => sprite_passes(
                materials,
                assets.load_tracked(path),
                fade,
                group.batch.layer,
                false,
                group.batch.on_floor,
            ),
            BatchTexture::Shadows => continue,
        };
        let indices = std::mem::take(&mut group.batch.indices);
        let mesh = meshes.add(batch_mesh(
            &group.batch,
            indices,
            RenderAssetUsages::default(),
        ));
        let mut driver = Some(AnimatedSprites {
            mesh: mesh.clone(),
            slots: group.slots,
            cycles: group.cycles,
            shown: Vec::new(),
        });
        for material in passes {
            let mut entity = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material)));
            if let Some(driver) = driver.take() {
                entity.insert(driver);
            }
            let mesh_id = entity.id();
            entities.push(gate_entity(
                commands,
                mesh_id,
                group.batch.part,
                group.batch.drain,
            ));
        }
    }
    entities
}

/// Attaches building-part and drain-state gating to `mesh_id`, returning the top-level entity to
/// register with the sector.
fn gate_entity(
    commands: &mut Commands,
    mesh_id: Entity,
    part: Option<(buildings::Anchor, u8)>,
    drain: Option<bool>,
) -> Entity {
    match (part, drain) {
        (Some((building, mask)), None) => {
            let visibility = if mask == buildings::OUTSIDE {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            commands
                .entity(mesh_id)
                .insert((buildings::Part { building, mask }, visibility));
            mesh_id
        }
        (None, Some(when_drained)) => {
            let visibility = if liquids::is_drained() == when_drained {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if when_drained {
                commands
                    .entity(mesh_id)
                    .insert((liquids::Drained, visibility));
            } else {
                commands
                    .entity(mesh_id)
                    .insert((liquids::Drains, visibility));
            }
            mesh_id
        }
        (Some((building, mask)), Some(when_drained)) => {
            let part_vis = if mask == buildings::OUTSIDE {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            let drain_vis = if liquids::is_drained() == when_drained {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if when_drained {
                commands
                    .entity(mesh_id)
                    .insert((liquids::Drained, drain_vis));
            } else {
                commands
                    .entity(mesh_id)
                    .insert((liquids::Drains, drain_vis));
            }
            let parent = commands
                .spawn((
                    Transform::IDENTITY,
                    buildings::Part { building, mask },
                    part_vis,
                ))
                .id();
            commands.entity(mesh_id).insert(ChildOf(parent));
            parent
        }
        (None, None) => mesh_id,
    }
}

/// The mesh of `batch`'s vertices, of the triangles `indices`.
fn batch_mesh(batch: &Batch, indices: Vec<u32>, usage: RenderAssetUsages) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, usage)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, batch.positions.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, batch.uvs.clone())
        .with_inserted_attribute(ATTRIBUTE_ANCHOR, batch.anchors.clone())
        .with_inserted_attribute(ATTRIBUTE_SOURCE, batch.sources.clone())
        .with_inserted_attribute(ATTRIBUTE_SCREEN, batch.screens.clone())
        .with_inserted_attribute(ATTRIBUTE_FADE, batch.fades.clone())
        .with_inserted_attribute(ATTRIBUTE_FLOOR, batch.floors.clone())
        .with_inserted_attribute(ATTRIBUTE_FOOTPRINT, batch.footprints.clone())
        .with_inserted_indices(Indices::U32(indices))
}

/// The mesh of the quads of one sprite of `batch` whose first vertices are `firsts`, its vertices
/// `batch`'s, lying in the plane of the screen through its anchor ([`Spot::at`]) for culling,
/// while [`sort_fading`] orders its translucent draw by [`SpriteOrder`] in full `f64` precision.
fn sprite_mesh(batch: &Batch, firsts: &[u32]) -> Mesh {
    let vertices: Vec<usize> = firsts
        .iter()
        .filter_map(|&first| usize::try_from(first).ok())
        .flat_map(|first| first..first + 4)
        .collect();
    let take = |values: &[[f32; 4]]| -> Vec<[f32; 4]> {
        vertices
            .iter()
            .filter_map(|&i| values.get(i).copied())
            .collect()
    };
    let anchors = take(&batch.anchors);
    let positions: Vec<[f32; 3]> = vertices
        .iter()
        .filter_map(|&i| batch.positions.get(i).copied())
        .collect();
    let pick2 = |values: &[[f32; 2]]| -> Vec<[f32; 2]> {
        vertices
            .iter()
            .filter_map(|&i| values.get(i).copied())
            .collect()
    };
    let fades: Vec<f32> = vertices
        .iter()
        .filter_map(|&i| batch.fades.get(i).copied())
        .collect();
    let indices: Vec<u32> = (0..u32::try_from(firsts.len()).unwrap_or(0))
        .flat_map(|quad| {
            let first = quad * 4;
            [first, first + 2, first + 1, first, first + 3, first + 2]
        })
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, pick2(&batch.uvs))
    .with_inserted_attribute(ATTRIBUTE_ANCHOR, anchors)
    .with_inserted_attribute(ATTRIBUTE_SOURCE, take(&batch.sources))
    .with_inserted_attribute(ATTRIBUTE_SCREEN, pick2(&batch.screens))
    .with_inserted_attribute(ATTRIBUTE_FADE, fades)
    .with_inserted_attribute(ATTRIBUTE_FLOOR, take(&batch.floors))
    .with_inserted_attribute(ATTRIBUTE_FOOTPRINT, pick2(&batch.footprints))
    .with_inserted_indices(Indices::U32(indices))
}

/// The material of a fading batch's texels that the points fade, over `atlas`, into the veil
/// (`veil`, [`Pass::Veil`]).
fn veil_pass(
    materials: &mut Assets<SpriteMaterial>,
    atlas: Handle<Image>,
    fade: &Fade,
    alpha_test: bool,
    on_floor: bool,
) -> Handle<SpriteMaterial> {
    materials.add(SpriteMaterial {
        atlas,
        tint: Vec4::ONE,
        fade: fade.buffer.clone(),
        shadow_coverage: crate::shadows::FRINGE_COVERAGE,
        shadow_depth: crate::shadows::FRINGE_DEPTH,
        frame_offset: Vec4::ZERO,
        pass: Pass::Veil,
        alpha_test,
        on_floor,
        shadow: false,
    })
}

/// The materials of a batch's two passes over `atlas`, the second in `layer`.
fn sprite_passes(
    materials: &mut Assets<SpriteMaterial>,
    atlas: Handle<Image>,
    fade: &Fade,
    layer: Layer,
    alpha_test: bool,
    on_floor: bool,
) -> Vec<Handle<SpriteMaterial>> {
    [Pass::Body, Pass::Fringe(layer)]
        .into_iter()
        .map(|pass| {
            materials.add(SpriteMaterial {
                atlas: atlas.clone(),
                tint: Vec4::ONE,
                fade: fade.buffer.clone(),
                shadow_coverage: crate::shadows::FRINGE_COVERAGE,
                shadow_depth: crate::shadows::FRINGE_DEPTH,
                frame_offset: Vec4::ZERO,
                pass,
                alpha_test,
                on_floor,
                shadow: false,
            })
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests;
