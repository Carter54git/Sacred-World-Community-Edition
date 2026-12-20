//! The fire skin, the fire spiral and the purgatory: [`fire_skin`], [`fire_circle`], [`hellfire()`]
//! and [`hellfire_column`] (docs/re/effects.md, "The fire skin", "The fire spiral", "The
//! purgatory").

use super::*;

/// The look of the fire skin, `cParticleSystem_fireskin` (821, its start `0x78BE10`, its run
/// `0x78BB00` and its draw `0x78BBA0`; docs/re/effects.md, "The fire skin"), on its bearer for its
/// seconds: a flame every 0.01 s within 15 of its place along x and y, of a half side of 20 ± 10
/// shrinking by 50 a second, standing on its foot, living 0.73 s and playing its 4 × 4 frames
/// once over it, white coming up over its first 32 entries and going to black over the rest,
/// added by its alpha (`0x761B00`'s flags `0x89`); a hero's of `PARTICLE_FIRE02`, a creature's of
/// `PARTICLE_FIRE09` (`+0xA9`; [`FIRE_SKIN_TEXTURES`]). Its light is 200.
pub fn fire_skin(hero: bool) -> Fire {
    let white = |alpha: f32| [1.0, 1.0, 1.0, alpha];
    Fire {
        texture: FIRE_SKIN_TEXTURES[usize::from(!hero)],
        layers: vec![Layer {
            life: -350.0,
            size: -50.0,
            ..Layer::default()
        }],
        blocks: vec![Block {
            size: spread(20.0, 10.0),
            offset: spread([0.0; 3], [15.0, 15.0, 0.0]),
            interval: 0.01,
            ..Block::default()
        }],
        ramps: vec![Ramp::new(
            white(0.0),
            &[(white(1.0), 32), ([0.0, 0.0, 0.0, 1.0], 224)],
        )],
        blends: vec![Blend::Add],
        grid: 4,
        count: FIRE_SKIN_COUNT,
        light: 200.0,
        tinted: false,
    }
}

/// The fire skin's flames' textures, a hero's and a creature's, and its particles at most.
pub const FIRE_SKIN_TEXTURES: [&str; 2] = ["PARTICLE_FIRE02", "PARTICLE_FIRE09"];
const FIRE_SKIN_COUNT: usize = 100;
/// The fire skin's glow under it while it burns (`0x7631E0`): `PARTICLE_GLOW03` of a half side of
/// 60, flat on the ground and added whole, a hero's (255, 192, 1), a creature's (64, 64, 255).
pub const FIRE_SKIN_GLOW_TEXTURE: &str = "PARTICLE_GLOW03";
pub const FIRE_SKIN_GLOW_HALF: f32 = 60.0;
pub const FIRE_SKIN_GLOW_COLOURS: [[f32; 4]; 2] = [
    [1.0, 192.0 / 255.0, 1.0 / 255.0, 1.0],
    [64.0 / 255.0, 64.0 / 255.0, 1.0, 1.0],
];

/// How fast a flame of the fire spiral loses its life, a second (`0x775DF0`'s layer).
pub const FIRE_CIRCLE_FADES: f32 = 350.0;

/// The seconds a flame of the fire spiral lives, its life of 255 lost at [`FIRE_CIRCLE_FADES`]:
/// what its system outlives its emission by, and its object with it (`0x775A70`, `0x5A6210`).
pub const FIRE_CIRCLE_LIVES: f32 = 255.0 / FIRE_CIRCLE_FADES;

/// The look of a flame of the fire spiral 11, `cParticleSystem_fireCircle` (790, its start
/// `0x775DF0`, its run `0x775A70` and its draw `0x775BC0`; docs/re/effects.md, "The fire
/// spiral"), the hero's or a creature's, which goes with its object about the caster's place: a
/// flame every 0.01 s within 7 of its place along x and y, of a half side of 40 ± 20 shrinking by
/// 70 a second, standing on its foot, living [`FIRE_CIRCLE_LIVES`] and playing its 4 × 4 frames
/// once over it, an orange (255, 178, 127) coming up over its first 32 entries and holding to its
/// death, added by its alpha (`0x761B00`'s flags `0x89`), of `PARTICLE_FIRE02`, a creature's
/// `PARTICLE_FIRE09` (`+0xA9`; [`FIRE_SKIN_TEXTURES`]). Its light is 300.
pub fn fire_circle(hero: bool) -> Fire {
    let orange = |alpha: f32| [1.0, SPIRAL_GREEN, SPIRAL_BLUE, alpha];
    Fire {
        texture: FIRE_SKIN_TEXTURES[usize::from(!hero)],
        layers: vec![Layer {
            life: -FIRE_CIRCLE_FADES,
            size: -70.0,
            ..Layer::default()
        }],
        blocks: vec![Block {
            size: spread(40.0, 20.0),
            offset: spread([0.0; 3], [7.0, 7.0, 0.0]),
            interval: 0.01,
            ..Block::default()
        }],
        ramps: vec![Ramp::new(
            orange(0.0),
            &[(orange(1.0), 32), (orange(1.0), 224)],
        )],
        blends: vec![Blend::Add],
        grid: 4,
        count: FIRE_CIRCLE_COUNT,
        light: 300.0,
        tinted: false,
    }
}

