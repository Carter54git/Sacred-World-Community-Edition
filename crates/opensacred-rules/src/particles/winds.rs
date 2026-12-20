//! The gust and the battle fog: [`Twister`] and [`battle_fog`] (docs/re/effects.md, "The gust",
//! "The battle fog").

use super::*;

/// The look of the gust 28, `cParticleSystem_twister` (826, its start `0x788D90`, its run
/// `0x7888E0` and its draw `0x788B80`; docs/re/effects.md, "The gust"), on its bearer for its
/// seconds: 250 puffs of `PARTICLE_CLOUD01` circling it in the colour of the ground under it,
/// laid over by their alpha and tinted by the light at it, their column rising to 100 over its
/// first seconds, and once its seconds are over spinning faster and climbing for 2 s more.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Twister {
    pub puffs: Vec<Puff>,
    /// Its column's height (`+0x20AC`), its phase (`+0x20B4`: 0 rising, 1 standing, 2 going),
    /// its clock and its seconds, and how far it has gone in its last phase (`+0x20B0`).
    pub height: f32,
    phase: u8,
    clock: f32,
    seconds: f32,
    gone: f32,
}

/// A puff of the gust: its angle about its bearer, its radius, its share of the column's height,
/// its turn's speed a second, and its quad's angle in the screen's plane.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Puff {
    pub angle: f32,
    pub radius: f32,
    pub share: f32,
    pub spin: f32,
    pub turn: f32,
}

impl Puff {
    /// Its place about its bearer at the column's height `height`, in the systems' frame, the
    /// third coordinate up, and its quad's half side: the radius widening by 0.6 of its share,
    /// the half side `7 (2 share + 1)`.
    pub fn at(&self, height: f32) -> ([f32; 3], f32) {
        let radius = (self.share * 0.6 + 1.0) * self.radius;
        (
            [
                self.angle.cos() * radius,
                self.angle.sin() * radius,
                height * self.share,
            ],
            (self.share * 2.0 + 1.0) * 7.0,
        )
    }
}

/// The gust's puffs (`0x5A0C50`'s count for the type 826).
const TWISTER_PUFFS: usize = 250;

impl Twister {
    /// A gust of `seconds`, its puffs rolled at its first run: their angles of a whole turn,
    /// their radii 30 to 35, their shares the cube of a roll of 0 to 1, their speeds 0.3 to 4
    /// radians a second.
    pub fn new(seconds: f32, dice: &mut impl Dice) -> Self {
        let tau = std::f32::consts::TAU;
        let puffs = (0..TWISTER_PUFFS)
            .map(|_| {
                let angle = dice.unit() * tau;
                let radius = dice.unit() * 5.0 + 30.0;
                let share = dice.unit().powi(3);
                let spin = dice.unit() * 3.7 + 0.3;
                let turn = dice.unit() * tau;
                Puff {
                    angle,
                    radius,
                    share,
                    spin,
                    turn,
                }
            })
            .collect();
        Self {
            puffs,
            height: 0.0,
            phase: 0,
            clock: 0.0,
            seconds,
            gone: 1.0,
        }
    }

    /// A run of `dt` seconds (`0x7888E0`): each puff on about its bearer by its speed, faster by
    /// 6 a second once it goes; its column rising at 30 a second to 100, standing to its
    /// seconds, then climbing at 50 a second for 2 s.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        let tau = std::f32::consts::TAU;
        for puff in &mut self.puffs {
            puff.angle += dt * puff.spin;
            if puff.angle > tau {
                puff.angle -= tau;
            }
            if self.phase == 2 {
                puff.spin += dt * 6.0;
            }
        }
        match self.phase {
            0 => {
                self.height += dt * 30.0;
                if self.height > 100.0 {
                    self.height = 100.0;
                    self.phase = 1;
                }
            }
            1 if self.clock > self.seconds => self.phase = 2,
            2 => {
                self.gone += dt * 0.5;
                self.height += dt * 50.0;
            }
            _ => {}
        }
    }

    /// Whether it ended: 2 s after its seconds.
    pub fn done(&self) -> bool {
        self.gone > 2.0
    }
}

/// The look of the battle fog, `cParticleSystem_battlefog` (868, its start `0x7709F0`, its run
/// `0x770700` and its draw `0x7707D0`; docs/re/effects.md, "The battle fog"), for its seconds: a
/// puff of `PARTICLE_SMOKE03` every 0.3 s within (30, 80) of its place and 50 above it, give or
/// take 50, of a half side of 60 ± 20, turned at random and spinning by up to 0.3 radians a
/// second, a frame of the 2 × 2 at random, living 5.1 s in its ramp, laid over by its alpha and
/// tinted by the light at it; its seconds over, its puffs live out. Its ramp's start by its
/// event's variant (`+0x3C`): 1 a warm grey, 2 a cool one, else a grey of 120 at no alpha.
pub fn battle_fog(variant: u32) -> Fire {
    let c = |r: u32, g: u32, b: u32, a: u32| {
        [r, g, b, a].map(|v| f32::from(u16::try_from(v).unwrap_or(0)) / 256.0)
    };
    let start = match variant {
        1 => c(193, 183, 173, 150),
        2 => c(173, 183, 193, 150),
        _ => c(120, 120, 120, 0),
    };
    let pi = std::f32::consts::PI;
    Fire {
        texture: "PARTICLE_SMOKE03",
        layers: vec![Layer {
            life: -50.0,
            ..Layer::default()
        }],
        blocks: vec![Block {
            buoyancy: spread(0.0, 3.0),
            size: spread(60.0, 20.0),
            angle: spread(pi, pi),
            spin: spread(0.0, 0.3),
            offset: spread([0.0, 0.0, 50.0], [30.0, 80.0, 50.0]),
            interval: 0.3,
            frames: 4,
            ..Block::default()
        }],
        ramps: vec![Ramp::new(
            start,
            &[(c(193, 193, 193, 150), 64), (c(150, 150, 150, 0), 192)],
        )],
        blends: vec![Blend::Over],
        grid: 2,
        count: BATTLE_FOG_COUNT,
        light: 0.0,
        tinted: true,
    }
}

/// The battle fog's particles (`0x5A0C50`'s count for the type 868).
const BATTLE_FOG_COUNT: usize = 100;
