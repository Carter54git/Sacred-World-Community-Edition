//! The hits' sights: the combat arts' hit sparks ([`Sparks`], [`sparks_of`], [`hit_sparks`]) and
//! the butterflies about a knocked-out head ([`Knockout`]) (docs/re/effects.md, "The hit sparks",
//! "The butterflies over a head").

use super::*;

/// The butterflies about a head (874, `cParticleSystem_knockout`; its start `0x79BDC0`, its run
/// `0x79B920`, its draw `0x79BBB0`; #3023): five of `PARTICLE_BUTTERFLY01`'s 8 × 8 frames, each
/// circling its bearer's head, which the object follows (the FX event `0x62`, the bone 20
/// `Bip01 Head`), at 7 to 12 units off it along the ground and 10 to 12 above it, 4 to 6 radians a
/// second, of half side 3 to 5, its frame playing the 64 over 2.55 s; in the event's colour (`+0x3C`)
/// laid over by its alpha and tinted by the light (the draw's flags `0x40`), for the event's
/// milliseconds (`+0x38`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Knockout {
    butterflies: [Butterfly; KNOCKOUT_COUNT],
    age: f32,
    lasts: f32,
    alive: bool,
}

/// A butterfly of [`Knockout`]: where it flies from its bearer's head in the models' frame, its
/// half side, its life of 0 to 255, which plays its frames, and its turn's speed.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Butterfly {
    pub offset: [f32; 3],
    pub size: f32,
    pub life: f32,
    pub(super) spin: f32,
}

/// The butterflies' count, their texture and its grid.
pub const KNOCKOUT_COUNT: usize = 5;
pub const KNOCKOUT_TEXTURE: &str = "PARTICLE_BUTTERFLY01";
pub const KNOCKOUT_GRID: u8 = 8;
/// The colour of the butterflies of the effect 31 (`0xFF6060FF` at `0x584455` and `0x584564`), and
/// of a knock-down's, white for 6 s (`0x56E7D6`).
pub const KNOCKOUT_COLOUR: [f32; 4] = [96.0 / 255.0, 96.0 / 255.0, 1.0, 1.0];
pub const KNOCKED_DOWN_COLOUR: [f32; 4] = [1.0; 4];
pub const KNOCKED_DOWN_SECONDS: f32 = 6.0;
/// How long the white butterflies of a hero's follower that falls unconscious to rise again
/// circle its head, its 20 s of lying (`0x53EA1E`–`0x53EAB3`, its `+0x38` 20,000 ms; #3087).
pub const FAINTED_SECONDS: f32 = 20.0;
/// How long the butterflies of the effect 31 last for each unit of its art, in seconds (150 ms).
const KNOCKOUT_PER_ART: f32 = 0.15;
/// How fast a butterfly's life falls, a second, and its whole cycle.
const KNOCKOUT_LIFE_FALLS: f32 = 100.0;
const KNOCKOUT_LIFE: f32 = 255.0;

/// How long the butterflies of an effect 31 of the art `art` last (`0x58445A`: 150 ms a unit).
pub fn knockout_seconds(art: u32) -> f32 {
    f32::from(u16::try_from(art).unwrap_or(u16::MAX)) * KNOCKOUT_PER_ART
}

impl Knockout {
    /// The butterflies of a start for `seconds`, rolled at their first run.
    pub fn new(seconds: f32) -> Self {
        Self {
            butterflies: [Butterfly::default(); KNOCKOUT_COUNT],
            age: 0.0,
            lasts: seconds,
            alive: true,
        }
    }

