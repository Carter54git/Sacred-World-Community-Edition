//! The blood: its colour ([`blood_colour`]) and who bleeds ([`bleeds`], [`blow_bleeds`]), a blow's
//! bleed and its splashes ([`Bleed`], [`Splashes`]), the parade ([`Parade`]), a body's puddle
//! ([`Puddle`]) and the blood fountain ([`BloodFountain`]) (docs/re/effects.md, "The bleed and the
//! parade", "The blood splashes", "The blood puddle", "The blood fountain").

use super::*;

/// A body's blood puddle (907, `FX_BLOODPUDDLE_BIG`, `cParticleSystem_bloodpuddle_big`; its start
/// `0x76E150`, its run `0x76DE50`, its draw `0x76DF00`; #2516): a square of its texture flat on
/// the ground, unturned, laid over by its alpha in the light's colour, of a half side of
/// `32·√g`; `g` grows from 0.05 by 0.3 a second up to 1 (over 3.17 s), and it holds until 20 s
/// from its start, then its alpha falls from 1 by 1 a second. No particle.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Puddle {
    clock: f32,
    growth: f32,
    fade: f32,
    state: u8,
}

/// A puddle's half side at its full growth, and how long it holds from its start.
const PUDDLE_HALF: f32 = 32.0;
const PUDDLE_HOLDS: f32 = 20.0;

impl Default for Puddle {
    fn default() -> Self {
        Self {
            clock: 0.0,
            growth: 0.05,
            fade: 1.0,
            state: 0,
        }
    }
}

impl Puddle {
    /// A run of `dt` seconds: its clock; growing, then holding past 20 s, then fading.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        match self.state {
            0 => {
                self.growth += 0.3 * dt;
                if self.growth > 1.0 {
                    self.growth = 1.0;
                    self.state = 1;
                }
            }
            1 => {
                if self.clock > PUDDLE_HOLDS {
                    self.state = 2;
                }
            }
            _ => {
                self.fade -= dt;
                if self.fade < 0.0 {
                    self.fade = 0.0;
                    self.state = 3;
                }
            }
        }
    }

    /// Whether it faded away (its alive flag `+0x20B4` cleared).
    pub fn done(&self) -> bool {
        self.state == 3
    }

    /// Its half side.
    pub fn half(&self) -> f32 {
        self.growth.sqrt() * PUDDLE_HALF
    }

    /// Its alpha, of 1, as the colour's byte takes it (`⌊255·fade⌋`).
    pub fn alpha(&self) -> f32 {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "an alpha of 0 to 255, truncated as `__ftol` does"
        )]
        let byte = (255.0 * self.fade.clamp(0.0, 1.0)) as u8;
        f32::from(byte) / 255.0
    }
}

/// The bleed's droplets' texture (772, `cParticleSystem_bleed`, its draw `0x76AFF0`).
pub const BLEED_TEXTURE: &str = "PARTICLE_DOTS03";

/// The colour of a creature's blood (`0x427160`), of 1: by its gib set (`items.pak +0x6F`) green,
/// black, the bones' brown or a pale blue, else red; black for a type outside the categories 2,
/// 3 and `0x20` (`+0x2E`).
pub fn blood_colour(category: u8, gib_set: u8) -> [f32; 3] {
    let [r, g, b]: [u8; 3] = if !matches!(category, 2 | 3 | 0x20) {
        [0, 0, 0]
    } else {
        match gib_set {
            1 => [0, 170, 0],
            2 => [17, 17, 17],
            3 => [115, 86, 35],
            4 => [171, 190, 205],
            _ => [170, 0, 0],
        }
    };
    [r, g, b].map(|c| f32::from(c) / 255.0)
}

/// Whether a blow of `damage` bleeds a creature of the health `most` at its most: one that does
/// damage, a fiftieth of that at least (`0x532617`, `0x549460(1)`).
pub fn blow_bleeds(damage: u32, most: u32) -> bool {
    damage > 0 && f64::from(damage) >= f64::from(most) / 50.0
}

/// The droplets of a bleed at most at once.
const BLEED_COUNT: usize = 50;

