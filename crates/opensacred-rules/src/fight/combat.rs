//! A creature's fight values (docs/re/fight.md, "An NPC's attack, defence and damage"): its attack,
//! defence, damage and resistances ([`Combat`], [`combat()`], [`combat_with`]) by its effects
//! ([`Effect`], [`alone`]) and the knock-out's passes ([`knockout_pass`]), and its speeds and
//! regenerations ([`arts_speeds`], [`regeneration_values`]).

use super::*;

/// A creature's attack `A`, defence `D`, each kind's least and most damage and resistance, the
/// per cent of each kind's damage that it takes off, and its attack speed in per cent; the
/// balance's factors of all damages and resistances come at the strike ([`Blow::balance`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Combat {
    pub attack: f32,
    pub defence: f32,
    pub damage: [[f32; 2]; KINDS],
    pub resistance: [f32; KINDS],
    pub damping: [u8; KINDS],
    pub speed: f32,
    /// Its pace, the stats' word `+0x40` ([`pace`]), whose hundredth scales its walk and run
    /// speeds and the rate of their clips ([`Self::pace_factor`]).
    pub pace: f32,
    /// Each kind's damage multiplier (the stats' floats `+0x96`), by which the recomputation
    /// scales its damage's ends and an art or an object of it scales the damages of its record
    /// (`0x4D2310`; docs/re/arts.md, "The Seraphim's bolts"), with the second multipliers
    /// (`+0xA6`: the attributes' part, the weapon lore's and the items' bonuses of the
    /// condition's bit 14, #1712); those of the bit 13 are the spells' alone ([`Self::spells`]).
    pub multipliers: [f32; KINDS],
    /// Each kind's factor of its resistance (the stats' floats `+0xD6`), by which the
    /// recomputation scales the resistance's own value (`+0x66`): 1, the items' bonuses 805 to
    /// 808 of the condition's bit 15 (#1712), the resistance skill's curves over 100 and the
    /// attributes' part; the statistics window's bonus of the resistances (`0x564250`) compares
    /// them.
    pub resistance_factors: [f32; KINDS],
    /// Each kind's multiplier of its spells' damages, the stats' `+0x96` plus `+0xB6` (docs/re/
    /// fight.md, "An NPC's attack, defence and damage"): 1, the items' bonuses of no condition's
    /// bit and of the bit 13 and the effects, the attributes' magic part and the magic lore's
    /// (skill 14) curve over 100 for every kind, and the sets' bonuses to the two arrays (#1727);
    /// not the weapon lore's.
    pub spells: [f32; KINDS],
    /// Its casts' speed in per cent, the stats' word `+0x3E`, which times 0.01 is the rate of
    /// its spells' clips (`0x51E110`): [`CAST_SPEED`], quickened by the effect 28 and slowed by
    /// the effect 30 and the Vampiress's night form as the attack speed is.
    pub cast: f32,
    /// Its attributes `a0` to `a5` with its items' bonuses (the stats' words `+0x10`…), by which
    /// some arts' values grow ([`Rules::glance_factor`]).
    pub attributes: [f32; 6],
    /// Attribute blue highlight bitmask (the stats' byte `+0x22`, `0x5796A0`): bit `1 << k` is set
    /// whenever the clamped sum of worn or held item effects `815`–`820` for attribute `k` is
    /// non-zero (`0x571710` set bonuses do not set it).
    pub attribute_blue: u8,
    /// `A`'s multiplier and `D`'s (the stats' floats `+0xE6`, `+0xEA`), by which [`Self::attack`]
    /// and [`Self::defence`] were multiplied, which a strike's slots against a class raise
    /// ([`AgainstClass`], #3417).
    pub attack_factor: f32,
    pub defence_factor: f32,
    /// Pre-multiplier `A` and `D` before [`Self::attack_factor`] / [`Self::defence_factor`]
    /// (`0x568D70`), so [`Self::striking_with`] and [`Self::struck_with`] apply the combined
    /// multiplier to the exact un-truncated base and still apply when the base factor is `0.0`.
    pub attack_base: f32,
    pub defence_base: f32,
}

impl Combat {
    /// Whether attribute `index` (`0..6`) carries its `+0x22` blue highlight bit (`0x5796A0`).
    pub fn attribute_is_blue(&self, index: usize) -> bool {
        index < 6 && (self.attribute_blue & (1_u8 << index)) != 0
    }

    /// These values as the attacker's record against its struck one takes the slots `add` of its
    /// items against that one's class ([`against_class`], `0x56B965`, #3417) and the purple
    /// potions' part ([`AgainstClass::with_potions`], #3483): each kind's ends raised before its
    /// damage multipliers and by its raised multipliers, `A` by its raised multiplier from
    /// [`Self::attack_base`], truncated only when the combined multiplier is not 1 (`0x568D70`);
    /// none raised below 0.
    pub fn striking_with(mut self, add: &AgainstClass) -> Self {
        if *add == AgainstClass::default() {
            return self;
        }
        let lowered = add.lowered.unwrap_or(1.0);
        for kind in 0..KINDS {
            let times = self.multipliers[kind];
            let raised = (times + add.multipliers[kind]).max(0.0) * lowered;
            for end in &mut self.damage[kind] {
                let own = if times > 0.0 { *end / times } else { 0.0 };
                *end = ((own + add.ends[kind]).max(0.0)) * raised;
            }
        }
        let times = (self.attack_factor + add.attack_factor).max(0.0);
        self.attack = if times == 1.0 {
            self.attack_base
        } else {
            to_f32(whole_f64(f64::from(self.attack_base) * f64::from(times)))
        };
        self
    }

    /// These values as the struck one's record against its attacker takes the slots `add` of its
    /// items against that one's class ([`against_class`], `0x56B6CC`, #3417) and the purple
    /// potions' part ([`AgainstClass::with_potions`], #3483): each kind's resistance raised
    /// before its factor and by its raised factor, `D` by its raised multiplier from
    /// [`Self::defence_base`], truncated only when the combined multiplier is not 1 (`0x568D70`);
    /// none raised below 0.
    pub fn struck_with(mut self, add: &AgainstClass) -> Self {
        if *add == AgainstClass::default() {
            return self;
        }
        let lowered = add.lowered.unwrap_or(1.0);
        for kind in 0..KINDS {
            let factor = self.resistance_factors[kind];
            let own = if factor > 0.0 {
                self.resistance[kind] / factor
            } else {
                0.0
            };
            self.resistance[kind] = (own + add.resistance[kind]).max(0.0)
                * (factor + add.resistance_factors[kind]).max(0.0)
                * lowered;
        }
        let times = (self.defence_factor + add.defence_factor).max(0.0);
        self.defence = if times == 1.0 {
            self.defence_base
        } else {
            to_f32(whole_f64(f64::from(self.defence_base) * f64::from(times)))
        };
        self
    }

    /// These values as a strike meets them where their creature plays its defending clip, the
    /// slots 53 to 65, a parry's, a script's or the hero's own (`0x56B96A`–`0x56B9A5`, #2487),
    /// after the two's records: `D` times [`PARRY_DEFENCE`], a hero's also times
    /// [`HERO_DEFENCE`], with each of its four resistances times [`HERO_RESISTANCE`]
    /// (`0x56C6B4`–`0x56C70F`, #3392).
    pub fn defending(mut self, hero: bool) -> Self {
        self.defence *= PARRY_DEFENCE;
        if hero {
            self.defence *= HERO_DEFENCE;
            for resistance in &mut self.resistance {
                *resistance *= HERO_RESISTANCE;
            }
        }
        self
    }

    /// The speed of its attack's clip (`0x4E4CF0`): its attack speed over 100, which the caller
    /// takes times the chain of an archer's shots (`+0x210`, 1 for any other strike).
    pub fn clip_speed(&self) -> f32 {
        self.speed / 100.0
    }

    /// The factor of its walk and run speeds and of their clips' rate (`0x585070` read by
    /// `0x4F75F0`): its pace over 100 times its float `+0x2C9`, 1.0 (docs/re/movement.md, "The
    /// speed"; #599).
    pub fn pace_factor(&self) -> f32 {
        self.pace / 100.0
    }

    /// [`Self::pace_factor`] with `Kampfdaemonbremse` (`brake`) applied after `bounded` and
    /// truncated with `__ftol` (`0x585070` at `0x585181`–`0x5851CD`; docs/re/movement.md, "The
    /// speed").
    pub fn pace_factor_braked(&self, brake: Option<f32>) -> f32 {
        let pace = match brake {
            Some(factor) => (self.pace * factor).trunc(),
            None => self.pace,
        };
        pace / 100.0
    }

