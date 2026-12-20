//! The Daemon's tentacles and the terror sprinters' aura: the rings of runes flat on the ground
//! ([`RuneRing`]), the tentacles' aura and a tentacle at a corpse ([`TentacleAura`], [`Tentacle`])
//! and the terror sprinters' aura ([`TerrorSprinter`]) (docs/re/effects.md, "The tentacles", "The
//! terror sprinters' aura").

use super::*;

/// The tentacles' textures: their tendrils' dots and their runes, `fx_tentacle_rune1` to 15.
pub const TENTACLE_TEXTURE: &str = "particle_glow01";
pub const TENTACLE_RUNES: u8 = 15;
/// The terror sprinters' aura's circle (`Fx_circle03`), its runes (`fx_terrorsp_rune1` to `5`),
/// each segment's rolled `rand() % 5 + 1` (`0x7C1050`), its ring's segments and the mage's light
/// (`0x7C1474`, of the priority 1).
pub const TERROR_CIRCLE: &str = "Fx_circle03";
pub const TERROR_RUNES: u8 = 5;
const TERROR_SEGMENTS: u16 = 20;
pub const TERROR_LIGHT: [f32; 3] = [1.0, 0.1, 1.0];
/// The circle of the mage's aura and of a sprinter's copy: its half side and the bytes `k` and
/// `k′` of its colour `(k, k′, k)` at its whole fade; and its turn a second, in radians (its draw
/// `0x7C11C0`).
const TERROR_CIRCLES: [(f32, f32, f32); 2] = [(40.0, 120.0, 20.0), (25.0, 70.0, 10.0)];
const TERROR_TURN: f32 = -3.2;
/// The ring of runes of the mage's aura and of a sprinter's copy: its middle radius and its half
/// width at its whole fade (its draw `0x7C11C0`).
const TERROR_RINGS: [(f32, f32); 2] = [(34.0, 4.0), (21.0, 2.5)];

/// The name of the terror sprinters' rune `rune`, 1 to 5.
pub fn terror_rune(rune: u8) -> String {
    format!("fx_terrorsp_rune{rune}")
}

/// The look of the terror sprinters' aura (1167, `FX_TERRORSPRINTER`,
/// `cParticleSystem_terrorsprinter`, its constructor `0x7C1050`, start `0x7C1390`, run `0x7C1120`
/// and draw `0x7C11C0`; #2921): about its bearer's feet a circle of `Fx_circle03` added whole in
/// purple, turning at 3.2 radians a second, and over it a still ring of twenty black runes laid
/// over by their alpha, both growing in over half a second, standing for its seconds and shrinking
/// away over half a second; the mage's own (the event's variant 0) larger and lit purple, a
/// sprinter's copy (any other) smaller.
#[derive(Clone, Debug, PartialEq)]
pub struct TerrorSprinter {
    pub runes: Vec<u8>,
    pub copy: bool,
    seconds: f32,
    clock: f32,
    fade: f32,
    phase: u8,
}

impl TerrorSprinter {
    /// A look of `seconds`, a sprinter's `copy` or the mage's own, its runes rolled by `dice`.
    pub fn new(copy: bool, seconds: f32, dice: &mut impl Dice) -> Self {
        let runes = (0..TERROR_SEGMENTS)
            .map(|_| u8::try_from(dice.below(u32::from(TERROR_RUNES))).unwrap_or(0) + 1)
            .collect();
        Self {
            runes,
            copy,
            seconds,
            clock: 0.0,
            fade: 0.0,
            phase: 0,
        }
    }

    /// A run of `dt` seconds (`0x7C1120`): its fade rises by 2 a second past 1, where it stands
    /// until its clock passes its seconds, then falls by 2 a second below 0, where it ends.
    /// Whether it lives.
    pub fn update(&mut self, dt: f32) -> bool {
        self.clock += dt;
        match self.phase {
            0 => {
                self.fade += 2.0 * dt;
                if self.fade > 1.0 {
                    self.fade = 1.0;
                    self.phase = 1;
                }
            }
            1 => {
                if self.clock > self.seconds {
                    self.phase = 2;
                }
            }
            _ => {
                self.fade -= 2.0 * dt;
                if self.fade < 0.0 {
                    self.fade = 0.0;
                    return false;
                }
            }
        }
        true
    }