/// A blow's bleed (772, `cParticleSystem_bleed`, its start `0x76B060` and run `0x76AEF0`;
/// docs/re/effects.md, "The bleed and the parade"): from about the struck creature's neck, its
/// fifty droplets of its blood spray out sideways in one direction at 50 to 80 a second, falling,
/// tumbling, swelling from 8 to about 14 and fading in 0.43 s, left in the world where they burst
/// as the creature moves on.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Bleed {
    pub system: System,
    burst: Option<Block>,
}

impl Bleed {
    /// A bleed, its direction, its speed and the place it sprays from rolled once.
    pub fn new(dice: &mut impl Dice) -> Self {
        let mut roll = || dice.unit();
        let (angle, speed) = (std::f32::consts::TAU * roll(), 50.0 + 30.0 * roll());
        let offset = [
            roll() * 12.0 - 6.0,
            roll() * 12.0 - 6.0,
            roll() * 30.0 - 30.0,
        ];
        Self {
            system: System::new(BLEED_COUNT),
            burst: Some(Block {
                buoyancy: spread(60.0, 0.0),
                size: spread(8.0, 3.0),
                angle: spread(std::f32::consts::PI, std::f32::consts::PI),
                velocity: spread([speed * angle.cos(), speed * angle.sin(), 0.0], [40.0; 3]),
                offset: spread(offset, [3.0; 3]),
                ..Block::default()
            }),
        }
    }

    /// Its droplets' layer: the life by −600 a second (0.425 s), the size by +15.
    fn layer() -> Layer {
        Layer {
            life: -600.0,
            size: 15.0,
            ..Layer::default()
        }
    }

    /// A run of `dt` seconds: its burst at the first, then its droplets age.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        if let Some(block) = self.burst.take() {
            self.system.burst(&block, BLEED_COUNT, BLEED_COUNT, dice);
            return;
        }
        self.system.update(dt, &[Self::layer()]);
    }

    /// Whether its last droplet is gone.
    pub fn done(&self) -> bool {
        self.burst.is_none() && self.system.particles.is_empty()
    }
}

/// The texture of a blow's blood splashes and the side of its grid of frames (`0x7A58E0`,
/// `0x7A59E0`).
pub const SPLASH_TEXTURE: &str = "FX_BLOB_ALL";
pub const SPLASH_GRID: u8 = 2;
/// The splashes at most at once (`0x5A0C50`'s count for the type 903).
const SPLASH_COUNT: usize = 100;
/// The seconds for which the splashes fall (`0x7A5970`).
const SPLASH_FALLS: f32 = 1.1;

/// Whether a bleed of a creature of the gib set `gib_set` leaves its splashes on the ground as
/// it ends (`0x76AEF0`): every set but 3 and 4; the setting `VIOLENCE` aside (`0x5B34A8`).
pub fn bleed_splashes(gib_set: u8) -> bool {
    !matches!(gib_set, 3 | 4)
}

/// Where a bleed's splashes lie from its place, in whole units of the world along the cells' `x`
/// and `y` (#2777): the bleed rolls two offsets of `U·30 − 15`, the one along `y` first
/// (`0x76AEF0`), and the action that makes the splashes adds each, truncated, to the bleed's
/// object's place (`0x5B34E3`); −14 to 14, and 15 either way at a roll's very end.
pub fn splash_offset(dice: &mut impl Dice) -> [f32; 2] {
    let mut roll = || {
        let unit = dice.unit();
        (unit * 30.0 - 15.0).trunc()
    };
    let y = roll();
    [roll(), y]
}

/// A blow's blood splashes on the ground (903, `FX_BLOODPUDDLE`, `cParticleSystem_bloodpuddle`,
/// its start `0x7A5C30`, run `0x7A5970` and draw `0x7A59E0`; #2773; docs/re/effects.md, "The
/// blood splashes"): for 1.1 s a blob falls every 0.04 s (the `DETAILLEVEL` 2's) within 25 of
/// its place along the ground's two axes, of a half side of 3 ± 2, turned at random, of one of
/// the texture's four frames at random, still; each lies 12.75 s (−20), in the blood's colour,
/// whole for its first 220 parts of 256 and fading over the last 36.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Splashes {
    pub system: System,
    pub ramp: Ramp,
}

