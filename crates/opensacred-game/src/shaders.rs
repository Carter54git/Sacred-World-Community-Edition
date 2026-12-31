//! The library of the game's shaders: what the materials' shaders import (`post.wesl`, the
//! last steps of Bevy's own materials and the frame's encoding, `order.wesl`, the models'
//! place among the sprites, `nearest.wesl`, the models' true depths among themselves,
//! `veil.wesl`, the veil's measure of depth, `veil`, and `light.wesl`, the world's light at a
//! point of the screen), loaded once so that the imports find it;
//! and the fragment stage of the extensions of Bevy's own material (`standard.wesl`).

use bevy::asset::embedded_asset;
use bevy::prelude::{App, Plugin};

/// The fragment stage of the extensions of Bevy's own material, embedded in the binary.
pub const STANDARD: &str = "embedded://opensacred_game/standard.wesl";

pub struct ShaderLibrary;

impl Plugin for ShaderLibrary {
    #[expect(
        clippy::disallowed_methods,
        reason = "embedded shader libraries load synchronously at plugin build"
    )]
    fn build(&self, app: &mut App) {
        bevy::shader::load_shader_library!(app, "post.wesl");
        bevy::shader::load_shader_library!(app, "order.wesl");
        bevy::shader::load_shader_library!(app, "slots.wesl");
        bevy::shader::load_shader_library!(app, "nearest.wesl");
        bevy::shader::load_shader_library!(app, "veil.wesl");
        bevy::shader::load_shader_library!(app, "light.wesl");
    }
}

/// Embeds [`STANDARD`]: a plugin calls it before it adds the plugin of a material that takes
/// it, which loads the material's shaders as it is built.
pub fn embed_standard(app: &mut App) {
    embedded_asset!(app, "standard.wesl");
}
