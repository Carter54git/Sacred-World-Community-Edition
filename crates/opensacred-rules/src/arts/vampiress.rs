//! The Vampiress's arts (docs/re/arts.md, "The Vampiress's"): her bloodlust
//! ([`bloodlust_rises`]), the death's kiss and its bleeding ([`bleed`], [`curse`]), the dominations
//! ([`domination_seconds`]), the bats ([`bats_most`], [`guard`]), the master's bite
//! ([`master_bites`]), the awakening ([`raises`]), the wolf's call ([`summoning_point`]), the blood
//! bite ([`bite_drain`]), the claw jump ([`claw_quake`]), her forms by day and by night with the
//! changeling and the sun's burn ([`changeling_seconds`], [`sunburn`], [`in_form`]) and her dash
//! ([`dash`]).

use super::*;

/// The Vampiress's bloodlust `lust` (the creature's float `+0x584`, as the Dwarf's frenzy) after
/// a strike of hers lands in her night form (`+0x14` bit `0x2000`; `0x56B130` at `0x56DB08`):
/// `(lust + 10) · 1.1` while it is at most 90, else as it is.
pub fn bloodlust_rises(lust: f32) -> f32 {
    if lust <= 90.0 {
        narrow((f64::from(lust) + 10.0) * f64::from(1.1_f32))
    } else {
        lust
    }
}

/// The health that a strike of the Vampiress in her night form takes, `damage` before her
/// bloodlust `lust` (risen by the strike, [`bloodlust_rises`]) adds to it (`0x56DB80`): with a
/// bloodlust above 0 and below 150, `⌊lust · damage⌋ / 65` more, the division truncated.
pub fn bloodlust_damage(damage: u32, lust: f32) -> u32 {
    if lust > 0.0 && lust < 150.0 {
        let more = (f64::from(lust) * f64::from(damage)).trunc();
        damage.saturating_add(u32::try_from(whole_units(more) / 65).unwrap_or(0))
    } else {
        damage
    }
}

/// How fast the Vampiress's bloodlust falls, a second (`0x537DEC`: 5, or 1 while she fights a
/// foe, as [`frenzy_falls`] of this value).
pub const BLOODLUST_FALLS: f32 = 5.0;

/// What is left of its clip, as a part of it, below which the death's kiss's skull leaves her
/// (seen: its curse on a goblin two cells off 1.84 s into the 3.17 s of the slot 148), and how
/// long the curse holds (seen: 5 s at the levels 1 and 9).
pub const KISSES: f32 = 0.6;
pub const CURSE_SECONDS: f32 = 5.0;
/// The kiss's skull 905 (`FX_FLYINGSKULL`, `0x7A6370`, `0x5A6680`): its speed, how fast it turns
/// toward its aim in radians a second, how near it touches a creature with the creature's size,
/// how far it looks for a creature to home on (a squared 100,000) and for its next one (a squared
/// 1,000,000).
pub const SKULL_SPEED: f32 = 150.0;
pub const SKULL_TURNS: f32 = 3.0;
pub const SKULL_REACH: f32 = 20.0;
pub const SKULL_LOOKS: f32 = 316.2;
pub const SKULL_NEXT: f32 = 1_000.0;
/// The effect of the kiss's bleeding (`0x560340`).
pub const BLEEDS: u32 = 23;

/// How long the kiss of `record` at the level in play `level` keeps its skull flying
/// (`0x7A6370`): `[+0x58] + [+0x5C]·L` seconds, 8 + 0.5·L.
pub fn skull_life(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.value_58.map(f64::from);
    narrow(f64::from(level).mul_add(step, base))
}

/// The value of the effect 23 that the kiss of `record` at the level in play `level` gives
/// (`0x5ABD80` at `0x5AF091`): ten times its factor, `10·(1 + 0.1·L)`, 10 + L (seen: 11 at the
/// level 1, 19 at 9).
pub fn bleed_value(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    narrow(10.0 * f64::from(level).mul_add(step, base))
}

/// The Vampiress's death's kiss, whose bleeding alone strikes as a plain strike.
pub const KISS: u32 = 1033;

