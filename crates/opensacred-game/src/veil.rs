//! The veil over the effects that the night leaves untinted (#3851; docs/decisions/drawing.md,
//! "Effects dimmed by the faded sprites before them"): the original blends each sprite drawn
//! after an effect over it by its alpha, so that a faded crown or roof before a spell lets it
//! through dimmed by its own fade (docs/re/drawing.md, "Depth", "The models"). The game draws
//! those effects by a camera of their own after the world and its night (`iso::Untinted`), tested
//! against the depth that the sprites' opaque texels alone write, so that a faded texel neither
//! hid nor dimmed them: an effect behind a fading wall showed whole inside the fade's zone and was
//! cut at its edge. A camera of the veil ([`VeilCamera`]), a child of the world's, draws before
//! it the fading sprites' texels that a point fades and the second pass draws translucent
//! (`statics::Pass::Veil`, `sprites.wesl`'s `fragment_veil`) into [`VEIL`]: at each texel the
//! nearest such texel's place toward the camera (`veil.wesl`) and the product of what each lets
//! through, `1 − alpha`. What the untinted camera draws blended, the particles of
//! [`fx::Effect`](crate::fx::Effect) and the models' passes of
//! [`ModelMaterial`](crate::models::ModelMaterial) (#3856), where it lies behind that place, a
//! second untinted camera ([`Behind`], #4080) draws whole before the other, and the frame's copy
//! kept before it is laid back over the frame by the share that the faded texels do not let
//! through, so that the effects' sum is held at the frame's whole before the sprites lie over it
//! by their alpha, as in the original (`standard.wesl`'s `VEIL_SPLIT`, `veil_back.wesl`,
//! [`veiled`]); the lamps' glows, which the world camera draws after every sprite, take that
//! product of their colour where they lie behind that place
//! ([`Veiled`](crate::blended::Veiled), `VEILED`, #3889).

use std::collections::{HashMap, HashSet};

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{CameraUpdateSystems, ClearColorConfig, RenderTarget, ScalingMode};
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::core_3d::{main_opaque_pass_3d, main_transparent_pass_3d};
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::pbr::MeshPipelineKey;
use bevy::prelude::*;
use bevy::render::camera::MipBias;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::binding_types::texture_2d;
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, BlendComponent,
    BlendFactor, BlendOperation, BlendState, CachedRenderPipelineId, ColorTargetState, ColorWrites,
    Extent3d, FragmentState, LoadOp, Operations, PipelineCache, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipelineDescriptor, ShaderStages, StoreOp, TextureDescriptor,
    TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureViewId, VertexState,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::texture::{CachedTexture, GpuImage, TextureCache};
use bevy::render::view::ViewTarget;
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use bevy::shader::Shader;

use crate::fixed_step::LoadTracked as _;
use crate::iso;

/// The render layer of the veil, which [`VeilCamera`] alone draws.
pub const VEIL_LAYER: usize = 23;

/// The veil's image, of a fixed size whatever the window's, which every effect's material holds
/// (`fx::Particles`) and the effects read by their share of the screen: never replaced, so that
/// no material has to be given it again.
pub const VEIL: Handle<Image> = bevy::asset::uuid_handle!("6b1f3c9e-58a4-4d2b-9e7a-3c41f0d2a7b5");

/// The veil's size in texels: a texel over two pixels at 3,840 × 2,160, where the fade's alpha
/// changes over tens of them.
const SIZE: UVec2 = UVec2::new(1920, 1080);

/// The place toward the camera, in world units from the point it looks at, of a texel that no
/// faded sprite covers: further than anything drawn, a half float's power of two (`0xF800`).
const NOTHING: f32 = -32768.0;

// Further than the far end of the camera's depth, half its range from the point it looks at.
const _: () = assert!(NOTHING < -iso::DISTANCE);

/// The half floats of a texel of the veil that no faded sprite covers: [`NOTHING`] in each of its
/// colours and all let through in its alpha (`0x3C00`, 1).
const CLEAR_TEXEL: [u16; 4] = [0xF800, 0xF800, 0xF800, 0x3C00];

