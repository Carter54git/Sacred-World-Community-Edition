//! The Vampiress's sights: her domination and raising ([`Domination`], [`Raising`]), her change's
//! ribbons ([`VampRibbon`]), her night arts' claws ([`VampClaw`]), her bats ([`VampBats`]), her
//! master's bite's ghosts ([`MasterGhost`]) and the skull's curse ([`SkullCurse`])
//! (docs/re/effects.md, "The Vampiress's casts", "The Vampiress's domination and raising", "The hit
//! sparks").

use super::*;

/// The domination's textures (857, `cParticleSystem_beherrschung`, its constructor `0x79D480`):
/// the band's runes laid over, their red glow added, and the glow at the band's head.
pub const DOMINATION_TEXTURES: [&str; 3] =
    ["FX_TRIBALS_VAMP", "FX_TRIBALS_VAMP_G", "PARTICLE_GLOW03"];
/// The domination's band: its segments (31 pairs of vertices, its texture twice round it) and
/// its half height, in the models' units.
pub const DOMINATION_SEGMENTS: u8 = 30;
pub const DOMINATION_HALF_HEIGHT: f32 = 7.5;
/// The glow at the band's head: its colour (`0xFFFF4848`), its half side at the full growth and
/// the Direct3D light's colour that goes with it (`0x79D480`, `0x642B90`).
pub const DOMINATION_GLOW: [f32; 4] = [1.0, 72.0 / 255.0, 72.0 / 255.0, 1.0];
pub const DOMINATION_GLOW_HALF: f32 = 13.0;
pub const DOMINATION_LIGHT: [f32; 3] = [1.0, 0.28, 0.28];

/// The Vampiress's domination's ring (1024, 1025; 857, `cParticleSystem_beherrschung`, its start
/// `0x79DBF0`, run `0x79D610` and draw `0x79D770`; docs/re/effects.md, "The Vampiress's
/// domination and raising"): a band of runes about the dominated creature's neck, of its size's
/// radius and 15 high, growing up from nothing over a second, turning counterclockwise on the
/// screen at 0.5 rad a second and swelling by a tenth once a second, a bright red band of twelve
/// columns with a glow at its head sweeping round it the other way; for the domination's seconds,
/// then it shrinks away over a second. No particle.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Domination {
    clock: f32,
    seconds: f32,
    radius: f32,
    turn: f32,
    phase: f32,
    growth: f32,
    stage: u8,
}

impl Domination {
    /// A ring of `seconds`, the domination's, about a creature of the size `radius`
    /// (`items.pak +0x14`, 50 for 0).
    pub fn new(seconds: f32, radius: f32) -> Self {
        Self {
            clock: 0.0,
            seconds,
            radius,
            turn: 0.0,
            phase: 0.0,
            growth: 0.0,
            stage: 0,
        }
    }

    /// A run of `dt` seconds: its clock; its turn up by 0.5 a second and its phase down by as
    /// much, both wrapped; grown by 1 a second to 1, held until its seconds, shrunk by 1 a second.
    pub fn update(&mut self, dt: f32) {
        use std::f32::consts::TAU;
        self.clock += dt;
        self.turn = (self.turn + 0.5 * dt).rem_euclid(TAU);
        self.phase = (self.phase - 0.5 * dt).rem_euclid(1.0);
        match self.stage {
            0 => {
                self.growth += dt;
                if self.growth >= 1.0 {
                    self.growth = 1.0;
                    self.stage = 1;
                }
            }
            1 if self.clock >= self.seconds => self.stage = 2,
            1 => {}
            _ => self.growth -= dt,
        }
    }

    /// Whether it has shrunk away.
    pub fn done(&self) -> bool {
        self.stage == 2 && self.growth <= 0.0
    }

    /// How long a ring of `seconds` lives from its start: grown over a second, held to its
    /// seconds, then shrunk over a second, `max(seconds, 1) + 1`.
    pub fn life(seconds: f32) -> f32 {
        seconds.max(1.0) + 1.0
    }

    /// Its radius, swelling by a tenth once a second (`0x768790`).
    pub fn radius(&self) -> f32 {
        self.radius * (1.0 + 0.1 * beat(self.clock))
    }

    /// Its growth, its height's share and its glow's.
    pub fn growth(&self) -> f32 {
        self.growth.max(0.0)
    }