/// Whether a bleeding keyed by the art `art` strikes as an effect's tick, of the second word 17,
/// which meets no resistance and leeches nothing: every one but the kiss's [`KISS`]
/// (`0x560528`–`0x560538`; docs/re/fight.md, "The rare effects").
pub fn bleed_ticks(art: u32) -> bool {
    art != KISS
}

/// A step of `dt` seconds of the bleeding of the value `value` whose gathered whole is `whole`
/// (`0x560340`): `whole` grows by `⌊100·v·dt⌋`, and once it is 100 or more and above `99·v` it
/// strikes for `⌊whole/100⌋` physical and keeps the rest of 100; the new whole and the strike.
pub fn bleed(whole: i32, value: f32, dt: f32) -> (i32, Option<u32>) {
    let grown = f64::from(whole) + (100.0 * f64::from(value) * f64::from(dt)).trunc();
    let whole = i32::try_from(whole_units(grown)).unwrap_or(i32::MAX);
    if whole >= 100 && f64::from(whole) > 99.0 * f64::from(value) {
        (whole % 100, u32::try_from(whole / 100).ok())
    } else {
        (whole, None)
    }
}

/// The value of the effects 1 and 2 that the death's kiss of `record` at the level in play
/// `level` gives its target (`0x50E6C0`): `−1/(L·[+0x54] + [+0x50])`, `−1/(1 + 0.1·L)` (seen:
/// −0.909 at level 1 and −0.526 at level 9), its attack and defence multiplied by
/// `1 − 1/(1 + 0.1·L)`.
pub fn curse(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    narrow(-1.0 / f64::from(level).mul_add(step, base).max(f64::EPSILON))
}

/// What is left of its clip, as a part of it, below which the domination takes its target
/// (`0x50E6C0`; seen: 1.77 s into the 4.29 s of the slot 149), and the effect it gives it, which
/// sets its `+0x1F4` bit `0x20000` (`0x582D50`): while it holds the target does not fight her,
/// as under the irritation's (the action 7, `0x5B5BB3`).
pub const DOMINATES: f32 = 0.6;
pub const DOMINATED: u32 = 13;

/// The group of the regeneration that both dominations start at their point, 1024 for 1024 and
/// 1025 (the group `0x400` at `0x51259E`).
pub const DOMINATION: u16 = 1024;

/// How long the domination of `record` at the level in play `level` holds a target of the level
/// `target` (`0x50E6C0`): its factor `L·[+0x54] + [+0x50]` in seconds, 17 + 3·L by day and
/// 21 + 4·L by night, times `5L/M` where the target's level `M` is above `5L` (seen: 20 s on a
/// goblin warrior of level 1 at level 1).
pub fn domination_seconds(record: &WeaponArt, level: u32, target: u32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    let seconds = f64::from(level).mul_add(step, base);
    let most = 5 * level;
    if target > most {
        narrow(seconds * f64::from(most) / f64::from(target))
    } else {
        narrow(seconds)
    }
}

/// What is left of its clip, as a part of it, below which the bats come (`0x50E6C0`), and their
/// flags word's bits of a critter that passes through the creatures (`0x1200000`); no level of the
/// art caps theirs.
pub const BATS: f32 = 0.87;
pub const BATS_FLAGS: u32 = 0x120_0000;

/// The type of the bat that `art` calls (`0x50E6C0`): 594 for 1035, 595 for 1036, 596 for 1037.
pub fn bat(art: u16) -> u32 {
    match art {
        1035 => 594,
        1036 => 595,
        _ => 596,
    }
}

/// How many bats of its type each of the Vampiress's 1035, 1036 and 1037 keeps at the level in
/// play `level` (`0x50E6C0`): `⌊(34·L + 8)/(7·L + 35)⌋` of the floats compiled in, at least 1,
/// whatever their records' factors (1035's `0x51CC30`, 1036's and 1037's inline at `0x5113C3` and
/// `0x51065A`): 1 at the levels 1 to 3, 2 at 4 to 7, 3 at 8 to 21 and 4 from 22 on.
pub fn bats_most(level: u32) -> u32 {
    let most = BATS_KEPT
        .0
        .saturating_mul(level)
        .saturating_add(BATS_KEPT.1)
        / BATS_KEPT
            .2
            .saturating_mul(level)
            .saturating_add(BATS_KEPT.3);
    most.max(1)
}