    /// Its circle (`0x7631E0`, `ONE`, `ONE`): its half side, its turn by [`TERROR_TURN`] a
    /// second and its colour, each byte `⌊k·f⌋` of its purple, `f` its fade ([`TERROR_CIRCLES`],
    /// the mage's or a copy's).
    pub fn circle(&self) -> (f32, f32, [f32; 4]) {
        let (half, bright, dim) = TERROR_CIRCLES[usize::from(self.copy)];
        let [c, d] = [bright, dim].map(|k: f32| (k * self.fade).floor() / 255.0);
        (half, TERROR_TURN * self.clock, [c, d, c, 1.0])
    }

    /// Its ring of runes (`0x7638E0`, black, unturned): its half width about its middle radius
    /// times its fade ([`TERROR_RINGS`], the mage's or a copy's).
    pub fn ring(&self) -> RuneRing {
        let (radius, width) = TERROR_RINGS[usize::from(self.copy)];
        RuneRing {
            inner: radius - width * self.fade,
            outer: radius + width * self.fade,
            segments: TERROR_SEGMENTS,
            turn: 0.0,
        }
    }
}

/// The runes an object of the tentacles rolls, one a segment of its rings, each of the 15 at
/// random (`0x7B0DF0`'s `+0x7CEC`: `rand() % 15 + 1`).
const RUNE_ROLLS: usize = 50;

/// The name of the tentacles' rune `rune`, 1 to 15.
pub fn tentacle_rune(rune: u8) -> String {
    format!("fx_tentacle_rune{rune}")
}

/// A ring of runes flat on the ground (`0x7638E0`): its inner and outer radius, its segments,
/// each of the next of its object's runes from the first, and its turn about the vertical.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuneRing {
    pub inner: f32,
    pub outer: f32,
    pub segments: u16,
    pub turn: f32,
}

impl RuneRing {
    /// Its segments, each its index among its object's runes and its corners in the models'
    /// frame from its centre, at the angles `θ` from `(i − 1)·2π/n` to `i·2π/n` turned by its
    /// turn, `(sin θ, cos θ)` times its radii: the inner corner, the outer, the next outer and
    /// the next inner; the texture's `u` runs along it, its `v` from the outer edge in.
    pub fn segments(&self) -> Vec<(usize, [[f32; 2]; 4])> {
        let n = f32::from(self.segments.max(1));
        let edge = |i: u16, radius: f32| {
            let angle = std::f32::consts::TAU * f32::from(i) / n - self.turn;
            [radius * angle.sin(), radius * angle.cos()]
        };
        (0..self.segments)
            .map(|i| {
                (
                    usize::from(i),
                    [
                        edge(i, self.inner),
                        edge(i, self.outer),
                        edge(i + 1, self.outer),
                        edge(i + 1, self.inner),
                    ],
                )
            })
            .collect()
    }
}

/// An object's runes rolled by `dice`, 1 to 15 each.
fn runes(dice: &mut impl Dice) -> Vec<u8> {
    (0..RUNE_ROLLS)
        .map(|_| u8::try_from(dice.below(u32::from(TENTACLE_RUNES))).unwrap_or(0) + 1)
        .collect()
}

/// The four rings of the tentacles' aura about the Daemon (1013 of the variant 0, `0x7B14F0`):
/// their radii, their segments and their turns in radians a second.
const AURA_RINGS: [(f32, f32, u16, f32); 4] = [
    (25.0, 32.0, 17, -0.873_88),
    (30.0, 39.0, 22, 0.783_45),
    (37.0, 46.0, 27, -0.543_21),
    (44.0, 53.0, 32, 0.376_46),
];
/// The two rings under a tentacle (1013 of the variant 1), at their full size.
const TENTACLE_RINGS: [(f32, f32, u16, f32); 2] =
    [(25.0, 32.0, 17, 0.584_63), (30.0, 39.0, 17, -0.752_35)];
/// A tentacle's tendrils.
const TENDRILS: usize = 5;

/// The rings of `rings` at the clock `t`, their radii times `size`.
fn rune_rings(rings: &[(f32, f32, u16, f32)], t: f32, size: f32) -> Vec<RuneRing> {
    rings
        .iter()
        .map(|&(inner, outer, segments, turn)| RuneRing {
            inner: inner * size,
            outer: outer * size,
            segments,
            turn: turn * t,
        })
        .collect()
}

