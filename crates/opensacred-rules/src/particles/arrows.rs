//! The Wood Elf's arrows' sights: the club arrow's ring ([`ClubRing`]), the explosive arrow's and
//! the homing blades' trail ([`arrow_trail`]) and the spider arrow's smoke ([`spider_smoke`])
//! (docs/re/effects.md, "The Wood Elf's arrows' sights").

use super::*;

/// The light that the starts of the strikes' sparks' classes give their objects (`+0x9C`): a
/// hit's sparks' at the striker's place, and every 842's, a trampling horse's floops' (the sight
/// 1077) at the horse while they are drawn and the Gladiator's rings' where they were made.
pub const SPARKS_LIGHT: f32 = 200.0;
/// How long the sparks live: their life's rate of −200 a second.
pub const SPARKS_LIFE: f32 = 255.0 / 200.0;

/// The club arrow's ring's texture, its segments and its light at the struck creature
/// (`0x7911C4`–`0x79124A`, the system's light 200).
pub const CLUB_RING_TEXTURE: &str = "RUNESHIELD_GRADIENT";
pub const CLUB_RING_SEGMENTS: u16 = 20;
pub const CLUB_RING_LIGHT: f32 = 200.0;
/// The club arrow's ring's growth a second (its run `0x7910B0`).
const CLUB_RING_GROWTH: f32 = 2.0;
/// The club arrow's ring's inner radius at its whole growth, its band's width, and the bytes of
/// its colour at its start (its draw `0x7911C4`–`0x79124A`).
const CLUB_RING_RADIUS: f32 = 20.0;
const CLUB_RING_WIDTH: f32 = 13.0;
const CLUB_RING_COLOUR: [f32; 3] = [128.0, 255.0, 128.0];

/// The club arrow 1007's ring at the creature it strikes (860 `FX_ELVE_SM_HIT` of the event's
/// `+0x3C` 1007, its start `0x791450`–`0x79151C`, its run `0x7910B0`, its draw `0x7911C4`;
/// docs/re/effects.md, "The Wood Elf's arrows' sights", #3129): a flat green ring at the
/// creature's neck whose growth `s` rises by [`CLUB_RING_GROWTH`] a second, from the radius
/// [`CLUB_RING_RADIUS`] times `s` to [`CLUB_RING_WIDTH`] beyond it, fading to black as it grows
/// and gone past 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ClubRing {
    /// Its growth (`+0x2534`).
    pub growth: f32,
}

impl ClubRing {
    /// A run of `dt` seconds.
    pub fn update(&mut self, dt: f32) {
        self.growth += CLUB_RING_GROWTH * dt;
    }

    /// Its inner and outer radii.
    pub fn radii(&self) -> (f32, f32) {
        let inner = CLUB_RING_RADIUS * self.growth;
        (inner, inner + CLUB_RING_WIDTH)
    }

    /// Its colour, each byte of [`CLUB_RING_COLOUR`] times `1 − s` rounded down, drawn whole.
    pub fn colour(&self) -> [f32; 4] {
        let f = (1.0 - self.growth).clamp(0.0, 1.0);
        let [r, g, b] = CLUB_RING_COLOUR.map(|most| (most * f).floor() / 255.0);
        [r, g, b, 1.0]
    }

    /// Whether it ended: its growth past 1.
    pub fn done(&self) -> bool {
        self.growth > 1.0
    }
}

/// The way an explosive arrow or a homing blade flies between two of its trail's systems, and
/// half the way each system spans along its direction (`0x890974`, the event `0x26`'s 20 at
/// `0x890798`).
pub const ARROW_TRAIL_EVERY: f32 = 40.0;
pub const ARROW_TRAIL_HALF: f32 = 20.0;
/// The trail's texture and its glows.
pub const ARROW_TRAIL_TEXTURE: &str = "PARTICLE_GLOW03";
const ARROW_TRAIL_COUNT: usize = 20;

