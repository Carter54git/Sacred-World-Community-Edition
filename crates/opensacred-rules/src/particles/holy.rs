//! The sights of light and healing: the holy light ([`HolyLight`], [`Column`]), the blades of light
//! ([`Blades`]), the Seraphim's charge ([`SeraCharge`]), the healing ([`HealingSight`]), the
//! burning light ([`BurningLight`]) and the holy conversion ([`HolyConversion`])
//! (docs/re/effects.md, "The holy light", "The blades of light", "The Seraphim's casts", "The
//! healing", "The burning light and the holy conversion").

use super::*;

/// The look of the Seraphim's holy light, `cParticleSystem_holylight` (`SERA_HEILIGES_LICHT`,
/// 804, its start `0x7816A0`, its run `0x781030` and its draw `0x781100`; docs/re/effects.md,
/// "The holy light"), standing at its point for its seconds: a column of light 1,000 high
/// ([`HOLY_COLUMN`]), its ground symbol turning ([`HOLY_SYMBOL_HALF`]), a glow on the ground
/// ([`HOLY_GLOW_HALF`]) and sparks rising ([`HolyLight`]), its column and sparks narrowing as it
/// fades, its light 200.
pub const HOLY_LIGHT_LIGHT: f32 = 200.0;
/// The column (`+0x214C`, `+0x248C`): a cylinder of 12 segments of the radius 7 and the height
/// 1,000, white at its foot and (160, 160, 255) at its top, and two bands across it from 7 out
/// to 17.5 along x, fading to nothing at their outer edges; its alphas, the cylinder's foot's
/// and the bands' inner foot's, its pulse times 112 and 128, the tops' 112 and 128.
pub const HOLY_COLUMN: Column = Column {
    radius: 7.0,
    height: 1_000.0,
    segments: 12,
    band: 17.5,
    foot: [1.0, 1.0, 1.0],
    top: [160.0 / 255.0, 160.0 / 255.0, 1.0],
    alphas: [112.0, 128.0],
    tops: [112.0, 128.0],
};
/// The ground symbol's texture, half side, grey and turn a second (`FX_GROUNDSYMBOL01`), and the
/// glow's texture, half side and colour, both flat quads added whole.
pub const HOLY_SYMBOL_TEXTURE: &str = "FX_GROUNDSYMBOL01";
pub const HOLY_SYMBOL_HALF: f32 = 50.0;
pub const HOLY_SYMBOL_GREY: f32 = 128.0 / 255.0;
pub const HOLY_SYMBOL_TURN: f32 = 0.5;
pub const HOLY_GLOW_TEXTURE: &str = "PARTICLE_GLOW03";
pub const HOLY_GLOW_HALF: f32 = 100.0;
pub const HOLY_GLOW_COLOUR: [f32; 4] = [75.0 / 255.0, 233.0 / 255.0, 247.0 / 255.0, 1.0];
/// The sparks' colour (`+0x2134`, `0x708080F0`), added whole (the flags `0x31`), each spark's own
/// rolled about it by [`HOLY_SPARK_SPREAD`] (`+0x2138`, `0x0F` in each byte; #3155).
pub const HOLY_SPARK_COLOUR: [f32; 4] = [128.0 / 255.0, 128.0 / 255.0, 240.0 / 255.0, 1.0];
pub const HOLY_SPARK_SPREAD: f32 = 15.0 / 255.0;

/// A column of light's measures, the holy light's ([`HOLY_COLUMN`]) and the purgatory's
/// ([`hellfire_column`]): a cylinder of its segments of its radius and height, and two bands
/// across it from its edge out to `band` along x, fading to nothing at their outer edges; its
/// colours at its foot and its top, and its alphas at its foot and its top (out of 255), the
/// cylinder's and the bands' inner edges'.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    pub radius: f32,
    pub height: f32,
    pub segments: u16,
    pub band: f32,
    pub foot: [f32; 3],
    pub top: [f32; 3],
    pub alphas: [f32; 2],
    pub tops: [f32; 2],
}

/// The holy light's pulse at its clock `t` (`+0x20AC`): `0.8 + 0.1 sin 4t`, which its column's
/// alphas take, its cylinder's foot's and its bands' inner foot's ([`HOLY_COLUMN`]).
pub fn holy_pulse(t: f32) -> f32 {
    0.8 + 0.1 * (4.0 * t).sin()
}

