//! The lightning, the chain lightning and the light: the lightning's bolts ([`LightningBolt`],
//! [`lightning_sparks`]), the chain's bolts and impact ([`ChainBolt`], [`ChainImpact`]) and the
//! light's slices ([`maglite_slices`]) (docs/re/effects.md, "The lightning", "The chain lightning",
//! "The light").

use super::*;

/// The look of the lightning 13, `cParticleSystem_lightningStrike` (798, its start `0x77D5C0`, its
/// run `0x77CF70` and its draw `0x77D000`; docs/re/effects.md, "The lightning"), at what it
/// strikes: three bolts rising from it out of the screen for 0.25 s ([`LightningBolt`]), a glow
/// for 0.1 s and a burst of sparks ([`lightning_sparks`]), its light 200; a hero's of
/// `FX_LIGHTSTRIKE05` in (160, 176, 255), a creature's of `FX_LIGHTSTRIKE06` in (231, 73, 255)
/// (`+0xA9`).
pub const LIGHTNING_LIGHT: f32 = 200.0;
pub const LIGHTNING_BOLTS: usize = 3;
pub const LIGHTNING_BOLTS_SHOW: f32 = 0.25;
pub const LIGHTNING_GLOW_SHOWS: f32 = 0.1;
pub const LIGHTNING_TEXTURES: [&str; 2] = ["FX_LIGHTSTRIKE05", "FX_LIGHTSTRIKE06"];
pub const LIGHTNING_COLOURS: [[f32; 4]; 2] = [
    [160.0 / 255.0, 176.0 / 255.0, 1.0, 1.0],
    [231.0 / 255.0, 73.0 / 255.0, 1.0, 1.0],
];
/// The glow: `PARTICLE_GLOW05` of a half side of 25 in its colour, added whole (the style 2).
pub const LIGHTNING_GLOW_TEXTURE: &str = "PARTICLE_GLOW05";
pub const LIGHTNING_GLOW_HALF: f32 = 25.0;
/// A bolt's segments: 20 wide and 250 high, each the next 40 times its slant along x
/// (`+0x2168`); and of the texture the strip along `u` of the height 1/8 of it.
pub const LIGHTNING_SEGMENT: (f32, f32, f32) = (20.0, 250.0, 40.0);
pub const LIGHTNING_STRIP: f32 = 0.125;

/// A bolt of the lightning: its slant in −1 to 1 (`+0x20BC`), which shifts each segment up from
/// the last by 40 times it along x, and the texture's `u` by it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LightningBolt {
    pub slant: f32,
}

impl LightningBolt {
    /// The three bolts of a lightning, of slants at random (`2 rand() / 32767 − 1`).
    pub fn three(dice: &mut impl Dice) -> [Self; LIGHTNING_BOLTS] {
        std::array::from_fn(|_| Self {
            slant: dice.signed(),
        })
    }

    /// Its segment `k` from its foot, in its frame, the third coordinate up, with the texture's
    /// points: its bottom left, bottom right, top right and top left corners, its strip turned
    /// over and shifted by half its width where `flip` (a roll of `rand() & 1` at each draw).
    pub fn segment(&self, k: u16, flip: bool) -> [([f32; 3], [f32; 2]); 4] {
        let (width, height, drift) = LIGHTNING_SEGMENT;
        let half = width * 0.5;
        let (low, high) = (f32::from(k), f32::from(k) + 1.0);
        let corner =
            |step: f32, side: f32| [drift * self.slant * step + side * half, 0.0, height * step];
        let o = self.slant;
        // The top's `u` the slant, the foot's one more; across, the strip's height.
        let (u, v) = if flip {
            ((o + 0.5, o + 1.5), (LIGHTNING_STRIP, 0.0))
        } else {
            ((o, o + 1.0), (0.0, LIGHTNING_STRIP))
        };
        [
            (corner(low, -1.0), [u.1, v.1]),
            (corner(low, 1.0), [u.1, v.0]),
            (corner(high, 1.0), [u.0, v.0]),
            (corner(high, -1.0), [u.0, v.1]),
        ]
    }
}