/// The four numbers of the bats' count kept, `⌊(34·L + 8)/(7·L + 35)⌋` (the floats at
/// `0x8910B4`, `0x890918`, `0x8909EC` and `0x8910B0`).
pub(super) const BATS_KEPT: (u32, u32, u32, u32) = (34, 8, 7, 35);

/// The middle of a sector's level range `(lowest, highest)` as `sdk_HIRE` reads it
/// (`0x54CFFB`–`0x54D075`; docs/re/arts.md, "The Vampiress's", the bats): 1 where `highest` is 2
/// or less, else `lowest + (highest - lowest) / 2` truncated.
pub fn hire_middle(lowest: u32, highest: u32) -> u32 {
    if highest <= 2 {
        1
    } else {
        lowest + highest.saturating_sub(lowest) / 2
    }
}

/// The level of a bat that the Vampiress of level `hero` calls in a sector whose range's middle
/// is `middle` ([`hire_middle`], `sdk_HIRE` at `0x510B38`, `0x5118B9`, `0x5120BE`): the greater of
/// hers and the middle, the art's own `min(5·L, l)` set before it by `0x564D60` undone by the hire
/// (seen 37 at 64,41 for her of level 1 with the art at 1).
pub fn bat_level(hero: u32, middle: u32) -> u32 {
    hero.max(middle).max(1)
}

/// The mark's bit of her blood bat 594 (`+0x25F`, `0x511FB4`), by which each of its strikes feeds
/// her ([`feed`]); it swoops (`opensacred_rules::minds`' swoops' marks).
pub const BAT_FEEDS: u16 = 0x100;
/// The mark's bit of her distracting bat 595 (`0x5116A0`), by which it swoops.
pub const BAT_DISTRACTS: u16 = 0x80;
/// The mark's bit of her guarding bat 596 (`0x51092F`), by which it takes her damage on itself
/// ([`guard`]) and the alert of a creature coming at her passes it over (`0x4E0183`).
pub const BAT_GUARDS: u16 = 0x200;

/// The mark's bit that the bat of type `bat` takes as her art makes it, over the mask of `0xF000`
/// and its own bit (`(mark & (0xF000 | bit)) | bit`): 594's [`BAT_FEEDS`], 595's
/// [`BAT_DISTRACTS`], 596's [`BAT_GUARDS`].
pub fn bat_mark(bat: u32) -> u16 {
    match bat {
        594 => BAT_FEEDS,
        595 => BAT_DISTRACTS,
        _ => BAT_GUARDS,
    }
}

/// How much of a strike's whole damage `damage` an attacker of the flags' bit `0x100` and the
/// mark's bit `0x100` that has a master gives the master's health, at most what it lacks: half,
/// truncated, of a damage above 1 (`0x56F9B0`–`0x56FB0B`; docs/re/fight.md, "The health's
/// transfers"), her blood bat's feeding.
pub fn feed(damage: u32) -> u32 {
    damage / 2
}

/// What her guarding bats of the healths `bats`, in her list's order, take of a strike's damage
/// `damage` at her (`0x54E350`, docs/re/arts.md, "The Vampiress's"), each health left in place,
/// and how many of them the guard passed and what it gives her back: a bat whose health passes
/// what is left takes it all from its health, the taken set to it, not added (`0x54E618`, so
/// that a second bat forgets the first's part), and the guard stops; else it lifts its health's
/// worth, which it keeps (its strike for the rest dropped, its master no foe of it), and the
/// guard goes on.
pub fn guard(damage: u32, bats: &mut [u32]) -> (usize, u32) {
    let mut left = damage;
    let mut taken = 0;
    for (passed, health) in bats.iter_mut().enumerate() {
        if left < *health {
            *health -= left;
            return (passed + 1, left);
        }
        left -= *health;
        taken += *health;
    }
    (bats.len(), taken)
}

/// What is left of its clip, as a part of it, below which the master's bite takes its target
/// (`0x50E6C0`; seen: 0.85 s into the slot 154), and a boss's level's factor in its test (the
/// float `0x8910C8`).
pub const MASTER_BITES: f32 = 0.6;
pub(super) const MASTER_BITE_BOSS: f64 = 1.3;

