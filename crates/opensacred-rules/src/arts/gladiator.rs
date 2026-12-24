//! The Gladiator's arts (docs/re/arts.md, "The Gladiator's"): his glance ([`glance`],
//! [`glance_due`]), the jumps' quake and landing ([`jump_quake`], [`jump_landing`]), the
//! backbreaker ([`backbreaker_takes`], [`backbreaker_throw`]), the roar ([`roar_radius`]) and the
//! item that he hurls ([`throw_point`], [`thrown_damage`]).

use super::*;

/// The Gladiator's effect of 1016 (`GUI_MOVE_KLINGENBLICK`, `0x12`): while it holds on the
/// local player's creature, it strikes a creature of the hero's list of hostiles near it about
/// once a second with its whole value ([`glance_due`], [`glance_reach`]; docs/re/arts.md, "The
/// Gladiator's"). Its bit `0x800000` of `+0x200` has no reader.
pub const GLANCE: u32 = 18;

/// The milliseconds of [`GLANCE`]'s count above which its bearer strikes, at which a new effect
/// starts it (`0x562730` at `0x5630CE`; the adder `0x582D50`).
pub const GLANCE_EVERY: u32 = 1000;

/// Whether a bearer of [`GLANCE`] of the count `count` strikes at a frame of `seconds`, the hero's
/// list of hostiles holding any, `hostiles` (`0x562730` at `0x563048`): above [`GLANCE_EVERY`]
/// with hostiles the count starts again from 0 and it strikes; then the count takes the frame's
/// milliseconds, taken whole (`0x5633ED`).
pub fn glance_due(count: &mut u32, seconds: f32, hostiles: bool) -> bool {
    let due = *count > GLANCE_EVERY && hostiles;
    if due {
        *count = 0;
    }
    let milliseconds = u32::try_from(whole_units(f64::from(seconds) * 1000.0)).unwrap_or(0);
    *count = count.saturating_add(milliseconds.min(u32::from(u16::MAX)));
    due
}

/// How near its bearer of level `level` a creature is struck by [`GLANCE`]: `(l + 20)·10`
/// (`0x5370B0`).
pub fn glance_reach(level: u32) -> f32 {
    narrow((f64::from(level) + 20.0) * 10.0)
}

/// What the Gladiator's 1016 gives (`0x4FF0B0` at `0x500186`, [`Style::Glance`]): below 0.3 of
/// its clip the effect [`GLANCE`] of the whole value `L·[+0x54] + [+0x50]` (3 + 7·L) times
/// `factor` ([`crate::fight::Rules::glance_factor`]), taken whole, for `L·[+0x5C] + [+0x58]`
/// seconds (39.5 + 0.5·L), keyed by it (seen: 12 and 39 at the levels 1 and 4 of a Gladiator of
/// `a0` 33); the effect 34 of its time is left out, as 1015's. None for another art.
pub fn glance(record: &WeaponArt, level: u32, factor: f64) -> Option<Boon> {
    if record.id != 1016 {
        return None;
    }
    let l = f64::from(level);
    let by_level = |[base, step]: [f32; 2]| narrow(l.mul_add(f64::from(step), f64::from(base)));
    let whole = whole_units(f64::from(by_level(record.factor)) * factor);
    let effect = Effect {
        id: GLANCE,
        whole: i32::try_from(whole).unwrap_or(i32::MAX),
        value: 0.0,
        art: u32::from(record.id),
        level: 0,
    };
    Some(Boon {
        point: 0.7,
        effects: vec![(effect, by_level(record.value_58))],
        clears: Vec::new(),
        starts: Vec::new(),
        replaces: Vec::new(),
        ends: false,
    })
}

/// The screen's quake that the Gladiator's jump sends as he lands, an event of the weather of the
/// kind 7 (`0x4FF0B0` at `0x500765`; docs/re/weather.md): a shake of 15 pixels for 1.5 s.
pub const JUMP_SHAKES: u32 = 45;

