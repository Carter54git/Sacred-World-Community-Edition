//! The thrown balls and the traps: a thrown ball ([`TrapBall`], [`ball_colour`]), the Dark Elf's
//! traps' landings ([`PentagramKiller`], [`ConfusionCircle`], [`GroundPoison`]), the Wood Elf's
//! bubble ([`BubbleTrap`], [`SonarRing`]) and the spikes ([`Spikes`]) (docs/re/effects.md, "The
//! thrown balls", "The traps' landings", "The bubble", "The spikes").

use super::*;

/// The thrown ball's model and its glows' texture (867, `0x79E630`), and its particles.
pub const BALL_MODEL: &str = "BOTTLE01.GRN";
pub const BALL_TEXTURE: &str = "PARTICLE_GLOW03";
const BALL_COUNT: usize = 100;

/// The colour of a thrown ball's glows by its variant, the art or the spell that throws it
/// (`0x79EA50`, the event's `+0x3C`): the Dark Elf's traps 1049 and 1050 a pale cyan, 1051 a grey,
/// 1052 a green and 1053 a light grey, the goblin mages' spell 53 white; none for another.
pub fn ball_colour(variant: u16) -> Option<[f32; 4]> {
    let [r, g, b] = match variant {
        1049 | 1050 => [0x80, 0xF0, 0xFF],
        1051 => [0xA0, 0xA0, 0xA0],
        1052 => [0x20, 0xFF, 0x20],
        1053 => [0xC0, 0xC0, 0xC0],
        53 => [0xFF, 0xFF, 0xFF],
        _ => return None,
    }
    .map(|c: u8| f32::from(c) / 255.0);
    Some([r, g, b, 1.0])
}

/// A thrown ball (867, `FX_BALL`, `cParticleSystem_ball`, its constructor `0x79E630`, start
/// `0x79EA50`, run `0x79E730` and draw `0x79E900`; #1092): its model [`BALL_MODEL`] tumbling
/// about the models' x and y at 2 to 4 radians a second each, rolled as it is thrown, and a
/// trail of glows of [`BALL_TEXTURE`] behind it, one every 0.005 s at the detail 2, of the size
/// 7 ± 2 falling by 30 a second and the buoyancy 0 ± 5, within 3 of its place along each axis,
/// their life falling by 350 a second, added by their alpha in its colour, whole at every life
/// (the billboards' flags 3, its alpha byte `0xFF`). Landed, it makes no more and ends with its
/// last glow, its model drawn till then.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TrapBall {
    pub system: System,
    pub colour: [f32; 4],
    pub turns: [f32; 2],
    rates: [f32; 2],
    out: bool,
}

impl TrapBall {
    /// A ball of the colour `colour`, its two rates rolled by `dice`, `2·(1 + U)` each.
    pub fn new(colour: [f32; 4], dice: &mut impl Dice) -> Self {
        let rates = std::array::from_fn(|_| 2.0 * (1.0 + dice.unit()));
        Self {
            system: System::new(BALL_COUNT),
            colour,
            turns: [0.0; 2],
            rates,
            out: false,
        }
    }

    fn layer() -> Layer {
        Layer {
            life: -350.0,
            size: -30.0,
            ..Layer::default()
        }
    }

    fn block() -> Block {
        Block {
            buoyancy: spread(0.0, 5.0),
            size: spread(7.0, 2.0),
            offset: spread([0.0; 3], [3.0; 3]),
            interval: 0.005,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds, its place now at `to` in the models' frame
    /// (`0x79E730`): its glows age, it leaves new ones along its way while it flies, and it
    /// tumbles.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if !self.out {
            self.system
                .emit_along(&[Self::block()], &layers, BALL_COUNT, to, dice);
        }
        for (turn, rate) in self.turns.iter_mut().zip(self.rates) {
            *turn += dt * rate;
        }
    }

    /// Its landing (its object's `+0x74`'s bit `0x2`): it makes no more glows.
    pub fn end(&mut self) {
        self.out = true;
    }

    /// Whether it ended: landed and no glow alive.
    pub fn done(&self) -> bool {
        self.out && self.system.particles.is_empty()
    }

    /// A glow's colour: its colour whole at every life, its corners' alpha byte `0xFF` taking
    /// the life ORed into it unchanged, so that a glow thins by its size alone (docs/re/effects.md,
    /// "The classes' alphas", #4278).
    pub fn glow_colour(&self) -> [f32; 4] {
        self.colour
    }
}