    /// [`Self::pace_factor_braked`] for creature type `kind`, active `effects`, and `rules`:
    /// applies `Kampfdaemonbremse` when the Daemon (type 9) holds an effect keyed by Battle Form
    /// 1097 (`0x449`, `0x585070` at `0x585181`–`0x5851CD`).
    pub fn pace_factor_for(&self, kind: u32, effects: &[Effect], rules: &Rules) -> f32 {
        let holds_form = effects
            .iter()
            .any(|effect| effect.art == u32::from(crate::arts::BATTLE_FORM));
        let brake = crate::arts::daemon_brake(kind, holds_form, rules.daemon_brake());
        self.pace_factor_braked(brake)
    }
}

/// The effect 15: a player's creature it holds still (`0x5834AD`), any other takes its value for
/// its time's factor (`0x537160`, its float `+0x2C9`), which the remover sets back to 1.0
/// (`0x586D80`).
pub const TIME: u32 = 15;

/// The effects that the adder holds alone (`0x582D50`; docs/re/arts.md, "The effects"), where
/// one of the id holds already: those whose one held takes the new one's seconds, its value and
/// key kept ([`TIME`], the Shaddar's slaves' mark 32, [`effects::KEPT`] and the Daemon's form 50,
/// `0x584B16`), and those refused ([`effects::SPEEDS`], the sunglasses' 37 and 61).
pub(super) const RENEWED_ALONE: [u32; 4] = [TIME, 32, effects::KEPT, 50];
pub(super) const REFUSED_ALONE: [u32; 3] = [effects::SPEEDS, 37, 61];
/// The least seconds of an effect [`effects::KEPT`] that the adder takes where none holds
/// (`0x583580`–`0x583592`).
pub(super) const KEPT_LEAST: f32 = 1.0;

/// How the effects' adder takes an effect of an id held alone ([`alone`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alone {
    /// The one held takes the new one's seconds, and keeps its value and its key.
    Renewed,
    /// The new one is refused.
    Refused,
}

/// How the adder takes an effect of the id `id` where one of the id holds already
/// (`0x582D50`): renewing it or refused, by [`RENEWED_ALONE`] and [`REFUSED_ALONE`]; none where
/// it is appended as any other.
pub fn alone(id: u32) -> Option<Alone> {
    if RENEWED_ALONE.contains(&id) {
        Some(Alone::Renewed)
    } else if REFUSED_ALONE.contains(&id) {
        Some(Alone::Refused)
    } else {
        None
    }
}

/// Whether the adder refuses an effect of the id `id` for `seconds` where none of the id holds:
/// an [`effects::KEPT`] of less than [`KEPT_LEAST`] (`0x583580`–`0x583592`).
pub fn refused_first(id: u32, seconds: f32) -> bool {
    id == effects::KEPT && seconds < KEPT_LEAST
}

/// An NPC's time's factor by its effects `effects` (`0x537160`): the value of the last effect 15
/// that holds, 0 made 1e-4 so that 0 all but freezes it, else 1.0; its walk and run and their
/// clips go at its pace times it (`Combat::pace_factor`).
pub fn time_factor(effects: &[Effect]) -> f32 {
    effects
        .iter()
        .rev()
        .find(|effect| effect.id == TIME)
        .map_or(1.0, |effect| effect.value.max(1e-4))
}

/// The attack speed of a creature of type `id` before its items, skills and effects, which the
/// recomputation of its stats starts from (`0x5796A0`, `0x584FE0`): 140 for every type but the
/// 5th's (the Wood Elf's), 100.
pub fn attack_speed(id: u32) -> f32 {
    if id == 5 { 100.0 } else { 140.0 }
}

/// The casts' speed `+0x3E` of a creature of type `id` before its items, skills and effects, which
/// the recomputation of its stats starts from beside its attack speed and pace (`0x5796A0`, at
/// `0x579A61`): [`CAST_SPEED`] for every type but the 5th's (the Wood Elf's), 100 (**seen**).
pub fn cast_speed(id: u32) -> f32 {
    if id == 5 { 100.0 } else { CAST_SPEED }
}

/// Whether an item of the category `category` (`items.pak +0x2E`) above its holder's level and
/// armour lore lowers its pace (`0x579F7B`, its table `0x57D560`): the armour and the shields,
/// not the Dwarf's cannons (33), which the switch leaves to its default (#2520).
pub fn slows(category: u8) -> bool {
    matches!(category, 6 | 13 | 17..=19 | 21..=25)
}

/// The pace of a creature of type `id` before its items and skills, the word `+0x40` that the
/// recomputation of its stats starts from (`0x5796A0`, at `0x579A61`): 130 for every type but the
/// 5th's (the Wood Elf's), 120. A horse's comes from `Balance.bin` tail table 4 (`0xAD57D4`) by
/// its class (`+0x400`, `0x579A31`–`0x579AD1`; docs/re/horses.md, "The price and the horse data"),
/// carried into [`combat_with`] via [`Base::horse_pace`] ([`crate::horses::Row::pace`]); and the
/// hostile creatures' on the difficulties 3 and 4 are 160 and 190 ([`Hardened`]).
pub fn pace(id: u32) -> f32 {
    if id == 5 { 120.0 } else { 130.0 }
}

/// An effect on a creature (docs/re/arts.md, "The effects"): an entry of its stats' list from
/// `+0x11A` to `+0x11E`, 32 bytes, that `0x582D50` adds: the effect's id (`+0x00`), a whole value
/// (`+0x04`), a value as a float (`+0x14`), the art that keys it (`+0x1C`), and the level the
/// adder's word puts first in the entry's list at `+0x08` (the arrowproof's, which
/// the deflection reads, `0x561090`; 0 for none).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Effect {
    pub id: u32,
    pub whole: i32,
    pub value: f32,
    pub art: u32,
    pub level: u16,
}

impl Effect {
    /// An effect of `id` and `value`, of no whole value and no art.
    pub fn new(id: u32, value: f32) -> Self {
        Self {
            id,
            whole: 0,
            value,
            art: 0,
            level: 0,
        }
    }
}

/// The part of a kind's damage that the effect 53 `turns` turns into another's (`0x57CA45`):
/// `1 − value^whole`, the value held between 0 and 1, stored as a float.
pub fn turned(turns: &Effect) -> f32 {
    let value = f64::from(turns.value.clamp(0.0, 1.0));
    stored(1.0 - value.powi(turns.whole))
}

/// Turns a part of one kind's least and most damage into another's by the effect 53 `turns`
/// (`0x5796A0` at `0x57CA45`): each part `part · end + 0.5` truncated, `part` [`turned`], taken
/// from the one kind and added to the other.
pub(super) fn turn_damage(damage: &mut [[f32; 2]; KINDS], turns: &Effect) {
    let from = usize::from(turns.level & 0xF);
    let to = usize::from((turns.level >> 8) & 0xF);
    if from >= KINDS || to >= KINDS {
        return;
    }
    let part = f64::from(turned(turns));
    let moved = damage[from].map(|end| to_f32(whole_f64(part * f64::from(end) + 0.5)));
    for (end, moved) in moved.into_iter().enumerate() {
        damage[from][end] -= moved;
        damage[to][end] += moved;
    }
}

/// The kind whose weapon's second damage multiplier (`+0xA6` to `+0xB2`) a form of the Daemon
/// raises while an effect keyed by it holds, and by how much, where `effect` is its resistance's,
/// the one effect keyed by the form ([`crate::arts::form`]; `0x5796A0`, from `0x57B57F` to
/// `0x57B684`, before the effects' loop): `DaemonDamageBonus` times the float 0.01 times the
/// form's level `L`, its whole value, that is `0.02·L`, `L` the art's level as she made it
/// (docs/decisions/arts.md, "Daemon's forms' rise by their level when made"); the fire's for
/// the fire form 1098, the poison's for the poison form 1099 and the magic's for the energy form
/// 1100, the kind that each turns her damage into (docs/re/arts.md, "The Daemon's", "The forms'
/// rise"), where the original's fire form raises the poison's (`0x57B5C8`; docs/decisions/arts.md,
/// "Daemon's fire form raises the fire multiplier").
pub fn form_rise(effect: &Effect, rules: &Rules) -> Option<(usize, f64)> {
    let kind = match (effect.art, effect.id) {
        (1098, 8) => 1,
        (1099, 10) => 3,
        (1100, 9) => 2,
        _ => return None,
    };
    Some((
        kind,
        f64::from(rules.daemon_damage) * HUNDREDTH * f64::from(effect.whole),
    ))
}

/// The seconds that each pass of the stats' update leaves an effect [`effects::KNOCKOUT`]
/// (`0x562E84`–`0x562EE9`).
pub(super) const KNOCKOUT_PASS_SECONDS: f32 = 0.005;