    /// Its turn about the upright, which takes a point at the angle `a` of the band (`sin a`,
    /// `cos a`) to the angle `a + turn`.
    pub fn turn(&self) -> f32 {
        self.turn
    }

    /// The grey of the band's column `column` (0 to 30) in its glowing strip: 255 at its head's
    /// column `⌊31·phase⌋`, 20 less for each column after it, held at 15 from the twelfth on.
    pub fn grey(&self, column: u8) -> f32 {
        let columns = i32::from(DOMINATION_SEGMENTS) + 1;
        // The head's column of the phase in [0, 1), within the band's 31.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the phase lies in [0, 1), its column below 31"
        )]
        let head = ((self.phase * 31.0) as i32).clamp(0, columns - 1);
        let after = (i32::from(column) - head).rem_euclid(columns);
        f32::from(u8::try_from((255 - 20 * after).max(15)).unwrap_or(15)) / 255.0
    }

    /// The angle on the band of its head's glow, `2π·phase + turn`.
    pub fn glow_angle(&self) -> f32 {
        std::f32::consts::TAU * self.phase + self.turn
    }
}

/// The raising's textures (866, `cParticleSystem_liveundead`, its constructor `0x79E180`): the
/// pentagram and the ring of runes laid over, and their red glows added.
pub const RAISING_TEXTURES: [&str; 4] = [
    "FX_PENTA",
    "FX_TRIBALS3_VAMP",
    "FX_PENTA_G",
    "FX_TRIBALS3_VAMP_G",
];
/// The half sides of the pentagram and of the ring, in the models' units.
pub const RAISING_HALVES: [f32; 2] = [30.0, 40.0];

/// The Vampiress's raising's sight (1034; 866, `cParticleSystem_liveundead`, its start
/// `0x79E5D0`, run `0x79E250` and draw `0x79E300`; docs/re/effects.md, "The Vampiress's domination
/// and raising"): a pentagram inside a ring of runes flat on the ground under the rising dead,
/// both glowing red, the pentagram turning counterclockwise on the screen at 2 rad a second and
/// the ring the other way; up in a third of a second, gone in 1.33 s more. No particle.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Raising {
    turn: f32,
    fade: f32,
    rising: bool,
}

impl Default for Raising {
    fn default() -> Self {
        Self {
            turn: 0.0,
            fade: 0.0,
            rising: true,
        }
    }
}

impl Raising {
    /// A run of `dt` seconds: its turn up by 2 a second, wrapped; its fade up by 3 a second to
    /// 1, then down by 0.75 a second.
    pub fn update(&mut self, dt: f32) {
        self.turn = (self.turn + 2.0 * dt).rem_euclid(std::f32::consts::TAU);
        if self.rising {
            self.fade += 3.0 * dt;
            if self.fade >= 1.0 {
                self.fade = 1.0;
                self.rising = false;
            }
        } else {
            self.fade -= 0.75 * dt;
        }
    }

    /// Whether it has faded out.
    pub fn done(&self) -> bool {
        !self.rising && self.fade < 0.0
    }

    /// Its fade, the pentagram's and the ring's alpha and their glows' grey, `⌊255·fade⌋`.
    pub fn fade(&self) -> f32 {
        (255.0 * self.fade.clamp(0.0, 1.0)).floor() / 255.0
    }

    /// The pentagram's turn; the ring turns by minus it.
    pub fn turn(&self) -> f32 {
        self.turn
    }
}

/// The Vampiress's casts' sights (863, `cParticleSystem_vamp_sm_cast`, its constructor
/// `0x7915C0`, start `0x791FB0`, run `0x7918D0` and draw `0x791AB0`; docs/re/effects.md, "The
/// Vampiress's casts"): the claws' glows, the bats' sparks and the bats' runes, the plain and the
/// glowing ring.
pub const VAMP_CLAW_TEXTURE: &str = "PARTICLE_GLOW03";
pub const VAMP_SPARK_TEXTURE: &str = "PARTICLE_SPARK07";
pub const VAMP_RUNES: [&str; 2] = ["FX_TRIBALS2_VAMP", "FX_TRIBALS2_VAMP_G"];