/// The radius about the Gladiator and the factor of the strikes of his jump of `record` as he
/// lands, at the level in play `level` (`0x4FF0B0` at `0x500824`): `L·[+0x54] + [+0x50]`,
/// 190 + 10·L for 1003, a creature of the hero's list nearer him than that struck with
/// `L·[+0x5C] + [+0x58]`, 1.8 + 0.2·L.
pub fn jump_quake(record: &WeaponArt, level: u32) -> (f32, f32) {
    let radius = {
        let [base, step] = record.factor.map(f64::from);
        narrow(f64::from(level).mul_add(step, base))
    };
    let factor = {
        let [base, step] = record.value_58.map(f64::from);
        narrow(f64::from(level).mul_add(step, base))
    };
    (radius, factor)
}

/// How long the Gladiator's jump stuns a creature of the level `target` that its roll takes
/// (`0x4FF0B0` at `0x50097D`): its level and 3 seconds, at least 2.
pub fn jump_stun(target: u32) -> f32 {
    (f32::from(u16::try_from(target).unwrap_or(u16::MAX)) + 3.0).max(2.0)
}
/// The part of its clip's time that a jump's flight takes (`0x44DED0`'s time, the clip's times
/// the float 0.25 at `0x8907C4`).
pub const JUMP_FLIGHT: f32 = 0.25;

/// The rate of a jump's clip, its maker `distance` from its target (`0x5038F0` at `0x505C4C`):
/// 5 within 10, 1 beyond 500, else `5 − ⌊d/99⌋`, at least 1, where the original's falls to 0
/// from 495 to 500 and holds its clip (docs/decisions/arts.md, "Seraphim's jump rate at least 1").
pub fn jump_rate(distance: u32) -> f32 {
    let rate = match distance {
        0..10 => 5,
        10..=500 => 5_u32.saturating_sub(distance / 99).max(1),
        _ => 1,
    };
    f32::from(u8::try_from(rate).unwrap_or(1))
}

/// Where a jump from `from` to its target at `to` lands (`0x5038F0` at `0x504570`): the target's
/// place brought nearer by half the reach of the two (`reach`, `0x4DBC60`, halved as a whole
/// number), along the line from the jumper; its point itself without a target (`None`).
pub fn jump_landing(from: [f32; 2], to: [f32; 2], reach: Option<u32>) -> [f32; 2] {
    let Some(reach) = reach else {
        return to;
    };
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let distance = dx.hypot(dy);
    if distance <= f32::EPSILON {
        return to;
    }
    let half = f32::from(u16::try_from(reach / 2).unwrap_or(u16::MAX));
    [to[0] - half * dx / distance, to[1] - half * dy / distance]
}

/// What is left of its clip, as a part of it, below which the backbreaker lets its target go: 0.7
/// with a weapon of the classes 2 and 3, else 0.5 (`0x4FF0B0`; seen: 0.88 s into the 1.98 s of
/// `GLAD_SPECIAL_HHIT_1H` at 1.25 with a one-handed weapon).
pub fn backbreaker_lets_go(class: u8) -> f32 {
    if matches!(class, 2 | 3) { 0.7 } else { 0.5 }
}

/// The `Creature.pak` classes whose creatures the backbreaker takes up (`0x4FF0B0` at `0x502D06`):
/// the undead, the hirelings, the goblins, the elves and the class 14.
pub(super) const BACKBREAKER_CLASSES: [u8; 5] = [5, 7, 8, 12, 14];

/// The tallest box (`crate::pick::creature_size`) of a creature that the backbreaker takes up
/// (`0x502D85`).
pub(super) const BACKBREAKER_TALLEST: u16 = 260;

/// Whether the backbreaker takes up a creature of the type `creature`, of the `Creature.pak` class
/// `class` and big where `big` (`Creature.pak` flags bit `0x02`), as its first run asks
/// (`0x4FF0B0` at `0x502D01` to `0x502D8D`): one of [`BACKBREAKER_CLASSES`], not big (`0x426CB0`)
/// and no taller than [`BACKBREAKER_TALLEST`] (`0x428850`); for any other the art ends at once,
/// its regeneration not started (seen).
pub fn backbreaker_takes(creature: u32, class: u8, big: bool) -> bool {
    BACKBREAKER_CLASSES.contains(&class)
        && !big
        && crate::pick::creature_size(creature).1 <= BACKBREAKER_TALLEST
}

