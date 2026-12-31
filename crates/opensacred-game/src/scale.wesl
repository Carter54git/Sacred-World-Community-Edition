// Lays the world, drawn into the corner of its frame at a smaller scale (`scale::Share`), over the
// whole of it, before the interface is drawn over it at the window's own resolution.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_render::view::View;

@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var frame_sampler: sampler;
@group(0) @binding(2) var<uniform> view: View;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let drawn = view.main_pass_viewport.zw;
    // Kept off the drawn part's edge, past which lies what an earlier frame left.
    let at = clamp(in.uv * drawn, vec2(0.5), drawn - 0.5);
    return textureSampleLevel(frame, frame_sampler, at / vec2<f32>(textureDimensions(frame)), 0.0);
}
