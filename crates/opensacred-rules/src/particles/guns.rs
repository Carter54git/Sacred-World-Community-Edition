//! The guns' sights: a gun's fire ([`gunfire_quads`], [`GunfireQuad`]), a shot's impact
//! ([`shoot_impact`]) and the Dwarf's guns' fires at his cannon's muzzle ([`DwarfFire`],
//! [`DwarfFireSight`]) (docs/re/effects.md, "The guns' sights", "The Dwarf's guns' fires").

use super::*;

/// The gun's fire's textures (1172, `cParticleSystem_gunfire`, its constructor `0x7C3200`), one
/// at random for each flash (`rand() % 4`, its start `0x7C3AC0`).
pub const GUNFIRE_TEXTURES: [&str; 4] = [
    "particle_gunfire01",
    "particle_gunfire02",
    "particle_gunfire03",
    "particle_gunfire04",
];
/// How long a flash shows (its run `0x7C38C0`), its world light's radius, and how far along its
/// shot from its place its Direct3D light stands (**hypothesis**: `+0x2C` times 5).
pub const GUNFIRE_LIFE: f32 = 0.1;
pub const GUNFIRE_LIGHT: f32 = 300.0;
pub const GUNFIRE_LIGHT_AHEAD: f32 = 5.0;

/// A quad of the gun's fire in its own frame, the shot along its `y` and its third coordinate
/// its `z`: its corners in order about it, its texture's points (the flame's tip at the texture's
/// top, forward) and its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunfireQuad {
    pub corners: [[f32; 3]; 4],
    pub uvs: [[f32; 2]; 4],
    pub colour: [f32; 4],
}

/// The gun's fire's four quads (its constructor's 24 vertices, `0x7C3200`), lit by their own
/// colours and added whole (`ONE`, `ONE`): a narrow flame of (255, 176, 159), flat (`z` 0) of the
/// half width 5 and upright (`x` 0) of the half height 10, from 2.5 behind its place to 12.5
/// ahead, and about it a wide one of a grey of 160, of the half sides 10, from 5 behind to 25
/// ahead. One corner of its narrow flat quad lies 12.5 behind in the original's table, read as a
/// slip of its 2.5 (**hypothesis**).
pub fn gunfire_quads() -> [GunfireQuad; 4] {
    let warm = [1.0, 176.0 / 255.0, 159.0 / 255.0, 1.0];
    let grey = [160.0 / 255.0, 160.0 / 255.0, 160.0 / 255.0, 0.0];
    let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let flat = |half: f32, (back, ahead): (f32, f32)| {
        [
            [-half, back, 0.0],
            [half, back, 0.0],
            [half, ahead, 0.0],
            [-half, ahead, 0.0],
        ]
    };
    let upright = |half: f32, (back, ahead): (f32, f32)| {
        [
            [0.0, back, -half],
            [0.0, back, half],
            [0.0, ahead, half],
            [0.0, ahead, -half],
        ]
    };
    let narrow = (-2.5, 12.5);
    let wide = (-5.0, 25.0);
    [
        (flat(5.0, narrow), warm),
        (upright(10.0, narrow), warm),
        (flat(10.0, wide), grey),
        (upright(10.0, wide), grey),
    ]
    .map(|(corners, colour)| GunfireQuad {
        corners,
        uvs,
        colour,
    })
}

/// The gun's fire's scale by the gun's type (the event's `+0x38`, its start `0x7C3AC0`): the
/// pistols 1855 2, 1856 0.7 and 1857 1.4, every other gun 1.
pub fn gunfire_scale(gun: Option<u32>) -> f32 {
    match gun {
        Some(1855) => 2.0,
        Some(1856) => 0.7,
        Some(1857) => 1.4,
        _ => 1.0,
    }
}

/// The texture of a flash, by `rand() % 4` (its start `0x7C3AC0`).
pub fn gunfire_texture(dice: &mut impl Dice) -> &'static str {
    let index = usize::try_from(dice.below(4)).unwrap_or(0);
    GUNFIRE_TEXTURES
        .get(index)
        .copied()
        .unwrap_or(GUNFIRE_TEXTURES[0])
}