/// The Wood Elf's bubble's model and textures (847, `0x797B30`): the bush, the hero's texture
/// and the others', its burst's glows; and its burst's sonar ring's (906, `0x798460`).
pub const BUBBLE_MODEL: &str = "ELVESTRAUCH.GRN";
pub const BUBBLE_TEXTURE: &str = "ELVESTRAUCH";
pub const BUBBLE_OTHERS_TEXTURE: &str = "ELVESTRAUCH2";
pub const BUBBLE_GLOW_TEXTURE: &str = "PARTICLE_GLOW03";
pub const SONAR_TEXTURE: &str = "FX_SONAREFFECT";
const BUBBLE_GLOWS: usize = 75;
/// How fast the bubble's bush grows a second, how long before its seconds' end it shrinks, and
/// how fast it shrinks a second (`0x797D80`).
const BUBBLE_GROWS: f32 = 3.0;
const BUBBLE_SHRINKS_BEFORE: f32 = 0.5;
const BUBBLE_SHRINKS: f32 = 2.0;
/// How fast a burst bubble's glow loses its life, a second (`0x797D80`'s layer).
const BUBBLE_GLOWS_FADE: f32 = 150.0;
/// The seconds a burst bubble's glows live, their life of 255 lost at [`BUBBLE_GLOWS_FADE`]: how
/// long the burst bubble stands where it burst, striking, until its last glow dies (`0x797D80`).
pub const BUBBLE_GLOWS_LIVE: f32 = 255.0 / BUBBLE_GLOWS_FADE;

/// The share of its size that a bubble's bush of `seconds` has at its clock `clock`, as its run
/// grows and shrinks it ([`BubbleTrap::update`]), the frames' steps aside.
pub fn bubble_share(clock: f32, seconds: f32) -> f32 {
    let grown = (BUBBLE_GROWS * clock).min(1.0);
    let shrunk = BUBBLE_SHRINKS * (clock - (seconds - BUBBLE_SHRINKS_BEFORE)).max(0.0);
    (grown - shrunk).max(0.0)
}

/// The seconds that a bubble of `seconds` stopped by a cell at its clock `clock` stands there,
/// striking, as its bush shrinks away from its share then ([`bubble_share`]) at
/// [`BUBBLE_SHRINKS`] a second (`0x797D80`).
pub fn bubble_shrinks_for(clock: f32, seconds: f32) -> f32 {
    bubble_share(clock, seconds) / BUBBLE_SHRINKS
}

/// The bush's bone at which its burst's glows start (`0x797B30` loads it, `0x797D80` takes its
/// place as its clip has it).
pub const BUBBLE_BONE: &str = "Bone01";

/// The bubble's light while it flies (`0x798380`) and once burst (`0x797D80`), and its sonar
/// ring's (`0x7985D0`).
pub const BUBBLE_LIGHT: f32 = 100.0;
pub const BUBBLE_BURST_LIGHT: f32 = 150.0;
pub const SONAR_LIGHT: f32 = 200.0;

/// The bubble's stages (`+0x20B1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum BubbleStage {
    Grows,
    Flies,
    Shrinks,
    Burst,
}

/// The Wood Elf's bubble (847, `cParticleSystem_bubbletrap`, `0x798380`, `0x797D80`,
/// `0x798030`): its bush grows to its size in a third of a second, flies, and shrinks away over
/// its last half second, or at once where a cell stops it; an arrow that bursts it leaves 75
/// green glows drifting about where it was.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BubbleTrap {
    pub system: System,
    pub clock: f32,
    /// Its bush's share of its size, 0 to 1 (`+0x20AC`).
    pub scale: f32,
    seconds: f32,
    stage: BubbleStage,
}

impl BubbleTrap {
    /// A bubble of `seconds` seconds.
    pub fn new(seconds: f32) -> Self {
        Self {
            system: System::new(BUBBLE_GLOWS),
            clock: 0.0,
            scale: 0.0,
            seconds,
            stage: BubbleStage::Grows,
        }
    }

    /// Whether its bush shows, not burst and not shrunk away.
    pub fn drawn(&self) -> bool {
        self.stage != BubbleStage::Burst && self.scale > 0.0
    }

