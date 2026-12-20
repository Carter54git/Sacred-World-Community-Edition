// The frame laid back over what the untinted camera of what lies behind the veil drew (`veil`'s
// `Behind`, #4080): the frame's copy kept before that camera drew, laid over the frame by the
// share that the faded sprites at each texel do not let through, the veil's alpha, so that the
// effects behind them, drawn whole and their sum held at the frame's whole, show by what they let
// through: `kept + through · (frame − kept)`. The frame's alpha stays.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

/// The frame as it was before the camera of what lies behind the veil drew.
@group(0) @binding(0) var kept: texture_2d<f32>;
/// The veil (`veil::VEIL`): what the faded sprites at each of its texels let through, in its
/// alpha, over the world camera's area, the whole frame.
@group(0) @binding(1) var veil: texture_2d<f32>;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(veil));
    let at = vec2<i32>(clamp(in.uv * size, vec2(0.0), size - 1.0));
    let through = textureLoad(veil, at, 0).a;
    let colour = textureLoad(kept, vec2<i32>(in.position.xy), 0).rgb;
    return vec4(colour, 1.0 - through);
}
