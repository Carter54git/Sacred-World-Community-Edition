//! The models' shadows (docs/re/drawing.md, "The models' shadows"). The original draws the shadow
//! of a creature or a chest with its model, at its place in the draw lists: the model's mesh,
//! deformed as the model's, flattened onto the plane at the object's height along a fixed light,
//! black at a third of the light left, through the stencil, so that every pixel is darkened once
//! (`cGranny::renderShadow`, `0x406FF0`). Each mesh of a model whose root is [`Casts`] has a copy
//! here that [`ShadowMaterial`] draws (`shadows.wesl`) into a per-view `Rg8Unorm` coverage target
//! ([`ShadowCoverage3d`], [`shadow_coverage_pass`], #5905), depth-tested against the opaque depth
//! buffer without writing depth and merged by `Max` blending — dry shadows in red, sunk shadows
//! (`models::Sunk`) in green — and two fullscreen draws inside `main_transparent_pass_3d`
//! (`shadow_composite.wesl`) darken the frame at most once per pixel, in `blended::Layer::Shadows`
//! and `blended::Layer::UnderLiquids` (docs/decisions/drawing.md, "Models' shadows by coverage,
//! not stencil").
//!
//! The edges are soft (#2624; docs/decisions/drawing.md, "The models' shadows' soft edges"), as
//! the statics' shadows, silhouettes of 32 texels stretched over many pixels, look beside them:
//! each mesh has a second copy, of [`MaskMaterial`], that the mask's camera ([`MaskCamera`]), a
//! child of the world's, draws into [`ShadowMask`] before the world, wherever any shadow lies; a
//! shadow's pixel then takes its darkness from that mask blurred about it, full where the shadow
//! reaches a few pixels on every side and none at its edge. A shadow's mask is its own silhouette
//! and those of the shadows in front of or at its plane, by the nearest shadow's caster that the
//! mask keeps at each pixel (#2722, #2737, #5905). At close zooms on a large screen, where the
//! blur's samples lie pixels apart, they read a level of the mask whose blocks are as wide, each
//! with the casters that cover it and their shares, which a compute pass makes from the mask
//! after its camera draws it (#2739). At the highest detail alone (#2628): at the medium the
//! shadows are the original's, sharp, the mask's camera off.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use bevy::asset::{RenderAssetUsages, UntypedAssetId, embedded_asset};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoAutoAabb, NoFrustumCulling, RenderLayers, VisibilitySystems};
use bevy::camera::{
    CameraUpdateSystems, ClearColorConfig, MainPassResolutionOverride, RenderTarget, Viewport,
};
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::core_3d::{
    CORE_3D_DEPTH_FORMAT, Transparent3d, TransparentSortingInfo3d, main_opaque_pass_3d,
    main_transparent_pass_3d,
};
use bevy::core_pipeline::prepass::{OpaqueNoLightmap3dBatchSetKey, OpaqueNoLightmap3dBinKey};
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::core_pipeline::upscaling::upscaling;
use bevy::ecs::query::ROQueryItem;
use bevy::ecs::system::SystemParamItem;
use bevy::material::OpaqueRendererMethod;
use bevy::math::{Affine3A, Vec3A, Vec3Swizzles as _};
use bevy::mesh::skinning::SkinnedMesh;
use bevy::mesh::{MeshTag, MeshVertexBufferLayoutRef};
use bevy::pbr::{
    DrawMaterial, MaterialPipeline, MaterialPipelineKey, MeshPipeline, PreparedMaterial,
    RenderMaterialInstances, RenderMeshInstances, SpecializedMaterialPipelineCache,
    queue_material_meshes,
};
use bevy::prelude::*;
use bevy::render::batching::gpu_preprocessing::{GpuPreprocessingMode, GpuPreprocessingSupport};
use bevy::render::camera::ExtractedCamera;
use bevy::render::diagnostic::RecordDiagnostics as _;
use bevy::render::erased_render_asset::ErasedRenderAssets;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::mesh::allocator::{MeshAllocator, MeshSlabs};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_phase::{
    AddRenderCommand, BinnedPhaseItem, BinnedRenderPhase, BinnedRenderPhasePlugin,
    BinnedRenderPhaseType, CachedRenderPipelinePhaseItem, DrawFunctionId, DrawFunctions,
    InputUniformIndex, PhaseItem, PhaseItemExtraIndex, RenderCommand, RenderCommandResult,
    SetItemPipeline, TrackedRenderPass, ViewBinnedRenderPhases, ViewSortedRenderPhases,
};
use bevy::render::render_resource::binding_types::{
    texture_2d, texture_2d_multisampled, texture_storage_2d,
};
use bevy::render::render_resource::{
    AsBindGroup, BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    BlendComponent, BlendFactor, BlendOperation, BlendState, CachedComputePipelineId,
    CachedPipelineState, CachedRenderPipelineId, ColorTargetState, ColorWrites, CompareFunction,
    ComputePassDescriptor, ComputePipelineDescriptor, DepthBiasState, DepthStencilState, Extent3d,
    FragmentState, LoadOp, MultisampleState, Operations, PipelineCache, RenderPassColorAttachment,
    RenderPassDepthStencilAttachment, RenderPassDescriptor, RenderPipeline,
    RenderPipelineDescriptor, ShaderStages, SpecializedMeshPipelineError, StencilState,
    StorageTextureAccess, StoreOp, TextureDescriptor, TextureDimension, TextureFormat, TextureId,
    TextureSampleType, TextureUsages, TextureViewId, VertexState,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
#[cfg(any(test, not(feature = "webgl")))]
use bevy::render::storage::ShaderBuffer;
use bevy::render::sync_world::MainEntity;
use bevy::render::texture::{CachedTexture, GpuImage, TextureCache};
use bevy::render::view::{
    ExtractedView, NoIndirectDrawing, RenderVisibleEntities, RetainedViewEntity,
    ViewDepthStencilTexture, ViewTarget,
};
use bevy::render::{
    Extract, ExtractSchedule, Render, RenderApp, RenderDebugFlags, RenderStartup, RenderSystems,
};
use bevy::shader::{ShaderDefVal, ShaderRef};

use crate::blended::Layer;
use crate::fixed_step::LoadTracked as _;
use crate::frame::Step;
use crate::iso;
use crate::models::{Anchors, Fringe, ModelMaterial, Ordered, OrderedWith, Sunk};
use crate::slots::Records;

/// The shader of [`ShadowMaterial`] and [`MaskMaterial`], embedded in the binary.
const SHADER: &str = "embedded://opensacred_game/shadows.wesl";
/// The shader that makes a level of the mask ([`ShadowMask`]), embedded in the binary.
const LEVEL_SHADER: &str = "embedded://opensacred_game/shadow_levels.wesl";
/// The fullscreen shader that composes [`ShadowCoverage`] onto the frame (#5905), embedded in the
/// binary.
const COMPOSITE_SHADER: &str = "embedded://opensacred_game/shadow_composite.wesl";
/// The shader that draws the world's depth into the shadows' own in the WebGL build.
const DEPTH_SHADER: &str = "embedded://opensacred_game/shadow_depth.wesl";
/// Offset inside [`Layer::UnderLiquids`] placing the sunk-shadow composite before sunk models'
/// translucent fringes so a sunk model's own fringe is never darkened by its shadow.
const WET_COMPOSITE_BIAS: f32 = -500_000.0;
/// The spread of a shadow's edge, in world units: the shader's (`shadows.wesl`), by which
/// [`level_for`] chooses the level of the mask that its blur reads.
const SOFTNESS: f32 = 1.2;
/// How far apart, in pixels, the blur's samples may lie on the mask's own pixels: each takes in
/// two of them about it, and a thin part one or two pixels high, which falls between samples
/// further apart in some rows and not in the next, striped its edge across (#2739). Further apart
/// they lie on a level of the mask, a block apart.
const PIXELS_APART: f32 = 1.1;
/// The highest level of the mask: blocks of 64 pixels, as far apart as the blur's samples lie at
/// a spread of 128 pixels, some fifteen times the spread at zoom 0.5 on 3,840 × 2,160.
const LEVELS: u8 = 6;
/// The side of the groups of threads of the level's compute shader (`shadow_levels.wesl`), each
/// thread a texel of the level.
const GROUP: u32 = 8;

/// The render layer of the shadows' mask, which [`MaskCamera`] alone draws.
pub const MASK_LAYER: usize = 21;

/// Resolved per-pixel dry shadow coverage (`Rg8Unorm`, single-sampled, dry in `.r`) read by
/// `sprites.wesl`'s `Pass::Fringe` in [`Layer::Objects`] so sprites' translucent edges behind a
/// model's shadow are darkened by it (#6198).
pub const FRINGE_COVERAGE: Handle<Image> =
    bevy::asset::uuid_handle!("9c4e2b7a-1d3f-4a8e-b625-7f0a3c8d1e42");

/// Single-sampled `Depth32Float` depth of the nearest dry shadow (`shadows.wesl`'s `depth_only`),
/// compared against each `Pass::Fringe` fragment's depth in `sprites.wesl` (#6198).
pub const FRINGE_DEPTH: Handle<Image> =
    bevy::asset::uuid_handle!("4a7d9e1b-8c2f-4b5a-a316-2e9c6f0d8b71");

/// The root of a model that casts a shadow: the hero, an NPC whose creature has no flag `0x10`
/// (`NOSHADOW`, `0x426D30`), a script's object (a `CreateObj` record) of category 4, which the
/// client makes a `cChest3D` (`0x451300`, whose draw `0x5C97B0` draws the shadow), an arrow
/// (`cArrow3D`, `0x5BAF00`), and the models of five effects: the demon fire's inner sphere, the
/// hell disk, the bubble's bush, the rings' and the fan's spikes and the temple door's, the spikes
/// at the highest detail alone (#3162; docs/re/effects.md, "The effects' models' shadows").
#[derive(Component)]
pub struct Casts;

/// The height of the plane that a caster's shadow falls on, where it is not its root's: the
/// ground's under an effect's model that flies (the demon fire's sphere, the hell disk, the
/// bubble), as the effects' draws pass `0x406FF0` the system's height less its height over the
/// ground (`0x5A9A6D`), and under a creature aloft (`flight`), whose object's height `+0xF0`
/// stays the ground's (`0x44D56A`), so that it casts on the ground under it, shifted by half its
/// height; a creature's shadow dots lie on it too (`shadow_dots`).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Plane(pub f32);

/// The copy of a model's mesh that draws its shadow.
#[derive(Component)]
pub struct Shadow;

/// Marks a mesh that overlays an already-shadowed mesh (such as a non-worn skin copy in `skins` or
/// a pulse copy in `models`) so [`cast`] does not spawn duplicate [`Shadow`] and [`MaskCopy`]
/// entities for it (#6114).
#[derive(Component)]
pub struct NoShadow;

/// A caster whose shadow the original draws at every detail, the lowest too: the fliers over the
/// camera (`0x41F7F0` -> `0x41F889`; #3920) and the effect models of `demon_fires` (`0x7B2F7D`),
/// `hell_disks` (`0x7ADC84`), and `bubble_traps` (`0x79817A`; docs/re/effects.md, "The effects'
/// models' shadows"), where the objects' draw lays dots in its place at the lowest ([`detail`]).
#[derive(Component)]
pub struct AtEveryDetail;

/// The mesh whose shadow a [`Shadow`] or a [`MaskCopy`] draws, for its bounds ([`bound`]).
#[derive(Component)]
struct CopyOf(Entity);

/// The copy of a model's mesh that draws its shadow into the [`ShadowMask`].
#[derive(Component)]
pub struct MaskCopy;

/// The camera of the [`ShadowMask`]: a child of the world's, with its projection, drawing the
/// layer [`MASK_LAYER`] before it; its view, in the render world, makes the mask's level.
#[derive(Component, Clone, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct MaskCamera;

/// Marks a world camera whose view renders [`ShadowMaterial`] meshes into a per-view
/// [`ShadowCoverage`] buffer and composites them during `main_transparent_pass_3d` (#5905).
#[derive(Component, Clone, Copy, Default, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct ShadowTarget;

/// Two persistent empty entities providing unique `MainEntity` keys in `Transparent3d` for the
/// dry (`Layer::Shadows`) and wet (`Layer::UnderLiquids`) shadow composite fullscreen draws.
#[derive(Resource, Clone, Copy, ExtractResource)]
#[extract_app(RenderApp)]
struct CompositeEntities {
    dry: Entity,
    wet: Entity,
}

/// Where any model's shadow lies on the screen, the size of the world camera's viewport: its red
/// whole there and none elsewhere, its green and blue the number of the nearest shadow's caster
/// there, its slot of the [`Anchors`] plus one. Drawn by [`MaskCamera`], read by
/// [`ShadowMaterial`]. And the level of it that the zoom chooses ([`level_for`], #2739), which
/// [`reduce`] makes from it: each texel a block of the mask's pixels, two to the level across,
/// with the two casters that cover the most of it and their shares of it, over which the blur
/// samples a thin part alike in every row at close zooms.
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct ShadowMask {
    image: Handle<Image>,
    level_image: Handle<Image>,
    /// The level, 0 for the mask's own pixels, which need no level made.
    level: u8,
}

/// The material of the shadows, which every one of a layer shares: the models' anchors, for their
/// places, their roots, for their planes, and their floors, for how far back the sunk ones lie;
/// the [`ShadowMask`], for their edges.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct ShadowMaterial {
    #[cfg_attr(not(feature = "webgl"), storage(0, read_only))]
    #[cfg_attr(
        feature = "webgl",
        texture(0, sample_type = "float", filterable = false)
    )]
    anchors: Handle<Records>,
    #[cfg_attr(not(feature = "webgl"), storage(1, read_only))]
    #[cfg_attr(
        feature = "webgl",
        texture(1, sample_type = "float", filterable = false)
    )]
    grounds: Handle<Records>,
    #[cfg_attr(not(feature = "webgl"), storage(2, read_only))]
    floors: Handle<Records>,
    #[texture(3)]
    mask: Handle<Image>,
    /// The level of the mask that the blur reads (#2739).
    #[texture(4, sample_type = "u_int")]
    level: Handle<Image>,
    /// Its x 1 for the soft edges, at the highest detail, and 0 for the original's sharp ones
    /// (#2628); its y the level of the mask that the blur reads, 0 for the mask's own pixels
    /// (#2739); its z 1 for a sunk model's shadow (`Layer::UnderLiquids`) and 0 for a dry one
    /// (`Layer::Shadows`, #5905).
    #[uniform(5)]
    soft: Vec4,
}