    /// A run of `dt` seconds (`0x79B920`): at its first, each butterfly's half side `3 + 2r`, its
    /// direction along the ground at random times `7 + 5r`, its height `10 + 2r` and its turn
    /// `4 + 2r` radians a second; past its seconds it ends; each one's life falls by 100 a
    /// second, round from 0 to 255, and it turns about the head by its speed.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        if self.age == 0.0 {
            for butterfly in &mut self.butterflies {
                butterfly.size = 2.0 * dice.unit() + 3.0;
                let y = 2.0 * dice.unit() - 1.0;
                let x = 2.0 * dice.unit() - 1.0;
                let length = (x * x + y * y).sqrt();
                let (x, y) = if length >= 1e-7 {
                    (x / length, y / length)
                } else {
                    (0.0, 0.0)
                };
                let far = dice.unit() * 5.0 + 7.0;
                let z = 2.0 * dice.unit() + 10.0;
                butterfly.offset = [x * far, y * far, z];
                butterfly.spin = 2.0 * dice.unit() + 4.0;
            }
        }
        if self.lasts < self.age {
            self.alive = false;
        }
        for butterfly in &mut self.butterflies {
            butterfly.life -= dt * KNOCKOUT_LIFE_FALLS;
            if butterfly.life < 0.0 {
                butterfly.life += KNOCKOUT_LIFE;
            }
            let (sin, cos) = (dt * butterfly.spin).sin_cos();
            let [x, y, z] = butterfly.offset;
            butterfly.offset = [x * cos - y * sin, y * cos + x * sin, z];
        }
        self.age += dt;
    }

    /// Whether its seconds ran out.
    pub fn done(&self) -> bool {
        !self.alive
    }

    /// Its butterflies.
    pub fn butterflies(&self) -> &[Butterfly] {
        &self.butterflies
    }
}

impl Butterfly {
    /// Its frame of the grid's 64, by its life (`⌊(255 − life)·64/256⌋`, the draw's flags without
    /// `0x100`).
    pub fn frame(&self) -> u8 {
        let cells = f32::from(KNOCKOUT_GRID) * f32::from(KNOCKOUT_GRID);
        let frame = ((KNOCKOUT_LIFE - self.life) * cells / 256.0).floor();
        u8::try_from(frame_index(frame)).unwrap_or(0)
    }
}

/// A frame's index of its float, held within the grid.
fn frame_index(frame: f32) -> u16 {
    let cells = u16::from(KNOCKOUT_GRID) * u16::from(KNOCKOUT_GRID);
    (0..cells)
        .rev()
        .find(|&index| f32::from(index) <= frame)
        .unwrap_or(0)
}

/// The combat arts' hit sparks (docs/re/effects.md, "The hit sparks"): the five classes of the
/// heroes' strikes, `FX_GLAD_SM_HIT` (842), `FX_SERA_SM_HIT` (843), `FX_ELVE_SM_HIT` (860),
/// `FX_VAMP_SM_HIT` (862) and `FX_DARK_SM_HIT` (864), which differ in their count, their colour and
/// one texture alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sparks {
    Glad,
    Sera,
    Elve,
    Vamp,
    Dark,
}

/// Where a strike's sparks burst: at the struck creature's neck (bone 3, `Bip01 Neck`), else its
/// root (bone 0, where its model has no neck, `0x44CB80`); at its root (bone 0); or at the striker's
/// own foot (the bones 36, the right, and 37, the left), as the kicks make them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SparksAt {
    Neck,
    Root,
    RightFoot,
    LeftFoot,
}

/// The sparks that a strike of the art `art` makes and where (the heroes' executors' sites,
/// `0x4FF0B0` to `0x5192E0`, the FX events `0x42`, `0x44`, `0x55`, `0x57`, `0x59`), whether it lands
/// or not: the `Attacke`s, `Hardhit`s and `Rundum`s of every class but the Daemon's `Rundum`
/// 1090, the kicks, the Gladiator's 1012 and 1014, the Seraphim's 1017, 1020 and 1054, the
/// Dwarf's 1084 and the Daemon's 1091; the Gladiator's hurled weapon 1013 at the creature it
/// strikes (`0x44E570`) and the Wood Elf's explosive arrow 1004 at one its strike leaves alive
/// ([`sparks_if_alive`], `0x5BC958`; #3129); none for the other arts.
pub fn sparks_of(art: u16) -> Option<(Sparks, SparksAt)> {
    let (sparks, at) = match art {
        // The Gladiator's, the Dwarf's and the Daemon's, and the Vampiress's kick.
        1012 | 1014 | 1057..=1059 | 1078..=1080 | 1084 | 1091 | 1092 => {
            (Sparks::Glad, SparksAt::Neck)
        }
        // The hurled weapon's object 864 (`FX_DARK_SM_HIT`), the Dark Elf's class's burst.
        1013 => (Sparks::Dark, SparksAt::Neck),
        1060 | 1041 | 1076 => (Sparks::Glad, SparksAt::RightFoot),
        // The Seraphim's, and the Mage's `Hardhit` and `Rundum`.
        1000 | 1001 | 1020 | 1054 | 1069..=1071 => (Sparks::Sera, SparksAt::Neck),
        1072 => (Sparks::Sera, SparksAt::LeftFoot),
        1017 => (Sparks::Sera, SparksAt::Root),
        // The Wood Elf's, her explosive arrow's, and the Mage's `Attacke`.
        1002 | 1004 | 1061..=1063 => (Sparks::Elve, SparksAt::Neck),
        1038..=1040 | 1073..=1075 => (Sparks::Vamp, SparksAt::Neck),
        1065..=1068 => (Sparks::Dark, SparksAt::Neck),
        _ => return None,
    };
    Some((sparks, at))
}