/// The holy light's sparks and its fade (`+0x20B0`): from 1 down by `dt / seconds` a run, its
/// column's and its sparks' breadth and its sparks' size; at 0.01 it ends.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HolyLight {
    pub system: System,
    pub fade: f32,
    seconds: f32,
}

/// Its sparks at most (`0x5A0C50`'s count for the type 804).
const HOLY_SPARKS: usize = 50;

impl HolyLight {
    /// The look of a holy light of `seconds`.
    pub fn new(seconds: f32) -> Self {
        Self {
            system: System::new(HOLY_SPARKS),
            fade: 1.0,
            seconds,
        }
    }

    /// Its layer: the life −300 a second, its sparks living 0.85 s.
    fn layer() -> Layer {
        Layer {
            life: -300.0,
            ..Layer::default()
        }
    }

    /// A run of `dt` seconds (`0x781030`): its sparks aged, and new ones every 0.03 s at its place,
    /// rising at a buoyancy of −1,500, of the half side `3.5 ± 1.75` and within 7 along x and y,
    /// both times its fade; its fade down by `dt / seconds`.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let breadth = 7.0 * self.fade;
        let [r, g, b, _] = HOLY_SPARK_COLOUR;
        let block = Block {
            buoyancy: spread(-1_500.0, 0.0),
            size: spread(breadth * 0.5, breadth * 0.25),
            offset: spread([0.0; 3], [breadth, breadth, 0.0]),
            interval: 0.03,
            colour: spread([r, g, b], [HOLY_SPARK_SPREAD; 3]),
            ..Block::default()
        };
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        self.system.emit(&[block], &layers, HOLY_SPARKS, dice);
        if self.seconds > 0.0 {
            self.fade -= dt / self.seconds;
        } else {
            self.fade = 0.0;
        }
    }

    /// Whether it ended: its fade at 0.01 or below.
    pub fn done(&self) -> bool {
        self.fade <= 0.01
    }
}

/// The look of the Seraphim's blades of light, `cParticleSystem_holywall` (814, its start
/// `0x784C90`, its run `0x784630` and its draw `0x7846C0`; docs/re/effects.md, "The blades of
/// light"), which goes with its caster for its seconds: a glow under it ([`BLADES_DISC_TEXTURE`]),
/// a ring of dots of light at its size about it and two spirals of them climbing from the ring
/// and turning ([`Blades`]), and a spark at each spiral's top.
pub const BLADES_DISC_TEXTURE: &str = "PARTICLE_GLOW01";
/// The glow under it: a flat quad of a half side 20 beyond its radius, of (175, 175, 255), laid
/// over by its alpha.
pub const BLADES_DISC_BEYOND: f32 = 20.0;
pub const BLADES_DISC_COLOUR: [f32; 4] = [175.0 / 255.0, 175.0 / 255.0, 1.0, 1.0];
/// Its dots (`+0x20B8`): quads facing the camera of `PARTICLE_GLOW03`, of a half side of 4, their
/// corners' colours (0, 0, 128), (64, 64, 128), (0, 64, 128) and (64, 0, 128) from the bottom
/// left, the top left, the bottom right and the top right, added whole.
pub const BLADES_DOT_TEXTURE: &str = "PARTICLE_GLOW03";
pub const BLADES_DOT_HALF: f32 = 4.0;
pub const BLADES_DOT_COLOURS: [[f32; 4]; 4] = [
    [0.0, 0.0, 128.0 / 255.0, 1.0],
    [64.0 / 255.0, 64.0 / 255.0, 128.0 / 255.0, 1.0],
    [0.0, 64.0 / 255.0, 128.0 / 255.0, 1.0],
    [64.0 / 255.0, 0.0, 128.0 / 255.0, 1.0],
];
/// Its sparks (`+0x2138`): white quads facing the camera of `PARTICLE_SPARK06`, of a half side of
/// 15 and up to 10 more at random at each draw, added whole.
pub const BLADES_SPARK_TEXTURE: &str = "PARTICLE_SPARK06";
pub const BLADES_SPARK_HALF: (f32, f32) = (15.0, 10.0);

/// The blades of light's turn and height (`+0x20A8`, `+0x20AC`).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Blades {
    pub angle: f32,
    pub height: f32,
}

impl Blades {
    /// A run of `dt` seconds (`0x784630`): its turn on by 5 radians a second, its height up by 33
    /// a second to 100.
    pub fn update(&mut self, dt: f32) {
        self.angle = (self.angle + 5.0 * dt) % std::f32::consts::TAU;
        if self.height < 100.0 {
            self.height += 33.0 * dt;
        }
    }