/// The material of the shadows' copies in the [`ShadowMask`]: flattened as the shadows are, each
/// its caster's number at the depth of its plane, through the shader's `mask`.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct MaskMaterial {
    #[cfg_attr(not(feature = "webgl"), storage(0, read_only))]
    #[cfg_attr(
        feature = "webgl",
        texture(0, sample_type = "float", filterable = false)
    )]
    anchors: Handle<Records>,
    #[cfg_attr(not(feature = "webgl"), storage(1, read_only))]
    #[cfg_attr(
        feature = "webgl",
        texture(1, sample_type = "float", filterable = false)
    )]
    grounds: Handle<Records>,
    #[cfg_attr(not(feature = "webgl"), storage(2, read_only))]
    floors: Handle<Records>,
}

impl Material for MaskMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    /// The depth of a shadow's plane that the fragment shader gives, written, and a pixel taken
    /// where it is as near as what lies there or nearer: where shadows overlap, the mask keeps the
    /// nearest's caster.
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.entry_point = Some("mask".into());
        }
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(true);
            depth.depth_compare = Some(CompareFunction::GreaterEqual);
        }
        Ok(())
    }
}

impl Material for ShadowMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    /// Opaque + `Deferred` keeps `queue_material_meshes` from queueing shadows into `Opaque3d` or
    /// `Transparent3d`, while `specialize_material_meshes` still specializes their pipelines for
    /// [`ShadowCoverage3d`] (#5905).
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Opaque
    }

    fn opaque_render_method(&self) -> OpaqueRendererMethod {
        OpaqueRendererMethod::Deferred
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    /// Writes shadow coverage into the per-view `Rg8Unorm` target (`Max`-blended, dry in red and
    /// sunk in green) while depth-testing read-only against the world's opaque depth buffer
    /// (#5905).
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = descriptor.fragment.as_mut() {
            fragment.entry_point = Some("fragment".into());
            fragment.targets = vec![Some(ColorTargetState {
                format: TextureFormat::Rg8Unorm,
                blend: Some(BlendState {
                    color: BlendComponent {
                        src_factor: BlendFactor::One,
                        dst_factor: BlendFactor::One,
                        operation: BlendOperation::Max,
                    },
                    alpha: BlendComponent {
                        src_factor: BlendFactor::One,
                        dst_factor: BlendFactor::One,
                        operation: BlendOperation::Max,
                    },
                }),
                write_mask: ColorWrites::RED | ColorWrites::GREEN,
            })];
        }
        descriptor.vertex.shader_defs.push("SOFT_EDGES".into());
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(KEEPS_DEPTH);
            depth.depth_compare = Some(CompareFunction::Greater);
        }
        Ok(())
    }
}

/// Every caster's root by the slot its root holds of the [`Anchors`], for the shader by its
/// meshes' tags: the height of the plane of its shadow.
#[derive(Resource)]
pub struct Grounds {
    buffer: Handle<Records>,
    roots: Vec<Vec4>,
}

/// Minimum slot capacity for [`Grounds::buffer`], grown by powers of two so spawning shadow
/// casters does not reallocate the GPU buffer and invalidate material bind groups every slot
/// (#6113).
#[cfg(not(feature = "webgl"))]
const MIN_GROUND_SLOTS: usize = 256;

/// Builds [`Grounds::buffer`] with a power-of-two GPU byte size at least [`MIN_GROUND_SLOTS`].
#[cfg(not(feature = "webgl"))]
fn grounds_buffer(data: Vec<[f32; 4]>) -> Records {
    let slots = data.len().next_power_of_two().max(MIN_GROUND_SLOTS);
    let bytes = u64::try_from(slots.saturating_mul(size_of::<[f32; 4]>())).unwrap_or(u64::MAX);
    let mut buffer = ShaderBuffer::new(data, RenderAssetUsages::default());
    buffer.resize_buffer(bytes);
    buffer
}

/// The texture of [`Grounds::buffer`].
#[cfg(feature = "webgl")]
fn grounds_buffer(data: Vec<[f32; 4]>) -> Records {
    crate::slots::texture([data.as_slice()])
}

impl FromWorld for Grounds {
    fn from_world(world: &mut World) -> Self {
        let buffer = world
            .resource_mut::<Assets<Records>>()
            .add(grounds_buffer(vec![[0.0_f32; 4]]));
        Self {
            buffer,
            roots: vec![Vec4::ZERO],
        }
    }
}

impl Grounds {
    /// The recorded shadow plane height for `slot`, if populated.
    #[cfg(test)]
    pub(crate) fn root_y(&self, slot: u32) -> Option<f32> {
        self.roots
            .get(usize::try_from(slot).ok()?)
            .map(|root| root.y)
    }
}

/// The shared [`ShadowMaterial`]s: of the shadows' layer, and of the layer under the liquids; and
/// the [`MaskMaterial`].
#[derive(Resource, Clone, ExtractResource)]
#[extract_app(RenderApp)]
pub struct Shared {
    dry: Handle<ShadowMaterial>,
    wet: Handle<ShadowMaterial>,
    mask: Handle<MaskMaterial>,
}

impl Shared {
    /// The material of a shadow whose model is sunk or not.
    fn material(&self, sunk: bool) -> &Handle<ShadowMaterial> {
        if sunk { &self.wet } else { &self.dry }
    }
}

/// The shadows' mask at `size`: drawn into and read pixel by pixel, each a caster's (#2737).
fn mask_image(size: UVec2) -> Image {
    Image::new_target_texture(
        size.x.max(1),
        size.y.max(1),
        TextureFormat::Rgba8Unorm,
        None,
    )
}

/// The level of the shadows' mask whose blocks are as wide as the blur's samples lie apart at
/// `per_unit` pixels a world unit, half a spread ([`SOFTNESS`]), a pixel at least (#2739): 0, the
/// mask's own pixels, while that is no more than [`PIXELS_APART`], at zoom 1 on 1,920 × 1,080
/// and smaller; else the lowest whose blocks, two to the level pixels across, are as wide, at
/// most [`LEVELS`].
fn level_for(per_unit: f32) -> u8 {
    let step = (0.5 * SOFTNESS * per_unit).max(1.0);
    if step <= PIXELS_APART {
        return 0;
    }
    (1..LEVELS)
        .find(|&level| f32::from(1_u16 << level) >= step)
        .unwrap_or(LEVELS)
}

/// The size of the level `level` of the shadows' mask at `size`: a pixel at the level 0, which is
/// not made.
fn level_size(size: UVec2, level: u8) -> UVec2 {
    if level == 0 {
        return UVec2::ONE;
    }
    let block = 1_u32 << level;
    UVec2::new(size.x.div_ceil(block), size.y.div_ceil(block)).max(UVec2::ONE)
}

/// A level of the shadows' mask of `size` (#2739): written by [`reduce`], read pixel by pixel.
fn level_image(size: UVec2) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba16Uint,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage = if cfg!(feature = "webgl") {
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST
    } else {
        TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING
    };
    image
}

/// Single-sampled `Rg8Unorm` shadow coverage image of `size` read by `Pass::Fringe` (#6198).
fn fringe_coverage_image(size: UVec2) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x.max(1),
            height: size.y.max(1),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rg8Unorm,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage =
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
    image
}

/// Single-sampled `Depth32Float` dry-shadow depth image of `size` read by `Pass::Fringe` (#6198).
fn fringe_depth_image(size: UVec2) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x.max(1),
            height: size.y.max(1),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Depth32Float,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage =
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
    image
}

/// Ensures [`FRINGE_COVERAGE`] and [`FRINGE_DEPTH`] exist in `images` (as 1 × 1 zero placeholders
/// until the world camera resizes them, or in scenes without [`ShadowsPlugin`] such as
/// `scene_tests`).
pub fn ensure_fringe_images(images: &mut Assets<Image>) {
    if images.get(&FRINGE_COVERAGE).is_none()
        && let Err(error) = images.insert(&FRINGE_COVERAGE, fringe_coverage_image(UVec2::ONE))
    {
        warn!("shadows: placeholder fringe coverage: {error}");
    }
    if images.get(&FRINGE_DEPTH).is_none()
        && let Err(error) = images.insert(&FRINGE_DEPTH, fringe_depth_image(UVec2::ONE))
    {
        warn!("shadows: placeholder fringe depth: {error}");
    }
}

pub fn setup(
    mut commands: Commands,
    mut materials: ResMut<Assets<ShadowMaterial>>,
    mut masks: ResMut<Assets<MaskMaterial>>,
    mut images: ResMut<Assets<Image>>,
    anchors: Res<Anchors>,
    grounds: Res<Grounds>,
) {
    ensure_fringe_images(&mut images);
    let image = images.add(mask_image(UVec2::ONE));
    let level_image = images.add(self::level_image(UVec2::ONE));
    let mut in_channel = |wet: bool| {
        materials.add(ShadowMaterial {
            anchors: anchors.buffer().clone(),
            grounds: grounds.buffer.clone(),
            floors: anchors.floor_buffer().clone(),
            mask: image.clone(),
            level: level_image.clone(),
            soft: Vec4::new(1.0, 0.0, if wet { 1.0 } else { 0.0 }, 0.0),
        })
    };
    commands.insert_resource(Shared {
        dry: in_channel(false),
        wet: in_channel(true),
        mask: masks.add(MaskMaterial {
            anchors: anchors.buffer().clone(),
            grounds: grounds.buffer.clone(),
            floors: anchors.floor_buffer().clone(),
        }),
    });
    let dry_entity = commands.spawn_empty().id();
    let wet_entity = commands.spawn_empty().id();
    commands.insert_resource(CompositeEntities {
        dry: dry_entity,
        wet: wet_entity,
    });
    commands.insert_resource(ShadowMask {
        image,
        level_image,
        level: 0,
    });
}

/// Gives the world's camera, as it comes, [`ShadowTarget`] and the [`MaskCamera`] as a child.
fn attach_mask(
    mut commands: Commands,
    mask: Res<ShadowMask>,
    cameras: Query<Entity, iso::Eye<Added<Camera3d>>>,
) {
    for camera in &cameras {
        commands.entity(camera).insert(ShadowTarget).with_child((
            MaskCamera,
            Camera3d::default(),
            Camera {
                order: -1,
                clear_color: ClearColorConfig::Custom(Color::BLACK),
                ..default()
            },
            RenderTarget::from(mask.image.clone()),
            Msaa::Off,
            Tonemapping::None,
            DebandDither::Disabled,
            // It draws no light: one cluster for the lights it does not use.
            bevy::light::cluster::ClusterConfig::Single,
            RenderLayers::layer(MASK_LAYER),
            // Out of the world's cameras' queries (`iso::Eye`), its zoom kept by `follow_mask`.
            iso::Apart,
        ));
    }
}