impl Splashes {
    /// The splashes of the blood `colour`.
    pub fn new([r, g, b]: [f32; 3]) -> Self {
        Self {
            system: System::new(SPLASH_COUNT),
            ramp: Ramp::new(
                [r, g, b, 1.0],
                &[([r, g, b, 1.0], 220), ([r, g, b, 0.0], 36)],
            ),
        }
    }

    /// The blobs' layer: the life by −20 a second.
    fn layer() -> Layer {
        Layer {
            life: -20.0,
            ..Layer::default()
        }
    }

    /// The blobs' block (the FX event's `+0x38`, 25, its spread along the ground).
    fn block() -> Block {
        Block {
            size: spread(3.0, 2.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            offset: spread([0.0; 3], [25.0, 25.0, 0.0]),
            interval: 0.04,
            frames: 4,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds: its blobs age, and new ones fall while its clock is below 1.1 s.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        let falling = self.system.clock < SPLASH_FALLS;
        self.system.update(dt, &layers);
        if falling {
            self.system
                .emit(&[Self::block()], &layers, SPLASH_COUNT, dice);
        }
    }

    /// Whether they fell and the last is gone.
    pub fn done(&self) -> bool {
        self.system.clock >= SPLASH_FALLS && self.system.particles.is_empty()
    }
}

/// The parade's streaks, the colours of their five points from the head (`0x76C150`).
pub const PARADE_STREAKS: usize = 10;
pub const PARADE_COLOURS: [[f32; 4]; 5] = [
    [240.0 / 255.0, 209.0 / 255.0, 0.0, 1.0],
    [240.0 / 255.0, 209.0 / 255.0, 0.0, 1.0],
    [208.0 / 255.0, 177.0 / 255.0, 0.0, 191.0 / 255.0],
    [176.0 / 255.0, 145.0 / 255.0, 0.0, 127.0 / 255.0],
    [144.0 / 255.0, 113.0 / 255.0, 0.0, 63.0 / 255.0],
];
/// The streaks' speed, their drag a second, their life's fall a second and their points' places
/// along them (`0x76C2F0`).
const PARADE_SPEED: f32 = 350.0;
const PARADE_DRAG: f32 = 4.0;
const PARADE_FADE: f32 = 1000.0;
const PARADE_POINTS: [f32; 5] = [20.0, 15.0, 10.0, 5.0, 0.0];

/// A blow of no damage's parade (773, `cParticleSystem_parade`, its run `0x76C2F0` and draw
/// `0x76C630`; docs/re/effects.md, "The bleed and the parade"): ten thin golden streaks, bright at
/// their heads, burst from about the struck creature's neck, slowing, gone in a quarter of a
/// second. Each streak's five points, from its head, in the system's frame.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Parade {
    pub streaks: Vec<[[f32; 3]; 5]>,
    velocities: Vec<[f32; 3]>,
    life: f32,
}

impl Parade {
    /// A parade, its streaks along `normalise(d ± 0.2)` about `d = normalise(cos φ, sin φ, 4)`,
    /// `φ` rolled.
    pub fn new(dice: &mut impl Dice) -> Self {
        let mut roll = || dice.unit();
        let normalise = |v: [f32; 3]| {
            let length = v
                .iter()
                .map(|c| c * c)
                .sum::<f32>()
                .sqrt()
                .max(f32::EPSILON);
            v.map(|c| c / length)
        };
        let angle = std::f32::consts::TAU * roll();
        let d = normalise([angle.cos(), angle.sin(), 4.0]);
        let (mut streaks, mut velocities) = (Vec::new(), Vec::new());
        for _ in 0..PARADE_STREAKS {
            let e = normalise(std::array::from_fn(|k| d[k] + (roll() * 0.4 - 0.2)));
            streaks.push(PARADE_POINTS.map(|along| e.map(|c| c * along)));
            velocities.push(e.map(|c| c * PARADE_SPEED));
        }
        Self {
            streaks,
            velocities,
            life: 255.0,
        }
    }