/// Whether the sparks of a strike of the art `art` light the night under the struck creature
/// rather than under the striker: the Dark Elf's kick, whose object its FX event makes at its
/// target's place (`0x507CD7`; docs/re/arts.md, "The kicks"; docs/re/effects.md, "The hit sparks:
/// `cParticleSystem_*_sm_hit`").
pub fn sparks_lit_at_struck(art: u16) -> bool {
    art == crate::casts::DARK_ELFS_KICK
}

/// Whether the sparks of the art `art` burst only at a creature that its strike leaves alive, the
/// strike resolved first: the explosive arrow 1004's (`0x5BC8FE` to `0x5BC958`), whose dead burst
/// instead.
pub fn sparks_if_alive(art: u16) -> bool {
    art == 1004
}

impl Sparks {
    /// Its particles (the class's whole count, burst at once).
    pub fn count(self) -> usize {
        match self {
            Self::Glad => 600,
            Self::Sera => 151,
            Self::Elve => 152,
            Self::Vamp => 250,
            Self::Dark => 153,
        }
    }

    /// Its texture: `PARTICLE_SPARK06`, the Vampiress's `PARTICLE_GLOW07`.
    pub fn texture(self) -> &'static str {
        match self {
            Self::Vamp => "PARTICLE_GLOW07",
            _ => "PARTICLE_SPARK06",
        }
    }

    /// Its ramp's entry `i`, from the death (0) to the birth (255), with `h = ⌊i/2⌋`: the
    /// Gladiator's and the Wood Elf's (h, i, h) green, the Seraphim's (h, h, i) blue, the
    /// Vampiress's (i, h, h) red, the Dark Elf's (i, i, h) yellow; added whole, as the original's
    /// `ONE`, `ONE` adds it whatever its alpha (`0x78F323`, `0x79054B`, `0x791530`, `0x793A10`,
    /// `0x794E47`).
    pub fn ramp(self) -> Ramp {
        Ramp(std::array::from_fn(|i| {
            let full = u8::try_from(i).unwrap_or(u8::MAX);
            let (i, h) = (f32::from(full) / 255.0, f32::from(full / 2) / 255.0);
            match self {
                Self::Glad | Self::Elve => [h, i, h, 1.0],
                Self::Sera => [h, h, i, 1.0],
                Self::Vamp => [i, h, h, 1.0],
                Self::Dark => [i, i, h, 1.0],
            }
        }))
    }
}

/// A strike's sparks of the class `sparks` (the default of the five classes' starts, `0x78F180`,
/// `0x790340`, `0x791410`, `0x7938D0`, `0x794CE0`): all at once about the point it bursts at, each
/// of a buoyancy of 180 ± 40, so that it falls, a size of 6 ± 1 shrinking by 4 a second, the
/// velocity (0, 0, 60) ± 40 and the place ± 10 on each axis, living 1.275 s, drawn added and not
/// turned (the flags `0x19`) in its class's ramp. Its light ([`SPARKS_LIGHT`]) is not the burst's:
/// it lies at the striker.
pub fn hit_sparks(sparks: Sparks, dice: &mut impl Dice) -> Burst {
    let block = Block {
        buoyancy: spread(180.0, 40.0),
        size: spread(6.0, 1.0),
        velocity: spread([0.0, 0.0, 60.0], [40.0; 3]),
        offset: spread([0.0; 3], [10.0; 3]),
        ..Block::default()
    };
    let particles = (0..sparks.count())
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
    Burst {
        texture: sparks.texture(),
        grid: 1,
        blend: Blend::Add,
        layer: Layer {
            life: -200.0,
            size: -4.0,
            ..Layer::default()
        },
        ramp: sparks.ramp(),
        particles,
        ground: None,
        light: 0.0,
        tinted: false,
        trail: false,
        stream: None,
    }
}
