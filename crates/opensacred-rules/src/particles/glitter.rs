//! The items' glitter and their own glows: the glitter over an item on the ground ([`glitter()`],
//! [`Spark`]), a mouse event's sparks ([`event_sparks`]), an arrow's fire or poison
//! ([`ArrowSparks`]), the burning bones ([`BurningBone`], [`blaze_bones`]) and what an item draws
//! of its own ([`own_glows`], [`OwnGlows`], [`Glow`], [`GlowLine`]) (docs/re/items.md, "The
//! glitter"; docs/re/effects.md, "The arrows' elements").

use super::*;

/// The glitter's numbers (`0x8E808C`), whose sines move its sparks; the mouse events' sparks
/// take the sixteen after them (`0x8E80CC`), which hold the same numbers.
const GLITTER: [f32; 16] = [
    1.3452, 6.6458, 4.6646, 2.7472, 6.4337, 4.5351, 1.7371, 0.9962, 2.5993, 3.9645, 2.3992, 1.7379,
    2.8925, 0.0085, 6.7786, 5.5555,
];

/// The sparks of the glitter at each `DETAILLEVEL`, 0 to 2 (2 in the installation).
pub const GLITTER_SPARKS: [u8; 3] = [3, 5, 8];
/// A spark's coloured square's half side, and its grey square's colour, in the frame's values.
pub const SPARK_HALF: f32 = 4.0;
pub const SPARK_GREY: f32 = 187.0 / 255.0;

/// A spark of the glitter: its offset from the glitter's point (across, along, up), its coloured
/// square's colour, and its grey square's half side, in the models' units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spark {
    pub offset: [f32; 3],
    pub colour: [f32; 3],
    pub half: f32,
}

/// The glitter over an item that lies on the ground, at its time `t` (`sdk_GLOW`, `0x408B70`;
/// docs/re/items.md, "The glitter"): the half of the game's seconds plus its object's phase. Each
/// of its `count` sparks wanders within 10 of the point by the sines of [`GLITTER`], its coloured
/// square turning round the hues in two seconds, its grey square's half side from 1 to 3.
pub fn glitter(t: f32, count: u8) -> Vec<Spark> {
    sparks(t, count, false)
}

/// The sparks of a mouse event that neither hides nor blinks, at its time `t` (`0x409D00`, the
/// cursed gold's; docs/re/containers.md, "The mouse events"): as the glitter's, but each rising
/// `25 |sin(3t + a[i + 6])|` above the point, its coloured square at half the glitter's value.
pub fn event_sparks(t: f32, count: u8) -> Vec<Spark> {
    sparks(t, count, true)
}

/// The glitter's sparks, or a mouse event's where `event`.
fn sparks(t: f32, count: u8, event: bool) -> Vec<Spark> {
    let a = |i: i32| GLITTER[usize::try_from(i.rem_euclid(16)).unwrap_or(0)];
    let wave = |i: i32, [p, q, r, s]: [i32; 4]| {
        let first = (t * a(i + p) + a(i + q)).sin();
        (first, first * ((t * a(i + r) + a(i + s)).sin() + 1.0) * 5.0)
    };
    let value = if event { 125.0 } else { 250.0 } / 255.0;
    (1..=i32::from(count))
        .map(|i| {
            let (_, across) = wave(i, [-6, -7, -5, 0]);
            let (_, along) = wave(i, [7, -8, 5, 1]);
            let (rise, up) = wave(i, [4, 6, 2, 3]);
            let up = if event {
                (3.0 * t + a(i + 6)).sin().abs() * 25.0
            } else {
                up
            };
            let hue = (a(i + 4) - t).rem_euclid(1.0);
            Spark {
                offset: [across, along, up],
                colour: hue_colour(hue, value),
                half: rise + 2.0,
            }
        })
        .collect()
}

/// The colour of the hue `hue` (0 to 1) at the value `value` and full saturation, round the wheel
/// from blue through cyan, green, yellow, red and magenta (`0x642420`).
pub(super) fn hue_colour(hue: f32, value: f32) -> [f32; 3] {
    let at = hue.clamp(0.0, 1.0) * 6.0;
    let sextant = at.floor().min(5.0);
    let share = at - sextant;
    let (rising, falling) = (share * value, (1.0 - share) * value);
    match sextant {
        0.0 => [0.0, rising, value],
        1.0 => [0.0, value, falling],
        2.0 => [rising, value, 0.0],
        3.0 => [value, falling, 0.0],
        4.0 => [value, 0.0, rising],
        _ => [falling, 0.0, value],
    }
}