    /// A run of `dt` seconds: each point moves by its streak's velocity, which loses `4 dt` of
    /// itself; the life falls by 1,000 a second.
    pub fn update(&mut self, dt: f32) {
        for (streak, velocity) in self.streaks.iter_mut().zip(&mut self.velocities) {
            for point in streak.iter_mut() {
                for k in 0..3 {
                    point[k] += velocity[k] * dt;
                }
            }
            *velocity = velocity.map(|c| c - c * PARADE_DRAG * dt);
        }
        self.life -= PARADE_FADE * dt;
    }

    /// Whether its streaks are gone (0.255 s).
    pub fn done(&self) -> bool {
        self.life <= 0.0
    }
}

/// The bone the hand of god and the heroism stand at (the event's `+0x38` 22).
pub const GLAD_BONE: &str = "Bip01 R Finger3";

/// The blood fountain's texture and the sounds of its start (`BLEEDING01` and `02`, `0x77BD60`).
pub const BLOOD_TEXTURE: &str = "particle_dots03";
pub const BLOOD_SOUNDS: [u32; 2] = [710, 711];
/// Its particles at most (`0x5A0C50`).
const BLOOD_COUNT: usize = 400;
/// The blood's speed out of its bone at the fountain's whole strength, how long that strength
/// holds and how fast it falls after (`0x77BA90`).
const BLOOD_SPEED: f32 = 35.0;
const BLOOD_HOLDS: f32 = 5.0;
const BLOOD_FALLS: f32 = 0.5;
/// The factor of `rand()` / 32767 whose truncation chooses its sound (`0x897D58`, just below 2).
const BLOOD_SOUND_FACTOR: f32 = f32::from_bits(0x3FFF_DF3B);

/// The bones that a creature's blood fountain may spurt from, by the part that its making rolls
/// (`+0x574`, `rand() % 6`, `0x52DFA1`), of which the sixth makes none (`0x4E87E0`): the head, the
/// upper arms and the thighs (the bones 20, 43, 44, 6 and 7).
pub const BLOOD_BONES: [&str; 5] = [
    "Bip01 Head",
    "Bip01 L UpperArm",
    "Bip01 R UpperArm",
    "Bip01 L Thigh",
    "Bip01 R Thigh",
];
/// The parts that a making rolls among.
pub const BLOOD_PARTS: u32 = 6;

/// How many of the bones' table's first names a fountain of the part 100, a strike's open
/// wound's, rolls among (`rand() % 45`, `0x4E8C80`): `__Root` to `Bip01 R UpperArm` (`0x8E7200`).
pub const HIT_BLOOD_BONES: u32 = 45;

/// The types that bleed no blood whatever their class and gib set (`0x4281F0`), the dragons
/// among them.
const BLOODLESS: [u32; 23] = [
    1, 2, 3, 4, 5, 6, 7, 46, 52, 53, 55, 63, 74, 88, 100, 101, 102, 103, 125, 126, 130, 700, 706,
];

/// Whether a creature of the type `kind`, of the `Creature.pak` class `class` and the gib set
/// `set` (`items.pak +0x6F`), bleeds (`0x4281F0`): no undead (the class 5), no set of bones (3) nor
/// of none (4), none of [`BLOODLESS`].
pub fn bleeds(kind: u32, class: u8, set: u8) -> bool {
    class != 5 && !matches!(set, 3 | 4) && !BLOODLESS.contains(&kind)
}

/// Whether a creature that bleeds spurts blood as it dies, by a roll of `rand() % 101` on `dice`
/// below 10, or 30 for one `marked`, of the bit 1 of its `+0x2B8`: its second knock-down's mark,
/// or its death by a strike whose record's kind is not 0, a combat art's (`0x53F38F`–`0x53F3B7`,
/// `0x532AF5`; docs/re/effects.md, "The bit 1 of `+0x2B8`").
pub fn spurts_at_death(dice: &mut impl Dice, marked: bool) -> bool {
    dice.below(101) < if marked { SPURTS_MARKED } else { SPURTS }
}

/// The threshold of the death's roll of the blood fountain, of 101, and of a marked creature's
/// (`0x53F38F`–`0x53F3B7`).
const SPURTS: u32 = 10;
const SPURTS_MARKED: u32 = 30;

/// The sound of a blood fountain's start, by a roll of `rand()` on `dice` (`0x77BFB3`): each of
/// [`BLOOD_SOUNDS`] at about even odds.
pub fn blood_sound(dice: &mut impl Dice) -> u32 {
    let roll = dice.unit();
    if roll * BLOOD_SOUND_FACTOR < 1.0 {
        BLOOD_SOUNDS[0]
    } else {
        BLOOD_SOUNDS[1]
    }
}

/// A creature's blood fountain, `cParticleSystem_bloodfontain` (`FX_BLOODFONTAIN`, 908, its start
/// `0x77BD60` and its update `0x77BA90`; docs/re/effects.md, "The blood fountain"), which keeps to
/// its bone: a drop of `particle_dots03` every 0.005 s at the bone, within 1 of it on each axis,
/// leaving along the bone's axis at 35 times the fountain's strength ± 3 on each axis, of a
/// buoyancy of 45 ± 10, so that it falls, a size of 5 ± 3 that grows by 12 a second and an angle
/// of π ± π, living 1.42 s (−180) unless it reaches the ground first, where it dies; its strength
/// holds at 1 for 5 s, then falls by 0.5 a second, and the fountain ends as it reaches 0. Its
/// drops stay in the world, laid over the frame by their alpha, turned, of their ramp's colour and
/// tinted by the light at them (the flags `0x4C`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BloodFountain {
    pub system: System,
    pub strength: f32,
    pub ramp: Ramp,
}