    /// Its dots about its place at the radius `radius`, in its frame, the third coordinate up: 100
    /// on the ring, every 1/50 of a turn (each place twice), then each spiral's 200, from a
    /// quarter turn either side of its turn round twice, one up, one down, to its height.
    pub fn dots(&self, radius: f32) -> Vec<[f32; 3]> {
        let at = |angle: f32, height: f32| [angle.sin() * radius, angle.cos() * radius, height];
        let step = |k: u16| f32::from(k) * 0.005;
        let quarter = std::f32::consts::FRAC_PI_2;
        let turns = 4.0 * std::f32::consts::PI;
        let ring = (0..100_u16).map(|k| at(f32::from(k) * std::f32::consts::TAU / 50.0, 0.0));
        let up = (0..200_u16).map(|k| {
            at(
                step(k) * turns + self.angle + quarter,
                step(k) * self.height,
            )
        });
        let down = (0..200_u16).map(|k| {
            at(
                self.angle - step(k) * turns - quarter,
                step(k) * self.height,
            )
        });
        ring.chain(up).chain(down).collect()
    }

    /// Its two sparks about its place at the radius `radius`: a quarter turn either side of its
    /// turn, at its height.
    pub fn sparks(&self, radius: f32) -> [[f32; 3]; 2] {
        let quarter = std::f32::consts::FRAC_PI_2;
        [self.angle + quarter, self.angle - quarter]
            .map(|angle| [angle.sin() * radius, angle.cos() * radius, self.height])
    }
}

pub const SERA_BOLTS_BONES: [&str; 2] = ["Bip01 L Hand", "Bip01 R Hand"];

/// The Seraphim's charge (844 of 1018): its textures, its glow before its sparks (the style 2)
/// and its sparks and its glow after (the style 4); the glow's colour, (160, 160, 255); the bone
/// it stands at; when its sparks and its light start and when its sparks stop, in seconds from
/// its start (`0x790CE0`); its sparks at most.
pub const SERA_CHARGE_TEXTURES: [&str; 2] = ["PARTICLE_GLOW05", "PARTICLE_SPARK07"];
pub const SERA_CHARGE_GLOW: [f32; 4] = [160.0 / 255.0, 160.0 / 255.0, 1.0, 1.0];
pub const SERA_CHARGE_BONE: &str = "Bip01 R Finger3";
pub const SERA_CHARGE_START: f32 = 3.0;
pub const SERA_CHARGE_SECONDS: f32 = 4.3;
const SERA_CHARGE_SPARKS: usize = 200;

/// A ramp's entry `i` of the life `life` as two shares: `⌊i/2⌋` and `i`.
pub(super) fn ramp_entry(life: f32) -> [f32; 2] {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a life of 0 to 255, rounded down to its entry"
    )]
    let entry = life.clamp(0.0, 255.0) as u8;
    [f32::from(entry / 2) / 255.0, f32::from(entry) / 255.0]
}

/// The Seraphim's charge (844 of 1018, `cParticleSystem_sera_sm_cast`; its start `0x790CE0`, its
/// run `0x790680`, its draw `0x790820`; #1092), made at her right hand's third finger as her BFG
/// starts: for 3 s a glow of `PARTICLE_GLOW05` growing to the half side 21, then until 4.3 s a
/// `PARTICLE_SPARK07` star of the half side 30, sparks of the size 3 every 0.01 s flying out at
/// up to 45 along each axis, standing in the world and pulled toward the finger's place of the
/// moment at 50, shrinking, pale blue fading to black over 0.85 s, and from 3 s its light
/// (0.7, 0.7, 1); past 4.3 s it ends with its last spark; all added whole, untinted.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SeraCharge {
    pub sparks: System,
    clock: f32,
    /// The finger's place in the models' frame at its first run, from which its sparks' places
    /// are taken: none before it, and a save that holds none takes the finger's place at its
    /// next run.
    #[serde(default)]
    from: Option<[f32; 3]>,
    /// The finger's place in the models' frame at its last run.
    #[serde(default)]
    hand: [f32; 3],
}

impl Default for SeraCharge {
    fn default() -> Self {
        Self {
            sparks: System::new(SERA_CHARGE_SPARKS),
            clock: 0.0,
            from: None,
            hand: [0.0; 3],
        }
    }
}

