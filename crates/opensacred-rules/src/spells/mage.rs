//! The Mage's spells' objects (docs/re/arts.md, "The Mage's spells", "The Mage's other spells"):
//! the teleport's steps ([`teleport`], [`teleport_steps`]), the ring of frost's places and slow
//! ([`frost_place`], [`frost_slow`]), the banishing circle's runes and zone ([`rune_place`],
//! [`banishes`], [`in_zone`]), the fire spiral ([`spiral_radius`]), the whirlwinds ([`fan`],
//! [`whirlwind_knocks`]), the chain lightning's leaps ([`chain_next`]) and the gust
//! ([`gust_disarms`]).

use super::*;

/// The teleport's step along its line, in world units, and when it puts the caster at its end,
/// in seconds over the cast's rate (`0x522742`, the system `0x771410`).
pub const TELEPORT_STEP: f32 = 10.0;
pub const TELEPORT_TIME: f32 = 3.35;
/// The water form's overlay: the 2 s of its state 3 after its value 0 (`0x44A520`).
pub const WATER_AFTER: f32 = 2.0;
/// The ring of frost's eight objects about the caster: their distance along the world's sin and
/// cos of their angles, the first's angle off π and the steps between them, their reach with the
/// creature's size, and their life (`0x52555A`, `0x5ACA87`).
pub const FROST_FROM: f32 = 170.0;
pub const FROST_ANGLE: f32 = std::f32::consts::PI - 0.5;
pub const FROST_STEP: f32 = std::f32::consts::FRAC_PI_4;
pub const FROST_REACH: f32 = 60.0;
pub const FROST_LIFE: f32 = 25.0;

/// The place on the ground of the ring of frost's `k`th object about its caster's `here`
/// (`0x52555A`): [`FROST_FROM`] off along the world's sin and cos of its angle, the caster's place
/// and the offset summed and the sum truncated as `_ftol` truncates it, so floored at the world's
/// places, all positive (`0x52559F` to `0x5255B4`, #4077).
pub fn frost_place(here: [f32; 2], k: u8) -> [f32; 2] {
    let angle = FROST_ANGLE + FROST_STEP * f32::from(k);
    [
        (here[0] + FROST_FROM * angle.sin()).trunc(),
        (here[1] + FROST_FROM * angle.cos()).trunc(),
    ]
}

/// The place on the ground of the banishing circle's `index`th rune about its caster's `centre`
/// (`0x522DE3`; docs/re/effects.md, "The banishing circle's runes"): [`RUNES_FROM`] off along the
/// world's sin and cos of its angle (`crate::particles::RUNES_START`, `RUNES_APART`), the sum
/// truncated as `_ftol` truncates it, as [`frost_place`]'s.
pub fn rune_place(centre: [f32; 2], index: u8) -> [f32; 2] {
    let angle = crate::particles::RUNES_START + crate::particles::RUNES_APART * f32::from(index);
    [
        (centre[0] + RUNES_FROM * angle.sin()).trunc(),
        (centre[1] + RUNES_FROM * angle.cos()).trunc(),
    ]
}

/// How long the ring of frost's zone slows a creature that stands in it, given again while it
/// stays (`0x59F960`, `0x5941A0`).
pub const FROST_SLOWS_FOR: f32 = 1.0;

/// The time's factor that the ring of frost's zone at the level `level` gives a creature of the
/// level `creature`, a boss or not, of the class 10 or not (`0x59F960`, the effect 15):
/// `clamp(M/(15·L), 0.3, 0.8)`, `M` doubled for a boss and again for the class 10, before the
/// clamp.
pub fn frost_slow(level: u32, creature: u32, boss: bool, class10: bool) -> f32 {
    let mut m = to_f32(creature);
    if boss {
        m *= 2.0;
    }
    if class10 {
        m *= 2.0;
    }
    (m / (15.0 * to_f32(level.max(1)))).clamp(0.3, 0.8)
}

