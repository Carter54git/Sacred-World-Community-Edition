//! The fires and smokes of `cParticleSystem_smoke`: the fires ([`Fire`], [`fire`]), their smokes
//! ([`smoke`]), the magic fire ([`magic_fire`]), the geyser ([`Geyser`], [`geyser`]), and the small
//! fire of the steps and of the breath with its bounce's sparks ([`small_fire`], [`bounce_sparks`])
//! (docs/re/effects.md, "The fires and smokes", "The steps' small fire").

use super::*;

/// How a layer of particles is drawn (docs/re/effects.md, "The billboards"): added to the frame
/// by its alpha (`SRCALPHA`, `ONE`), added whole (`ONE`, `ONE`), or laid over it by its alpha
/// (`SRCALPHA`, `INVSRCALPHA`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Blend {
    Add,
    Whole,
    Over,
}

/// A fire of `cParticleSystem_smoke`: its texture's name, its layers, blocks, ramps and blends,
/// its count of particles and the radius of its light.
#[derive(Clone, Debug, PartialEq)]
pub struct Fire {
    pub texture: &'static str,
    pub layers: Vec<Layer>,
    pub blocks: Vec<Block>,
    pub ramps: Vec<Ramp>,
    /// Each layer's blend, by which the game makes its material.
    pub blends: Vec<Blend>,
    /// The texture's frames along each side: 1 whole, 2 a grid of 2 × 2.
    pub grid: u8,
    pub count: usize,
    pub light: f32,
    /// Whether the light at it tints its colours (the flags' bit `0x40`): the chimneys' smokes and
    /// the geyser's jet darken by night, the fires and the lavas' smokes keep their colours.
    pub tinted: bool,
}

/// The smoke class's particles (`0x76E200`).
pub const SMOKE_PARTICLES: usize = 200;

/// The flame's ramp A: from (254, 243, 131) at an alpha of 90 to (254, 80, 40) opaque over 22
/// entries, to (232, 67, 20) at 229 over 29, to black at 139 over 85, to transparent black over 120.
pub(super) fn flame_ramp() -> Ramp {
    let c = |r: f32, g: f32, b: f32, a: f32| [r / 255.0, g / 255.0, b / 255.0, a / 255.0];
    Ramp::new(
        c(254.0, 243.0, 131.0, 90.0),
        &[
            (c(254.0, 80.0, 40.0, 255.0), 22),
            (c(232.0, 67.0, 20.0, 229.0), 29),
            (c(0.0, 0.0, 0.0, 139.0), 85),
            (c(0.0, 0.0, 0.0, 0.0), 120),
        ],
    )
}

/// The fire smoke's ramp B, its alpha `alpha`: from a grey of 60 at an alpha of 0 to a grey of 33
/// at `alpha` over 110 entries, to transparent black over 146.
pub(super) fn fire_smoke_ramp(alpha: f32) -> Ramp {
    let grey = |g: f32, a: f32| [g / 255.0, g / 255.0, g / 255.0, a];
    Ramp::new(
        grey(60.0, 0.0),
        &[(grey(33.0, alpha), 110), (grey(0.0, 0.0), 146)],
    )
}

/// The fire's smoke's ramp C: from a grey of 159 at an alpha of 0 to a grey of 133 at 80 over
/// 110 entries, to a grey of 100 at 0 over 146.
fn smoke_ramp() -> Ramp {
    let grey = |g: f32, a: f32| [g / 255.0, g / 255.0, g / 255.0, a / 255.0];
    Ramp::new(
        grey(159.0, 0.0),
        &[(grey(133.0, 80.0), 110), (grey(100.0, 0.0), 146)],
    )
}