    /// Its light's radius (`+0x9C`): [`BUBBLE_LIGHT`] from its start, [`BUBBLE_BURST_LIGHT`]
    /// once burst, while it lasts.
    pub fn light(&self) -> f32 {
        if self.stage == BubbleStage::Burst {
            BUBBLE_BURST_LIGHT
        } else {
            BUBBLE_LIGHT
        }
    }

    /// The glows' ramp (`+0x20B4`): each entry `i` green, `(⌊i/2⌋, i, ⌊i/2⌋)` in 255ths, its alpha
    /// 0 (drawn whole).
    pub fn ramp() -> Ramp {
        Ramp(std::array::from_fn(|i| {
            let i = f32::from(u8::try_from(i).unwrap_or(u8::MAX));
            let half = (i / 2.0).floor() / 255.0;
            [half, i / 255.0, half, 0.0]
        }))
    }

    /// A run of `dt` seconds: its bush grows by 3 a second to its size, shrinks by 2 a second
    /// from half a second before its seconds' end, and its glows age.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        match self.stage {
            BubbleStage::Grows => {
                self.scale = (self.scale + BUBBLE_GROWS * dt).min(1.0);
                if self.scale >= 1.0 {
                    self.stage = BubbleStage::Flies;
                }
            }
            BubbleStage::Flies if self.clock > self.seconds - BUBBLE_SHRINKS_BEFORE => {
                self.stage = BubbleStage::Shrinks;
            }
            BubbleStage::Shrinks => self.scale = (self.scale - BUBBLE_SHRINKS * dt).max(0.0),
            _ => {}
        }
        let layers = [Layer {
            life: -BUBBLE_GLOWS_FADE,
            ..Layer::default()
        }];
        self.system.update(dt, &layers);
    }

    /// Whether an arrow burst it.
    pub fn is_burst(&self) -> bool {
        self.stage == BubbleStage::Burst
    }

    /// Its stop at a cell it may not pass (`+0x74`'s bit `0x2`): it shrinks away where it is,
    /// without a burst.
    pub fn stop(&mut self) {
        if self.stage != BubbleStage::Burst {
            self.stage = BubbleStage::Shrinks;
        }
    }

    /// Its burst at `at` in the models' frame (`+0x74`'s bit `0x8`): its bush goes, 75 glows
    /// within 10 of it, drifting by up to 10 a second along each axis.
    pub fn burst(&mut self, at: [f32; 3], dice: &mut impl Dice) {
        if self.stage == BubbleStage::Burst {
            return;
        }
        self.stage = BubbleStage::Burst;
        let block = Block {
            buoyancy: spread(0.0, 10.0),
            size: spread(10.0, 3.0),
            velocity: spread([0.0; 3], [10.0; 3]),
            offset: spread(at, [10.0; 3]),
            ..Block::default()
        };
        self.system.burst(&block, BUBBLE_GLOWS, BUBBLE_GLOWS, dice);
    }

    /// Whether it ended: shrunk away, or burst and no glow alive.
    pub fn done(&self) -> bool {
        match self.stage {
            BubbleStage::Shrinks => self.scale <= 0.0,
            BubbleStage::Burst => self.system.particles.is_empty(),
            _ => false,
        }
    }
}

/// The bubble's burst's sonar ring (906, `cParticleSystem_bubbletrap_explo`, `0x7985D0`,
/// `0x7984F0`, `0x798530`): a flat green ring on the ground from the radius 10, 30 wide, growing
/// by 250 a second and fading for half a second.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SonarRing {
    pub clock: f32,
}

impl SonarRing {
    /// A run of `dt` seconds.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
    }

    /// Its inner and outer radii.
    pub fn radii(&self) -> (f32, f32) {
        let inner = 10.0 + 250.0 * self.clock;
        (inner, inner + 30.0)
    }

    /// Its colour, `(⌊128 f⌋, ⌊255 f⌋, ⌊128 f⌋)` for `f = 2·(0.5 − t)`, drawn whole.
    pub fn colour(&self) -> [f32; 4] {
        let f = (2.0 * (0.5 - self.clock)).clamp(0.0, 1.0);
        let byte = |most: f32| (most * f).floor() / 255.0;
        [byte(128.0), byte(255.0), byte(128.0), 1.0]
    }

    /// Whether it ended: past half a second.
    pub fn done(&self) -> bool {
        self.clock > 0.5
    }
}