/// The fire spiral's five flames (`0x523EDA`, `0x5A6B1E`): their angle's speed in radians a
/// second, how fast their radius's growth `v` rises to its most, and their reach with the
/// creature's size.
pub const SPIRAL_FLAMES: u8 = 5;
pub const SPIRAL_TURNS: f32 = 3.054;
pub const SPIRAL_GROWS: f32 = 150.0;
pub const SPIRAL_MOST: f32 = 175.0;
pub const SPIRAL_REACH: f32 = 50.0;
/// The seconds a creature's fire spiral emits its flames, whatever its record's value
/// (`0x775DF0`, `+0xA9`); the hero's emits for its value 0 at its level. Each flame's object then
/// lives on while its last flames burn out ([`crate::particles::FIRE_CIRCLE_LIVES`]).
pub const SPIRAL_CREATURE_SECONDS: f32 = 3.0;
/// The purgatory's speed (`0x5A780B`), in the effects' frame, which its flight brings to the
/// ground (`0x5A79D0`; docs/re/effects.md, "The frames of the offsets about a point"); it looks
/// for a creature as far as the hell disk does and strikes one as near ([`DISK_LOOKS`],
/// [`DISK_REACH`]).
pub const PURGATORY_SPEED: f32 = 40.0;
/// The meteors (`0x524A83`, `0x7866C0`): how far from the point each lands along each axis, its
/// most wait in milliseconds, its fall's time, and its reach with the creature's size.
pub const METEOR_SCATTER: i32 = 120;
pub const METEOR_WAIT: u32 = 800;
pub const METEOR_FALLS: f32 = 0.625;
pub const METEOR_REACH: f32 = 65.0;
/// The whirlwinds' speed and time, and the splinters' (`0x78A170`, `0x78D640`), with their
/// reaches: the whirlwind's time is its puffs', and it flies on while the last of them lives
/// ([`crate::particles::WINDSTRIKE_LIVES`]); the splinters fly one update past theirs.
pub const WHIRLWIND_COURSE: (f32, f32, f32) = (200.0, 2.0, 50.0);
pub const SPLINTERS_COURSE: (f32, f32, f32) = (150.0, 3.0, 40.0);
/// The zones (`0xAD2530`): the reach of a zone's record, below which a cell's difference from
/// the zone's along each axis stands it in the zone ([`in_zone`]); and how far beyond its place a
/// creature that the banishing circle takes runs away from its centre (`0x539F60`), with its
/// runes' distance about the caster.
pub const ZONE_REACH: i32 = 5;
pub const BANISHED_RUNS: f32 = 700.0;
pub const RUNES_FROM: f32 = 200.0;

/// Whether the cell `cell` stands in the zone about the cell `zone`, the banishing circle's, the
/// ring of frost's or the fog's: its difference from it along each axis below the reach, so
/// within 4 cells, 9 by 9 cells (the unsigned tests `jae` of the cast `0x59FB43`, of a step
/// `0x597309`, and of the effects' remover `0x5876F6` and `0x586E49`).
pub fn in_zone((x, y): (i32, i32), (zx, zy): (i32, i32)) -> bool {
    (x - zx).abs() < ZONE_REACH && (y - zy).abs() < ZONE_REACH
}

/// Whether the banishing circle at the level `level` takes at its cast a creature of the level
/// `creature`, a boss or a champion (`proof`) or not (`0x522DE3`, `0x59F960`): neither, its level
/// at most `5·L + 3`; one that steps into it later it takes whatever its level (`0x5941A0`).
pub fn banishes(level: u32, creature: u32, proof: bool) -> bool {
    !proof && creature <= 5 * level + 3
}

/// Where a creature at `here` that the banishing circle about `centre` takes runs (`0x539F60`), at
/// its cast and at each cell it steps onto within it: 700 beyond its place away from the centre,
/// along the line (or along x from the centre itself), where the original's line, the cells'
/// difference, reads its negative parts as unsigned and is reversed at a step
/// (docs/decisions/arts.md, "Banished run away from the circle's centre").
pub fn banished_to([x, y]: [f32; 2], [cx, cy]: [f32; 2]) -> [f32; 2] {
    let (dx, dy) = (x - cx, y - cy);
    let d = (dx * dx + dy * dy).sqrt();
    let (ux, uy) = if d > f32::EPSILON {
        (dx / d, dy / d)
    } else {
        (1.0, 0.0)
    };
    [x + ux * BANISHED_RUNS, y + uy * BANISHED_RUNS]
}

/// A boss's level's factor in the whirlwind's test of a creature it knocks back (`0x5AD135`)
/// and in the choir's slowing ([`choir_slows`]).
pub(super) const BOSS_LEVEL: f32 = 1.3;

/// How far the whirlwind of `spell` at the level `level` knocks a creature back, and the level
/// below which it does, its caster of the level `caster` (`0x5AD135`): `⌊v₁·f⌋`, and
/// `5·L + 0.4·l`.
pub fn whirlwind_knocks(spell: &Spell, level: u32, caster: u32) -> (f32, f32) {
    let left = to_f32(value(spell, 1, level));
    (left, 5.0 * to_f32(level) + 0.4 * to_f32(caster))
}

/// Whether a whirlwind whose test's level is `below` knocks back a creature of the level
/// `level`, a boss or not, of a big type or not (`0x5AD135`): its level, a boss's times 1.3
/// truncated (#4076), below it, and no big type; the event of the kind 3 comes before the
/// strike's.
pub fn whirlwind_knocks_back(below: f32, level: u32, boss: bool, big: bool) -> bool {
    let level = if boss {
        narrow((f64::from(level) * f64::from(BOSS_LEVEL)).trunc())
    } else {
        to_f32(level)
    };
    !big && level < below
}
/// How long the chain lightning waits before it leaps on, and how far it looks (`0x77E2A0`,
/// `0x5B46CA`).
pub const CHAIN_LEAPS: f32 = 0.2;
pub const CHAIN_LOOKS: f32 = 316.2;