/// The frame of a grid's flip-book that a particle of the life `life` shows, played once over its
/// life (`0x761B00` with a grid and no flag `0x100`): `⌊(255 − life) · G² / 256⌋` of the `G × G`
/// frames, row by row.
pub fn age_frame(life: f32, grid: u8) -> u8 {
    let frames = f32::from(grid) * f32::from(grid);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a frame below the grid's count, at most 255"
    )]
    let frame = ((255.0 - life.clamp(0.0, 255.0)) * frames / 256.0) as u32;
    u8::try_from(frame.min(u32::from(grid) * u32::from(grid) - 1).min(255)).unwrap_or(0)
}

/// The sparks' texture of an arrow's fire and poison, and their particles at most (`0x5A0C50`).
pub const ARROW_SPARKS_TEXTURE: &str = "PARTICLE_GLOW01";
const ARROW_SPARKS_COUNT: usize = 500;

/// The sparks of an arrow's fire or poison, `cParticleSystem_magicfire` (`FX_MAGICFIRE`, 796, its
/// start `0x77A8E0`, its run `0x77A650` and its draw `0x77A6C0`) and `cParticleSystem_magicgift`
/// (`FX_MAGICGIFT`, 808, `0x77C3E0`), of the variant 1, at the share `share` that its event
/// carries (`+0x3C`, in thousandths): 0 for an arrow, its element's for a weapon in hand; a
/// spark of `PARTICLE_GLOW01` every 0.1 s at a point at random along the arrow's shaft (its bones
/// `weapon_fx01` and `weapon_fx02`, `0x766200`), of the size `2·(share + 1)` growing by
/// `15·share + 10` a second, living 0.425 s (−600), riding with the arrow (the system's flags
/// `0x1204`), added by the alpha of its life in its element's colour; the fire lights the night
/// by `200 + 200·share`.
#[derive(Clone, Debug, PartialEq)]
pub struct ArrowSparks {
    pub system: System,
    pub(super) share: f32,
    colour: [f32; 3],
    lights: bool,
}

impl ArrowSparks {
    /// The sparks of an arrow of `element`: of the share 0 whatever its element's, which its shot's
    /// event carries (`0x5BD76E`, #2093); the arrow's own share sizes its line of glows alone.
    pub fn of_arrow(element: crate::arrows::Element) -> Option<Self> {
        Self::new(element, 0.0)
    }

    /// The sparks of a weapon in hand of `element` at `share`: its share in thousandths, truncated,
    /// as its event carries it (`0x5CE308`) and the start takes it back (`0x77A8E0`).
    pub fn of_weapon(element: crate::arrows::Element, share: f32) -> Option<Self> {
        Self::new(element, (share * 1000.0).trunc() * 0.001)
    }

    /// The sparks of `element` at `share`: none of the magic, which only glows.
    fn new(element: crate::arrows::Element, share: f32) -> Option<Self> {
        let (colour, lights) = match element {
            crate::arrows::Element::Fire => ([255.0, 136.0, 68.0], true),
            crate::arrows::Element::Poison => ([68.0, 255.0, 68.0], false),
            crate::arrows::Element::Magic => return None,
        };
        Some(Self {
            system: System::new(ARROW_SPARKS_COUNT),
            share,
            colour: colour.map(|c: f32| c / 255.0),
            lights,
        })
    }

    pub(super) fn layer(&self) -> Layer {
        Layer {
            life: -600.0,
            size: self.share * 15.0 + 10.0,
            ..Layer::default()
        }
    }

    pub(super) fn block(&self) -> Block {
        Block {
            size: spread((self.share + 1.0) * 2.0, 0.0),
            interval: 0.1,
            ..Block::default()
        }
    }

    /// A spark's colour at its life: its element's, at the alpha of its life (the draw's flag 2).
    pub fn colour(&self, life: f32) -> [f32; 4] {
        let [r, g, b] = self.colour;
        [r, g, b, life.clamp(0.0, 255.0) / 255.0]
    }