/// Whether the master's bite at the level in play `level` of the Vampiress of level `hero` takes
/// a creature of a big type or not, of the level `creature`, a boss or not (`0x50E6C0` at
/// `0x50FBB3`): of no big type (`0x426CB0`; its tests of the classes 10 and 9, `0x426B70` and
/// `0x426B20`, both lead to that one), its level, a boss's times 1.3, below `0.4·l + 5·L`.
pub fn master_bites(big: bool, creature: u32, boss: bool, hero: u32, level: u32) -> bool {
    let creature = if boss {
        f64::from(creature) * MASTER_BITE_BOSS
    } else {
        f64::from(creature)
    };
    !big && creature < 0.4f64.mul_add(f64::from(hero), 5.0 * f64::from(level))
}

/// How long the master's bite of `record` at the level in play `level` turns its target over:
/// `[+0x58] + [+0x5C]·L` seconds, 12 + 3·L (seen: 15 s at level 1, the effect 14 of the whole
/// value 1 keyed by 1031 on the target).
pub fn master_bite_seconds(record: &WeaponArt, level: u32) -> f32 {
    let [base, step] = record.value_58.map(f64::from);
    narrow(f64::from(level).mul_add(step, base))
}

/// What is left of its clip, as a part of it, below which the awakening raises its target
/// (`0x511088`), and how far from her a target may lie, with a straight way to it (`0x513868`).
pub const RAISES: f32 = 0.6;
pub const RAISES_WITHIN: f32 = 400.0;

/// Whether the awakening takes a dead creature of `Creature.pak` class `class` and type
/// `creature`, with a dialogue or not, a follower or not (`0x51D840`, case 4): no follower, no
/// dialogue, not of the class 10 nor of the type 55.
pub fn raises(class: u8, creature: u32, dialogue: bool, follower: bool) -> bool {
    !follower && !dialogue && class != 10 && creature != 55
}

/// The level of the creature that the Vampiress of level `hero` raises at the level in play
/// `level` (`0x511088`): `⌊3·L + 0.4·l⌋`.
pub fn raised_level(hero: u32, level: u32) -> u32 {
    u32::try_from(whole_units(
        0.4f64.mul_add(f64::from(hero), 3.0 * f64::from(level)),
    ))
    .unwrap_or(0)
}

/// How long the creature that the awakening of `record` raises at the level in play `level`
/// lives, the effect 29's time (`0x511088`): twice its factor, `2·(27 + 3·L)`.
pub fn raised_seconds(record: &WeaponArt, level: u32) -> f32 {
    2.0 * factor(record, level)
}

/// What is left of its clip, as a part of it, below which the call of the wolf makes its
/// summoning, and its regeneration starts whether it does or not (`0x512A13`, `0x512AEC`).
pub const SUMMONS: f32 = 0.6;
/// The wolf's level's factors of the call's level in play, by day and by night (`0x8910A8`,
/// `0x890768`).
pub const WOLF_BY_DAY: f64 = 2.5;
pub const WOLF_BY_NIGHT: f64 = 3.0;
/// The wolf's level's factor of the Vampiress's own level (`0x512A13`).
pub const WOLF_BY_HERO: f64 = 0.4;
/// The steps of the radius about the call's point that its summoning is tried at (`0x512A13`).
pub(super) const SUMMONING_STEP: u32 = 20;
pub(super) const SUMMONING_MOST: u32 = 200;

/// The level of the wolf that the Vampiress of level `hero` calls at the level in play `level`
/// (`0x512A13`): `⌊0.4·l + ⌊k·L⌋⌋`, `k` 2.5 by day and 3.0 by night (the renderer's day test
/// `0x41BA60`, not her form).
pub fn wolf_level(hero: u32, level: u32, night: bool) -> u32 {
    let k = if night { WOLF_BY_NIGHT } else { WOLF_BY_DAY };
    let level = (k * f64::from(level)).floor();
    u32::try_from(whole_units(WOLF_BY_HERO.mul_add(f64::from(hero), level))).unwrap_or(0)
}