/// The chain lightning's next target as it leaps on, of `foes`, each a living foe of its caster
/// on its level with its distance on the ground from the last it struck, that one and its caster
/// left out: the nearest within [`CHAIN_LOOKS`], none once no strike is `left` (`0x526CAA`,
/// `0x5B46CA`).
pub fn chain_next<T>(left: u32, foes: impl IntoIterator<Item = (T, f32)>) -> Option<T> {
    if left == 0 {
        return None;
    }
    foes.into_iter()
        .filter(|&(_, distance)| distance < CHAIN_LOOKS)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(foe, _)| foe)
}

/// The fire spiral's flame's radius about its centre, `grown` its growth of [`SPIRAL_GROWS`] a
/// second and `angle` its angle (`0x5A6B1E`): `(v/175)·(80 + 40·cos a)`, `v` the growth taken
/// whole and held to [`SPIRAL_MOST`] (`0x775A70`), in the effects' frame, whose flight takes it
/// to the ground (docs/re/effects.md, "The fire spiral").
pub fn spiral_radius(grown: f32, angle: f32) -> f32 {
    grown.floor().min(SPIRAL_MOST) / SPIRAL_MOST * (80.0 + 40.0 * angle.cos())
}

/// The angles off the line to the aim of the `n` whirlwinds (`0x524EA2`): `−0.05·n + 0.1·i` for
/// `i` from 1 to `n`; and of the `n` splinters at the distance `d` to the aim, held from 50 to
/// 300 (`0x5259F4` to `0x525B62`): `(15/d)·(i + 1 − n/2)` for `i` from 0, one more toward the
/// turn's side than away from it where `n` is even. The original takes both in the models'
/// frame, `d` too (docs/re/effects.md, "The frames of the offsets about a point").
pub fn fan(spell: u16, n: u32, distance: f32) -> Vec<f32> {
    match spell {
        WHIRLWIND => (1..=n)
            .map(|i| -0.05 * to_f32(n) + 0.1 * to_f32(i))
            .collect(),
        _ => {
            let step = 15.0 / distance.clamp(50.0, 300.0);
            (0..n)
                .map(|i| step * (to_f32(i) + 1.0 - to_f32(n) / 2.0))
                .collect()
        }
    }
}

/// The point that the teleport takes its caster to (`0x5228F0` to `0x522A98`): along the line
/// from `from` to `to` in steps of [`TELEPORT_STEP`], at most `points` of them, while each point
/// may be passed (`passes`), the last on which it may stand (`stands`); a caster stopping before
/// it passes `to`. `from` itself where none is.
pub fn teleport(
    from: [f32; 2],
    to: [f32; 2],
    points: u32,
    passes: impl Fn([f32; 2]) -> bool,
    stands: impl Fn([f32; 2]) -> bool,
) -> [f32; 2] {
    teleport_steps(from, to, (points, true), passes, stands)
}

/// The point that the teleport takes a caster that is no player to, which the point `to` does
/// not stop (`0x522A7E`): as [`teleport`], on past `to` along its line as far as its `points`.
pub fn teleport_through(
    from: [f32; 2],
    to: [f32; 2],
    points: u32,
    passes: impl Fn([f32; 2]) -> bool,
    stands: impl Fn([f32; 2]) -> bool,
) -> [f32; 2] {
    teleport_steps(from, to, (points, false), passes, stands)
}

/// The teleport's steps from `from` toward `to`, at most `points`, stopped before passing `to`
/// where `stops`.
pub(super) fn teleport_steps(
    from: [f32; 2],
    to: [f32; 2],
    (points, stops): (u32, bool),
    passes: impl Fn([f32; 2]) -> bool,
    stands: impl Fn([f32; 2]) -> bool,
) -> [f32; 2] {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = dx.hypot(dy);
    if length < 1e-7 {
        return from;
    }
    let step = [
        (TELEPORT_STEP * dx / length).trunc(),
        (TELEPORT_STEP * dy / length).trunc(),
    ];
    let mut last = from;
    for i in 0..points {
        let k = to_f32(i);
        let point = [from[0] + step[0] * k, from[1] + step[1] * k];
        let along = (point[0] - from[0]).hypot(point[1] - from[1]);
        if (stops && along > length) || !passes(point) {
            break;
        }
        if stands(point) {
            last = point;
        }
    }
    last
}

/// Whether the gust's object of a spell of the level `spell` disarms a creature of the level
/// `level` that it strikes at a beat (`0x5ACFEF`–`0x5AD050`, the event `0x112`, `0x4E9900`):
/// surely where the spell's level is 0 or above the creature's by
/// more than 3, else where `R(0, n)` falls on 0, `n = 3·(M − L + 6)`.
pub fn gust_disarms(spell: u32, level: u32, dice: &mut impl crate::spawning::Dice) -> bool {
    if spell == 0 || spell > level + 3 {
        return true;
    }
    let n = 3 * (level + 6 - spell);
    dice.below(n + 1) == 0
}