/// A pass of the stats' update over an effect [`effects::KNOCKOUT`], after its taker
/// (`0x562E84`–`0x562EE1`; docs/re/fight.md, "A strike's resolution"): its whole value one
/// toward its art, its art one less, and the whole value one less again where it is still above
/// the art, these compared unsigned; the seconds it then holds, [`KNOCKOUT_PASS_SECONDS`], or
/// none where it did not come down again and its whole value is below 1. So it ends at the
/// second pass after its adding.
pub fn knockout_pass(effect: &mut Effect) -> f32 {
    let mut whole = effect.whole.cast_unsigned();
    match whole.cmp(&effect.art) {
        std::cmp::Ordering::Less => whole = whole.wrapping_add(1),
        std::cmp::Ordering::Greater => whole = whole.wrapping_sub(1),
        std::cmp::Ordering::Equal => {}
    }
    effect.art = effect.art.saturating_sub(1);
    let above = whole > effect.art;
    if above {
        whole = whole.wrapping_sub(1);
    }
    effect.whole = whole.cast_signed();
    if !above && effect.whole < 1 {
        0.0
    } else {
        KNOCKOUT_PASS_SECONDS
    }
}

/// The whole values of an effect [`effects::KNOCKOUT`] whose pass ([`knockout_pass`]) makes the
/// generic system's variant 6 at its bearer: its multiples (`0x562EE9`–`0x562F0B`).
pub(super) const KNOCKOUT_GLOWS_EVERY: i32 = 10;

/// Whether the pass that left an effect [`effects::KNOCKOUT`] so makes the poison's glow at its
/// bearer, the one pass that ends it included (`0x562EE9`–`0x562F0B`; docs/re/fight.md, "The
/// effect 31's glow"): its whole value a multiple of [`KNOCKOUT_GLOWS_EVERY`], 0 among them.
pub fn knockout_glows(effect: &Effect) -> bool {
    effect.whole % KNOCKOUT_GLOWS_EVERY == 0
}

/// The least and the most whole value of a struck one's effect [`effects::KNOCKOUT`] that
/// [`knockout_value`] takes (`0x56C3F4`–`0x56C611`).
pub(super) const KNOCKOUT_VALUES: std::ops::RangeInclusive<i32> = 1..=120;

/// The value by which a strike's words take their per cent while its attacker's effect
/// [`effects::KNOCKOUT`] lasts (`0x56C3F4`–`0x56C611`): the whole value of the struck one's
/// first effect 31 `struck`, held within [`KNOCKOUT_VALUES`], 0 where it holds none.
pub fn knockout_value(struck: Option<&Effect>) -> u32 {
    struck.map_or(0, |effect| {
        let held = effect
            .whole
            .clamp(*KNOCKOUT_VALUES.start(), *KNOCKOUT_VALUES.end());
        u32::try_from(held).unwrap_or(0)
    })
}

/// The share of a word of a strike at the [`knockout_value`] `value`: a whole per cent rolled in
/// `[⌊value/2⌋, 2·value]`, a roll a word (`0x56C3F4`–`0x56C611`).
pub(super) fn knockout_share(value: u32, rng: &mut impl Dice) -> f64 {
    let per_cent = drops::between(i64::from(value / 2), 2 * i64::from(value), rng);
    f64::from(i32::try_from(per_cent).unwrap_or(i32::MAX)) * HUNDREDTH
}

/// The least multiplier of `D` that the effect 2 leaves (the float `0x3C23D70A`).
pub(super) const LEAST_DEFENCE_TIMES: f32 = 0.01;

/// A whole number of the stats (the speeds `+0x3C`, `+0x40`, the regeneration value `+0x138`)
/// times `by`, as the x87 unit multiplies them, truncated as `_ftol` does (`0x5796A0`, the effects
/// 12, 28 and 52).
#[expect(
    clippy::cast_possible_truncation,
    reason = "a speed or a regeneration value, far below the integers' range"
)]
pub(super) fn quickened(whole: f32, by: f64) -> f32 {
    (f64::from(whole) * by).trunc() as f32
}

/// The attack, defence, damage and resistances of a creature of `base` and level `level` that
/// holds `holds`, armed when it holds a weapon (the recomputation `0x5796A0` and the attack
/// record `0x568D70`; docs/re/fight.md, "An NPC's attack, defence and damage"):
/// - the attributes `a_i = b_i + b_i(L − 1)/10`, truncated toward 0 ([`grown_by`]), and the level's factor
///   `F = (156 − BalStatOff)·L/156 + BalStatOff + 9`;
/// - `A = (a0 + a2)/2`, `D = 0.2·a0 + 0.8·a2`;
/// - unarmed, the bonuses of the kinds 1 to 7 (`x` per cent of an attribute or of the level) to a
///   kind's most (`x`) and least (`x/2 + 1`), and where its physical most is still 0, the most
///   `0.15(2a0 + a2) + L/2` and the least `0.175(a0 + a2) + L/2`; armed or not, the bonuses to a
///   kind's resistance;
/// - the resistances of the attributes over `BalanceRes*`;
/// - each kind's damage times its multiplier `P_k + W_k`, its resistance times its factor `R_k`,
///   and its spells' multiplier `P_k + S_k`, the four arrays built in the original's steps, each
///   at 53 bits and stored as a float (docs/re/fight.md, "The multipliers' arithmetic"): `W_k`,
///   `S_k` and `R_k` take parts of the base attributes by `F`, and `W_k` and `R_k` the items'
///   attribute bonuses `g`, which the sets' attributes do not join.
///
/// - the skills `skills` (`0x566070`): 2 raises every `W_k`, 14 every `S_k`, 11 each `R_k`, 8
///   the attack's and the defence's multiplier, 9 the defence's (more with a shield), by its
///   curve's per cent, and each weapon skill whose test what it holds passes ([`Holds::trains`]) the
///   attack's by its curve's per cent and the attack speed by its other curve, taken whole
///   (#588, #4356); an attack or a defence whose multiplier is not 1 is truncated.
/// - `A` and `D`, their multipliers and their products as the world's x87 unit computes them, at
///   53 bits (#589, #593): each part of `A` and `D` times the float 0.01, the items' first, and
///   each per cent of a multiplier (the items' bonuses, then the skills in their slots' order)
///   times it, added and stored as a float in turn; the product of `A` or `D` and its multiplier
///   truncated as it is, not stored as a float first.
///
/// The items of `holds` add their own damage, resistances, `A` and `D` and their bonus slots
/// (#490), and its sets their bonuses (#1727); no combat arts, and no bonuses of other kinds. An
/// armed creature whose items give no physical damage keeps none, and its strike rolls the flat
/// physical of [`roll_damage`] where every kind is below 1. Without effects ([`combat_with`]).
pub fn combat(
    base: &Base,
    level: u32,
    holds: Holds,
    skills: &[(u8, u32)],
    rules: &Rules,
) -> Combat {
    combat_with(base, level, holds, skills, &[], rules)
}

