//! The souls: the lost souls ([`LostSoul`]), the dryad ghost, the Daemon's choir ([`Choir`]), the
//! soulcatcher ([`Soulcatcher`]) and the souls homing on it ([`SoulSparks`]) (docs/re/effects.md,
//! "The lost souls", "The dryad ghost", "The choir", "The soulcatcher", "The souls").

use super::*;

/// The look of a soul of the Wood Elf's lost souls 41, `cParticleSystem_lostsouls` (850, its
/// start `0x79D310`, its run `0x79CEB0` and its draw `0x79CFB0`; docs/re/effects.md, "The lost
/// souls"), which goes with its object for its seconds: green dots of `PARTICLE_DOTS01` left
/// behind it from a point that wobbles about its place ([`soul_wobble`]), one every 0.01 s, of a
/// half side of 7 shrinking by 4 a second and spinning at 6 radians a second, fading out over
/// 0.64 s, added by their alpha (the flags `0xD`); and a glow beating once a second at that point
/// ([`soul_glow`]). Its seconds over, it makes no more and ends with its last dot.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LostSoul {
    pub system: System,
    seconds: f32,
    out: bool,
    colour: [f32; 3],
}

/// The dryad ghost (1162, `cParticleSystem_dryad_ghost`, its start `0x7BF3A0`, its run `0x7BF1E0`
/// and its draw `0x7BF2C0`; docs/re/effects.md, "The dryad ghost"), which a sector's fill makes
/// for its dummy ([`crate::undead::DUMMY`], `0x480D40`): a lost soul's look with blue dots ([`LostSoul::dryad_ghost`]),
/// which flies at 120 a second (`+0x98`), turning by 3 radians a second at most (`+0xE0`), at the
/// nearest creature hostile to its dummy within a squared 100,000 (`0x600570`), at its bone 3
/// (`Bip01 Neck`), else hovers 10 over its place (`0x5A7F28`); once a second it strikes every such
/// creature within its size and theirs (`0x5B17AB`), and it loops `HELF_AHNEN_LOOP` (2058).
pub const DRYAD_GHOST: u32 = 1162;
pub const DRYAD_GHOST_SPEED: f32 = 120.0;
pub const DRYAD_GHOST_TURN: f32 = 3.0;
pub const DRYAD_GHOST_LOOKS: f32 = 316.2;
pub const DRYAD_GHOST_HOVER: f32 = 10.0;
pub const DRYAD_GHOST_SIZE: f32 = 50.0;
pub const DRYAD_GHOST_BEAT: f32 = 1.0;
pub const DRYAD_GHOST_LOOP: u32 = 2058;

/// A soul's dots' texture, their particles at most (`0x5A0C50`'s count for the type 850), and its
/// glow's texture (the style 5).
pub const SOUL_TEXTURE: &str = "PARTICLE_DOTS01";
const SOUL_COUNT: usize = 200;
pub const SOUL_GLOW_TEXTURE: &str = "PARTICLE_GLOW03";

/// A beat of a second at the clock `t` (`0x768790`, `0x768600`): from 0 up to 1 over the first
/// 0.3 s of each second, down to 0 over the rest.
pub fn beat(t: f32) -> f32 {
    let phase = t - t.floor();
    if phase < 0.3 {
        phase / 0.3
    } else {
        (1.0 - phase) / 0.7
    }
}

/// The point a soul's dots leave from and its glow lies at, about its place at its clock `t`
/// (`+0x2508`): `5 sin` of 6.58, 6.87 and 7.49 times `t` along each axis.
pub fn soul_wobble(t: f32) -> [f32; 3] {
    [6.58, 6.87, 7.49].map(|rate: f32| 5.0 * (rate * t).sin())
}

/// A soul's glow at its clock `t` (`0x79CFB0`): its half side `20 + 8 b` and its colour
/// (128, 239, 128) plus `b` times (64, 16, 64), `b` its beat ([`beat`]), added whole.
pub fn soul_glow(t: f32) -> (f32, [f32; 4]) {
    let b = beat(t);
    let c = |base: f32, more: f32| (base + more * b).round() / 255.0;
    (
        20.0 + 8.0 * b,
        [c(128.0, 64.0), c(239.0, 16.0), c(128.0, 64.0), 1.0],
    )
}