/// The shot's impact's texture (1151, `cParticleSystem_shoot_impact`, its constructor
/// `0x7B9020`) and its particles (all of its 200 at once).
pub const SHOOT_IMPACT_TEXTURE: &str = "particle_dots03";
const SHOOT_IMPACT_COUNT: usize = 200;

/// A shot's impact at the struck creature along the shot's `direction` (its frame's, the third
/// coordinate up; its start `0x7B9180` and run `0x7B90B0`): every particle at once at its first
/// run, of a buoyancy of 30 ± 5, so that it falls, a size of 5 ± 1 growing by 4 a second, turned
/// by π ± π, the velocity 120 along the shot ± 40 on each axis and the place ± 5, drawn back to
/// its place by 80 a second, living 0.73 s (the life's rate −350); laid over by its alpha, turned
/// and tinted by the night (the flags `0x4C`), in its red ramp (its `+0x3C` 0) from (254, 12, 0)
/// opaque to (164, 3, 0) at 164 over 124 entries, to (137, 3, 0) at 139 over 61 and to nothing
/// over 71; no light.
pub fn shoot_impact(direction: [f32; 3], dice: &mut impl Dice) -> Burst {
    let length = direction.iter().map(|v| v * v).sum::<f32>().sqrt();
    let along: [f32; 3] = if length > f32::EPSILON {
        direction.map(|v| 120.0 * v / length)
    } else {
        [0.0; 3]
    };
    let block = Block {
        buoyancy: spread(30.0, 5.0),
        size: spread(5.0, 1.0),
        angle: spread(std::f32::consts::PI, std::f32::consts::PI),
        velocity: spread(along, [40.0; 3]),
        offset: spread([0.0; 3], [5.0; 3]),
        ..Block::default()
    };
    let particles = (0..SHOOT_IMPACT_COUNT)
        .map(|_| Particle {
            place: spread_3(block.offset, dice),
            velocity: spread_3(block.velocity, dice),
            buoyancy: spread_f32(block.buoyancy, dice),
            size: spread_f32(block.size, dice),
            life: 255.0,
            angle: spread_f32(block.angle, dice),
            spin: 0.0,
            layer: 0,
            frame: 0,
            colour: [1.0; 3],
        })
        .collect();
    let red = |r: f32, g: f32, a: f32| [r / 255.0, g / 255.0, 0.0, a / 255.0];
    Burst {
        texture: SHOOT_IMPACT_TEXTURE,
        grid: 1,
        blend: Blend::Over,
        layer: Layer {
            life: -350.0,
            size: 4.0,
            pull: 80.0,
            ..Layer::default()
        },
        ramp: Ramp::new(
            red(254.0, 12.0, 255.0),
            &[
                (red(164.0, 3.0, 164.0), 124),
                (red(137.0, 3.0, 139.0), 61),
                (red(137.0, 3.0, 0.0), 71),
            ],
        ),
        particles,
        ground: None,
        light: 0.0,
        tinted: true,
        trail: false,
        stream: None,
    }
}

/// The Dwarf's guns' sights at his cannon's muzzle, the bone `canon_fx01` (46): the flamethrower's
/// (1016, `cParticleSystem_dwarf_flamethrower`, its constructor `0x7B34D0`, start `0x7B3870`, run
/// `0x7B35F0` and draw `0x7B37A0`), the cannon's flash (1017, `cParticleSystem_dwarf_shoot`,
/// `0x7B40D0`, `0x7B4480`, `0x7B41B0`, `0x7B4410`) and the mortar's (1018,
/// `cParticleSystem_dwarf_grenade`, `0x7B4CB0`, `0x7B50F0`, `0x7B4DC0`, `0x7B5080`), the last two
/// alike but for their times.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DwarfFire {
    Flamer,
    Shoot,
    Grenade,
}

impl DwarfFire {
    /// Its texture, a 2 × 2 grid whose frame is a particle's layer.
    pub fn texture(self) -> &'static str {
        match self {
            Self::Flamer => "particle_flamethrower",
            Self::Shoot | Self::Grenade => "particle_shoot",
        }
    }
}