/// The spikes' models and textures (1163 `0x7C0020`, 1166 `0x7C0830`): five models, one taken at
/// random, the texture over them and the glows added over them, Anducar's demon's and the demon
/// prince's.
pub const SPIKE_MODELS: [&str; 5] = [
    "ANDUCAR_SPIKES1.GRN",
    "ANDUCAR_SPIKES2.GRN",
    "ANDUCAR_SPIKES3.GRN",
    "ANDUCAR_SPIKES4.GRN",
    "ANDUCAR_SPIKES5.GRN",
];
pub const SPIKE_TEXTURE: &str = "ANDUKAR_DEMON_512";
pub const SPIKE_GLOWS: [&str; 2] = ["ANDUKAR_DEMON_GLOW", "ANDUKAR_DEMON_GLOW2"];
/// How many spikes an object raises at the options' detail `detail` (`0x7C04B0`, `0x7C0CC0`): 3
/// at 0, 6 at 1 and 10 at 2 (#2817).
pub fn spikes_at(detail: u8) -> usize {
    match detail {
        0 => 3,
        1 => 6,
        _ => 10,
    }
}

/// Whose spikes: Anducar's demon's rings (1163, `FX_ANDUCAR_DEMON`, of the spell 69) or the demon
/// prince's fan (1166, `FX_DAEMONENFUERST`, of the spell 71).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SpikesKind {
    Demon,
    Prince,
}

impl SpikesKind {
    /// Its spikes' scale's least and spread, their place's spread, their wave's speed and the
    /// time they stand.
    fn rolls(self) -> (f32, f32, f32, f32, f32) {
        match self {
            SpikesKind::Demon => (0.65, 0.55, 70.0, 350.0, 0.75),
            SpikesKind::Prince => (0.45, 0.25, 65.0, 550.0, 0.5),
        }
    }

    /// The glow of a prince of the type `creature` (`0x529037`): the fire's orange `0xFFFFA010`
    /// for 250, the poison's green `0xFF20FF20` for 185, the magic's blue `0xFF6060FF` for 251,
    /// else white (**hypothesis**: the register it keeps holds −1).
    pub fn prince_glow(creature: u32) -> [f32; 4] {
        let argb: u32 = match creature {
            250 => 0xFFFF_A010,
            185 => 0xFF20_FF20,
            251 => 0xFF60_60FF,
            _ => 0xFFFF_FFFF,
        };
        argb_rgba(argb)
    }
}

fn argb_rgba(argb: u32) -> [f32; 4] {
    let [a, r, g, b] = argb.to_be_bytes().map(|c| f32::from(c) / 255.0);
    [r, g, b, a]
}

/// A spike's stage (`+0x21EC`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum SpikeStage {
    Waits,
    Rises,
    Stands,
    Sinks,
    Gone,
}

/// A spike: its offset from its object's place, its size, its turn about the vertical, its model
/// of the five, the time it waits and stands, and its growth from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Spike {
    pub offset: [f32; 3],
    pub size: f32,
    pub turn: f32,
    pub model: u8,
    pub growth: f32,
    wait: f32,
    stands: f32,
    stage: SpikeStage,
}

impl Spike {
    /// Its scale along the models' axes at its growth (`0x7C02B0`): half its size across, its
    /// size up.
    pub fn scale(&self) -> [f32; 3] {
        let up = self.size * self.growth;
        [0.5 * up, 0.5 * up, up]
    }

    /// Whether it shows: risen and not yet gone.
    pub fn shown(&self) -> bool {
        matches!(
            self.stage,
            SpikeStage::Rises | SpikeStage::Stands | SpikeStage::Sinks
        )
    }
}

/// The spikes of one object of Anducar's demon's rings or the demon prince's fan
/// (`cParticleSystem_anducar_demon`, `cParticleSystem_daemonenfuerst`; `0x7C04B0`, `0x7C0150`;
/// `0x7C0CC0`, `0x7C0960`): 3, 6 or 10 spikes by the detail ([`spikes_at`]) about its place, each
/// waiting its distance from the wave's
/// origin over the wave's speed, then rising in half a second, standing, and sinking in half a
/// second.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Spikes {
    pub spikes: Vec<Spike>,
}