/// The fire of the smoke class's variant `variant` (the FX event's `+0x38`): 4, 5 and 6 the fire
/// smokes `FX_FI_SMOKE_S`, `_M` and `_L`, 10, 11 and 12 the fires `FX_FIRE_L` of the radii 40,
/// 70 and 100 (docs/re/effects.md, the table of the variants); the others `smoke`'s (the smokes
/// 1 to 3, 8 and 9, the geyser 7 and the magic fire 13), none for a variant outside 1 to 13.
pub fn fire(variant: u8) -> Option<Fire> {
    // The flame's and the smoke's life and growth a second, the flame's and the smoke's sizes, the
    // places' spread along x and y, the velocities' spreads, the smoke's ramp and the light.
    let (lives, sizes, flame_size, smoke_size, place, velocities, smoke, light) = match variant {
        4 => (
            [-200.0, -180.0],
            [15.0, 10.0],
            spread(0.5, 0.2),
            spread(1.0, 0.5),
            [4.0, 0.0],
            [0.2, 0.3],
            fire_smoke_ramp(0.5),
            280.0,
        ),
        5 => (
            [-150.0, -130.0],
            [17.5, 10.0],
            spread(0.75, 0.35),
            spread(2.0, 0.75),
            [9.0, 0.0],
            [0.35, 0.4],
            fire_smoke_ramp(0.77),
            370.0,
        ),
        6 => (
            [-100.0, -80.0],
            [20.0, 10.0],
            spread(1.0, 0.5),
            spread(3.0, 1.0),
            [9.0, 0.0],
            [0.5, 0.5],
            fire_smoke_ramp(1.0),
            530.0,
        ),
        10 => (
            [-200.0, -200.0],
            [8.0, 10.0],
            spread(0.5, 0.2),
            spread(1.0, 0.5),
            [3.5, 1.0],
            [0.2, 0.3],
            smoke_ramp(),
            280.0,
        ),
        11 => (
            [-160.0, -150.0],
            [10.0, 10.0],
            spread(0.75, 0.35),
            spread(2.0, 0.75),
            [7.0, 0.0],
            [0.35, 0.4],
            smoke_ramp(),
            370.0,
        ),
        12 => (
            [-100.0, -100.0],
            [12.0, 12.0],
            spread(1.0, 0.5),
            spread(3.0, 1.0),
            [9.0, 0.0],
            [0.5, 0.5],
            smoke_ramp(),
            530.0,
        ),
        _ => return smoke(variant),
    };
    let layer = |k: usize| Layer {
        life: lives[k],
        size: sizes[k],
        ..Layer::default()
    };
    let block = |buoyancy: Spread<f32>, size: Spread<f32>, velocity: f32| Block {
        buoyancy,
        size,
        velocity: spread([0.0; 3], [velocity; 3]),
        offset: spread([0.0; 3], [place[0], place[1], 0.0]),
        interval: 0.02,
        ..Block::default()
    };
    Some(Fire {
        texture: "particle_fire03",
        layers: vec![layer(0), layer(1)],
        blocks: vec![
            block(spread(-35.0, 34.0), flame_size, velocities[0]),
            block(spread(-35.0, 5.0), smoke_size, velocities[1]),
        ],
        ramps: vec![flame_ramp(), smoke],
        blends: vec![Blend::Add, Blend::Over],
        grid: 1,
        count: SMOKE_PARTICLES,
        light,
        tinted: false,
    })
}

/// How long the steps' small fire emits, in seconds (`0x890918`; [`small_fire`]), after which it
/// lives on until its last particle dies.
pub const SMALL_FIRE_EMITS: f32 = 8.0;
/// The steps' small fire's burnt ground: its quad's half side in the models' units, its texture's
/// frames along each side, and the texture (`FX_GROUNDSTEP`, `0x79F7D0`).
pub const GROUND_HALF: f32 = 50.0;
pub const GROUND_GRID: u8 = 4;
pub const GROUND_TEXTURE: &str = "fx_groundstep";

/// The small fire of `cParticleSystem_smallfire` (`0x79F600`, the type 878, `FX_SMALLFIRE`) of the
/// variant 2, which six pieces of set 23 leave at each of the hero's steps (#1808;
/// docs/re/effects.md, "The steps' small fire"): the smoke class's `FX_FI_SMOKE_L` in its flame,
/// its places spread ± 15 along both axes of the ground, a shorter smoke that spins ± 2, and a
/// light of 150 (`0x79F970`); it emits for [`SMALL_FIRE_EMITS`] seconds.
pub fn small_fire() -> Fire {
    let block = |buoyancy: Spread<f32>, size: Spread<f32>, spin: f32| Block {
        buoyancy,
        size,
        angle: spread(std::f32::consts::PI, std::f32::consts::PI),
        spin: spread(0.0, spin),
        velocity: spread([0.0; 3], [0.5; 3]),
        offset: spread([0.0; 3], [15.0, 15.0, 0.0]),
        interval: 0.02,
        ..Block::default()
    };
    let layer = |life: f32, size: f32| Layer {
        life,
        size,
        ..Layer::default()
    };
    Fire {
        texture: "particle_fire03",
        layers: vec![layer(-100.0, 20.0), layer(-180.0, 10.0)],
        blocks: vec![
            block(spread(-35.0, 34.0), spread(1.0, 0.5), 0.0),
            block(spread(-35.0, 5.0), spread(3.0, 1.0), 2.0),
        ],
        ramps: vec![flame_ramp(), fire_smoke_ramp(0.996_093_75)],
        blends: vec![Blend::Add, Blend::Over],
        grid: 1,
        count: SMOKE_PARTICLES,
        light: 150.0,
        tinted: false,
    }
}