    /// Its light's radius: the fire's `200 + 200·share` (`0x77A9C7`), none of the poison.
    pub fn light(&self) -> f32 {
        if self.lights {
            self.share * 200.0 + 200.0
        } else {
            0.0
        }
    }

    /// A run of `dt` seconds, the arrow's shaft now at `to` in its frame: its sparks
    /// age, and new ones rise along the way the shaft swept.
    pub fn update(&mut self, dt: f32, to: [[f32; 3]; 2], dice: &mut impl Dice) {
        let layers = [self.layer()];
        self.system.update(dt, &layers);
        self.system
            .emit_along_segment(&[self.block()], &layers, ARROW_SPARKS_COUNT, to, dice);
    }
}

/// The burning bone's texture, its grid and its light (`0x775420`, `0x77583D`).
pub const BURNING_BONE_TEXTURE: &str = "PARTICLE_FIRE01";
pub const BURNING_BONE_GRID: u8 = 4;
pub const BURNING_BONE_LIGHT: f32 = 150.0;
/// Its particles at most (`0x5A0C50`), and how long it makes flames past its start.
const BURNING_BONE_COUNT: usize = 300;
const BURNING_BONE_BURNS: f32 = 0.5;

/// The bones of the table of bones' names that a blaze rolls, 0 to 49, and the `+0x34` of each
/// that burns (`0x584E17` to `0x584F60`, #4098).
pub const BLAZE_BONES: usize = 50;
const BLAZE_SIZE: f32 = 100.0;

/// The bones of the table of bones' names that a blaze rolls to burn (`0x584E17` to `0x584F60`,
/// #4098): as the effect 62's burn in fire is added on a creature, each of the bones 0 to 49 of a
/// roll of 0 to 2 (`0x443B20(0, 2)`) of 0, about a third of them; of those the creature's
/// skeleton holds, each burns ([`BurningBone::blaze`]).
pub fn blaze_bones(dice: &mut impl Dice) -> Vec<usize> {
    (0..BLAZE_BONES).filter(|_| dice.below(3) == 0).collect()
}

/// The parts of a second by which a blaze's bones count their burn's delay (the float 10 at
/// `0x89076C`).
const BLAZE_TENTHS: f32 = 10.0;

/// A burning bone, `cParticleSystem_burningBone` (`FX_BURNING_BONE`, 788, its start `0x775750`
/// and its run `0x7754B0`), which keeps to its creature's bone (the FX event `0x14`, the bone 20,
/// `Bip01 Head`): from `−0.1·delay` until 0.5 s on its clock a flame of `PARTICLE_FIRE01` every
/// 0.02 s within 6 of the bone on each axis, of the velocity (5, 5, 15) ± 3, a buoyancy of
/// −100 ± 20 that falls by 100 a second, so that it rises ever faster, of a size by the event's
/// `+0x34` (10 for 0, a fifth of it up to 60, else 12) growing by 4 a second, living 0.36 s
/// (−700), in a grey of `+0x34 + 35` (white for 0 and above 220), added whole, turned, its 4 × 4
/// frames played once over its life; it lights the night by 150 and ends with its last flame.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BurningBone {
    pub system: System,
    pub(super) clock: f32,
    pub(super) size: f32,
    pub grey: f32,
    pub(super) burning: bool,
}