/// Keeps the [`MaskCamera`] at its world camera's projection and [`ShadowMask`],
/// [`FRINGE_COVERAGE`] and [`FRINGE_DEPTH`] at its viewport's size: at half of it a thin part, a
/// blade a few pixels wide, became a staircase of the mask's pixels, which the blur showed as
/// blocks (#2630).
fn follow_mask(
    eyes: Query<(&Camera, Ref<Projection>), iso::Eye<Without<MaskCamera>>>,
    mut cameras: Query<(&ChildOf, &mut Projection), With<MaskCamera>>,
    mask: Res<ShadowMask>,
    shared: Res<Shared>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ShadowMaterial>>,
    mut sprite_materials: ResMut<Assets<crate::statics::SpriteMaterial>>,
) {
    for (parent, mut projection) in &mut cameras {
        let Ok((camera, eye)) = eyes.get(parent.parent()) else {
            continue;
        };
        // A new mask camera has Bevy's default perspective until it takes the world's.
        if eye.is_changed() || !matches!(*projection, Projection::Orthographic(_)) {
            *projection = Projection::clone(&eye);
        }
        let Some(size) = camera.physical_viewport_size() else {
            continue;
        };
        let wanted = Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        };
        let current = images
            .get(&mask.image)
            .map(|image| image.texture_descriptor.size);
        if current != Some(wanted) {
            if let Err(error) = images.insert(&mask.image, mask_image(size)) {
                warn!("shadows: the mask at {size}: {error}");
            } else {
                // The materials take the new texture: given it again, they are prepared again, as
                // an asset borrowed alone is not.
                for material in [&shared.dry, &shared.wet] {
                    if let Some(mut material) = materials.get_mut(material) {
                        material.mask = mask.image.clone();
                    }
                }
            }
        }
        let fringe_current = images
            .get(&FRINGE_COVERAGE)
            .map(|image| image.texture_descriptor.size);
        if fringe_current != Some(wanted) {
            if let Err(error) = images.insert(&FRINGE_COVERAGE, fringe_coverage_image(size)) {
                warn!("shadows: fringe coverage at {size}: {error}");
            } else if let Err(error) = images.insert(&FRINGE_DEPTH, fringe_depth_image(size)) {
                warn!("shadows: fringe depth at {size}: {error}");
            } else {
                for (_, material) in sprite_materials.iter_mut() {
                    material.shadow_coverage = FRINGE_COVERAGE;
                    material.shadow_depth = FRINGE_DEPTH;
                }
            }
        }
    }
}

/// Chooses the level of the [`ShadowMask`] that the shadows' blur reads, by the world camera's
/// pixels a unit at its zoom and its viewport's size ([`level_for`]), and keeps the level's image
/// at its size and the materials reading it (#2739): once its projection is updated for the
/// frame.
fn choose_level(
    eyes: Query<&Camera, iso::Eye<Without<MaskCamera>>>,
    cameras: Query<&ChildOf, With<MaskCamera>>,
    mut mask: ResMut<ShadowMask>,
    shared: Res<Shared>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ShadowMaterial>>,
) {
    for parent in &cameras {
        let Ok(camera) = eyes.get(parent.parent()) else {
            continue;
        };
        let Some(size) = camera.physical_viewport_size() else {
            continue;
        };
        // As the shader's `per_unit`: the projection is orthographic, as many pixels across as up.
        let per_unit = camera.clip_from_view().y_axis.y * size.as_vec2().y * 0.5;
        // WebGL has no compute pass to make a level by: the blur reads the mask's own pixels.
        let level = if cfg!(feature = "webgl") {
            0
        } else {
            level_for(per_unit)
        };
        let wanted = level_size(size, level);
        let current = images
            .get(&mask.level_image)
            .map(|image| image.texture_descriptor.size);
        if mask.level == level
            && current
                == Some(Extent3d {
                    width: wanted.x,
                    height: wanted.y,
                    depth_or_array_layers: 1,
                })
        {
            continue;
        }
        if let Err(error) = images.insert(&mask.level_image, level_image(wanted)) {
            warn!("shadows: the mask's level {level} at {wanted}: {error}");
            continue;
        }
        mask.level = level;
        for material in [&shared.dry, &shared.wet] {
            if let Some(mut material) = materials.get_mut(material) {
                material.level = mask.level_image.clone();
                material.soft.y = f32::from(level);
            }
        }
    }
}

/// A model's root, of its own place or its holder's.
type Model = Or<(With<Ordered>, With<OrderedWith>)>;
/// A mesh of a model, its parent and what its copy takes of it.
type ModelMesh = (
    Entity,
    &'static Mesh3d,
    Option<&'static SkinnedMesh>,
    &'static MeshTag,
    &'static Transform,
    &'static ChildOf,
);

/// Gives each mesh that has just taken its model material, of a model that casts a shadow, a
/// copy beside it that draws the shadow: the same mesh, skinned to the same joints, tagged with
/// the same slot, shown while the mesh is, in its model's layer. A held model, a weapon, a shield
/// or the wings, casts with its holder, flattened at its holder's height through the holder's
/// slot that its meshes take, as the client draws an item's shadow at its holder's height
/// (`0x44B230`, #2610).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components and filters"
)]
pub fn cast(
    mut commands: Commands,
    shared: Res<Shared>,
    meshes: Query<
        ModelMesh,
        (
            Added<MeshMaterial3d<ModelMaterial>>,
            Without<Fringe>,
            Without<NoShadow>,
        ),
    >,
    parents: Query<&ChildOf>,
    models: Query<Option<&OrderedWith>, Model>,
    casters: Query<(Has<Sunk>, Has<AtEveryDetail>), (With<Casts>, With<Ordered>)>,
) {
    for (entity, mesh, skinned, tag, transform, parent) in &meshes {
        let Some(root) = parents
            .iter_ancestors(entity)
            .find(|&ancestor| models.contains(ancestor))
        else {
            continue;
        };
        let caster = models
            .get(root)
            .ok()
            .flatten()
            .map_or(root, |&OrderedWith(holder)| holder);
        let Ok((sunk, always)) = casters.get(caster) else {
            continue;
        };
        let mut shadow = commands.spawn((
            Mesh3d(mesh.0.clone()),
            MeshMaterial3d(shared.material(sunk).clone()),
            tag.clone(),
            *transform,
            Visibility::default(),
            ChildOf(parent.parent()),
            (CopyOf(entity), EVERYWHERE, NoAutoAabb),
            Shadow,
        ));
        if let Some(skinned) = skinned {
            shadow.insert(skinned.clone());
        }
        if always {
            shadow.insert(AtEveryDetail);
        }
        // And into the mask, for its edges (#2624).
        let mut copy = commands.spawn((
            Mesh3d(mesh.0.clone()),
            MeshMaterial3d(shared.mask.clone()),
            tag.clone(),
            *transform,
            Visibility::default(),
            ChildOf(parent.parent()),
            (CopyOf(entity), EVERYWHERE, NoAutoAabb),
            RenderLayers::layer(MASK_LAYER),
            MaskCopy,
        ));
        if let Some(skinned) = skinned {
            copy.insert(skinned.clone());
        }
    }
}

/// The bounds of a copy whose mesh has none.
const EVERYWHERE: Aabb = Aabb {
    center: Vec3A::ZERO,
    half_extents: Vec3A::splat(1e6),
};

/// How far a point's shadow lies along X and Z from its foot per unit of its height above the
/// plane (`LEAN_X` and `LEAN_Z` of `shadows.wesl`).
const LEAN: Vec2 = Vec2::new(0.036930, -0.670176);

/// How far past its mesh's own shadow a soft edge may reach, in world units: `REACH` spreads of
/// `SOFTNESS` of `shadows.wesl` along the screen, some twice as far along the ground, and to spare.
const EDGE: f32 = 10.0;

/// The box, in the space whose place in the world is `copy`, about the shadow on the plane at the
/// height `ground` of the box `bounds` of the space `mesh`: a flattened box is the hull of its
/// flattened corners.
fn flattened(bounds: &Aabb, mesh: &Affine3A, ground: f32, copy: &Affine3A) -> Aabb {
    let into = copy.inverse();
    let corners = (0..8).flat_map(|corner| {
        let sign = |bit: u8| if corner >> bit & 1 == 0 { -1.0 } else { 1.0 };
        let at = bounds.center + bounds.half_extents * Vec3A::new(sign(0), sign(1), sign(2));
        let at = mesh.transform_point3a(at);
        let foot = at.xz() + LEAN * (at.y - ground);
        [
            Vec2::NEG_ONE,
            Vec2::NEG_X + Vec2::Y,
            Vec2::X + Vec2::NEG_Y,
            Vec2::ONE,
        ]
        .map(|way| {
            let edge = foot + way * EDGE;
            into.transform_point3(Vec3::new(edge.x, ground, edge.y))
        })
    });
    Aabb::enclosing(corners).unwrap_or(EVERYWHERE)
}

/// A mesh of a model that has bounds of its own.
type Bounded = (Without<CopyOf>, Without<NoFrustumCulling>);

/// Keeps the bounds of each shadow's copies about the shadow its mesh casts now, so that the
/// cameras leave out those out of their view.
fn bound(
    grounds: Res<Grounds>,
    meshes: Query<(&Aabb, &GlobalTransform), Bounded>,
    mut copies: Query<(&CopyOf, &MeshTag, &GlobalTransform, &mut Aabb)>,
) {
    for (of, tag, at, mut bounds) in &mut copies {
        let ground = usize::try_from(tag.value)
            .ok()
            .and_then(|slot| grounds.roots.get(slot));
        *bounds = match (meshes.get(of.0), ground) {
            (Ok((mesh, from)), Some(root)) => flattened(mesh, &from.affine(), root.y, &at.affine()),
            _ => EVERYWHERE,
        };
    }
}

/// A shadow's copies: the one drawn, and the one in the mask.
type Copies = Or<(With<Shadow>, With<MaskCopy>)>;

/// Hides the models' shadows at the options' lowest detail, where `shadow_dots` lays the dots of
/// `0x407960` in their place, but those of the casters drawn [`AtEveryDetail`], and shows them
/// above it: sharp, as the original's, at the medium detail, the mask's camera off and its copies
/// hidden, and with their soft edges at the highest (#2628), which pays for that camera.
fn detail(
    settings: Option<Res<crate::settings::Settings>>,
    mut copies: Query<(&mut Visibility, Has<MaskCopy>, Has<AtEveryDetail>), Copies>,
    mut cameras: Query<&mut Camera, With<MaskCamera>>,
    shared: Option<Res<Shared>>,
    mut materials: ResMut<Assets<ShadowMaterial>>,
) {
    let detail = crate::settings::detail(settings.as_deref());
    let soft = detail >= 2;
    for (mut visibility, masked, always) in &mut copies {
        let shown = if masked { soft } else { always || detail >= 1 };
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for mut camera in &mut cameras {
        if camera.is_active != soft {
            camera.is_active = soft;
        }
    }
    let wanted = if soft { 1.0 } else { 0.0 };
    for material in shared.iter().flat_map(|shared| [&shared.dry, &shared.wet]) {
        // Borrowed mutably only to change it: a material borrowed so is prepared again.
        if materials
            .get(material)
            .is_some_and(|known| known.soft.x != wanted)
            && let Some(mut material) = materials.get_mut(material)
        {
            material.soft.x = wanted;
        }
    }
}

/// Gives the shadow of each caster that has just sunk under a liquid's surface, or come out of
/// one, the material of its layer.
fn soak(
    sunk: Query<Entity, (Added<Sunk>, With<Casts>)>,
    mut dried: RemovedComponents<Sunk>,
    wet: Query<(), With<Sunk>>,
    shared: Res<Shared>,
    children: Query<&Children>,
    held: Query<(Entity, &OrderedWith)>,
    mut shadows: Query<&mut MeshMaterial3d<ShadowMaterial>, With<Shadow>>,
) {
    for root in sunk.iter().chain(dried.read()) {
        let wanted = shared.material(wet.contains(root));
        // Its own meshes' shadows, and those of the models it holds (#2610).
        let models = std::iter::once(root).chain(
            held.iter()
                .filter(|&(_, &OrderedWith(holder))| holder == root)
                .map(|(model, _)| model),
        );
        for entity in models.flat_map(|model| children.iter_descendants(model)) {
            if let Ok(mut material) = shadows.get_mut(entity)
                && material.0 != *wanted
            {
                material.0 = wanted.clone();
            }
        }
    }
}

/// Keeps every caster's root in the shader's buffer, its height its [`Plane`]'s where it has one.
pub fn ground(
    roots: Query<(&Transform, &Ordered, Option<&Plane>), With<Casts>>,
    mut grounds: ResMut<Grounds>,
    mut buffers: ResMut<Assets<Records>>,
) {
    let mut changed = false;
    for (transform, ordered, plane) in &roots {
        let Some(slot) = ordered.slot().and_then(|slot| usize::try_from(slot).ok()) else {
            continue;
        };
        if grounds.roots.len() <= slot {
            grounds.roots.resize(slot + 1, Vec4::ZERO);
        }
        let at = transform.translation;
        let root = plane.map_or(at, |plane| at.with_y(plane.0)).extend(0.0);
        if grounds.roots[slot] != root {
            grounds.roots[slot] = root;
            changed = true;
        }
    }
    if changed {
        let data: Vec<[f32; 4]> = grounds.roots.iter().map(|r| r.to_array()).collect();
        if let Some(mut buffer) = buffers.get_mut(&grounds.buffer) {
            *buffer = grounds_buffer(data);
        }
    }
}

/// The pipelines that make a level of the mask, each level's, from the first on, and their
/// bind group's layout.
#[derive(Resource)]
struct LevelPipelines {
    layout: BindGroupLayoutDescriptor,
    levels: Vec<CachedComputePipelineId>,
}

/// Queues the [`LevelPipelines`].
fn init_levels(
    mut commands: Commands,
    assets: Res<AssetServer>,
    pipeline_cache: Res<PipelineCache>,
) {
    if cfg!(feature = "webgl") {
        return;
    }
    let shader = assets.load_tracked(LEVEL_SHADER);
    let layout = BindGroupLayoutDescriptor::new(
        "shadow mask's level",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_storage_2d(TextureFormat::Rgba16Uint, StorageTextureAccess::WriteOnly),
            ),
        ),
    );
    let levels = (1..=LEVELS)
        .map(|level| {
            pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
                label: Some(format!("shadow mask's level {level}").into()),
                layout: vec![layout.clone()],
                shader: shader.clone(),
                shader_defs: vec![ShaderDefVal::UInt("BLOCK".into(), 1 << level)],
                entry_point: Some("reduce".into()),
                ..default()
            })
        })
        .collect();
    commands.insert_resource(LevelPipelines { layout, levels });
}

