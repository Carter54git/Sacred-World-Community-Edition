//! The bodies' effects: an FX object's hop ([`Hop`]), the body parts of a creature's burst
//! ([`BodyPart`]), the bursts at a body's end ([`BodyEnd`], [`body_end`]), an undead's rings as it
//! rises or changes ([`rise_ring`], [`change_ring`]) and the raised creature's ring ([`Reanimate`])
//! (docs/re/effects.md, "The body parts", "The undead's effects", "The raised creature's ring").

use super::*;

/// The hop of an FX object that the event 9 throws (`0x5A3840`'s case 9, its flight in
/// `0x5A6680` by the system's flag `0x800`; #1935), in the effects' frame: along its horizontal
/// `direction` at `speed·s` of the frame's units a second, `s = (T − t)/T` falling from 1 to 0
/// over its time `T`, at `s·H·|cos ωt|` of the frame's height over the ground, `H` its height and
/// `ω` its rate; each `cos ωt` crossing 0 a bounce; past `T` it lies.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hop {
    direction: [f32; 2],
    lasts: f32,
    height: f32,
    rate: f32,
    speed: f32,
    clock: f32,
}

/// What a hop does in a frame ([`Hop::update`]), in the effects' frame: how far it moves along
/// the ground, how high it is over the ground, whether it bounced and whether it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HopStep {
    pub moved: [f32; 2],
    pub lift: f32,
    pub bounced: bool,
    pub lies: bool,
}

impl Hop {
    /// A hop at the angle `angle` (radians) on the ground, of the time `lasts`, the height
    /// `height`, the rate `rate` and the speed `speed`.
    pub fn new(angle: f32, (lasts, height, rate, speed): (f32, f32, f32, f32)) -> Self {
        Self {
            direction: [angle.cos(), angle.sin()],
            lasts,
            height,
            rate,
            speed,
            clock: 0.0,
        }
    }

    /// The share `s` of its speed and height at its clock, 0 once it lies.
    fn share(&self) -> f32 {
        ((self.lasts - self.clock) / self.lasts).max(0.0)
    }

    /// A frame of `dt` seconds: it moves at the speed of its share before the frame, then its
    /// clock runs and its height follows (`0x5A6680`).
    pub fn update(&mut self, dt: f32) -> HopStep {
        if self.clock >= self.lasts {
            return HopStep {
                moved: [0.0; 2],
                lift: 0.0,
                bounced: false,
                lies: true,
            };
        }
        let step = self.speed * dt * self.share();
        let moved = self.direction.map(|d| d * step);
        let before = (self.clock * self.rate).cos();
        self.clock += dt;
        let after = (self.clock * self.rate).cos();
        let bounced = (before <= 0.0 && after > 0.0) || (before >= 0.0 && after < 0.0);
        HopStep {
            moved,
            lift: self.share() * self.height * after.abs(),
            bounced,
            lies: false,
        }
    }

    /// Turns it about, as it meets a cell that it may not walk on (`0x5A703E`).
    pub fn turn_about(&mut self) {
        self.direction = self.direction.map(|d| -d);
    }
}

/// A body part of a creature's burst under the violence (800, `cParticleSystem_bodyparts`,
/// its start `0x783B50`, its run `0x783900`, its draw `0x7839C0`; #1935): thrown by the event 9
/// ([`Hop`], the speed 300), it turns about two axes at 2 to 4 radians a second each while it
/// flies, trailing [`PARTICLE_CLOUD`] puffs in its burst's colour; it lies 30 to 60 s from its
/// start, then goes.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BodyPart {
    pub hop: Hop,
    turns: [f32; 2],
    rates: [f32; 2],
    ends: f32,
    clock: f32,
    lies: bool,
    /// Its trail's puffs, in the models' frame of the world.
    pub trail: System,
}

/// The trail's texture, the body parts' speed (`+0x98`) and the scale of their models
/// (`0x7839C0`'s `0x6539D0` of 2).
pub const PARTICLE_CLOUD: &str = "PARTICLE_CLOUD01";
const PART_SPEED: f32 = 300.0;
pub const PART_SCALE: f32 = 2.0;
/// The trail's puffs at most (**estimate**: the system's room).
const TRAIL_ROOM: usize = 300;