/// The tentacles' aura about the Daemon (1013, `FX_DAYOFTHETENTACLE`,
/// `cParticleSystem_dayofthetentacle` of the variant 0, its constructor `0x7B0DF0`, start
/// `0x7B1990`, run `0x7B1480` and draw `0x7B14F0`; #1092): four rings of black runes laid over
/// the ground about her feet by their alpha, turning against each other, for her effect's
/// seconds and its sink's second, whole until it ends.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TentacleAura {
    pub runes: Vec<u8>,
    clock: f32,
    left: f32,
}

impl TentacleAura {
    /// An aura of `seconds`, its runes rolled by `dice`.
    pub fn new(seconds: f32, dice: &mut impl Dice) -> Self {
        Self {
            runes: runes(dice),
            clock: 0.0,
            left: seconds + crate::spells::TENTACLE_SINKS,
        }
    }

    /// A run of `dt` seconds.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.left -= dt;
    }

    /// Whether it ended.
    pub fn done(&self) -> bool {
        self.left <= 0.0
    }

    /// Its rings now.
    pub fn rings(&self) -> Vec<RuneRing> {
        rune_rings(&AURA_RINGS, self.clock, 1.0)
    }
}

/// A tentacle at a corpse (1013 of the variant 1, `0x7B0DF0`, `0x7B1990`, `0x7B1480`,
/// `0x7B14F0`; #1092): five tendrils of black dots of [`TENTACLE_TEXTURE`] facing the camera,
/// each a vine scaled from its foot, `(k/128)·(stem + sways)`, so that its dots crowd at its foot
/// and it rises 63 high, its foot `0.2·o` and its tip `1.2·o` from the corpse, `o` its offset of
/// up to 40 along each axis, of the half side `1 + (128 − k)/51.2` from 3.5 to 1, over two rings
/// of black runes turning against each other, all laid over the scene by their alpha. It stands
/// whole for its seconds, then sinks for a second, its dots' half sides falling by 3 a second and
/// its rings shrinking to nothing.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Tentacle {
    pub runes: Vec<u8>,
    vines: Vec<(Vine, [f32; 2])>,
    clock: f32,
    seconds: f32,
    sink: f32,
}

impl Tentacle {
    /// A tentacle that stands `seconds` before it sinks, of the rolls of `dice`: its runes, then
    /// each tendril's vine and its foot's offset, along y first.
    pub fn new(seconds: f32, dice: &mut impl Dice) -> Self {
        let runes = runes(dice);
        let vines = (0..TENDRILS)
            .map(|_| {
                let vine = Vine::new(dice);
                let y = 80.0 * dice.unit() - 40.0;
                let x = 80.0 * dice.unit() - 40.0;
                (vine, [x, y])
            })
            .collect();
        Self {
            runes,
            vines,
            clock: 0.0,
            seconds,
            sink: 0.0,
        }
    }

    /// A run of `dt` seconds (`0x7B1480`): past its seconds its sink falls by 3 a second.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        if self.clock > self.seconds {
            self.sink -= 3.0 * dt;
        }
    }

    /// Whether it ended: sunk below −3.
    pub fn done(&self) -> bool {
        self.sink < -3.0
    }

    /// Its rings now, of their full size times `(sink + 3)/3`.
    pub fn rings(&self) -> Vec<RuneRing> {
        let size = ((self.sink + 3.0) / 3.0).max(0.0);
        rune_rings(&TENTACLE_RINGS, self.clock, size)
    }

    /// Its tendrils' dots, each a centre from the corpse in the models' frame and a half side,
    /// where that is above 0.
    pub fn dots(&self) -> Vec<([f32; 3], f32)> {
        let points = f32::from(VINE_POINTS);
        let mut dots = Vec::new();
        for (vine, [ox, oy]) in &self.vines {
            for k in 0..usize::from(VINE_POINTS) {
                let index = u16::try_from(k).unwrap_or(0);
                let half = 1.0 + f32::from(VINE_POINTS - index) / 51.2 + self.sink;
                if half <= 0.0 {
                    continue;
                }
                let share = f32::from(index) / points;
                let [x, y, z] = vine.stem(k);
                let [sx, sy] = vine.sway(k, self.clock);
                let foot = share + 0.2;
                dots.push((
                    [
                        share * (x + sx) + foot * ox,
                        share * (y + sy) + foot * oy,
                        share * z,
                    ],
                    half,
                ));
            }
        }
        dots
    }
}