/// The lightning's burst of sparks at its start (`0x77D5C0`, `0x764760` of the interval 0): 150
/// of `PARTICLE_SPARK06` within 10 of its place, shot up at 50 ± (40, 40, 20) and falling back at
/// a buoyancy of 150 ± 40, of a half side of 7 ± 1 shrinking by 2 a second, living 1.02 s, in its
/// colour (`colour`, the flags `0x13`: its corners' colour, added whole); each rolls an angle,
/// which those flags leave out (no turn `0x04`), so that it is drawn unturned.
pub fn lightning_sparks(colour: [f32; 4], dice: &mut impl Dice) -> Burst {
    let pi = std::f32::consts::PI;
    let block = Block {
        buoyancy: spread(150.0, 40.0),
        size: spread(7.0, 1.0),
        angle: spread(pi, pi),
        velocity: spread([0.0, 0.0, 50.0], [40.0, 40.0, 20.0]),
        offset: spread([0.0; 3], [10.0; 3]),
        ..Block::default()
    };
    let particles = (0..LIGHTNING_SPARKS)
        .map(|_| unturned(born(&block, 0, dice)))
        .collect();
    Burst {
        texture: "PARTICLE_SPARK06",
        grid: 1,
        blend: Blend::Add,
        layer: Layer {
            life: -250.0,
            size: -2.0,
            ..Layer::default()
        },
        ramp: Ramp::new(colour, &[(colour, 256)]),
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The lightning's particles (`0x5A0C50`'s count for the type 798), all of its burst.
const LIGHTNING_SPARKS: usize = 150;

/// A bolt of the chain lightning 33 (docs/re/effects.md, "The chain lightning"): its segments of
/// `cParticleSystem_freeze` (799, its start `0x77DE80`, its run `0x77DAC0` and its draw
/// `0x77DB20`) along the line from its start to its end, each 30 long but the last, which the
/// executor (`0x526CAA`) lays one after the other, at most 19; and their fade, whole for 0.4 s,
/// then falling by 20 a second, so that the bolt shows for 0.45 s.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChainBolt {
    pub segments: Vec<ChainSegment>,
    pub fade: f32,
    clock: f32,
}

/// A segment of a chain lightning's bolt: its index along the bolt, its length, and its ends'
/// offsets across it (`+0x4C`, `+0x50` and `+0x58`, `+0x5C` of its event), along its frame's `y`
/// and `z`, its `x` along the bolt.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChainSegment {
    pub index: u16,
    pub length: f32,
    pub near: [f32; 2],
    pub far: [f32; 2],
}

/// A segment's step along the bolt, the first bolt's segments at most (`0x526CAA`),
/// its quads' half breadth (`+0x20F0`: one in its frame's `x`–`y` plane, one in its `x`–`z`, each
/// from −50 to 50 across), the texture's `u` a unit along the bolt on each quad (`+0x2108`), the
/// texture, the first segment's glow's texture and half side (the style 6), and the lights of the
/// first and the others.
pub const CHAIN_STEP: f32 = 30.0;
pub const CHAIN_SEGMENTS: u16 = 19;
pub const CHAIN_HALF: f32 = 50.0;
pub const CHAIN_U: [f32; 2] = [1.0 / 300.0, 0.02];
pub const CHAIN_TEXTURE: &str = "FX_LIGHTNING01";
pub const CHAIN_GLOW_TEXTURE: &str = "PARTICLE_GLOW06";
pub const CHAIN_GLOW_HALF: f32 = 20.0;
pub const CHAIN_LIGHTS: [f32; 2] = [150.0, 100.0];
/// A leap's bolt's segments at most (`0x5B4AEC`).
pub const CHAIN_LEAP_SEGMENTS: u16 = 20;