impl BodyPart {
    /// A part whose hop's height has `rise` added (the event's `+0x28`, its creature's model
    /// height), its rolls by `dice` (`0x5A3840`'s case 9, `0x783B50`).
    pub fn new(rise: f32, dice: &mut impl Dice) -> Self {
        let mut share = || dice.unit();
        let angle = share() * std::f32::consts::TAU;
        let lasts = share() - 0.8 + 1.0;
        let height = share() * 50.0 - 30.0 + rise + 50.0;
        let rate = share() * 6.0 + 6.0;
        let ends = (share() + 1.0) * 30.0;
        let rates = [(share() + 1.0) * 2.0, (share() + 1.0) * 2.0];
        Self {
            hop: Hop::new(angle, (lasts, height, rate, PART_SPEED)),
            turns: [0.0; 2],
            rates,
            ends,
            clock: 0.0,
            lies: false,
            trail: System::new(TRAIL_ROOM),
        }
    }

    /// Its trail's layer: the life falling by 300 a second, the size growing by 15.
    pub fn trail_layer() -> Layer {
        Layer {
            life: -300.0,
            size: 15.0,
            ..Layer::default()
        }
    }

    /// Its trail's block: a buoyancy of 2, the size 3 ± 1, the angle π ± π, the velocity ± 2 and
    /// the place ± 3 along each axis, one every `0.01·f` s by the detail's factor (its system's).
    fn trail_block() -> Block {
        Block {
            buoyancy: spread(2.0, 0.0),
            size: spread(3.0, 1.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0; 3], [2.0; 3]),
            offset: spread([0.0; 3], [3.0; 3]),
            interval: 0.01,
            ..Block::default()
        }
    }

    /// A frame of `dt` seconds (`0x783900`): its clock, its hop's step, and its turns while it
    /// flies.
    pub fn update(&mut self, dt: f32) -> HopStep {
        self.clock += dt;
        let step = self.hop.update(dt);
        if step.lies {
            self.lies = true;
        }
        if !self.lies {
            for (turn, rate) in self.turns.iter_mut().zip(self.rates) {
                *turn += rate * dt;
            }
        }
        step
    }

    /// Its trail a frame of `dt` seconds on, the part now at `to` in the
    /// models' frame: its puffs aged and, while it flies, emitted along that way.
    pub fn trail_on(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = [Self::trail_layer()];
        self.trail.update(dt, &layers);
        if !self.lies {
            let block = Self::trail_block();
            self.trail
                .emit_along(&[block], &layers, TRAIL_ROOM, to, dice);
        }
    }

    /// Its two turns in radians, its model drawn turned about the models' `x` by the first
    /// (`0x653910`) and then about `y` by the second (`0x653850`), at [`PART_SCALE`] times its
    /// size (`0x7839C0`).
    pub fn turns(&self) -> [f32; 2] {
        self.turns
    }

    /// Whether it lies on the ground, its flight over.
    pub fn lies(&self) -> bool {
        self.lies
    }

    /// Whether it goes: past its 30 to 60 s, its trail gone.
    pub fn done(&self) -> bool {
        self.clock > self.ends && self.trail.particles.is_empty()
    }
}

