// The models' prepass's vertex stage (`models::ModelMaterial`): each model's texels that its main
// pass draws opaque, at their true depth (`nearest.wesl`), which Bevy's own prepass fragment stage
// tests by their alpha as the main pass does.
//
// Bevy's own prepass vertex stage (`bevy_pbr::prepass`, MIT OR Apache-2.0) but for the depth,
// without the normals and the motion vectors, which the game's camera does not ask for.
// The WebGL build, which cannot copy the depth buffer, writes the depth into the normals' texture
// as well (`nearest::packed`), by a fragment stage of its own.

import bevy_pbr::render::{
    mesh_bindings::mesh,
    mesh_functions,
    skinning,
    morph,
    morph::morph_position,
    view_transformations::position_world_to_clip,
};
import bevy_pbr::prepass::io::{Vertex, UncompressedVertex, VertexOutput, decompress_vertex};
@if(NORMAL_PREPASS)
import bevy_pbr::prepass::io::FragmentOutput;
@if(NORMAL_PREPASS)
import bevy_pbr::render::pbr_prepass_functions::prepass_sample_color_and_alpha_discard;
import package::nearest;

@if(MORPH_TARGETS)
fn morph_vertex(vertex_in: UncompressedVertex, instance_index: u32) -> UncompressedVertex {
    var vertex = vertex_in;
    let first_vertex = mesh[instance_index].first_vertex_index;
    let vertex_index = vertex.index - first_vertex;
    let morph_descriptor_index = mesh[instance_index].morph_descriptor_index;
    let weight_count = morph::layer_count(morph_descriptor_index);
    for (var i: u32 = 0u; i < weight_count; i ++) {
        let weight = morph::weight_at(i, morph_descriptor_index);
        if weight == 0.0 {
            continue;
        }
        vertex.position += weight * morph_position(vertex_index, i, morph_descriptor_index);
    }
    return vertex;
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let uncompressed_vertex_no_morph = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
@if(MORPH_TARGETS)
    var vertex = morph_vertex(uncompressed_vertex_no_morph, vertex_no_morph.instance_index);
@else
    var vertex = uncompressed_vertex_no_morph;

    let mesh_world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

@if(SKINNED)
    var world_from_local = skinning::skin_model(
        vertex.joint_indices,
        vertex.joint_weights,
        vertex_no_morph.instance_index
    );
@else
    var world_from_local = mesh_world_from_local;

    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
    out.position = position_world_to_clip(out.world_position.xyz);
    out.position.z = nearest::depth(out.world_position.xyz);

@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;

@if(VERTEX_COLORS)
    out.color = vertex.color;

@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        vertex_no_morph.instance_index, mesh_world_from_local[3]);

    return out;
}

@if(NORMAL_PREPASS)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    prepass_sample_color_and_alpha_discard(in);
    var out: FragmentOutput;
    out.normal = nearest::packed(in.position.z);
    return out;
}
