//! The world drawn at a share of the window's resolution in the browser, as the page's setting
//! asks (`sacredScale`), and laid over the whole frame before the interface, which keeps the
//! window's own: a graphics card that falls behind answers the player sooner by fewer pixels. The
//! world's cameras carry a [`Share`], by which [`shrink`] gives them Bevy's
//! [`MainPassResolutionOverride`], and [`enlarge`] is the last pass before the interface's.

use bevy::app::{App, Plugin};
use bevy::asset::{AssetServer, embedded_asset};
use bevy::camera::{CameraOutputMode, MainPassResolutionOverride};
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::core_pipeline::tonemapping::tonemapping;
use bevy::ecs::entity::Entity;
use bevy::ecs::prelude::{
    Commands, Component, IntoScheduleConfigs as _, Query, Res, ResMut, Resource,
};
use bevy::math::{UVec2, Vec2};
use bevy::platform::collections::HashMap;
use bevy::render::camera::ExtractedCamera;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_resource::binding_types::{sampler, texture_2d, uniform_buffer};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, FilterMode, FragmentState, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, Sampler,
    SamplerBindingType, SamplerDescriptor, ShaderStages, TextureFormat, TextureSampleType,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::view::{ViewTarget, ViewUniform, ViewUniformOffset, ViewUniforms};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use bevy::utils::default;

use crate::fixed_step::LoadTracked as _;

/// The shader of [`enlarge`].
const SHADER: &str = "embedded://opensacred_game/scale.wesl";
/// The smallest share of the window's resolution across and down that the world is drawn at.
const LEAST: f32 = 0.5;

/// The share of the window's resolution, across and down, that a camera of the world is drawn at:
/// 1 draws it whole.
#[derive(Component, ExtractComponent, Clone, Copy, Debug, PartialEq)]
#[extract_app(RenderApp)]
pub struct Share(pub f32);

impl Share {
    /// The one the page asks for; whole outside the browser.
    pub fn asked() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            #[wasm_bindgen::prelude::wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_name = sacredScale)]
                fn scale() -> f32;
            }
            Self::new(scale())
        }
        #[cfg(not(target_arch = "wasm32"))]
        Self::new(1.0)
    }

    /// `share` within what is drawn, whole where it is no number.
    fn new(share: f32) -> Self {
        Self(if share.is_nan() {
            1.0
        } else {
            share.clamp(LEAST, 1.0)
        })
    }

    /// The pixels drawn of a view of `size`, where they are fewer than it has.
    fn of(self, size: UVec2) -> Option<UVec2> {
        let drawn = (size.as_vec2() * self.0)
            .round()
            .max(Vec2::ONE)
            .as_uvec2()
            .min(size);
        (drawn != size).then_some(drawn)
    }
}

/// Gives each view of a [`Share`] the resolution it is drawn at.
fn shrink(
    mut commands: Commands,
    views: Query<(
        Entity,
        &Share,
        &ExtractedCamera,
        Option<&MainPassResolutionOverride>,
    )>,
) {
    for (view, share, camera, held) in &views {
        let drawn = camera
            .physical_viewport_size
            .and_then(|size| share.of(size));
        if drawn == held.map(|held| held.0) {
            continue;
        }
        match drawn {
            Some(drawn) => commands
                .entity(view)
                .insert(MainPassResolutionOverride(drawn)),
            None => commands.entity(view).remove::<MainPassResolutionOverride>(),
        };
    }
}

/// What [`enlarge`] draws with, a pipeline for each format of a frame.
#[derive(Resource)]
struct Enlarging {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    descriptor: RenderPipelineDescriptor,
    pipelines: HashMap<TextureFormat, CachedRenderPipelineId>,
}