/// Where the call of the wolf at `point` makes its summoning (`0x512A13`): for `r` 20, 40, … 200
/// one point `(x − r/2 + U[0, r], y − r/2 + U[0, r])`, the first that a straight way from her
/// reaches (`reaches`, `0x4FCC80`); none where none does.
pub fn summoning_point(
    [x, y]: [f32; 2],
    rng: &mut impl Dice,
    mut reaches: impl FnMut([f32; 2]) -> bool,
) -> Option<[f32; 2]> {
    (1..=SUMMONING_MOST / SUMMONING_STEP)
        .map(|i| i * SUMMONING_STEP)
        .map(|r| {
            let mut off = || {
                let u = rng.below(r + 1);
                crate::fight::to_f32(u) - crate::fight::to_f32(r) / 2.0
            };
            [x + off(), y + off()]
        })
        .find(|&at| reaches(at))
}

/// What is left of its clip, as a part of it, below which the blood bite bites (`0x50E6C0`), and
/// how long its target is held, with the effect 15 keyed by 1030 (seen: 0.44 s into the clip, and
/// the target frozen about 4.4 s).
pub const BITES: f32 = 0.9;
pub const BITE_HOLD: f32 = 4.4;

/// What the blood bite of `record` at the level in play `level` drains (`0x50E6C0`): its factor
/// `L·[+0x54] + [+0x50]`, 10 + 20·L, whole and at most 65,534, a fixed physical damage to its
/// target (the event `0x406`) and as much health to her (seen: at level 1 a goblin warrior lost
/// 25 of it through its resistance, and she took 30).
pub fn bite_drain(record: &WeaponArt, level: u32) -> u32 {
    let [base, step] = record.factor.map(f64::from);
    let drain = whole_units(f64::from(level).mul_add(step, base)).clamp(0, 65_534);
    u32::try_from(drain).unwrap_or(0)
}

/// The rate of the Vampiress's claw jump's clip (seen: 3, where the others' rule by the distance
/// gives 4; how she takes it, not read).
pub const CLAW_JUMP_RATE: f32 = 3.0;

/// How long the claw jump holds a creature that its roll takes as she lands (`0x50E6C0`, its
/// landing at `0x512F6F`: stopped, its timer set back by the float at `0x890768`; seen: about
/// 3 s).
pub const CLAW_HOLD: f32 = 3.0;

/// The radius about the Vampiress beyond the reach of the two and the fixed physical damage of the
/// strike her claw jump of `record` sends each creature in it as she lands, at the level in play
/// `level` (`0x50E6C0` at `0x512F6F`, the event 5 with the damage in its record's first fixed
/// damage): `L·[+0x54] + [+0x50]`, 190 + 10·L, and `L·[+0x5C] + [+0x58]`, 5 + 10·L, whole and at
/// most 65,534 (seen: each goblin warrior of level 1 about her lost 10 of it).
pub fn claw_quake(record: &WeaponArt, level: u32) -> (f32, f32) {
    let radius = {
        let [base, step] = record.factor.map(f64::from);
        narrow(f64::from(level).mul_add(step, base))
    };
    let damage = {
        let [base, step] = record.value_58.map(f64::from);
        whole_units(f64::from(level).mul_add(step, base)).clamp(0, 65_534)
    };
    (
        radius,
        narrow(f64::from(u32::try_from(damage).unwrap_or(0))),
    )
}

/// The Vampiress's types by day and by night (docs/02 §6.2), and the effect that her night's form
/// lasts for (`0x50E6C0`, the adder `0x582D50` with no art's key).
pub const VAMPIRESS_BY_DAY: u32 = 6;
pub const VAMPIRESS_BY_NIGHT: u32 = 7;
pub const NIGHT_FORM: u32 = 22;
/// The Vampiress's changeling into her night's form (`GUI_MOVE_CHANGELING_DAY`), whose level in
/// play the sun's burn of that form takes ([`sunburn`]).
pub const NIGHT_CHANGELING: u16 = 1022;

/// What is left of its clip, as a part of it, below which a [`Style::Changeling`] changes its
/// maker's form, and the rate of its clip (seen: the slot 144 at 0.7 in either form).
pub const CHANGES: f32 = 0.5;
pub const CHANGELING_RATE: f32 = 0.7;