/// The flamethrower's smoke's texture.
pub const DWARF_SMOKE_TEXTURE: &str = "particle_smoke04";
/// Their particles at most: the flamethrower's 999, the others' 500.
const DWARF_FLAMER_COUNT: usize = 999;
const DWARF_SHOOT_COUNT: usize = 500;
/// The flamethrower's flames' speed along the muzzle's axis.
const DWARF_FLAMES_SPEED: f32 = 200.0;

/// A colour of a ramp's key, of the original's fractions of 256.
const fn rgba(r: f32, g: f32, b: f32, a: f32) -> [f32; 4] {
    [r, g, b, a]
}

/// The sight of one of the Dwarf's guns ([`DwarfFire`]): its particles in the models' frame, the
/// flamethrower's smoke, its clock, its emission's end and the smoke's.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DwarfFireSight {
    pub kind: DwarfFire,
    pub system: System,
    pub smoke: System,
    clock: f32,
    smoking: bool,
    pub(super) until: f32,
    smoke_until: f32,
}

impl DwarfFireSight {
    /// The sight of `kind` at the clips' rate `rate`: the flamethrower's flames until `3.25/r` and
    /// its smoke until `6.25/r`, the cannon's flash until `0.18/r`, the mortar's 0.15 s.
    pub fn new(kind: DwarfFire, rate: f32) -> Self {
        let rate = rate.max(f32::EPSILON);
        let (count, until, smoke_until) = match kind {
            DwarfFire::Flamer => (DWARF_FLAMER_COUNT, 3.25 / rate, 6.25 / rate),
            DwarfFire::Shoot => (DWARF_SHOOT_COUNT, 0.18 / rate, 0.0),
            DwarfFire::Grenade => (DWARF_SHOOT_COUNT, 0.15, 0.0),
        };
        Self {
            kind,
            system: System::new(count),
            smoke: System::new(DWARF_FLAMER_COUNT),
            clock: 0.0,
            smoking: false,
            until,
            smoke_until,
        }
    }

    /// Its layers, the shots' streaks' wind against `along`: the flamethrower's three flames' of
    /// the life −250 and the sizes +13, +4 and +20 a second; the shots' smoke of −100 and +20,
    /// their sparks of −300 drawn back by 80 a second, their fire of −350 and +17, and their
    /// streaks of −1200 blown back along the shot.
    pub fn layers(&self, along: [f32; 3]) -> Vec<Layer> {
        let layer = |life: f32, size: f32| Layer {
            life,
            size,
            ..Layer::default()
        };
        match self.kind {
            DwarfFire::Flamer => vec![layer(-250.0, 13.0), layer(-250.0, 4.0), layer(-250.0, 20.0)],
            DwarfFire::Shoot | DwarfFire::Grenade => vec![
                layer(-100.0, 20.0),
                Layer {
                    pull: 80.0,
                    ..layer(-300.0, 0.0)
                },
                layer(-350.0, 17.0),
                Layer {
                    wind: along.map(|v| -100.0 * v),
                    ..layer(-1200.0, 0.0)
                },
            ],
        }
    }

    /// The flamethrower's smoke's layer: the life −200 and the size +4 a second.
    fn smoke_layer() -> Layer {
        Layer {
            life: -200.0,
            size: 4.0,
            ..Layer::default()
        }
    }