/// How long the backbreaker holds its target of the level `target` that a Gladiator of the level
/// `maker` takes up (`0x4FF0B0`): `2·L' + 3 − M` seconds, from 5 to 10 (seen: about 5.4 s on a
/// goblin warrior of level 1 by the Gladiator of level 1).
pub fn backbreaker_hold(maker: u32, target: u32) -> f32 {
    let seconds = (2 * i64::from(maker) + 3 - i64::from(target)).clamp(5, 10);
    f32::from(u8::try_from(seconds).unwrap_or(10))
}

/// How fast the backbreaker throws its target up as it lets it go (`0x44DED0`'s third argument,
/// the float 10 at `0x89076C`).
pub const BACKBREAKER_RISE: f32 = 10.0;

/// The speed on the ground of the backbreaker's throw of its target as it lets it go, `record`
/// at the level in play `level` by its maker of level `maker` and its target of level `target`
/// (`0x5014C7`–`0x501769`, `0x44DED0`; docs/re/arts.md, "The Gladiator's"): ten times
/// `v = max(r₅₀, r₅₀ + L·r₅₄ + G·r₅₈ − M·r₅C)` of the record's `+0x50` to `+0x5C` (70, 6, 0 and 1
/// for 1010), the throw's step moving it a tenth of that a second.
pub fn backbreaker_throw(record: &WeaponArt, level: u32, maker: u32, target: u32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    let [by_maker, by_target] = record.value_58.map(f64::from);
    let v = (base + f64::from(level) * step + f64::from(maker) * by_maker
        - f64::from(target) * by_target)
        .max(base);
    narrow(10.0 * v)
}

/// The factor of the backbreaker's strike at its level in play `level` (`0x4FF0B0`; `0x4D1EB0`
/// gives the same): `1 + 0.1·L`, its record's `[+0x50]` and `[+0x54]` not read.
pub fn backbreaker_factor(level: u32) -> f32 {
    narrow(f64::from(level).mul_add(0.1, 1.0))
}

/// Whether the backbreaker's target of the level `target` stays held once let go, by a roll
/// `roll` of 0 to 99 (`0x4FF0B0`): at most `100·L/M`, its level in play `L` and `M` the target's,
/// times [`BACKBREAKER_BOSS`] for a boss, only a roll above it letting it go (`0x50182A`); else
/// its timer comes back within [`LET_GO`].
pub fn backbreaker_holds(level: u32, target: u32, boss: bool, roll: u32) -> bool {
    let mut chance = 100.0 * f64::from(level) / f64::from(target.max(1));
    if boss {
        chance *= BACKBREAKER_BOSS;
    }
    f64::from(roll) <= chance
}

/// The backbreaker's chance's factor for a boss (the float at `0x891050`).
const BACKBREAKER_BOSS: f64 = 0.769;
/// How much less than its period the backbreaker's let-go sets its held target's timer, its
/// `+0x208` to its `+0x204` less this, in seconds (`0x50182A`, the float `0x890670`).
pub const LET_GO: f32 = 0.5;

/// The radius of a [`Style::Roar`] of `record` at the level in play `level` (`0x4FF0B0` at
/// `0x4FFC15`): `L·[+0x54] + [+0x50]` truncated, 150 + 10·L for 1014; a creature nearer than
/// that to its target, where `0x5490B0` admits it as a friend, else to its maker, is roared at.
pub fn roar_radius(record: &WeaponArt, level: u32) -> u32 {
    let [base, step] = record.factor.map(f64::from);
    u32::try_from(whole_units(f64::from(level).mul_add(step, base))).unwrap_or(0)
}

/// How far a [`Style::Roar`] of `record` at the level in play `level` knocks a creature back
/// (`0x4FF0B0` at `0x4FFCA2`): `[+0x60] + [+0x68] − [+0x6C] + ([+0x64] + 1)·L`, 52 + 4·L for
/// 1014, at least 10, taken by the creature's `+0x24D` and sent with the event of kind 3.
pub fn roar_knockback(record: &WeaponArt, level: u32) -> u32 {
    let level = i64::from(level);
    let [base, step] = record.value_60.map(i64::from);
    let [plus, minus] = record.value_68.map(i64::from);
    let distance = base + plus - minus + (step + 1) * level;
    u32::try_from(distance.max(10)).unwrap_or(10)
}