/// The look of the Daemon's choir 66 on a creature it holds, `cParticleSystem_songsfromhell`
/// (1011, its start `0x7B0200`, its run `0x7B0040` and its draw `0x7B0110`; docs/re/effects.md,
/// "The choir"), which goes with its creature for its seconds: it fades in over its first second,
/// then black wisps of `PARTICLE_GLOW01` rise from within its base of the creature's size over 6
/// along each axis of the ground, one every 0.07 s, of a half side of 6 ± 3 shrinking by 2 a
/// second, rising ever faster by 20 ± 15 a second, living 2.55 s, opaque at every life and laid
/// over by their texture's alpha (the flags 2, [`Choir::WISP`]); and five black discs under it
/// ([`Choir::discs`]). Its seconds over, it
/// makes no more and ends with its last wisp.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Choir {
    pub system: System,
    pub clock: f32,
    /// Its fade (`+0x20B0`), from 0 up to 1 over its first second.
    pub fade: f32,
    /// Its base (`+0x20AC`): its event's `+0x38`, the creature's size (`0x428CE0`), over 6.
    pub base: f32,
    seconds: f32,
}

/// The choir's texture, its wisps at most (`0x5A0C50`'s count for the type 1011), and its discs.
pub const CHOIR_TEXTURE: &str = "PARTICLE_GLOW01";
const CHOIR_COUNT: usize = 150;
const CHOIR_DISCS: u8 = 5;

impl Choir {
    /// A choir on a creature of the size `size` for `seconds` (`0x7B0200`).
    pub fn new(size: f32, seconds: f32) -> Self {
        Self {
            system: System::new(CHOIR_COUNT),
            clock: 0.0,
            fade: 0.0,
            base: size / 6.0,
            seconds,
        }
    }

    /// Its wisps' layer (`+0x20C4`): the life −100 a second and the size −2.
    pub fn layer() -> Layer {
        Layer {
            life: -100.0,
            size: -2.0,
            ..Layer::default()
        }
    }

    /// Its block (`+0x20E4`): the buoyancy −20 ± 15, the size 6 ± 3, within its base along each
    /// axis of the ground, one every 0.07 s at the detail 2.
    fn block(&self) -> Block {
        Block {
            buoyancy: spread(-20.0, 15.0),
            size: spread(6.0, 3.0),
            offset: spread([0.0; 3], [self.base, self.base, 0.0]),
            interval: 0.07,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds (`0x7B0040`): fading in, nothing more; whole, its wisps age and,
    /// while its seconds last, it makes new ones about its place.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        self.clock += dt;
        if self.fade < 1.0 {
            self.fade += dt;
            return;
        }
        self.fade = 1.0;
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if self.clock < self.seconds {
            self.system
                .emit(&[self.block()], &layers, CHOIR_COUNT, dice);
        }
    }

    /// Its object's end: no wisp more, its seconds over.
    pub fn end(&mut self) {
        self.seconds = self.seconds.min(self.clock);
        self.fade = 1.0;
    }

    /// Its wisps' colour: black, opaque at every life, its corners' word `0xFF000000` taking the
    /// life ORed into its alpha byte unchanged (the flags 2; docs/re/effects.md, "The classes'
    /// alphas", #4278).
    pub const WISP: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

    /// Its discs (`0x7631E0`): the `k`-th of five `3 k` over its place, of the half side
    /// `(10 − k)(sin t + b) f`, `t` its clock, `b` its base and `f` its fade, black, laid over
    /// by their alpha.
    pub fn discs(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        (0..CHOIR_DISCS).map(|k| {
            let k = f32::from(k);
            (
                3.0 * k,
                (10.0 - k) * (self.clock.sin() + self.base) * self.fade,
            )
        })
    }

    /// Whether it ended: past its seconds and no wisp alive.
    pub fn done(&self) -> bool {
        self.fade >= 1.0 && self.clock >= self.seconds && self.system.particles.is_empty()
    }
}

impl LostSoul {
    /// A soul for `seconds` (its record's value 1 at its level, `0x79D310`).
    pub fn new(seconds: f32) -> Self {
        Self {
            system: System::new(SOUL_COUNT),
            seconds,
            out: false,
            colour: [60.0, 255.0, 60.0],
        }
    }

    /// A dryad ghost's look ([`DRYAD_GHOST`]): its dots (60, 60, 255) out of 256 (`0x7BF3A0`),
    /// with no seconds of its own, as long as its object lives.
    pub fn dryad_ghost() -> Self {
        Self {
            colour: [60.0, 60.0, 255.0],
            ..Self::new(f32::INFINITY)
        }
    }

    /// Its dots' layer (`+0x24B0`): the life −400 a second and the size −4.
    pub fn layer() -> Layer {
        Layer {
            life: -400.0,
            size: -4.0,
            ..Layer::default()
        }
    }