/// How long the night's form of the changeling `record` at the level in play `level` lasts
/// (`0x50E6C0`, `0x51CC20`): `[+0x50] + [+0x54]·L` seconds, 24 + 6·L, doubled but by day (`day`,
/// `0x41BA60`, from 05:20 to 20:20), and `times` as long by set 42
/// (`crate::set_bonuses::Stats::night_form_times`, `0x5128D6`).
pub fn changeling_seconds(record: &WeaponArt, level: u32, day: bool, times: f32) -> f32 {
    let [base, step] = record.factor.map(f64::from);
    let seconds = narrow(f64::from(level).mul_add(step, base));
    let seconds = if day { seconds } else { 2.0 * seconds };
    seconds * times
}

/// What the effect 22's gatherer gathers a second (the float at `0x8910D0`,
/// `0x560A26`–`0x560A56`), and what it takes for a mark of the sun's test (`0x560D8B`–`0x560DA7`):
/// a mark every 4 s of the world's ticks.
pub(super) const SUN_GATHERS: f64 = 500.0;
pub(super) const SUN_MARK: u32 = 2_000;
/// The factor of the sun's burn at or below which her night form does not burn (the float at
/// `0x891254`).
pub(super) const SUN_BURNS_ABOVE: f32 = 0.03;
/// The skill whose level shrinks the sun's burn of her night form (`0x560A60`–`0x560B60`, the
/// stats' `+0x24`, `+0x2C`, `+0x34`).
pub const SUN_SKILL: u8 = 20;

/// A step of `dt` seconds of the gatherer `gathered` of an effect 22 (its entry's `+0x1C`, 0 as
/// 1022 adds it; `0x560340`, `dt` held at 0.3 s by its caller): `⌊500·dt + gathered⌋`, less 2,000
/// and a mark of the sun's test where it reaches 2,000, whether she burns at it or not; the new
/// gathered and whether it marked.
pub fn sun_tick(gathered: u32, dt: f32) -> (u32, bool) {
    let grown = whole_units(SUN_GATHERS.mul_add(f64::from(dt), f64::from(gathered)));
    let grown = u32::try_from(grown).unwrap_or(0);
    if grown >= SUN_MARK {
        (grown - SUN_MARK, true)
    } else {
        (grown, false)
    }
}

/// The health that the sun takes off her night form of the health `health` at a mark where she
/// stands by day in the open (`0x560A60`–`0x560BBE`; docs/re/arts.md, "The Vampiress's", "Her
/// night form under the sun"): `⌊⌊H/5⌋·f²⌋`, at least 1 and at most `H − 1`, taken straight off
/// her health, `f = L/(L + S)` of her level in play `level` of 1022 and her skill
/// [`SUN_SKILL`]'s `skill` (`0x43EEE0` of the exponent 1, [`crate::fight::hit_chance`]). None,
/// neither the burn nor its smoke, where her health is 0 or `f` is at most 0.03.
pub fn sunburn(health: u32, level: u32, skill: u32) -> Option<u32> {
    if health == 0 || level == 0 {
        return None;
    }
    let factor = crate::fight::hit_chance(1.0, narrow(f64::from(skill) / f64::from(level)));
    if factor <= SUN_BURNS_ABOVE {
        return None;
    }
    let burn = f64::from(health / 5) * f64::from(factor) * f64::from(factor);
    let burn = u32::try_from(whole_units(burn)).unwrap_or(0);
    Some(burn.max(1).min(health - 1))
}

/// What is left of its clip, as a part of it, below which a [`Style::Dash`] puts its maker at its
/// point, and the rate of its clip (seen: the slot 144 at 5, and the Vampiress at her point 0.36 s
/// after the click).
pub const DASHES: f32 = 0.8;
pub const DASH_RATE: f32 = 5.0;

/// The Vampiress's reach for her dash `record` at the level in play `level` (`0x50E6C0`):
/// `[+0x60] + [+0x64]·L`, 400 + 25·L by day (1028), 500 + 50·L by night (1029), counted along the
/// line's longer axis ([`dash`]); seen: at level 1 a dash along the screen's horizontal ended 450
/// units off along each axis, 8 cells along each (11.9 cells away).
pub fn dash_reach(record: &WeaponArt, level: u32) -> u32 {
    let [base, step] = record.value_60.map(i64::from);
    u32::try_from(base + step * i64::from(level)).unwrap_or(0)
}