/// The small fire of the variant 1 that the Daemon's breath leaves at each bounce (878 by the FX
/// event `0x65` of the variant 1, `0x5AA5A9`; `0x79F970`; docs/re/effects.md, "The steps' small
/// fire"): as [`small_fire`]'s variant 2 but narrower and shorter, its flame's layer of the life
/// −200 a second and the size +15, its block's size 0.5 ± 0.2, velocity ± 0.2 and places ± 4
/// along the screen's horizontal alone; its smoke of the size 1 ± 0.5, the velocity ± 0.3, the
/// places ± 4 and the spin 0.5, its ramp ending at the alpha 0.496; its light 100.
pub fn breath_small_fire() -> Fire {
    let narrow = |speed: f32| Block {
        velocity: spread([0.0; 3], [speed; 3]),
        offset: spread([0.0; 3], [4.0, 0.0, 0.0]),
        ..Block::default()
    };
    let variant_2 = small_fire();
    let [flame, smoke] = [&variant_2.blocks[0], &variant_2.blocks[1]];
    Fire {
        layers: vec![
            Layer {
                life: -200.0,
                size: 15.0,
                ..Layer::default()
            },
            variant_2.layers[1],
        ],
        blocks: vec![
            Block {
                size: spread(0.5, 0.2),
                ..Block {
                    buoyancy: flame.buoyancy,
                    angle: flame.angle,
                    interval: flame.interval,
                    ..narrow(0.2)
                }
            },
            Block {
                size: spread(1.0, 0.5),
                spin: spread(0.0, 0.5),
                ..Block {
                    buoyancy: smoke.buoyancy,
                    angle: smoke.angle,
                    interval: smoke.interval,
                    ..narrow(0.3)
                }
            },
        ],
        ramps: vec![flame_ramp(), fire_smoke_ramp(0.496_093_75)],
        light: 100.0,
        ..variant_2
    }
}

/// Whether the Daemon's breath bounces between its times `before` and `now` (`0x5A6F46` to
/// `0x5A6FA2`): where `cos ωt` changes its sign, `ω` the hop's rate ([`crate::breath::HOP_RATE`]),
/// at `t = π/2ω + kπ/ω`.
pub fn breath_bounced(before: f32, now: f32) -> bool {
    let rate = crate::breath::HOP_RATE;
    ((rate * before).cos() >= 0.0) != ((rate * now).cos() >= 0.0)
}

