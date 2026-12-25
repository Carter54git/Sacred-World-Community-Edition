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
//! one mesh; the animated ones (flag 0x40) show their first frame, still.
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
    Added, AlphaMode, App, Asset, AssetServer, Assets, Commands, Entity, FromWorld, Handle, Image,
    IntoScheduleConfigs, Mesh, Mesh3d, MeshMaterial3d, Plugin, Query, RemovedComponents, Res,
    ResMut, Resource, Startup, TypePath, Vec2, Vec3, Vec4, Visibility,
};
use bevy::render::render_phase::{PhaseItem as _, ViewSortedRenderPhases, sort_phase_system};
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, CompareFunction,
    Extent3d, RenderPipelineDescriptor, SpecializedMeshPipelineError, TextureDimension,
    TextureFormat,
};
use bevy::render::storage::ShaderBuffer;
use bevy::render::sync_world::MainEntity;
use bevy::render::view::ExtractedView;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::shader::ShaderRef;
use opensacred_data::texture;
use opensacred_data::world::{
    SIDE, SPRITE_ALIGN, SPRITE_LEVELS, Sector, Shadow, Sprite, Sprites, StaticObject, World,
    sprite_image,
};

use crate::blended::{self, Layer};
use crate::fixed_step::LoadTracked as _;
use crate::parallel::{self, Spread};
use crate::sectors::Staged;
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
    #[storage(2, read_only)]
    pub fade: Handle<ShaderBuffer>,
    /// Resolved per-pixel dry shadow coverage (`shadows::FRINGE_COVERAGE`, `Rg8Unorm`), read by
    /// [`Pass::Fringe`] in [`Layer::Objects`] (#6198).
    #[texture(3, filterable = false)]
    pub shadow_coverage: Handle<Image>,
    /// Single-sampled `Depth32Float` depth of the nearest dry shadow (`shadows::FRINGE_DEPTH`),
    /// compared against each [`Pass::Fringe`] fragment's depth (#6198).
    #[texture(4, sample_type = "depth")]
    pub shadow_depth: Handle<Image>,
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

/// The sprites' material and its shader.
pub struct StaticsPlugin;

impl Plugin for StaticsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "sprites.wesl");
        app.add_plugins(MaterialPlugin::<SpriteMaterial>::default())
            .init_resource::<Fade>()
            .add_systems(Startup, make_shadows);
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
/// brings them forward a few units at most): over its own lamp, under the next diagonal's.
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
const HIDDEN: u32 = 0x290;
/// The object flag of a building's parts of list 3 that the building's state chooses by their
/// mask (docs/re/drawing.md).
const BUILDING_PART: u32 = 0x8;

/// The building and the mask of `object`, if it is a part of a building: in a building's cell,
/// an object flagged [`BUILDING_PART`] or of a type of lists 0, 2 and 4 ([`UNDERLAY`],
/// [`OVERLAY`]), whatever its flags. The client draws it only while its building's state is its
/// mask (`0x62AE90`): the shells have mask 1, the rooms cut open and their furniture the masks
/// above, and the miniatures under a building mask 0, which no state shows.
fn part_of(object: &StaticObject, sector: &Sector) -> Option<(buildings::Anchor, u8)> {
    if object.flags & BUILDING_PART == 0 && object.type_flags & (UNDERLAY | OVERLAY) == 0 {
        return None;
    }
    buildings::anchor(sector, usize::from(object.cell)).map(|building| (building, object.mask))
}
/// A miniature: a square of its type's atlas instead of a sprite.
const MINIATURE: u32 = 0x20;
/// An animated miniature: a grid of frames, rotated.
const ANIMATED: u32 = 0x40;
/// The side of a miniature atlas, fixed in the original (openheilig).
const MINIATURE_ATLAS: f32 = 256.0;
/// The bits of an object type's flags (its `items.pak` record `+0x00` as a u32) that put its
/// objects in the original's draw lists other than 3 (LGP `sub_80E0E96`, openheilig): `0x4`
/// under the ordinary sprites, in list 0 for a miniature or an object of mask 1, in list 2 for
/// the rest; `0x800000` in list 4, over them.
const UNDERLAY: u32 = 0x4;
const OVERLAY: u32 = 0x80_0000;
/// How far back along the line of sight the objects of lists 0, 1 (the statics' shadows) and 2
/// go: under the sprites of list 3 and the hero, above the ground, their order within a list
/// unchanged, each list a thousand units (30 diagonals) from the next.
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

/// What the quads of a batch share: their texture, their building's part and their layer.
type BatchKey = (Texture, Option<(buildings::Anchor, u8)>, Layer);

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
}

/// A sprite's image over its rectangle, which the converter assembled from its pieces one to one
/// (`world/sprites/<record>.ktx2`, #838): so that filtering blends the texels on either side of a
/// piece's edge as it does inside a piece. The rectangle is the sprite's size from its pieces'
/// smallest corner (docs/02 §3.3, #35). The image's edge texels go on at its right and bottom to
/// whole multiples of [`SPRITE_ALIGN`], its stride, and it has [`SPRITE_LEVELS`] levels (#839).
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

/// The sprite of an object, if it has one with an image and is drawn as a sprite.
fn sprite_of<'a>(object: &StaticObject, sprites: &'a Sprites) -> Option<(u32, &'a Sprite)> {
    if object.flags & (HIDDEN | MINIATURE) != 0 || object.sprite == 0 {
        return None;
    }
    let sprite = sprites
        .sprites
        .get(usize::try_from(object.sprite).ok()?)?
        .as_ref()?;
    Some((object.sprite, sprite))
}

/// The quad of an object: its assembled sprite on its page, or its miniature's square; none
/// when the object has neither or is not drawn.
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
        let [a, b, c, _, _] = mini.params.map(f32::from);
        let (size, source, angle) = if object.flags & ANIMATED != 0 {
            // Columns and rows of frames, a rotation in 1/256 turns, timing and frames: the first
            // frame is drawn, still.
            if a == 0.0 || b == 0.0 {
                return None;
            }
            let size = Vec2::new(MINIATURE_ATLAS / a, MINIATURE_ATLAS / b);
            (
                size,
                [0.0, 0.0, size.x, size.y],
                c * std::f32::consts::TAU / 256.0,
            )
        } else {
            (Vec2::splat(c), [a, b, a + c, b + c], 0.0)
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
            fades: object.type_flags & FADES != 0,
        });
    }
    let sprite = assembled.get(&object.sprite)?;
    let &(page, x, y) = placed.get(&object.sprite)?;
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
        fades: object.type_flags & FADES != 0,
    })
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
/// flag `0x800`, of mask 1, or of mask 2 or more drawn as a sprite (`quad`); `DETAILLEVEL` is 1
/// or more, as the GOG settings have it. A shadow of size 0 draws nothing.
fn shadow_of(object: &StaticObject, quad: Option<&Quad>) -> Option<(Quad, Entry)> {
    let shadow = object.shadow?;
    if object.type_flags & CASTS_SHADOW == 0
        || object.flags & (NO_SHADOW | HIDDEN) != 0
        || shadow.size == 0
    {
        return None;
    }
    let entry = match object.mask {
        1 => Entry::List1,
        2.. if quad.is_some_and(|q| matches!(q.texture, Texture::Page(_))) => Entry::WithSprite,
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
        for (k, &(_, i)) in on.iter().enumerate() {
            pending[i].spot.standing = Some(Standing {
                height,
                back,
                raise: raise(k as f32 + 0.5, on.len()),
                cells,
            });
        }
        floors.push(Floor {
            part,
            height,
            back,
            places: on.into_iter().map(|(place, _)| place).collect(),
        });
    }
    floors
}