/// [`combat()`] with the creature's effects `effects` (#651), which the recomputation adds after
/// the items and before the skills, each in its turn by its id ([`effects`]): to `A`'s and `D`'s
/// multipliers, `D`'s held at 0.01 at least, and `D`'s times 100 over a value; to the kinds'
/// damage multipliers and to their resistances; the attack speed and the pace times a value or
/// less a whole one, truncated; the fire damage's ends; set 43's kept boon ([`effects::KEPT`]).
pub fn combat_with(
    base: &Base,
    level: u32,
    holds: Holds,
    skills: &[(u8, u32)],
    effects: &[Effect],
    rules: &Rules,
) -> Combat {
    let armed = holds.weapon;
    let mut attributes = base.attributes.map(u32::from);
    attributes[3] = base.hardened.attribute(attributes[3]);
    let b = attributes.map(to_f32);
    // The hero's spent points add to its attributes and its multipliers (`e_i`, #1522).
    let e = base.extras.map(|e| to_f32(u32::from(e)));
    let grown: [u32; 6] =
        std::array::from_fn(|i| grown_by(attributes[i], level) + u32::from(base.extras[i]));
    let a = grown.map(to_f32);
    let l = to_f32(level);
    let mut damage = [[0.0_f32; 2]; KINDS];
    let mut resistance = [0.0_f32; KINDS];
    for i in 0..6 {
        let [kind, target] = base.bonus[i];
        // A bonus of a class holds only against an opponent of that class; none has one.
        if base.bonus_class[i] != 0 {
            continue;
        }
        let source = match kind {
            1 => a[0],
            2 => a[1],
            3 => a[3],
            4 => a[4],
            5 => a[2],
            6 => a[5],
            7 => l,
            _ => continue,
        };
        let x = f32::from(base.bonus_value[i]) * source / 100.0;
        match usize::from(target) {
            t @ 1..=4 if !armed => {
                damage[t - 1][1] += x;
                damage[t - 1][0] += x / 2.0 + 1.0;
            }
            t @ 5..=8 => resistance[t - 5] += x,
            _ => {}
        }
    }
    // The items' own damage, resistances, `A` and `D`, and their bonus slots (`0x5796A0`, #490):
    // 801 to 804 a kind's damage (with the condition's bit 15, its resistance), 805 to 808 a
    // hundredth to one of its multipliers or its resistance's factor, 847 and 860 to every kind's,
    // 809 and 810 to those of `A` and `D`, 848 to both, 811 the attack speed, 812 the pace, 815 to 820 the attributes, by the
    // attributes before them; the loop passes the other effects by.
    // `A` and `D` and their multipliers as the recomputation stores them (`+0x5A`, `+0x5E`, `+0xE6`,
    // `+0xEA`): each item's `A` and `D` times the row's 100 per cent, then its bonuses.
    let (mut attack, mut defence) = (0.0_f32, 0.0_f32);
    let (mut attack_times, mut defence_times) = (1.0_f32, 1.0_f32);
    // The four arrays of multipliers (docs/re/fight.md, "The multipliers' arithmetic"): `p` the
    // first damage multipliers (`+0x96`), `w` the second (`+0xA6`), `s` the spells' (`+0xB6`) and
    // `r` the resistances' factors (`+0xD6`).
    let mut p = [0.0_f32; KINDS];
    let mut w = [0.0_f32; KINDS];
    let mut s = [0.0_f32; KINDS];
    let mut r = [0.0_f32; KINDS];
    let (mut speed, mut pace) = base.hardened.speeds().unwrap_or_else(|| {
        (
            attack_speed(base.id),
            base.horse_pace.map_or_else(|| pace(base.id), to_f32),
        )
    });
    let mut attribute_bonuses = [0.0_f32; 6];
    for item in &holds.items {
        for (ends, item) in damage.iter_mut().zip(item.damage) {
            ends[0] += item[0];
            ends[1] += item[1];
        }
        for (value, item) in resistance.iter_mut().zip(item.resistance) {
            *value += item;
        }
        attack = raised(attack, item.attack * ATTACK[2]);
        defence = raised(defence, item.defence * DEFENCE[2]);
        for bonus in item.bonuses.iter().filter(|bonus| bonus.holds(base.id)) {
            let value = bonus.value(grown);
            let kind = |first: u32| usize::try_from((bonus.effect & 0xFFFF) - first).ok();
            match bonus.effect & 0xFFFF {
                801..=804 if bonus.condition & 0x8000 != 0 => {
                    if let Some(kind) = kind(801) {
                        resistance[kind] += value;
                    }
                }
                801..=804 => {
                    if let Some(kind) = kind(801) {
                        damage[kind][0] += value;
                        damage[kind][1] += value;
                    }
                }
                // A hundredth to the array of the first of the condition's bits 15, 14 and 13
                // that it holds, else to the first multipliers (`0x57A683`).
                805..=808 => {
                    let to = match bonus.condition {
                        c if c & 0x8000 != 0 => &mut r,
                        c if c & 0x4000 != 0 => &mut w,
                        c if c & 0x2000 != 0 => &mut s,
                        _ => &mut p,
                    };
                    if let Some(times) = kind(805).and_then(|kind| to.get_mut(kind)) {
                        *times = raised(*times, value);
                    }
                }
                RESISTANCES => {
                    for times in &mut r {
                        *times = raised(*times, value);
                    }
                }
                DAMAGES => {
                    for times in &mut p {
                        *times = raised(*times, value);
                    }
                }
                809 => attack_times = raised(attack_times, value),
                810 => defence_times = raised(defence_times, value),
                // Both multipliers, a hundredth of the value each (`0x57AB3C`).
                AGILITY => {
                    attack_times = raised(attack_times, value);
                    defence_times = raised(defence_times, value);
                }
                // The attack speed, added and truncated per bonus slot (`0x57A8A8`), as 812.
                811 => speed = (speed + value).trunc(),
                // The pace, added and truncated (`0x57A8C6`).
                812 => pace = (pace + value).trunc(),
                effect if let Some(attribute) = attribute_of(effect) => {
                    attribute_bonuses[attribute] += value.trunc();
                }
                _ => {}
            }
        }
    }
    // The dominance bonus of a player's items (`0x5711F0`, #2931), then the sets' bonuses
    // (`0x571710`, after the items' loop, #1727): their attributes, the three arrays of
    // multipliers, the resistances and their factors, the attack speed, `A`'s and `D`'s
    // multipliers and the pace's factor.
    let sets = &holds.sets;
    // The items' attribute bonuses alone are the multipliers' `g`: the sets' raise the attributes.
    let g = attribute_bonuses;
    for (bonus, set) in attribute_bonuses.iter_mut().zip(sets.attributes) {
        *bonus += set;
    }
    for k in 0..KINDS {
        p[k] += sets.damage[k];
        w[k] += sets.weapon[k];
        s[k] += sets.spells[k];
        if sets.dominance[k] {
            r[k] += crate::set_bonuses::DOMINANCE;
        }
        r[k] += sets.resistance_factors[k];
        resistance[k] += sets.resistances[k];
    }
    speed = (speed + sets.attack_speed).trunc();
    attack_times += sets.attack_times;
    defence_times += sets.defence_times;
    // Attributes before items' 815–820 (`0x57B09B`): `0x5711F0` runs at `0x57AE80` in ascending
    // set order, so set 24's `StrengthPart` (`0x574B61`) and sets 33–38's `Festive` (`0x575CA3`,
    // `0x575F32`) see `pre_item` plus lower-numbered sets' attributes only.
    let pre_item = a;
    // The `+0x22` blue bits (`0x5796A0`): set for any creature whose clamped `815`–`820` item sum
    // for attribute `i` is non-zero; `0x571710` set bonuses do not set `+0x22`.
    let mut attribute_blue = 0_u8;
    for i in 0..6 {
        if g[i].max(-(pre_item[i] + sets.attributes[i])) != 0.0 {
            attribute_blue |= 1_u8 << i;
        }
    }
    // The items' attributes, held at 0 and above, and the attributes' resistances by them.
    let a: [f32; 6] = std::array::from_fn(|i| (a[i] + attribute_bonuses[i]).max(0.0));
    // The sets' specials, of the wearer's values (`0x575CA3`, `0x575F32`, `0x565D70`): the sets 33
    // to 38's damages and resistances of `a0` and `a1` in place of the items', set 24's part of
    // `a0` to the physical damage, set 46's resistance curves at a quarter of the level and set
    // 48's ranged curves at a third of it, with a ranged weapon in hand.
    for special in &sets.specials {
        match *special {
            Special::Festive => {
                let a0 = (pre_item[0] + sets.festive_attributes[0]).max(0.0);
                let a1 = (pre_item[1] + sets.festive_attributes[1]).max(0.0);
                for kind in 0..KINDS {
                    damage[kind] = [(a0 / 2.0).trunc(), a0];
                    resistance[kind] = a1;
                }
            }
            Special::StrengthPart(per_cent) => {
                let a0 = (pre_item[0] + sets.strength_part_attribute).max(0.0);
                let part = (a0 * per_cent / 100.0).trunc();
                damage[0][0] += part;
                damage[0][1] += part;
            }
            Special::ResistanceCurves => {
                let (factors, raised) = resistance_curves(rules, level);
                for (factor, share) in r.iter_mut().zip(factors) {
                    *factor += share;
                }
                pace = (pace + raised).trunc();
            }
            Special::RangedCurves if holds.ranged => {
                let (share, raised) = ranged_curves(rules, level);
                attack_times += share;
                speed = (speed + raised).trunc();
            }
            Special::RangedCurves => {}
        }
    }
    // Set 51's pace multiplier (`0x571710`) runs after set 46's `ResistanceCurves` (`0x5711F0`
    // ascending set order `46 < 51`).
    if let Some(times) = sets.pace_times {
        pace = (pace * times).trunc();
    }
    for (value, of) in resistance.iter_mut().zip([
        (a[3] + a[1]) / rules.resistances[0],
        a[2] / rules.resistances[1],
        a[4] / rules.resistances[2],
        (a[5] + a[1]) / rules.resistances[3],
    ]) {
        *value += of;
    }
    // Unarmed and no physical damage: the default.
    if !armed && damage[0][1] == 0.0 {
        damage[0][1] += 0.15 * (2.0 * a[0] + a[2]) + l / 2.0;
        damage[0][0] += 0.175 * (a[0] + a[2]) + l / 2.0;
    }
    // The base attributes' and the spent points' parts by the level's factor `F`, which stays on
    // the unit (`0x57B26C`–`0x57B2A3`), then the items' attributes' (`0x57B2BF`–`0x57B579`).
    let off = f64::from(rules.stat_offset);
    let f = (156.0 - off) * f64::from(level) * f64::from(1.0_f32 / 156.0) + off + 9.0;
    let tenth = f64::from(0.1_f32);
    let [b, e, g] = [b, e, g].map(|values| values.map(f64::from));
    let by = rules.damage_divisors.map(f64::from);
    // The physical part by `b2` rather than `b0` with a ranged weapon (#492).
    let physical = if holds.ranged { 2 } else { 0 };
    w[0] = stored(f64::from(w[0]) + (b[physical] * f * tenth + e[physical]) / by[0]);
    let fire = f64::from(w[1]) + ((b[0] + b[2]) * f * tenth + 2.0 * (e[0] + e[2])) / by[1];
    w[1] = stored(fire);
    let magic = (b[4] * f * tenth + e[4]) / by[2];
    w[2] = stored(f64::from(w[2]) + magic);
    w[3] = stored(f64::from(w[3]) + ((b[1] + b[5]) * f * tenth + 2.0 * (e[1] + e[5])) / by[3]);
    // The spells' take the magic part for every kind, without the items' `g4` (`0x57B3FE`).
    s = s.map(|times| stored(f64::from(times) + magic));
    w[0] = stored(f64::from(w[0]) + g[physical] / by[0]);
    w[2] = stored(f64::from(w[2]) + g[4] / by[2]);
    w[3] = stored(f64::from(w[3]) + (g[1] + g[5]) / by[3]);
    // The fire's to its sum kept on the unit.
    w[1] = stored(fire + (g[0] + g[2]) / by[1]);
    let resisting = b[1] * f * tenth + g[1] + e[1];
    for k in 0..KINDS {
        p[k] += 1.0;
        r[k] = stored(resisting / f64::from(rules.resistance_divisors[k]) + f64::from(r[k]) + 1.0);
    }
    // A vision's mark (`+0x14` bit `0x200000`, `0x57B68D`–`0x57B6DE`).
    if base.vision {
        p[2] += VISION_MAGIC_RISE;
        for (factor, times) in r.iter_mut().zip(VISION_RESISTANCE_TIMES) {
            *factor *= times;
        }
    }
    // The Daemon's forms' rise of a second multiplier, before the effects' loop.
    for effect in effects {
        if let Some((kind, rise)) = form_rise(effect, rules) {
            w[kind] = stored(f64::from(w[kind]) + rise);
        }
    }
    // The effects (`0x5796A0`, #651), after the items, before the skills. The attack speed is a
    // whole number of the stats by then (`+0x3C`).
    let mut cast = cast_speed(base.id);
    for effect in effects {
        let kind = |first: u32| usize::try_from(effect.id.checked_sub(first)?).ok();
        match effect.id {
            effects::ATTACK => attack_times += effect.value,
            effects::DEFENCE => {
                defence_times += effect.value;
                if defence_times < LEAST_DEFENCE_TIMES {
                    defence_times = LEAST_DEFENCE_TIMES;
                }
            }
            3..=6 => {
                if let Some(kind) = kind(effects::DAMAGE) {
                    p[kind] += effect.value;
                }
            }
            effects::DAMAGE_OF => {
                if let Some(times) = usize::try_from(effect.whole)
                    .ok()
                    .and_then(|kind| p.get_mut(kind))
                {
                    *times += effect.value;
                }
            }
            7..=10 => {
                if let Some(kind) = kind(effects::RESISTANCE) {
                    resistance[kind] += effect.value;
                }
            }
            effects::SPEEDS | effects::QUICKENS => {
                speed = quickened(speed, f64::from(effect.value));
                pace = quickened(pace, f64::from(effect.value));
                if effect.id == effects::SPEEDS {
                    cast = quickened(cast, f64::from(effect.value));
                }
            }
            effects::SLOWS => {
                let whole = effect.whole as f32;
                speed -= whole;
                pace -= whole;
                cast -= whole;
            }
            effects::SHIELDS if effect.value > f32::EPSILON => {
                defence_times = stored(100.0 / f64::from(effect.value) * f64::from(defence_times));
            }
            effects::KEPT if effect.art == crate::set_bonuses::KEPT_ART => {
                attack_times += effect.value;
                defence_times = (defence_times + effect.value).max(LEAST_DEFENCE_TIMES);
            }
            effects::FIRE => {
                let whole = effect.whole as f32;
                damage[1][0] += whole;
                damage[1][1] += whole;
            }
            _ => {}
        }
    }
    // On a mount, `A`'s multiplier times the riding skill's curve at its level and one, plus a
    // half, in hundredths (`0x57C549` to `0x57C634`): 0.675 without the skill, 1.005 at 30.
    if holds.mounted {
        let riding = skills
            .iter()
            .find(|&&(skill, _)| skill == RIDING)
            .map_or(0, |&(_, at)| at.min(255));
        attack_times = stored(
            (per_cent(rules.riding, riding + 1) + 0.5) * f64::from(attack_times) * HUNDREDTH,
        );
    }
    if let Some(turns) = effects.iter().find(|effect| effect.id == effects::TURNS) {
        turn_damage(&mut damage, turns);
    }
    // The skills' parts of the multipliers, each slot's per cent a hundredth to its array.
    let curves = &rules.curves;
    let mut weapon_speed = 0.0;
    for &(skill, at) in skills {
        // An arts' skill of the flag 1 whose list holds the art of the bar's right selected slot:
        // the casts' rate by the ranged combat's speed curve at its level, truncated
        // (`0x565DC0`).
        if holds.art.is_some_and(|art| arts::raises_casts(skill, art))
            && let Some([_, speed]) = curves.weapon(RANGED_COMBAT)
        {
            cast += curve(speed, at).trunc();
        }
        match skill {
            // To every kind of the second multipliers (`0x5662C9`).
            2 => w = w.map(|times| raised(times, curve(curves.damage, at))),
            // To every kind of the spells' multipliers (`0x566070` at `0x566479`).
            14 => s = s.map(|times| raised(times, curve(curves.magic, at))),
            8 => {
                attack_times = raised(attack_times, curve(curves.attack, at));
                defence_times = raised(defence_times, curve(curves.defence, at));
            }
            9 => {
                let parry = if holds.shield {
                    curves.parry_shield
                } else {
                    curves.parry
                };
                defence_times = raised(defence_times, curve(parry, at));
            }
            11 => {
                for (factor, triple) in r.iter_mut().zip(curves.resistances) {
                    *factor = raised(*factor, curve(triple, at));
                }
                // And the pace by a fifth curve, truncated (`0x5681E1`).
                pace = (pace + curve(curves.pace, at)).trunc();
            }
            // A weapon skill whose test what it holds passes: `A`'s multiplier by its first curve,
            // the attack speed by its second, each truncated (`0x566070`'s cases, #4356).
            skill
                if let Some([attack, speed]) =
                    curves.weapon(skill).filter(|_| holds.trains(skill)) =>
            {
                attack_times = raised(attack_times, curve(attack, at));
                weapon_speed += curve(speed, at).trunc();
            }
            _ => {}
        }
    }
    // Each array held at 0 (`0x57CF03`, `0x57CFFD`, `0x57D061`, `0x57CF67`).
    let [p, w, s, r] = [p, w, s, r].map(|array| array.map(|times| times.max(0.0)));
    // The attack record multiplies each end by `P_k + W_k`, the sum on the unit, where it is not
    // 1, and each resistance by `R_k` where it is not 1 (`0x569E9C`–`0x569EE5`); the balance's
    // factors come at the strike's resolution (`Blow::balance`).
    let times = |value: f32, by: f64| {
        let value = value.max(0.0);
        if by == 1.0 {
            value
        } else {
            stored(f64::from(value) * by)
        }
    };
    for (k, ends) in damage.iter_mut().enumerate() {
        let by = f64::from(p[k]) + f64::from(w[k]);
        *ends = ends.map(|end| times(end, by));
    }
    for (value, factor) in resistance.iter_mut().zip(r) {
        *value = times(*value, f64::from(factor));
    }
    let multipliers: [f32; KINDS] = std::array::from_fn(|k| p[k] + w[k]);
    let spells: [f32; KINDS] = std::array::from_fn(|k| p[k] + s[k]);
    let resistance_factors = r;
    // The attributes' parts after the items' (`0x5796A0`), each held at 0 and above.
    let part =
        |[t0, t1]: [f32; 2]| f64::from(a[0]) * f64::from(t0) + f64::from(a[2]) * f64::from(t1);
    let attack = raised(attack, stored(part([ATTACK[0], ATTACK[1]]))).max(0.0);
    let defence = raised(defence, stored(part([DEFENCE[0], DEFENCE[1]]))).max(0.0);
    // The attack record (`0x568D70`) truncates the product of the two floats, exact at 53 bits.
    let multiplied = |value: f32, times: f32| {
        let times = times.max(0.0);
        if times == 1.0 {
            value
        } else {
            to_f32(whole_f64(f64::from(value) * f64::from(times)))
        }
    };
    // An item above its holder's level and skill lowers its speeds (`0x57C6BB`, `0x579FBF`,
    // `0x57CA0A`; #844): the highest level of its weapons the attack speed, the armour's least
    // factor its pace, each item's level its game's where it knows it (#3080); not the casts'
    // speed (docs/decisions/fight.md, "Clips' rate not lowered by an item above its holder").
    let level_of = |index: usize, item: &ItemValues| match holds.levels.get(index) {
        Some(&known) if known > 0 => known,
        _ => item_level(item, rules),
    };
    let skill_level = |id: u8| {
        skills
            .iter()
            .find(|&&(skill, _)| skill == id)
            .map_or(0, |&(_, at)| at)
    };
    let v = level;
    let mut speed = (speed + weapon_speed).trunc();
    let weapons = holds
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| slows_hands(item.class))
        .map(|(index, item)| level_of(index, item))
        .max()
        .unwrap_or(0);
    if let Some(factor) = shortfall(weapons, v, skill_level(holds.skill())) {
        speed = to_f32(whole_f64(f64::from(speed) * factor));
    }
    let armour = holds
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| slows(item.class))
        .filter_map(|(index, item)| {
            armour_slowing(level_of(index, item), item.scale, v, skill_level(11))
        })
        .fold(1.0_f32, f32::min);
    if armour < 1.0 {
        pace = (pace * armour).trunc();
    }
    // The night form's speeds, after the skills (`0x57CA23`).
    let slows = if base.night { NIGHT_SLOWS } else { 0.0 };
    // The three speeds held within their bounds; the Dwarf burrowed stands, his pace 0 at every
    // update after them (`0x56377E`).
    let faster = holds.sets.faster();
    let pace = if effects
        .iter()
        .any(|effect| effect.id == crate::spells::BURROWED)
    {
        0.0
    } else if base.horse_pace.is_some() {
        bounded_horse_pace(pace - slows, faster)
    } else {
        bounded(pace - slows, base.id, (faster, true))
    };
    Combat {
        attack: multiplied(attack, attack_times),
        defence: multiplied(defence, defence_times),
        damage,
        resistance,
        // The defender's damping of the difficulty itself (`0x56C7DE` to `0x56C8E5`).
        damping: base
            .damping
            .map(|by_difficulty| by_difficulty[rules.of.index()]),
        // As its getter reads it, held at the plain most whatever the flag (`0x58505F`).
        speed: bounded(speed - slows, base.id, (faster, false)).min(SPEED_MOST),
        pace,
        multipliers,
        resistance_factors,
        spells,
        cast: bounded(cast - slows, base.id, (faster, false)),
        attributes: a,
        attribute_blue,
        attack_factor: attack_times,
        defence_factor: defence_times,
        attack_base: attack,
        defence_base: defence,
    }
}