impl SeraCharge {
    /// A run of `dt` seconds, the finger at `hand` in the models' frame: from its start its
    /// sparks age where they stand in the world, pulled toward the finger's place of the moment,
    /// and until its seconds it makes them along the finger's way since its last run (the flags
    /// `0x200`, `0x764760`, `0x7640C0`; docs/re/effects.md, "The charge (1018)"); its clock on
    /// last.
    pub fn update(&mut self, dt: f32, hand: [f32; 3], dice: &mut impl Dice) {
        let from = *self.from.get_or_insert(hand);
        self.hand = hand;
        let at = |place: [f32; 3]| std::array::from_fn(|k| place[k] - from[k]);
        if self.clock >= SERA_CHARGE_START {
            let layers = [Layer {
                life: -300.0,
                size: -0.1,
                pull: 50.0,
                ..Layer::default()
            }];
            self.sparks.update_toward(dt, &layers, at(hand));
            if self.clock <= SERA_CHARGE_SECONDS {
                let block = Block {
                    size: spread(3.0, 0.3),
                    velocity: spread([0.0; 3], [45.0; 3]),
                    interval: 0.01,
                    ..Block::default()
                };
                self.sparks
                    .emit_along(&[block], &layers, SERA_CHARGE_SPARKS, at(hand), dice);
            }
        }
        self.clock += dt;
    }

    /// Its sparks, each with its place from the finger at its last run, in the models' frame:
    /// where it stands in the world from the finger's first place.
    pub fn sparks_at_hand(&self) -> impl Iterator<Item = ([f32; 3], &Particle)> + '_ {
        let from = self.from.unwrap_or(self.hand);
        let shift: [f32; 3] = std::array::from_fn(|k| from[k] - self.hand[k]);
        self.sparks
            .particles
            .iter()
            .map(move |spark| (std::array::from_fn(|k| spark.place[k] + shift[k]), spark))
    }

    /// Its glow, while it charges: its texture of [`SERA_CHARGE_TEXTURES`] and its half side,
    /// `7·t` to 3 s, then 30.
    pub fn glow(&self) -> Option<(usize, f32)> {
        let glow = if self.clock <= SERA_CHARGE_START {
            (0, 7.0 * self.clock)
        } else {
            (1, 30.0)
        };
        (self.clock < SERA_CHARGE_SECONDS).then_some(glow)
    }

    /// Whether its light shines: from its sparks' start on.
    pub fn lit(&self) -> bool {
        self.clock >= SERA_CHARGE_START
    }

    /// Whether it is over: its seconds passed and its last spark gone.
    pub fn done(&self) -> bool {
        self.clock > SERA_CHARGE_SECONDS && self.sparks.particles.is_empty()
    }

    /// A spark's colour at its life, the bolts' ramp's.
    pub fn spark_colour(life: f32) -> [f32; 4] {
        let [half, whole] = ramp_entry(life);
        [half, half, whole, 1.0]
    }
}

/// The healing's sight's texture (784, `cParticleSystem_healing`, its constructor `0x773F30`) and
/// its particles, all made at once.
pub const HEALING_TEXTURE: &str = "PARTICLE_SPARK02";
const HEALING_COUNT: usize = 400;
/// The radius of the ring the healing's sparks are born on about its creature's root.
const HEALING_RING: f32 = 20.0;

/// The colours of the healing's sparks' corners, from the bottom left, the top left, the bottom
/// right and the top right (its start `0x774330`): a hero's red with a pink corner, a creature's
/// pale blue.
pub fn healing_corners(hero: bool) -> [[f32; 4]; 4] {
    let colour = |argb: u32| {
        let [a, r, g, b] = argb.to_be_bytes().map(|c| f32::from(c) / 255.0);
        [r, g, b, a]
    };
    if hero {
        [0xFFFF_0000, 0xFFFF_7F7F, 0xFFFF_0000, 0xFFFF_0000].map(colour)
    } else {
        [colour(0xFF80_80FF); 4]
    }
}

/// The healing's sight (784, `FX_HEALING`, `cParticleSystem_healing`, its start `0x774330`, run
/// `0x773FC0` and draw `0x774120`; #1092): at its first run 400 sparks on a ring of 20 about its
/// creature's root, each turned at random and rising ever faster (a buoyancy of −(80U + 10)),
/// of a size 20 shrinking by 8 a second and turning by 3, living 2.45 s (the life's rate −104),
/// drawn turned and added by their alpha in its corners' colours, whatever their life; it ends
/// with them.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HealingSight {
    pub system: System,
}

