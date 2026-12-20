//! The ring of poison and the Daemon's blast: their rings ([`poison_ring`], [`blast_ring`],
//! [`ring_band`]), the poison's twirls ([`poison_twirls`]) and their sparks ([`ring_sparks`],
//! [`blast_sparks`]) (docs/re/effects.md, "The ring of poison", "The Daemon's blast").

use super::*;

/// The look of the Daemon's ring of poison 1101, `cParticleSystem_ringofpoison`
/// (`FX_RINGOFPOISON`, 1008, its start `0x7AF840`, its run `0x7AF550` and its draw `0x7AF650`;
/// docs/re/effects.md, "The ring of poison"), which lies where it was made for 3 s: its burst of
/// sparks ([`ring_sparks`]) and a screen's quake of 30 at its start, its ring spreading over the
/// ground ([`poison_ring`]) and its two twirls turning on it ([`poison_twirls`]), its light 200.
pub const POISON_RING_LIVES: f32 = 3.0;
pub const POISON_RING_LIGHT: f32 = 200.0;
pub const POISON_RING_QUAKE: u32 = 30;
/// The ring's texture, its segments, the twirls' texture and colour (`0xFF41FF42`).
pub const POISON_RING_TEXTURE: &str = "fx_ringofpoison01";
pub const POISON_RING_SEGMENTS: u16 = 50;
pub const POISON_TWIRL_TEXTURE: &str = "Fx_twirl_rays";
pub const POISON_TWIRL_COLOUR: [f32; 4] = [65.0 / 255.0, 1.0, 66.0 / 255.0, 1.0];

/// The ring of poison's ring's spread a second and its colour's bytes (its draw `0x7AF650`: the
/// floats at `0x891024`, and at `0x8910B4` the red and blue, `0x890D2C` the green).
const POISON_RING_RATE: f32 = 150.0;
const POISON_RING_COLOUR: [f32; 3] = [34.0, 128.0, 34.0];

/// The ring of poison's ring at its clock `t` (`0x763530`): flat on the ground, of
/// [`POISON_RING_SEGMENTS`] segments, each the texture's width along it and its height from the
/// inner radius out, added whole, a band spreading at [`POISON_RING_RATE`] in
/// [`POISON_RING_COLOUR`] ([`ring_band`]).
pub fn poison_ring(t: f32) -> Option<(f32, f32, [f32; 4])> {
    ring_band(t, POISON_RING_RATE, POISON_RING_COLOUR)
}

/// The Daemon's blast's ring at its clock `t` (1168, `FX_KAMIKAZE`, `cParticleSystem_kamikaze`,
/// its draw `0x7C1890`; #1092): the ring of poison's band but spreading at its reach `reach` a
/// second (`min(150 + 2·L, 400)`, the event's `+0x44`), of (100, 100, 128).
pub fn blast_ring(t: f32, reach: f32) -> Option<(f32, f32, [f32; 4])> {
    ring_band(t, reach, [100.0, 100.0, 128.0])
}

/// How long a ring's band spreads, in seconds of its clock: none from then ([`ring_band`]); the
/// float at `0x89090C`, which the ring of poison's draw (`0x7AF65E`–`0x7AF6F5`) and the blast's
/// (`0x7C1890`) read.
pub const RING_SPREADS: f32 = 0.75;
/// How long a ring's band holds its whole colour, in seconds, and how fast its share falls after,
/// a second (the floats at `0x891A08` and `0x898B38`, read where [`RING_SPREADS`] is).
const RING_HOLDS: f32 = 0.45;
const RING_FADES: f32 = 10.0 / 3.0;
/// A ring's band's width (the float at `0x890974`, in the ring of poison's draw).
const RING_WIDTH: f32 = 40.0;

