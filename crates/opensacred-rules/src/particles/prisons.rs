//! The magic prison and the bubble prison: [`magic_prison`] and [`BubblePrison`]
//! (docs/re/effects.md, "The magic prison", "The bubble prison").

use super::*;

/// The look of a magic bar or barrier of the scripts, `cParticleSystem_magicprison`
/// (`FX_MAGICPRISON`, 854, its start `0x79CC80`, its run `0x79C9F0` and its draw `0x79CA40`;
/// docs/re/effects.md, "The magic prison"), which stands where its record puts it until its
/// `DelNPC`: glows of `PARTICLE_GLOW03` rising within 2 of its place along the ground and up to
/// 100 above it, one every 0.05 s, of a half side of 5 ± 2 growing by 10 a second, drifting up or
/// down by up to 20 a second, living 1.275 s, from (64, 64, 128) to black, added whole (the flags
/// `0x19`); over a glow of `PARTICLE_GLOW03` on the ground ([`PRISON_GLOW_HALF`]). No light.
pub fn magic_prison() -> Fire {
    Fire {
        texture: PRISON_TEXTURE,
        layers: vec![Layer {
            life: -200.0,
            size: 10.0,
            ..Layer::default()
        }],
        blocks: vec![Block {
            buoyancy: spread(0.0, 20.0),
            size: spread(5.0, 2.0),
            offset: spread([0.0, 0.0, 50.0], [2.0, 2.0, 50.0]),
            interval: 0.05,
            ..Block::default()
        }],
        ramps: vec![prison_ramp()],
        blends: vec![Blend::Add],
        grid: 1,
        count: PRISON_COUNT,
        light: 0.0,
        tinted: false,
    }
}

/// The magic prison's ramp (`+0x20A8`): the entry `k` of `⌊64 k / 256⌋` red and green and
/// `⌊128 k / 256⌋` blue, from (63, 63, 127) at a glow's birth to black.
fn prison_ramp() -> Ramp {
    Ramp(std::array::from_fn(|k| {
        let k = f32::from(u16::try_from(k).unwrap_or(0));
        let rg = (64.0 * k / 256.0).trunc() / 255.0;
        [rg, rg, (128.0 * k / 256.0).trunc() / 255.0, 1.0]
    }))
}

/// Its texture, its glows at most (`0x5A0C50`'s count for the type 854), and its glow on the
/// ground (`0x7631E0`): a half side of 40 in (128, 128, 255), added by its alpha over the opaque
/// texture.
pub const PRISON_TEXTURE: &str = "PARTICLE_GLOW03";
const PRISON_COUNT: usize = 100;
pub const PRISON_GLOW_HALF: f32 = 40.0;
pub const PRISON_GLOW_COLOUR: [f32; 4] = [128.0 / 255.0, 128.0 / 255.0, 1.0, 1.0];
/// Its sound as it is made (`0x79CC80`): `SPELL_BANNKREIS` once, at the rate's factor 0.5.
pub const PRISON_SOUND: u32 = 2029;

/// The bubble prison's textures (`0x79C380`): its glowing ring on the ground and its cylinders'
/// blobs, white in their alpha.
pub const BUBBLE_RING: &str = "FX_RINGXGLOW";
pub const BUBBLE_BLOB: &str = "PARTICLE_BLOB01";
/// Its ring's half side and colour, flat on the ground under it, added whole (`0x79C570`'s
/// `0x7631E0`).
pub const BUBBLE_RING_HALF: f32 = 85.0;
pub const BUBBLE_RING_COLOUR: u32 = 0xFFD0_80FF;
/// Its cylinders' colour, added by their alpha, their radius, their height, their sides and their
/// count (`0x79C380`).
pub const BUBBLE_COLOUR: u32 = 0xFFA0_60FF;
pub const BUBBLE_RADIUS: f32 = 35.0;
pub const BUBBLE_HIGH: f32 = 40.0;
pub const BUBBLE_SIDES: u8 = 12;
pub const BUBBLE_CYLINDERS: usize = 10;
/// The height past which its last cylinder starts again from the ground (`0x79C490`).
const BUBBLE_RISES_TO: f32 = 150.0;

/// A side of a cylinder: its four corners in the models' frame, the foot's two and then the
/// top's, and their texture's points.
pub type BubbleSide = ([[f32; 3]; 4], [[f32; 2]; 4]);