impl Spikes {
    /// The spikes of an object `from` away from the wave's origin, in the models' frame.
    pub fn new(kind: SpikesKind, from: [f32; 3], dice: &mut impl Dice) -> Self {
        let (least, spread, place, wave, stands) = kind.rolls();
        let spikes = (0..spikes_at(DETAIL.load(Ordering::Relaxed)))
            .map(|_| {
                let size = least + spread * dice.unit();
                let turn = std::f32::consts::TAU * dice.unit();
                let y = 2.0 * place * dice.unit() - place;
                let x = 2.0 * place * dice.unit() - place;
                let offset = [x, y, 0.0];
                let away: [f32; 3] = std::array::from_fn(|k| from[k] + offset[k]);
                let distance = away.iter().map(|v| v * v).sum::<f32>().sqrt();
                Spike {
                    offset,
                    size,
                    turn,
                    model: u8::try_from(dice.below(5)).unwrap_or(0),
                    growth: 0.0,
                    wait: distance / wave,
                    stands,
                    stage: SpikeStage::Waits,
                }
            })
            .collect();
        Self { spikes }
    }

    /// A run of `dt` seconds: each spike waits, rises by 2 a second, stands, and sinks by 2 a
    /// second.
    pub fn update(&mut self, dt: f32) {
        for spike in &mut self.spikes {
            match spike.stage {
                SpikeStage::Waits => {
                    spike.wait -= dt;
                    if spike.wait <= 0.0 {
                        spike.stage = SpikeStage::Rises;
                    }
                }
                SpikeStage::Rises => {
                    spike.growth += 2.0 * dt;
                    if spike.growth > 1.0 {
                        spike.growth = 1.0;
                        spike.stage = SpikeStage::Stands;
                    }
                }
                SpikeStage::Stands => {
                    spike.stands -= dt;
                    if spike.stands < 0.0 {
                        spike.stage = SpikeStage::Sinks;
                    }
                }
                SpikeStage::Sinks => {
                    spike.growth -= 2.0 * dt;
                    if spike.growth < 0.0 {
                        spike.growth = 0.0;
                        spike.stage = SpikeStage::Gone;
                    }
                }
                SpikeStage::Gone => {}
            }
        }
    }

    /// Whether every spike is gone.
    pub fn done(&self) -> bool {
        self.spikes
            .iter()
            .all(|spike| spike.stage == SpikeStage::Gone)
    }
}

/// The pentagram's textures, its glow's colour and half side, its sparks' colour and half side,
/// and its ring's radius (782, `0x7727E0`, `0x773020`).
pub const PENTAGRAM_GLOW: &str = "PARTICLE_GLOW03";
pub const PENTAGRAM_SPARK: &str = "PARTICLE_SPARK02";
pub const PENTAGRAM_PUFF: &str = "PARTICLE_CLOUD01";
pub const PENTAGRAM_GLOW_COLOUR: [f32; 4] = [96.0 / 255.0, 192.0 / 255.0, 207.0 / 255.0, 1.0];
pub const PENTAGRAM_GLOW_HALF: f32 = 70.0;
pub const PENTAGRAM_SPARK_COLOUR: [f32; 4] = [128.0 / 255.0, 240.0 / 255.0, 1.0, 96.0 / 255.0];
pub const PENTAGRAM_SPARK_HALF: f32 = 4.0;
const PENTAGRAM_RADIUS: f32 = 40.0;
const PENTAGRAM_COUNT: usize = 300;
/// The star's points by its turn, at the ring's radius: the pentagram `{5/2}` and back to the
/// first (`+0x2544`).
const STAR: [f32; 6] = [
    0.0,
    4.0 * std::f32::consts::PI / 5.0,
    8.0 * std::f32::consts::PI / 5.0,
    2.0 * std::f32::consts::PI / 5.0,
    6.0 * std::f32::consts::PI / 5.0,
    0.0,
];

/// How a [`PentagramKiller`] goes on: it draws itself over 2 s, it lies armed, it bursts (the
/// burst's clock), it fades out unburst, and it ends.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum Pentagram {
    Arming,
    Armed,
    Burst(f32),
    Expired,
    Done,
}

/// The point at the angle `angle` on a circle of `radius` in the models' frame, `(sin, cos)`.
fn on_circle(angle: f32, radius: f32) -> [f32; 3] {
    [radius * angle.sin(), radius * angle.cos(), 0.0]
}