/// A ring's band at its clock `t` spreading at `rate` a second, of the bytes `colour` times its
/// share (`0x763530`): from the radius `rate·t` to [`RING_WIDTH`] beyond it, whole to
/// [`RING_HOLDS`] and fading by [`RING_FADES`] a second after; none from [`RING_SPREADS`].
fn ring_band(t: f32, rate: f32, colour: [f32; 3]) -> Option<(f32, f32, [f32; 4])> {
    if !(0.0..RING_SPREADS).contains(&t) {
        return None;
    }
    let share = if t < RING_HOLDS {
        1.0
    } else {
        1.0 - (t - RING_HOLDS) * RING_FADES
    };
    // The bytes rounded toward 0, as `__ftol`.
    let byte = |value: f32| (value * share).trunc() / 255.0;
    let inner = rate * t;
    let [r, g, b] = colour;
    Some((inner, inner + RING_WIDTH, [byte(r), byte(g), byte(b), 1.0]))
}

/// The blast's twirls' colour (`0xFFE0E0FF`); its twirls are the ring of poison's otherwise
/// ([`poison_twirls`]).
pub const BLAST_TWIRL_COLOUR: [f32; 4] = [224.0 / 255.0, 224.0 / 255.0, 1.0, 1.0];

/// The ring of poison's twirls at its clock `t` (`0x7631E0` twice): flat quads at its place of
/// the half sides `100 (1 − (t/3)²)` and `90 (1 − (t/3)²)`, turned by `−1.7 t` and `−1.3 t`
/// radians, of [`POISON_TWIRL_TEXTURE`] in [`POISON_TWIRL_COLOUR`] added whole; none from 3 s.
pub fn poison_twirls(t: f32) -> Option<[(f32, f32); 2]> {
    let share = t / POISON_RING_LIVES;
    if !(0.0..1.0).contains(&share) {
        return None;
    }
    let shrink = 1.0 - share * share;
    Some([(100.0 * shrink, -1.7 * t), (90.0 * shrink, -1.3 * t)])
}

/// The ring of poison's sparks at its start (`0x7AF840`, `0x764760` of the interval 0): its 150
/// particles of `PARTICLE_SPARK06` at once within 7 of its place along x and y, shot up at
/// 150 ± 40 (± 40 across) and falling back at a buoyancy of 180 ± 40, of a half side of 7 ± 2
/// shrinking by 6 a second, living 1.5 s, white for their first 100 entries and fading to black
/// over the rest, added whole (the flags `0x19`), not turned.
pub fn ring_sparks(dice: &mut impl Dice) -> Burst {
    sparks_burst([254.0 / 255.0; 3], dice)
}

/// The blast's sparks at its start (`0x7C1AB0`, `0x7C1790`): the ring of poison's, turning pale
/// blue (0.820, 0.820, 0.996) over their first 100 entries rather than staying white.
pub fn blast_sparks(dice: &mut impl Dice) -> Burst {
    sparks_burst([0.820, 0.820, 0.996], dice)
}

/// A ring's burst of sparks whose colour goes from white to `middle` over 100 entries and to
/// black over the rest.
fn sparks_burst(middle: [f32; 3], dice: &mut impl Dice) -> Burst {
    let block = Block {
        buoyancy: spread(180.0, 40.0),
        size: spread(7.0, 2.0),
        velocity: spread([0.0, 0.0, 150.0], [40.0; 3]),
        offset: spread([0.0; 3], [7.0, 7.0, 0.0]),
        ..Block::default()
    };
    let particles = (0..RING_SPARKS)
        .map(|_| Particle {
            place: spread_3(block.offset, dice),
            velocity: spread_3(block.velocity, dice),
            buoyancy: spread_f32(block.buoyancy, dice),
            size: spread_f32(block.size, dice),
            life: 255.0,
            angle: 0.0,
            spin: 0.0,
            layer: 0,
            frame: 0,
            colour: [1.0; 3],
        })
        .collect();
    let white = [254.0 / 255.0, 254.0 / 255.0, 254.0 / 255.0, 1.0];
    let [r, g, b] = middle;
    Burst {
        texture: "PARTICLE_SPARK06",
        grid: 1,
        blend: Blend::Add,
        layer: Layer {
            life: -170.0,
            size: -6.0,
            ..Layer::default()
        },
        // Its alpha is 0 in the original's, which its source `ONE` does not take.
        ramp: Ramp::new(white, &[([r, g, b, 1.0], 100), ([0.0, 0.0, 0.0, 1.0], 156)]),
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The ring of poison's particles (`0x5A0C50`'s count for the type 1008), all of its burst.
const RING_SPARKS: usize = 150;