/// Whether a material's pipeline of `key` reads the veil (`standard.wesl`'s `VEILED`): the
/// untinted camera's, the one with no depth prepass, and blended, as only a blended texel lets a
/// faded sprite before it through; an opaque one is drawn whole. The cameras of pictures of their
/// own (`iso::Apart`) have none either: the veil is clear outside the game, where alone they draw
/// such materials (the figures of the choice of the hero).
pub fn veiled(key: MeshPipelineKey) -> bool {
    let blend = key.intersection(MeshPipelineKey::BLEND_RESERVED_BITS);
    !key.contains(MeshPipelineKey::DEPTH_PREPASS)
        && [
            MeshPipelineKey::BLEND_PREMULTIPLIED_ALPHA,
            MeshPipelineKey::BLEND_MULTIPLY,
            MeshPipelineKey::BLEND_ALPHA,
        ]
        .contains(&blend)
}

/// The camera of the veil: a child of the world's, drawing the layer [`VEIL_LAYER`] into [`VEIL`]
/// before it, over the world camera's area of the world.
#[derive(Component)]
pub struct VeilCamera;

/// The untinted camera of what lies behind the veil (#4080): a second of the world camera's
/// untinted cameras (`iso::Untinted`), drawing before the other, while a sprite fades, the blended
/// fragments of its layer that lie behind the veil's nearest faded texel, whole, and those alone
/// (`standard.wesl`'s `VEIL_SPLIT`), which the other leaves out. The frame's copy kept before it
/// draws ([`keep`]) is laid back over the frame after it ([`lay_back`]) by the share that the
/// faded sprites do not let through: so the effects behind a faded sprite add up in the frame
/// first, their sum held at its whole, and the sprite lies over the sum by its alpha, as the
/// original draws it after them (docs/re/drawing.md, "The effects under a faded tree"), where
/// each effect dimmed on its own added its share past the frame's whole and filled the faded
/// texels white. Its view's mark is its mip bias, −0 (`veil.wesl`'s `draws_behind`), which Bevy's
/// sampling takes as the other cameras' 0.
#[derive(Component, Clone, Copy, Default, ExtractComponent)]
#[extract_app(RenderApp)]
pub struct Behind;

/// The order of the [`Behind`] camera: after the world's and before the other untinted one.
const BEHIND_ORDER: isize = 1;

const _: () = assert!(0 < BEHIND_ORDER && BEHIND_ORDER < iso::UNTINTED_ORDER);

/// The veil's image, every texel clear ([`CLEAR_TEXEL`]), for the effects drawn before its
/// camera's first frame.
fn image() -> Image {
    let texels = usize::try_from(SIZE.x * SIZE.y).unwrap_or(0);
    let data: Vec<u8> = CLEAR_TEXEL
        .iter()
        .flat_map(|half| half.to_le_bytes())
        .collect::<Vec<u8>>()
        .repeat(texels);
    let mut image = Image::new(
        Extent3d {
            width: SIZE.x,
            height: SIZE.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    image
}

/// Puts the veil's image at [`VEIL`].
fn setup(mut images: ResMut<Assets<Image>>) {
    if let Err(error) = images.insert(&VEIL, image()) {
        warn!("veil: its image: {error}");
    }
}

/// Gives the world's camera, as it comes, the [`VeilCamera`] and the [`Behind`] one as children.
fn attach(mut commands: Commands, cameras: Query<Entity, iso::Eye<Added<Camera3d>>>) {
    for camera in &cameras {
        let behind = commands
            .spawn(iso::untinted())
            .insert((
                Behind,
                Camera {
                    order: BEHIND_ORDER,
                    clear_color: ClearColorConfig::None,
                    is_active: false,
                    // The untinted camera, which draws after it, lays their frame onto the window.
                    output_mode: bevy::camera::CameraOutputMode::Skip,
                    ..default()
                },
                MipBias(-0.0),
            ))
            .id();
        commands.entity(camera).add_child(behind);
        commands.entity(camera).with_child((
            VeilCamera,
            Camera3d::default(),
            Camera {
                order: -2,
                clear_color: ClearColorConfig::Custom(Color::linear_rgba(
                    NOTHING, NOTHING, NOTHING, 1.0,
                )),
                ..default()
            },
            RenderTarget::from(VEIL),
            Msaa::Off,
            Tonemapping::None,
            DebandDither::Disabled,
            // It draws no light: one cluster for the lights it does not use.
            bevy::light::cluster::ClusterConfig::Single,
            RenderLayers::layer(VEIL_LAYER),
            // Out of the world's cameras' queries (`iso::Eye`), its projection kept by `follow`.
            iso::Apart,
        ));
    }
}

/// Keeps the [`VeilCamera`] at its world camera's area of the world, which its image of a fixed
/// size takes whatever the window's shape: the world camera's projection at its zoom, its area
/// without the zoom taken whole ([`ScalingMode::Fixed`]); that area, the window's shape's, is the
/// last frame's, as the world camera's is made after this.
fn follow(
    eyes: Query<&Projection, iso::Eye<Without<VeilCamera>>>,
    mut cameras: Query<(&ChildOf, &mut Projection), With<VeilCamera>>,
) {
    for (parent, mut projection) in &mut cameras {
        let Ok(Projection::Orthographic(eye)) = eyes.get(parent.parent()) else {
            continue;
        };
        let scale = eye.scale.max(f32::EPSILON);
        let width = eye.area.width() / scale;
        let height = eye.area.height() / scale;
        let same = matches!(
            &*projection,
            Projection::Orthographic(current)
                if current.near == eye.near
                    && current.far == eye.far
                    && current.viewport_origin == eye.viewport_origin
                    && matches!(
                        current.scaling_mode,
                        ScalingMode::Fixed { width: w, height: h } if w == width && h == height
                    )
                    && current.scale == eye.scale
                    && current.area == eye.area
        );
        if !same {
            *projection = Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed { width, height },
                ..eye.clone()
            });
        }
    }
}

