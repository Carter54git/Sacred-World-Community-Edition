//! The records that the shaders read by a number, a model's slot or a flake's: a storage buffer
//! ([`Records`]), and in the browser's WebGL build, which has none, a texture of four floats a
//! texel, [`ACROSS`] records a row (`slots.wesl`).
//!
//! A texture that changes its size leaves the materials with the old one, so that build's are of
//! one size from the start, [`MOST`] records a table.

#[cfg(feature = "webgl")]
use bevy::asset::RenderAssetUsages;
#[cfg(feature = "webgl")]
use bevy::prelude::Image;
#[cfg(feature = "webgl")]
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};

/// What holds the records on the graphics card.
#[cfg(not(feature = "webgl"))]
pub type Records = bevy::render::storage::ShaderBuffer;
/// What holds the records on the graphics card.
#[cfg(feature = "webgl")]
pub type Records = Image;

/// The records in a row of the texture, as `slots.wesl` has it.
#[cfg(feature = "webgl")]
const ACROSS: usize = 256;
/// The records of a table in the texture, as `slots.wesl` has it: those past it are not drawn
/// right, some three times what the busiest town holds.
#[cfg(feature = "webgl")]
pub const MOST: usize = 4_096;

/// The texture of `tables`, one under the other, each of [`MOST`] records.
#[cfg(feature = "webgl")]
pub fn texture<'a>(tables: impl IntoIterator<Item = &'a [[f32; 4]]>) -> Image {
    let mut texels = Vec::new();
    let mut rows = 0;
    for table in tables {
        rows += MOST / ACROSS;
        let end = rows * ACROSS * size_of::<[f32; 4]>();
        for value in table.iter().take(MOST).flatten() {
            texels.extend_from_slice(&value.to_ne_bytes());
        }
        texels.resize(end, 0);
    }
    let mut image = Image::new(
        Extent3d {
            width: u32::try_from(ACROSS).unwrap_or(u32::MAX),
            height: u32::try_from(rows).unwrap_or(u32::MAX),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        texels,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
    image
}