/// The Vampiress's change's ribbons (the case 0 of 863, her 1022 and 1023): their particles'
/// texture of a 2 × 2 grid, the head's glow and spark, the model whose bone they follow and that
/// bone, the span in which they are made, its control's on the clip, the clip's length whatever
/// the game's speed (`0x7927B2`–`0x7927E4`; **hypothesis**: Granny's length the last key's
/// time), their four angles about the upright, and the night's light of the first.
pub const VAMP_RIBBON_TEXTURE: &str = "PARTICLE_MULTI01";
pub const VAMP_HEAD_GLOW: &str = "PARTICLE_GLOW03";
pub const VAMP_HEAD_SPARK: &str = "PARTICLE_SPARK06";
pub const VAMP_RIBBON_MODEL: &str = "CAST01.GRN";
pub const VAMP_RIBBON_BONE: &str = "particle_source_01";
pub const VAMP_RIBBON_SECONDS: f32 = 3.98;
pub const VAMP_RIBBON_ANGLES: [f32; 4] = [
    0.0,
    std::f32::consts::FRAC_PI_2,
    std::f32::consts::PI,
    3.0 * std::f32::consts::FRAC_PI_2,
];
pub const VAMP_RIBBON_LIGHT: f32 = 250.0;
/// The head's red glow of the half side 25 and its white spark of 12, added whole.
pub const VAMP_HEAD_GLOW_LOOK: (f32, [f32; 4]) = (25.0, [1.0, 0.0, 0.0, 1.0]);
pub const VAMP_HEAD_SPARK_LOOK: (f32, [f32; 4]) = (12.0, [1.0; 4]);

/// A ribbon of the Vampiress's change, one of the four that its start makes at her root
/// (`0x51431A`, placed there once, the flag `0x40`): at each run the model's bone's point, turned
/// about the upright by its angle, and its particles born along that way of three blocks, each of
/// its layer and its frame of the grid, until the clip's length.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VampRibbon {
    pub system: System,
    angle: f32,
    end: f32,
}

/// The ribbons' particles at most at once.
const VAMP_RIBBON_COUNT: usize = 200;

impl VampRibbon {
    /// A ribbon of the angle `angle` that ends at `end` seconds, its clip's length.
    pub fn new(angle: f32, end: f32) -> Self {
        Self {
            system: System::new(VAMP_RIBBON_COUNT),
            angle,
            end,
        }
    }

    /// `point` of the model's frame turned about the upright by its angle (`0x7918D0`).
    pub fn turned(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        let (sin, cos) = self.angle.sin_cos();
        [x * cos - y * sin, y * cos + x * sin, z]
    }

    /// Its three layers: the life −260 and the size −1 a second, −320, and −150 (the size's rate
    /// written three times at the first, the others keep 0).
    pub fn layers() -> [Layer; 3] {
        let layer = |life: f32, size: f32| Layer {
            life,
            size,
            ..Layer::default()
        };
        [layer(-260.0, -1.0), layer(-320.0, 0.0), layer(-150.0, 0.0)]
    }

    /// The seconds its particles outlive its span at most, and the object with them (`+0x20B4`):
    /// the life of a particle of its slowest layer ([`VampRibbon::layers`]), born at 255.
    pub fn outlives() -> f32 {
        Self::layers()
            .iter()
            .map(|layer| 255.0 / -layer.life)
            .fold(0.0, f32::max)
    }

    /// Its three blocks: the sizes 8 ± 1, 8 ± 1 and 2 ± 0.3, the velocity 0 ± 12 on each axis, the
    /// intervals 0.01, 0.0666 and 0.0333 s, which choose a particle's block by their rates, the
    /// first's timing them (100 a second), each particle of its block's frame.
    fn blocks() -> [Block; 3] {
        let block = |size: Spread<f32>, interval: f32| Block {
            size,
            velocity: spread([0.0; 3], [12.0; 3]),
            interval,
            frames: FRAME_OF_LAYER,
            ..Block::default()
        };
        [
            block(spread(8.0, 1.0), 0.01),
            block(spread(8.0, 1.0), 0.0666),
            block(spread(2.0, 0.3), 0.0333),
        ]
    }