    /// Its blocks along `along`, each particle of its block's frame: the flamethrower's flames at
    /// 200 along it, of the sizes 2 ± 1, 2 ± 1 and 2 ± 0.7, spinning, every 0.003, 0.001 and 0.001
    /// s; the shots' smoke, sparks, fire and streaks at 25, 100, 15 and 1500 along it, every
    /// 0.001, 0.00007, 0.0006 and 0.0001 s.
    fn blocks(&self, along: [f32; 3]) -> Vec<Block> {
        let at = |speed: f32, spread_by: f32| spread(along.map(|v| speed * v), [spread_by; 3]);
        let block =
            |size: Spread<f32>, spin: Spread<f32>, velocity: Spread<[f32; 3]>, interval| Block {
                size,
                spin,
                velocity,
                interval,
                frames: FRAME_OF_LAYER,
                ..Block::default()
            };
        match self.kind {
            DwarfFire::Flamer => vec![
                block(
                    spread(2.0, 1.0),
                    spread(4.0, 3.0),
                    at(DWARF_FLAMES_SPEED, 5.0),
                    0.003,
                ),
                block(
                    spread(2.0, 1.0),
                    spread(3.0, 3.0),
                    at(DWARF_FLAMES_SPEED, 8.0),
                    0.001,
                ),
                block(
                    spread(2.0, 0.7),
                    spread(3.0, 3.0),
                    at(DWARF_FLAMES_SPEED, 10.0),
                    0.001,
                ),
            ],
            DwarfFire::Shoot | DwarfFire::Grenade => vec![
                Block {
                    buoyancy: spread(-60.0, 20.0),
                    ..block(spread(10.0, 4.0), spread(0.0, 3.0), at(25.0, 5.0), 0.001)
                },
                block(
                    spread(4.0, 1.0),
                    spread(0.0, 0.0),
                    at(100.0, 40.0),
                    0.000_07,
                ),
                Block {
                    offset: spread([0.0; 3], [5.0; 3]),
                    ..block(spread(4.0, 2.0), spread(0.0, 3.0), at(15.0, 7.0), 0.000_6)
                },
                Block {
                    buoyancy: spread(11.0, 10.0),
                    ..block(spread(5.0, 1.0), spread(0.0, 3.0), at(1500.0, 2.0), 0.000_1)
                },
            ],
        }
    }

    /// The flamethrower's smoke's block: rising (a buoyancy of −55 ± 10), of the size 1, spinning
    /// ± 10, every 0.05 s.
    fn smoke_block() -> Block {
        Block {
            buoyancy: spread(-55.0, 10.0),
            size: spread(1.0, 0.0),
            spin: spread(0.0, 10.0),
            velocity: spread([0.0; 3], [1.0; 3]),
            interval: 0.05,
            ..Block::default()
        }
    }

    /// Its ramps, a layer's each, from its birth (`0x763F50`).
    pub fn ramps(&self) -> Vec<Ramp> {
        let grey = |g: f32, a: f32| rgba(g, g, g, a);
        let none = [0.0; 4];
        match self.kind {
            DwarfFire::Flamer => vec![
                Ramp::new(
                    rgba(0.1992, 0.1953, 0.1875, 0.0),
                    &[
                        (rgba(0.2227, 0.1289, 0.0, 0.0), 10),
                        (rgba(0.1797, 0.0586, 0.0625, 0.8867), 10),
                        (rgba(0.0938, 0.0234, 0.0234, 0.1992), 201),
                        (rgba(0.0, 0.0, 0.0, 0.0508), 30),
                        (none, 5),
                    ],
                ),
                Ramp::new(
                    grey(0.2031, 0.0),
                    &[
                        (rgba(0.5312, 0.4609, 0.0078, 0.0), 13),
                        (rgba(0.9766, 0.9258, 0.7852, 0.9961), 13),
                        (rgba(0.9961, 0.957, 0.832, 0.9961), 179),
                        (none, 37),
                        (none, 14),
                    ],
                ),
                Ramp::new(
                    rgba(0.5312, 0.2852, 0.0391, 0.0),
                    &[
                        (rgba(0.5312, 0.2852, 0.0391, 0.0), 10),
                        (rgba(0.5312, 0.2852, 0.0391, 0.5312), 10),
                        (rgba(0.5312, 0.2852, 0.0391, 0.5312), 185),
                        (none, 39),
                        (none, 12),
                    ],
                ),
            ],
            DwarfFire::Shoot | DwarfFire::Grenade => vec![
                Ramp::new(
                    rgba(0.0, 0.0, 0.0, 0.4961),
                    &[(grey(0.1992, 0.4961), 128), (grey(0.1992, 0.0), 128)],
                ),
                Ramp::new(
                    grey(0.9961, 0.9961),
                    &[
                        (rgba(0.9922, 0.3906, 0.0703, 0.9961), 56),
                        (rgba(0.4883, 0.2656, 0.1523, 0.9961), 47),
                        (grey(0.1992, 0.9961), 27),
                        (grey(0.1992, 0.9961), 46),
                        (rgba(0.2266, 0.1992, 0.1992, 0.8086), 14),
                        (rgba(0.8672, 0.2617, 0.2148, 0.6875), 11),
                        (rgba(0.1289, 0.1484, 0.1055, 0.5781), 10),
                        (rgba(0.1406, 0.1523, 0.1094, 0.0), 45),
                    ],
                ),
                Ramp::new(
                    rgba(0.9961, 0.9375, 0.7812, 0.9961),
                    &[
                        (rgba(0.9961, 0.3203, 0.0898, 0.9961), 104),
                        (rgba(0.9961, 0.0, 0.0, 0.4531), 84),
                        (rgba(0.9961, 0.0, 0.0, 0.0), 68),
                    ],
                ),
                Ramp::new(
                    rgba(0.9531, 0.8359, 0.5547, 0.9531),
                    &[
                        (rgba(0.9062, 0.4961, 0.0625, 0.9102), 40),
                        (grey(0.2227, 0.0), 109),
                        (none, 107),
                    ],
                ),
            ],
        }
    }

