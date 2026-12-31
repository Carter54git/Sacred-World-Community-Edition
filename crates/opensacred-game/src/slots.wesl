// Where a record lies in the textures that stand for the storage buffers in the browser's WebGL
// build (`slots`), which Bevy tells by `SIXTEEN_BYTE_ALIGNMENT`.

/// The texel of the record `slot` of the table `table`: 256 records a row, 4,096 a table.
fn at(slot: u32, table: u32) -> vec2<u32> {
    return vec2(slot & 255u, (slot >> 8u) + 16u * table);
}