    /// Its three ramps, a layer's each, from magenta to orange to nothing, the third's through
    /// yellow and white.
    pub fn ramps() -> [Ramp; 3] {
        let none = [0.0; 4];
        [
            Ramp::new(
                [0.996_09, 0.0, 0.277_34, 1.0],
                &[
                    ([0.996_09, 0.664_06, 0.296_88, 1.0], 158),
                    (none, 55),
                    (none, 43),
                ],
            ),
            Ramp::new(
                [0.996_09, 0.0, 0.277_34, 1.0],
                &[
                    ([0.996_09, 0.605_47, 0.277_34, 1.0], 153),
                    (none, 72),
                    (none, 31),
                ],
            ),
            Ramp::new(
                [0.996_09, 0.0, 0.285_16, 0.0],
                &[
                    ([0.992_19, 0.671_88, 0.507_81, 0.0], 103),
                    ([0.992_19, 0.992_19, 0.613_28, 1.0], 50),
                    ([0.996_09, 0.996_09, 0.996_09, 1.0], 25),
                    ([0.757_81, 0.757_81, 0.757_81, 0.988_28], 11),
                    (none, 35),
                    (none, 32),
                ],
            ),
        ]
    }

    /// Runs it `dt` seconds on, its head now at `to` in its frame (turned): its
    /// particles age, and until its end it makes them along that way.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = Self::layers();
        self.system.update(dt, &layers);
        if self.system.clock <= self.end {
            self.system
                .emit_along(&Self::blocks(), &layers, VAMP_RIBBON_COUNT, to, dice);
        }
    }

    /// Whether its head's glow and spark show: while its clock is above 0 and at most its end.
    pub fn heads(&self) -> bool {
        self.system.clock > 0.0 && self.system.clock <= self.end
    }

    /// Whether it is over: past its end, its last particle gone.
    pub fn done(&self) -> bool {
        self.system.clock > self.end && self.system.particles.is_empty()
    }
}

/// The red ramp of the claws' glows and the bats' sparks, worked out entry by entry rather than
/// from keys (`0x791FB0`): the entry `i` (i, ⌊i/4⌋, ⌊i/4⌋), from (255, 63, 63) at the birth to
/// black, added whole whatever its alpha (the flags `0x19`).
pub fn vamp_red() -> Ramp {
    Ramp(std::array::from_fn(|i| {
        let full = u8::try_from(i).unwrap_or(u8::MAX);
        let (i, q) = (f32::from(full) / 255.0, f32::from(full / 4) / 255.0);
        [i, q, q, 1.0]
    }))
}

/// How long the claws of the Vampiress's night arts glow at her fingers (the start's cases 2 to
/// 4): her `Rundum` 1038 2.2 s, her `Hardhit` 1039 0.7 s and her `Attacke` 1040 1.5 s.
pub fn vamp_claws_until(art: u16) -> Option<f32> {
    match art {
        1038 => Some(2.2),
        1039 => Some(0.7),
        1040 => Some(1.5),
        _ => None,
    }
}

/// The glow of a claw of the Vampiress's night arts at a finger, one of the two at her bones 22
/// and 21 (`Bip01 R Finger3`, `Bip01 L Finger3`) that the art's start makes (`0x513E3B`): it
/// stands at its bone each frame and leaves its glows where they are born (the flag `0x200`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VampClaw {
    pub system: System,
    until: f32,
}

/// The claws' glows at most at once.
const VAMP_CLAW_COUNT: usize = 200;

impl VampClaw {
    /// The claw of `art`, where it is one of the night's three.
    pub fn new(art: u16) -> Option<Self> {
        Some(Self {
            system: System::new(VAMP_CLAW_COUNT),
            until: vamp_claws_until(art)?,
        })
    }

    /// Its glows' layer: the life −400 and the size −20 a second, so that a glow of 6 is gone in
    /// 0.3 s.
    fn layer() -> Layer {
        Layer {
            life: -400.0,
            size: -20.0,
            ..Layer::default()
        }
    }

    /// Its block: a glow of the size 6, still, every 0.01 s.
    fn block() -> Block {
        Block {
            size: spread(6.0, 0.0),
            interval: 0.01,
            ..Block::default()
        }
    }

    /// Runs it `dt` seconds on, its bone now at `to` in its frame: its glows age,
    /// and it makes them along the bone's way until its time.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if self.system.clock < self.until {
            self.system
                .emit_along(&[Self::block()], &layers, VAMP_CLAW_COUNT, to, dice);
        }
    }

    /// Whether it is over: its time passed and its last glow gone.
    pub fn done(&self) -> bool {
        self.system.clock >= self.until && self.system.particles.is_empty()
    }
}