impl HealingSight {
    /// Its sparks of the rolls of `dice`, each its angle on the ring, its buoyancy and its turn.
    pub fn new(dice: &mut impl Dice) -> Self {
        let mut system = System::new(HEALING_COUNT);
        system.particles = (0..HEALING_COUNT)
            .map(|_| {
                let at = std::f32::consts::TAU * dice.unit();
                let buoyancy = -(80.0 * dice.unit() + 10.0);
                Particle {
                    place: [HEALING_RING * at.cos(), HEALING_RING * at.sin(), 0.0],
                    velocity: [0.0, 0.0, 2.0],
                    buoyancy,
                    size: 20.0,
                    life: 255.0,
                    angle: std::f32::consts::TAU * dice.unit(),
                    spin: 0.0,
                    layer: 0,
                    frame: 0,
                    colour: [1.0; 3],
                }
            })
            .collect();
        Self { system }
    }

    /// Its layer: the life −104, the size −8 and the angle +3 a second.
    pub fn layer() -> Layer {
        Layer {
            life: -104.0,
            size: -8.0,
            angle: 3.0,
            ..Layer::default()
        }
    }

    /// A run of `dt` seconds.
    pub fn update(&mut self, dt: f32) {
        self.system.update(dt, &[Self::layer()]);
    }

    /// Whether it ended, its last spark gone.
    pub fn done(&self) -> bool {
        self.system.particles.is_empty()
    }
}

/// The level of the heal that the goblin mages' ball gives each creature of its caster's side it
/// lands among, of the spell 7's record (`0x5A7336`): a quarter of its caster's level, at least 1.
pub fn ball_heal_level(caster: u32) -> u32 {
    (caster / 4).max(1)
}

/// The burning light's texture (816, `cParticleSystem_burninglight`, its constructor `0x77F5C0`)
/// and its particles at most.
pub const BURNING_TEXTURE: &str = "PARTICLE_SPARK06";
const BURNING_COUNT: usize = 200;
/// The seconds its sparks burst on a knocked creature, its hold's (`0x531BB6`); a stunned one's
/// are [`STUN_LIGHT`].
pub const BURNING_KNOCKED: f32 = 3.0;
/// The seconds of a light whose event gives none (its `[1]` 0).
const BURNING_LEAST: f32 = 0.5;

/// The burning light about a held creature (816, `FX_BURNINGLIGHT`, its start `0x77FA60`, run
/// `0x77F6B0` and draw `0x77F840`; #1092): the Seraphim's irritation (18), every knock-back and the
/// Dwarf's and the Gladiator's stuns. Until its time, now and then (every 0.01 to 0.2 s) 30 sparks
/// burst together at a point within the creature's half size across and 10 up and down of its
/// neck, falling (a buoyancy of 30), of the size 4 ± 2 shrinking by 2 a second, turned at random,
/// flying ± 17 on each axis, living 1.02 s, left in the world; added by their alpha from a pale
/// blue-white to black; it ends with its last spark.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BurningLight {
    pub system: System,
    clock: f32,
    timer: f32,
    pub(super) seconds: f32,
    spread: f32,
}

impl BurningLight {
    /// A light of `seconds` (0 making 0.5) about a creature of the size `size` (its type's, 50 where
    /// it has none).
    pub fn new(seconds: f32, size: f32) -> Self {
        let size = if size > 0.0 { size } else { 50.0 };
        Self {
            system: System::new(BURNING_COUNT),
            clock: 0.0,
            timer: 0.0,
            seconds: if seconds > 0.0 {
                seconds
            } else {
                BURNING_LEAST
            },
            spread: size / 2.0,
        }
    }

    /// Its layer: the life −250 and the size −2 a second.
    pub fn layer() -> Layer {
        Layer {
            life: -250.0,
            size: -2.0,
            ..Layer::default()
        }
    }

    /// Its ramp: from (0.7, 0.7, 1) to black over its life, opaque.
    pub fn ramp() -> Ramp {
        Ramp::new([0.7, 0.7, 1.0, 1.0], &[([0.0, 0.0, 0.0, 1.0], 256)])
    }