/// The bind group of the pass that makes the mask's level, from the mask into the level's image,
/// with the level's size: made again only when either texture is new, at the window's new size
/// or a new level.
#[derive(Resource, Default)]
struct LevelBindGroup {
    textures: Option<(TextureId, TextureId)>,
    made: Option<(BindGroup, UVec2)>,
}

/// Keeps the [`LevelBindGroup`] for the textures of the [`ShadowMask`].
fn prepare_level(
    mask: Option<Res<ShadowMask>>,
    pipelines: Option<Res<LevelPipelines>>,
    pipeline_cache: Res<PipelineCache>,
    images: Res<RenderAssets<GpuImage>>,
    device: Res<RenderDevice>,
    mut bind_group: ResMut<LevelBindGroup>,
) {
    let (Some(mask), Some(pipelines)) = (mask, pipelines) else {
        return;
    };
    let (Some(source), Some(level)) = (images.get(&mask.image), images.get(&mask.level_image))
    else {
        *bind_group = LevelBindGroup::default();
        return;
    };
    let textures = (source.texture.id(), level.texture.id());
    if bind_group.textures == Some(textures) {
        return;
    }
    let size = level.texture_descriptor.size;
    *bind_group = LevelBindGroup {
        textures: Some(textures),
        made: Some((
            device.create_bind_group(
                "shadow mask's level",
                &pipeline_cache.get_bind_group_layout(&pipelines.layout),
                &BindGroupEntries::sequential((&source.texture_view, &level.texture_view)),
            ),
            UVec2::new(size.width, size.height),
        )),
    };
}

/// Makes the [`ShadowMask`]'s level from the mask, once the [`MaskCamera`] has drawn it, before
/// the world's camera draws the shadows that read it (#2739): none at the level 0, where they read
/// the mask's own pixels.
fn reduce(
    _view: ViewQuery<(), With<MaskCamera>>,
    mask: Option<Res<ShadowMask>>,
    pipelines: Option<Res<LevelPipelines>>,
    pipeline_cache: Res<PipelineCache>,
    bind_group: Res<LevelBindGroup>,
    mut ctx: RenderContext,
) {
    let (Some(mask), Some(pipelines), Some((bind_group, size))) =
        (mask, pipelines, bind_group.made.as_ref())
    else {
        return;
    };
    let Some(pipeline) = usize::from(mask.level)
        .checked_sub(1)
        .and_then(|index| pipelines.levels.get(index))
        .and_then(|&id| pipeline_cache.get_compute_pipeline(id))
    else {
        return;
    };
    // Timed with the render's passes where its diagnostics are on: some 0.06 ms of the GPU at
    // 3,840 × 2,160, the mask read whole once.
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let mut pass = ctx
        .command_encoder()
        .begin_compute_pass(&ComputePassDescriptor {
            label: Some("shadow mask's level"),
            timestamp_writes: None,
        });
    let span = diagnostics.pass_span(&mut pass, "shadow_mask_level");
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, bind_group, &[]);
    pass.dispatch_workgroups(size.x.div_ceil(GROUP), size.y.div_ceil(GROUP), 1);
    span.end(&mut pass);
}

/// A binned render phase item for [`ShadowMaterial`] meshes rendered into [`ShadowCoverage`]
/// (#5905): `Max`-blending is order-independent, so meshes bin and multi-draw like `AlphaMask3d`.
struct ShadowCoverage3d {
    batch_set_key: OpaqueNoLightmap3dBatchSetKey,
    representative_entity: (Entity, MainEntity),
    batch_range: Range<u32>,
    extra_index: PhaseItemExtraIndex,
}

impl PhaseItem for ShadowCoverage3d {
    #[inline]
    fn entity(&self) -> Entity {
        self.representative_entity.0
    }

    #[inline]
    fn main_entity(&self) -> MainEntity {
        self.representative_entity.1
    }

    #[inline]
    fn draw_function(&self) -> DrawFunctionId {
        self.batch_set_key.draw_function
    }

    #[inline]
    fn batch_range(&self) -> &Range<u32> {
        &self.batch_range
    }

    #[inline]
    fn batch_range_mut(&mut self) -> &mut Range<u32> {
        &mut self.batch_range
    }

    #[inline]
    fn extra_index(&self) -> PhaseItemExtraIndex {
        self.extra_index.clone()
    }

    #[inline]
    fn batch_range_and_extra_index_mut(&mut self) -> (&mut Range<u32>, &mut PhaseItemExtraIndex) {
        (&mut self.batch_range, &mut self.extra_index)
    }
}

impl BinnedPhaseItem for ShadowCoverage3d {
    type BatchSetKey = OpaqueNoLightmap3dBatchSetKey;
    type BinKey = OpaqueNoLightmap3dBinKey;

    #[inline]
    fn new(
        batch_set_key: Self::BatchSetKey,
        _bin_key: Self::BinKey,
        representative_entity: (Entity, MainEntity),
        batch_range: Range<u32>,
        extra_index: PhaseItemExtraIndex,
    ) -> Self {
        Self {
            batch_set_key,
            representative_entity,
            batch_range,
            extra_index,
        }
    }
}

impl CachedRenderPipelinePhaseItem for ShadowCoverage3d {
    #[inline]
    fn cached_pipeline(&self) -> CachedRenderPipelineId {
        self.batch_set_key.pipeline
    }
}

/// A binned render phase item for dry [`ShadowMaterial`] meshes rendered depth-only into
/// [`FRINGE_DEPTH`] (`Depth32Float`, single-sampled) so `sprites.wesl`'s `Pass::Fringe` can tell
/// whether a translucent sprite edge lies behind a shadow (#6198).
struct DryShadowDepth3d {
    batch_set_key: OpaqueNoLightmap3dBatchSetKey,
    representative_entity: (Entity, MainEntity),
    batch_range: Range<u32>,
    extra_index: PhaseItemExtraIndex,
}

impl PhaseItem for DryShadowDepth3d {
    #[inline]
    fn entity(&self) -> Entity {
        self.representative_entity.0
    }

    #[inline]
    fn main_entity(&self) -> MainEntity {
        self.representative_entity.1
    }

    #[inline]
    fn draw_function(&self) -> DrawFunctionId {
        self.batch_set_key.draw_function
    }

    #[inline]
    fn batch_range(&self) -> &Range<u32> {
        &self.batch_range
    }

    #[inline]
    fn batch_range_mut(&mut self) -> &mut Range<u32> {
        &mut self.batch_range
    }

    #[inline]
    fn extra_index(&self) -> PhaseItemExtraIndex {
        self.extra_index.clone()
    }

    #[inline]
    fn batch_range_and_extra_index_mut(&mut self) -> (&mut Range<u32>, &mut PhaseItemExtraIndex) {
        (&mut self.batch_range, &mut self.extra_index)
    }
}

impl BinnedPhaseItem for DryShadowDepth3d {
    type BatchSetKey = OpaqueNoLightmap3dBatchSetKey;
    type BinKey = OpaqueNoLightmap3dBinKey;

    #[inline]
    fn new(
        batch_set_key: Self::BatchSetKey,
        _bin_key: Self::BinKey,
        representative_entity: (Entity, MainEntity),
        batch_range: Range<u32>,
        extra_index: PhaseItemExtraIndex,
    ) -> Self {
        Self {
            batch_set_key,
            representative_entity,
            batch_range,
            extra_index,
        }
    }
}

impl CachedRenderPipelinePhaseItem for DryShadowDepth3d {
    #[inline]
    fn cached_pipeline(&self) -> CachedRenderPipelineId {
        self.batch_set_key.pipeline
    }
}

/// Derives a single-sampled depth-only pipeline (`depth_only` into [`FRINGE_DEPTH`]) from a
/// specialized [`ShadowMaterial`] coverage pipeline once `cache` has processed it past `Queued`
/// (calling `get_render_pipeline_descriptor` on a freshly queued pipeline panics before
/// `PipelineCache::process_queue` flushes it, #6198).
fn dry_depth_pipeline(
    cache: &PipelineCache,
    coverage_pipeline: CachedRenderPipelineId,
) -> Option<CachedRenderPipelineId> {
    if !matches!(
        cache.get_render_pipeline_state(coverage_pipeline),
        CachedPipelineState::Ok(_) | CachedPipelineState::Creating(_)
    ) {
        return None;
    }
    let mut descriptor = cache
        .get_render_pipeline_descriptor(coverage_pipeline)
        .clone();
    descriptor.label = Some("dry shadow depth".into());
    descriptor.multisample.count = 1;
    if let Some(fragment) = descriptor.fragment.as_mut() {
        fragment.entry_point = Some("depth_only".into());
        fragment.targets.clear();
    }
    if let Some(depth) = descriptor.depth_stencil.as_mut() {
        depth.format = TextureFormat::Depth32Float;
        depth.depth_write_enabled = Some(true);
        depth.depth_compare = Some(CompareFunction::Greater);
    }
    Some(cache.queue_render_pipeline(descriptor))
}

/// The fullscreen shadow-composite pipelines (`shadow_composite.wesl`), keyed by
/// `(frame format, MSAA samples, wet)` (#5905).
#[derive(Resource)]
struct CompositePipelines {
    single_layout: BindGroupLayoutDescriptor,
    multi_layout: BindGroupLayoutDescriptor,
    vertex: VertexState,
    shader: Handle<Shader>,
    pipelines: HashMap<(TextureFormat, u32, bool), CachedRenderPipelineId>,
    /// The one that draws the world's depth into the shadows' own, in the WebGL build.
    depth: Option<CachedRenderPipelineId>,
}