/// The sparks that leap where the Daemon's breath bounces (1009, `cParticleSystem_sparks`, its
/// start `0x7AF2E0` of the variant 0; docs/re/effects.md, "The bounce's sparks (1009)"): a burst
/// of 80 of `PARTICLE_SPARK06` within (7, 7, 0) of the place, shot up at (0, 0, 140) ± (30, 30,
/// 60) and falling at a buoyancy of 110 ± 40, of a half side of 7 ± 2 shrinking by 2 a second,
/// living 1.275 s, from a white of 254 to (254, 129, 74) and to black, added whole, its light
/// 200; each rolls an angle, which its draw's flags `0x19` leave out (no turn `0x04`), so that it
/// is drawn unturned.
pub fn bounce_sparks(dice: &mut impl Dice) -> Burst {
    let pi = std::f32::consts::PI;
    let block = Block {
        buoyancy: spread(110.0, 40.0),
        size: spread(7.0, 2.0),
        angle: spread(pi, pi),
        velocity: spread([0.0, 0.0, 140.0], [30.0, 30.0, 60.0]),
        offset: spread([0.0; 3], [7.0, 7.0, 0.0]),
        ..Block::default()
    };
    let particles = (0..BOUNCE_SPARKS)
        .map(|_| unturned(born(&block, 0, dice)))
        .collect();
    let white = 254.0 / 255.0;
    Burst {
        texture: "PARTICLE_SPARK06",
        grid: 1,
        blend: Blend::Whole,
        layer: Layer {
            life: -200.0,
            size: -2.0,
            ..Layer::default()
        },
        ramp: Ramp::new(
            [white, white, white, 0.0],
            &[
                ([white, 129.0 / 255.0, 74.0 / 255.0, 0.0], 100),
                ([0.0; 4], 156),
            ],
        ),
        particles,
        ground: None,
        light: 200.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The bounce's sparks' particles (`0x7AEFC0`), all of its burst.
const BOUNCE_SPARKS: usize = 80;

/// The frame of the steps' small fire's burnt ground at its clock `t` (`0x79F7D0`), of the
/// [`GROUND_GRID`]'s 16: the frames 4 to 0 over the first 0.3 s, as it spreads in, then the frame
/// 0 to 8 s, then the frames 0 to 15 over the ninth second, as it shrinks away; none after.
pub fn ground_frame(t: f32) -> Option<u8> {
    let frame = |x: f32| u8::try_from(crate::fight::whole_part(x * 16.0) % 16).unwrap_or(0);
    if t <= 0.3 {
        Some(frame(0.3 - t))
    } else if t <= SMALL_FIRE_EMITS {
        Some(0)
    } else if t <= SMALL_FIRE_EMITS + 1.0 {
        Some(frame(t - 3.0))
    } else {
        None
    }
}

/// The smokes of the smoke class's variants 1 to 3, the chimneys' `FX_HS_SMOKE_S`, `_M` and `_L`,
/// a grey of 224 at the alpha of the life (the flags `0x146`), and 8 and 9, the lavas'
/// `FX_LV_SMOKE_M` and `_L`, ramp B starting opaque (`0x10C`): one layer of `PARTICLE_SMOKE03`'s
/// 2 × 2 frames, a frame at random, turned and spinning, laid over by its alpha, no light. The
/// variant 7 is [`geyser`]'s and 13 [`magic_fire`]'s; none for another.
fn smoke(variant: u8) -> Option<Fire> {
    let grey = 224.0 / 255.0;
    let fading = || Ramp::new([grey, grey, grey, 1.0], &[([grey, grey, grey, 0.0], 256)]);
    let lava = |alpha: f32| {
        let grey = |g: f32, a: f32| [g / 255.0, g / 255.0, g / 255.0, a];
        Ramp::new(
            grey(60.0, 1.0),
            &[(grey(33.0, alpha), 110), (grey(0.0, 0.0), 146)],
        )
    };
    // The life and the growth a second, the buoyancy, the size, the place's spread, the velocity
    // and its spread, the spin's spread, the interval and the ramp.
    let (life, growth, buoyancy, size, place, velocity, spin, interval, ramp) = match variant {
        1 => (
            -300.0,
            10.0,
            spread(-50.0, 0.0),
            spread(6.0, 2.0),
            [2.0; 3],
            spread([0.0, 0.0, 1.0], [0.3; 3]),
            3.0,
            0.04,
            fading(),
        ),
        2 => (
            -120.0,
            10.0,
            spread(1.5, 0.0),
            spread(5.0, 2.0),
            [2.0; 3],
            spread([0.0, 0.0, 23.0], [2.0; 3]),
            3.0,
            0.1,
            fading(),
        ),
        3 => (
            -75.0,
            8.0,
            spread(2.0, 0.0),
            spread(5.0, 2.0),
            [2.0; 3],
            spread([0.0, 0.0, 30.0], [2.0; 3]),
            3.0,
            0.1,
            fading(),
        ),
        8 => (
            -200.0,
            12.0,
            spread(-35.0, 5.0),
            spread(1.0, 0.75),
            [5.0, 0.0, 0.0],
            spread([0.0; 3], [0.4; 3]),
            1.0,
            0.03,
            lava(0.77),
        ),
        9 => (
            -150.0,
            14.0,
            spread(-35.0, 5.0),
            spread(1.5, 1.0),
            [20.0, 0.0, 0.0],
            spread([0.0; 3], [0.5; 3]),
            2.0,
            0.03,
            lava(1.0),
        ),
        7 => return Some(geyser()),
        13 => return Some(magic_fire()),
        _ => return None,
    };
    Some(Fire {
        texture: "particle_smoke03",
        layers: vec![Layer {
            life,
            size: growth,
            ..Layer::default()
        }],
        blocks: vec![Block {
            buoyancy,
            size,
            spin: spread(0.0, spin),
            velocity,
            offset: spread([0.0; 3], place),
            interval,
            frames: 4,
            ..Block::default()
        }],
        ramps: vec![ramp],
        blends: vec![Blend::Over],
        grid: 2,
        count: SMOKE_PARTICLES,
        light: 0.0,
        // The chimneys' flags `0x146`, the lavas' `0x10C`.
        tinted: variant <= 3,
    })
}

/// The magic fire of the variant 13 (`FX_FIRE_MAGIC`, 904; `0x76E980`, `0x76E2D0`): three layers
/// of `PARTICLE_MULTI02`'s 2 × 2 frames, each particle the frame of its layer, turned at random
/// and added whole (the flags `0x11D`), a light of 230; the system emits every 0.0265 s, each
/// particle of a block by its share of the three blocks' rates (`0x7687F0`):
/// - the specks, of the buoyancy −35 ± 5 (a rise of 35 a second gained each second), of 5,
///   spinning ± 1.5, drifting ± 4 across, every 0.0265 s, living 1.4 s and growing by 11 a
///   second, from white to pink, magenta and teal;
/// - the cloud, of the buoyancy −70, of 5, drifting ± 4 across, every 0.06545 s, living 1 s and
///   growing by 1 a second, from orange to blue;
/// - the star, of 8 ± 0.5, drifting ± 2, every 0.02222 s, living a third of a second, from pink
///   to purple.
///
/// The cloud's and the star's blocks lie 20 up, which the steady emission reads only where the
/// system's very first particle is of the cloud or the star: all but that one are born at the
/// system's place, the stars on the brazier's bowl ([`System::emit`]). The ramps' values are out
/// of 256.
fn magic_fire() -> Fire {
    let c = |r: f32, g: f32, b: f32, a: f32| [r / 256.0, g / 256.0, b / 256.0, a / 256.0];
    let clear = [0.0; 4];
    let layer = |life: f32, size: f32| Layer {
        life,
        size,
        ..Layer::default()
    };
    let block = |buoyancy: Spread<f32>, size: Spread<f32>, drift: [f32; 3], up: f32| Block {
        buoyancy,
        size,
        angle: spread(std::f32::consts::PI, std::f32::consts::PI),
        velocity: spread([0.0; 3], drift),
        offset: spread([0.0, 0.0, up], [0.0; 3]),
        frames: FRAME_OF_LAYER,
        ..Block::default()
    };
    let interval = |block: Block, interval: f32| Block { interval, ..block };
    Fire {
        texture: "particle_multi02",
        layers: vec![layer(-180.0, 11.0), layer(-256.0, 1.0), layer(-768.0, 0.0)],
        blocks: vec![
            Block {
                spin: spread(0.0, 1.5),
                ..interval(
                    block(spread(-35.0, 5.0), spread(5.0, 0.0), [4.0, 4.0, 0.0], 0.0),
                    0.0265,
                )
            },
            interval(
                block(spread(-70.0, 0.0), spread(5.0, 0.0), [4.0, 4.0, 0.0], 20.0),
                0.06545,
            ),
            interval(
                block(spread(0.0, 0.0), spread(8.0, 0.5), [2.0; 3], 20.0),
                0.02222,
            ),
        ],
        ramps: vec![
            Ramp::new(
                c(255.0, 255.0, 255.0, 0.0),
                &[
                    (c(255.0, 205.0, 248.0, 248.0), 20),
                    (c(254.0, 12.0, 223.0, 254.0), 82),
                    (c(39.0, 137.0, 162.0, 158.0), 65),
                    (clear, 45),
                    (clear, 44),
                ],
            ),
            Ramp::new(
                c(255.0, 184.0, 97.0, 255.0),
                &[(c(90.0, 52.0, 253.0, 255.0), 166), (clear, 44), (clear, 46)],
            ),
            Ramp::new(
                c(247.0, 167.0, 245.0, 247.0),
                &[
                    (c(172.0, 9.0, 142.0, 173.0), 110),
                    (clear, 105),
                    (clear, 41),
                ],
            ),
        ],
        blends: vec![Blend::Whole; 3],
        grid: 2,
        count: SMOKE_PARTICLES,
        light: 230.0,
        tinted: false,
    }
}

/// The geyser's jet at rest (the variant 7, `FX_GEYSIR`, the flags `0x46`): one layer of
/// `PARTICLE_WATER01` whole, a blue-white of (208, 212, 228) at the alpha of the life, laid over
/// by its alpha; its drops falling by 100 a second's buoyancy, of 5 ± 1, ± 1 about the system,
/// rising at 40 ± 5 every 0.1 s and living 0.73 s (`0x76E980`, `0x76E2D0`).
fn geyser() -> Fire {
    let [r, g, b] = [208.0 / 255.0, 212.0 / 255.0, 228.0 / 255.0];
    Fire {
        texture: "particle_water01",
        layers: vec![Layer {
            life: -350.0,
            size: 15.0,
            ..Layer::default()
        }],
        blocks: vec![Block {
            buoyancy: spread(100.0, 0.0),
            size: spread(5.0, 1.0),
            velocity: spread([0.0, 0.0, 40.0], [0.0, 0.0, 5.0]),
            offset: spread([0.0; 3], [1.0; 3]),
            interval: 0.1,
            ..Block::default()
        }],
        ramps: vec![Ramp::new([r, g, b, 1.0], &[([r, g, b, 0.0], 256)])],
        blends: vec![Blend::Over],
        grid: 1,
        count: SMOKE_PARTICLES,
        light: 0.0,
        tinted: true,
    }
}

/// A geyser's clock (`+0x2E38`): its jet bursts for a second as the clock runs from 1 to 0, then
/// rests 30 to 100 s (`0x76E2D0`'s case of the variant 7).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geyser {
    pub clock: f32,
}

/// What a geyser's frame asks: its jet at rest, its jet bursting, and whether its burst's sound
/// is to start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jet {
    Rests,
    Bursts { sounds: bool },
}