/// The ring of an undead that rises again (781, `TYPE_FX_PUZZLE_SOLVED_V`, its variant 3, the
/// case `0x76D5A3` of the start `0x76D260`; #1261): 75 particles on a ring of 17.5 about the
/// system's place, each rising at 70, the even ones falling back by a buoyancy of 100, of a size
/// of 10 that falls by 8 a second, living 1.275 s (−200), from magenta through blue to a pale
/// blue and to black; `PARTICLE_GLOW03` added to the frame (the flags `0x19`, `0x76CF60`).
pub fn rise_ring() -> Burst {
    let particles = (0..75_u8)
        .map(|k| {
            let angle = f32::from(k) * std::f32::consts::TAU / 75.0;
            Particle {
                place: [angle.cos() * 17.5, angle.sin() * 17.5, 0.0],
                velocity: [0.0, 0.0, 70.0],
                buoyancy: if k % 2 == 0 { 100.0 } else { 0.0 },
                size: 10.0,
                life: 255.0,
                angle: 0.0,
                spin: 0.0,
                layer: 0,
                frame: 0,
                colour: [1.0; 3],
            }
        })
        .collect();
    Burst {
        texture: "PARTICLE_GLOW03",
        grid: 1,
        blend: Blend::Whole,
        layer: Layer {
            life: -200.0,
            size: -8.0,
            ..Layer::default()
        },
        ramp: Ramp::new(
            [0.898, 0.0195, 0.996, 1.0],
            &[
                ([0.0117, 0.422, 0.996, 1.0], 126),
                ([0.0664, 0.621, 0.9375, 0.949], 45),
                ([0.0, 0.0, 0.0, 0.0], 85),
            ],
        ),
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The ring of the Vampiress's change (781, `TYPE_FX_PUZZLE_SOLVED_V`, its variant 2,
/// `0x76D260`): 50 particles on a ring of 17.5 about her, 40 over her place, at the angles of a
/// 50th of a turn, the even ones falling at 70 and the odd rising at 70 (their buoyancy −10), of a
/// size of 25 that falls by 30 a second, living half a second (−512), from (1, 0.5, 0.5) to black;
/// `PARTICLE_SPARK06` added to the frame whole (the flags `0x19`, `0x76CF60`), riding with her
/// (the system flags `0x202`).
pub fn change_ring() -> Burst {
    let particles = (0..50_u8)
        .map(|k| {
            let angle = f32::from(k) * std::f32::consts::TAU / 50.0;
            Particle {
                place: [angle.cos() * 17.5, angle.sin() * 17.5, 40.0],
                velocity: [0.0, 0.0, if k % 2 == 0 { -70.0 } else { 70.0 }],
                buoyancy: -10.0,
                size: 25.0,
                life: 255.0,
                angle: 0.0,
                spin: 0.0,
                layer: 0,
                frame: 0,
                colour: [1.0; 3],
            }
        })
        .collect();
    Burst {
        texture: "PARTICLE_SPARK06",
        grid: 1,
        blend: Blend::Whole,
        layer: Layer {
            life: -512.0,
            size: -30.0,
            ..Layer::default()
        },
        ramp: Ramp::new([1.0, 0.5, 0.5, 1.0], &[([0.0, 0.0, 0.0, 1.0], 256)]),
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The bursts of 781 (`TYPE_FX_PUZZLE_SOLVED_V`, `0x76D260`) at a body's vertices as it ends
/// (#1261, #2514), by the event's variant (`+0x38`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyEnd {
    /// 0: blue-white sparks, of each body that ends in them at once (`undead::AtOnce::Sparks`;
    /// docs/re/fight.md, "The bodies' end"): a ghost's, a crow's, a body's on lava or water among
    /// them.
    Sparks,
    /// 1: black smoke, the Vampiress's raised dead's.
    Smoke,
    /// 4: a pale bone dust, the undead's of the class 5 that vanish (docs/re/fight.md, "The other
    /// deaths of class 5").
    Dust,
    /// 5: a pale green dust, a body's turned to stone.
    Stone,
}

impl BodyEnd {
    /// How many of the body's vertices it takes at most (`0x44FC30`'s and `0x767FB0`'s count,
    /// [`vertex_picks_at_most`]): 500, 250, 150 and 150.
    pub fn count(self) -> usize {
        match self {
            Self::Sparks => 500,
            Self::Smoke => 250,
            Self::Dust | Self::Stone => 150,
        }
    }

    /// Its block (`+0x24C8`), the rest 0: the sparks a buoyancy of −5 ± 5 and a size of 2; the
    /// smoke a size of 10, an angle of π ± π, a velocity of ± 1 along each axis and a frame of
    /// the 2 × 2 grid; the dusts a buoyancy of −20 ± 8 (the bone's) or −16 ± 8 (the stone's), a
    /// size of 10 or 7, an angle of π ± π turning by 0.5 ± 0.2 a second, a velocity of ± 3
    /// along each axis and a frame of the grid.
    fn block(self) -> Block {
        let (buoyancy, size) = match self {
            Self::Sparks => return Self::sparks_block(),
            Self::Smoke => return Self::smoke_block(),
            Self::Dust => (-20.0, 10.0),
            Self::Stone => (-16.0, 7.0),
        };
        Block {
            buoyancy: spread(buoyancy, 8.0),
            size: spread(size, 0.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            spin: spread(0.5, 0.2),
            velocity: spread([0.0; 3], [3.0; 3]),
            frames: 4,
            ..Block::default()
        }
    }

    fn sparks_block() -> Block {
        Block {
            buoyancy: spread(-5.0, 5.0),
            size: spread(2.0, 0.0),
            ..Block::default()
        }
    }

    fn smoke_block() -> Block {
        Block {
            size: spread(10.0, 0.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0; 3], [1.0; 3]),
            frames: 4,
            ..Block::default()
        }
    }
}

/// The burst of 781's variant `end` at a body's points `points` in the system's frame
/// ([`vertex_picks_at_most`] of [`BodyEnd::count`]), one particle at each, at once
/// (`0x767FB0`):
/// - the sparks (0) live 1.7 s (the life's rate −150) and grow by 1 a second, from (0.8, 0.9, 1)
///   to black, `PARTICLE_SPARK06` added whole (the flags `0x19`, `0x76CF60`);
/// - the smoke (1) lives 1.7 s, its buoyancy falling by 1 a second and its angle turning by 1,
///   black at the alpha of its life (the ramp's first four words, which its start clears, the
///   flags `0x106`: `0x02`), `PARTICLE_SMOKE03` of the 2 × 2 grid turned and laid over the frame
///   by its alpha;
/// - the dusts (4, 5) live 2.55 s (−100), their buoyancy falling by 10 a second (they rise ever
///   faster), their size growing by 8 and their angle turning by 1, a pale bone (0.898, 0.836,
///   0.664) or a pale green (0.625, 0.684, 0.625) from an alpha of 0.5 to none,
///   `PARTICLE_SMOKE03` of the grid laid over the frame by its alpha (the flags `0x10C`).
///
/// The dusts keep in their layer the renderer's `wind` of the minute they start in (`+0x24B8`,
/// copied once at the start; [`renderer_wind`]); the sparks and the smoke take none.
pub fn body_end(end: BodyEnd, points: &[[f32; 3]], wind: [f32; 3], dice: &mut impl Dice) -> Burst {
    let block = end.block();
    let particles = points
        .iter()
        .take(end.count())
        .map(|&at| Particle {
            place: at,
            velocity: spread_3(block.velocity, dice),
            buoyancy: spread_f32(block.buoyancy, dice),
            size: spread_f32(block.size, dice),
            life: 255.0,
            angle: spread_f32(block.angle, dice),
            spin: spread_f32(block.spin, dice),
            layer: 0,
            frame: if block.frames > 1 {
                u8::try_from(dice.below(u32::from(block.frames))).unwrap_or(0)
            } else {
                0
            },
            colour: [1.0; 3],
        })
        .collect();
    let dust = |[r, g, b]: [f32; 3]| Ramp::new([r, g, b, 0.5], &[([r, g, b, 0.0], 256)]);
    let (texture, grid, blend, layer, ramp) = match end {
        BodyEnd::Sparks => (
            "PARTICLE_SPARK06",
            1,
            Blend::Whole,
            Layer {
                life: -150.0,
                size: 1.0,
                ..Layer::default()
            },
            Ramp::new([0.8, 0.9, 1.0, 1.0], &[([0.0, 0.0, 0.0, 1.0], 256)]),
        ),
        BodyEnd::Smoke => (
            "PARTICLE_SMOKE03",
            2,
            Blend::Over,
            Layer {
                buoyancy: -1.0,
                life: -150.0,
                angle: 1.0,
                ..Layer::default()
            },
            Ramp::new([0.0, 0.0, 0.0, 1.0], &[([0.0; 4], 256)]),
        ),
        BodyEnd::Dust | BodyEnd::Stone => (
            "PARTICLE_SMOKE03",
            2,
            Blend::Over,
            Layer {
                buoyancy: -10.0,
                life: -100.0,
                size: 8.0,
                angle: 1.0,
                ..Layer::default()
            },
            dust(if end == BodyEnd::Dust {
                [0.898, 0.836, 0.664]
            } else {
                [0.625, 0.684, 0.625]
            }),
        ),
    };
    let layer = match end {
        BodyEnd::Dust | BodyEnd::Stone => layer.blown(wind),
        BodyEnd::Sparks | BodyEnd::Smoke => layer,
    };
    Burst {
        texture,
        grid,
        blend,
        layer,
        ramp,
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}

/// The ring's texture, its quads' share of its particles' sizes, its light, and its particles at
/// most (`0x7AB500`, `0x7AB680`, `0x7AB6F0`).
pub const REANIMATE_TEXTURE: &str = "PARTICLE_LINE01";
pub const REANIMATE_SIZE: f32 = 0.125;
pub const REANIMATE_LIGHT: f32 = 200.0;
const REANIMATE_COUNT: usize = 500;
/// How fast its point turns about its place, in radians a second, and how far from it.
const REANIMATE_TURN: f32 = 10.0;
const REANIMATE_RADIUS: f32 = 25.0;

/// The ring about a creature that a caster raises (924, `FX_REANIMATE`,
/// `cParticleSystem_reanimate`, its constructor `0x7AB500`, its start `0x7AB6F0`, its run
/// `0x7AB590` and its draw `0x7AB680`; the FX event `0x84`): a point that turns once about its
/// place on a circle of 25, at ten radians a second (some 0.63 s), leaves particles of
/// `PARTICLE_LINE01` that stand where they are born, one every 0.004 s at the detail 2, of a size
/// of 40 ± 10 falling by 10 a second, living 2.55 s (−100), a pale blue that rises over the first
/// 10 entries of their life, holds over 200 and fades over the last 46 ([`Reanimate::ramp`]);
/// drawn standing on their feet at an eighth of their size, the ramp's colour added by its alpha
/// (the flags `0x89`); it lights the night by 200 and ends with its last particle.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Reanimate {
    pub system: System,
    angle: f32,
}

impl Default for Reanimate {
    fn default() -> Self {
        Self::new()
    }
}

impl Reanimate {
    /// A ring as it starts, its point at the angle 0.
    pub fn new() -> Self {
        Self {
            system: System::new(REANIMATE_COUNT),
            angle: 0.0,
        }
    }

    fn layer() -> Layer {
        Layer {
            life: -100.0,
            size: -10.0,
            ..Layer::default()
        }
    }

    /// Its block at its point's angle `angle`: its offset on the circle.
    fn block(angle: f32) -> Block {
        let (sin, cos) = angle.sin_cos();
        Block {
            size: spread(40.0, 10.0),
            offset: spread(
                [REANIMATE_RADIUS * cos, REANIMATE_RADIUS * sin, 0.0],
                [0.0; 3],
            ),
            interval: 0.004,
            ..Block::default()
        }
    }

    /// Its ramp (`+0x20AC`): (100, 100, 256) of 256, from nothing to whole over 10 entries,
    /// whole over 200, to nothing over 46.
    pub fn ramp() -> Ramp {
        let blue = |alpha: f32| [100.0 / 256.0, 100.0 / 256.0, 1.0, alpha];
        Ramp::new(
            blue(0.0),
            &[(blue(1.0), 10), (blue(1.0), 200), (blue(0.0), 46)],
        )
    }

    /// A run of `dt` seconds (`0x7AB590`): its particles age, and while its point has not turned
    /// once it leaves new ones from it.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if self.angle < std::f32::consts::TAU {
            let block = Self::block(self.angle);
            self.system.emit(&[block], &layers, REANIMATE_COUNT, dice);
        }
        self.angle += dt * REANIMATE_TURN;
    }

    /// Whether it ended: its turn over and its particles gone.
    pub fn done(&self) -> bool {
        self.angle >= std::f32::consts::TAU && self.system.particles.is_empty()
    }
}