/// The most of a creature's stored speeds, the attack speed, the casts' rate and the pace, and
/// the most with the set's flag [`crate::set_bonuses::FASTER`] (`0x57D14E`–`0x57D1AD`).
pub const SPEED_MOST: f32 = 220.0;
pub const SPEED_MOST_FASTER: f32 = 260.0;
/// The most of a horse's stored pace (`+0x40`), and with the set's flag
/// [`crate::set_bonuses::FASTER`] (`0x57D176`).
pub const HORSE_PACE_MOST: f32 = 380.0;
pub const HORSE_PACE_MOST_FASTER: f32 = 420.0;
/// The least of a creature's three speeds, and the Wood Elf's, the type 5's (`0x57D1B1`–`0x57D1DF`,
/// `0x57D299`–`0x57D2B6`).
pub const SPEED_LEAST: f32 = 100.0;
pub const SPEED_LEAST_WOOD_ELF: f32 = 80.0;

/// A horse's stored pace (`+0x40`) held within its bounds at the end of the recomputation
/// (`0x57D176`, `0x57D1B1`–`0x57D1DF`; docs/re/fight.md, "The speeds' bounds"): held at
/// [`HORSE_PACE_MOST`] (`380`), or [`HORSE_PACE_MOST_FASTER`] (`420`) with the set's flag
/// (`faster`), and at least [`SPEED_LEAST`] (`100`).
pub fn bounded_horse_pace(value: f32, faster: bool) -> f32 {
    let cap = if faster {
        HORSE_PACE_MOST_FASTER
    } else {
        HORSE_PACE_MOST
    };
    value.min(cap).max(SPEED_LEAST)
}