/// The sight of a bat that the Vampiress calls (her 1035 to 1037, the start's case 1), at the
/// bat's place as it comes (`0x510B89`, `0x51190A`, `0x51210B`): ten red sparks burst up and
/// falling, each with its trail, over the bats' runes flat on the ground, two of each ring turning
/// either way and fading.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VampBats {
    pub system: System,
    turn: f32,
    fade: f32,
}

/// Its sparks, how fast its runes turn and fade a second, and the half sides of its two rings.
const VAMP_SPARKS: usize = 10;
const VAMP_RUNES_TURN: f32 = 2.0;
const VAMP_RUNES_FADE: f32 = 0.75;
const VAMP_RUNE_HALVES: [f32; 2] = [18.0, 30.0];

/// A quad of the bats' runes: its texture's index in [`VAMP_RUNES`], its half side, its turn and
/// its colour, laid over by its alpha for the plain ring and added whole for the glowing one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VampRune {
    pub texture: usize,
    pub half: f32,
    pub turn: f32,
    pub colour: [f32; 4],
}

impl VampBats {
    /// Its burst at its start: each spark of a buoyancy of 180 ± 40, so that it falls, a size of
    /// 6 ± 1, the velocity (0, 0, 100) ± (20, 20, 10) and the place ± 10 on each axis; its runes
    /// unturned and whole.
    pub fn new(dice: &mut impl Dice) -> Self {
        let block = Block {
            buoyancy: spread(180.0, 40.0),
            size: spread(6.0, 1.0),
            velocity: spread([0.0, 0.0, 100.0], [20.0, 20.0, 10.0]),
            offset: spread([0.0; 3], [10.0; 3]),
            ..Block::default()
        };
        let mut system = System::new(VAMP_SPARKS);
        system.particles = (0..VAMP_SPARKS)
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
        Self {
            system,
            turn: 0.0,
            fade: 1.0,
        }
    }

    /// Its sparks' layer: the life −250 a second (about 1 s) and the size −4.
    pub fn layer() -> Layer {
        Layer {
            life: -250.0,
            size: -4.0,
            ..Layer::default()
        }
    }

    /// Runs it `dt` seconds on: its sparks age, its runes turn by 2 a second and fade by 0.75.
    pub fn update(&mut self, dt: f32) {
        self.system.update(dt, &[Self::layer()]);
        self.turn = (self.turn + VAMP_RUNES_TURN * dt) % std::f32::consts::TAU;
        self.fade = (self.fade - VAMP_RUNES_FADE * dt).max(0.0);
    }

    /// Whether it is over: its last spark gone (about 1 s on), which cuts its runes off before
    /// they have faded.
    pub fn done(&self) -> bool {
        self.system.particles.is_empty()
    }

    /// Its runes in their order (`0x7631E0`): the plain ring of the half sides 18, turned by its
    /// turn, and 30, against it, white at its fade's alpha; then the glowing ring alike, grey at
    /// its fade.
    pub fn runes(&self) -> [VampRune; 4] {
        let fade = self.fade;
        let rune = |texture: usize, half: f32, turn: f32| VampRune {
            texture,
            half,
            turn,
            colour: if texture == 0 {
                [1.0, 1.0, 1.0, fade]
            } else {
                [fade, fade, fade, 1.0]
            },
        };
        let [small, large] = VAMP_RUNE_HALVES;
        [
            rune(0, small, self.turn),
            rune(0, large, -self.turn),
            rune(1, small, self.turn),
            rune(1, large, -self.turn),
        ]
    }
}

/// The trail of a spark (the draw's `0x761B00` with a layer, the bats' alone): its places a
/// hundredth of a second apart back along its way, its velocity's fall undone at each step, each
/// a dot of the half side `min(size, 0.63)` less 0.03 a step, up to 21; a young spark's stops where
/// its life, stepping back by its layer's rate, would pass its birth, an older one's (above ten
/// steps) or one whose life does not fall takes the rate `−0.2·(255 − life)`, which never does.
pub fn spark_trail(particle: &Particle, layer: &Layer) -> Vec<([f32; 3], f32)> {
    const STEP: f32 = 0.01;
    let age = (255.0 - particle.life) / -layer.life.min(-f32::EPSILON);
    let rate = if age > 10.0 * STEP || layer.life >= 0.0 {
        -0.2 * (255.0 - particle.life)
    } else {
        layer.life
    };
    let (mut place, mut velocity, mut life) = (particle.place, particle.velocity, particle.life);
    let mut half = particle.size.min(0.63);
    let mut dots = Vec::new();
    for _ in 0..21 {
        velocity[2] += particle.buoyancy * STEP;
        for (axis, speed) in place.iter_mut().zip(velocity) {
            *axis -= speed * STEP;
        }
        life -= rate * STEP;
        if life > 255.0 || half <= 0.0 {
            break;
        }
        dots.push((place, half));
        half -= 0.03;
    }
    dots
}