impl BloodFountain {
    /// A fountain of the blood of the gib set `set`.
    pub fn new(set: u8) -> Self {
        Self {
            system: System::new(BLOOD_COUNT),
            strength: 1.0,
            ramp: Self::blood(set),
        }
    }

    /// The blood's ramp by the gib set (the FX event's `+0x3C`, `0x427630`): from its colour at
    /// the whole alpha over 124 entries to a darker one at 165/256, over 61 to a darker still at
    /// 140/256 and over 71 to nothing; red, green for the set 1, near black for 2.
    pub fn blood(set: u8) -> Ramp {
        let [first, second, third]: [[u8; 2]; 3] = match set {
            1 => [[12, 255], [3, 165], [0, 138]],
            2 => [[12, 12], [3, 3], [0, 0]],
            _ => [[255, 12], [165, 3], [138, 0]],
        };
        let colour = |[red, green]: [u8; 2], alpha: f32| {
            [f32::from(red) / 256.0, f32::from(green) / 256.0, 0.0, alpha]
        };
        Ramp::new(
            colour(first, 1.0),
            &[
                (colour(second, 165.0 / 256.0), 124),
                (colour(third, 140.0 / 256.0), 61),
                ([0.0; 4], 71),
            ],
        )
    }

    /// Its layer: the life −180 a second, the size +12.
    pub fn layer() -> Layer {
        Layer {
            life: -180.0,
            size: 12.0,
            ..Layer::default()
        }
    }

    /// Its block at the detail 2, the drops' velocity `velocity`.
    fn block(velocity: [f32; 3]) -> Block {
        Block {
            buoyancy: spread(45.0, 10.0),
            size: spread(5.0, 3.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread(velocity, [3.0; 3]),
            offset: spread([0.0; 3], [1.0; 3]),
            interval: 0.005,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds, its bone now at `to` in its frame and its axis
    /// `along` (of length 1), the ground at the height `ground` (`0x77BA90`): its strength falls
    /// once 5 s have run, its drops age and die on the ground, and new ones leave along the way.
    pub fn update(
        &mut self,
        dt: f32,
        to: [f32; 3],
        (along, ground): ([f32; 3], f32),
        dice: &mut impl Dice,
    ) {
        if self.system.clock + dt > BLOOD_HOLDS {
            self.strength = (self.strength - dt * BLOOD_FALLS).max(0.0);
        }
        let velocity = along.map(|axis| axis * self.strength * BLOOD_SPEED);
        let layers = [Self::layer()];
        self.system.update_to_ground(dt, &layers, ground);
        self.system
            .emit_along(&[Self::block(velocity)], &layers, BLOOD_COUNT, to, dice);
    }

    /// Whether it ended: its strength gone (`+0x20A8` 0), its drops with it.
    pub fn done(&self) -> bool {
        self.strength <= 0.0
    }
}
