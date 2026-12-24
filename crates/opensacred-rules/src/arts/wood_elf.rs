//! The Wood Elf's arts (docs/re/arts.md, "The Wood Elf's"): the spiders of her spider arrow
//! ([`spiders`], [`spiders_word`]), her multi-shot ([`volley`]), her blades ([`blades`]) and her
//! club arrow's knock-back ([`club_knockback`]).

use super::*;

/// The spiders that the spider arrow 1006 makes at its first hit (`0x5BB010`): their type, their
/// side, a friend of the heroes', the guards' bit OR-ed into their flags word (`0x4000`,
/// [`spiders_word`], docs/re/ai.md), and how long they live, the effect 29's time.
pub const SPIDER: u32 = 71;
pub const SPIDERS_SIDE: u8 = 7;
pub const SPIDERS_FLAGS: u32 = 0x4000;
pub const SPIDERS_LIVE: f32 = 15.0;

/// The flags word of a spider made by the spider arrow 1006 (`0x5BBFAD`–`0x5BBFC6`): the guards'
/// bit [`SPIDERS_FLAGS`] OR-ed into the creature's constructed flags word `word`.
pub fn spiders_word(word: u32) -> u32 {
    word | SPIDERS_FLAGS
}

/// How many spiders the spider arrow of `record` at the level in play `level` makes, and their
/// level, the local hero of the level `hero` (`0x5BB010`): `⌊([+0x60] + [+0x64]·L) / ([+0x68] +
/// [+0x6C]·L)⌋`, `⌊(10 + 130·L) / (50 + 20·L)⌋` in GOG 2.28, at least 1, each of the level
/// `min(5·L, M)` (`0x564D60`).
pub fn spiders(record: &WeaponArt, level: u32, hero: u32) -> (u32, u32) {
    let value = |[base, step]: [i32; 2]| i64::from(base) + i64::from(step) * i64::from(level);
    let below = value(record.value_68).max(1);
    let count = u32::try_from(value(record.value_60) / below)
        .unwrap_or(0)
        .max(1);
    (count, (5 * level).min(hero).max(1))
}

/// What the Wood Elf's multi-shot `record` gives her at the level in play `level` as it starts
/// ([`Style::Volley`], `0x50AC00` at `0x50C585`): the effect `0x15` (`arrows::MULTI_SHOT`) of
/// the whole value `⌊(L·[+0x54] + [+0x50]) / (L·[+0x5C] + [+0x58])⌋` arrows,
/// `⌊(50 + 144·L) / (77 + 20·L)⌋`, for `L·[+0x64] + [+0x60]` seconds (20), keyed by 1005.
pub fn volley(record: &WeaponArt, level: u32) -> (Effect, f32) {
    let l = f64::from(level);
    let by_level = |[base, step]: [f32; 2]| l.mul_add(f64::from(step), f64::from(base));
    let whole = by_level(record.factor) / by_level(record.value_58);
    let arrows = i32::try_from(whole_units(whole)).unwrap_or(1);
    let seconds = l.mul_add(f64::from(record.value_60[1]), f64::from(record.value_60[0]));
    let effect = Effect {
        id: crate::arrows::MULTI_SHOT,
        whole: arrows,
        value: 0.0,
        art: u32::from(record.id),
        level: 0,
    };
    (effect, narrow(seconds))
}

/// How long the blades of the Wood Elf's 1008 `record` at the level in play `level` fly, in
/// seconds, and the factor of their strikes (`0x5BD2D0`): `[+0x50] + [+0x54]·L`, 5.66 + 0.35·L,
/// and `[+0x58] + [+0x5C]·L`, 0.7 + 0.05·L.
pub fn blades(record: &WeaponArt, level: u32) -> (f32, f32) {
    let l = f64::from(level);
    let by_level = |[base, step]: [f32; 2]| narrow(l.mul_add(f64::from(step), f64::from(base)));
    (by_level(record.factor), by_level(record.value_58))
}

/// How far the Wood Elf's club arrow `record` at the level in play `level` knocks back the
/// creature it knocks (`0x5BB010`): the event 3 of the whole value `[+0x60] + [+0x64]·L`, 15.
pub fn club_knockback(record: &WeaponArt, level: u32) -> u32 {
    let [base, step] = record.value_60;
    u32::try_from(base.saturating_add(step.saturating_mul(i32::try_from(level).unwrap_or(0))))
        .unwrap_or(0)
}
