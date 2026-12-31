// The world's depth drawn into the shadows' own (`shadows::KEEPS_DEPTH`) in the WebGL build, whose
// device cannot copy a depth buffer, but reads one as a texture.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

/// The world's depth.
@group(0) @binding(0) var world: texture_2d<f32>;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @builtin(frag_depth) f32 {
    return textureLoad(world, vec2<i32>(in.position.xy), 0).r;
}