    /// A run of `dt` seconds, none of a frame longer than a second, its creature's neck at `at` in
    /// its frame: until its time each burst's 30 sparks at one point about it, its rolls the next
    /// timer's, then the point's height, its `y` and its `x`.
    pub fn update(&mut self, dt: f32, at: [f32; 3], dice: &mut impl Dice) {
        if dt > 1.0 {
            return;
        }
        self.clock += dt;
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        self.timer -= dt;
        if self.clock >= self.seconds || self.timer >= 0.0 {
            return;
        }
        self.timer = 0.01 + 0.19 * dice.unit();
        let z = 20.0 * dice.unit() - 10.0;
        let y = 2.0 * self.spread * dice.unit() - self.spread;
        let x = 2.0 * self.spread * dice.unit() - self.spread;
        let block = Block {
            buoyancy: spread(30.0, 0.0),
            size: spread(4.0, 2.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0; 3], [17.0; 3]),
            ..Block::default()
        };
        for _ in 0..30 {
            if self.system.particles.len() >= BURNING_COUNT {
                break;
            }
            let mut spark = born(&block, 0, dice);
            spark.place = [at[0] + x, at[1] + y, at[2] + z];
            self.system.particles.push(spark);
        }
    }

    /// Whether it ended: its time past and its last spark gone.
    pub fn done(&self) -> bool {
        self.clock >= self.seconds && self.system.particles.is_empty()
    }
}

/// The holy conversion's texture (806, `cParticleSystem_holyconvert`, its constructor `0x7827D0`),
/// its glows, and the three among them that a larger grey glow doubles.
pub const CONVERSION_TEXTURE: &str = "PARTICLE_GLOW03";
const CONVERSION_GLOWS: u16 = 40;
const CONVERSION_GREYS: [u16; 3] = [10, 20, 30];

/// A glow of the holy conversion: its place in the frame of its creature's head (the head bone's
/// axes), its half side and its colour, added whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConversionGlow {
    pub place: [f32; 3],
    pub half: f32,
    pub colour: [f32; 4],
}

/// The holy conversion's halo (806, `FX_HOLYCONVERT`, its start `0x782EF0`, run `0x782A60` and
/// draw `0x782AD0`; #1092) at a converted creature's head: forty small blue-violet glows on a
/// ring of about 5 centred at (9.6, 2, 0) in the head bone's axes, tilted off the plane across
/// its `x`, three of them doubled by a large grey one; after its time it swells to eleven times
/// its size and fades over a second.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HolyConversion {
    clock: f32,
    seconds: f32,
    scale: f32,
    fade: f32,
}

impl HolyConversion {
    /// A halo of `seconds`.
    pub fn new(seconds: f32) -> Self {
        Self {
            clock: 0.0,
            seconds,
            scale: 1.0,
            fade: 1.0,
        }
    }

    /// A run of `dt` seconds: past its time it swells by 10 a second and fades by 1.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        if self.clock > self.seconds {
            self.scale += 10.0 * dt;
            self.fade = (self.fade - dt).max(0.0);
        }
    }

    /// Whether it ended, faded.
    pub fn done(&self) -> bool {
        self.clock > self.seconds && self.fade <= 0.0
    }

    /// Its glows: each of the forty at `a = 2πi/40` at `(10 − 0.2·(5 cos a + 2), 5 cos a + 2,
    /// 5 sin a)` in the head's frame, a small one of its scale in `(100, 100, 255)` times its fade,
    /// and at the tenth, the twentieth and the thirtieth a large one of eight times its scale in a
    /// grey of 64 times its fade.
    pub fn glows(&self) -> Vec<ConversionGlow> {
        let fade = self.fade;
        let small = [100.0 / 255.0 * fade, 100.0 / 255.0 * fade, fade, 1.0];
        let grey = [
            64.0 / 255.0 * fade,
            64.0 / 255.0 * fade,
            64.0 / 255.0 * fade,
            1.0,
        ];
        let mut glows = Vec::new();
        for i in 0..CONVERSION_GLOWS {
            let a = std::f32::consts::TAU * f32::from(i) / f32::from(CONVERSION_GLOWS);
            let ring = 5.0 * a.cos() + 2.0;
            let place = [10.0 - 0.2 * ring, ring, 5.0 * a.sin()];
            glows.push(ConversionGlow {
                place,
                half: self.scale,
                colour: small,
            });
            if CONVERSION_GREYS.contains(&i) {
                glows.push(ConversionGlow {
                    place,
                    half: 8.0 * self.scale,
                    colour: grey,
                });
            }
        }
        glows
    }
}