/// A piece of the trail of the explosive arrow 1004 and of the homing blades 1008 (807
/// `FX_ARROWTRAIL`, `cParticleSystem_arrowtrail`, its start `0x783400` of the variant 0, its run
/// `0x7830A0`, its draw `0x783190`; docs/re/effects.md, "The Wood Elf's arrows' sights", #3131),
/// between its points 0 and 1 (`from`, `to`, the event `0x26`'s, 20 to either side of its place
/// along the arrow's way): twenty glows at once at points at random between them (`0x766200`),
/// each within 3 of its point on each axis, of the size 7 ± 5 shrinking by 8 a second, so dying
/// within 0.25 to 1.5 s, rising at the buoyancy −30 ± 4, each of its own colour (80, 224, 80) ±
/// (64, 31, 64), added whole and not turned, untinted.
pub fn arrow_trail((from, to): ([f32; 3], [f32; 3]), dice: &mut impl Dice) -> Burst {
    let byte = |c: f32| c / 255.0;
    let block = Block {
        buoyancy: spread(-30.0, 4.0),
        size: spread(7.0, 5.0),
        offset: spread([0.0; 3], [3.0; 3]),
        colour: spread(
            [byte(80.0), byte(224.0), byte(80.0)],
            [byte(64.0), byte(31.0), byte(64.0)],
        ),
        ..Block::default()
    };
    let particles = (0..ARROW_TRAIL_COUNT)
        .map(|_| {
            let mut glow = born(&block, 0, dice);
            let t = spread_f32(spread(0.5, 0.5), dice);
            for (k, axis) in glow.place.iter_mut().enumerate() {
                *axis += from[k] + (to[k] - from[k]) * t;
            }
            glow
        })
        .collect();
    Burst {
        texture: ARROW_TRAIL_TEXTURE,
        grid: 1,
        blend: Blend::Whole,
        layer: Layer {
            life: -1.0,
            size: -8.0,
            ..Layer::default()
        },
        ramp: Ramp([[1.0; 4]; 256]),
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The spider arrow's smoke's texture and its puffs.
pub const SPIDER_SMOKE_TEXTURE: &str = "PARTICLE_SMOKE01";
const SPIDER_SMOKE_COUNT: usize = 10;

/// The spider arrow 1006's smoke at the creature it hits (855 `FX_ARACATTACK`,
/// `cParticleSystem_aracattack`, its start `0x78E630`, its run `0x78E550`, its draw `0x78E5C0`;
/// docs/re/effects.md, "The Wood Elf's arrows' sights", #3129): ten puffs at once within
/// (20, 20, 30) of its place, each of the size 20 ± 5, turned at random, moving at most 5 along
/// each axis, swelling by 30 a second and rising ever faster (the buoyancy −30 a second), living
/// 1.275 s in a pale green (127, 195, 127) that darkens to black, added by their alpha and
/// turned, untinted.
pub fn spider_smoke(dice: &mut impl Dice) -> Burst {
    let block = Block {
        size: spread(20.0, 5.0),
        angle: spread(std::f32::consts::PI, std::f32::consts::PI),
        velocity: spread([0.0; 3], [5.0; 3]),
        offset: spread([0.0; 3], [20.0, 20.0, 30.0]),
        ..Block::default()
    };
    let particles = (0..SPIDER_SMOKE_COUNT)
        .map(|_| Particle {
            place: spread_3(block.offset, dice),
            velocity: spread_3(block.velocity, dice),
            buoyancy: 0.0,
            size: spread_f32(block.size, dice),
            life: 255.0,
            angle: spread_f32(block.angle, dice),
            spin: 0.0,
            layer: 0,
            frame: 0,
            colour: [1.0; 3],
        })
        .collect();
    Burst {
        texture: SPIDER_SMOKE_TEXTURE,
        grid: 1,
        blend: Blend::Add,
        layer: Layer {
            buoyancy: -30.0,
            life: -200.0,
            size: 30.0,
            ..Layer::default()
        },
        ramp: Ramp(std::array::from_fn(|i| {
            let i = u16::try_from(i).unwrap_or(255);
            [
                f32::from(i / 2) / 255.0,
                f32::from(196 * i / 256) / 255.0,
                f32::from(i / 2) / 255.0,
                1.0,
            ]
        })),
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}
