//! The Daemon's spells (docs/re/arts.md, "The Daemon's spells"): the hell disk's flight
//! ([`disk_turns`], [`disk_slows`]), the hellfire's targets and times ([`hellfire_weight`],
//! [`hellfire_times`]), the choir, the call of death, the tentacles and the fear ([`choir_slows`],
//! [`doom_kills`], [`fear`]) and her own effects ([`daemons`]).

use super::*;

/// The hell disk (`0x7AE040`, `0x5A7DEC`, `0x5AF93F`): its speed, how far it looks for a
/// creature to home on (a squared 100,000), and how near it strikes one, with the creature's
/// size.
pub const DISK_SPEED: f32 = 250.0;
pub const DISK_LOOKS: f32 = 316.2;
pub const DISK_REACH: f32 = 50.0;
/// The hell disk's flight in three dimensions (`0x5A55F8`, `0x5A7F4B`, #2115): the angle off its
/// aim past which its heading turns, in radians (`+0xDC`), its turn a second (`+0xE0`), and how
/// high over its caster's neck it hovers with no target, in the models' frame.
pub const DISK_SLACK: f32 = 0.5;
pub const DISK_TURN: f32 = 25.0;
pub const DISK_HOVERS: f32 = 50.0;

/// How far the hell disk's heading turns toward its aim `angle` radians off it in `dt` seconds:
/// not while within [`DISK_SLACK`], else by its turn, at most the angle (`0x5A7F4B`).
pub fn disk_turns(angle: f32, dt: f32) -> f32 {
    if angle > DISK_SLACK {
        angle.min(DISK_TURN * dt)
    } else {
        0.0
    }
}

/// The share of its speed that the hell disk keeps at `distance` from the point it hovers at,
/// in the models' frame: all beyond 10, `1/(11 − d)` within, and none within 6 (`0x5A7F4B`).
pub fn disk_slows(distance: f32) -> f32 {
    if distance < 6.0 {
        0.0
    } else if distance < 10.0 {
        1.0 / (11.0 - distance)
    } else {
        1.0
    }
}
/// The hellfire's choice of a target (`0x5AFF86`, `0x5A870F`): within 800 of the hero and 1,300
/// of it along each axis, of its weight ([`hellfire_weight`]).
pub const HELLFIRE_HERO: f32 = 800.0;
pub const HELLFIRE_BOX: f32 = 1300.0;
/// The marks' bits that `0x5B7BC0` admits, a caster's (the low byte of `+0x25F`).
pub(super) const HELLFIRE_MARKS: u16 = 0x25;

/// A creature's weight among the hellfire's targets (`0x5AFF86`; docs/re/arts.md, "The Daemon's
/// spells", 64, #3432): 1, 3 more with a ranged weapon in a hand (`ranged`), and 6 more where
/// `0x5B7BC0` admits it, its mark `mark` holding a bit of `0x25` or a script's spell (`spell`,
/// `+0x2B6`) not 0.
pub fn hellfire_weight(ranged: bool, mark: u16, spell: u8) -> u32 {
    let caster = mark & HELLFIRE_MARKS != 0 || spell != 0;
    1 + if ranged { 3 } else { 0 } + if caster { 6 } else { 0 }
}

/// How long the hellfire grows before its first strike and shrinks after its last (`0x7B2CA0`:
/// its growth by 0.5 a second, its flag `0x2000`, which lets it strike, set at its full growth
/// and cleared past its seconds, #2114).
pub const HELLFIRE_GROWS: f32 = 2.0;

/// Until when the hellfire of `seconds` strikes, from its cast, and how long it lives: its
/// seconds, at least its growth's, and its shrinking after (`0x7B2CA0`).
pub fn hellfire_times(seconds: f32) -> (f32, f32) {
    let strikes = seconds.max(HELLFIRE_GROWS);
    (strikes, strikes + HELLFIRE_GROWS)
}
/// The choir's reach about the Daemon (a squared 32,000) and the most creatures it takes
/// (`0x527DA9`).
pub const CHOIR_REACH: f32 = 178.9;
pub const CHOIR_MOST: usize = 20;

/// The call of death's effect, whose value multiplies the Daemon's strikes' damage while above
/// 1 (`0x56D1EC`), rising by her kills (`0x5339F3`) and falling with the time (`0x56373E`); its
/// word, which the adder keeps, is here its `level`.
pub const DOOMED: u32 = 46;
/// The tentacles' effect, under which each of her kills raises a tentacle at its corpse
/// (`0x533818`).
pub const TENTACLED: u32 = 41;
/// The fear's five objects about the Daemon: their distance from her, the first's angle, the
/// steps between them, their reach with the creature's size, their life, how long their look
/// then fades out from whole, striking the while, and how long the effects they give hold
/// (`0x528024`, `0x7B0AF0`, `0x7B07B0`, `0x5AFD26`).
pub const FEAR_FROM: f32 = 160.0;
pub const FEAR_ANGLE: f32 = 0.733;
pub const FEAR_STEP: f32 = std::f32::consts::TAU / 5.0;
pub const FEAR_REACH: f32 = 150.0;
pub const FEAR_LIFE: f32 = 25.0;
pub const FEAR_FADES: f32 = 1.0 / crate::particles::FEAR_FADE_OUT;
pub const FEAR_HOLDS: f32 = 1.0;
/// A tentacle's reach with the creature's size (`0x5AFE9C`), and how long it sinks after its
/// seconds, striking the while (`0x7B1480`: its sink from 0 to −3 at 3 a second).
pub const TENTACLE_REACH: f32 = 120.0;
pub const TENTACLE_SINKS: f32 = 1.0;