/// Adds the quad of `pending` to its batch.
fn add_quad(batches: &mut BTreeMap<BatchKey, Batch>, pending: Pending) -> Result<()> {
    let Pending {
        key,
        texture,
        size,
        quad,
        position,
        spot,
    } = pending;
    let (_, part, layer) = key;
    let batch = batches.entry(key).or_insert(Batch {
        texture,
        part,
        layer,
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
    });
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
    // Each sprite of the sector read once, then packed into pages.
    let wanted: BTreeMap<u32, &Sprite> = objects
        .iter()
        .filter_map(|object| sprite_of(object, sprites))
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
            .filter_map(|object| sprite_of(object, sprites).map(|(id, _)| id))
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
        let quad = quad(object, &assembled, &placed);
        let shadow = shadows.and_then(|_| shadow_of(object, quad.as_ref()));
        if quad.is_none() && shadow.is_none() {
            continue;
        }
        let place = chains.entry(object.cell).or_default();
        let chain = f32::from(*place);
        if quad.is_some() {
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
        let (back, layer) = if object.type_flags & OVERLAY != 0 {
            (-LIST_4_FORWARD, Layer::Objects)
        } else if object.type_flags & UNDERLAY != 0 {
            // A liquid cell's miniatures go under the surface (`0x62AE90`), but a drained one's
            // (`liquids::wet`, #3021).
            if object.flags & MINIATURE != 0 && liquids::wet(sector, cell) {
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
                Entry::WithSprite => (Spot::new(cx, cy, back, chain - 0.5), part, Layer::Shadows),
            };
            let (size, texture) = texture_of(Texture::Shadows)?;
            pending.push(Pending {
                key: (Texture::Shadows, shadow_part, shadow_layer),
                texture,
                size,
                quad: shadow,
                position,
                spot,
            });
        }
        let Some(quad) = quad else {
            continue;
        };
        let spot = Spot::new(cx, cy, back, chain).on_floor(object.floor);
        let (size, source) = texture_of(quad.texture)?;
        // A lamp's glow: each corner of its miniature moved out by its size, so three times it
        // across and down, the whole texture over it (`0x62FF60`).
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
        pending.push(Pending {
            key: (quad.texture, part, layer),
            texture: source,
            size,
            quad,
            position,
            spot,
        });
        drawn += 1;
    }
    let floors = stand_on_floors(&mut pending);
    for quad in pending {
        add_quad(&mut batches, quad)?;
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
/// stops at 99, `0x631665`).
pub const FADE_POINTS: usize = 99;

/// What the sprites fade about, for the sprites' shader (`sprites.wesl`): [`TreeFade`]'s radius
/// and alpha, the count of the points and [`FADE_DEEPER`], then each point on the original's
/// screen with whether it has a first fading sprite, its place in the order of drawing, which only
/// the sprites drawn after it fade about, and its first fading sprite's place ([`first_fading`]),
/// in their order of drawing (`fade_points`). One buffer that every sprite material shares.
#[derive(Resource)]
pub struct Fade {
    pub buffer: Handle<ShaderBuffer>,
    last: Vec<[f32; 4]>,
}

/// Fixed byte capacity of [`Fade::buffer`]: header plus [`FADE_POINTS`] points of three `vec4`
/// slots each, kept constant so changing the point count never reallocates the GPU buffer or
/// invalidates every `SpriteMaterial` bind group (#6113).
fn fade_buffer(data: Vec<[f32; 4]>) -> ShaderBuffer {
    let entries = 1 + 3 * FADE_POINTS;
    let bytes = u64::try_from(entries * size_of::<[f32; 4]>()).unwrap_or(0);
    let mut buffer = ShaderBuffer::new(data, RenderAssetUsages::default());
    buffer.resize_buffer(bytes);
    buffer
}

impl FromWorld for Fade {
    fn from_world(world: &mut bevy::prelude::World) -> Self {
        let last = vec![[0.0; 4]];
        let buffer = world
            .resource_mut::<Assets<ShaderBuffer>>()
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
        buffers: &mut Assets<ShaderBuffer>,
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
/// them all (`daynight::shadows`): list 1's, and those drawn with their sprites. The original
/// draws them blended by their alpha, filtered linearly, without the alpha test (`0x631EB0`).
/// Those of the sprites on an upper storey's floor have a material of their own ([`Standing`]).
#[derive(Resource)]
pub struct StaticShadows {
    pub list1: Handle<SpriteMaterial>,
    pub with_sprites: Handle<SpriteMaterial>,
    pub on_floors: Handle<SpriteMaterial>,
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
            pass: Pass::Fringe(layer),
            alpha_test: false,
            on_floor,
            shadow: true,
        })
    };
    commands.insert_resource(StaticShadows {
        list1: material(Layer::StaticShadows, false),
        with_sprites: material(Layer::Shadows, false),
        on_floors: material(Layer::Shadows, true),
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
                Some(shadows) if batch.layer == Layer::StaticShadows => {
                    (vec![shadows.list1.clone()], None)
                }
                Some(shadows) if batch.on_floor => (vec![shadows.on_floors.clone()], None),
                Some(shadows) => (vec![shadows.with_sprites.clone()], None),
                None => continue,
            },
            BatchTexture::Atlas(path) => {
                let atlas: Handle<Image> = assets.load_tracked(path);
                let veil =
                    fades.then(|| veil_pass(materials, atlas.clone(), fade, false, batch.on_floor));
                (
                    sprite_passes(materials, atlas, fade, batch.layer, false, batch.on_floor),
                    veil,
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
        let fringe = (split && !batch.fringe.is_empty())
            .then(|| meshes.add(batch_mesh(&batch, batch.fringe.clone())));
        let indices = std::mem::take(&mut batch.indices);
        let mesh = meshes.add(batch_mesh(&batch, indices));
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
            // A building's parts show while its state is their mask, the shells' outside.
            if let Some((building, mask)) = batch.part {
                let visibility = if mask == buildings::OUTSIDE {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                entity.insert((buildings::Part { building, mask }, visibility));
            }
            entities.push(entity.id());
        }
    }
    entities
}

/// The mesh of `batch`'s vertices, of the triangles `indices`.
fn batch_mesh(batch: &Batch, indices: Vec<u32>) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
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
                pass,
                alpha_test,
                on_floor,
                shadow: false,
            })
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;

    use opensacred_data::world::{Cell, Sprite};

    use super::*;

    /// The order of drawing's shader library.
    pub(crate) const ORDER: &str = include_str!("order.wesl");

    /// A constant `name` of a shader's `source`: the order of drawing (`order.wesl`), which the
    /// sprites' shader uses, or the models' shader.
    pub(crate) fn shader_constant(source: &str, name: &str) -> f32 {
        let line = source
            .lines()
            .find(|l| l.starts_with(&format!("const {name}: f32 = ")))
            .unwrap();
        let value = line.split('=').nth(1).unwrap().trim().trim_end_matches(';');
        // A number, or a quotient of two.
        let number = |text: &str| text.trim().parse::<f32>().unwrap();
        value
            .split_once('/')
            .map_or_else(|| number(value), |(a, b)| number(a) / number(b))
    }

    /// Writes an 8-bit RGBA texture of `width` × `height` pixels, all of `colour`, as the converter
    /// writes the world's atlases.
    fn write_atlas(path: &Path, width: u32, height: u32, colour: [u8; 4]) {
        let pixels: Vec<u8> = (0..width * height).flat_map(|_| colour).collect();
        let file = texture::write(texture::Encoding::Rgba8, width, height, &[pixels]).unwrap();
        fs::write(path, file).unwrap();
    }

    /// A sprite of `width` × `height` pixels whose image covers it whole.
    fn whole(width: u16, height: u16) -> Sprite {
        Sprite {
            width,
            height,
            rect: [0, 0, width, height],
        }
    }

    /// Writes the image of each of `sprites` under `dir/world`, all opaque white, as the converter
    /// writes them (#838, #839).
    fn write_sprites(dir: &Path, sprites: &Sprites) {
        fs::create_dir_all(dir.join("world").join(opensacred_data::world::SPRITES_DIR)).unwrap();
        for (id, sprite) in sprites.sprites.iter().enumerate() {
            let Some(sprite) = sprite else { continue };
            let [x0, y0, x1, y1] = sprite.rect.map(usize::from);
            let (width, height) = (x1 - x0, y1 - y0);
            let id = u32::try_from(id).unwrap();
            fs::write(
                dir.join("world").join(sprite_image(id, texture::EXTENSION)),
                sprite_file(width, height, &[255; 4].repeat(width * height)),
            )
            .unwrap();
        }
    }

    #[test]
    fn what_stands_on_a_floor_lies_in_front_of_it() {
        // A floor of the cell (3300, 2500), its plane 112 or 224 units of the models' height high
        // (`+0x33` 4 or 8).
        for height in [112, 224] {
            let spot = Spot::new(3300.5, 2500.5, 0.0, 0.0).on_floor(Some(height));
            let h = f32::from(height) * iso::PIXELS_PER_MODEL_HEIGHT;
            // A model standing anywhere on a cell of the floor around it: its foot on the screen
            // `h` pixels above its ground point, its place its cell's centre after its statics.
            for (cx, cy) in [(3300, 2500), (3298, 2503), (3304, 2497)] {
                let place = iso::ground(cx as f32 + 0.5, cy as f32 + 0.5);
                let model = nearness([place.x, 0.0, place.z, crate::models::PLACE]);
                for (dx, dy) in [(0.0, 0.0), (0.99, 0.0), (0.0, 0.99), (0.99, 0.99)] {
                    let (gx, gy) = (cx as f32 + dx, cy as f32 + dy);
                    let foot = Vec2::new(48.0 * (gx - gy), 24.0 * (gx + gy) - h);
                    let floor = nearness(spot.anchor_at(foot));
                    // In front by more than the half unit a model spreads about its place, of the
                    // floor and of the quads standing on it, however far they come forward.
                    let standing = floor + f64::from(ON_FLOOR + FLOOR_ROOM);
                    assert!(
                        model - 0.5 > standing,
                        "{height} ({gx}, {gy}): {model} {standing}"
                    );
                    // The floor further up the screen, further back on it, lies further back.
                    let above = nearness(spot.anchor_at(foot - Vec2::new(0.0, 24.0)));
                    assert!(above < floor - 30.0, "{height} ({gx}, {gy})");
                }
            }
            // Its anchor is the ground point under the floor's point, `FLOOR_BEHIND` back.
            let corner = Vec2::new(48.0 * 0.3, 24.0 * 5000.0 - h);
            let ground = Vec3::from_array(spot.anchor_at(corner)[..3].try_into().unwrap())
                - iso::forward() * FLOOR_BEHIND;
            let (cx, cy) = (ground.x / iso::CELL, ground.z / iso::CELL);
            assert!((48.0 * (cx - cy) - corner.x).abs() < 1e-2);
            assert!((24.0 * (cx + cy) - (corner.y + h)).abs() < 1e-2);
            assert!(ground.y.abs() < 1e-3);
        }
        // Any other sprite takes its own anchor at every corner.
        let spot = Spot::new(3300.5, 2500.5, 0.0, 3.0);
        assert_eq!(spot.anchor_at(Vec2::new(10.0, 20.0)), spot.placed());
    }

    /// The quads of the house of [`floor_house`]'s part, by their objects.
    const WALL: usize = 0;
    const FLOOR: usize = 1;
    const CARPET: usize = 2;
    const CHEST: usize = 3;
    const FRONT: usize = 4;
    const BED: usize = 5;

    /// A building over the cells (4..=12, 5..=20), its anchor at (8, 8), as the house of sector
    /// 52,39, with its floor 2's parts, of mask 4, and an object outside it, their sprites over
    /// their whole rectangles, built in a directory named after `name`: the statics, and the
    /// height of the floor's plane in pixels.
    fn floor_house(name: &str) -> (Statics, f32) {
        let dir =
            std::env::temp_dir().join(format!("opensacred-game-{name}-{}", std::process::id()));
        fs::create_dir_all(dir.join("world")).unwrap();
        write_atlas(&dir.join("world").join("atlas.ktx2"), 8, 8, [255; 4]);
        let world = World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: vec!["atlas.ktx2".into()],
            assembled_from: Vec::new(),
        };
        // Sprites over their whole rectangles: a floor, a carpet, a chest, a wall and a bed.
        let sprite = |width, height| Some(whole(width, height));
        let sprites = Sprites {
            sprites: vec![
                None,
                sprite(400, 300),
                sprite(200, 150),
                sprite(60, 60),
                sprite(100, 400),
                sprite(190, 150),
            ],
        };
        write_sprites(&dir, &sprites);
        // A building over the cells (4..=12, 5..=20), its anchor at (8, 8), as the house of
        // sector 52,39.
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0,
        };
        let mut cells = vec![cell; SIDE * SIDE];
        for cy in 5..=20i8 {
            for cx in 4..=12i8 {
                let at =
                    &mut cells[usize::try_from(cy).unwrap() * SIDE + usize::try_from(cx).unwrap()];
                at.flags = buildings::BUILDING_CELL;
                at.offsets = [8 - cx, 8 - cy];
            }
        }
        // Its floor 2's parts, of mask 4, at `(x, y)` on the screen, and an object outside it.
        let side = u16::try_from(SIDE).unwrap();
        let object = |cx: u16, cy: u16, sprite, (x, y), type_flags, floor| StaticObject {
            cell: cy * side + cx,
            kind: 1,
            flags: BUILDING_PART,
            x,
            y,
            record: 0,
            type_flags,
            mask: 4,
            sprite,
            miniature: None,
            shadow: None,
            floor,
            children: Vec::new(),
        };
        // The floor's plane 140 units high (`+0x33` 5), 240 pixels over the ground.
        let height = 140;
        let h = f32::from(height) * iso::PIXELS_PER_MODEL_HEIGHT;
        let mut outside = object(30, 30, 3, (0, 1440), 9, None);
        outside.flags = 0;
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: vec![
                // A wall of the row before the floor's.
                object(4, 5, 4, (-98, -300), 9, None),
                // The floor, of a cell at the back.
                object(5, 5, 1, (-200, 24), 0x209, Some(height)),
                // A carpet with its top corner at its cell's point on the floor, its art reaching
                // six rows down the screen, as the carpet of that house does.
                object(8, 8, 2, (-100, 168), 9, None),
                // A chest on the carpet, three rows down the screen.
                object(9, 10, 3, (-78, 210), 9, None),
                // A wall at the front corner, which reaches down to the ground.
                object(12, 20, 4, (-434, 452), 9, None),
                // A bed by the cell (9, 9) on its diagonal, drawn after that cell, its art
                // reaching left and three rows down the screen.
                object(10, 8, 5, (-60, 150), 9, None),
                outside,
            ],
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let statics = build(&dir, &world, &sprites, None, &sector, Spread::Alone).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        (statics, h)
    }

    /// The depth that the sprites' shader gives quad `q` of `batch` at `p` on the screen, from
    /// its corners, linear across its rectangle: the depth of its place, or the floor's plane's
    /// brought forward over the floor's part, whichever is nearer (`sprites.wesl`).
    fn quad_depth(batch: &Batch, q: usize, p: Vec2) -> f64 {
        let corners = 4 * q..4 * q + 4;
        let s: Vec<Vec2> = batch.screens[corners.clone()]
            .iter()
            .map(|&s| Vec2::from(s))
            .collect();
        let tx = f64::from((p.x - s[0].x) / (s[1].x - s[0].x));
        let ty = f64::from((p.y - s[0].y) / (s[3].y - s[0].y));
        let lerp = |v: Vec<f64>| {
            let top = v[0] + (v[1] - v[0]) * tx;
            let bottom = v[3] + (v[2] - v[3]) * tx;
            top + (bottom - top) * ty
        };
        let own = lerp(
            batch.anchors[corners.clone()]
                .iter()
                .map(|&a| nearness(a))
                .collect(),
        );
        let floor = lerp(
            batch.floors[corners.clone()]
                .iter()
                .map(|&a| nearness(a))
                .collect(),
        );
        let over = (0..2).all(|axis| {
            let f = lerp(
                batch.footprints[corners.clone()]
                    .iter()
                    .map(|f| f64::from(f[axis]))
                    .collect(),
            );
            (0.0..1.0).contains(&f)
        });
        if over { own.max(floor) } else { own }
    }

    /// Whether quad `q` of `batch` covers `p` on the screen.
    fn covers(batch: &Batch, q: usize, p: Vec2) -> bool {
        let [x0, y0] = batch.screens[4 * q];
        let [x1, y1] = batch.screens[4 * q + 2];
        (x0..x1).contains(&p.x) && (y0..y1).contains(&p.y)
    }

    /// Points of a rectangle of the screen, ten steps across and down.
    fn grid(x: f32, y: f32, w: f32, h: f32) -> impl Iterator<Item = Vec2> {
        (0..=10u8).flat_map(move |i| {
            (0..=10u8)
                .map(move |j| Vec2::new(x + w * f32::from(i) / 10.0, y + h * f32::from(j) / 10.0))
        })
    }

    #[test]
    fn what_stands_on_a_floor_lies_over_it_whole() {
        let (statics, h) = floor_house("floor");
        let batch = statics
            .batches
            .iter()
            .find(|b| b.part == Some(((8, 8), 4)))
            .unwrap();
        let other = statics.batches.iter().find(|b| b.part.is_none()).unwrap();
        assert!(batch.on_floor && !other.on_floor);
        let depth = |q, p| quad_depth(batch, q, p);
        let (wall, floor, carpet, chest, front) = (WALL, FLOOR, CARPET, CHEST, FRONT);
        // The carpet over all its rows, and the chest over the carpet, in front of the floor's
        // plane, as the original draws them over it.
        for p in grid(-100.0, 168.0, 200.0, 150.0) {
            assert!(
                depth(carpet, p) > depth(floor, p) + f64::from(ON_FLOOR) - 1e-3,
                "{p}"
            );
        }
        for p in grid(-78.0, 210.0, 60.0, 60.0) {
            assert!(depth(chest, p) > depth(carpet, p), "{p}");
            assert!(depth(chest, p) > depth(floor, p), "{p}");
        }
        // A model on the floor in front of them, at the cell (11, 11), its foot on the floor at
        // its cell's centre, lies in front of them from its head down to its cell's front corner.
        let place = iso::ground(11.5, 11.5);
        let model = nearness([place.x, 0.0, place.z, crate::models::PLACE]) - 0.5;
        let foot = Vec2::new(0.0, 24.0 * 23.0 - h);
        for p in grid(-30.0, foot.y - 120.0, 60.0, 144.0) {
            assert!(model > depth(carpet, p) && model > depth(chest, p), "{p}");
        }
        // Where a sprite does not reach below its cell's point on the floor by half a cell, its
        // place: the carpet's top corner.
        let top = Vec2::new(0.0, 168.0);
        assert_eq!(depth(carpet, top), nearness(batch.anchors[4 * carpet]));
        // The wall before the floor stands on none; the wall at the front comes forward over the
        // floor's part alone, not down to the ground before the building.
        assert!(
            (4 * wall..4 * wall + 4)
                .all(|i| batch.floors[i] == batch.anchors[i] && batch.footprints[i] == [-1.0; 2])
        );
        let ground = Vec2::new(-384.0, 24.0 * 33.0);
        assert_eq!(depth(front, ground), nearness(batch.anchors[4 * front]));
        let edge = Vec2::new(-384.0, 24.0 * 33.0 - h + 20.0);
        assert!(depth(front, edge) > depth(floor, edge));
    }

    /// Where `world` shows on the original's screen at zoom 1.
    fn on_screen(world: Vec3) -> Vec2 {
        let forward = iso::forward();
        let ground = world + forward * (world.y / -forward.y);
        let (cx, cy) = (ground.x / iso::CELL, ground.z / iso::CELL);
        Vec2::new(48.0 * (cx - cy), 24.0 * (cx + cy))
    }

    /// The depth that the models' shader gives a vertex at `world` of a model anchored at
    /// `anchor`, standing on `floor` ([`Floor::under`], zero on none), as [`nearness`] has it
    /// (`models.wesl`).
    fn model_depth(world: Vec3, anchor: Vec4, floor: Vec4) -> f64 {
        let models = include_str!("models.wesl");
        let back = -iso::forward();
        let own = f64::from((world - anchor.truncate()).dot(back));
        let depth = nearness([anchor.x, 0.0, anchor.z, anchor.w])
            + f64::from(shader_constant(models, "SQUEEZE")) * own;
        if floor.w < 0.5 {
            return depth;
        }
        let plane = world + back * ((floor.x - world.y) / back.y);
        let under = Vec3::new(plane.x, 0.0, plane.z) - back * floor.y;
        let on_floor = nearness([under.x, under.y, under.z, 0.0])
            + f64::from(shader_constant(models, "ON_FLOOR_SQUEEZE")) * own;
        depth.max(on_floor)
    }

    #[test]
    fn a_model_on_a_floor_lies_over_it_whole() {
        // On the floor, a model keeps its parts half a unit apart a step of the depth buffer (a
        // thousandth of a unit) apart; one 80 units deep, its root anywhere in its cell, stays in
        // front of the floor's own place in its cell's chain, 32 places at most.
        let squeeze = shader_constant(include_str!("models.wesl"), "ON_FLOOR_SQUEEZE");
        assert!(squeeze * 0.5 >= 0.001);
        assert!(f64::from(ON_FLOOR - squeeze * (40.0 + 33.0)) > CHAIN * 32.0);
        let (statics, h) = floor_house("model-floor");
        let part = ((8, 8), 4);
        let batch = statics
            .batches
            .iter()
            .find(|b| b.part == Some(part))
            .unwrap();
        let floor = statics.floors.iter().find(|f| f.part == part).unwrap();
        // A model on the floor at the cell (9, 9), drawn after the carpet and before the bed of
        // its diagonal, its anchor the centre of its cell at the floor's height.
        let lift = iso::height(h);
        let centre = iso::ground(9.5, 9.5);
        let anchor = Vec4::new(centre.x, lift, centre.z, crate::models::PLACE);
        let on = floor.under(crate::models::place_of(centre));
        assert_eq!((on.x, on.w), (lift, 1.0));
        // Its vertices from a little behind its cell's centre to a cell forward of it, on the
        // floor and above.
        let (mut cut, mut over, mut under) = (0, 0, 0);
        for i in 0..=7u8 {
            for j in 0..=7u8 {
                for up in [0.0, 10.0, 40.0] {
                    let (du, dv) = (f32::from(i) / 5.0 - 0.4, f32::from(j) / 5.0 - 0.4);
                    let world = iso::ground(9.5 + du, 9.5 + dv) + Vec3::Y * (lift + up);
                    let p = on_screen(world);
                    let plane = quad_depth(batch, FLOOR, p);
                    let alone = model_depth(world, anchor, Vec4::ZERO);
                    let depth = model_depth(world, anchor, on);
                    // At its place alone, the floor's plane hides the vertices past its cell's
                    // front corner; standing on the floor, it lies in front of the plane.
                    if alone < plane {
                        cut += 1;
                    }
                    assert!(depth > plane, "({du}, {dv}) {up}: {depth} {plane}");
                    // Where the plane brings it forward, over the carpet drawn before it and under
                    // the bed drawn after it, as the original draws them.
                    if depth > alone {
                        if covers(batch, CARPET, p) {
                            assert!(depth > quad_depth(batch, CARPET, p), "({du}, {dv}) {up}");
                            over += 1;
                        }
                        if covers(batch, BED, p) {
                            assert!(depth < quad_depth(batch, BED, p), "({du}, {dv}) {up}");
                            under += 1;
                        }
                    }
                }
            }
        }
        assert!(cut > 0 && over > 0 && under > 0, "{cut} {over} {under}");
    }

    #[test]
    fn a_buildings_parts_are_found_by_their_flag_and_cell() {
        let cell = |flags| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags,
            ground: 0,
        };
        let part = |flags, type_flags, mask| StaticObject {
            cell: 0,
            kind: 1,
            flags,
            x: 0,
            y: 0,
            record: 0,
            type_flags,
            mask,
            sprite: 1,
            miniature: None,
            shadow: None,
            floor: None,
            children: Vec::new(),
        };
        let sector = |flags| Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![cell(flags); SIDE * SIDE],
            statics: Vec::new(),
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        // A room's candle and the shell's wall, of the building at their cell's offsets (none
        // here); a part outside a building, an ordinary static.
        assert_eq!(part_of(&part(0x8, 0x9, 2), &sector(0x3)), Some(((0, 0), 2)));
        assert_eq!(part_of(&part(0x8, 0x9, 1), &sector(0x1)), Some(((0, 0), 1)));
        assert_eq!(part_of(&part(0x8, 0x9, 4), &sector(0x0)), None);
        assert_eq!(part_of(&part(0x0, 0x1_0009, 2), &sector(0x1)), None);
        // In a building's cell the objects of lists 0, 2 and 4 are parts whatever their flags: a
        // slab's miniature of mask 0 under the chapel's stairs, which no state shows (#82), a
        // flower of mask 1 and an object over the sprites; outside a building, none.
        assert_eq!(
            part_of(&part(0x20, 0xC, 0), &sector(0x1)),
            Some(((0, 0), 0))
        );
        assert_eq!(part_of(&part(0x0, 0xD, 1), &sector(0x1)), Some(((0, 0), 1)));
        assert_eq!(
            part_of(&part(0x0, 0x80_0009, 2), &sector(0x1)),
            Some(((0, 0), 2))
        );
        assert_eq!(part_of(&part(0x20, 0xC, 0), &sector(0x0)), None);
    }

    #[test]
    fn a_sprites_image_is_read_over_its_rectangle_and_packed_at_its_levels() {
        let dir =
            std::env::temp_dir().join(format!("opensacred-game-pieces-{}", std::process::id()));
        let images = dir.join(opensacred_data::world::SPRITES_DIR);
        fs::create_dir_all(&images).unwrap();
        // The image of a sprite of 10 × 5 from its pieces' smallest corner at (2, 1), red, as the
        // converter writes it: repeated to 16 × 8, with its levels.
        let red = [255, 0, 0, 255];
        fs::write(
            images.join("00001.ktx2"),
            sprite_file(10, 5, &red.repeat(50)),
        )
        .unwrap();
        let sprite = Sprite {
            width: 10,
            height: 5,
            rect: [2, 1, 12, 6],
        };
        let image = read_sprite(&dir, 1, &sprite).unwrap();
        assert_eq!(
            (image.rect, image.width, image.height, image.stride),
            ([2, 1, 12, 6], 10, 5, (16, 8))
        );
        assert_eq!(
            image.levels.iter().map(Vec::len).collect::<Vec<_>>(),
            [4 * 16 * 8, 4 * 8 * 4, 4 * 4 * 2, 4 * 2]
        );
        // An image of another size than its rectangle does not draw, nor one without its levels.
        let other = Sprite {
            rect: [0, 0, 8, 4],
            ..sprite
        };
        let error = read_sprite(&dir, 1, &other).err().unwrap().to_string();
        assert!(error.contains("16 × 8 texels of 4 levels"), "{error}");
        let single = texture::write(texture::Encoding::Rgba8, 16, 8, &[red.repeat(16 * 8)]);
        fs::write(images.join("00002.ktx2"), single.unwrap()).unwrap();
        let error = read_sprite(&dir, 2, &sprite).err().unwrap().to_string();
        assert!(error.contains("of 1 levels"), "{error}");
        fs::remove_dir_all(&dir).unwrap();
        // Two of them on a page, at multiples of the alignment and whole at every level.
        let grey = Assembled {
            rect: [0, 0, 3, 3],
            width: 3,
            height: 3,
            stride: (8, 8),
            levels: (0..SPRITE_LEVELS)
                .map(|n| vec![7; 4 * (8 >> n) * (8 >> n)])
                .collect(),
        };
        let sprites = BTreeMap::from([(1, image), (2, grey)]);
        let (pages, placed) = pack(&sprites, Spread::Wide);
        assert_eq!(pages.len(), 1);
        let page = &pages[0];
        assert_eq!((page.width, page.height), (PAGE, SPRITE_ALIGN));
        let expected_bytes: usize = (0..SPRITE_LEVELS)
            .map(|n| 4 * (page.width >> n) * (page.height >> n))
            .sum();
        assert_eq!(page.pixels.len(), expected_bytes);
        for n in 0..SPRITE_LEVELS {
            assert_eq!(
                page.level(n).len(),
                4 * (page.width >> n) * (page.height >> n)
            );
        }
        let (_, x1, y1) = placed[&1];
        let (_, x2, y2) = placed[&2];
        assert!([x1, y1, x2, y2].iter().all(|v| v % SPRITE_ALIGN == 0));
        assert!(x1 + 16 <= x2 || x2 + 8 <= x1 || y1 != y2);
        let at = |n: usize, x: usize, y: usize| {
            let at = 4 * (y * (page.width >> n) + x);
            &page.level(n)[at..at + 4]
        };
        for n in 0..SPRITE_LEVELS {
            assert_eq!(at(n, (x1 + 15) >> n, (y1 + 7) >> n), red, "level {n}");
            assert_eq!(at(n, x2 >> n, y2 >> n), [7; 4], "level {n}");
        }
    }

    #[test]
    fn a_lamps_miniature_glows_three_times_its_size_about_it() {
        let dir = std::env::temp_dir().join(format!("opensacred-game-glow-{}", std::process::id()));
        fs::create_dir_all(dir.join("world")).unwrap();
        write_atlas(&dir.join("world").join("mini.ktx2"), 256, 256, [255; 4]);
        let world = World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: vec!["mini.ktx2".into()],
            assembled_from: Vec::new(),
        };
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0,
        };
        // Two miniatures of 32 pixels in cell (5, 5): a lamp's and another's.
        let object = |type_flags| StaticObject {
            cell: 5 * u16::try_from(SIDE).unwrap() + 5,
            kind: 1053,
            flags: MINIATURE,
            x: 0,
            y: 240,
            record: 0,
            type_flags,
            mask: 0,
            sprite: 0,
            miniature: Some(opensacred_data::world::Miniature {
                atlas: 0,
                params: [0, 0, 32, 0, 0],
            }),
            shadow: None,
            floor: None,
            children: Vec::new(),
        };
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![cell; SIDE * SIDE],
            statics: vec![object(LIGHT | 0x8), object(0x8)],
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let statics = build(
            &dir,
            &world,
            &Sprites {
                sprites: Vec::new(),
            },
            None,
            &sector,
            Spread::Alone,
        )
        .unwrap();
        fs::remove_dir_all(&dir).unwrap();
        let [glow] = &statics.glows[..] else {
            panic!("{} glows", statics.glows.len());
        };
        assert_eq!(glow.positions.len(), 4);
        let mini: Vec<Vec3> = statics.batches[0].positions[..4]
            .iter()
            .map(|&p| Vec3::from(p))
            .collect();
        let lit: Vec<Vec3> = glow.positions.iter().map(|&p| Vec3::from(p)).collect();
        let across = |q: &[Vec3]| (q[1] - q[0]).dot(iso::right());
        let centre = |q: &[Vec3]| (q[0] + q[2]) / 2.0;
        assert!((across(&lit) - 3.0 * across(&mini)).abs() < 1e-3);
        let off = centre(&lit) - centre(&mini);
        assert!(off.dot(iso::right()).abs() < 1e-3 && off.dot(iso::up()).abs() < 1e-3);
        // In front of its lamp.
        assert!((off.dot(iso::forward()) + GLOW_FORWARD).abs() < 1e-3);
    }

    #[test]
    fn a_liquid_cells_miniatures_lie_between_the_ground_and_the_surface() {
        let dir =
            std::env::temp_dir().join(format!("opensacred-game-liquid-{}", std::process::id()));
        fs::create_dir_all(dir.join("world")).unwrap();
        write_atlas(&dir.join("world").join("mini.ktx2"), 256, 256, [255; 4]);
        let world = World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: vec!["mini.ktx2".into()],
            assembled_from: Vec::new(),
        };
        // Water in cell (5, 5), the bank in (6, 5) at height 0.
        let cell = |ground, heights| Cell {
            tile: 0,
            overlays: Vec::new(),
            heights,
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground,
        };
        // An underlay's miniature of `size` pixels with its top left corner at `(x, y)`.
        let object = |column: usize, x, y, size| StaticObject {
            cell: u16::try_from(5 * SIDE + column).unwrap(),
            kind: 1053,
            flags: MINIATURE,
            x,
            y,
            record: 0,
            type_flags: UNDERLAY,
            mask: 0,
            sprite: 0,
            miniature: Some(opensacred_data::world::Miniature {
                atlas: 0,
                params: [0, 0, size, 0, 0],
            }),
            shadow: None,
            floor: None,
            children: Vec::new(),
        };
        // How far behind a vertex along the line of sight a surface lies at the vertex's place on
        // screen: a surface `back` behind a bed at height `bed` pixels. The shader moves a sprite
        // a few units at most.
        let behind =
            |p: Vec3, back: f32, bed: f32| back + (p.y - iso::height(bed)) / -iso::forward().y;
        let shift = 5.0;
        // The water's cell at height 0 and at either end of the heights counted, where the
        // anchors at height 0 take its miniatures furthest from the cell's height.
        for lift in [0_i8, -68, 25] {
            let mut cells = vec![cell(0x40, [0; 4]); SIDE * SIDE];
            cells[5 * SIDE + 5] = cell(0x90, [lift; 4]);
            // The centres of the two cells are at (0, 264 - lift) and (48, 288) on screen. In
            // the water, the tallest reach counted: from 68 pixels above the centre to 139 below;
            // on the bank, 124 below.
            let top = 264 - 68 - i32::from(lift);
            let sector = Sector {
                x: 0,
                y: 0,
                id: 0,
                liquids: [0; 2],
                cells,
                statics: vec![object(5, -103, top, 207), object(6, 0, 288, 124)],
                layers: Vec::new(),
                buildings: Vec::new(),
            };
            let statics = build(
                &dir,
                &world,
                &Sprites {
                    sprites: Vec::new(),
                },
                None,
                &sector,
                Spread::Alone,
            )
            .unwrap();
            // Blended with the liquids' layers on either side of the surfaces.
            let layer = |layer| -> Vec<Vec3> {
                let [batch] = &statics
                    .batches
                    .iter()
                    .filter(|b| b.layer == layer)
                    .collect::<Vec<_>>()[..]
                else {
                    panic!("one batch of {layer:?}");
                };
                batch.positions.iter().map(|&p| Vec3::from(p)).collect()
            };
            let (wet, dry) = (layer(Layer::UnderLiquids), layer(Layer::Underlays));
            assert_eq!((wet.len(), dry.len()), (4, 4));
            // A bed up to 61 pixels off the cell's height; the surface flat at height 0
            // (`liquids::build`).
            let lift = f32::from(lift);
            for &p in &wet {
                for bed in [lift - 61.25, lift + 61.25] {
                    assert!(
                        behind(p, iso::GROUND_BEHIND, bed) > shift,
                        "the ground over {p} at {lift}"
                    );
                }
                assert!(
                    behind(p, liquids::BACK, 0.0) < -shift,
                    "the water under {p} at {lift}"
                );
            }
            for &p in &dry {
                assert!(
                    behind(p, liquids::BACK, 0.0) > shift,
                    "the water over {p} at {lift}"
                );
            }
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn sprites_at_one_depth_come_forward_in_the_original_order() {
        // An atlas of 8 × 8 pixels, and a sprite of one piece of it.
        let dir =
            std::env::temp_dir().join(format!("opensacred-game-order-{}", std::process::id()));
        fs::create_dir_all(dir.join("world")).unwrap();
        write_atlas(&dir.join("world").join("atlas.ktx2"), 8, 8, [255; 4]);
        let world = World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: vec!["atlas.ktx2".into()],
            assembled_from: Vec::new(),
        };
        let sprites = Sprites {
            sprites: vec![None, Some(whole(8, 8))],
        };
        write_sprites(&dir, &sprites);
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0,
        };
        let object = |column: u16, row: u16| StaticObject {
            cell: row * u16::try_from(SIDE).unwrap() + column,
            kind: 1,
            flags: 0,
            x: 48 * (i32::from(column) - i32::from(row)),
            y: 24 * (i32::from(column) + i32::from(row)),
            record: 0,
            type_flags: 0,
            mask: 0,
            sprite: 1,
            miniature: None,
            shadow: None,
            floor: None,
            children: Vec::new(),
        };
        // Two objects in the chain of cell (5, 5), one in the next cell of its diagonal, and one
        // of the diagonal behind. The cell (5, 5) lies 5 pixels higher than the next, as the
        // chapel's wall beside its cabinet (#112), and the cell behind as high as a cell goes:
        // neither height changes the order. The second and the one behind of a fading type.
        let fading = |object: StaticObject| StaticObject {
            type_flags: FADES,
            ..object
        };
        let mut cells = vec![cell; SIDE * SIDE];
        cells[5 * SIDE + 5].heights = [5; 4];
        cells[4 * SIDE + 4].heights = [i8::MAX; 4];
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells,
            statics: vec![
                object(5, 5),
                fading(object(5, 5)),
                object(6, 4),
                fading(object(4, 4)),
            ],
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let statics = build(&dir, &world, &sprites, None, &sector, Spread::Alone).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        let batch = &statics.batches[0];
        let anchors: Vec<[f32; 4]> = batch.anchors.iter().step_by(4).copied().collect();
        let [first, second, next, behind] = anchors[..] else {
            panic!("{anchors:?}");
        };
        // Its quads go far to near, the one behind first.
        let quads: Vec<u32> = batch.indices.chunks(6).map(|q| q[0] / 4).collect();
        assert_eq!(quads, [3, 0, 1, 2]);
        assert!(nearness(behind) < nearness(first) && nearness(second) < nearness(next));
        // Its fading sprites in their order, each at its anchor, over its 8 pixels square.
        let fading: Vec<[f32; 4]> = batch.fading.iter().map(|faded| faded.anchor).collect();
        assert_eq!(fading, [behind, second]);
        // Their quads each a sprite of its own, far to near, and the translucent pass of the
        // batch the others alone (#3866).
        assert_eq!(batch.sprites, [vec![12], vec![4]]);
        let fringe: Vec<u32> = batch.fringe.chunks(6).map(|q| q[0] / 4).collect();
        assert_eq!(fringe, [0, 2]);
        // A sprite's own mesh keeps its quad's positions in the screen plane through its anchor.
        let mesh = sprite_mesh(batch, &batch.sprites[1]);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        assert_eq!(positions, &batch.positions[4..8]);
        let Some(bevy::mesh::Indices::U32(indices)) = mesh.indices() else {
            panic!("no indices");
        };
        assert_eq!(indices, &[0, 2, 1, 0, 3, 2]);
        assert!(batch.fading.iter().all(|faded| {
            let [x0, y0, x1, y1] = faded.rect;
            (x1 - x0, y1 - y0) == (8.0, 8.0) && faded.near == nearness(faded.anchor)
        }));
        for (name, value) in [("ACROSS", ACROSS), ("CHAIN", CHAIN)] {
            let shader = f64::from(shader_constant(ORDER, name));
            assert!(
                (shader - value).abs() < 1e-9,
                "{name}: {shader} in the shader"
            );
        }
        let at = |a: [f32; 4]| Vec3::new(a[0], a[1], a[2]);
        // In one cell, the same anchor, and the place in the chain.
        assert_eq!(at(first), at(second));
        assert_eq!((first[3], second[3]), (0.0, 1.0));
        // Along a diagonal, the same depth, and the cell of greater cx further right.
        assert_eq!(next[3], 0.0);
        let between = at(next) - at(first);
        assert!(between.dot(iso::forward()).abs() < 1e-2);
        let step = between.dot(iso::right());
        assert!(step > 70.0);
        // The 32 places of the longest chain stay within the step to the next cell.
        assert!(31.0 * shader_constant(ORDER, "CHAIN") < shader_constant(ORDER, "ACROSS") * step);
        assert_eq!(shader_constant(ORDER, "DISTANCE"), iso::DISTANCE);
    }

    #[test]
    fn a_tree_fades_about_the_hero() {
        // `TransSize` and `TransValu` of the balance table.
        let dir = std::env::temp_dir().join(format!("opensacred-game-fade-{}", std::process::id()));
        fs::create_dir_all(dir.join("tables")).unwrap();
        let variable = |name: &str, value: f32| opensacred_data::tables::BalanceVariable {
            name: name.to_owned(),
            offset: 0,
            value: opensacred_data::tables::BalanceValue::F32(value),
        };
        let balance = opensacred_data::tables::Balance {
            variables: vec![variable("TransSize", 190.0), variable("TransValu", 50.0)],
            ..Default::default()
        };
        fs::write(
            dir.join("tables").join(opensacred_data::tables::BALANCE),
            ron::to_string(&balance).unwrap(),
        )
        .unwrap();
        let size = TreeFade::read(&crate::tables::Tables::new(&dir)).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            size,
            TreeFade {
                radius: 190.0,
                alpha: 50.0
            }
        );
        let alpha = |x: f32, y: f32| (size.at(Vec2::new(x, y), 0.0) * 255.0).round();
        // 50 out of 255 at the hero, half way at 95 pixels, whole at 190 and beyond, and past the
        // radius' distance within its box.
        assert_eq!(alpha(0.0, 0.0), 50.0);
        assert_eq!(alpha(95.0, 0.0), 153.0);
        assert_eq!(alpha(0.0, -190.0), 255.0);
        assert_eq!(alpha(150.0, 150.0), 255.0);
        // So the original's alpha test drops the faded texels within 13 pixels of the hero.
        assert!(size.at(Vec2::new(13.0, 0.0), 0.0) * 255.0 < 64.5);
        assert!(size.at(Vec2::new(14.0, 0.0), 0.0) * 255.0 > 64.5);
        // Deeper, a fifth of it at the point, and a hole of 50 pixels.
        let deeper = |x: f32, y: f32| size.at(Vec2::new(x, y), FADE_DEEPER) * 255.0;
        assert!((deeper(0.0, 0.0) - 10.0).abs() < 1e-3);
        assert!(deeper(50.0, 0.0) < 64.5 && deeper(51.0, 0.0) > 64.5);
        // Within 126 pixels across and down its k whole; over the box's outer 64 its part fades
        // out, past the radius' distance from 215 to 255 at the box's edge.
        assert!((deeper(95.0, 0.0) - (10.0 + 102.5)).abs() < 1e-3);
        assert!((deeper(150.0, 150.0) - (255.0 - 40.0 * 40.0 / 64.0)).abs() < 1e-3);
        assert!(deeper(189.9, 0.0) > 254.5);
        assert_eq!(
            FADE_EDGE,
            shader_constant(include_str!("sprites.wesl"), "FADE_EDGE")
        );
    }

    #[test]
    fn a_faded_texel_comes_in_from_nothing_past_the_cutoff() {
        let size = TreeFade {
            radius: 190.0,
            alpha: 50.0,
        };
        // An opaque texel about a point: dropped within the hole, as the original's test drops
        // it, then rising from nothing where the original's steps to a quarter at once.
        let opaque = |x: f32, k: f32| TreeFade::shown(1.0, size.at(Vec2::new(x, 0.0), k));
        assert_eq!(opaque(12.9, 0.0), 0.0);
        assert_eq!(opaque(50.0, FADE_DEEPER), 0.0);
        assert!(opaque(13.5, 0.0) * 255.0 < 2.0);
        assert!(opaque(50.5, FADE_DEEPER) * 255.0 < 2.0);
        // Whole again past the band's 30 pixels: the fade's own alpha.
        let faded = size.at(Vec2::new(85.0, 0.0), FADE_DEEPER);
        assert!(faded > CUTOFF + FADE_IN);
        assert_eq!(TreeFade::shown(1.0, faded), faded);
        // Each of the atlases' alphas that the test keeps shows whole where nothing fades it,
        // and nothing at the alpha at which the test drops it.
        for level in 4..=15u8 {
            let texel = f32::from(level * 17) / 255.0;
            assert_eq!(TreeFade::shown(texel, 1.0), texel);
            assert!(TreeFade::shown(texel, CUTOFF / texel) < 1e-5);
        }
        assert_eq!(TreeFade::shown(51.0 / 255.0, 1.0), 0.0);
        assert_eq!(
            CUTOFF,
            shader_constant(include_str!("sprites.wesl"), "CUTOFF")
        );
        assert_eq!(
            FADE_IN,
            shader_constant(include_str!("sprites.wesl"), "FADE_IN")
        );
    }

    #[test]
    fn a_sprite_fades_to_the_least_of_the_points_drawn_before_it() {
        let size = TreeFade {
            radius: 190.0,
            alpha: 50.0,
        };
        let a = (Vec2::ZERO, 1.0, None);
        let b = (Vec2::new(100.0, 0.0), 2.0, None);
        let alpha = |order: f64, at: Vec2| (size.about(&[a, b], order, at) * 255.0).round();
        // Drawn before both points, it stays whole; after the first, it fades about it alone.
        assert_eq!(alpha(0.5, Vec2::ZERO), 255.0);
        assert_eq!(alpha(1.5, Vec2::ZERO), 50.0);
        assert_eq!(alpha(1.5, Vec2::new(100.0, 0.0)), 158.0);
        // After both, each point's hole whole within the other's box: the least of the two.
        assert_eq!(alpha(2.5, Vec2::ZERO), 50.0);
        assert_eq!(alpha(2.5, Vec2::new(100.0, 0.0)), 50.0);
        assert_eq!(alpha(2.5, Vec2::new(150.0, 0.0)), 104.0);
        assert_eq!(alpha(2.5, Vec2::new(-120.0, 0.0)), 179.0);
        // No step at the later point's box's edge, 90 pixels left of the first, where the
        // original's last point's alpha would step from the first's 147 to its own 255.
        let across = |x: f32| size.about(&[a, b], 2.5, Vec2::new(x, 0.0)) * 255.0;
        assert!((across(-89.9) - across(-90.1)).abs() < 0.5);
        assert!((across(-90.0) - 147.1).abs() < 0.1);
        // Past the point's first fading sprite, at 1.2, deeper: that sprite and those before it
        // to 50 at the point, those after it to 10.
        let first = (Vec2::ZERO, 1.0, Some(1.2));
        let deeper = |order: f64| (size.about(&[first], order, Vec2::ZERO) * 255.0).round();
        assert_eq!((deeper(0.5), deeper(1.1), deeper(1.5)), (255.0, 50.0, 10.0));
        // The buffer's layout: the radius, the alpha, the count and the deeper fade's k, then
        // each point with whether it has a first sprite, its place and its first sprite's place.
        let place = Vec4::new(1.0, 2.0, 3.0, 4.0);
        let data = Fade::data(
            size,
            &[
                (Vec2::new(5.0, 6.0), place, None),
                (Vec2::new(7.0, 8.0), place, Some([9.0, 10.0, 11.0, 12.5])),
            ],
        );
        assert_eq!(
            data,
            vec![
                [190.0, 50.0, 2.0, FADE_DEEPER],
                [5.0, 6.0, 0.0, 0.0],
                [1.0, 2.0, 3.0, 4.0],
                [0.0; 4],
                [7.0, 8.0, 1.0, 0.0],
                [1.0, 2.0, 3.0, 4.0],
                [9.0, 10.0, 11.0, 12.5]
            ]
        );
        let many = vec![(Vec2::ZERO, place, None); FADE_POINTS + 5];
        assert_eq!(Fade::data(size, &many).len(), 1 + 3 * FADE_POINTS);
        // A sprite fades, for the veil, where some point has a first fading sprite.
        let fade = |points: &[(Vec2, Vec4, Option<[f32; 4]>)]| Fade {
            buffer: Handle::default(),
            last: Fade::data(size, points),
        };
        assert!(!fade(&[]).fades());
        assert!(!fade(&many).fades());
        assert!(
            fade(&[
                (Vec2::ZERO, place, None),
                (Vec2::ONE, place, Some([0.0; 4]))
            ])
            .fades()
        );
        // The GPU storage buffer keeps a constant byte size regardless of active point count.
        let fixed = u64::try_from((1 + 3 * FADE_POINTS) * size_of::<[f32; 4]>()).unwrap();
        assert_eq!(fade_buffer(Fade::data(size, &[])).buffer_size(), fixed);
        assert_eq!(fade_buffer(Fade::data(size, &many)).buffer_size(), fixed);
    }

    #[test]
    fn a_points_first_fading_sprite_is_the_earliest_after_it_that_meets_its_box() {
        let sprite = |near: f64, x: f32| Faded {
            near,
            anchor: [x, 0.0, 0.0, 3.0],
            rect: [x, -50.0, x + 100.0, 50.0],
        };
        // Two batches of sprites in their order, far right and near the point.
        let one = Fading::of(vec![sprite(1.0, 0.0), sprite(3.0, 0.0), sprite(5.0, 400.0)]).unwrap();
        let two = Fading::of(vec![sprite(2.0, 400.0), sprite(4.0, -150.0)]).unwrap();
        assert_eq!(one.bounds, [0.0, -50.0, 500.0, 50.0]);
        let first = |after: f64| first_fading(after, Vec2::ZERO, 190.0, [&one, &two]);
        // The earliest after the point whose rectangle meets the box, its place raised a half.
        assert_eq!(first(0.5), Some([0.0, 0.0, 0.0, 3.5]));
        assert_eq!(first(1.0), Some([0.0, 0.0, 0.0, 3.5]));
        assert_eq!(first(3.0), Some([-150.0, 0.0, 0.0, 3.5]));
        // None after the last that meets it, and none whose rectangle stays out of the box.
        assert_eq!(first(4.0), None);
        assert_eq!(
            first_fading(0.0, Vec2::new(0.0, 300.0), 190.0, [&one, &two]),
            None
        );
        // A rectangle's edge on the box's edge does not meet it.
        let edge = Fading::of(vec![sprite(1.0, 190.0)]).unwrap();
        assert_eq!(first_fading(0.0, Vec2::ZERO, 190.0, [&edge]), None);
        assert!(Fading::of(Vec::new()).is_none());
    }

    #[test]
    fn abutting_sprites_meet_on_the_screen() {
        let dir = std::env::temp_dir().join(format!("opensacred-game-abut-{}", std::process::id()));
        fs::create_dir_all(dir.join("world")).unwrap();
        write_atlas(&dir.join("world").join("atlas.ktx2"), 8, 8, [255; 4]);
        let world = World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: vec!["atlas.ktx2".into()],
            assembled_from: Vec::new(),
        };
        let sprites = Sprites {
            sprites: vec![None, Some(whole(8, 8))],
        };
        write_sprites(&dir, &sprites);
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0,
        };
        // Two sprites of cells far apart in the start's sector, the second's left edge on the
        // first's right edge, where the chapel's two floors meet (#113).
        let object = |cell: u16, x: i32| StaticObject {
            cell,
            kind: 1,
            flags: 0,
            x,
            y: 137_827,
            record: 0,
            type_flags: 0,
            mask: 0,
            sprite: 1,
            miniature: None,
            shadow: None,
            floor: None,
            children: Vec::new(),
        };
        let side = u16::try_from(SIDE).unwrap();
        let sector = Sector {
            x: 50,
            y: 39,
            id: 0,
            liquids: [0; 2],
            cells: vec![cell; SIDE * SIDE],
            statics: vec![object(5 * side + 5, 34_806), object(side + 9, 34_814)],
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let statics = build(&dir, &world, &sprites, None, &sector, Spread::Alone).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        let screens = &statics.batches[0].screens;
        // Corners top-left, top-right, bottom-right, bottom-left: the first's right edge is the
        // second's left edge, to the bit.
        assert_eq!((screens[1], screens[2]), (screens[4], screens[7]));
        assert_eq!(screens[4], [34_814.0, 137_827.0]);
        let shader = shader_constant(include_str!("sprites.wesl"), "PIXELS_PER_UNIT");
        assert!((shader - iso::PIXELS_PER_UNIT).abs() < 1e-6);
    }

    #[test]
    fn a_shadow_is_a_rectangle_or_leans_right_over_its_cell() {
        // `Bench 2`'s: cell 74, the foot at (78, 100), 80 tall, a rectangle.
        let bench = shadow_quad(&Shadow {
            cell: 74,
            foot: [78, 100],
            size: 80,
            leaning: false,
        });
        assert_eq!(
            bench.corners,
            [
                Vec2::new(-2.0, 20.0),
                Vec2::new(158.0, 20.0),
                Vec2::new(158.0, 100.0),
                Vec2::new(-2.0, 100.0),
            ]
        );
        // Row 4, column 10 of the atlas's 32-texel cells.
        assert_eq!(bench.source, [320.0, 128.0, 352.0, 160.0]);
        // `Tree17`'s: cell 2, the foot at (190, 440), 240 tall, its top edge shifted right by 240.
        let tree = shadow_quad(&Shadow {
            cell: 2,
            foot: [190, 440],
            size: 240,
            leaning: true,
        });
        assert_eq!(
            tree.corners,
            [
                Vec2::new(190.0, 200.0),
                Vec2::new(670.0, 200.0),
                Vec2::new(430.0, 440.0),
                Vec2::new(-50.0, 440.0),
            ]
        );
        assert_eq!(tree.source, [64.0, 0.0, 96.0, 32.0]);
    }

    #[test]
    fn a_shadow_goes_to_list_1_or_with_its_sprite() {
        let dir =
            std::env::temp_dir().join(format!("opensacred-game-shadows-{}", std::process::id()));
        fs::create_dir_all(dir.join("world")).unwrap();
        write_atlas(&dir.join("world").join("atlas.ktx2"), 8, 8, [255; 4]);
        write_atlas(&dir.join("shadows.ktx2"), 512, 512, [0, 0, 0, 170]);
        let world = World {
            sectors: Vec::new(),
            sheets: Vec::new(),
            atlases: vec!["atlas.ktx2".into()],
            assembled_from: Vec::new(),
        };
        let sprites = Sprites {
            sprites: vec![None, Some(whole(8, 8))],
        };
        write_sprites(&dir, &sprites);
        let cell = Cell {
            tile: 0,
            overlays: Vec::new(),
            heights: [0; 4],
            light: [255; 4],
            heights2: [0; 4],
            offsets: [0; 2],
            flags: 0,
            ground: 0,
        };
        let shadow = Shadow {
            cell: 74,
            foot: [4, 8],
            size: 8,
            leaning: false,
        };
        // In cell (5, 5): a bench of mask 1 without a sprite, one of mask 2 with its sprite, one
        // without a shadow by its flag, and one of mask 0.
        let object = |mask, sprite, flags| StaticObject {
            cell: 5 * u16::try_from(SIDE).unwrap() + 5,
            kind: 9181,
            flags,
            x: 0,
            y: 264,
            record: 0,
            type_flags: CASTS_SHADOW | 9,
            mask,
            sprite,
            miniature: None,
            shadow: Some(shadow),
            floor: None,
            children: Vec::new(),
        };
        let sector = Sector {
            x: 0,
            y: 0,
            id: 0,
            liquids: [0; 2],
            cells: vec![cell; SIDE * SIDE],
            statics: vec![
                object(1, 0, 0),
                object(2, 1, 0),
                object(1, 1, NO_SHADOW),
                object(0, 1, 0),
            ],
            layers: Vec::new(),
            buildings: Vec::new(),
        };
        let statics = build(
            &dir,
            &world,
            &sprites,
            Some("shadows.ktx2"),
            &sector,
            Spread::Alone,
        )
        .unwrap();
        fs::remove_dir_all(&dir).unwrap();
        let shadows: Vec<&Batch> = statics
            .batches
            .iter()
            .filter(|b| matches!(b.texture, BatchTexture::Shadows))
            .collect();
        let [list1, with_sprite] = shadows[..] else {
            panic!("two batches of shadows");
        };
        assert_eq!(
            (list1.layer, with_sprite.layer),
            (Layer::StaticShadows, Layer::Shadows)
        );
        assert_eq!((list1.quads.len(), with_sprite.quads.len()), (1, 1));
        // List 1's in place 0 of the cell, which the first static, without a sprite, leaves to
        // the second's sprite; that one's shadow half a place before its sprite.
        let sprite = statics
            .batches
            .iter()
            .find(|b| matches!(b.texture, BatchTexture::Page(_)))
            .unwrap();
        assert_eq!(
            (list1.anchors[0][3], with_sprite.anchors[0][3]),
            (0.0, -0.5)
        );
        assert_eq!(sprite.anchors[0][3], 0.0);
        assert_eq!(
            Vec3::from_slice(&with_sprite.anchors[0]),
            Vec3::from_slice(&sprite.anchors[0])
        );
        // List 1's depth.
        let back = |b: &Batch| -Vec3::from_slice(&b.anchors[0]).dot(-iso::forward());
        let ground = -iso::ground(5.5, 5.5).dot(-iso::forward());
        assert!((back(list1) - ground - LIST_1_BACK).abs() < 1e-2);
        // The rectangle about the foot, over the whole of its cell.
        assert_eq!(
            list1.screens[..4],
            [[-4.0, 264.0], [12.0, 264.0], [12.0, 272.0], [-4.0, 272.0]]
        );
        assert_eq!(list1.uvs[0], [320.0 / 512.0, 128.0 / 512.0]);
    }

    #[test]
    fn fading_sort_key_matches_nearness_across_sectors_diagonals_and_chains() {
        let back = -iso::forward().as_dvec3();
        let right = iso::right().as_dvec3();
        let looked_at = iso::ground(3479.5, 2426.5).as_dvec3();
        let cam_pos = looked_at + back * f64::from(iso::DISTANCE);
        let sprite_key = |cx: f32, cy: f32, chain: f32| {
            let g = iso::ground(cx, cy);
            let anchor = [g.x, g.y, g.z, chain];
            let info = TransparentSortingInfo3d::Sorted {
                mesh_center: g,
                depth_bias: Layer::Objects.bias(),
            };
            (
                nearness(anchor),
                sort_key(info, Some(anchor), cam_pos, back, right),
            )
        };
        // Same diagonal across a sector boundary (54,38 vs 54,37): the sprite further right
        // sorts later, matching `nearness` (`order.wesl`).
        let (left_near, left_key) = sprite_key(3481.5, 2433.5, 0.0);
        let (right_near, right_key) = sprite_key(3483.5, 2431.5, 0.0);
        assert!(left_near < right_near);
        assert!(left_key < right_key);
        // Adjacent cells on the same diagonal within one sector: `f64` keeps the 0.152-unit step
        // that `f32` quantisation at `Layer::Objects.bias()` rounded to a tie.
        let (adj_left_near, adj_left_key) = sprite_key(3494.5, 2444.5, 0.0);
        let (adj_right_near, adj_right_key) = sprite_key(3495.5, 2443.5, 0.0);
        assert!(adj_left_near < adj_right_near);
        assert!(adj_left_key < adj_right_key);
        // Same cell, consecutive chain slots: `CHAIN` (0.0045) is preserved.
        let (chain0_near, chain0_key) = sprite_key(3483.5, 2431.5, 0.0);
        let (chain1_near, chain1_key) = sprite_key(3483.5, 2431.5, 1.0);
        assert!(chain0_near < chain1_near);
        assert!(chain0_key < chain1_key);
        // Layers stay strictly separated and `AlwaysOnTop` stays first.
        let shadow_key = sort_key(
            TransparentSortingInfo3d::Sorted {
                mesh_center: iso::ground(3483.5, 2431.5),
                depth_bias: Layer::Shadows.bias(),
            },
            None,
            cam_pos,
            back,
            right,
        );
        let glow_key = sort_key(
            TransparentSortingInfo3d::Sorted {
                mesh_center: iso::ground(3483.5, 2431.5),
                depth_bias: Layer::Glows.bias(),
            },
            None,
            cam_pos,
            back,
            right,
        );
        let top_key = sort_key(
            TransparentSortingInfo3d::AlwaysOnTop,
            None,
            cam_pos,
            back,
            right,
        );
        assert!(top_key < shadow_key);
        assert!(shadow_key < left_key);
        assert!(right_key < glow_key);
        // Non-sprite meshes in `Layer::Objects` interleave by row depth with fading sprites.
        let earlier_row = sort_key(
            TransparentSortingInfo3d::Sorted {
                mesh_center: iso::ground(3481.5, 2432.5),
                depth_bias: Layer::Objects.bias(),
            },
            None,
            cam_pos,
            back,
            right,
        );
        let later_row = sort_key(
            TransparentSortingInfo3d::Sorted {
                mesh_center: iso::ground(3481.5, 2434.5),
                depth_bias: Layer::Objects.bias(),
            },
            None,
            cam_pos,
            back,
            right,
        );
        assert!(earlier_row < left_key && right_key < later_row);
    }

    #[test]
    fn fringe_shadow_applies_only_to_non_shadow_object_fringes() {
        let make = |pass, shadow| {
            SpriteKey::from(&SpriteMaterial {
                atlas: Handle::default(),
                tint: Vec4::ONE,
                fade: Handle::default(),
                shadow_coverage: crate::shadows::FRINGE_COVERAGE,
                shadow_depth: crate::shadows::FRINGE_DEPTH,
                pass,
                alpha_test: true,
                on_floor: false,
                shadow,
            })
        };
        assert!(make(Pass::Fringe(Layer::Objects), false).fringe_shadow);
        assert!(!make(Pass::Fringe(Layer::Objects), true).fringe_shadow);
        assert!(!make(Pass::Body, false).fringe_shadow);
        assert!(!make(Pass::Veil, false).fringe_shadow);
        for layer in [
            Layer::UnderLiquids,
            Layer::Underlays,
            Layer::StaticShadows,
            Layer::LateUnderlays,
            Layer::Shadows,
        ] {
            assert!(!make(Pass::Fringe(layer), false).fringe_shadow, "{layer:?}");
        }
    }
}