    /// Its dots' ramp (`+0x20B0`): its colour, (60, 255, 60) out of 256 a soul's, from opaque to
    /// nothing.
    pub fn ramp(&self) -> Ramp {
        let [r, g, b] = self.colour.map(|c| c / 256.0);
        let colour = |alpha: f32| [r, g, b, alpha];
        Ramp::new(colour(255.0 / 256.0), &[(colour(0.0), 256)])
    }

    /// Its block at the clock `t` (`+0x24D0`): the size 7, the angle's speed 6, from its wobbling
    /// point, one every 0.01 s at the detail 2.
    fn block(t: f32) -> Block {
        Block {
            size: spread(7.0, 0.0),
            spin: spread(6.0, 0.0),
            offset: spread(soul_wobble(t), [0.0; 3]),
            interval: 0.01,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds, its place now at `to` in the models' frame
    /// (`0x79CEB0`): its dots age, and while its seconds last it leaves new ones along its way.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if self.out {
            return;
        }
        let block = Self::block(self.system.clock);
        self.system
            .emit_along(&[block], &layers, SOUL_COUNT, to, dice);
        if self.system.clock > self.seconds {
            self.out = true;
        }
    }

    /// Its object's end (`+0x74`'s bit `0x2`): no dot more.
    pub fn end(&mut self) {
        self.out = true;
    }

    /// Whether it ended: out and no dot alive.
    pub fn done(&self) -> bool {
        self.out && self.system.particles.is_empty()
    }
}

/// The Dark Elf's soulcatcher's twirls' and glow's textures (869, `0x76A6D0`), its particles, its
/// height over its bone, and its glow's colour `0xFFFFEF80`.
pub const SOULCATCHER_TEXTURE: &str = "PARTICLE_TWIRL01";
pub const SOULCATCHER_GLOW_TEXTURE: &str = "PARTICLE_SPARK07";
const SOULCATCHER_COUNT: usize = 100;
pub const SOULCATCHER_HIGH: f32 = 40.0;
pub const SOULCATCHER_GLOW: [f32; 4] = [1.0, 239.0 / 255.0, 128.0 / 255.0, 1.0];

/// The Dark Elf's soulcatcher (869, `cParticleSystem_soulcatcher`, `0x76AA40`, `0x76A860`,
/// `0x76A960`): twirls spinning 40 over his neck, four in five of a layer added in gold, one in
/// five of a longer one laid over in black, riding with him; each soul it absorbs swells them by
/// 20, which falls by 13 a second, and lights a pale yellow glow of a half side of twice that.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Soulcatcher {
    pub system: System,
    /// The swelling of its last soul (`+0x29B4`).
    pub pulse: f32,
}

impl Default for Soulcatcher {
    fn default() -> Self {
        Self {
            system: System::new(SOULCATCHER_COUNT),
            pulse: 0.0,
        }
    }
}

impl Soulcatcher {
    /// Its two layers (`+0x28AC`): the gold of the life −500 a second (0.51 s), the black of −250
    /// (1.02 s).
    fn layers() -> [Layer; 2] {
        [-500.0, -250.0].map(|life| Layer {
            life,
            ..Layer::default()
        })
    }

    /// Its two ramps (`+0x20A4`, `+0x24A4`): the gold (0.977, 0.883, 0.1875) and black, each
    /// from nothing to its alpha, 0.25 and 0.996, over 128 entries and back to nothing over 128.
    pub fn ramps() -> [Ramp; 2] {
        [([0.977, 0.883, 0.1875], 0.25), ([0.0; 3], 0.996)].map(|([r, g, b], alpha)| {
            Ramp::new(
                [r, g, b, 0.0],
                &[([r, g, b, alpha], 128), ([r, g, b, 0.0], 128)],
            )
        })
    }