/// The pentagram of the trap 1050 (782, `FX_PENTAGRAMMKILLER`,
/// `cParticleSystem_pentagrammKiller`, its constructor `0x7727E0`, start `0x773790`, run
/// `0x772C40` and draw `0x773020`; #1092): a glow of [`PENTAGRAM_GLOW`] flat on the ground, 140
/// across, in [`PENTAGRAM_GLOW_COLOUR`]; over its 2 s of arming a ring of radius 40 of twinkling
/// sparks of [`PENTAGRAM_SPARK`] draws itself about it and a five-pointed star of them fills in,
/// turning at a radian a second; armed, two comets of sparks chase about the ring against the
/// star; burst, the comets go, the ring and the star thin out over a second and a column of fire
/// puffs of [`PENTAGRAM_PUFF`] shoots up; expired, the ring and the star fade out over 2 s. Its
/// sparks lie anew at random each frame.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PentagramKiller {
    pub system: System,
    seconds: f32,
    turn: f32,
    fade: f32,
    stage: Pentagram,
}

impl PentagramKiller {
    /// A pentagram that stands armed until `seconds` from its start (`0x773790`).
    pub fn new(seconds: f32) -> Self {
        Self {
            system: System::new(PENTAGRAM_COUNT),
            seconds,
            turn: 0.0,
            fade: 0.0,
            stage: Pentagram::Arming,
        }
    }

    fn layer() -> Layer {
        Layer {
            life: -650.0,
            ..Layer::default()
        }
    }

    fn block() -> Block {
        Block {
            size: spread(30.0, 0.0),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0, 0.0, 350.0], [15.0, 15.0, 150.0]),
            offset: spread([0.0; 3], [10.0, 10.0, 0.0]),
            interval: 0.003,
            ..Block::default()
        }
    }

    /// Its puffs' ramp (`+0x20BC`): white, to (1, 0.5, 0.2) over 60 entries, to nothing in
    /// (1, 0.2, 0) over 196.
    pub fn ramp() -> Ramp {
        Ramp::new(
            [1.0; 4],
            &[([1.0, 0.5, 0.2, 1.0], 60), ([1.0, 0.2, 0.0, 0.0], 196)],
        )
    }

    /// A run of `dt` seconds (`0x772C40`), its object `gone`: it arms, and gone it bursts, or
    /// fades out past its seconds.
    pub fn update(&mut self, dt: f32, gone: bool, dice: &mut impl Dice) {
        self.system.clock += dt;
        let clock = self.system.clock;
        self.turn = (self.turn + dt).rem_euclid(std::f32::consts::TAU);
        let expired = clock >= self.seconds;
        self.stage = match self.stage {
            Pentagram::Arming if gone || expired => Pentagram::Expired,
            Pentagram::Arming => {
                self.fade = (self.fade + 0.5 * dt).min(1.0);
                if self.fade >= 1.0 {
                    Pentagram::Armed
                } else {
                    Pentagram::Arming
                }
            }
            Pentagram::Armed if expired => Pentagram::Expired,
            Pentagram::Armed if gone => Pentagram::Burst(0.0),
            Pentagram::Burst(b) => {
                let b = b + dt;
                let layers = [Self::layer()];
                self.system.clock -= dt;
                self.system.update(dt, &layers);
                if b <= 1.0 {
                    self.system
                        .emit(&[Self::block()], &layers, PENTAGRAM_COUNT, dice);
                }
                if b > 1.0 && self.system.particles.is_empty() {
                    Pentagram::Done
                } else {
                    Pentagram::Burst(b)
                }
            }
            Pentagram::Expired => {
                self.fade -= 0.5 * dt;
                if self.fade <= 0.0 {
                    Pentagram::Done
                } else {
                    Pentagram::Expired
                }
            }
            other => other,
        };
    }

    /// Whether it ended.
    pub fn done(&self) -> bool {
        self.stage == Pentagram::Done
    }

    /// The measure of its sparks' counts (`+0x20B4`): [`PENTAGRAM_RADIUS`] until it bursts, then
    /// falling to 0 over the burst's second; its ring and its star keep [`PENTAGRAM_RADIUS`] as
    /// their radius whatever it is.
    fn radius(&self) -> f32 {
        match self.stage {
            Pentagram::Burst(b) => ((1.0 - b) * PENTAGRAM_RADIUS).max(0.0),
            _ => PENTAGRAM_RADIUS,
        }
    }

    /// Its sparks now, each a point from its place in the models' frame, rolled anew by `dice`:
    /// `⌊4·f·r⌋` on its ring within the share `f` of its turn that its fade draws, its comets'
    /// 80 while armed, and `⌊2·f·r⌋` along each of its star's five sides, `r` the measure of its
    /// counts (`radius`); every spark lies on its ring, whose radius never shrinks, or on a side of
    /// its star.
    pub fn sparks(&self, dice: &mut impl Dice) -> Vec<[f32; 3]> {
        if self.stage == Pentagram::Done {
            return Vec::new();
        }
        let (f, r) = (self.fade, self.radius());
        let whole = |n: f32| usize::try_from(crate::fight::truncated(f64::from(n))).unwrap_or(0);
        let mut sparks = Vec::new();
        for _ in 0..whole(4.0 * f * r) {
            let angle = dice.unit() * f * std::f32::consts::TAU;
            sparks.push(on_circle(angle, PENTAGRAM_RADIUS));
        }
        if self.stage == Pentagram::Armed {
            let head = 1.0 - self.turn;
            for start in [head, head + std::f32::consts::PI] {
                for i in 0..whole(r) {
                    let i = f32::from(u16::try_from(i).unwrap_or(0));
                    let angle = (start + dice.unit() * i / 30.0).rem_euclid(std::f32::consts::TAU);
                    sparks.push(on_circle(angle, PENTAGRAM_RADIUS));
                }
            }
        }
        let points = STAR.map(|angle| on_circle(self.turn + angle, PENTAGRAM_RADIUS));
        for side in points.windows(2) {
            let [from, to] = [side[0], side[1]];
            for _ in 0..whole(2.0 * f * r) {
                let along = dice.unit();
                sparks.push([0, 1, 2].map(|k| from[k] + along * (to[k] - from[k])));
            }
        }
        sparks
    }
}