/// Draws the veil while some sprite fades about a point (`statics::Fade::fades`), and one frame
/// after, which clears it: some half a millisecond a frame where nothing fades.
fn activate(
    fade: Res<crate::statics::Fade>,
    mut cameras: Query<&mut Camera, With<VeilCamera>>,
    mut faded: Local<bool>,
) {
    let fades = fade.fades();
    if fades != *faded {
        debug!("veil: {}", if fades { "drawn" } else { "cleared" });
    }
    let active = fades || *faded;
    for mut camera in &mut cameras {
        if camera.is_active != active {
            camera.is_active = active;
        }
    }
    *faded = fades;
}

/// Draws each [`Behind`] camera while the veil and its untinted sibling draw: the veil holding a
/// fade or its clearing, which the other untinted camera's fragments behind it leave out.
#[expect(
    clippy::type_complexity,
    reason = "a Bevy system's queries carry their components"
)]
fn behind(
    veils: Query<(&ChildOf, &Camera), (With<VeilCamera>, Without<Behind>)>,
    untinted: Query<(&ChildOf, &Camera), (With<iso::Untinted>, Without<Behind>)>,
    mut cameras: Query<(&ChildOf, &mut Camera), With<Behind>>,
) {
    for (parent, mut camera) in &mut cameras {
        let world = parent.parent();
        let draws = |(of, camera): (&ChildOf, &Camera)| of.parent() == world && camera.is_active;
        let draws = veils.iter().any(draws) && untinted.iter().any(draws);
        if camera.is_active != draws {
            camera.is_active = draws;
        }
    }
}

/// The shader of [`lay_back`], embedded in the binary.
const LAY_BACK: &str = "embedded://opensacred_game/veil_back.wesl";

/// The pass that lays the frame's copy back ([`lay_back`]), in the render world: its bind
/// group's layout, the kept frame's and the veil's, its stages, its pipelines by the frame's
/// format, and its cached bind groups by `(frame_view, veil_view)` (#6113).
#[derive(Resource)]
struct LayBack {
    layout: BindGroupLayoutDescriptor,
    vertex: VertexState,
    shader: Handle<Shader>,
    pipelines: HashMap<TextureFormat, CachedRenderPipelineId>,
    groups: HashMap<(TextureViewId, TextureViewId), BindGroup>,
}

/// Makes [`LayBack`].
fn init(mut commands: Commands, assets: Res<AssetServer>, fullscreen: Res<FullscreenShader>) {
    let layout = BindGroupLayoutDescriptor::new(
        "veil_back",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: false }),
                texture_2d(TextureSampleType::Float { filterable: false }),
            ),
        ),
    );
    commands.insert_resource(LayBack {
        layout,
        vertex: fullscreen.to_vertex_state(),
        shader: assets.load_tracked(LAY_BACK),
        pipelines: HashMap::new(),
        groups: HashMap::new(),
    });
}