/// A creature of type `id`'s stored speed `value` held within its bounds at the end of the
/// recomputation (`0x57D148`–`0x57D2B6`; docs/re/fight.md, "The speeds' bounds"): above
/// [`SPEED_MOST`] it becomes that, or with the set's flag (`faster`) above [`SPEED_MOST_FASTER`]
/// that, a `pace` above [`SPEED_MOST`] becoming [`SPEED_MOST_FASTER`] with the flag; then at
/// least [`SPEED_LEAST_WOOD_ELF`] for the type 5 and [`SPEED_LEAST`] for any other. A horse's
/// pace is held by [`bounded_horse_pace`] instead.
pub fn bounded(value: f32, id: u32, (faster, pace): (bool, bool)) -> f32 {
    let capped = if !faster {
        value.min(SPEED_MOST)
    } else if pace && value > SPEED_MOST {
        SPEED_MOST_FASTER
    } else {
        value.min(SPEED_MOST_FASTER)
    };
    let least = if id == 5 {
        SPEED_LEAST_WOOD_ELF
    } else {
        SPEED_LEAST
    };
    capped.max(least)
}

/// The double 0.01 by which the pace's factor takes an armour's template's scale (`0x890F58`).
pub(super) const PACE_PER_CENT: f64 = 0.01;

/// Whether an item of category `category` slows a creature's attack speed when its level exceeds
/// the holder's level and weapon skill (`0x57C6BB`): weapons (5) and category 27.
pub fn slows_hands(category: u8) -> bool {
    matches!(category, 5 | 27)
}

/// The factor of an item's level `required` short of its holder's level `level` and its skill's
/// level `skill` (`0x57C6BB`, `0x579FBF`): `((s + v + 9)/(R + 9))²` on the x87 unit, none where
/// `R` is 0 or within `v + s`.
pub fn shortfall(required: u32, level: u32, skill: u32) -> Option<f64> {
    let has = level + skill;
    (required != 0 && required > has).then(|| {
        let ratio = (f64::from(has) + 9.0) / (f64::from(required) + 9.0);
        ratio.powf(2.0)
    })
}

/// The pace factor of an armour item of level `required` and template scale `scale` worn by a
/// creature of level `level` with armour lore `armour_lore` (`0x579FBF`, `0x57CA0A`):
/// `1 − (1 − q) · scale · 0.01` stored as `f32` where `scale` lies in `1..1000` and `required`
/// exceeds `level + armour_lore`; none otherwise.
pub fn armour_slowing(required: u32, scale: u32, level: u32, armour_lore: u32) -> Option<f32> {
    if !(1..1000).contains(&scale) {
        return None;
    }
    let q = shortfall(required, level, armour_lore)?;
    Some(stored(1.0 - (1.0 - q) * f64::from(scale) * PACE_PER_CENT))
}

/// The own level of an item of the values `values`, the byte `+0x19` that the client works out
/// for every record as it loads the items and for every item it makes (the level it asks of its
/// holder is `+0x14`, worked out from it; #1303)
/// (`0x5D3AB0`; #844): its damage's worth `D`, the mean of the four kinds' least and most summed,
/// or their most where every least is 0; `T`, `D` and its resistances, at least 1, times 100
/// over its template's scale where it has one; then `(T − SpawnWeaponMin)`, at least 1, times 100
/// over `SpawnWeaponMax − SpawnWeaponMin`, rounded, held from 1 to 255. The original raises it to
/// its sockets' items' highest (`0x5C0810`), which `opensacred-game` does of the item's own values
/// and passes to the speeds as [`Holds::levels`] (#3080).
pub fn item_level(values: &ItemValues, rules: &Rules) -> u32 {
    own_level(values, rules.spawn_weapon)
}

/// A whole `x` as a bonus's short, held within it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a bonus's value, whole and held within a short"
)]
pub(super) fn short(x: f64) -> i16 {
    x.clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16
}