/// The confusion's textures, its circles' half sides and its helix's colour (871, `0x778E80`,
/// `0x779020`).
pub const CONFUSION_CIRCLE: &str = "FX_MAGICCIRCLE01";
pub const CONFUSION_SPINNER: &str = "FX_MAGICCIRCLE02";
pub const CONFUSION_HELIX: &str = "FX_HELIX01";
pub const CONFUSION_CIRCLE_HALF: f32 = 70.0;
pub const CONFUSION_SPINNER_HALF: f32 = 17.0;
pub const CONFUSION_HELIX_COLOUR: [f32; 3] = [13.0 / 255.0, 253.0 / 255.0, 228.0 / 255.0];
/// The confusion's helix's segments, its radius and half width, and its rise and turn a segment
/// (`+0x20AC`).
const CONFUSION_SEGMENTS: u8 = 50;
const CONFUSION_RADIUS: f32 = 30.0;
const CONFUSION_HALF: f32 = 2.0;
const CONFUSION_RISE: f32 = 0.5;
const CONFUSION_TURN: f32 = -0.3;

/// The confusion of the trap 1051 (871, `FX_CONFUSION`, `cParticleSystem_confusion`, its
/// constructor `0x778E80`, start `0x7792C0`, run `0x778F40` and draw `0x779020`; #1092): a rune
/// circle of [`CONFUSION_CIRCLE`] flat on the ground, 140 across, turning at a radian a second; a
/// small one of [`CONFUSION_SPINNER`] spinning at 5 against it, flying up from it ever faster to 100
/// high and starting again; and a screw-thread ribbon of [`CONFUSION_HELIX`] of 50 segments at
/// the radius 30, sliding up a screw line from a turn at random and fading in and out over each
/// 6.67 s; all added. It ends at once with its seconds.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfusionCircle {
    clock: f32,
    phase: f32,
    start: f32,
    rise: f32,
    alpha: f32,
}

impl ConfusionCircle {
    /// A confusion as it starts (`0x7792C0`), its helix's first turn rolled by `dice`.
    pub fn new(dice: &mut impl Dice) -> Self {
        Self {
            clock: 0.0,
            phase: 0.0,
            start: dice.unit() * std::f32::consts::TAU,
            rise: 1.0,
            alpha: 0.0,
        }
    }

