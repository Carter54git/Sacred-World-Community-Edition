//! Structured tables in WebGL 2. A texel is four raw 32-bit words. The
//! integer texture avoids filtering and preserves all floating point bits.
use bevy::asset::RenderAssetUsages;
use bevy::prelude::{Image, UVec2, Vec4};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

pub(crate) trait TableEntry {
    fn words(self) -> [u32; 4];
}

impl TableEntry for [f32; 4] {
    fn words(self) -> [u32; 4] {
        self.map(f32::to_bits)
    }
}

impl TableEntry for Vec4 {
    fn words(self) -> [u32; 4] {
        self.to_array().words()
    }
}

impl TableEntry for UVec2 {
    fn words(self) -> [u32; 4] {
        [self.x, self.y, 0, 0]
    }
}

pub(crate) fn make_table(values: Vec<impl TableEntry>, usage: RenderAssetUsages) -> Image {
    const WIDTH: usize = 256;
    let rows = values.len().max(1).div_ceil(WIDTH);
    let mut bytes = Vec::with_capacity(rows * WIDTH * 16);
    for value in values {
        for word in value.words() {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
    }
    bytes.resize(rows * WIDTH * 16, 0);
    Image::new(
        Extent3d {
            width: 256,
            height: u32::try_from(rows).expect("table too large"),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba32Uint,
        usage,
    )
}