    /// The flamethrower's smoke's ramp: a grey of 0.117 coming in over 10 entries, to a
    /// translucent black over 160, to nothing over 86.
    pub fn smoke_ramp() -> Ramp {
        Ramp::new(
            rgba(0.1172, 0.1172, 0.1172, 0.0),
            &[
                (rgba(0.1172, 0.1172, 0.1172, 0.9961), 10),
                (rgba(0.0, 0.0, 0.0, 0.9375), 160),
                ([0.0; 4], 86),
            ],
        )
    }

    /// A run of `dt` seconds, its muzzle now at `to` in its frame along `along`: the
    /// flamethrower's flames age and stream along its way until their time, their last gone its
    /// smoke streams there until its own; the shots' particles age, drawn back to `to`, and stream
    /// there until their time.
    pub fn update(&mut self, dt: f32, (to, along): ([f32; 3], [f32; 3]), dice: &mut impl Dice) {
        self.clock += dt;
        let layers = self.layers(along);
        let blocks = self.blocks(along);
        match self.kind {
            DwarfFire::Flamer => {
                self.system.update(dt, &layers);
                if !self.smoking {
                    if self.clock < self.until {
                        self.system
                            .emit_along(&blocks, &layers, DWARF_FLAMER_COUNT, to, dice);
                    } else if self.system.particles.is_empty() {
                        self.smoking = true;
                    }
                }
                if self.smoking {
                    let layers = [Self::smoke_layer()];
                    self.smoke.update(dt, &layers);
                    if self.clock < self.smoke_until {
                        self.smoke.emit_along(
                            &[Self::smoke_block()],
                            &layers,
                            DWARF_FLAMER_COUNT,
                            to,
                            dice,
                        );
                    }
                }
            }
            DwarfFire::Shoot | DwarfFire::Grenade => {
                self.system.update_toward(dt, &layers, to);
                if self.clock < self.until {
                    self.system
                        .emit_along(&blocks, &layers, DWARF_SHOOT_COUNT, to, dice);
                }
            }
        }
    }

    /// Whether its Direct3D light shines: the flamethrower's while its flames live, the shots'
    /// while they stream.
    pub fn lit(&self) -> bool {
        match self.kind {
            DwarfFire::Flamer => !self.smoking,
            DwarfFire::Shoot | DwarfFire::Grenade => self.clock < self.until,
        }
    }

    /// Whether it ended: its time past and its last particle gone, the flamethrower's smoke's too.
    pub fn done(&self) -> bool {
        match self.kind {
            DwarfFire::Flamer => {
                self.smoking && self.clock >= self.smoke_until && self.smoke.particles.is_empty()
            }
            DwarfFire::Shoot | DwarfFire::Grenade => {
                self.clock >= self.until && self.system.particles.is_empty()
            }
        }
    }
}