/// The model whose clip's nine points the master's bite's ghosts sweep along (`cast02.grn`, the
/// berserk's under another name, [`BERSERK_POINTS`]), their texture and each one's world light
/// (862 of the mode 1031, `0x792890`, `0x793C98`; docs/re/effects.md, "The hit sparks").
pub const GHOST_MODEL: &str = "CAST02.GRN";
pub const GHOST_TEXTURE: &str = "FX_GHOST";
pub const GHOST_LIGHT: f32 = 150.0;
/// How many ghosts the master's bite makes (`0x50FC88` to `0x50FF05`).
pub const MASTER_GHOSTS: usize = 3;

/// A ghost of the Vampiress's master's bite (862 of the mode 1031, its start `0x793C98`, run
/// `0x792F60` and draw `0x793230`): a ribbon of `FX_GHOST` along its clip's nine points about the
/// bitten creature's head, at its own scale, turn and tilt, widening over its first second, held
/// through the bite's seconds and thinning away over a second more.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MasterGhost {
    clock: f32,
    seconds: f32,
    held: bool,
    fade: f32,
    pub(super) turn: f32,
    pub(super) tilt: f32,
    pub(super) scale: f32,
    speed: f32,
}

impl MasterGhost {
    /// A ghost of a creature of the size `size` (`items.pak +0x14`) for the bite's `seconds`: its
    /// clip's speed `0.7 + 0.6·U` (`0x792890`), then its scale `size/(55 + 10·U)`, its turn `2π·U`
    /// and its tilt `U − 0.5` rolled in that order.
    pub fn new(size: f32, seconds: f32, dice: &mut impl Dice) -> Self {
        let speed = 0.6f32.mul_add(dice.unit(), 0.7);
        let scale = size / 10.0f32.mul_add(dice.unit(), 55.0);
        let turn = dice.unit() * std::f32::consts::TAU;
        let tilt = dice.unit() - 0.5;
        Self {
            clock: 0.0,
            seconds,
            held: false,
            fade: 0.0,
            turn,
            tilt,
            scale,
            speed,
        }
    }

    /// Its clip's speed.
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// A run of `dt` seconds: it fades in by 1 a second to 1, holds until its clock reaches its
    /// seconds and fades out by 1 a second.
    pub fn update(&mut self, dt: f32) {
        self.clock += dt;
        if self.clock >= self.seconds && self.held {
            self.fade = (self.fade - dt).max(0.0);
        } else if !self.held {
            self.fade = (self.fade + dt).min(1.0);
            self.held = self.fade >= 1.0;
        }
    }

    /// Whether it has faded out, `max(seconds, 1) + 1` seconds after its start.
    pub fn done(&self) -> bool {
        self.held && self.fade <= 0.0
    }

    /// Its ribbon along the points `points` of its clip, `10·fade` either side.
    pub fn ribbon(&self, points: &[[f32; 3]; 9]) -> BerserkRibbon {
        ribbon(points, (self.turn, self.tilt), 10.0 * self.fade, self.scale)
    }
}

/// The blood bite's star (862 of the mode 1030, `0x793A61`, `0x793230`): `PARTICLE_GLOW07` of the
/// half side 40 in (255, 176, 144), added whole, placed once at a `Bip01 Spine2`, for the bite's
/// hold of 4.4 s.
pub const BITE_GLOW: &str = "PARTICLE_GLOW07";
pub const BITE_GLOW_HALF: f32 = 40.0;
pub const BITE_GLOW_COLOUR: [u8; 3] = [255, 176, 144];
pub const BITE_GLOW_SECONDS: f32 = 4.4;