    /// A run of `dt` seconds (`0x778F40`): its helix's phase grows by 0.15 a second, at 1 back to
    /// 0 on a turn rolled anew, its alpha `⌊255·sin(π·phase)⌋`; its small circle's height grows
    /// by itself times the frame's time, back to 1 past 100.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        self.clock += dt;
        self.phase += 0.15 * dt;
        if self.phase >= 1.0 {
            self.phase = 0.0;
            self.start = dice.unit() * std::f32::consts::TAU;
        } else {
            self.alpha = (255.0 * (std::f32::consts::PI * self.phase).sin()).floor() / 255.0;
        }
        self.rise += self.rise * dt;
        if self.rise > 100.0 {
            self.rise = 1.0;
        }
    }

    /// Its circles' turns now, the big one's and the small one's, and the small one's height.
    pub fn circles(&self) -> (f32, f32, f32) {
        (self.clock, -5.0 * self.clock, self.rise)
    }

    /// Its helix's alpha now.
    pub fn alpha(&self) -> f32 {
        self.alpha
    }

    /// Its helix's two ribbons from its place in the models' frame (`0x762C30`): the point `j`
    /// at `θ₀ − 0.3·(k + j)` and `0.5·(k + j)` high at the radius 30, `k = 100·phase`, a band 4
    /// across flat and one 4 high upright.
    pub fn helix(&self) -> [Ribbon; 2] {
        let k = 100.0 * self.phase;
        helix_ribbons(
            (CONFUSION_RISE * k, self.start + CONFUSION_TURN * k),
            (CONFUSION_RISE, CONFUSION_TURN),
            (CONFUSION_RADIUS, CONFUSION_HALF),
            CONFUSION_SEGMENTS,
        )
    }
}

/// The ground's poison's textures, its circle's half side and colour, its stain's half side
/// (792, `0x778760`, `0x778980`).
pub const POISON_STAIN: &str = "FX_GROUNDPOISON";
pub const POISON_SMOKE: &str = "PARTICLE_SMOKE03";
pub const POISON_CIRCLE: &str = "FX_MAGICCIRCLE03";
pub const POISON_CIRCLE_HALF: f32 = 65.0;
pub const POISON_CIRCLE_COLOUR: [f32; 4] = [160.0 / 255.0, 160.0 / 255.0, 160.0 / 255.0, 1.0];
pub const POISON_STAIN_HALF: f32 = 70.0;
const POISON_COUNT: usize = 200;

/// The ground's poison's world light (792, `+0x9C`, written by its start `0x778D10`;
/// docs/re/effects.md, "The traps' landings").
pub const GROUND_POISON_LIGHT: f32 = 280.0;

/// The ground's poison of the trap 1052 (792, `FX_GROUND_POISON`, `cParticleSystem_groundPoison`,
/// its constructor `0x778760`, start `0x778D10`, run `0x7788F0` and draw `0x778980`; #1092): a
/// green stain of [`POISON_STAIN`] laid flat on the ground by its alpha, 140 across; under a
/// player's trap a circle of [`POISON_CIRCLE`] turning at 0.2 radians a second, added in
/// [`POISON_CIRCLE_COLOUR`]; and puffs of green smoke of [`POISON_SMOKE`] rising from a square of
/// 30 about it, one every 0.04 s at the detail 2, of the size 18 falling by 2 a second, the
/// buoyancy −100 falling by 5 a second, a frame of its grid of 2 at random, their life falling by
/// 200 a second, of the ramp [`GroundPoison::ramp`], added. It ends at once with its seconds.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GroundPoison {
    pub system: System,
}

impl Default for GroundPoison {
    fn default() -> Self {
        Self::new()
    }
}

impl GroundPoison {
    /// A poison as it starts (`0x778D10`).
    pub fn new() -> Self {
        Self {
            system: System::new(POISON_COUNT),
        }
    }

    fn layer() -> Layer {
        Layer {
            buoyancy: -5.0,
            life: -200.0,
            size: -2.0,
            ..Layer::default()
        }
    }

    fn block() -> Block {
        Block {
            buoyancy: spread(-100.0, 0.0),
            size: spread(18.0, 0.0),
            offset: spread([0.0; 3], [15.0, 15.0, 0.0]),
            interval: 0.04,
            frames: 4,
            ..Block::default()
        }
    }

    /// Its smoke's ramp (`+0x20A8`): (0.5, 1, 0.5), to (0.2, 1, 0.2) over 128 entries, to black
    /// over 128, opaque.
    pub fn ramp() -> Ramp {
        Ramp::new(
            [0.5, 1.0, 0.5, 1.0],
            &[([0.2, 1.0, 0.2, 1.0], 128), ([0.0, 0.0, 0.0, 1.0], 128)],
        )
    }

    /// A run of `dt` seconds (`0x7788F0`): its puffs rise and age, and it makes new ones.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        self.system
            .emit(&[Self::block()], &layers, POISON_COUNT, dice);
    }

    /// Its circle's turn now.
    pub fn turn(&self) -> f32 {
        0.2 * self.system.clock
    }
}