impl CompositePipelines {
    /// Returns (or queues) the composite pipeline matching `format`, `samples`, and channel `wet`.
    fn pipeline(
        &mut self,
        cache: &PipelineCache,
        format: TextureFormat,
        samples: u32,
        wet: bool,
    ) -> CachedRenderPipelineId {
        let key = (format, samples, wet);
        if let Some(&id) = self.pipelines.get(&key) {
            return id;
        }
        let multisampled = samples > 1;
        let layout = if multisampled {
            self.multi_layout.clone()
        } else {
            self.single_layout.clone()
        };
        let mut shader_defs = Vec::new();
        if multisampled {
            shader_defs.push("MULTISAMPLED".into());
        }
        if wet {
            shader_defs.push("WET".into());
        }
        let mut fragment = FragmentState {
            shader: self.shader.clone(),
            shader_defs,
            entry_point: Some("fragment".into()),
            targets: vec![Some(ColorTargetState {
                format,
                blend: Some(BlendState {
                    color: BlendState::ALPHA_BLENDING.color,
                    alpha: BlendComponent {
                        src_factor: BlendFactor::Zero,
                        dst_factor: BlendFactor::One,
                        operation: BlendOperation::Add,
                    },
                }),
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        };
        crate::blended::keep_alpha(&mut fragment);
        let id = cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some(
                if wet {
                    "shadow composite (wet)"
                } else {
                    "shadow composite (dry)"
                }
                .into(),
            ),
            layout: vec![layout],
            vertex: self.vertex.clone(),
            fragment: Some(fragment),
            depth_stencil: Some(DepthStencilState {
                format: CORE_3D_DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(CompareFunction::Always),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState {
                count: samples,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            ..default()
        });
        self.pipelines.insert(key, id);
        id
    }
}

/// Initializes [`CompositePipelines`] in the render world.
fn init_composite(
    mut commands: Commands,
    assets: Res<AssetServer>,
    pipeline_cache: Res<PipelineCache>,
    fullscreen: Res<FullscreenShader>,
) {
    let single_layout = BindGroupLayoutDescriptor::new(
        "shadow composite",
        &BindGroupLayoutEntries::single(
            ShaderStages::FRAGMENT,
            texture_2d(TextureSampleType::Float { filterable: false }),
        ),
    );
    let multi_layout = BindGroupLayoutDescriptor::new(
        "shadow composite (multisampled)",
        &BindGroupLayoutEntries::single(
            ShaderStages::FRAGMENT,
            texture_2d_multisampled(TextureSampleType::Float { filterable: false }),
        ),
    );
    let depth = cfg!(feature = "webgl").then(|| {
        pipeline_cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("shadow depth".into()),
            layout: vec![single_layout.clone()],
            vertex: fullscreen.to_vertex_state(),
            depth_stencil: Some(DepthStencilState {
                format: CORE_3D_DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Always),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            fragment: Some(FragmentState {
                shader: assets.load_tracked(DEPTH_SHADER),
                entry_point: Some("fragment".into()),
                ..default()
            }),
            ..default()
        })
    });
    commands.insert_resource(CompositePipelines {
        depth,
        single_layout,
        multi_layout,
        vertex: fullscreen.to_vertex_state(),
        shader: assets.load_tracked(COMPOSITE_SHADER),
        pipelines: HashMap::new(),
    });
}

/// A world view's per-frame `Rg8Unorm` shadow coverage texture and its composite bind group
/// (#5905).
#[derive(Component)]
struct ShadowCoverage {
    texture: CachedTexture,
    bind_group: BindGroup,
    /// The view's depth that the shadows write theirs into, a copy of the world's ([`KEEPS_DEPTH`]).
    depth: Option<CachedTexture>,
    /// The world's depth and the pipeline that draws it into `depth`, in the WebGL build.
    world: Option<(CachedRenderPipelineId, BindGroup)>,
}

/// Whether a shadow's pixel keeps out the further ones drawn after it, so that its soft edge is
/// blurred once and not again by every triangle over it: on integrated GPUs in the browser that
/// takes most of the frame (docs/decisions/drawing.md, "Shadows' edges blurred once in the
/// browser").
const KEEPS_DEPTH: bool = cfg!(target_arch = "wasm32");

/// Draws a fullscreen shadow-composite triangle reading the view's [`ShadowCoverage`] bind group.
struct DrawShadowComposite;

impl<P: PhaseItem> RenderCommand<P> for DrawShadowComposite {
    type Param = ();
    type ViewQuery = Option<&'static ShadowCoverage>;
    type ItemQuery = ();

    fn render<'w>(
        _item: &P,
        coverage: ROQueryItem<'w, '_, Self::ViewQuery>,
        _entity: Option<()>,
        _param: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let Some(coverage) = coverage else {
            return RenderCommandResult::Skip;
        };
        pass.set_bind_group(0, &coverage.bind_group, &[]);
        pass.draw(0..3, 0..1);
        RenderCommandResult::Success
    }
}

/// Prepares [`ViewBinnedRenderPhases<ShadowCoverage3d>`] and
/// [`ViewBinnedRenderPhases<DryShadowDepth3d>`] for every active [`ShadowTarget`] camera.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy extract system's query carries its components and filter"
)]
fn extract_shadow_coverage_phases(
    mut coverage_phases: ResMut<ViewBinnedRenderPhases<ShadowCoverage3d>>,
    mut depth_phases: ResMut<ViewBinnedRenderPhases<DryShadowDepth3d>>,
    cameras: Extract<Query<(Entity, &Camera, Has<NoIndirectDrawing>), With<ShadowTarget>>>,
    mut live_entities: Local<HashSet<RetainedViewEntity>>,
    gpu_preprocessing_support: Res<GpuPreprocessingSupport>,
) {
    live_entities.clear();
    for (main_entity, camera, no_indirect_drawing) in &cameras {
        if !camera.is_active {
            continue;
        }
        let gpu_preprocessing_mode = gpu_preprocessing_support.min(if !no_indirect_drawing {
            GpuPreprocessingMode::Culling
        } else {
            GpuPreprocessingMode::PreprocessingOnly
        });
        let retained_view_entity = RetainedViewEntity::new(main_entity.into(), None, 0);
        coverage_phases.prepare_for_new_frame(retained_view_entity, gpu_preprocessing_mode);
        depth_phases.prepare_for_new_frame(retained_view_entity, gpu_preprocessing_mode);
        live_entities.insert(retained_view_entity);
    }
    coverage_phases.retain(|view_entity, _| live_entities.contains(view_entity));
    depth_phases.retain(|view_entity, _| live_entities.contains(view_entity));
}

/// Snapshot of a shadow mesh's binned key so [`queue_shadow_coverage`] re-bins whenever its
/// pipeline, depth-only pipeline, material bind group, slabs, mesh, channel, or uniform index
/// changes.
#[derive(Clone, PartialEq, Eq)]
struct QueuedShadow {
    pipeline: CachedRenderPipelineId,
    depth_pipeline: Option<CachedRenderPipelineId>,
    material_bind_group_index: u32,
    slabs: MeshSlabs,
    mesh: UntypedAssetId,
    material: UntypedAssetId,
    uniform_index: InputUniformIndex,
}

/// Queues visible [`ShadowMaterial`] meshes into [`ShadowCoverage3d`] (and dry ones into
/// [`DryShadowDepth3d`], #6198) and schedules the dry and wet fullscreen composites in
/// `Transparent3d` whenever their channels have shadow meshes (#5905).
#[expect(
    clippy::type_complexity,
    reason = "Bevy's IntoSystem limits top-level parameter count, so render resources are grouped into tuples"
)]
fn queue_shadow_coverage(
    (shared, entities, mut composite_pipelines, pipeline_cache): (
        Option<Res<Shared>>,
        Option<Res<CompositeEntities>>,
        Option<ResMut<CompositePipelines>>,
        Res<PipelineCache>,
    ),
    (coverage_draw_functions, depth_draw_functions, transparent_draw_functions): (
        Res<DrawFunctions<ShadowCoverage3d>>,
        Res<DrawFunctions<DryShadowDepth3d>>,
        Res<DrawFunctions<Transparent3d>>,
    ),
    (
        render_materials,
        render_mesh_instances,
        render_material_instances,
        mesh_allocator,
        gpu_preprocessing_support,
        specialized_material_pipeline_cache,
    ): (
        Res<ErasedRenderAssets<PreparedMaterial>>,
        Res<RenderMeshInstances>,
        Res<RenderMaterialInstances>,
        Res<MeshAllocator>,
        Res<GpuPreprocessingSupport>,
        Res<SpecializedMaterialPipelineCache>,
    ),
    (mut coverage_phases, mut depth_phases, mut transparent_phases): (
        ResMut<ViewBinnedRenderPhases<ShadowCoverage3d>>,
        ResMut<ViewBinnedRenderPhases<DryShadowDepth3d>>,
        ResMut<ViewSortedRenderPhases<Transparent3d>>,
    ),
    views: Query<(&ExtractedView, &RenderVisibleEntities, &ViewTarget, &Msaa), With<ShadowTarget>>,
    (mut queued, mut depth_pipelines, mut seen_views, mut seen_entities): (
        Local<HashMap<RetainedViewEntity, HashMap<MainEntity, QueuedShadow>>>,
        Local<HashMap<CachedRenderPipelineId, CachedRenderPipelineId>>,
        Local<HashSet<RetainedViewEntity>>,
        Local<HashSet<MainEntity>>,
    ),
) {
    let (Some(shared), Some(entities), Some(composite_pipelines)) =
        (shared, entities, composite_pipelines.as_deref_mut())
    else {
        return;
    };
    let dry_id = shared.dry.id().untyped();
    let wet_id = shared.wet.id().untyped();
    let draw_shadow = coverage_draw_functions.read().id::<DrawMaterial>();
    let draw_dry_depth = depth_draw_functions.read().id::<DrawMaterial>();
    let draw_composite = transparent_draw_functions
        .read()
        .id::<(SetItemPipeline, DrawShadowComposite)>();

    seen_views.clear();
    for (view, visible_entities, target, msaa) in &views {
        seen_views.insert(view.retained_view_entity);
        let (Some(coverage_phase), Some(depth_phase), Some(transparent_phase)) = (
            coverage_phases.get_mut(&view.retained_view_entity),
            depth_phases.get_mut(&view.retained_view_entity),
            transparent_phases.get_mut(&view.retained_view_entity),
        ) else {
            continue;
        };
        let view_queued = queued.entry(view.retained_view_entity).or_default();
        let view_pipelines = specialized_material_pipeline_cache.get(&view.retained_view_entity);
        let visible_meshes = visible_entities.get::<Mesh3d>();

        seen_entities.clear();
        let mut has_dry = false;
        let mut has_wet = false;

        if let (Some(view_pipelines), Some(visible_meshes)) = (view_pipelines, visible_meshes) {
            let visible_iter = visible_meshes
                .entities_cpu_culling
                .iter()
                .map(|&(_, main_entity)| main_entity)
                .chain(visible_meshes.entities_gpu_culling.keys().copied());
            for main_entity in visible_iter {
                let Some(material_instance) = render_material_instances.instances.get(&main_entity)
                else {
                    continue;
                };
                let is_dry = material_instance.asset_id == dry_id;
                let is_wet = material_instance.asset_id == wet_id;
                if !is_dry && !is_wet {
                    continue;
                }
                let Some(&pipeline_id) = view_pipelines.get(&main_entity) else {
                    continue;
                };
                let Some(mesh_instance) = render_mesh_instances.render_mesh_queue_data(main_entity)
                else {
                    continue;
                };
                let Some(material) = render_materials.get(material_instance.asset_id) else {
                    continue;
                };
                let Some(mesh_slabs) = mesh_allocator.mesh_slabs(&mesh_instance.mesh_asset_id())
                else {
                    continue;
                };

                has_dry |= is_dry;
                has_wet |= is_wet;
                seen_entities.insert(main_entity);

                let depth_pipeline = if is_dry {
                    if let Some(&id) = depth_pipelines.get(&pipeline_id) {
                        Some(id)
                    } else if let Some(id) = dry_depth_pipeline(&pipeline_cache, pipeline_id) {
                        depth_pipelines.insert(pipeline_id, id);
                        Some(id)
                    } else {
                        None
                    }
                } else {
                    None
                };
                let mesh_id: UntypedAssetId = mesh_instance.mesh_asset_id().into();
                let snapshot = QueuedShadow {
                    pipeline: pipeline_id,
                    depth_pipeline,
                    material_bind_group_index: material.binding.group.0,
                    slabs: mesh_slabs,
                    mesh: mesh_id,
                    material: material_instance.asset_id,
                    uniform_index: mesh_instance.current_uniform_index,
                };
                if view_queued.get(&main_entity) == Some(&snapshot) {
                    continue;
                }
                if let Some(previous) = view_queued.get(&main_entity) {
                    coverage_phase.remove(main_entity);
                    if previous.depth_pipeline.is_some() {
                        depth_phase.remove(main_entity);
                    }
                }
                let phase_type = BinnedRenderPhaseType::mesh(
                    mesh_instance.should_batch(),
                    &gpu_preprocessing_support,
                );
                let batch_set_key = OpaqueNoLightmap3dBatchSetKey {
                    draw_function: draw_shadow,
                    pipeline: pipeline_id,
                    material_bind_group_index: Some(material.binding.group.0),
                    slabs: mesh_slabs,
                };
                let bin_key = OpaqueNoLightmap3dBinKey { asset_id: mesh_id };
                coverage_phase.add(
                    batch_set_key,
                    bin_key.clone(),
                    (Entity::PLACEHOLDER, main_entity),
                    mesh_instance.current_uniform_index,
                    phase_type,
                );
                if let Some(depth_pipeline) = depth_pipeline {
                    let depth_batch_set_key = OpaqueNoLightmap3dBatchSetKey {
                        draw_function: draw_dry_depth,
                        pipeline: depth_pipeline,
                        material_bind_group_index: Some(material.binding.group.0),
                        slabs: mesh_slabs,
                    };
                    depth_phase.add(
                        depth_batch_set_key,
                        bin_key,
                        (Entity::PLACEHOLDER, main_entity),
                        mesh_instance.current_uniform_index,
                        phase_type,
                    );
                }
                view_queued.insert(main_entity, snapshot);
            }
        }

        view_queued.retain(|&main_entity, previous| {
            if seen_entities.contains(&main_entity) {
                true
            } else {
                coverage_phase.remove(main_entity);
                if previous.depth_pipeline.is_some() {
                    depth_phase.remove(main_entity);
                }
                false
            }
        });

        let format = target.main_texture_format();
        let samples = msaa.samples();
        let mesh_center = view.world_from_view.translation();
        if has_wet {
            let pipeline = composite_pipelines.pipeline(&pipeline_cache, format, samples, true);
            transparent_phase.add_transient(Transparent3d {
                sorting_info: TransparentSortingInfo3d::Sorted {
                    mesh_center,
                    depth_bias: Layer::UnderLiquids.bias() + WET_COMPOSITE_BIAS,
                },
                distance: 0.0,
                pipeline,
                entity: (Entity::PLACEHOLDER, entities.wet.into()),
                draw_function: draw_composite,
                batch_range: 0..1,
                extra_index: PhaseItemExtraIndex::None,
                indexed: false,
            });
        }
        if has_dry {
            let pipeline = composite_pipelines.pipeline(&pipeline_cache, format, samples, false);
            transparent_phase.add_transient(Transparent3d {
                sorting_info: TransparentSortingInfo3d::Sorted {
                    mesh_center,
                    depth_bias: Layer::Shadows.bias(),
                },
                distance: 0.0,
                pipeline,
                entity: (Entity::PLACEHOLDER, entities.dry.into()),
                draw_function: draw_composite,
                batch_range: 0..1,
                extra_index: PhaseItemExtraIndex::None,
                indexed: false,
            });
        }
    }
    queued.retain(|view_entity, _| seen_views.contains(view_entity));
}