impl BurningBone {
    /// A burning bone of the event's `+0x34` `size` and `+0x3C` `delay`.
    pub fn new(size: f32, delay: u32) -> Self {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a grey of 0 to 255 or more, truncated as `__ftol` does"
        )]
        let grey = (size + 35.0).max(0.0) as u32;
        let grey = if grey > 255 || grey == 35 { 255 } else { grey };
        let flame = if size == 0.0 {
            10.0
        } else if size <= 60.0 {
            size * 0.2
        } else {
            12.0
        };
        let delay = f32::from(u16::try_from(delay).unwrap_or(u16::MAX));
        Self {
            system: System::new(BURNING_BONE_COUNT),
            clock: delay * -0.1,
            size: flame,
            grey: f32::from(u8::try_from(grey).unwrap_or(u8::MAX)) / 255.0,
            burning: true,
        }
    }

    /// A bone of a blaze of the burn's `seconds` (`0x584F60`, #4098): of the `+0x34` 100, flames
    /// of the size 12 in the grey 135, from its clock's whole tenths of `seconds` back
    /// ([`BLAZE_TENTHS`]) on.
    pub fn blaze(seconds: f32) -> Self {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "tenths of a burn's seconds, whole as `__ftol` makes them"
        )]
        let delay = (seconds * BLAZE_TENTHS) as u32;
        Self::new(BLAZE_SIZE, delay)
    }

    fn layer() -> Layer {
        Layer {
            buoyancy: -100.0,
            life: -700.0,
            size: 4.0,
            ..Layer::default()
        }
    }

    fn block(&self) -> Block {
        Block {
            buoyancy: spread(-100.0, 20.0),
            size: spread(self.size, 0.0),
            velocity: spread([5.0, 5.0, 15.0], [3.0; 3]),
            offset: spread([0.0; 3], [6.0; 3]),
            interval: 0.02,
            ..Block::default()
        }
    }

    /// A run of `dt` seconds, its bone now at `to` in its frame (`0x7754B0`): its
    /// flames age and, until its clock passes 0.5 s, new ones leave along the way.
    pub fn update(&mut self, dt: f32, to: [f32; 3], dice: &mut impl Dice) {
        self.clock += dt;
        let layers = [Self::layer()];
        self.system.update(dt, &layers);
        if self.burning {
            let block = self.block();
            self.system
                .emit_along(&[block], &layers, BURNING_BONE_COUNT, to, dice);
        }
        if self.clock > BURNING_BONE_BURNS {
            self.burning = false;
        }
    }

    /// Whether it ended: its flames done and gone.
    pub fn done(&self) -> bool {
        !self.burning && self.system.particles.is_empty()
    }
}

/// The texture of an item's lines of glows (`0x40DA80`, the display's `+0xD4`, loaded at
/// `0x401353`).
pub const GLOW_LINE_TEXTURE: &str = "PARTICLE_GLOW01";

/// A line of glows that an item draws of its own (`0x5BEE90`, through `0x40DA80`): its glows a
/// unit of its length, the half side of each, and its colour (`0xAARRGGBB`), added by its alpha
/// (the source's alpha, the render flag 8 off).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlowLine {
    pub density: f32,
    pub half: f32,
    pub argb: u32,
}

impl GlowLine {
    /// Its colour, red, green, blue and alpha.
    pub fn colour(&self) -> [f32; 4] {
        argb(self.argb)
    }

    /// Its glows' points from `a` to `b`: `⌊length · density⌋` of them, at least one, from `a`
    /// on at even steps, `b` left out.
    pub fn points(&self, a: [f32; 3], b: [f32; 3]) -> Vec<[f32; 3]> {
        let step = std::array::from_fn::<f32, 3, _>(|axis| b[axis] - a[axis]);
        let length = step.iter().map(|d| d * d).sum::<f32>().sqrt();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a count of glows, truncated as `__ftol` does"
        )]
        let count = ((length * self.density) as u32).max(1);
        let count_f = f64::from(count);
        (0..count)
            .map(|k| {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "a share of the line of 0 to 1"
                )]
                let share = (f64::from(k) / count_f) as f32;
                std::array::from_fn(|axis| a[axis] + step[axis] * share)
            })
            .collect()
    }
}

/// The segments of an item's line of glows over the first `found` of its bones 15, 16 and 17
/// (`weapon_fx01` to `weapon_fx03`, `0x5BEE90`): a glow at the first for one, from the first to
/// the second for two, and on from the second to the third for three; none for none.
pub fn glow_segments(found: usize) -> &'static [(usize, usize)] {
    match found {
        0 => &[],
        1 => &[(0, 0)],
        2 => &[(0, 1)],
        _ => &[(0, 1), (1, 2)],
    }
}

/// A glow that an item draws of its own at one of its bones (`0x5BEE90`, through `0x40E2B0`): its
/// half side, its colour (`0xAARRGGBB`), added whole (the source `ONE`, the render flag 8), and
/// its texture (the display's `+0xD8` or `+0xE0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub half: f32,
    pub argb: u32,
    pub texture: &'static str,
}