/// An item's own level ([`item_level`]) by the level's factor's ends `spawn` (`SpawnWeaponMin`,
/// `SpawnWeaponMax`).
pub fn own_level(values: &ItemValues, spawn: [f32; 2]) -> u32 {
    let least: f64 = values.damage.iter().map(|ends| f64::from(ends[0])).sum();
    let most: f64 = values.damage.iter().map(|ends| f64::from(ends[1])).sum();
    let worth = if values.damage.iter().all(|ends| ends[0] == 0.0) {
        most
    } else {
        (least + most) / 2.0
    };
    let resistances: f64 = values.resistance.iter().copied().map(f64::from).sum();
    let mut total = (worth + resistances).max(1.0);
    if values.scale > 0 {
        total = 100.0 * total / f64::from(values.scale);
    }
    let [least_worth, most_worth] = spawn.map(f64::from);
    let x = (total - least_worth).max(1.0) * 100.0 / (most_worth - least_worth);
    whole_f64(x + 0.5).clamp(1, 255)
}

/// The skill whose level lessens the shortfall of a creature's weapon's level (`0x578ED0(0)`;
/// #844), by the class of what it holds `class` (`0x546F80`) and its weapons `wielded`: 6 for
/// two weapons (the class 8), 13 for the class 10 or a right hand's family 10, 24 unarmed (the
/// class 0), 4 for a weapon of a family below 5 or 10, 5 for one of the families 5, 6 and 22, 3
/// for one of 21, 23 and 24, 7 for a ranged one ([`crate::equipment::RANGED`]), else none (0). A single
/// choice, where the skills' parts each take their own test ([`Holds::trains`]).
pub fn weapon_skill(class: u8, wielded: &Wielded) -> u8 {
    match class {
        TWO_WEAPONS_CLASS => 6,
        STAFF_CLASS => 13,
        _ if wielded.right == Some(10) => 13,
        0 => 24,
        _ if wielded.family(|f| f < 5 || f == 10) => 4,
        _ if wielded.family(|f| matches!(f, 5 | 6 | 22)) => 5,
        _ if wielded.family(|f| matches!(f, 21 | 23 | 24)) => 3,
        _ if wielded
            .weapons
            .iter()
            .any(|(_, kind)| crate::equipment::RANGED.contains(kind)) =>
        {
            7
        }
        _ => 0,
    }
}

/// The weapon types whose gun's shot plays at [`SLOWER_GUN`] of its rate (`0x4DCD0F`–`0x4DCD64`):
/// the musket 1849 among them.
pub const SLOWER_GUNS: [u32; 4] = [1849, 1853, 1854, 1857];
/// The factor of [`SLOWER_GUNS`]' shots' rate (the float at `0x890820`).
pub const SLOWER_GUN: f32 = 0.8;
/// The weapon type whose gun's shot plays at [`SLOW_GUN`] of its rate (`0x4DCD0F`–`0x4DCD64`).
pub const SLOW_GUN_TYPE: u32 = 1856;
/// The factor of [`SLOW_GUN_TYPE`]'s shots' rate (the float at `0x890D98`).
pub const SLOW_GUN: f32 = 0.9;

/// The rate of a shot's clip by its shooter's attack speed over 100 `speed` (`0x4DCB80`, its
/// start `0x4DCCF7`–`0x4DCD64`; docs/re/fight.md, "The archers"): times its shots'
/// chain `chain`, or for a gun of the weapon type `gun` no chain and the type's own factor,
/// [`SLOWER_GUN`] or [`SLOW_GUN`], else 1.
pub fn shot_rate(speed: f32, chain: f32, gun: Option<u32>) -> f32 {
    match gun {
        Some(kind) if SLOWER_GUNS.contains(&kind) => speed * SLOWER_GUN,
        Some(SLOW_GUN_TYPE) => speed * SLOW_GUN,
        Some(_) => speed,
        None => speed * chain,
    }
}

/// The attribute that an item's bonus of `effect` (the low 16 bits of its effect) raises
/// (`0x5796A0`): 815 to 820 the attributes `a0`, `a2`, `a1`, `a3`, `a4`, `a5` in turn.
pub(super) fn attribute_of(effect: u32) -> Option<usize> {
    let at = usize::try_from((effect & 0xFFFF).checked_sub(815)?).ok()?;
    [0, 2, 1, 3, 4, 5].get(at).copied()
}

/// The speeds that the arts of a creature of `base` at level `level` regenerate at, holding
/// `holds` with `skills` and `rules` (`0x5796A0`, `0x566070` case `0xC`, [`arts::Speeds::of`];
/// docs/re/arts.md, "The regeneration"): its items' bonuses 813 and 814 (`0x32D`, `0x32E`), its
/// sets' spell regeneration, its [`MEDITATION`] (skill 12) slots, and its attributes
/// `MagicRegen` (4) and `PhysicalRegen` (3), grown by its level and raised by its items' and
/// sets' (as [`combat()`]'s, held at 0 and above); without the effect `0xB`
/// ([`arts_speeds_with`]).
pub fn arts_speeds(
    base: &Base,
    level: u32,
    holds: &Holds,
    skills: &[(u8, u32)],
    rules: &Rules,
) -> arts::Speeds {
    arts_speeds_with(base, level, holds, skills, &[], rules)
}

/// [`arts_speeds`] with the creature's effects `effects` (`0x5796A0` at `0x57C338`–`0x57C6AF`,
/// `0x566070` case `0xC`; docs/re/arts.md, "The regeneration"): each effect 11 adds its value to
/// both speeds, then each slot of [`MEDITATION`] (skill 12) adds its curve's hundredth to the
/// spells' speed before the attributes' factors.
pub fn arts_speeds_with(
    base: &Base,
    level: u32,
    holds: &Holds,
    skills: &[(u8, u32)],
    effects: &[Effect],
    rules: &Rules,
) -> arts::Speeds {
    let (mut speeds, a) = regeneration_values(base, level, holds);
    for effect in effects.iter().filter(|e| e.id == effects::ARTS_SPEED) {
        speeds[0] += effect.value;
        speeds[1] += effect.value;
    }
    for &(_, at) in skills.iter().filter(|&&(skill, _)| skill == MEDITATION) {
        speeds[0] = raised(speeds[0], curve(rules.curves.meditation, at));
    }
    arts::Speeds::of(speeds, a[4], a[3], base.id)
}

/// The attributes `MagicRegen` (4) and `PhysicalRegen` (3) of a creature of `base` at level
/// `level` holding `holds`, as [`arts_speeds`] takes them: what a combo's speed is made of
/// (`combos::Combo::speed_of`).
pub fn regenerations(base: &Base, level: u32, holds: &Holds) -> (f32, f32) {
    let (_, a) = regeneration_values(base, level, holds);
    (a[4], a[3])
}