/// Cached per-view shadow coverage bind groups keyed by `(texture_view, multisampled)` (#6113).
type CoverageBindGroups<'s> = Local<'s, HashMap<(TextureViewId, bool), BindGroup>>;

/// Allocates the per-view `Rg8Unorm` [`ShadowCoverage`] texture and bind group whenever the view
/// has shadow meshes to render (#5905), caching bind groups by `(texture_view, multisampled)`
/// (#6113).
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy render system takes its resources, caches, and queries as arguments"
)]
fn prepare_shadow_coverage(
    mut commands: Commands,
    mut texture_cache: ResMut<TextureCache>,
    mut cached_groups: CoverageBindGroups,
    composite_pipelines: Option<Res<CompositePipelines>>,
    pipeline_cache: Res<PipelineCache>,
    device: Res<RenderDevice>,
    coverage_phases: Res<ViewBinnedRenderPhases<ShadowCoverage3d>>,
    views: Query<(Entity, &ExtractedView, &ViewDepthStencilTexture), With<ShadowTarget>>,
) {
    let Some(composite_pipelines) = composite_pipelines else {
        return;
    };
    let mut seen_keys = HashSet::new();
    for (view_entity, extracted_view, depth) in &views {
        if coverage_phases
            .get(&extracted_view.retained_view_entity)
            .is_none_or(BinnedRenderPhase::is_empty)
        {
            commands.entity(view_entity).remove::<ShadowCoverage>();
            continue;
        }
        let depth_texture = depth.texture();
        let samples = depth_texture.sample_count();
        let texture = texture_cache.get(
            &device,
            TextureDescriptor {
                label: Some("shadow coverage"),
                size: depth_texture.size(),
                mip_level_count: 1,
                sample_count: samples,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rg8Unorm,
                usage: TextureUsages::RENDER_ATTACHMENT
                    | TextureUsages::TEXTURE_BINDING
                    | TextureUsages::COPY_SRC,
                view_formats: &[],
            },
        );
        let multisampled = samples > 1;
        let key = (texture.default_view.id(), multisampled);
        seen_keys.insert(key);
        let bind_group = cached_groups
            .entry(key)
            .or_insert_with(|| {
                let layout = if multisampled {
                    &composite_pipelines.multi_layout
                } else {
                    &composite_pipelines.single_layout
                };
                device.create_bind_group(
                    "shadow coverage",
                    &pipeline_cache.get_bind_group_layout(layout),
                    &BindGroupEntries::single(&texture.default_view),
                )
            })
            .clone();
        // None where the world's depth cannot be copied: the shadows then write into it.
        let world = composite_pipelines
            .depth
            .filter(|_| {
                depth_texture
                    .usage()
                    .contains(TextureUsages::TEXTURE_BINDING)
            })
            .map(|pipeline| {
                let group = device.create_bind_group(
                    "shadow depth",
                    &pipeline_cache.get_bind_group_layout(&composite_pipelines.single_layout),
                    &BindGroupEntries::single(&depth.attachment.texture.default_view),
                );
                (pipeline, group)
            });
        let copied = KEEPS_DEPTH
            && (world.is_some()
                || !cfg!(feature = "webgl")
                    && depth_texture.usage().contains(TextureUsages::COPY_SRC));
        let own_depth = copied.then(|| {
            texture_cache.get(
                &device,
                TextureDescriptor {
                    label: Some("shadow depth"),
                    size: depth_texture.size(),
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: TextureDimension::D2,
                    format: depth_texture.format(),
                    usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_DST,
                    view_formats: &[],
                },
            )
        });
        commands.entity(view_entity).insert(ShadowCoverage {
            texture,
            bind_group,
            depth: own_depth,
            world,
        });
    }
    cached_groups.retain(|key, _| seen_keys.contains(key));
}