/// The steps of the dash's line at which she is put on it (`0x50F6AD`): every thirtieth.
pub const DASH_STEP: u32 = 30;

/// The Vampiress's dash ([`dash`]): where it ends, and the points at which a figure of her in red
/// sparks is made (`0x50F857`, the 856 of the variant 0 in [`DASH_SPARKS`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Dash {
    pub end: [f32; 2],
    pub figures: Vec<[f32; 2]>,
}

/// The Vampiress's dash from `from` to the action's point `to` (`0x50F6AD`, the loop `0x50F74F` to
/// `0x50F90E`; docs/re/arts.md, "The Vampiress's", 1028): along the line a step of a whole
/// unit along its longer axis at a time, the shorter axis following by Bresenham's error starting
/// at `⌊n/2⌋` (`0x50F734`–`0x50F786`: `⌊(⌊n/2⌋ + k·m)/n⌋` where the first axis is longer, else
/// `⌈(k·m − ⌊n/2⌋)/n⌉`), the count of the steps from 0 to one below the line's longer extent, each
/// count's point the one after one step more; at every [`DASH_STEP`]th count the line ends on its
/// point where the count is above her reach `reach` and she may stand there (`stands`,
/// `0x4EBC40`), else a figure stands there; a line that runs whole ends at `to`. So her reach is
/// counted along the longer axis, a dash along the world's diagonal goes √2 farther than one along
/// a cell's side, the first figure stands a step off her start, none where the reach ends the
/// line, and one at her landing where the line runs whole and its extent is one more than a
/// multiple of 30.
pub fn dash(from: [f32; 2], to: [f32; 2], reach: u32, stands: impl Fn([f32; 2]) -> bool) -> Dash {
    let delta = [0, 1].map(|i| f64::from(to[i] - from[i]).trunc());
    let extent = [delta[0].abs(), delta[1].abs()];
    let first_longer = extent[0] >= extent[1];
    let (long, short) = if first_longer { (0, 1) } else { (1, 0) };
    let steps = extent[long];
    let minor = extent[short];
    let half = (steps / 2.0).floor();
    let mut figures = Vec::new();
    for count in (0_u32..)
        .map(|k| k * DASH_STEP)
        .take_while(|&count| f64::from(count) < steps)
    {
        let after = f64::from(count) + 1.0;
        let other = if first_longer {
            ((half + after * minor) / steps).floor()
        } else {
            ((after * minor - half) / steps).ceil()
        };
        let mut offset = [0.0; 2];
        offset[long] = after.copysign(delta[long]);
        offset[short] = other.copysign(delta[short]);
        let point = [0, 1].map(|i| narrow(f64::from(from[i]) + offset[i]));
        if count > reach && stands(point) {
            return Dash {
                end: point,
                figures,
            };
        }
        figures.push(point);
    }
    Dash { end: to, figures }
}

/// The colour of the dash's figures in sparks (`0xFF842222`, a red).
pub const DASH_SPARKS: u32 = 0xFF84_2222;

/// Whether a Vampiress of type `kind` may make `art` in her form (`0x51D840`): by day none of her
/// night arts ([`night_art`]), by night none of her day arts ([`day_art`]), any other art in
/// either, 1023 too.
pub fn in_form(art: u16, kind: u32) -> bool {
    match kind {
        VAMPIRESS_BY_DAY => !night_art(art),
        VAMPIRESS_BY_NIGHT => !day_art(art),
        _ => true,
    }
}

/// Whether `art` is one of the Vampiress's night arts, refused by day (`0x4D1D60`, its table's
/// bytes at `0x4D1D8C`): 1025, 1027 and 1029 to 1041.
pub fn night_art(art: u16) -> bool {
    matches!(art, 1025 | 1027 | 1029..=1041)
}

/// Whether `art` is one of the Vampiress's day arts, refused by night (`0x4D1DA0`, its table's
/// bytes at `0x4D1DCC`): 1022, 1024, 1026, 1028 and 1073 to 1076.
pub fn day_art(art: u16) -> bool {
    matches!(art, 1022 | 1024 | 1026 | 1028 | 1073..=1076)
}