/// The pipeline of [`lay_back`] for a frame of `format`: the kept frame by the share that the
/// faded sprites do not let through, its alpha, over the frame by what they do, the frame's alpha
/// kept.
fn lay_back_pipeline(lay: &LayBack, format: TextureFormat) -> RenderPipelineDescriptor {
    RenderPipelineDescriptor {
        label: Some("veil_back".into()),
        layout: vec![lay.layout.clone()],
        vertex: lay.vertex.clone(),
        fragment: Some(FragmentState {
            shader: lay.shader.clone(),
            targets: vec![Some(ColorTargetState {
                format,
                blend: Some(BlendState {
                    color: BlendComponent {
                        src_factor: BlendFactor::SrcAlpha,
                        dst_factor: BlendFactor::OneMinusSrcAlpha,
                        operation: BlendOperation::Add,
                    },
                    alpha: BlendComponent {
                        src_factor: BlendFactor::Zero,
                        dst_factor: BlendFactor::One,
                        operation: BlendOperation::Add,
                    },
                }),
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    }
}

/// A [`Behind`] view's copy of its frame, and its laying back's pipeline and bind group, in the
/// render world.
#[derive(Component)]
struct Kept {
    frame: CachedTexture,
    pipeline: CachedRenderPipelineId,
    group: BindGroup,
}

/// Queues the pipeline of [`lay_back`] for every view's frame's format, so that it is made by the
/// first fade, and gives each [`Behind`] view its [`Kept`] copy of its frame and bind group.
fn prepare(
    mut commands: Commands,
    mut lay: ResMut<LayBack>,
    mut cache: ResMut<TextureCache>,
    (device, pipelines, images): (
        Res<RenderDevice>,
        Res<PipelineCache>,
        Res<RenderAssets<GpuImage>>,
    ),
    views: Query<(Entity, &ViewTarget, Has<Behind>)>,
) {
    let mut used_groups = HashSet::new();
    for (view, target, behind) in &views {
        let format = target.main_texture_format();
        let pipeline = match lay.pipelines.get(&format) {
            Some(&pipeline) => pipeline,
            None => {
                let pipeline = pipelines.queue_render_pipeline(lay_back_pipeline(&lay, format));
                lay.pipelines.insert(format, pipeline);
                pipeline
            }
        };
        if !behind {
            continue;
        }
        let Some(veil) = images.get(VEIL.id()) else {
            continue;
        };
        let main = target.main_texture();
        let frame = cache.get(
            &device,
            TextureDescriptor {
                label: Some("the frame kept behind the veil"),
                size: main.size(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: main.format(),
                usage: TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
        );
        let key = (frame.default_view.id(), veil.texture_view.id());
        used_groups.insert(key);
        let lay = &mut *lay;
        let group = lay
            .groups
            .entry(key)
            .or_insert_with(|| {
                device.create_bind_group(
                    "veil_back",
                    &pipelines.get_bind_group_layout(&lay.layout),
                    &BindGroupEntries::sequential((&frame.default_view, &veil.texture_view)),
                )
            })
            .clone();
        commands.entity(view).insert(Kept {
            frame,
            pipeline,
            group,
        });
    }
    lay.groups.retain(|key, _| used_groups.contains(key));
}

/// Copies the frame, as the world camera and its night's pass left it, into the [`Behind`] view's
/// [`Kept`] texture after any pre-main-pass writeback and before the view draws.
fn keep(view: ViewQuery<(&ViewTarget, &Kept), With<Behind>>, mut ctx: RenderContext) {
    let (target, kept) = view.into_inner();
    let main = target.main_texture();
    ctx.command_encoder().copy_texture_to_texture(
        main.as_image_copy(),
        kept.frame.texture.as_image_copy(),
        main.size(),
    );
}

/// Lays the [`Kept`] frame back over what the [`Behind`] view drew, by the share that the faded
/// sprites do not let through (`veil_back.wesl`), before the other untinted camera draws over it.
fn lay_back(
    view: ViewQuery<(&ViewTarget, &Kept), With<Behind>>,
    pipelines: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (target, kept) = view.into_inner();
    let Some(pipeline) = pipelines.get_render_pipeline(kept.pipeline) else {
        return;
    };
    let descriptor = RenderPassDescriptor {
        label: Some("veil_back"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: target.main_texture_view(),
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Load,
                store: StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    };
    let mut pass = ctx.command_encoder().begin_render_pass(&descriptor);
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &kept.group, &[]);
    pass.draw(0..3, 0..1);
}

/// Adds [`keep`] and [`lay_back`] to `Core3d` on `render_app`.
fn add_core_3d(render_app: &mut SubApp) {
    render_app.add_systems(
        Core3d,
        (
            // Inside `MainPass`, after `msaa_writeback` (which runs `.before(MainPass)` and
            // flips the view target), and before the view's own opaque and transparent draws.
            keep.in_set(Core3dSystems::MainPass)
                .before(main_opaque_pass_3d),
            lay_back
                .after(main_transparent_pass_3d)
                .before(Core3dSystems::PostProcess),
        ),
    );
}

/// The veil over the effects.
pub struct VeilPlugin;

impl Plugin for VeilPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "veil_back.wesl");
        app.add_plugins(ExtractComponentPlugin::<Behind>::default())
            .add_systems(Startup, setup)
            .add_systems(Update, attach)
            .add_systems(Update, activate.after(crate::frame::Step::Models))
            .add_systems(
                PostUpdate,
                (
                    follow.before(CameraUpdateSystems),
                    behind.after(crate::daynight::on_demand),
                ),
            );
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .add_systems(RenderStartup, init)
                .add_systems(Render, prepare.in_set(RenderSystems::PrepareBindGroups));
            add_core_3d(render_app);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_world_camera_gets_the_camera_behind_the_veil_marked_by_its_mip_bias() {
        let mut app = App::new();
        app.add_systems(Update, attach);
        let eye = app.world_mut().spawn(Camera3d::default()).id();
        app.update();
        let world = app.world_mut();
        let mut behind = world
            .query_filtered::<(&ChildOf, &Camera, &MipBias), (With<Behind>, With<iso::Untinted>)>();
        let (parent, camera, bias) = behind.single(world).unwrap();
        assert_eq!(parent.parent(), eye);
        assert_eq!(camera.order, BEHIND_ORDER);
        assert!(!camera.is_active);
        // −0: no bias, its sign the mark.
        assert_eq!(bias.0.to_bits(), 0x8000_0000);
        // The untinted camera itself is not given one.
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&Behind>().iter(world).count(), 1);
    }

    #[test]
    fn the_camera_behind_the_veil_draws_while_the_veil_and_the_untinted_camera_do() {
        let mut app = App::new();
        app.add_systems(Update, behind);
        let world = app.world_mut();
        let eye = world.spawn_empty().id();
        let camera = |active: bool| Camera {
            is_active: active,
            ..default()
        };
        let veil = world.spawn((VeilCamera, camera(false), ChildOf(eye))).id();
        let untinted = world
            .spawn((iso::Untinted, camera(true), ChildOf(eye)))
            .id();
        let back = world
            .spawn((Behind, iso::Untinted, camera(true), ChildOf(eye)))
            .id();
        let draws = |app: &mut App, veils: bool, shows: bool| {
            let world = app.world_mut();
            world.get_mut::<Camera>(veil).unwrap().is_active = veils;
            world.get_mut::<Camera>(untinted).unwrap().is_active = shows;
            app.update();
            app.world().get::<Camera>(back).unwrap().is_active
        };
        assert!(!draws(&mut app, false, true));
        assert!(draws(&mut app, true, true));
        assert!(!draws(&mut app, true, false));
        assert!(!draws(&mut app, false, false));
    }

    #[test]
    fn the_untinted_cameras_blended_materials_alone_read_the_veil() {
        let blended = [
            MeshPipelineKey::BLEND_PREMULTIPLIED_ALPHA,
            MeshPipelineKey::BLEND_MULTIPLY,
            MeshPipelineKey::BLEND_ALPHA,
        ];
        for blend in blended {
            assert!(veiled(blend));
            // The world's camera, with its depth prepass, draws them among the sprites.
            assert!(!veiled(blend | MeshPipelineKey::DEPTH_PREPASS));
        }
        assert!(!veiled(MeshPipelineKey::BLEND_OPAQUE));
        assert!(!veiled(MeshPipelineKey::BLEND_ALPHA_TO_COVERAGE));
    }

    #[test]
    fn the_veils_clear_texel_holds_nothing_and_lets_all_through() {
        // The half floats' bits: −2^15 and 1.
        let half = |bits: u16| {
            let sign = if bits & 0x8000 == 0 { 1.0 } else { -1.0 };
            let exponent = i32::from((bits >> 10) & 0x1F) - 15;
            let mantissa = 1.0 + f32::from(bits & 0x3FF) / 1024.0;
            sign * mantissa * 2f32.powi(exponent)
        };
        assert_eq!(half(CLEAR_TEXEL[0]), NOTHING);
        assert_eq!(half(CLEAR_TEXEL[3]), 1.0);
        let image = image();
        assert_eq!(
            image.data.as_ref().map(Vec::len),
            Some(usize::try_from(SIZE.x * SIZE.y * 8).unwrap())
        );
        assert_eq!(
            image.data.as_ref().map(|data| data[..8].to_vec()),
            Some(vec![0x00, 0xF8, 0x00, 0xF8, 0x00, 0xF8, 0x00, 0x3C])
        );
    }

    #[test]
    fn keep_runs_after_pre_main_pass_writeback_and_before_the_main_pass() {
        use std::collections::{HashMap, HashSet, VecDeque};

        use bevy::ecs::schedule::{NodeId, SystemKey};

        fn writeback() {}

        let mut render_app = SubApp::new();
        render_app.init_schedule(Core3d);
        render_app.add_systems(
            Core3d,
            (
                writeback.before(Core3dSystems::MainPass),
                (main_opaque_pass_3d, main_transparent_pass_3d)
                    .chain()
                    .in_set(Core3dSystems::MainPass),
            ),
        );
        add_core_3d(&mut render_app);
        render_app
            .world_mut()
            .schedule_scope(Core3d, |world, schedule| {
                schedule.initialize(world).unwrap();
                let find = |needle: &str| -> SystemKey {
                    schedule
                        .systems()
                        .unwrap()
                        .find_map(|(key, system)| {
                            system.name().as_string().contains(needle).then_some(key)
                        })
                        .unwrap_or_else(|| panic!("no system matching {needle}"))
                };
                let graph = schedule.graph();
                let members = |root: NodeId| -> Vec<SystemKey> {
                    let mut out = Vec::new();
                    let mut seen = HashSet::from([root]);
                    let mut queue = VecDeque::from([root]);
                    while let Some(node) = queue.pop_front() {
                        match node {
                            NodeId::System(key) => out.push(key),
                            NodeId::Set(_) => {
                                for child in graph.hierarchy().neighbors(node) {
                                    if seen.insert(child) {
                                        queue.push_back(child);
                                    }
                                }
                            }
                        }
                    }
                    out
                };
                let mut edges: HashMap<SystemKey, Vec<SystemKey>> = HashMap::new();
                for (from, to) in graph.dependency().all_edges() {
                    let targets = members(to);
                    for src in members(from) {
                        edges.entry(src).or_default().extend(&targets);
                    }
                }
                let reaches = |from: SystemKey, target: SystemKey| -> bool {
                    let mut seen = HashSet::from([from]);
                    let mut queue = VecDeque::from([from]);
                    while let Some(node) = queue.pop_front() {
                        if node == target {
                            return true;
                        }
                        if let Some(nexts) = edges.get(&node) {
                            for &next in nexts {
                                if seen.insert(next) {
                                    queue.push_back(next);
                                }
                            }
                        }
                    }
                    false
                };
                let writeback_id = find("writeback");
                let keep_id = find("veil::keep");
                let opaque_id = find("main_opaque_pass_3d");
                let transparent_id = find("main_transparent_pass_3d");
                let lay_back_id = find("veil::lay_back");
                assert!(reaches(writeback_id, keep_id));
                assert!(reaches(keep_id, opaque_id));
                assert!(reaches(transparent_id, lay_back_id));
            });
    }

    #[test]
    fn follow_does_not_dirty_projection_when_unchanged() {
        let mut app = App::new();
        app.add_systems(Update, follow);
        let eye_proj = OrthographicProjection {
            area: Rect::new(-100.0, -50.0, 100.0, 50.0),
            scale: 2.0,
            ..OrthographicProjection::default_3d()
        };
        let eye = app
            .world_mut()
            .spawn((Camera3d::default(), Projection::Orthographic(eye_proj)))
            .id();
        let veil = app
            .world_mut()
            .spawn((
                VeilCamera,
                ChildOf(eye),
                Projection::Orthographic(OrthographicProjection::default_3d()),
            ))
            .id();

        let changed_tick = |world: &mut World| {
            let mut query = world.query::<Ref<Projection>>();
            query.get(world, veil).unwrap().last_changed()
        };

        // First update syncs `ScalingMode::Fixed` and marks `Projection` changed.
        let before_first = changed_tick(app.world_mut());
        app.update();
        let after_first = changed_tick(app.world_mut());
        assert_ne!(after_first, before_first);
        // Second update with identical eye projection leaves `Projection` untouched.
        app.update();
        let after_second = changed_tick(app.world_mut());
        assert_eq!(after_second, after_first);
        // Changing the eye's zoom marks `VeilCamera`'s `Projection` changed again.
        if let Projection::Orthographic(ortho) =
            &mut *app.world_mut().get_mut::<Projection>(eye).unwrap()
        {
            ortho.scale = 1.0;
        }
        app.update();
        let after_zoom = changed_tick(app.world_mut());
        assert_ne!(after_zoom, after_second);
    }
}