/// Draws the world's depth, the one of `group`, into the shadows' own, `own` (`shadow_depth.wesl`);
/// none before the pipeline is made, so that no shadow is kept out.
fn draw_depth(
    ctx: &mut RenderContext,
    pipeline: Option<&RenderPipeline>,
    group: &BindGroup,
    own: &CachedTexture,
) {
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("shadow_depth"),
        color_attachments: &[],
        depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
            view: &own.default_view,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(0.0),
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    if let Some(pipeline) = pipeline {
        pass.set_render_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Renders every visible shadow mesh into the view's `Rg8Unorm` [`ShadowCoverage`] target
/// (`Max`-blended, depth-tested read-only against the world's opaque depth buffer), resolves or
/// copies dry coverage into [`FRINGE_COVERAGE`], and writes the nearest dry shadow's exact 32-bit
/// depth into [`FRINGE_DEPTH`] for `sprites.wesl`'s `Pass::Fringe` (#5905, #6198).
#[expect(
    clippy::type_complexity,
    reason = "a Bevy Core3d view query carries its extracted camera, view, depth, coverage, and filter"
)]
fn shadow_coverage_pass(
    world: &World,
    view: ViewQuery<
        (
            &ExtractedCamera,
            &ExtractedView,
            &ViewDepthStencilTexture,
            Option<&ShadowCoverage>,
            Option<&MainPassResolutionOverride>,
        ),
        With<ShadowTarget>,
    >,
    coverage_phases: Res<ViewBinnedRenderPhases<ShadowCoverage3d>>,
    depth_phases: Res<ViewBinnedRenderPhases<DryShadowDepth3d>>,
    (images, pipelines): (Res<RenderAssets<GpuImage>>, Res<PipelineCache>),
    mut had_fringe: Local<bool>,
    mut ctx: RenderContext,
) {
    let view_entity = view.entity();
    let (camera, extracted_view, depth, coverage, resolution_override) = view.into_inner();
    let target_size = depth.texture().size();
    let fringe_cov = images
        .get(&FRINGE_COVERAGE)
        .filter(|image| image.texture_descriptor.size == target_size);
    let fringe_depth = images
        .get(&FRINGE_DEPTH)
        .filter(|image| image.texture_descriptor.size == target_size);
    let coverage_phase = coverage_phases
        .get(&extracted_view.retained_view_entity)
        .filter(|phase| !phase.is_empty());
    let (Some(coverage_phase), Some(coverage)) = (coverage_phase, coverage) else {
        if *had_fringe && let Some(fringe_cov) = fringe_cov {
            let _clear = ctx.begin_tracked_render_pass(RenderPassDescriptor {
                label: Some("fringe_shadow_clear"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &fringe_cov.texture_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(LinearRgba::NONE.into()),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            *had_fringe = false;
        }
        return;
    };
    let samples = depth.texture().sample_count();
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let viewport =
        Viewport::from_viewport_and_override(camera.viewport.as_ref(), resolution_override);
    let mut depth_attachment = depth.get_attachment(StoreOp::Store);
    if let Some(own) = &coverage.depth {
        if let Some((pipeline, group)) = &coverage.world {
            draw_depth(
                &mut ctx,
                pipelines.get_render_pipeline(*pipeline),
                group,
                own,
            );
        } else {
            ctx.command_encoder().copy_texture_to_texture(
                depth.texture().as_image_copy(),
                own.texture.as_image_copy(),
                target_size,
            );
        }
        depth_attachment = RenderPassDepthStencilAttachment {
            view: &own.default_view,
            depth_ops: Some(Operations {
                load: LoadOp::Load,
                store: StoreOp::Discard,
            }),
            stencil_ops: None,
        };
    }
    {
        let mut render_pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("shadow_coverage_pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &coverage.texture.default_view,
                depth_slice: None,
                resolve_target: (samples > 1)
                    .then_some(fringe_cov.map(|image| &*image.texture_view))
                    .flatten(),
                ops: Operations {
                    load: LoadOp::Clear(LinearRgba::NONE.into()),
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(depth_attachment),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let span = diagnostics.pass_span(&mut render_pass, "shadow_coverage_pass");
        if let Some(viewport) = viewport.as_ref() {
            render_pass.set_camera_viewport(viewport);
        }
        if let Err(err) = coverage_phase.render(&mut render_pass, world, view_entity) {
            error!("Error encountered while rendering shadow coverage phase {err:?}");
        }
        span.end(&mut render_pass);
    }
    if samples == 1
        && let Some(fringe_cov) = fringe_cov
    {
        ctx.command_encoder().copy_texture_to_texture(
            coverage.texture.texture.as_image_copy(),
            fringe_cov.texture.as_image_copy(),
            target_size,
        );
    }
    if let Some(depth_phase) = depth_phases
        .get(&extracted_view.retained_view_entity)
        .filter(|phase| !phase.is_empty())
        && let Some(fringe_depth) = fringe_depth
    {
        let mut depth_pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("dry_shadow_depth_pass"),
            color_attachments: &[],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &fringe_depth.texture_view,
                depth_ops: Some(Operations {
                    load: LoadOp::Clear(0.0),
                    store: StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let span = diagnostics.pass_span(&mut depth_pass, "dry_shadow_depth_pass");
        if let Some(viewport) = viewport.as_ref() {
            depth_pass.set_camera_viewport(viewport);
        }
        if let Err(err) = depth_phase.render(&mut depth_pass, world, view_entity) {
            error!("Error encountered while rendering dry shadow depth phase {err:?}");
        }
        span.end(&mut depth_pass);
        *had_fringe = true;
    } else {
        // `shadow_coverage_pass` just cleared and resolved/copied dry coverage (red = 0).
        *had_fringe = false;
    }
}

/// The models' shadows.
pub struct ShadowsPlugin;

impl Plugin for ShadowsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shadows.wesl");
        embedded_asset!(app, "shadow_levels.wesl");
        embedded_asset!(app, "shadow_composite.wesl");
        embedded_asset!(app, "shadow_depth.wesl");
        app.add_plugins(MaterialPlugin::<ShadowMaterial>::default())
            .add_plugins(MaterialPlugin::<MaskMaterial>::default())
            .add_plugins(ExtractComponentPlugin::<MaskCamera>::default())
            .add_plugins(ExtractComponentPlugin::<ShadowTarget>::default())
            .add_plugins(ExtractResourcePlugin::<ShadowMask>::default())
            .add_plugins(ExtractResourcePlugin::<Shared>::default())
            .add_plugins(ExtractResourcePlugin::<CompositeEntities>::default())
            .add_plugins(
                BinnedRenderPhasePlugin::<ShadowCoverage3d, MeshPipeline>::new(
                    RenderDebugFlags::default(),
                ),
            )
            .add_plugins(
                BinnedRenderPhasePlugin::<DryShadowDepth3d, MeshPipeline>::new(
                    RenderDebugFlags::default(),
                ),
            )
            .init_resource::<Grounds>()
            .add_systems(Startup, setup)
            .add_systems(
                Update,
                // A caster's dried removal is read in the frame after it, held or not.
                (
                    attach_mask,
                    cast,
                    soak.in_set(crate::fixed_step::Builds),
                    ground,
                    detail,
                )
                    .chain()
                    .in_set(Step::Shadows),
            )
            .add_systems(PostUpdate, follow_mask.before(CameraUpdateSystems))
            .add_systems(PostUpdate, choose_level.after(CameraUpdateSystems))
            .add_systems(
                PostUpdate,
                bound
                    .after(VisibilitySystems::CalculateBounds)
                    .before(VisibilitySystems::CheckVisibility),
            );
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .init_resource::<LevelBindGroup>()
                .init_resource::<DrawFunctions<ShadowCoverage3d>>()
                .init_resource::<ViewBinnedRenderPhases<ShadowCoverage3d>>()
                .add_render_command::<ShadowCoverage3d, DrawMaterial>()
                .init_resource::<DrawFunctions<DryShadowDepth3d>>()
                .init_resource::<ViewBinnedRenderPhases<DryShadowDepth3d>>()
                .add_render_command::<DryShadowDepth3d, DrawMaterial>()
                .add_render_command::<Transparent3d, (SetItemPipeline, DrawShadowComposite)>()
                .add_systems(RenderStartup, (init_levels, init_composite))
                .add_systems(ExtractSchedule, extract_shadow_coverage_phases)
                .add_systems(
                    Render,
                    (
                        queue_shadow_coverage
                            .in_set(RenderSystems::QueueMeshes)
                            .after(queue_material_meshes),
                        (prepare_level, prepare_shadow_coverage)
                            .in_set(RenderSystems::PrepareBindGroups),
                    ),
                )
                .add_systems(
                    Core3d,
                    (
                        // The mask's camera draws into the mask at its upscaling, the last of its
                        // passes.
                        reduce.after(upscaling),
                        shadow_coverage_pass
                            .after(main_opaque_pass_3d)
                            .before(main_transparent_pass_3d)
                            .in_set(Core3dSystems::MainPass),
                    ),
                );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::iso;
    use crate::statics::tests::shader_constant;

    const SHADER: &str = include_str!("shadows.wesl");

    #[test]
    fn a_held_model_casts_with_its_holder() {
        let mut app = App::new();
        app.insert_resource(Shared {
            dry: Handle::default(),
            wet: Handle::default(),
            mask: Handle::default(),
        })
        .add_systems(Update, cast);
        // A caster, the sword it holds and a model that casts nothing, each with a mesh.
        let world = app.world_mut();
        let hero = world.spawn((Casts, Ordered::default())).id();
        let sword = world.spawn(OrderedWith(hero)).id();
        let barrel = world.spawn(Ordered::default()).id();
        let mesh = |world: &mut World, root| {
            world
                .spawn((
                    Mesh3d::default(),
                    MeshMaterial3d::<ModelMaterial>::default(),
                    MeshTag::new(0),
                    Transform::default(),
                    ChildOf(root),
                ))
                .id()
        };
        for root in [hero, sword, barrel] {
            mesh(world, root);
        }
        app.update();
        let world = app.world_mut();
        // A flattened copy beside the hero's body and its sword (#2610), none beside the barrel.
        let mut copies = world.query_filtered::<&ChildOf, With<Shadow>>();
        let mut parents: Vec<Entity> = copies.iter(world).map(ChildOf::parent).collect();
        parents.sort();
        let mut wanted = vec![hero, sword];
        wanted.sort();
        assert_eq!(parents, wanted);
        // And a copy into the mask beside each, in the mask's layer alone (#2624).
        let mask = RenderLayers::layer(MASK_LAYER);
        let mut masks = world.query_filtered::<(&ChildOf, &RenderLayers), With<MaskCopy>>();
        let mut parents: Vec<Entity> = masks
            .iter(world)
            .map(|(parent, layers)| {
                assert_eq!(*layers, mask);
                parent.parent()
            })
            .collect();
        parents.sort();
        assert_eq!(parents, wanted);
    }

    /// The highest detail draws the soft edges and pays for the mask's camera; the medium draws
    /// the original's sharp shadows with the camera off and its copies hidden; the lowest none
    /// (#2628).
    #[test]
    fn the_detail_chooses_the_shadows_edges() {
        let mut app = App::new();
        let mut materials = Assets::<ShadowMaterial>::default();
        let material = |wet: bool| ShadowMaterial {
            anchors: Handle::default(),
            grounds: Handle::default(),
            floors: Handle::default(),
            mask: Handle::default(),
            level: Handle::default(),
            soft: Vec4::new(1.0, 0.0, if wet { 1.0 } else { 0.0 }, 0.0),
        };
        let (dry, wet) = (
            materials.add(material(false)),
            materials.add(material(true)),
        );
        app.insert_resource(materials)
            .insert_resource(Shared {
                dry: dry.clone(),
                wet,
                mask: Handle::default(),
            })
            .add_systems(Update, detail);
        let world = app.world_mut();
        let camera = world.spawn((MaskCamera, Camera::default())).id();
        let shadow = world.spawn((Shadow, Visibility::Inherited)).id();
        let copy = world.spawn((MaskCopy, Visibility::Inherited)).id();
        for (level, active, shadow_shown, soft) in [
            (1, false, Visibility::Inherited, 0.0),
            (2, true, Visibility::Inherited, 1.0),
            (0, false, Visibility::Hidden, 0.0),
        ] {
            let mut settings = crate::settings::Settings::default();
            settings.graphics.detail = level;
            app.insert_resource(settings);
            app.update();
            let world = app.world();
            assert_eq!(
                world.get::<Camera>(camera).unwrap().is_active,
                active,
                "{level}"
            );
            assert_eq!(
                world.get::<Visibility>(shadow),
                Some(&shadow_shown),
                "{level}"
            );
            let copy_shown = if active {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            assert_eq!(world.get::<Visibility>(copy), Some(&copy_shown), "{level}");
            let soft_now = world
                .resource::<Assets<ShadowMaterial>>()
                .get(&dry)
                .unwrap()
                .soft
                .x;
            assert_eq!(soft_now, soft, "{level}");
        }
    }

    /// The world's camera, and it alone, takes the mask's camera as a child, out of the world
    /// cameras' queries and drawing the mask's layer (#2624).
    #[test]
    fn the_world_camera_takes_the_masks_camera() {
        let mut app = App::new();
        app.insert_resource(ShadowMask {
            image: Handle::default(),
            level_image: Handle::default(),
            level: 0,
        })
        .add_systems(Update, attach_mask);
        let world = app.world_mut();
        let eye = world.spawn(Camera3d::default()).id();
        world.spawn((Camera3d::default(), iso::Untinted));
        world.spawn((Camera3d::default(), iso::Apart));
        app.update();
        app.update();
        let world = app.world_mut();
        let mut masks = world
            .query_filtered::<(&ChildOf, &RenderLayers), (With<MaskCamera>, With<iso::Apart>)>();
        let found: Vec<(Entity, RenderLayers)> = masks
            .iter(world)
            .map(|(parent, layers)| (parent.parent(), layers.clone()))
            .collect();
        assert_eq!(found, vec![(eye, RenderLayers::layer(MASK_LAYER))]);
        assert!(world.get::<ShadowTarget>(eye).is_some());
    }

    /// The blur reads the mask's own pixels where its samples lie a pixel or so apart, and a level
    /// whose blocks are as wide as they lie apart at closer zooms on larger screens (#2739).
    #[test]
    fn the_blur_reads_the_level_of_its_samples() {
        assert_eq!(shader_constant(SHADER, "SOFTNESS"), SOFTNESS);
        // The world's pixels a unit on a screen `height` pixels high at `zoom`.
        let per_unit =
            |height: f32, zoom: f32| iso::PIXELS_PER_UNIT * height / iso::SCREEN_HEIGHT / zoom;
        let step = |per_unit: f32| (0.5 * SOFTNESS * per_unit).max(1.0);
        // 1,920 × 1,080 at zoom 1 and further: the mask's own pixels, as before.
        for zoom in [1.0, 1.5, 2.0] {
            assert_eq!(level_for(per_unit(1080.0, zoom)), 0, "{zoom}");
        }
        // Closer, and on larger screens: the lowest level whose blocks are as wide as the samples
        // lie apart, a block apart then.
        for (height, zoom, level) in [
            (1080.0, 0.5, 2),
            (2160.0, 1.0, 2),
            (2160.0, 0.5, 3),
            (1440.0, 0.75, 1),
            (4320.0, 0.5, 4),
        ] {
            let per_unit = per_unit(height, zoom);
            assert_eq!(level_for(per_unit), level, "{height} at {zoom}");
            let block = f32::from(1_u16 << level);
            assert!(block >= step(per_unit) && block < 2.0 * step(per_unit));
        }
        assert_eq!(level_for(1e6), LEVELS);
        assert_eq!(level_size(UVec2::new(3840, 2160), 3), UVec2::new(480, 270));
        assert_eq!(level_size(UVec2::new(1001, 7), 2), UVec2::new(251, 2));
        assert_eq!(level_size(UVec2::new(1920, 1080), 0), UVec2::ONE);
    }

    #[test]
    fn a_shadows_vertices_reach_past_its_blurred_edge() {
        // The blur reaches two spreads beyond the silhouette; the vertices move out of it on the
        // screen, in spreads (#2630).
        assert!(shader_constant(SHADER, "REACH") >= 2.0);
    }

    #[test]
    fn a_shadows_bounds_hold_it() {
        assert_eq!(LEAN.x, shader_constant(SHADER, "LEAN_X"));
        assert_eq!(LEAN.y, shader_constant(SHADER, "LEAN_Z"));
        let bounds = Aabb::from_min_max(Vec3::new(-10.0, 0.0, -5.0), Vec3::new(10.0, 80.0, 5.0));
        let mesh = Affine3A::from_rotation_translation(
            Quat::from_rotation_y(0.7),
            Vec3::new(500.0, 40.0, -300.0),
        );
        let copy = Affine3A::from_scale_rotation_translation(
            Vec3::splat(2.0),
            Quat::from_rotation_x(0.3),
            Vec3::new(480.0, 10.0, -310.0),
        );
        let shadow = flattened(&bounds, &mesh, 30.0, &copy);
        // Each corner's shadow, and the edge about it, lies in the box of the copy's space.
        for corner in [Vec3::new(-10.0, 0.0, 5.0), Vec3::new(10.0, 80.0, -5.0)] {
            let at = mesh.transform_point3(corner);
            let foot = Vec3::new(
                at.x + LEAN.x * (at.y - 30.0) + EDGE * 0.9,
                30.0,
                at.z + LEAN.y * (at.y - 30.0) - EDGE * 0.9,
            );
            let local = copy.inverse().transform_point3a(foot.into());
            let out = (local - shadow.center).abs() - shadow.half_extents;
            assert!(out.max_element() < 1e-3, "{corner}: {out}");
        }
        // And it is no wider than the shadow asks: the model's height leans it some 54 units.
        assert!(shadow.half_extents.max_element() < 60.0, "{shadow:?}");
    }

    #[test]
    fn a_shadow_leans_as_the_originals() {
        // The original's frame of the models (`0x6284E0`): x right on the screen, y toward the
        // viewer along the ground, z up; the camera looks down at atan(1/2) from 1,200 units
        // back and 600 up, and `ortho(±267, ±200)` puts 1,024 pixels across 534 units and 768 up
        // 400. Its shadow takes a point `h` above the plane to `(x + h/2, y − h/2)` on it
        // (`0x406FF0`): on the screen, from the point's foot, right and up by these pixels a
        // unit of the model's height.
        let right = 1024.0 / 534.0 * 0.5;
        let up = 768.0 / 400.0 * 0.5 / 5.0_f32.sqrt();
        // The game's ground moved by the shader's lean per unit of height, a model's unit being
        // `iso::MODEL_SCALE` of the game's, on the screen at zoom 1.
        let lean = Vec3::new(
            shader_constant(SHADER, "LEAN_X"),
            0.0,
            shader_constant(SHADER, "LEAN_Z"),
        ) * iso::MODEL_SCALE;
        let on_screen =
            Vec2::new(lean.dot(iso::right()), lean.dot(iso::up())) * iso::PIXELS_PER_UNIT;
        assert!(
            (on_screen - Vec2::new(right, up)).length() < 1e-4,
            "{on_screen}"
        );
    }

    #[test]
    fn a_shadow_is_as_dark_as_its_texture() {
        // `WEATHER_RAIN01.TGA`, black at alpha 170 in all its 16 × 16 texels, under vertices of
        // opaque black (`0xFF000000`).
        let darkness = shader_constant(include_str!("shadow_composite.wesl"), "DARKNESS");
        assert!((darkness - 170.0 / 255.0).abs() < 1e-7);
        assert_eq!(
            shader_constant(include_str!("sprites.wesl"), "SHADOW_DARKNESS"),
            darkness
        );
    }

    #[test]
    fn ensure_fringe_images_installs_placeholders_without_overwriting() {
        let mut images = Assets::<Image>::default();
        ensure_fringe_images(&mut images);
        let cov = images.get(&FRINGE_COVERAGE).unwrap();
        assert_eq!(cov.texture_descriptor.format, TextureFormat::Rg8Unorm);
        assert_eq!(cov.texture_descriptor.size.width, 1);
        let depth = images.get(&FRINGE_DEPTH).unwrap();
        assert_eq!(depth.texture_descriptor.format, TextureFormat::Depth32Float);
        assert_eq!(depth.texture_descriptor.size.width, 1);

        // Resized images are preserved if `ensure_fringe_images` runs afterwards.
        images
            .insert(&FRINGE_COVERAGE, fringe_coverage_image(UVec2::new(64, 32)))
            .unwrap();
        images
            .insert(&FRINGE_DEPTH, fringe_depth_image(UVec2::new(64, 32)))
            .unwrap();
        ensure_fringe_images(&mut images);
        assert_eq!(
            images
                .get(&FRINGE_COVERAGE)
                .unwrap()
                .texture_descriptor
                .size
                .width,
            64
        );
        assert_eq!(
            images
                .get(&FRINGE_DEPTH)
                .unwrap()
                .texture_descriptor
                .size
                .height,
            32
        );
    }

    #[test]
    fn equal_depth_shadows_count_in_each_others_mask() {
        // Mounted rider and horse share one plane depth and must merge smoothly in `counts`
        // (#5905).
        assert!(SHADER.contains("theirs >= ours"));
        assert!(!SHADER.contains("theirs > ours"));
    }

    #[test]
    fn a_shadow_keeps_the_models_squeeze() {
        assert_eq!(
            shader_constant(SHADER, "SQUEEZE"),
            shader_constant(include_str!("models.wesl"), "SQUEEZE")
        );
        assert_eq!(
            shader_constant(SHADER, "ON_FLOOR_SQUEEZE"),
            shader_constant(include_str!("models.wesl"), "ON_FLOOR_SQUEEZE")
        );
    }

    #[test]
    fn plane_depth_on_upper_floor_clamps_in_front_of_floor_and_behind_model() {
        // docs/re/drawing.md, "The models' shadows" (`0x406FF0`, `0x44B230`): `shadows.wesl`'s
        // `plane_depth` applies `models.wesl`'s `on_floor` clamp for `storey.w > 0.5` so shadows
        // on upper storeys stay strictly in front of (`>`) the floor's opaque depth and behind
        // (`<`) the model's soles.
        assert!(SHADER.contains("if storey.w > 0.5"));
        assert!(SHADER.contains("on_floor(world, storey, own - BEHIND)"));

        use bevy::camera::CameraProjection;

        let back = -iso::forward();
        let right = iso::right();
        let floor_height = iso::height(80.0);
        let floor_behind = 37.0_f32;
        let raise = 0.5_f32;
        // `statics::Floor::under` encodes `(floor_height, floor_behind - raise, 0.0, 1.0)`.
        let storey = Vec4::new(floor_height, floor_behind - raise, 0.0, 1.0);
        // Caster standing near the back edge of an upper floor so its cell's raw anchor depth
        // lies behind the floor's opaque plane at the shadow pixel.
        let world = iso::ground(10.0, 10.0) + Vec3::Y * floor_height;
        let anchor = Vec4::new(world.x - 40.0, floor_height, world.z - 40.0, 32.0);
        let looked = world;
        let cam_pos = looked + back * iso::DISTANCE;
        let mut proj = OrthographicProjection {
            far: iso::DISTANCE * 2.0,
            ..OrthographicProjection::default_3d()
        };
        proj.update(1024.0, 768.0);
        let clip_from_view = proj.get_clip_from_view();
        let per_unit = clip_from_view.z_axis.z;
        let looked_at = clip_from_view.w_axis.z - iso::DISTANCE * per_unit;
        let order_depth = |a: Vec4, offset: f32| {
            let rel = a.truncate() - (cam_pos - back * iso::DISTANCE);
            let nearer = rel.dot(back) + 0.002 * rel.dot(right) + 0.0045 * a.w + offset;
            looked_at + nearer * per_unit
        };
        // Floor opaque depth at `world` (its ground point shifted back by `floor_behind`).
        let plane_pt = world + back * ((storey.x - world.y) / back.y);
        let floor_opaque = order_depth(
            (Vec3::new(plane_pt.x, 0.0, plane_pt.z) - back * floor_behind).extend(0.0),
            0.0,
        );
        let own = (world - anchor.truncate()).dot(back);
        let under = Vec3::new(plane_pt.x, 0.0, plane_pt.z) - back * storey.y;
        let raw_shadow = order_depth(
            Vec4::new(anchor.x, 0.0, anchor.z, anchor.w),
            0.01 * (own - 1.0),
        );
        let clamped_shadow = raw_shadow.max(order_depth(under.extend(0.0), 0.002 * (own - 1.0)));
        let model_sole = order_depth(Vec4::new(anchor.x, 0.0, anchor.z, anchor.w), 0.01 * own)
            .max(order_depth(under.extend(0.0), 0.002 * own));

        assert!(
            raw_shadow < floor_opaque,
            "test setup must exercise the unclamped failure case ({raw_shadow} vs {floor_opaque})"
        );
        assert!(
            clamped_shadow > floor_opaque,
            "clamped shadow ({clamped_shadow}) must stay strictly in front of floor ({floor_opaque})"
        );
        assert!(
            clamped_shadow < model_sole,
            "clamped shadow ({clamped_shadow}) must stay behind model sole ({model_sole})"
        );
    }

    #[test]
    fn grounds_buffer_rounds_up_to_power_of_two_slots() {
        let min_bytes = u64::try_from(MIN_GROUND_SLOTS * size_of::<[f32; 4]>()).unwrap();
        assert_eq!(grounds_buffer(vec![[0.0; 4]]).buffer_size(), min_bytes);
        assert_eq!(
            grounds_buffer(vec![[0.0; 4]; MIN_GROUND_SLOTS]).buffer_size(),
            min_bytes
        );
        assert_eq!(
            grounds_buffer(vec![[0.0; 4]; MIN_GROUND_SLOTS + 1]).buffer_size(),
            min_bytes * 2
        );
    }

    #[test]
    fn cast_skips_no_shadow_overlay_meshes() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<ShaderBuffer>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<ModelMaterial>()
            .init_asset::<ShadowMaterial>()
            .init_asset::<MaskMaterial>()
            .init_resource::<Anchors>()
            .init_resource::<Grounds>()
            .insert_resource(Shared {
                dry: Handle::default(),
                wet: Handle::default(),
                mask: Handle::default(),
            })
            .add_systems(Update, cast);

        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Mesh::new(
                bevy::mesh::PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            ));
        let anchors = app.world().resource::<Anchors>();
        let mat = crate::models::in_order(
            StandardMaterial::default(),
            anchors,
            crate::models::Pass::Tested,
        );
        let mat = app
            .world_mut()
            .resource_mut::<Assets<ModelMaterial>>()
            .add(mat);

        let root = app.world_mut().spawn((Casts, Ordered::default())).id();
        let part = app
            .world_mut()
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat.clone()),
                MeshTag::new(0),
                Transform::default(),
                ChildOf(root),
            ))
            .id();
        let overlay = app
            .world_mut()
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(mat),
                MeshTag::new(0),
                Transform::default(),
                ChildOf(part),
                NoShadow,
            ))
            .id();

        app.update();
        let shadows = app
            .world_mut()
            .query_filtered::<Entity, With<Shadow>>()
            .iter(app.world())
            .count();
        let masks = app
            .world_mut()
            .query_filtered::<Entity, With<MaskCopy>>()
            .iter(app.world())
            .count();
        assert_eq!(shadows, 1, "only the base mesh casts a shadow");
        assert_eq!(masks, 1, "only the base mesh casts a mask copy");

        app.world_mut().entity_mut(overlay).despawn();
        app.update();
        let children = app.world().get::<Children>(part);
        assert!(
            children.is_none_or(|c| c.is_empty()),
            "despawning overlay must leave no orphaned shadow or mask entities on base mesh"
        );
    }

    #[test]
    fn at_every_detail_keeps_shadow_visible_at_detail_0_without_showing_mask_or_plain_casters() {
        // docs/re/drawing.md, "The models' shadows" & docs/re/effects.md, "The effects' models'
        // shadows": `AtEveryDetail` propagates onto `Shadow` (not `MaskCopy`) so its shadow stays
        // inherited-visible at `detail = 0` while `MaskCopy` and plain casters hide.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<ShaderBuffer>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<ModelMaterial>()
            .init_asset::<ShadowMaterial>()
            .init_asset::<MaskMaterial>()
            .init_resource::<Anchors>()
            .init_resource::<Grounds>()
            .insert_resource(crate::settings::Settings {
                graphics: crate::settings::Graphics {
                    detail: 0,
                    ..default()
                },
                ..default()
            })
            .insert_resource(Shared {
                dry: Handle::default(),
                wet: Handle::default(),
                mask: Handle::default(),
            })
            .add_systems(Update, (cast, detail).chain());

        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Mesh::new(
                bevy::mesh::PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            ));
        let mat = app
            .world_mut()
            .resource_scope(|world, anchors: Mut<Anchors>| {
                let mat = crate::models::in_order(
                    StandardMaterial::default(),
                    &anchors,
                    crate::models::Pass::Tested,
                );
                world.resource_mut::<Assets<ModelMaterial>>().add(mat)
            });

        let always_root = app
            .world_mut()
            .spawn((Casts, Ordered::default(), AtEveryDetail))
            .id();
        let always_part = app
            .world_mut()
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat.clone()),
                MeshTag::new(0),
                Transform::default(),
                ChildOf(always_root),
            ))
            .id();
        let plain_root = app.world_mut().spawn((Casts, Ordered::default())).id();
        let plain_part = app
            .world_mut()
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(mat),
                MeshTag::new(0),
                Transform::default(),
                ChildOf(plain_root),
            ))
            .id();

        app.update();
        // Run a second frame so `detail` observes the `Shadow` and `MaskCopy` entities spawned
        // during `cast`'s command flush on frame 1.
        app.update();

        let mut shadows_q = app.world_mut().query_filtered::<(
            &ChildOf,
            &Visibility,
            Has<AtEveryDetail>,
            Has<MaskCopy>,
        ), Or<(With<Shadow>, With<MaskCopy>)>>();
        let mut always_shadow = None;
        let mut always_mask = None;
        let mut plain_shadow = None;
        let mut plain_mask = None;
        for (parent, vis, has_always, is_mask) in shadows_q.iter(app.world()) {
            match (parent.parent() == always_root, is_mask) {
                (true, false) => always_shadow = Some((*vis, has_always)),
                (true, true) => always_mask = Some((*vis, has_always)),
                (false, false) => plain_shadow = Some((*vis, has_always)),
                (false, true) => plain_mask = Some((*vis, has_always)),
            }
        }
        let _ = (always_part, plain_part);
        assert_eq!(always_shadow, Some((Visibility::Inherited, true)));
        assert_eq!(always_mask, Some((Visibility::Hidden, false)));
        assert_eq!(plain_shadow, Some((Visibility::Hidden, false)));
        assert_eq!(plain_mask, Some((Visibility::Hidden, false)));
    }
}