impl Geyser {
    /// Whether its jet bursts, the second before its clock runs out, while it strikes about it
    /// (the flag `0x400`, `0x76E4AD`; #2518).
    pub fn bursting(&self) -> bool {
        (0.0..1.0).contains(&self.clock)
    }

    /// A geyser as it starts, its first burst 3 to 20 s on (**estimate** for the roll's form).
    pub fn new(dice: &mut impl Dice) -> Self {
        Self {
            clock: 3.0 + 17.0 * dice.unit(),
        }
    }

    /// One frame of `dt` seconds of the geyser of the jet `fire`, `latch` the sound's latch that
    /// every geyser shares (`0x17EEBC8`): the clock run below 0 rests it again 30 to 100 s on and
    /// opens the latch; below 1 its jet bursts upward at 200 and lives longer, its drops every
    /// 0.035 s, its sound starting where the latch is open, which it then closes; else its jet
    /// rests as [`geyser`] makes it.
    pub fn update(
        &mut self,
        dt: f32,
        fire: &mut Fire,
        latch: &mut bool,
        dice: &mut impl Dice,
    ) -> Jet {
        self.clock -= dt;
        let (Some(layer), Some(block)) = (fire.layers.first_mut(), fire.blocks.first_mut()) else {
            return Jet::Rests;
        };
        if self.clock < 0.0 {
            *latch = false;
            self.clock = 30.0 + 70.0 * dice.unit();
            return Jet::Rests;
        }
        block.velocity.value = [0.0, 0.0, 40.0];
        if self.clock < 1.0 {
            block.velocity.value[2] = 200.0;
            layer.life = -75.0;
            block.interval = 0.035;
            let sounds = !*latch;
            *latch = true;
            Jet::Bursts { sounds }
        } else {
            layer.life = -350.0;
            block.interval = 0.1;
            Jet::Rests
        }
    }
}

/// The smoke class's variant of the FX type `kind` that the scripts' `CreateObj` gives it
/// (`0x48907C`): 771, 810 and 811 the chimneys' smokes, 812, 813 and 876 the fire smokes, 879 the
/// geyser, 882 and 881 the lavas' smokes, 886, 885 and 884 the fires, 904 the magic fire
/// (`0x489C3F`).
pub fn fire_variant(kind: u32) -> Option<u8> {
    match kind {
        904 => Some(13),
        879 => Some(7),
        771 => Some(1),
        810 => Some(2),
        811 => Some(3),
        882 => Some(8),
        881 => Some(9),
        812 => Some(4),
        813 => Some(5),
        876 => Some(6),
        886 => Some(10),
        885 => Some(11),
        884 => Some(12),
        _ => None,
    }
}