/// The green and blue of the fire spiral's and the hero's purgatory's orange, the bytes 178 and 127
/// over 255 (the spiral's constructor `0x775930`, the purgatory's start `0x776860`).
const SPIRAL_GREEN: f32 = 178.0 / 255.0;
const SPIRAL_BLUE: f32 = 127.0 / 255.0;

/// The fire spiral's flame's particles at most (`0x5A0C50`'s count for the type 790).
const FIRE_CIRCLE_COUNT: usize = 100;

/// The look of the purgatory 23, `cParticleSystem_hellFire` (820, its start `0x776860`, its run
/// `0x7762D0` and its draw `0x776390`; docs/re/effects.md, "The purgatory"), which goes with its
/// object for its seconds: its flames as the fire spiral's ([`fire_circle`]) but within 25 of its
/// place, a creature's white of `PARTICLE_FIRE09` (`+0xA9`); and while it burns its column of light
/// ([`hellfire_column`]) and its glow on the ground ([`HELLFIRE_GLOW_HALF`]) in its colour
/// ([`HELLFIRE_COLOURS`]). Its light is 200.
pub fn hellfire(hero: bool) -> Fire {
    let colour = |alpha: f32| {
        if hero {
            [1.0, SPIRAL_GREEN, SPIRAL_BLUE, alpha]
        } else {
            [1.0, 1.0, 1.0, alpha]
        }
    };
    Fire {
        texture: FIRE_SKIN_TEXTURES[usize::from(!hero)],
        blocks: vec![Block {
            size: spread(40.0, 20.0),
            offset: spread([0.0; 3], [25.0, 25.0, 0.0]),
            interval: 0.01,
            ..Block::default()
        }],
        ramps: vec![Ramp::new(
            colour(0.0),
            &[(colour(1.0), 32), (colour(1.0), 224)],
        )],
        count: HELLFIRE_COUNT,
        light: 200.0,
        ..fire_circle(true)
    }
}

/// The purgatory's particles at most (`0x5A0C50`'s count for the type 820).
const HELLFIRE_COUNT: usize = 100;
/// The purgatory's colour (`+0x24C0`), its column's and its glow's: a hero's (255, 192, 1), a
/// creature's (64, 64, 255).
pub const HELLFIRE_COLOURS: [[f32; 3]; 2] = [
    [1.0, 192.0 / 255.0, 1.0 / 255.0],
    [64.0 / 255.0, 64.0 / 255.0, 1.0],
];
/// Its glow (`0x7631E0`): `PARTICLE_GLOW03` of a half side of 75, flat on the ground, added whole.
pub const HELLFIRE_GLOW_TEXTURE: &str = "PARTICLE_GLOW03";
pub const HELLFIRE_GLOW_HALF: f32 = 75.0;

/// The purgatory's column of light (`+0x254C`, `+0x288C`; [`Column`]), of no texture, added by its
/// alpha (`SRCALPHA`, `ONE`) with no faces culled: a cylinder of 12 segments of the radius 7 and the
/// height 200, and its bands from 7 out to 17.5; all in its colour, of the alphas 160 at the
/// cylinder's foot and 128 at the bands', fading to nothing at their tops.
pub fn hellfire_column(hero: bool) -> Column {
    let colour = HELLFIRE_COLOURS[usize::from(!hero)];
    Column {
        radius: 7.0,
        height: 200.0,
        segments: 12,
        band: 17.5,
        foot: colour,
        top: colour,
        alphas: [160.0, 128.0],
        tops: [0.0, 0.0],
    }
}