/// The Daemon's own effects of `spell` at the level `level`, keyed by the spell, for its value 0
/// at its level: the call of death's [`DOOMED`] of the whole value `v₂`, the value 1 and the word
/// `v₁` (`0x527CFC`); the force of hell's effect 4 of `v₁/100`, 59 of its fire's pair and 1 of its
/// attack's pair over 100, from each of its two objects (`0x7C40E0`); the tentacles'
/// [`TENTACLED`] of the whole value `L` (`0x52829F`); none for another spell.
pub fn daemons(spell: &Spell, level: u32) -> Vec<(Effect, f32)> {
    let pair = |at: usize| {
        let [base, step] = spell.effects[at].map(u32::from);
        base + step * level
    };
    let effect = |id: u32, whole: u32, value: f32, word: u32| Effect {
        id,
        whole: i32::try_from(whole).unwrap_or(i32::MAX),
        value,
        art: u32::from(spell.id),
        level: u16::try_from(word).unwrap_or(u16::MAX),
    };
    let effects = match spell.id {
        DOOM => vec![effect(
            DOOMED,
            value(spell, 2, level),
            1.0,
            value(spell, 1, level),
        )],
        FORCE => {
            let one = [
                effect(4, level, to_f32(value(spell, 1, level)) / 100.0, 0),
                effect(59, pair(1), 0.0, 0),
                effect(1, 0, to_f32(pair(4)) / 100.0, 0),
            ];
            one.iter().chain(&one).copied().collect()
        }
        TENTACLES => vec![effect(TENTACLED, level, 0.0, 0)],
        _ => Vec::new(),
    };
    let seconds = to_f32(value(spell, 0, level));
    effects.into_iter().map(|e| (e, seconds)).collect()
}

/// The call of death's value after a kill of its holder, its word `word` (`0x5339F3`): a third
/// of the way from `value` to `1 + word/1000`.
pub fn doom_kills(value: f32, word: u16) -> f32 {
    value + (f32::from(word) - 1000.0 * (value - 1.0)) / 3000.0
}

/// The most that the call of death's value of the word `word` rises to by kills, `1 + w/1000`,
/// where [`doom_kills`] stands still (+90 % at the level 1, the word 900); the spell's tooltip
/// tells it.
pub fn doom_most(word: u16) -> f32 {
    1.0 + f32::from(word) / 1000.0
}

/// The time's factor (the effect 15) that the choir's objects give a creature of the level
/// `target`, a boss or not, the spell at the level `level` (`0x527DA9`, its object's action 9),
/// for the spell's seconds: `clamp(2M/(15·L), 0.5, 1)`, `M` a boss's level times 1.3; the
/// spell's tooltip tells it against the hero's own level.
pub fn choir_slows(target: u32, boss: bool, level: u32) -> f32 {
    let m = if boss {
        f64::from(target) * f64::from(BOSS_LEVEL)
    } else {
        f64::from(target)
    };
    let l = f64::from(level.max(1));
    narrow((2.0 * m / (15.0 * l)).clamp(0.5, 1.0))
}

/// The call of death's value after `seconds`, falling by its whole value over 1000 a second to
/// no less than 1 (`0x56373E`).
pub fn doom_fades(value: f32, whole: i32, seconds: f32) -> f32 {
    let whole = i16::try_from(whole).map_or(f32::MAX, f32::from);
    (value - whole / 1000.0 * seconds).max(1.0)
}

/// What the fear's objects give a creature they strike, keyed by the spell, for
/// [`FEAR_HOLDS`] (`0x5AFD26`): the effects 1 and 2 of `−(1 − 100/p)`, `p` the record's attack's
/// and defence's pairs at the level `level`, 110 + 10·L.
pub fn fear(spell: &Spell, level: u32) -> Vec<(Effect, f32)> {
    [(1, 4), (2, 5)]
        .into_iter()
        .map(|(id, at)| {
            let [base, step] = spell.effects[at].map(u32::from);
            let p = to_f32(base + step * level).max(1.0);
            let effect = Effect {
                id,
                whole: 0,
                value: -(1.0 - 100.0 / p),
                art: u32::from(spell.id),
                level: 0,
            };
            (effect, FEAR_HOLDS)
        })
        .collect()
}