/// An offset across a segment's end (`0x63FDE0`): along `y` and `z`, each 16 times a share at
/// random less 8, the `z` rolled first.
fn chain_offset(dice: &mut impl Dice) -> [f32; 2] {
    let z = dice.unit() * 16.0 - 8.0;
    let y = dice.unit() * 16.0 - 8.0;
    [y, z]
}

impl ChainBolt {
    /// A bolt over `total` (`0x526CAA`): segments of 30 while any of it is left, the last of its
    /// rest rounded down; each end's offset across it the offset rolled for it times
    /// `sin(π l / total)`, `l` what is left of the bolt from it, so that the bolt bulges at its
    /// middle and none at its start, and its last far end, where its `l` falls below 0, is pushed
    /// a little against its roll; a segment's far offset rolled anew for each, its near one its
    /// predecessor's far one.
    pub fn new(total: f32, dice: &mut impl Dice) -> Self {
        let mut near = chain_offset(dice);
        let mut far = chain_offset(dice);
        let mut segments = Vec::new();
        let mut left = total;
        let mut index = 0;
        let bulge = |l: f32| {
            if total > 0.0 {
                (std::f32::consts::PI * l / total).sin()
            } else {
                0.0
            }
        };
        while left > 0.0 && index < CHAIN_SEGMENTS {
            segments.push(ChainSegment {
                index,
                length: if left < CHAIN_STEP {
                    left.trunc()
                } else {
                    CHAIN_STEP
                },
                near: near.map(|offset| offset * bulge(left)),
                far: far.map(|offset| offset * bulge(left - CHAIN_STEP)),
            });
            near = far;
            far = chain_offset(dice);
            left -= CHAIN_STEP;
            index += 1;
        }
        Self {
            segments,
            fade: 1.0,
            clock: 0.0,
        }
    }

    /// How many segments of a bolt over `total` of `most` at most ([`CHAIN_SEGMENTS`] the first
    /// bolt's, [`CHAIN_LEAP_SEGMENTS`] a leap's) are laid before the first whose start's cell fails
    /// `passes`, which takes that start's distance along the bolt from its first end (`0x526EC6`,
    /// `0x5B4B60`): `None` where every one's passes and the bolt is whole, its impact made and its
    /// target struck; else the segments before it alone, or its `most` where line is left after
    /// them, the bolt ending there with no impact, no strike and no leap on (`0x5B4DC5`,
    /// `0x527143`, `0x5B4DD2`).
    pub fn laid(total: f32, most: u16, mut passes: impl FnMut(f32) -> bool) -> Option<usize> {
        let mut left = total;
        let mut index = 0;
        while left > 0.0 && index < most {
            if !passes(CHAIN_STEP * f32::from(index)) {
                return Some(usize::from(index));
            }
            left -= CHAIN_STEP;
            index += 1;
        }
        (left > 0.0).then_some(usize::from(index))
    }

    /// A run of `dt` seconds (`0x77DAC0`).
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        if self.clock > 0.4 {
            self.fade = (self.fade - 20.0 * dt).max(0.0);
        }
    }

    /// Its segments' grey (`0x77DB20`): half of `⌊255 f⌋`, `f` its fade.
    pub fn grey(&self) -> f32 {
        (255.0 * self.fade).trunc() / 2.0 / 255.0
    }

    /// Whether it ended: faded out.
    pub fn done(&self) -> bool {
        self.clock > 0.4 && self.fade <= 0.0
    }
}

/// The impact of a chain lightning's bolt at its end, `cParticleSystem_freeze_impact` (872, its
/// start `0x77E630`, its run `0x77E2A0` and its draw `0x77E3A0`): a burst of 15 sparks of
/// `PARTICLE_SPARK06` at its start, within 3 of its place, of a half side of 4 ± 1, flying off
/// at up to 150 along each axis and drawn back toward its place by 150 a second, falling by
/// 50 ± 40 a second, living 0.64 s, from (127, 127, 255) to black, added whole; and a glow of the
/// half side 30 at its place, in the grey of its fade, which falls as the bolt's.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChainImpact {
    pub sparks: System,
    pub fade: f32,
    clock: f32,
}

