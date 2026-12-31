// The night's darkness (`daynight::Night`; docs/decisions/drawing.md, "Night as a pass over the
// frame"): the frame, drawn, multiplied by the colour the original
// gives the world by night (`light.wesl`, docs/re/daynight.md), in the sRGB values the frame holds
// (`srgb::Frame`), as the original multiplies the art's 8-bit values by its vertices' colour; the
// frame's alpha is the share of a pixel that it darkens, 0 where a lit model took the colour at its
// place in its light already (`models`, `standard.wesl`'s `LEAVES_NIGHT`, #3693), and the frame
// comes out whole, which the untinted camera's blit over it needs.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import package::light;

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;

@group(0) @binding(2) var<uniform> night: light::Night;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let colour = textureSample(screen, screen_sampler, in.uv);
    // The world may be drawn into a corner of the frame alone (`scale::Share`).
    let lit = light::colour(night, in.uv / max(night.scale.w, 0.01));
    return vec4(colour.rgb * mix(vec3(1.0), lit, colour.a), 1.0);
}