/// The skull's curse's drops, its glow without the violence, and its blood splashes' colour and
/// reach (862 of the mode 1033, `0x793AA4`, `0x793230`, `0x5B34A8`; the splash's request in the
/// run's case of 1033 at `0x79305A`–`0x79306E`).
pub const CURSE_DROPS: &str = "PARTICLE_DOTS03";
pub const CURSE_GLOW: &str = "PARTICLE_GLOW03";
pub const CURSE_GLOW_HALF: f32 = 30.0;
pub const CURSE_GLOW_COLOUR: [u8; 3] = [255, 51, 51];
pub const CURSE_SPLASH_COLOUR: [u8; 3] = [239, 16, 16];
pub const CURSE_SPLASH_REACH: f32 = 20.0;
/// The seconds to the curse's first blood splash, the start's for every mode of its class
/// (`0x79390A`), and the least to each next, to which the run adds a roll of up to a second
/// (`0x7930ED`–`0x793106`).
const CURSE_FIRST_SPLASH: f32 = 1.5;
const CURSE_SPLASH_EVERY: f32 = 1.0;
/// How long the curse's drops are born, the event's `+0x30`, which is how long the curse holds
/// ([`crate::arts::CURSE_SECONDS`]), and how long it lives with its last drop's 1.7 s.
pub const CURSE_EMITS: f32 = crate::arts::CURSE_SECONDS;
pub const CURSE_LIFE: f32 = CURSE_EMITS + 255.0 / 150.0;
const CURSE_COUNT: usize = 250;

/// The skull's curse at a creature (862 of the mode 1033, its start `0x793AA4`, run `0x792F60`
/// and draw `0x793230`): drops of blood born over its neck for 5 s that fall and grow, darkening
/// from red to nothing over 1.7 s, the drops lying in the world as the neck moves on; and a blood
/// splash beside it at [`CURSE_FIRST_SPLASH`] and at rolled spans after ([`SkullCurse::update`]).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SkullCurse {
    pub system: System,
    size: f32,
    splash: f32,
}

impl SkullCurse {
    /// A curse at a creature of the size `size` (`items.pak +0x14`, 50 for 0).
    pub fn new(size: f32) -> Self {
        Self {
            system: System::new(CURSE_COUNT),
            size,
            splash: CURSE_FIRST_SPLASH,
        }
    }

    pub(super) fn layer(&self) -> Layer {
        Layer {
            life: -150.0,
            size: 0.9 * self.size,
            ..Layer::default()
        }
    }

    pub(super) fn block(&self) -> Block {
        let s = self.size;
        Block {
            buoyancy: spread(1.7 * s, 0.2 * s),
            size: spread(0.4 * s, 0.1 * s),
            angle: spread(std::f32::consts::PI, std::f32::consts::PI),
            velocity: spread([0.0; 3], [0.3 * s, 0.3 * s, 3.0]),
            offset: spread([0.0, 0.0, 0.8 * s], [0.1 * s; 3]),
            interval: 0.008,
            ..Block::default()
        }
    }

    /// Its drops' ramp: (0.996, 0.047, 0) opaque, to (0.645, 0.012, 0) at 0.645 over 124
    /// entries, to (0.539, 0, 0) at 0.547 over 61 and to nothing over 71.
    pub fn ramp() -> Ramp {
        Ramp::new(
            [0.996_093_75, 0.046_875, 0.0, 1.0],
            &[
                ([0.644_531_25, 0.011_718_75, 0.0, 0.644_531_25], 124),
                ([0.539_062_5, 0.0, 0.0, 0.546_875], 61),
                ([0.0; 4], 71),
            ],
        )
    }

    /// A run of `dt` seconds, its neck now at `to` in the models' frame: its drops
    /// age, and through its first 5 s it leaves new ones along the neck's way. The angle of a
    /// blood splash due now, `2π·U`, its next then [`CURSE_SPLASH_EVERY`] plus `U` s on.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) -> Option<f32> {
        let layers = [self.layer()];
        self.system.update(dt, &layers);
        if self.system.clock < CURSE_EMITS {
            self.system
                .emit_along(&[self.block()], &layers, CURSE_COUNT, to, dice);
        }
        self.splash -= dt;
        if self.splash > 0.0 {
            return None;
        }
        let angle = dice.unit() * std::f32::consts::TAU;
        self.splash += CURSE_SPLASH_EVERY + dice.unit();
        Some(angle)
    }

    /// Whether it ended: past its 5 s, its last drop gone.
    pub fn done(&self) -> bool {
        self.system.clock >= CURSE_EMITS && self.system.particles.is_empty()
    }
}