impl Glow {
    /// Its colour, red, green, blue and alpha.
    pub fn colour(&self) -> [f32; 4] {
        argb(self.argb)
    }
}

/// The bones at which an item's model glows blue, as many of them from the first as it has
/// (`0x5BE5E0`, the names of `0x401010`): the Seraphim's wings 2 and 4, her lance and her long
/// swords.
pub const BLUE_GLOW_BONES: [&str; 10] = [
    "stdfx_bone01",
    "stdfx_bone02",
    "stdfx_bone03",
    "stdfx_bone04",
    "stdfx_bone05",
    "stdfx_bone06",
    "stdfx_bone07",
    "stdfx_bone08",
    "stdfx_bone09",
    "stdfx_bone10",
];

/// The glow at each of those bones (`0x5BF433`): of a half side 15, blue, of `PARTICLE_GLOW03`.
pub const BLUE_GLOW: Glow = Glow {
    half: 15.0,
    argb: 0xFF10_80FF,
    texture: "PARTICLE_GLOW03",
};

/// The bones at which the wings of the second renderer's effect 9 glitter (`0x5BF540`), and
/// their glitter's texture (the display's `+0xE0`).
pub const GLITTER_BONES: [&str; 4] = ["sera03_fx0", "sera03_fx1", "sera03_fx2", "sera03_fx3"];
pub const GLITTER_TEXTURE: &str = "PARTICLE_SERA03";

/// A glitter's glow at each of those bones and each frame (`0x5BF576`): white, of
/// `PARTICLE_SERA03`, of a half side of 3 to 4 at random.
pub fn wings_glitter(dice: &mut impl Dice) -> Glow {
    Glow {
        half: dice.unit() + 3.0,
        argb: 0xFFFF_FFFF,
        texture: GLITTER_TEXTURE,
    }
}

/// The type of the Seraphim's staff (`SeraBFG`), the lightsaber's, and the second renderer's
/// effect of the glittering wings (`Item::model_effect`, `SeraWings05`).
pub const SERAPHIM_STAFF: u32 = 0xEE1;
pub const LIGHTSABER: u32 = 0xC00;
pub const GLITTERING_WINGS: u8 = 9;

/// The Seraphim's staff's line along its bones 15 and 16 (`0x5BF4E6`).
const SERAPHIM_STAFF_LINE: [GlowLine; 1] = [GlowLine {
    density: 0.3,
    half: 15.0,
    argb: 0x3888_88FF,
}];

/// The lightsaber's two lines along its bones 15 and 16 (`0x5BF77B`, `0x5BF7CA`): a thin core
/// and a wide faint halo.
const LIGHTSABER_LINES: [GlowLine; 2] = [
    GlowLine {
        density: 0.8,
        half: 1.5,
        argb: 0xFF88_88FF,
    },
    GlowLine {
        density: 0.1,
        half: 10.0,
        argb: 0x4088_88FF,
    },
];

/// What an item's model draws of its own by its type, besides its element's line
/// (`crate::arrows::element_line`) and its bones' blue glows ([`BLUE_GLOW_BONES`]): its lines
/// along its bones 15 and 16, and whether it glitters at its [`GLITTER_BONES`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OwnGlows {
    pub lines: &'static [GlowLine],
    pub glitters: bool,
}

/// What an item of the type `item` draws of its own (`0x5BEE90`), its weapon record's parent
/// `parent` (`Weapon.pak +0x24`, 0 for none) and its entry's effect of the second renderer
/// `effect` (`Item::model_effect`'s kind): the Seraphim's staff's line, the two lines of a
/// lightsaber, its own type or of that parent (`0x4283C0`), and the glittering wings' glitter.
pub fn own_glows(item: u32, parent: u32, effect: Option<u8>) -> OwnGlows {
    let lines: &'static [GlowLine] = if item == SERAPHIM_STAFF {
        &SERAPHIM_STAFF_LINE
    } else if item == LIGHTSABER || parent == LIGHTSABER {
        &LIGHTSABER_LINES
    } else {
        &[]
    };
    OwnGlows {
        lines,
        glitters: effect == Some(GLITTERING_WINGS),
    }
}