/// How long a creature that a [`Style::Roar`] of `record` at the level in play `level` knocks
/// back is held at least, in seconds (`0x4FF0B0` at `0x4FFDCA`): `[+0x58] + [+0x5C]·L`,
/// 3 + 0.35·L for 1014, its timer set back to fire no sooner.
pub fn roar_hold(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.value_58.map(f64::from);
    narrow(f64::from(level).mul_add(step, base))
}

/// What is left of the Gladiator's 1013's clip as the item leaves his hand (`0x501D39`).
pub const THROW_LEFT: f32 = 0.6;

/// How far beyond its target a hurled item flies, and how far one of a creature that is no player
/// flies in all (`0x501D39`).
pub(super) const THROWN_BEYOND: f32 = 200.0;
pub(super) const THROWN_FAR: f32 = 750.0;

/// Where an item that a thrower at `from` hurls at a target at `to` ends (`0x501D39`): `d + 200`
/// along the line from it, `d` the ground distance (at least 1), or 750 for a thrower that is no
/// player; and `d`.
pub fn throw_end(from: [f32; 2], to: [f32; 2], player: bool) -> ([f32; 2], f32) {
    let line = [to[0] - from[0], to[1] - from[1]];
    let d = line[0].hypot(line[1]).max(1.0);
    let far = if player {
        d + THROWN_BEYOND
    } else {
        THROWN_FAR
    };
    let end = [from[0] + line[0] / d * far, from[1] + line[1] / d * far];
    (end, d)
}

/// The height of a hurled item's arc: [`PLAYERS_THROW_HEIGHT`] for a player's (an id up to 16),
/// [`THROW_HEIGHT`] for another's.
pub fn throw_height(player: bool) -> f32 {
    if player {
        PLAYERS_THROW_HEIGHT
    } else {
        THROW_HEIGHT
    }
}

/// The heights of a hurled item's arc, a player's and another's (`0x501F7F`).
const PLAYERS_THROW_HEIGHT: f32 = 80.0;
const THROW_HEIGHT: f32 = 55.0;

/// The seconds a hurled item flies, the ground distance `d` to its target over [`THROW_SPEED`].
pub fn throw_time(d: f32) -> f32 {
    d / THROW_SPEED
}

/// The ground units a second that a hurled item flies (`0x501D39`).
const THROW_SPEED: f32 = 1000.0;

/// The point of a hurled item's arc from `from` to `to` at the share `s` of its flight
/// (`0x44DFE0`'s arc branch): along the line, and its height above the ground,
/// `height·(1 − 4(s − 0.5)²)`.
pub fn throw_point(from: [f32; 2], to: [f32; 2], s: f32, height: f32) -> ([f32; 2], f32) {
    let s = s.clamp(0.0, 1.0);
    let at = [
        from[0] + (to[0] - from[0]) * s,
        from[1] + (to[1] - from[1]) * s,
    ];
    let rise = (s - 0.5).powi(2).mul_add(-4.0, 1.0) * height;
    (at, rise)
}

/// The damages of an item that the Gladiator's 1013 hurls (`0x56B130` at `0x56BCE2`,
/// `0x56ACD0`): each kind's least and most (`damage`, its own and its slots',
/// `crate::fight::ItemValues::hurled_damage`) times `times`,
/// `1 + c(s₂)/100 + (a0 + e0)/BalanceGeschick`, 1016's of `a0` and the points spent on it, which
/// `a0` holds already (`crate::fight::Rules::glance_factor`, the stats' byte `+0x1C`), then rolled
/// at the hundredth between the two, `R(⌊100·least⌋, ⌊100·most⌋)/100`.
pub fn thrown_damage(
    damage: &[[f32; 2]; crate::fight::KINDS],
    times: f64,
    dice: &mut impl crate::spawning::Dice,
) -> [f32; crate::fight::KINDS] {
    damage.map(|[least, most]| {
        let [least, most] = [least, most].map(|end| hundredths(f64::from(end) * times));
        let rolled = crate::drops::between(least.into(), most.into(), dice);
        narrow(f64::from(i32::try_from(rolled).unwrap_or(0)) / 100.0)
    })
}