/// The impact's sparks' texture, their pull toward its place (its layer's `+0x1C`), its glow's
/// half side, and its light times its fade (`0x77E3BD`).
pub const IMPACT_TEXTURE: &str = "PARTICLE_SPARK06";
const IMPACT_PULL: f32 = 150.0;
pub const IMPACT_GLOW_HALF: f32 = 30.0;
pub const IMPACT_LIGHT: f32 = 200.0;
/// Its sparks (`0x5A0C50`'s count for the type 872), all of its burst.
const IMPACT_SPARKS: usize = 15;

impl ChainImpact {
    pub fn new(dice: &mut impl Dice) -> Self {
        let block = Block {
            buoyancy: spread(50.0, 40.0),
            size: spread(4.0, 1.0),
            velocity: spread([0.0; 3], [150.0; 3]),
            offset: spread([0.0; 3], [3.0; 3]),
            ..Block::default()
        };
        let mut sparks = System::new(IMPACT_SPARKS);
        sparks.particles = (0..IMPACT_SPARKS).map(|_| born(&block, 0, dice)).collect();
        Self {
            sparks,
            fade: 1.0,
            clock: 0.0,
        }
    }

    /// Its sparks' layer (`+0x20AC`): the life −400 a second, and the pull toward its place.
    pub fn layer() -> Layer {
        Layer {
            life: -400.0,
            pull: IMPACT_PULL,
            ..Layer::default()
        }
    }

    /// Its sparks' ramp (`+0x2130`): the entry `k` of `(k/2, k/2, k)`, from (127, 127, 255) at
    /// their birth to black.
    pub fn ramp() -> Ramp {
        Ramp(std::array::from_fn(|k| {
            let k = f32::from(u8::try_from(k).unwrap_or(u8::MAX));
            [
                (k / 2.0).trunc() / 255.0,
                (k / 2.0).trunc() / 255.0,
                k / 255.0,
                0.0,
            ]
        }))
    }

    /// A run of `dt` seconds (`0x77E2A0`, `0x7640C0`): its sparks age, each drawn toward its place
    /// by the pull, and after 0.4 s its fade falls by 20 a second.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.sparks.update_toward(dt, &[Self::layer()], [0.0; 3]);
        if self.clock > 0.4 {
            self.fade = (self.fade - 20.0 * dt).max(0.0);
        }
    }

    /// Its glow's grey: `⌊255 f⌋`, `f` its fade.
    pub fn grey(&self) -> f32 {
        (255.0 * self.fade).trunc() / 255.0
    }

    /// Whether it ended: its last spark gone (`0x7640C0`'s answer).
    pub fn done(&self) -> bool {
        self.sparks.particles.is_empty()
    }
}

/// The look of the light 20, `cParticleSystem_maglite` (817, its start `0x7850D0` and its draw
/// `0x784E90`; docs/re/effects.md, "The light"), which goes with its caster for its seconds: a
/// ball of light of the radius 55 about its place, of 21 flat slices of `PARTICLE_GLOW03`
/// ([`maglite_slices`]), each of (175, 175, 255) at an alpha of 24, added by its alpha; its light
/// at night the spell's second value at its level.
pub const MAGLITE_TEXTURE: &str = "PARTICLE_GLOW03";
pub const MAGLITE_COLOUR: [f32; 4] = [175.0 / 255.0, 175.0 / 255.0, 1.0, 24.0 / 255.0];

/// The light's slices: at the heights `2.5 (k − 10)` for `k` of 0 to 20 about its place, each of
/// the half side `√(55² − h²)`.
pub fn maglite_slices() -> impl Iterator<Item = (f32, f32)> {
    (0..21_u8).map(|k| {
        let height = (f32::from(k) - 10.0) * 2.5;
        (height, (3_025.0 - height * height).sqrt())
    })
}
