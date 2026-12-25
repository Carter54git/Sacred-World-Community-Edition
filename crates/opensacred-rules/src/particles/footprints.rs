//! The footprints: who lays them ([`lays_footprints`]), their look by the ground ([`Print`]) and
//! their axes ([`footprint_axes`]) (docs/re/drawing.md, "The footprints").

/// A footprint's look by the ground's nature that a step lays it on (`0x639080`, `0x6392AE`;
/// docs/re/drawing.md, "The footprints"; #3066): the desert's print, the snow's, or the ripples
/// on either water; none on any other nature, the swamp's among them, whose texture no pak holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Print {
    Desert,
    Snow,
    Ripple,
}

impl Print {
    /// The print of the nature `nature` (the ground byte's high nibble, docs/02 §5.2): `DESERT`
    /// 1, `ARCTIC` 2, `WATERA` 9 and `WATERB` 10.
    pub fn of(nature: u8) -> Option<Self> {
        match nature {
            1 => Some(Self::Desert),
            2 => Some(Self::Snow),
            9 | 10 => Some(Self::Ripple),
            _ => None,
        }
    }

    /// How long it lies, in seconds: a print 500 of the original's frames, taken at 60 a second
    /// (docs/decisions/drawing.md, "Footprints stand 8.3 s of the game's time"); the ripples their five frames at
    /// [`RIPPLE_RATE`] (**hypothesis** that they end with their last frame).
    pub fn seconds(self) -> f32 {
        match self {
            Self::Desert | Self::Snow => 500.0 / 60.0,
            Self::Ripple => f32::from(RIPPLE_FRAMES) / RIPPLE_RATE,
        }
    }
}

/// The prints' textures and the ripples' five (the `A` series on both waters; `Sacred.exe` names
/// no `B` frame).
pub const PRINT_TEXTURES: [&str; 2] = ["FOOTSTEPDESERT", "FOOTSTEPSNOW"];
pub const RIPPLE_TEXTURES: [&str; 5] = [
    "footstepWaterA_01",
    "footstepWaterA_02",
    "footstepWaterA_03",
    "footstepWaterA_04",
    "footstepWaterA_05",
];
/// The ripples' frames and how many a second of the real clock they turn (`0x41EAF0`).
pub const RIPPLE_FRAMES: u8 = 5;
pub const RIPPLE_RATE: f32 = 7.0;
/// How many footprints lie at once, the oldest giving way (`+0x842C`).
pub const FOOTPRINTS: usize = 64;
/// A footprint's side and how far its middle lies ahead of its creature's place, in world units:
/// a square of 34 by 34 of the ground's screen units, 34 pixels across and 17 down at the zoom
/// 1, its middle 24 ahead (`0x41EC20`).
pub const FOOTPRINT_SIDE: f32 = 26.879_36;
pub const FOOTPRINT_AHEAD: f32 = 18.973_665;

/// Whether a creature of the `Creature.pak` class `class`, whose type's `items.pak` class byte is
/// `item_class`, lays footprints (`0x426480`): the class 4, the horses, always; else a type whose
/// byte lacks the bit `0x40` (the animals) and that is not of the class 11 (the ghosts).
pub fn lays_footprints(class: u8, item_class: u8) -> bool {
    class == 4 || (item_class & 0x40 == 0 && class != 11)
}

/// A footprint's forward axis and its right side on the ground for its creature's facing
/// `(dx, dy)` along the grid (`0x450680` taking the facing as a screen angle, laid as one on the
/// ground): `(3dx − dy, 3dy − dx)` and `(dx − 3dy, 3dx − dy)`, each a unit, which lean toward the
/// screen's level but along its four axes.
pub fn footprint_axes([dx, dy]: [f32; 2]) -> Option<([f32; 2], [f32; 2])> {
    let unit = |[x, y]: [f32; 2]| {
        let length = x.hypot(y);
        (length > 0.0).then_some([x / length, y / length])
    };
    Some((
        unit([3.0 * dx - dy, 3.0 * dy - dx])?,
        unit([dx - 3.0 * dy, 3.0 * dx - dy])?,
    ))
}