/// The bubble prison (853, `FX_BUBBLEPRISON`, `cParticleSystem_bubbleprison`, its constructor
/// `0x79C380`, start `0x79C860`, run `0x79C490` and draw `0x79C570`; #2750), which a script's
/// `CreateObj` stands about a captive (the Daemon's quest 209's Seraphim, `buble1`): a ring of
/// [`BUBBLE_RING`] flat on the ground, and ten open cylinders of [`BUBBLE_BLOB`] about its place,
/// each turning about the upright at its own speed at its own height, its texture once around;
/// nine stand within the first 64 over the ground, and the last rises ever faster to 150 and
/// starts again from the ground. It has no particles and no light, and stands until its `DelNPC`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BubblePrison {
    pub(super) turns: [f32; BUBBLE_CYLINDERS],
    pub(super) speeds: [f32; BUBBLE_CYLINDERS],
    pub(super) heights: [f32; BUBBLE_CYLINDERS],
}

impl BubblePrison {
    /// A prison as it starts (`0x79C860`): the cylinder `k` turned at random, turning at 3 to 10
    /// radians a second, and at most `3k` over the ground at random; then the last turned anew, 0.02
    /// over the ground and turning at 1 to 11.
    pub fn new(dice: &mut impl Dice) -> Self {
        let mut turns = [0.0; BUBBLE_CYLINDERS];
        let mut speeds = [0.0; BUBBLE_CYLINDERS];
        let mut heights = [0.0; BUBBLE_CYLINDERS];
        for (k, ((turn, speed), height)) in
            (0_u8..).zip(turns.iter_mut().zip(&mut speeds).zip(&mut heights))
        {
            *turn = dice.unit() * std::f32::consts::TAU;
            *speed = dice.unit() * 7.0 + 3.0;
            *height = f32::from(k) * 3.0 * dice.unit();
        }
        let last = BUBBLE_CYLINDERS - 1;
        turns[last] = dice.unit() * std::f32::consts::TAU;
        heights[last] = 0.02;
        speeds[last] = dice.unit() * 10.0 + 1.0;
        Self {
            turns,
            speeds,
            heights,
        }
    }

    /// A run of `dt` seconds (`0x79C490`): each cylinder turns by its speed; the last rises by four
    /// times its height a second and turns faster by 3 a second, and past 150 it starts again 0.01
    /// to 0.03 over the ground, turned at random and turning at 4 to 5.
    pub fn update(&mut self, dt: f32, dice: &mut impl Dice) {
        for (turn, speed) in self.turns.iter_mut().zip(&self.speeds) {
            *turn += dt * speed;
        }
        let last = BUBBLE_CYLINDERS - 1;
        self.heights[last] *= dt * 4.0 + 1.0;
        self.speeds[last] += dt * 3.0;
        if self.heights[last] > BUBBLE_RISES_TO {
            self.heights[last] = dice.unit() * 0.02 + 0.01;
            self.turns[last] = dice.unit() * std::f32::consts::TAU;
            self.speeds[last] = dice.unit() + 4.0;
        }
    }

    /// Its cylinders' turns and heights now.
    pub fn cylinders(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.turns.iter().copied().zip(self.heights.iter().copied())
    }

    /// The sides of a cylinder turned by `turn` and `height` over its place, in the models' frame
    /// (`0x79C380`'s strip of 26 points, its world matrix the turn about the upright and the
    /// height): the point `j` of its foot at `(35 sin(jπ/6 − turn), 35 cos(jπ/6 − turn))`, its
    /// top 40 higher, its texture's `u` `j/12` along it and its `v` 1 at the foot and 0 at the top.
    pub fn sides(turn: f32, height: f32) -> impl Iterator<Item = BubbleSide> {
        let point = move |j: u8, up: f32| {
            let angle = f32::from(j) * std::f32::consts::TAU / f32::from(BUBBLE_SIDES) - turn;
            [
                BUBBLE_RADIUS * angle.sin(),
                BUBBLE_RADIUS * angle.cos(),
                height + up,
            ]
        };
        let u = |j: u8| f32::from(j) / f32::from(BUBBLE_SIDES);
        (0..BUBBLE_SIDES).map(move |j| {
            (
                [
                    point(j, 0.0),
                    point(j + 1, 0.0),
                    point(j + 1, BUBBLE_HIGH),
                    point(j, BUBBLE_HIGH),
                ],
                [[u(j), 1.0], [u(j + 1), 1.0], [u(j + 1), 0.0], [u(j), 0.0]],
            )
        })
    }
}