/// The pre-attribute regeneration speeds (`+0xEE`, `+0xF2`: 1.0 plus items' bonuses 813 and 814
/// through [`raised`] and sets' `arts_speed`) and the six attributes grown by the level and
/// raised by the items' and sets', held at 0 and above (`0x5796A0` at `0x579A18`–`0x57AE80`).
pub(super) fn regeneration_values(base: &Base, level: u32, holds: &Holds) -> ([f32; 2], [f32; 6]) {
    let grown: [u32; 6] =
        std::array::from_fn(|i| grown_by(base.attribute(i), level) + u32::from(base.extras[i]));
    let mut speeds = [1.0_f32, 1.0_f32];
    let mut attribute_bonuses = holds.sets.attributes;
    for item in &holds.items {
        for bonus in item.bonuses.iter().filter(|bonus| bonus.holds(base.id)) {
            let value = bonus.value(grown);
            match bonus.effect & 0xFFFF {
                813 => speeds[0] = raised(speeds[0], value),
                814 => speeds[1] = raised(speeds[1], value),
                effect if let Some(attribute) = attribute_of(effect) => {
                    attribute_bonuses[attribute] += value.trunc();
                }
                _ => {}
            }
        }
    }
    // The sets' spells' regeneration speed (`0x57AE80` → `0x571710`: sets 24, 25 and 65).
    speeds[0] += holds.sets.arts_speed;
    let a = std::array::from_fn(|i| (to_f32(grown[i]) + attribute_bonuses[i]).max(0.0));
    (speeds, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horse_pace_seeds_from_w0_applies_effects_and_caps_at_380_or_420() {
        // docs/re/horses.md, "The price and the horse data" (`0x579A31`–`0x579AD1`);
        // docs/re/fight.md, "The speeds' bounds" (`0x57D176`).
        assert_eq!(bounded_horse_pace(50.0, false), SPEED_LEAST);
        assert_eq!(bounded_horse_pace(200.0, false), 200.0);
        assert_eq!(bounded_horse_pace(380.0, false), HORSE_PACE_MOST);
        assert_eq!(bounded_horse_pace(400.0, false), HORSE_PACE_MOST);
        assert_eq!(bounded_horse_pace(400.0, true), 400.0);
        assert_eq!(bounded_horse_pace(450.0, true), HORSE_PACE_MOST_FASTER);

        let rules = Rules::default();
        let horse = Base {
            id: 550,
            attributes: [15, 15, 15, 15, 15, 15],
            horse_pace: Some(220),
            ..Base::default()
        };
        assert_eq!(combat(&horse, 1, Holds::default(), &[], &rules).pace, 220.0);
        // Slow effect subtracts from `w0` pace rather than being overwritten.
        let slow = [Effect {
            id: effects::SLOWS,
            whole: 30,
            value: 0.0,
            art: 0,
            level: 0,
        }];
        assert_eq!(
            combat_with(&horse, 1, Holds::default(), &[], &slow, &rules).pace,
            190.0
        );
        // Night-form subtraction still applies before `bounded_horse_pace`.
        let night_horse = Base {
            night: true,
            ..horse
        };
        assert_eq!(
            combat(&night_horse, 1, Holds::default(), &[], &rules).pace,
            220.0 - NIGHT_SLOWS
        );
        // Haste effect scales `w0` and caps at 380, or 420 with set 51 (`FASTER`).
        let quick = [Effect {
            id: effects::SPEEDS,
            whole: 0,
            value: 2.0,
            art: 0,
            level: 0,
        }];
        let worn = |flags| Holds {
            sets: crate::set_bonuses::Stats {
                flags,
                ..crate::set_bonuses::Stats::default()
            },
            ..Holds::default()
        };
        assert_eq!(
            combat_with(&horse, 1, worn(0), &[], &quick, &rules).pace,
            HORSE_PACE_MOST
        );
        assert_eq!(
            combat_with(
                &horse,
                1,
                worn(crate::set_bonuses::FASTER),
                &[],
                &quick,
                &rules
            )
            .pace,
            HORSE_PACE_MOST_FASTER
        );
        // Burrowed still forces pace to 0.
        let burrowed = [Effect::new(crate::spells::BURROWED, 0.0)];
        assert_eq!(
            combat_with(&horse, 1, Holds::default(), &[], &burrowed, &rules).pace,
            0.0
        );
    }

    #[test]
    fn set_24_and_festive_sets_read_pre_item_and_prior_set_attributes() {
        use crate::drops::Difficulty;
        use crate::set_bonuses::{Worn, stats};

        let rules = Rules::default();
        let base = Base {
            id: 2,
            attributes: [40, 30, 0, 0, 0, 0],
            ..Base::default()
        };
        let item_bonus = |effect, value| Bonus {
            effect,
            value,
            ..Bonus::default()
        };
        // Item granting +50 Str (815) and +50 Con (817), which 0x57B09B adds AFTER 0x57AE80 sets.
        let attr_item = ItemValues {
            bonuses: [
                item_bonus(815, 50),
                item_bonus(817, 50),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
            ],
            ..ItemValues::default()
        };

        // 1. Set 24@5 (`StrengthPart(40%)` on Bronze) with lower set 8@3 (+10 Str) and higher set
        // 55@6 (+10 Str): reads a0 = 40 + 10 = 50 -> adds floor(50 * 40 / 100) = 20 to base
        // physical damage (excluding item +50 and set 55's +10), while final `attributes[0]` is
        // 40 + 50 + 10 + 10 = 110.
        let worn_24 = Worn::of([
            (1, 8),
            (2, 8),
            (3, 8),
            (10, 24),
            (11, 24),
            (12, 24),
            (13, 24),
            (14, 24),
            (20, 55),
            (21, 55),
            (22, 55),
            (23, 55),
            (24, 55),
            (25, 55),
        ]);
        let holds_24 = Holds {
            weapon: true,
            items: vec![attr_item],
            sets: stats(&worn_24, Difficulty::Bronze, false),
            ..Holds::default()
        };
        let out_24 = combat(&base, 1, holds_24, &[], &rules);
        assert_eq!(out_24.attributes[0], 110.0);
        let base_phys_min = out_24.damage[0][0] / out_24.multipliers[0];
        let base_phys_max = out_24.damage[0][1] / out_24.multipliers[0];
        assert!(
            (base_phys_min - 20.0).abs() < 1e-4 && (base_phys_max - 20.0).abs() < 1e-4,
            "base_phys={base_phys_min}..{base_phys_max}"
        );

        // 2. Festive set 33@3 with lower set 8@3 (+10 Str, +8 Con) and higher set 55@6 (+10 Str):
        // reads a0 = 50 -> damage [25, 50], a1 = 38 -> base resistance 38 (excluding item +50/+50
        // and set 55's +10), while final attributes include item +50/+50 and set 55's +10.
        let worn_33 = Worn::of([
            (1, 8),
            (2, 8),
            (3, 8),
            (10, 33),
            (11, 33),
            (12, 33),
            (20, 55),
            (21, 55),
            (22, 55),
            (23, 55),
            (24, 55),
            (25, 55),
        ]);
        let holds_33 = Holds {
            weapon: true,
            items: vec![attr_item],
            sets: stats(&worn_33, Difficulty::Bronze, false),
            ..Holds::default()
        };
        let out_33 = combat(&base, 1, holds_33, &[], &rules);
        assert_eq!((out_33.attributes[0], out_33.attributes[1]), (110.0, 88.0));
        // Fire (kind 1) has `a2 = 0`, so flat resistance before `resistance_factors[1]` is `a1 = 38`.
        let fire_min = out_33.damage[1][0] / out_33.multipliers[1];
        let fire_max = out_33.damage[1][1] / out_33.multipliers[1];
        let fire_res = out_33.resistance[1] / out_33.resistance_factors[1];
        assert!(
            (fire_min - 25.0).abs() < 1e-4 && (fire_max - 50.0).abs() < 1e-4,
            "fire damage={fire_min}..{fire_max}"
        );
        assert!((fire_res - 38.0).abs() < 1e-4, "fire_res={fire_res}");
    }

    #[test]
    fn set_46_pace_curve_runs_before_set_51_pace_multiplier() {
        use crate::drops::Difficulty;
        use crate::set_bonuses::{Worn, stats};

        let rules = Rules::default();
        let mage = Base {
            id: 3,
            ..Base::default()
        };
        let worn = Worn::of([
            (1, 46),
            (2, 46),
            (3, 46),
            (4, 46),
            (5, 51),
            (6, 51),
            (7, 51),
            (8, 51),
        ]);
        // On Silver (default base pace 130): (130 + 3.745 -> 133) * 1.541 = 204.95 -> 204 (not 203).
        let silver = Holds {
            sets: stats(&worn, Difficulty::Silver, false),
            ..Holds::default()
        };
        assert_eq!(combat(&mage, 40, silver, &[], &rules).pace, 204.0);

        // On Gold with a -30 pace item (base pace 100): (100 + 3.745 -> 103) * 1.9205 = 197.81 -> 197 (not 195).
        let slow_item = ItemValues {
            bonuses: [
                Bonus {
                    effect: 812,
                    value: -30,
                    ..Bonus::default()
                },
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
            ],
            ..ItemValues::default()
        };
        let gold = Holds {
            items: vec![slow_item],
            sets: stats(&worn, Difficulty::Gold, false),
            ..Holds::default()
        };
        assert_eq!(combat(&mage, 40, gold, &[], &rules).pace, 197.0);
    }

    #[test]
    fn kept_boon_effect_40_clamps_defence_multiplier_to_least() {
        let rules = Rules::default();
        let base = Base {
            id: 2,
            attributes: [20; 6],
            ..Base::default()
        };
        // Item 810 of -200 drops defence_times from 1.0 to -1.0; kept boon adds +0.7 -> -0.3 -> clamped to 0.01.
        let penalty = ItemValues {
            bonuses: [
                Bonus {
                    effect: 810,
                    value: -200,
                    ..Bonus::default()
                },
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
                Bonus::default(),
            ],
            ..ItemValues::default()
        };
        let holds = Holds {
            items: vec![penalty],
            ..Holds::default()
        };
        let kept = Effect {
            art: crate::set_bonuses::KEPT_ART,
            ..Effect::new(effects::KEPT, 0.7)
        };
        let out = combat_with(&base, 1, holds, &[], &[kept], &rules);
        assert_eq!(out.defence_factor, LEAST_DEFENCE_TIMES);
        // Positive set `defence_times` raises `defence_factor` (`combat_with` adds `sets.defence_times`).
        let raised = combat_with(
            &base,
            1,
            Holds {
                sets: crate::set_bonuses::Stats {
                    defence_times: 0.25,
                    ..Default::default()
                },
                ..Holds::default()
            },
            &[],
            &[],
            &rules,
        );
        assert!((raised.defence_factor - 1.25).abs() < 1e-6);
    }
}