    /// A run of `dt` seconds, its bone at `at` in the models' frame from the place it rides with
    /// (`0x76A860`): its twirls age, its blocks' size is its pulse and 20, its pulse falls by 13
    /// a second, and it makes twirls at 40 over its bone, one every 0.02 s.
    pub fn update(&mut self, dt: f32, at: [f32; 3], dice: &mut impl Dice) {
        let layers = Self::layers();
        self.system.update(dt, &layers);
        let block = Block {
            size: spread(self.pulse + 20.0, 8.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            spin: spread(6.0, 2.0),
            offset: spread([at[0], at[1], at[2] + SOULCATCHER_HIGH], [1.0; 3]),
            interval: 0.02,
            ..Block::default()
        };
        self.pulse = (self.pulse - 13.0 * dt).max(0.0);
        self.system
            .emit(&[block, block], &layers, SOULCATCHER_COUNT, dice);
    }

    /// A soul absorbed (`+0x74`'s bit `0x8`): its pulse 20.
    pub fn absorb(&mut self) {
        self.pulse = 20.0;
    }

    /// Its glow's half side while its pulse lasts (`0x762E10` of the style 4): twice its pulse.
    pub fn glow(&self) -> Option<f32> {
        (self.pulse > 0.0).then_some(2.0 * self.pulse)
    }
}

/// The souls' texture, colour and particles (780, `cParticleSystem_puzzleSolved`, `0x76C930`): its
/// corners' `0x00A0FFB0`, drawn whole.
pub const SOUL_SPARK_TEXTURE: &str = "PARTICLE_SPARK06";
pub const SOUL_COLOUR: [f32; 4] = [160.0 / 255.0, 1.0, 176.0 / 255.0, 1.0];
pub const SOUL_SPARKS: usize = 500;
/// How long a homing soul lives at most, its sparks and its object alike (`0x76C9D0`).
pub const SOUL_SECONDS: f32 = 10.0;

/// A soul homing on a soulcatcher (780, `0x76CD50`, `0x76C9D0`, `0x76CB10` with the flag
/// `0x4000`): the dying creature's figure in pale green sparks, one at each of its vertices it
/// takes, rising and drawn to its place by a pull of 50 that grows by 100 a second, their size 5
/// shrinking by 2 a second, that rate rising by 0.5 a second to 0; where it arrives or a cell
/// stops it they stop and fade out in 1.02 s; it ends past 10 s. Without the flag
/// ([`Self::rising`]) it is a vanishing body's figure.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SoulSparks {
    pub system: System,
    clock: f32,
    pull: f32,
    size: f32,
    life: f32,
    homing: bool,
}

impl SoulSparks {
    /// A soul of sparks at `points` in the models' frame, the first [`SOUL_SPARKS`] of them
    /// (`0x767FB0`).
    pub fn new(points: impl IntoIterator<Item = [f32; 3]>) -> Self {
        let mut system = System::new(SOUL_SPARKS);
        system.particles = points
            .into_iter()
            .take(SOUL_SPARKS)
            .map(|place| Particle {
                place,
                velocity: [0.0; 3],
                buoyancy: -50.0,
                size: 5.0,
                life: 255.0,
                angle: 0.0,
                spin: 0.0,
                layer: 0,
                frame: 0,
                colour: [1.0; 3],
            })
            .collect();
        Self {
            system,
            clock: 0.0,
            pull: 50.0,
            size: -2.0,
            life: 0.0,
            homing: true,
        }
    }

    /// A soul that homes on nothing (780 without the flag `0x4000`, `0x76CDD4`, `0x76CA9D`), the
    /// figure of a body that vanishes as it has lain its time (`0x541491`, #2501): its sparks at
    /// `points` rise, of no pull, their life falling by 100 a second and their size by 2, so that
    /// they are gone in 2.5 s.
    pub fn rising(points: impl IntoIterator<Item = [f32; 3]>) -> Self {
        Self {
            pull: 0.0,
            life: -100.0,
            homing: false,
            ..Self::new(points)
        }
    }

    /// A run of `dt` seconds, its place at `centre` in the models' frame: homing, its pull grows
    /// by 100 a second and its size's rate by 0.5 to 0; its sparks age, drawn toward its place.
    pub fn update(&mut self, dt: f32, centre: [f32; 3]) {
        self.clock += dt;
        if self.homing {
            self.pull += 100.0 * dt;
            self.size = (self.size + 0.5 * dt).min(0.0);
        }
        let layers = [Layer {
            life: self.life,
            size: self.size,
            pull: self.pull,
            ..Layer::default()
        }];
        self.system.update_toward(dt, &layers, centre);
    }

    /// Its arrival, or its stop at a cell (`+0x74`'s bit `0x2`): every spark stops, and they fade
    /// at 250 a second.
    pub fn arrive(&mut self) {
        for spark in &mut self.system.particles {
            spark.velocity = [0.0; 3];
        }
        self.life = -250.0;
    }

    /// Whether it ended: no spark alive, or homing past its 10 s.
    pub fn done(&self) -> bool {
        self.system.particles.is_empty() || self.homing && self.clock > SOUL_SECONDS
    }
}