/// Makes the [`Enlarging`].
fn init(
    mut commands: Commands,
    device: Res<RenderDevice>,
    assets: Res<AssetServer>,
    fullscreen: Res<FullscreenShader>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "enlarge",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<ViewUniform>(true),
            ),
        ),
    );
    let descriptor = RenderPipelineDescriptor {
        label: Some("enlarge".into()),
        layout: vec![layout.clone()],
        vertex: fullscreen.to_vertex_state(),
        fragment: Some(FragmentState {
            shader: assets.load_tracked(SHADER),
            ..default()
        }),
        ..default()
    };
    commands.insert_resource(Enlarging {
        layout,
        sampler: device.create_sampler(&SamplerDescriptor {
            label: Some("enlarge"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
        descriptor,
        pipelines: HashMap::default(),
    });
}

/// Queues the pipeline of [`enlarge`] for the format of every frame drawn smaller.
fn prepare(
    mut enlarging: ResMut<Enlarging>,
    pipelines: Res<PipelineCache>,
    views: Query<&ViewTarget, bevy::ecs::query::With<MainPassResolutionOverride>>,
) {
    for target in &views {
        let format = target.main_texture_format();
        if enlarging.pipelines.contains_key(&format) {
            continue;
        }
        let mut descriptor = enlarging.descriptor.clone();
        if let Some(fragment) = &mut descriptor.fragment {
            fragment.targets = vec![Some(ColorTargetState {
                format,
                blend: None,
                write_mask: ColorWrites::ALL,
            })];
        }
        let pipeline = pipelines.queue_render_pipeline(descriptor);
        enlarging.pipelines.insert(format, pipeline);
    }
}

/// Lays the drawn part of the frame over the whole of it, on the last of the cameras that share
/// it, the one that writes it to the window.
fn enlarge(
    view: ViewQuery<(
        &ExtractedCamera,
        &ViewTarget,
        &ViewUniformOffset,
        &MainPassResolutionOverride,
    )>,
    (enlarging, uniforms, pipelines): (Res<Enlarging>, Res<ViewUniforms>, Res<PipelineCache>),
    mut ctx: RenderContext,
) {
    let (camera, target, offset, _) = view.into_inner();
    if matches!(camera.output_mode, CameraOutputMode::Skip) {
        return;
    }
    let (Some(pipeline), Some(uniforms)) = (
        enlarging
            .pipelines
            .get(&target.main_texture_format())
            .and_then(|&pipeline| pipelines.get_render_pipeline(pipeline)),
        uniforms.uniforms.binding(),
    ) else {
        return;
    };
    let frames = target.post_process_write();
    let group = ctx.render_device().create_bind_group(
        "enlarge",
        &pipelines.get_bind_group_layout(&enlarging.layout),
        &BindGroupEntries::sequential((frames.source, &enlarging.sampler, uniforms)),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("enlarge"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: frames.destination,
            depth_slice: None,
            resolve_target: None,
            ops: Operations::default(),
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &group, &[offset.offset]);
    pass.draw(0..3, 0..1);
}

/// The world's own resolution.
pub struct ScalePlugin;

impl Plugin for ScalePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "scale.wesl");
        app.add_plugins(ExtractComponentPlugin::<Share>::default());
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app
            .add_systems(RenderStartup, init)
            .add_systems(
                Render,
                (
                    shrink.in_set(RenderSystems::CreateViews),
                    prepare.in_set(RenderSystems::PrepareBindGroups),
                ),
            )
            .add_systems(
                Core3d,
                // After the night's pass, which stands before the tone mapping.
                enlarge
                    .in_set(Core3dSystems::PostProcess)
                    .after(tonemapping),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_draws_fewer_pixels_and_a_whole_one_leaves_the_view_alone() {
        let size = UVec2::new(2540, 1322);
        assert_eq!(Share::new(0.75).of(size), Some(UVec2::new(1905, 992)));
        assert_eq!(Share::new(1.0).of(size), None);
        // A view of a pixel has none to spare.
        assert_eq!(Share::new(0.5).of(UVec2::ONE), None);
    }

    #[test]
    fn a_share_out_of_range_is_brought_into_it() {
        assert_eq!(Share::new(0.1), Share(LEAST));
        assert_eq!(Share::new(3.0), Share(1.0));
        assert_eq!(Share::new(f32::NAN), Share(1.0));
    }
}
