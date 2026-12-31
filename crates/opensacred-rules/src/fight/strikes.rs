//! A strike's resolution (docs/re/fight.md, "A strike's resolution"): what it takes ([`Blow`]),
//! its weighing and chance ([`weighed`], [`hit_chance`]), its damage's rolls ([`roll_damage`],
//! [`strike`], [`damage`]), the poison it gives ([`poisons`], [`Poison`]), what the damage takes
//! ([`taken`]) and its rare effects ([`open_wound`], [`scald`]).

use super::*;

/// The kind of a hit's record (`+0x14`; docs/re/fight.md, "The strikes' kinds"), which the
/// resolution `0x56B130` asks for the hit's roll and the thrown item's damages.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Kind {
    /// 0: the attack action's plain hit, a creature's melee, a plain arrow, a gun's shot, the
    /// spells', the traps' and the effects' objects, the effects' ticks, the trample's knocks, the
    /// Vampiress's bite 1030 and her 1032 at its landing and the Dwarf's cannon 1087; the plain
    /// hit's roll (`0x56C0C7`).
    #[default]
    Plain,
    /// 1: a combat art's strike of an executor's, a bow art's arrow at its hit, the Daemon's blast
    /// 1168 and the horse's strike at a big creature; the arts' roll, or none with no art in play
    /// (`0x56BF84`).
    Art,
    /// 2: the blow of a creature that the Dwarf's 1083 throws, at what it meets (`0x44F17A`).
    Flung,
    /// 3: a thrown item's (the Gladiator's 1013, a creature's dagger, `0x44E53F`), its own
    /// damages taking the place of the four that the attacker's record rolled (`0x56BC81`), so
    /// that they take neither the record's raises (the survival's, `0x56A50F`) nor the fixed
    /// damages' (`0x56C156`).
    Hurled([f32; 4]),
    /// `0xFF`: set 58's kill of a creature that would flee its bearer (`0x4E10DA`).
    StruckDown,
}

impl Kind {
    /// The thrown item's own damages of a record of the kind 3 ([`Kind::Hurled`]).
    pub fn hurled(self) -> Option<[f32; 4]> {
        match self {
            Self::Hurled(damages) => Some(damages),
            _ => None,
        }
    }

    /// Whether a death by it marks the struck one: its record's kind is not 0 (`0x532AF5`).
    pub fn marks(self) -> bool {
        self != Self::Plain
    }
}

/// The second word of a hit's record (`+0x18`; docs/re/fight.md, "The strikes' kinds").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Word {
    /// 0: a strike of no effect's tick.
    #[default]
    None,
    /// 17: an effect's tick, the poison's own strike (`0x5607C3`; #1354), which meets no
    /// resistance (`0x56B6AA`), leeches nothing (`0x5708DA`) and poisons no more (`0x56DFB3`).
    Tick,
    /// 18: the Daemon's burn 62's own strike (`0x56387E`), which meets resistances (`0x56B6AA`
    /// skips 17 alone) and triggers neither poison 30 (`0x56DFBF`) nor sets 27 and 31's effect 38
    /// (`0x56E093`).
    Burn,
    /// `0xFF`, beside the kind `0xFF` ([`Kind::StruckDown`], `0x4E10DA`).
    StruckDown,
}

impl Word {
    /// Whether it is an effect's tick, of the second word 17 ([`Word::Tick`]).
    pub fn ticks(self) -> bool {
        self == Self::Tick
    }

    /// Whether its second word is 17 ([`Word::Tick`]) or 18 ([`Word::Burn`]), both skipped by
    /// poison 30 (`0x56DFB3`, `0x56DFBF`) and sets 27 and 31's effect 38 (`0x56E08A`, `0x56E093`).
    pub fn skips_dot_triggers(self) -> bool {
        matches!(self, Self::Tick | Self::Burn)
    }
}

/// How a hit's roll is asked (`0x56B130`; docs/re/fight.md, "A strike's resolution").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    /// It lands without a roll.
    Sure,
    /// The plain hit's roll (`0x56C0C7`).
    Plain,
    /// The arts' roll of the art's level in play (`0x56BF84`).
    Art(u32),
}

/// Fixed damages of a strike where at least one truncated component is non-zero (`0x56B939`):
/// fixed damages that all truncate to 0 resolve as the attacker's own strike (`0x56B1B9`, #1856).
pub fn fixed_damages(fixed: Option<[f32; 4]>) -> Option<[f32; 4]> {
    fixed.filter(|damages| damages.iter().any(|damage| damage.trunc() != 0.0))
}

/// Whether a strike's record carries a weapon (category 5) for stun weighing (`0x56D47C`,
/// `0x56D4D1`–`0x56D678`; docs/re/fight.md, "The rare effects"): hurled items always carry one,
/// flung creatures never do, and plain/art/struck-down hits carry one when the striker `wields` a
/// weapon and the hit is neither an object's strike, nor a tick, nor fixed damages.
pub fn carries_weapon(
    kind: Kind,
    word: Word,
    fixed: Option<[f32; 4]>,
    object: bool,
    wields: bool,
) -> bool {
    match kind {
        Kind::Hurled(_) => true,
        Kind::Flung => false,
        Kind::Plain | Kind::Art | Kind::StruckDown => {
            wields && !object && !word.ticks() && fixed_damages(fixed).is_none()
        }
    }
}

/// How a hit's roll is asked (`0x56B130`): sure for fixed damages (`0x56B939`), plain hit roll
/// for [`Kind::Plain`] (`0x56C0C7`), art hit roll for any other kind with an `art` level in play,
/// else sure (`0x56BF84`).
pub fn landing(kind: Kind, fixed: Option<[f32; 4]>, art: Option<u32>) -> Landing {
    if fixed_damages(fixed).is_some() {
        return Landing::Sure;
    }
    match (kind, art) {
        (Kind::Plain, _) => Landing::Plain,
        (_, Some(level)) => Landing::Art(level),
        (_, None) => Landing::Sure,
    }
}

/// Whether a hit qualifies as a melee strike that can trigger the Disarming skill (`0x4EA702`).
pub fn is_melee_disarm_strike(
    kind: Kind,
    word: Word,
    fixed: Option<[f32; 4]>,
    ranged: bool,
    object: bool,
) -> bool {
    !ranged
        && !object
        && !word.skips_dot_triggers()
        && fixed_damages(fixed).is_none()
        && matches!(kind, Kind::Plain | Kind::Art)
}

/// Applies per-hit defender resistance adjustments before rolling damage:
/// - poison ticks (`ticks == true`) meet no resistance (`0x56B6AA`, `0x56B929`; docs/re/fight.md,
///   "The poison", #3482);
/// - the Dwarf's steel (`pierces > 0`) scales physical resistance by `100 / pierces` (`0x56C723`).
pub fn adjust_defender_resistances(
    resistance: &mut [f32; KINDS],
    ticks: bool,
    pierces: Option<f32>,
) {
    if ticks {
        *resistance = [0.0; KINDS];
    }
    if let Some(pierces) = pierces.filter(|&value| value > 0.0) {
        resistance[0] *= 100.0 / pierces;
    }
}

/// Whether a creature takes another for a foe (`0x548F60`, `0x423580`; docs/re/fight.md,
/// "Sides"), each given as whether it stands on the heroes' side (a hero or a horse the hero
/// rides) and its [`crate::minds::Mind`]: hero-side vs creature by hostility to heroes, creature
/// vs creature by `hostile_to` XOR whether either is turned, hero-side vs hero-side never, and
/// always when either is neither hero-side nor a creature.
pub fn foe(
    striker: (bool, Option<&crate::minds::Mind>),
    struck: (bool, Option<&crate::minds::Mind>),
) -> bool {
    match (striker, struck) {
        ((true, _), (true, _)) => false,
        ((true, _), (false, Some(creature))) | ((false, Some(creature)), (true, _)) => {
            creature.hostile()
        }
        ((false, Some(one)), (false, Some(other))) => {
            one.hostile_to(other) != (one.turned || other.turned)
        }
        _ => true,
    }
}

/// Whether the caster of a spell's object or the shooter of a bolt, given as [`foe`] takes it,
/// is still in the world: a hero, or a creature with a mind (`0x5AB4ED`–`0x5AB508`;
/// docs/re/arts.md, "The objects' systems").
pub fn caster_here(caster: (bool, Option<&crate::minds::Mind>)) -> bool {
    caster.0 || caster.1.is_some()
}

/// Whether a spell's object or a bolt strikes `target`, of the caster `caster`, each given as
/// [`foe`] takes it (`0x5AB490` by `0x548F30`; docs/re/arts.md, "The objects' systems"): none
/// when the caster is gone ([`caster_here`]).
pub fn object_strikes(
    caster: (bool, Option<&crate::minds::Mind>),
    target: (bool, Option<&crate::minds::Mind>),
) -> bool {
    caster_here(caster) && foe(caster, target)
}

/// What a strike's resolution (`0x56B130`) takes besides its two sides' values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    /// The strike's factor (the event's `+0x1C`, [`scaled`]): its share of a series, an art's.
    pub share: f32,
    /// The exponent of its damage against the resistances ([`exponent`]).
    pub k: f32,
    /// The factor of each kind's rolled damage: the difficulty's `ProzDmg` for a creature's
    /// strike of no fixed damages at the hero, else 1 ([`weighed`], #620).
    pub rolled: f32,
    /// The factor of the sum by the attacker's level ([`weapons_factor`]), times its own factors:
    /// its sets' whole damage and an Underworld hunter's ([`crate::minds::HUNTERS_STRIKE`]).
    pub weapons: f64,
    /// The attacker's call of death's value (`crate::spells::DOOMED`), which multiplies the sum
    /// held at 1 where it is above 1 (`0x56D1D4`–`0x56D215`); 1 where it holds none.
    pub doom: f32,
    /// The guns' fall-off of its attacker's right hand and its left ([`Rules::gun_falloff`]),
    /// which multiply the sum after the doom in that order, each product stored as a float
    /// (`0x56D219`–`0x56D47A`): a shot's, or a `Rundum`'s, a `Hardhit`'s or an `Attacke`'s; 1
    /// for any other strike.
    pub falloff: [f64; 2],
    /// The most that the strike takes off a player's health: a creature's strike at the hero
    /// ([`Rules::player_cap`]), none else.
    pub cap: Option<f64>,
    /// The balance's factors of each kind's damage let through its resistance, `BalanceDmg` and
    /// `BalanceRes` ([`Rules`]'s), in that order (docs/re/fight.md, "A strike's resolution").
    pub balance: [f32; 2],
    /// The factor of each kind's damage let through its resistance: the hero's sets against the
    /// kind of the creature struck (`0x56CA85`…, `set_bonuses::Stats::against`, #1727), else 1.
    pub kinds: [f32; KINDS],
    /// The factor of each of the four damage words after the attack record and the fixed
    /// branch's raise ([`words_factor`]).
    pub words: f64,
    /// While the attacker's effect [`effects::KNOCKOUT`] lasts (its `+0x2B8` bit `0x20`), the
    /// [`knockout_value`] of the struck one, by which each word then takes a per cent; none
    /// otherwise.
    pub knockout: Option<u32>,
    /// The factor of the defender's physical resistance: the attacker's sets' flag
    /// `set_bonuses::CUTS_PHYSICAL` (`set_bonuses::Stats::physical_cut`, `0x56C825`), else 1.
    pub physical_cut: f64,
    /// The defender's effect 866 and its gold, which may pay the strike's damage
    /// ([`gold_for_health`], #1779), none where it has neither.
    pub gold: Option<(f32, u32)>,
    /// The attacker's stun's value and the balance's parameters of 862, which roll whether the
    /// strike stuns ([`stuns`], M18): none where the strike rolls none, not a weapon's or an art's
    /// shot.
    pub stun: Option<(f32, [f32; 3])>,
}

impl Default for Blow {
    /// A plain strike: every factor 1.
    fn default() -> Self {
        Self {
            share: 1.0,
            k: 1.0,
            rolled: 1.0,
            weapons: 1.0,
            doom: 1.0,
            falloff: [1.0; 2],
            cap: None,
            balance: [1.0; 2],
            kinds: [1.0; KINDS],
            words: 1.0,
            knockout: None,
            physical_cut: 1.0,
            gold: None,
            stun: None,
        }
    }
}

/// The factor of the defence of a creature in its defending clip, the slots 53 to 65, a parry's
/// or a script's (`0x56B96A`–`0x56B9A5`, #2487): its `D` doubles against a strike.
pub const PARRY_DEFENCE: f32 = 2.0;

/// The further factor of a hero's defence in its defending clip (`0x56B96A`–`0x56B9A5`, the
/// float at `0x89098C`; #3392): its `D` times [`PARRY_DEFENCE`] times this ([`Combat::defending`]).
pub const HERO_DEFENCE: f32 = 4.0;

/// The factor of each of a hero's four resistances in its defending clip (`0x56C6B4`–`0x56C70F`,
/// #3392; [`Combat::defending`]).
pub const HERO_RESISTANCE: f32 = 2.0;

/// The factor by which a strike weighs its defender's defence and resistances by the levels
/// `(attacker, defender)` (`0x56B787`–`0x56B935`, #2495): where the defender is a creature below
/// its attacker's level and the attacker above level 6, the factor of the levels ([`weighing`]) of
/// the defender's level against the attacker's, by the balance's `UnterExpAnteil`,
/// `UnterExpVoll` and `ObereEXPVoll`, at least 0.04; none else. Its branch above `ObereEXPVoll`,
/// `ObereEXPVoll/r`, no lower defender reaches.
pub fn levels_weighing((attacker, defender): (u32, u32), rules: &Rules) -> Option<f32> {
    if attacker <= 6 || defender >= attacker {
        return None;
    }
    let [_, anteil, voll, upper] = rules.experience;
    Some(weighing(defender, attacker, (anteil, voll, upper)))
}

/// The values of a strike between `attacker` and `defender` (`0x56B130`): a creature
/// striking the hero has its attack times `ProzAW` and its rolled damage times `ProzDmg` (each
/// kind's, as the attack record rolls it, [`roll_damage`], #620), and the exponent of the damage
/// `k = −log₂(1 − p)`, `p` half of 1 plus a hundredth of each level it has above the hero's; the
/// hero striking a creature meets its defence times `ProzAW` and its resistances times
/// `ProzRes`; between creatures (#630), as they are, with the exponent of the attacker's levels
/// above its defender's, as the resolution takes it for any attacker that is no player's (an id
/// above 16), and a creature's damage to the hero held at [`Rules::player_cap`] of its level.
/// A strike of `fixed` damages takes none of the three factors (`0x56B93B`, #4435).
/// `hero` tells which side is the hero's: the attacker's, the defender's or neither. The blow's
/// share and factor of the levels are 1, which the strike sets. First a creature struck by an
/// attacker above its level and above level 6 has its defence times the factor of the levels
/// ([`levels_weighing`]) and its resistances times twice it where it is below 1, else times it.
pub fn weighed(
    mut attacker: Combat,
    mut defender: Combat,
    (hero, fixed): (Option<Side>, bool),
    levels: (u32, u32),
    rules: &Rules,
) -> (Combat, Combat, Blow) {
    if hero != Some(Side::Defender)
        && let Some(factor) = levels_weighing(levels, rules)
    {
        defender.defence *= factor;
        let resistances = if factor < 1.0 { 2.0 * factor } else { factor };
        for value in &mut defender.resistance {
            *value *= resistances;
        }
    }
    let [aw, dmg, res] = if fixed { [1.0; 3] } else { rules.difficulty };
    let mut blow = Blow {
        balance: rules.balance,
        ..Blow::default()
    };
    match hero {
        Some(Side::Defender) => {
            attacker.attack *= aw;
            blow.rolled = dmg;
            blow.k = exponent(levels.0.saturating_sub(levels.1));
            blow.cap = Some(rules.player_cap(levels.0));
        }
        Some(Side::Attacker) => {
            defender.defence *= aw;
            for value in &mut defender.resistance {
                *value *= res;
            }
        }
        None => blow.k = exponent(levels.0.saturating_sub(levels.1)),
    }
    (attacker, defender, blow)
}

/// The exponent `k` of a strike's damage against the resistances (`0x56B130`) of an attacker
/// `above` levels above its defender: `−log₂(1 − p)`, `p` half of 1 plus a hundredth of each
/// level, which the weight `0x43EEE0` holds at 0.99 only from 1 up: 1 for none above, about 7.64
/// for 99 above, where `p` stays 0.995, and 6.64 for 98 and for 100 and more.
pub fn exponent(above: u32) -> f32 {
    let p = 0.5 * (1.0 + to_f32(above) * 0.01);
    let p = if p >= 1.0 { 0.99 } else { p.max(0.0) };
    -(1.0 - p).log2()
}

/// The ratio `x/y` of the weight `0x43EEE0`, 10,000 for a divisor `y` within ±0.001, the bounds
/// included: the double 0.001, so that the float 0.001, a little above it, divides.
pub(super) fn ratio(x: f32, y: f32) -> f32 {
    if f64::from(y).abs() <= 0.001 {
        10_000.0
    } else {
        x / y
    }
}

/// A strike's hit chance, an attack `attack` against a defence `defence` (`0x43EEE0` with the
/// exponent 1): `1 − 1/(1 + A/D)`, that is `A/(A + D)`; against a defence within ±0.001, 0.9999
/// whatever the attack, so that the roll of 1,000 misses.
pub fn hit_chance(attack: f32, defence: f32) -> f32 {
    1.0 - 1.0 / (1.0 + ratio(attack, defence))
}

/// The part of a kind's damage `damage` that its resistance `resistance` lets through with the
/// exponent `k` (`0x43EEE0`): `d·(1 − 1/(1 + d/r)^k)`, `d²/(d + r)` for the exponent 1; against a
/// resistance within ±0.001, `d·(1 − 10,001^−k)`, 0.9999 of it for `k` 1; none of none. In double
/// precision as the client's FPU computes it, stored as a float: in floats, `1 + d/r` of a small
/// ratio kept too little of it, and a high exponent carried that past 10⁻⁵ of the result (#1448).
pub fn dealt(damage: f32, resistance: f32, k: f32) -> f32 {
    if damage <= 0.0 {
        return 0.0;
    }
    let ratio = if f64::from(resistance).abs() <= 0.001 {
        10_000.0
    } else {
        f64::from(damage) / f64::from(resistance)
    };
    stored(f64::from(damage) * (1.0 - 1.0 / (1.0 + ratio).powf(f64::from(k))))
}

/// The factor of the attack of a strike with a ranged weapon (the kinds 7, 12, 13 and 14,
/// `0x427ED0`) at `distance` between the attacker and its target (`0x56B449`): 1 up to
/// `FernAWMin` (250), falling linearly toward `1 − FernAWProz` (0.75) at `FernAWMax` (1,000), and
/// `FernAWProz` (0.25) from there, a jump.
pub fn range_factor(distance: f32, rules: &Rules) -> f32 {
    let [least, most, share] = rules.range;
    if distance <= least {
        1.0
    } else if distance >= most {
        share
    } else {
        1.0 - (distance - least) * share / (most - least)
    }
}

/// A strike's damage share at range (`0x56B449`): times the range's factor `factor`
/// ([`range_factor`]) for an attacker of the dragons' and flyers' class `class`
/// ([`crate::set_bonuses::DRAGONS`]), as it is for any other.
pub fn share_at_range(share: f32, factor: f32, class: u8) -> f32 {
    if class == crate::set_bonuses::DRAGONS {
        share * factor
    } else {
        share
    }
}

/// The divisor of a shot's range factor from a horse ([`range_factor`]; `0x56B48E`–`0x56B562`,
/// #2259): where the shooter has the bit 2 of its `+0x14` and a creature at its `+0x1EC` (a rider's
/// horse), the factor is divided by 3, 2, 1.6 or 1 as `x = ⌊s₇/2⌋ + s₂₂` is below
/// 2, below 5, below 8 or not, `s₇` and `s₂₂` the levels of the skills 7 and 22 (22 the
/// riding), each its base and its items' bonus held at 255 (`0x582400`), 0 where the
/// creature lacks the skill. The code reads them off the struck one's stats (`[esp + 0x34]`, whose
/// health the resolution takes down), not the shooter's (**confirmed** by code; a quirk).
pub fn mounted_range_divisor(s7: u8, s22: u8) -> f32 {
    let x = f32::from(u16::from(s7 >> 1) + u16::from(s22));
    if x < 2.0 {
        3.0
    } else if x < 5.0 {
        2.0
    } else if x < 8.0 {
        1.6
    } else {
        1.0
    }
}

/// The factor of the sum of a strike's damage by its attacker's level, `level`
/// (`0x56A890(attacker, defender)`, which the strike's resolution `0x56B130` calls at
/// `0x56D05C`; docs/re/fight.md, "A strike's resolution"): for a creature striking the hero
/// (`hero` the defender's side; in the original an attacker of an id above 16 and a defender of
/// 16 or below) that is neither a boss (`+0x1F4` bit `0x80000`) nor a champion (`+0xB0` bit
/// `0x400`, a champion's levelling), `WaffenAll`'s factor of its band of `AllOverLv`'s levels
/// ([`Bands::factor`]); else 1. Its twin `0x56A800` takes `MagieAll` for two spells
/// (`0x5ABD80`, `0x5B2600`): the creatures' casts take it by [`Rules::creature_spell_damage`].
pub fn weapons_factor(hero: Option<Side>, level: u32, rank: Rank, rules: &Rules) -> f64 {
    match (hero, rank) {
        (Some(Side::Defender), Rank::Common) => rules.bands.factor(level),
        _ => 1.0,
    }
}

/// A side of a strike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Attacker,
    Defender,
}

/// The shares of an item's kinds of damage `damage` that the bar's icons take (`0x5C8D70`):
/// each kind's least and most, whole, over all the kinds', times 255 and truncated; none of a
/// damage of nothing (all of it below the float epsilon). The physical, the fire, the magic and
/// the poison (#2925).
pub fn damage_shares(damage: &[[f32; 2]; KINDS]) -> [u8; KINDS] {
    let sums = damage.map(|[least, most]| f64::from(least).trunc() + f64::from(most).trunc());
    let total: f64 = sums.iter().sum();
    if total <= f64::from(f32::EPSILON) {
        return [0; KINDS];
    }
    sums.map(|sum| u8::try_from(truncated(sum / total * 255.0).clamp(0, 255)).unwrap_or(0))
}

/// The alphas of a weapon set's damage icons on the bar, of its two halves' shares `left` and
/// `right` ([`damage_shares`]): their sums as bytes, which wrap past 255 (`0x6E338A`, #2925).
pub fn set_shares(left: [u8; KINDS], right: [u8; KINDS]) -> [u8; KINDS] {
    std::array::from_fn(|kind| left[kind].wrapping_add(right[kind]))
}

/// Each kind's damage of a strike (`0x568D70`, as the attack record rolls it; #620): while the
/// physical most is below 100 the ends times 100 on the x87 unit, truncated toward 0, a whole
/// number `n` between them (a least below 0 taken as 0, a most below 0 as 1) and the damage `n`
/// times the float 0.01 stored as a float; below 1,000 likewise in tenths, `n` times the float
/// 0.1; below 10,000 in units; from 10,000 the least plus a roll of 0 to 100 hundredths of the
/// span, `(most − least)·r·0.01 + least`. 15 physical when every kind's is below 1; then each
/// times `factor` (`ProzDmg` for a creature striking the hero, `0x56B130`, after the record) at
/// 53 bits, stored as a float.
pub(super) fn roll_damage(
    damage: &[[f32; 2]; KINDS],
    factor: f32,
    rng: &mut impl Dice,
) -> [f32; KINDS] {
    let step = match damage[0][1] {
        most if most < 100.0 => Some((100.0, HUNDREDTH)),
        most if most < 1000.0 => Some((10.0, f64::from(0.1_f32))),
        most if most < 10_000.0 => Some((1.0, 1.0)),
        _ => None,
    };
    let mut rolled = damage.map(|[least, most]| {
        let (least, most) = (f64::from(least), f64::from(most));
        let Some((step, unit)) = step else {
            let r = f64::from(rng.below(101));
            return stored((most - least) * r * HUNDREDTH + least);
        };
        let n = drops::between(truncated(least * step), truncated(most * step), rng);
        stored(f64::from(i32::try_from(n).unwrap_or(i32::MAX)) * unit)
    });
    if rolled.iter().all(|&d| d < 1.0) {
        rolled[0] = 15.0;
    }
    if factor != 1.0 {
        rolled = rolled.map(|d| stored(f64::from(d) * f64::from(factor)));
    }
    rolled
}

/// A double truncated toward 0, as `__ftol` takes it, held within the integers of 32 bits.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the original truncates the end of a damage to an integer of 32 bits"
)]
pub(crate) fn truncated(value: f64) -> i64 {
    value
        .trunc()
        .clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i64
}

/// The damage that a strike of `attacker` deals `defender`, the strike's factor `share`, or none
/// when it misses (`0x56B130`): the chance `A/(A + D)` (`0x43EEE0`) against a roll of 0 to 1,000
/// over 1,000; each kind's damage `d` rolled, then `d·(1 − 1/(1 + d/r)^k)` against the kind's
/// resistance `r`, `d²/(d + r)` for the exponent `k` of 1, less the defender's damping by the
/// difficulty; the sum, a float, times the factor of the attacker's level and the strike's factor
/// ([`taken`]), at least 1, held at a player's cap, whole. `blow` holds those factors, `k`, the
/// rolled damage's and the cap.
pub fn strike(
    attacker: &Combat,
    defender: &Combat,
    blow: Blow,
    rng: &mut impl Dice,
) -> Option<u32> {
    strike_landed(attacker, defender, blow, rng).map(|landed| landed.damage)
}

/// [`strike`], with what landed ([`Landed`]).
pub fn strike_landed(
    attacker: &Combat,
    defender: &Combat,
    blow: Blow,
    rng: &mut impl Dice,
) -> Option<Landed> {
    let chance = hit_chance(attacker.attack, defender.defence);
    if chance < to_f32(rng.below(1001)) / 1000.0 {
        return None;
    }
    Some(damage(attacker, defender, blow, rng))
}

/// A strike that lands without the hit chance's roll, as the event 5 of four damages that the
/// Gladiator's 1016's effect sends (`0x562730` at `0x563310`) and the Seraphim's bolts send
/// (`0x5ABD80`; seen: the resolution `0x56B130` takes no chance from `0x43EEE0` for them, #854):
/// its damage as a plain strike's ([`strike`]).
pub fn sure_strike(attacker: &Combat, defender: &Combat, blow: Blow, rng: &mut impl Dice) -> u32 {
    sure_landed(attacker, defender, blow, rng).damage
}

/// [`sure_strike`], with what landed ([`Landed`]).
pub fn sure_landed(
    attacker: &Combat,
    defender: &Combat,
    blow: Blow,
    rng: &mut impl Dice,
) -> Landed {
    damage(attacker, defender, blow, rng)
}

/// A strike of a combat art of the second table at its level in play `level` (`0x56B130`: a
/// hit's kind other than 0 by a creature in its action of the arts, or its action 5), the blow's
/// share its factor (`arts::factor`): its chance by the art's attack ([`art_attack`]) against a
/// roll of 0 to 1,000 over 1,000, its damage as a plain strike's ([`strike`]).
pub fn art_strike(
    attacker: &Combat,
    defender: &Combat,
    blow: Blow,
    level: u32,
    rng: &mut impl Dice,
) -> Option<u32> {
    art_landed(attacker, defender, blow, level, rng).map(|landed| landed.damage)
}

/// [`art_strike`], with what landed ([`Landed`]).
pub fn art_landed(
    attacker: &Combat,
    defender: &Combat,
    blow: Blow,
    level: u32,
    rng: &mut impl Dice,
) -> Option<Landed> {
    let chance = hit_chance(art_attack(attacker.attack, level), defender.defence);
    if chance < to_f32(rng.below(1001)) / 1000.0 {
        return None;
    }
    Some(damage(attacker, defender, blow, rng))
}

/// The attack that a strike of a combat art of the second table takes into its hit's chance
/// (`0x56B130`): `A` times [`art_attack_factor`], at 53 bits and stored as a float.
pub fn art_attack(attack: f32, level: u32) -> f32 {
    stored(art_attack_factor(level) * f64::from(attack))
}

/// The factor of the attack of a strike of a combat art of the second table (`0x56B130`):
/// `1.3 + 0.125·L`, `L` the art's level in play (the entry's level and bonus, `0x580A10`); the
/// art's tooltip tells it.
pub fn art_attack_factor(level: u32) -> f64 {
    f64::from(level) * 0.125 + 1.3
}

/// What a strike that landed did (`0x56B130`): what it took off the defender's health, and what
/// its poison may give it ([`poisons`]): the poison's damage as rolled (`[esp + 0xE0]`), the
/// defender's poison resistance (`[esp + 0x160]`), and what of the poison the resistance and the
/// damping let through (`[esp + 0x28]`), before the sum's factors; and each kind's damage as
/// rolled (`[esp + 0xD4]`…), the defender's resistance of it (`[esp + 0x154]`…) and what of it
/// came through (the hint's words), which the hero's comments weigh ([`armour_comment`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Landed {
    pub damage: u32,
    /// The defender's gold that paid the damage, 0 where none did ([`gold_for_health`]).
    pub paid: u32,
    /// Whether it stunned its defender ([`stuns`]).
    pub stunned: bool,
    pub poison: [f32; 3],
    pub rolled: [f32; KINDS],
    pub resistance: [f32; KINDS],
    pub through: [f32; KINDS],
}

/// The kind of damage, 1 normal, 2 fire, 3 magic or 4 poison, that the hero's comment on a strike
/// names (`0x56B130` at `0x56DCE0` and `0x56DE47`), the first whose test holds: the physical
/// where it came through and the strike's whole damage `total` less it stays below half of it,
/// the fire where twice it passes the physical, the magic and the poison where they came through
/// and three times their own share passes the physical, each where its damage as rolled stands
/// against its resistance as `beats` asks. The original's code weighs the fire's share for the
/// magic and the poison too, so that its comment may name a kind that hardly hurt
/// (docs/decisions/sound.md, "Armour and weapon remarks weigh their own kind").
pub(super) fn comment_kind(
    landed: &Landed,
    total: u32,
    beats: [fn(f32, f32) -> bool; 2],
) -> Option<u8> {
    let [physical, fire, magic, poison] = landed.through;
    let total = to_f32(total);
    let against = |k: usize| {
        let test = if k == 0 { beats[0] } else { beats[1] };
        test(landed.rolled[k], landed.resistance[k])
    };
    if physical != 0.0 && total - physical < physical * 0.5 && against(0) {
        Some(1)
    } else if fire != 0.0 && fire * 2.0 > physical && against(1) {
        Some(2)
    } else if magic != 0.0 && magic * 3.0 > physical && against(2) {
        Some(3)
    } else if poison != 0.0 && poison * 3.0 > physical && against(3) {
        Some(4)
    } else {
        None
    }
}

/// The kind of the hero's `NOARMOR` comment on a strike that it took of the whole damage `total`
/// (the event (9, `0xCA`), `0x56DE0C`): none of a strike of no damage; else as
/// [`comment_kind`] where a kind's damage as rolled reaches its resistance.
pub fn armour_comment(landed: &Landed, total: u32) -> Option<u8> {
    if total == 0 {
        return None;
    }
    comment_kind(landed, total, [|d, r| d >= r, |d, r| d >= r])
}

/// The kind of the hero's `NOWEAPON` comment on its strike of the whole damage `total` at a
/// defender of the most health `most` (the event (9, `0xCB`), `0x56DF73`): only where the damage
/// stays below an eighth of that health; then as [`comment_kind`] where the physical damage as
/// rolled stays below its resistance, another kind's at most at its resistance.
pub fn weapon_comment(landed: &Landed, total: u32, most: u32) -> Option<u8> {
    if total >= most / 8 {
        return None;
    }
    comment_kind(landed, total, [|d, r| d < r, |d, r| d <= r])
}

/// The type of the second big demon, whose strikes take [`HALVED_WORDS`] per cent of their
/// damage words (`0x56C386`).
pub const HALVED_WORDS_TYPE: u32 = 94;
/// The per cent of its damage words that a strike of [`HALVED_WORDS_TYPE`] keeps (the float at
/// `0x8907D0`).
pub(super) const HALVED_WORDS: f32 = 50.0;

/// The factor of the four damage words of a strike by an attacker of the type `creature`, in the
/// tail that the fixed branch and the attack record's branch share (`0x56C30A`): [`HALVED_WORDS`]
/// times the float 0.01 for [`HALVED_WORDS_TYPE`], at 53 bits (`0x56C386`–`0x56C3ED`), else 1.
pub fn words_factor(creature: u32) -> f64 {
    if creature == HALVED_WORDS_TYPE {
        f64::from(HALVED_WORDS) * HUNDREDTH
    } else {
        1.0
    }
}

/// Whether a struck creature takes a strike, in the tail that the fixed branch and the attack
/// record's branch share (`0x56C30A`–`0x56C4AE`): one whose effect 54 names a weapon, `only`, the
/// script name that `CreateNPC`'s tag `0x9D` gives it, takes only a strike whose record names that
/// weapon among `weapons`, the script names of the attacker's weapons; it drops any other.
pub fn takes_strike<'a>(only: Option<&str>, weapons: impl IntoIterator<Item = &'a str>) -> bool {
    only.is_none_or(|only| weapons.into_iter().any(|weapon| weapon == only))
}

/// The kind of the poison's damage, the last of [`KINDS`].
pub(super) const POISON: usize = 3;
/// The fire's place among the kinds of damage.
pub(super) const FIRE_KIND: usize = 1;

/// A strike's damage once it lands: each kind's rolled and let through by its resistance, less
/// the damping, summed, and what the sum takes off the health ([`taken`]).
pub(super) fn damage(
    attacker: &Combat,
    defender: &Combat,
    blow: Blow,
    rng: &mut impl Dice,
) -> Landed {
    let mut rolled = roll_damage(&attacker.damage, blow.rolled, rng);
    if blow.words != 1.0 {
        rolled = rolled.map(|d| stored(f64::from(d) * blow.words));
    }
    // Then, while the attacker's effect 31 lasts, each word its per cent (`0x56C3F4`).
    if let Some(value) = blow.knockout {
        rolled = rolled.map(|d| stored(f64::from(d) * knockout_share(value, rng)));
    }
    // The attacker's flag cuts the physical resistance after the difficulty's damping and
    // before the kinds' damages (`0x56C825`–`0x56C89A`), the product stored as a float.
    let mut resistance = defender.resistance;
    resistance[0] = stored(f64::from(resistance[0]) * blow.physical_cut);
    let through: Vec<f32> = rolled
        .iter()
        .zip(resistance)
        .zip(defender.damping)
        .zip(blow.kinds)
        .map(|(((&d, r), damping), times)| {
            let [dmg, res] = blow.balance;
            dealt(d, r, blow.k) * dmg * res * times * f32::from(100_u8.saturating_sub(damping))
                / 100.0
        })
        .collect();
    let total: f32 = through.iter().sum();
    let (damage, paid, stunned) = taken(total, blow, rng);
    Landed {
        damage,
        paid,
        stunned,
        poison: [rolled[POISON], resistance[POISON], through[POISON]],
        rolled: std::array::from_fn(|k| rolled.get(k).copied().unwrap_or(0.0)),
        resistance,
        through: std::array::from_fn(|k| through.get(k).copied().unwrap_or(0.0)),
    }
}

/// The poison's terms of [`poisons`] (`0x56DFB3`, `0x56E082`): the margin above which it is sure,
/// the roll's range, the whole value's factor and the share of the poison let through that is
/// its value.
pub(super) const POISON_SURE_ABOVE: f32 = 99.0;
pub(super) const POISON_ROLL: u32 = 100;
pub(super) const POISON_WHOLE: f64 = 5.0;
pub(super) const POISON_VALUE_SHARE: f32 = 0.1;

/// The poison that a strike which landed gives its defender, the effect 30 ([`effects::SLOWS`];
/// `0x56B130`, its test at `0x56DFB3` and its effect added at `0x56E082`, #1354): where the
/// poison's damage as rolled `p` passes the defender's poison resistance `q` by more than 99, or
/// by more than a roll of 1 to 100
/// (`rand() % 100 + 1`, drawn only then), its whole value `⌊5·p/q⌋`, its value a tenth of the
/// poison let through, `p/q` seconds, and `⌊p/q⌋` gathered toward its first strike (the adder's
/// key, `+0x1C`, `0x582D50`'s sixth argument, 0xEFFF from 0x10000), each taken as the x87 unit
/// takes them. None where `p` is not above `q`, nor against a resistance of 0, where the share is
/// infinite and its integers indefinite (docs/decisions/fight.md, "No poison against no
/// resistance"). The poison's own strikes, the hits of the kinds 17 and 18, give none: the
/// caller leaves them out.
pub fn poisons(landed: &Landed, rng: &mut impl Dice) -> Option<Poison> {
    let [p, q, through] = landed.poison;
    if p <= q || q <= 0.0 {
        return None;
    }
    let over = p - q;
    if over <= POISON_SURE_ABOVE && over <= to_f32(rng.below(POISON_ROLL) + 1) {
        return None;
    }
    let share = p / q;
    let key = whole_f64(f64::from(share));
    Some(Poison {
        whole: i32::try_from(whole_f64(f64::from(share) * POISON_WHOLE)).unwrap_or(i32::MAX),
        value: stored(f64::from(through) * f64::from(POISON_VALUE_SHARE)),
        seconds: share,
        gathered: if key < 0x1_0000 { key } else { 0xEFFF },
    })
}

/// The effect that a strike of a wearer of sets 27 or 31 gives its defender, and that the
/// Daemon's breath's fires spare (`0x26`, `0x5539D0`; docs/re/sets.md, "Sets 27 and 31's burn
/// (effect 38)", docs/re/arts.md, "The Daemon's", #3438).
pub const SPARED_BY_FIRE: u32 = 38;
/// The effect 38's duration terms (`0x56E087`–`0x56E158`): knee `10.0_f32` (`0x89076C`), slope
/// above it `0.5_f32` (`0x890670`), cap `20.0_f32` (`0x890798`), whole-value factor `5.0`
/// (`0x890754`), and burn-rate share `0.1_f32` (`0x890D9C`).
pub(super) const SPARED_KNEE: f32 = 10.0;
pub(super) const SPARED_HALF: f32 = 0.5;
pub(super) const SPARED_MOST: f32 = 20.0;
pub(super) const SPARED_WHOLE: f64 = 5.0;
pub(super) const SPARED_VALUE_SHARE: f32 = 0.1;

/// Effect 38 as a fire strike of sets 27 or 31 gives it ([`spared_by_fire`]): its whole value,
/// its burn rate per second ([`poison_tick`]), its seconds, and what it has gathered toward its
/// first fire tick (`Effect::art`, `+0x1C`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spared {
    /// Whole value `⌊5·r⌋` (`0x56E087`–`0x56E158`), clamped to `u16::MAX`.
    pub whole: i32,
    /// Fire damage per second `fire_after_res · 0.1` (`0x56E087`–`0x56E158`).
    pub value: f32,
    /// Duration in seconds (`r`, or `min(0.5·r + 10, 20)` above 10; `0x56E087`–`0x56E158`).
    pub seconds: f32,
    /// Initial tick accumulator `⌊r⌋` (`0x56E087`–`0x56E158`), `0xEFFF` from `0x10000`
    /// (`0x582D6F`–`0x582D91`).
    pub gathered: u32,
}

/// The effect 38 that a strike which landed gives its defender from an attacker wearing sets 27
/// at 6 or 31 at 5 (`crate::set_bonuses::Stats::marks_for_fire`; `0x56E087`–`0x56E158`,
/// docs/re/sets.md, "Sets 27 and 31's burn (effect 38)"; hits with second word 17 or 18 are the
/// caller's to skip): where pre-resistance fire `f` strictly exceeds fire resistance `r`, let
/// `share = f / r`; `seconds` is `share` up to [`SPARED_KNEE`], else
/// `(share · 0.5 + 10.0).min(20.0)`; `value` is `fire_after_res · 0.1`; `whole` is `⌊5·share⌋`;
/// `gathered` is `⌊share⌋` (`0xEFFF` from `0x10000`). Against non-positive resistance, caps at
/// [`SPARED_MOST`], `u16::MAX`, and `0xEFFF`.
pub fn spared_by_fire(landed: &Landed) -> Option<Spared> {
    let (fire, resistance, through) = (
        landed.rolled[FIRE_KIND],
        landed.resistance[FIRE_KIND],
        landed.through[FIRE_KIND],
    );
    if fire <= resistance {
        return None;
    }
    let value = stored(f64::from(through) * f64::from(SPARED_VALUE_SHARE));
    if resistance <= 0.0 {
        return Some(Spared {
            whole: i32::from(u16::MAX),
            value,
            seconds: SPARED_MOST,
            gathered: 0xEFFF,
        });
    }
    let share = f64::from(fire) / f64::from(resistance);
    let raw = stored(share);
    let seconds = if raw > SPARED_KNEE {
        (raw * SPARED_HALF + SPARED_KNEE).min(SPARED_MOST)
    } else {
        raw
    };
    let key = whole_f64(share);
    Some(Spared {
        whole: i32::from(u16::try_from(whole_f64(share * SPARED_WHOLE)).unwrap_or(u16::MAX)),
        value,
        seconds,
        gathered: if key < 0x1_0000 { key } else { 0xEFFF },
    })
}

/// A poison as a strike gives it ([`poisons`]): the effect 30's whole value, by which it slows
/// its bearer, its value, by which it strikes it over time ([`poison_tick`]), its seconds, and
/// what it has gathered toward its next strike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Poison {
    pub whole: i32,
    pub value: f32,
    pub seconds: f32,
    pub gathered: u32,
}

/// An effect 30 of the value `value` held for `seconds` as another creature's poison of the
/// value `added` for `more` seconds joins it (`0x582D50` at `0x583E40`): the two doses, value
/// times seconds, spread over the longer of the times; the value and the seconds after. The
/// first's whole value stays; a poison of the creature that gave the first adds nothing, which the
/// caller tells.
pub fn poison_added((value, seconds): (f32, f32), (added, more): (f32, f32)) -> (f32, f32) {
    let (mut value, mut seconds) = (value, seconds);
    if seconds < more {
        value = seconds * value / more;
        seconds = more;
    }
    (more * added / seconds + value, seconds)
}

/// Whether a poison of the value `added` for `more` seconds takes the place of the source of an
/// effect 30 of `value` for `seconds` (`0x582D50` at `0x583E70`): where its dose is the larger.
pub fn poison_outweighs((value, seconds): (f32, f32), (added, more): (f32, f32)) -> bool {
    seconds * value < more * added
}

/// A poison's tick's terms of [`poison_tick`] (`0x5605D3`): what it gathers for a strike of 1,
/// and the factor of its value that the gathered must pass.
pub(super) const POISON_GATHERS: u32 = 100;
pub(super) const POISON_TICK_ABOVE: f64 = 99.0;

/// A step of `dt` seconds of a poison of the value `value` that has gathered `gathered`
/// (`0x560340` at `0x5605D3`, `dt` held at 0.3 s by its caller): the gathered `⌊100·v·dt +
/// gathered⌋`, and once that is 100 or more and above `99·v` a strike of the poison's damage of
/// `⌊gathered/100⌋`, keeping the rest of 100; the new gathered and the strike.
pub fn poison_tick(gathered: u32, value: f32, dt: f32) -> (u32, Option<u32>) {
    let grown = whole_f64(
        f64::from(dt) * f64::from(value) * f64::from(POISON_GATHERS) + f64::from(gathered),
    );
    if grown >= POISON_GATHERS && POISON_TICK_ABOVE * f64::from(value) < f64::from(grown) {
        (
            grown % POISON_GATHERS,
            Some((grown / POISON_GATHERS).max(1)),
        )
    } else {
        (grown, None)
    }
}

/// What the sum `sum` of a strike's kinds of damage takes off its defender's health (`0x56B130`):
/// times the factor of the attacker's level, the blow's `weapons` ([`weapons_factor`], at
/// `0x56D05C`), the product on the x87 unit stored as a float, times the strike's factor, its
/// `share` ([`scaled`]), at least 1; times the blow's `doom` where that is above 1 (`0x56D1D4`);
/// times its guns' `falloff`, each product stored as a float (`0x56D219`);
/// the stun's roll where the blow has one ([`stuns`],
/// `0x56D685`); paid from the defender's gold where its effect 866 holds ([`gold_for_health`]);
/// held at the blow's `cap` where that is below it (`0x56DA8E`); rounded to the nearest whole, a
/// half up, as the resolution adds a half before it truncates (`0x56DAA1`; nothing between the
/// sum and there takes a half off, #1134; the skills' specials between are not read). The
/// damage, the gold that paid it, and whether the strike stunned.
pub(super) fn taken(sum: f32, blow: Blow, rng: &mut impl Dice) -> (u32, u32, bool) {
    let sum = stored(blow.weapons * f64::from(sum));
    let held = scaled(sum, blow.share).max(1.0);
    let mut damage = stored(f64::from(held) * f64::from(blow.doom.max(1.0)));
    for falloff in blow.falloff {
        damage = stored(f64::from(damage) * falloff);
    }
    let stunned = blow
        .stun
        .is_some_and(|(value, params)| stuns(value, params, rng.below(STUN_FACES)));
    let mut paid = 0;
    if let Some((value, gold)) = blow.gold {
        (damage, paid) = gold_for_health(damage, (value, gold), rng);
    }
    let damage = match blow.cap {
        Some(cap) if cap < f64::from(damage) => stored(cap),
        _ => damage,
    };
    (whole_f64(f64::from(damage) + 0.5), paid, stunned)
}

/// The effect 866 of a defender of the gold `gold` against a strike's float damage `damage`
/// (`0x56D805`–`0x56DA00`, #1779): of the value `value` above 0, a roll of `R(0, 100)` below it
/// pays the whole damage from the gold, the damage 0 and the gold its truncation less where the
/// gold holds it, else the gold all gone and the damage less it; the damage and the gold paid.
pub fn gold_for_health(damage: f32, (value, gold): (f32, u32), rng: &mut impl Dice) -> (f32, u32) {
    if value <= 0.0 {
        return (damage, 0);
    }
    let roll = rng.below(101);
    if f64::from(roll) >= f64::from(value) || gold == 0 {
        return (damage, 0);
    }
    if f64::from(gold) >= f64::from(damage) {
        (0.0, whole_u32(f64::from(damage)))
    } else {
        (stored(f64::from(damage) - f64::from(gold)), gold)
    }
}

/// The items' effect that sets down a flyer swooping at its bearer and may cage it (`0x357`,
/// `0x4E2616`; docs/re/ai.md, "The flyers", `crate::minds::pass_terror`, #3597).
pub const CAGING: u32 = 855;

/// The chance, a share of 1, that a swooping flyer's pass at a bearer of the effect 855 of the
/// value `value` cages it: the faces of `R(0, 100)` below the value (`0x4E26F1`).
pub fn caging_chance(value: f32) -> f32 {
    let faces = (0..CRITICAL_FACES)
        .filter(|&roll| f64::from(roll) < f64::from(value))
        .count();
    to_f32(u32::try_from(faces).unwrap_or(CRITICAL_FACES)) / to_f32(CRITICAL_FACES)
}

/// Skill id of Disarming (`0x4EA702`, `0x582450(23, 0)`).
pub const DISARMING_SKILL: u8 = 23;
/// Skill id of Weapon Lore (`0x4EA702`, `0x582450(2, 0)`).
pub const WEAPON_LORE_SKILL: u8 = 2;
/// Faces of the melee disarming roll (`rand() % 10000`, `0x4EA702`).
pub const DISARM_ROLL_FACES: u32 = 10_000;
/// Maximum melee disarming chance (`min(9999, ...)`, `0x4EA702`).
pub const DISARM_MAX_CHANCE: u32 = 9_999;

/// Melee disarming chance out of [`DISARM_ROLL_FACES`] (`0x4EA702`; docs/re/objects.md,
/// "Making creatures, kills and drops"):
/// `min(9999, trunc((attacker_disarming * 1.1f) / (target_weapon_lore + 1.0f) * 100.0f))`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "non-negative ratio clamped to 0..=9999 before truncation"
)]
pub fn melee_disarm_chance(attacker_disarming: u8, target_weapon_lore: u8) -> u32 {
    let raw = ((f32::from(attacker_disarming) * 1.1_f32)
        / (f32::from(target_weapon_lore) + 1.0_f32)
        * 100.0_f32) as u32;
    raw.min(DISARM_MAX_CHANCE)
}

/// Whether `roll` triggers melee disarming (`(roll % 10000) < chance`, `0x4EA702`).
pub fn melee_disarms(attacker_disarming: u8, target_weapon_lore: u8, roll: u32) -> bool {
    (roll % DISARM_ROLL_FACES) < melee_disarm_chance(attacker_disarming, target_weapon_lore)
}

/// The items' effect of the terror (`SCHRECKEN_NEU`, `0x354`), by which the hero's look kills
/// the weak hostile creatures at once ([`Rules::terror_threshold`], [`terrifies`]).
pub const TERROR: u32 = 852;
/// Whether the hero of level `hero` disarms a creature of level `level` that its terror fells
/// ([`disarmed`], `0x547613`): `roll`, `R(0, 100)` drawn whatever the levels, below their
/// difference.
pub fn terror_disarms(hero: u32, level: u32, roll: u32) -> bool {
    i64::from(roll) < i64::from(hero) - i64::from(level)
}

/// What a creature disarmed keeps of its values (`0x4E9900`, read 2026-11-08 for #2298): its
/// attack a fifth (the stats' `+0x5A`), its defence a third (`+0x5E`), its physical resistance
/// a fifth (`+0x66`), its attributes `a0` and `a3` halved, whole (`+0x10`, `+0x16`), until its
/// values are made again.
pub fn disarmed(combat: Combat) -> Combat {
    let mut attributes = combat.attributes;
    for index in [0, 3] {
        attributes[index] = (attributes[index] / 2.0).floor();
    }
    let mut resistance = combat.resistance;
    resistance[0] *= 0.2;
    Combat {
        attack: combat.attack * 0.2,
        defence: combat.defence * 0.333_333_34,
        attack_base: combat.attack_base * 0.2,
        defence_base: combat.defence_base * 0.333_333_34,
        resistance,
        attributes,
        ..combat
    }
}

/// Whether the look of a hero kills a hostile creature at once by its terror (`0x547070` at
/// `0x5474A7`–`0x54763B`, read 2026-11-08 for #1125): one that the look's gate passes
/// ([`crate::minds::passes_gate`]) `distance` from the hero as the hero `walks` or stands, the
/// hero not `downed` (its `+0x200` bit `0x40000` of a knock-down or a stun, #3079); its level on
/// bronze's scale `bronze` ([`Rules::on_bronze`]) at or below the hero's `threshold`
/// ([`Rules::terror_threshold`]); and it is no big type, of a `rank` of no boss nor champion by
/// the mark ([`Rank::marked`]), and no script holds it (`0x4A71F0`). The look otherwise wakes
/// it.
pub fn terrifies(
    threshold: u32,
    bronze: u32,
    (distance, walks, downed): (f32, bool, bool),
    (big, rank, held): (bool, Rank, bool),
) -> bool {
    crate::minds::passes_gate(distance, walks, downed)
        && bronze <= threshold
        && !(big || rank.marked() || held)
}

/// The effects of the gold for the health and of the gold pile from a hit (#1779).
pub const GOLD_FOR_HEALTH: u32 = 866;
pub const GOLD_PILE: u32 = 856;

/// The gold pile that a hit makes its defender drop by the attacker's effect 856
/// (`0x56F679`–`0x56F843`, #1779): of the value `value` above 0, a roll of `R(0, 100)` below it
/// makes a pile of the type of coins' flips (5132 in one of two, else 5133 in one of two, else
/// 5134 in one of two, else 5135), its amount held at most at the whole damage `damage` and at
/// the defender's health before the hit `health`; the type and that most.
pub fn gold_pile(value: f32, damage: u32, health: u32, dice: &mut impl Dice) -> Option<(u32, u32)> {
    if value <= 0.0 {
        return None;
    }
    let roll = dice.below(101);
    if f64::from(roll) >= f64::from(value) {
        return None;
    }
    let pile = if dice.below(2) != 0 {
        5132
    } else if dice.below(2) != 0 {
        5133
    } else if dice.below(2) != 0 {
        5134
    } else {
        5135
    };
    Some((pile, damage.min(health)))
}

/// The items' effect of the stun (`0x35E`).
pub const STUN: u32 = 862;
/// The faces of the stun's roll, `rand() % 100` (`0x56D685`, [`stuns`]).
pub const STUN_FACES: u32 = 100;
/// The faces of the critical hit's roll, `rand() % 101` ([`critical`]).
pub const CRITICAL_FACES: u32 = 101;
/// The items' effect of the stonewall (`0x35D`), by which its wearer refuses a knock-back.
pub const STONEWALL: u32 = 861;
/// The faces of the stonewall's roll, `rand() % 100` (`0x55DB4D`–`0x55DBD9`, [`stands_firm`]).
pub const STONEWALL_FACES: u32 = 100;

/// Whether the wearer of the stonewall's value `value` refuses a knock-back, the second ground
/// of the query `0x50` (`0x55D260` at `0x55DB27`): with a value above `2⁻²³` alone, a roll of
/// `R(0, 99)` drawn by `roll` below its chance ([`rare_chance`], the balance's parameters
/// `params` for 861; docs/re/arts.md, "The kicks").
pub fn stands_firm(value: f32, params: [f32; 3], roll: impl FnOnce() -> u32) -> bool {
    value > 2f32.powi(-23) && f64::from(roll()) < rare_chance(value, params)
}

/// A float's whole part, truncated toward 0 as `__ftol` takes it, at least 0.
pub(crate) fn whole_part(x: f32) -> u32 {
    whole_f64(f64::from(x).trunc().max(0.0))
}

/// How often a fire smoke or a bursting geyser strikes, in seconds: its object's cooldown
/// (`+0x11C`) set to 1 at a strike and run down by the frames to 0 (`0x5ABD80`'s cases `0x32D`,
/// `0x36C` and `0x36F`, `0x5A9A10`; #2518), one for all it strikes.
pub const SCALD_PERIOD: f32 = 1.0;

/// Whether a fire smoke or a bursting geyser reaches a creature of `size` at `distance` from it
/// on the ground: within its own size, 0 in its record and so 50 ([`crate::arrows::size`],
/// `0x428CE0`), and the creature's (`0x5AB490`).
pub fn scalds(distance: f32, size: f32) -> bool {
    distance < crate::arrows::size(0) + size
}

/// A scald's `cooldown` after `dt` seconds: run down at every frame, whether or not it strikes,
/// to 0 at least, so that one who steps into it is struck at once; a strike sets it to
/// [`SCALD_PERIOD`] again.
pub fn scald_cooled(cooldown: f32, dt: f32) -> f32 {
    (cooldown - dt).max(0.0)
}

/// The physical and the fire damage of a strike of the smoke class's variant `variant` (#2518):
/// 813's (5) 10 and 10, 876's (6) 20 and 20, the geyser 879's (7) 100 and 100 while it bursts;
/// none for the others, whose systems strike nothing (the flag `0x400`: `0x76F208`, `0x76F4F0`,
/// `0x76E4AD`).
pub fn scald(variant: u8) -> Option<[f32; KINDS]> {
    let damage = match variant {
        5 => 10.0,
        6 => 20.0,
        7 => 100.0,
        _ => return None,
    };
    Some([damage, damage, 0.0, 0.0])
}

/// A strike from nobody, an attacker's id of 0 (`0x56B130`): a fire smoke's or a geyser's
/// ([`scald`], #2518), a ghost's or a fence's of the scripts' traps (#2916), of the fixed damages
/// `damages`, sure, against `defender`: of fixed damages, which take the fixed branch before the
/// attacker's tests (`0x56B941`), it meets the struck one's resistances as they are, none of the
/// difficulty's factors (#4435), of the exponent 1, no factor of the levels and no cap; its
/// damage, and its poison's part, which may poison as any strike's ([`poisons`]).
pub fn nobodys_strike(
    defender: Combat,
    damages: [f32; KINDS],
    rules: &Rules,
    rng: &mut impl Dice,
) -> Landed {
    let attacker = Combat {
        damage: damages.map(|damage| [damage; 2]),
        ..defender
    };
    let (attacker, defender, blow) = weighed(attacker, defender, (None, true), (0, 0), rules);
    sure_landed(&attacker, &defender, blow, rng)
}

/// How far the steps' small fire reaches beyond a creature's size, and how often it strikes, in
/// seconds (`0x5AB490`, `0x5AE436`; #1808).
pub const SMALL_FIRE_REACH: f32 = 30.0;
pub const SMALL_FIRE_PERIOD: f32 = 1.0;

/// The physical and the fire damage of a strike of the steps' small fire of a caster creature of
/// the strength `strength` and the dexterity `dexterity` and of the first physical and fire
/// damage multipliers `[physical, fire]` (`0x5AE44D`–`0x5AE540`): `⌊min(0.2·S·m, 1000)⌋` and
/// `⌊0.2·min(D·m, 1000)⌋`, each held as the original holds it; the magic and the poison none.
pub fn small_fire_damages(strength: f32, dexterity: f32, [physical, fire]: [f32; 2]) -> [f32; 4] {
    let held = |x: f64| x.min(1000.0);
    let physical = held(f64::from(strength) * f64::from(physical) * f64::from(0.2_f32));
    let fire = held(f64::from(dexterity) * f64::from(fire)) * f64::from(0.2_f32);
    [stored(physical.trunc()), stored(fire.trunc()), 0.0, 0.0]
}

/// The items' effect of the magic defence (`0x35A`), which its bearer's own items give.
pub const MAGIC_DEFENCE: u32 = 858;
/// The faces of the magic defence's roll, `rand() % 100` (`0x561B86`, [`warded`]).
pub const MAGIC_DEFENCE_FACES: u32 = 100;

/// The share of a spell object's hits that a target of the magic defence's value `value` (its
/// items' 858 and its sets', `set_bonuses::Stats::magic_defence`) turns aside from a caster
/// creature of the level `level` whose magic lore gives the per cent `lore` ([`magic_lore`])
/// (`0x561860`, #1727's M17): `v/(v + X)`, `X = (0.01·c + 1)·L` stored as a float, through the
/// weight `0x43EEE0` of the exponent 1 ([`hit_chance`]: 0.9999 for `X` within ±0.001); none at a
/// value not above `2⁻²³`, where no roll is drawn.
pub fn magic_ward(value: f32, level: u32, lore: f32) -> Option<f32> {
    if value <= 2f32.powi(-23) {
        return None;
    }
    let x = stored((f64::from(lore) * f64::from(0.01_f32) + 1.0) * f64::from(level));
    Some(hit_chance(value, x))
}

/// Whether a spell object's hit is turned aside by the ward `share` ([`magic_ward`]):
/// `rand() % 100`, `roll`, below `100·w` (`0x561B86`), so `⌈100·w⌉` per cent; before the
/// effect 26's own test, and nothing of the hit reaches the target.
pub fn warded(share: f32, roll: u32) -> bool {
    f64::from(roll) < 100.0 * f64::from(share)
}

/// The items' effect of the alchemy (`0x364`), by which a killer's victim drops a healing potion.
pub const ALCHEMY: u32 = 868;
/// The faces of the alchemy's roll, `R(0, 99)` (the effect 868's healing potion at a death,
/// `0x5346F8`; `drops::drops`).
pub const ALCHEMY_FACES: u32 = 100;

/// The items' effect of the light (`0x361`, the text 1133), by which its wearer's light on the
/// night reaches farther.
pub const LIGHT: u32 = 865;

/// The radius of a light on the night of the radius `radius` whose wearer's items have the effect
/// of the light `value` ([`LIGHT`], [`item_effect`]; `0x54A9C3`): grown by `value` per cent,
/// `r + r·v·0.01` truncated (`_ftol`), the radius as it was at a value of 0; a ridden mount's
/// light is its rider's, grown by the rider's value.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a whole number of world units, exact in a float"
)]
pub fn lit_radius(radius: f32, value: f32) -> f32 {
    if value == 0.0 {
        return radius;
    }
    // At the render thread's 53 bits (#589), as the draw lists' lights are taken there.
    let radius = f64::from(radius);
    (radius * f64::from(value) * f64::from(0.01_f32) + radius)
        .trunc()
        .max(0.0) as f32
}

/// The per cent of a rare effect's rolls of `faces` faces, `R(0, faces − 1)`, that fall below its
/// chance of the value `value` and the parameters `params` ([`rare_chance`]): the share of the
/// strikes or the deaths on which it holds, `⌈p⌉` of `faces` for a chance `p` not whole, which the
/// hero's list of bonuses tells (#1796).
pub fn rare_odds(value: f32, params: [f32; 3], faces: u32) -> f64 {
    let p = rare_chance(value, params);
    let holding = (0..faces).filter(|&roll| f64::from(roll) < p).count();
    f64::from(u32::try_from(holding).unwrap_or(faces)) * 100.0 / f64::from(faces.max(1))
}

/// Whether a strike stuns its defender (M18, `0x56D47C`–`0x56D805`, the first rare effect of the
/// strike, before the gold for the health's): `R(0, 99)`, `roll`, drawn for every strike by a
/// weapon that is not an art's shot, whatever the value, below the chance of the attacker's
/// stun's value `value` ([`rare_chance`], the balance's parameters `params` for 862,
/// `(300, 301, 75)`).
pub fn stuns(value: f32, params: [f32; 3], roll: u32) -> bool {
    f64::from(roll) < rare_chance(value, params)
}

/// The items' effect of the open wounds (`0x359`), which wounds the struck one that wears it.
pub const OPEN_WOUNDS: u32 = 857;
/// The seconds of a wound by the items' effect 857.
pub(super) const ITEMS_WOUND_SECONDS: f32 = 10.0;

/// The bound of a set's roll of the open wounds of the factor `c` on the difficulty's factor `d`
/// (`0x5351D1`): `⌊c·d⌋`, the product on the x87 unit truncated.
pub(super) fn wound_bound(c: f32, d: f32) -> u32 {
    whole_u32(f64::from(c) * f64::from(d))
}

/// The chance, a share of 1, that a set's roll of the factor `c` wounds on the difficulty's
/// factor `d`: `R(0, 100)` at most `⌊c·d⌋`.
pub fn wound_chance(c: f32, d: f32) -> f32 {
    to_f32(wound_bound(c, d) + 1) / 101.0
}

/// What a strike's rolls of the open wounds give the creature it struck ([`open_wound`]): the
/// seconds of its wound where one is given, and how many blood fountains of the part 100 they
/// call (`0x4E87E0(100, 1)`; docs/re/effects.md, "The blood fountain").
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wounding {
    pub seconds: Option<f32>,
    pub fountains: u8,
}

/// The open wound that a strike gives the creature it struck, which lives on
/// (`0x534FB8`–`0x535261`, the struck one's handler of the strike; docs/re/sets.md, M15; #1727),
/// and the blood fountains its rolls call. In turn, each roll drawn whatever came before:
///
/// - by the hero (`by_hero`) with the struck one's own items' effect 857 summed (`items`) above
///   0, `R(0, 100)` below the sum wounds it for 10 s, with a fountain, where it bleeds not yet;
/// - for each block of the attacker's sets reached (`sets`, [`set_bonuses::Stats::open_wounds`]),
///   `R(0, 100)` at most `⌊c·d⌋` calls a fountain whether it bleeds or not, and wounds it for
///   `10·d` s where it bleeds not yet;
///
/// "Bleeds" where it did before (`wounded`) or an earlier roll wounded it. The wound is the
/// effect 23 of the value `⌊x/10⌋`, `x` the strike's whole damage, 0 for a miss
/// ([`wound_value`]).
///
/// [`set_bonuses::Stats::open_wounds`]: crate::set_bonuses::Stats::open_wounds
pub fn open_wound(
    (items, by_hero): (f32, bool),
    (sets, d): ([Option<f32>; 2], f32),
    wounded: bool,
    dice: &mut impl Dice,
) -> Wounding {
    let mut given = Wounding::default();
    let mut bleeds = wounded;
    if by_hero && items > 0.0 {
        let roll = dice.below(101);
        if f64::from(roll) < f64::from(items) && !bleeds {
            given.seconds = Some(ITEMS_WOUND_SECONDS);
            given.fountains += 1;
            bleeds = true;
        }
    }
    for c in sets.into_iter().flatten() {
        let roll = dice.below(101);
        if roll <= wound_bound(c, d) {
            given.fountains += 1;
            if !bleeds {
                given.seconds = Some(stored(f64::from(d) * 10.0));
                bleeds = true;
            }
        }
    }
    given
}

/// The value of the wound that a strike of the whole damage `damage` gives (`0x53511B`):
/// `⌊damage/10⌋`.
pub fn wound_value(damage: u32) -> f32 {
    to_f32(damage / 10)
}

/// The most of the effect 866's value by the difficulty, 40 to 80 (`0x890974`…).
pub fn gold_for_health_cap(difficulty: Difficulty) -> f32 {
    [40.0, 50.0, 60.0, 70.0, 80.0][difficulty.index()]
}

/// A strike's damage `total` times its factor `factor` (the event's `+0x1C`, `0x56B130`) where the
/// factor lies between 0 and 500 and is not 1, else as it is: a factor of 0 scales nothing.
pub fn scaled(total: f32, factor: f32) -> f32 {
    if factor > 0.0 && factor < 500.0 && factor != 1.0 {
        total * factor
    } else {
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fire_passing_its_resistance_marks_for_the_fires_by_its_share() {
        let landed = |fire, resistance, through| Landed {
            rolled: [0.0, fire, 0.0, 0.0],
            resistance: [0.0, resistance, 0.0, 0.0],
            through: [0.0, through, 0.0, 0.0],
            ..Landed::default()
        };
        // As seen (docs/re/evidence/arts.md): 26..=31 against 7.09 with 20..=25 through gives
        // whole 18..=21, value 2.0..=2.5, 3.67..=4.37 s, gathered 3..=4; small fire's 13 ->
        // whole 9, value 0.85, 1.83 s, gathered 1.
        let low = spared_by_fire(&landed(26.0, 7.09, 20.0)).expect("marks");
        assert_eq!((low.whole, low.gathered), (18, 3));
        assert!((low.value - 2.0).abs() < 1e-6);
        assert!((low.seconds - (26.0 / 7.09)).abs() < 1e-4);
        let high = spared_by_fire(&landed(31.0, 7.09, 25.0)).expect("marks");
        assert_eq!((high.whole, high.gathered), (21, 4));
        assert!((high.value - 2.5).abs() < 1e-6);
        assert!((high.seconds - (31.0 / 7.09)).abs() < 1e-4);
        let small = spared_by_fire(&landed(13.0, 7.09, 8.5)).expect("marks");
        assert_eq!((small.whole, small.gathered), (9, 1));
        assert!((small.value - 0.85).abs() < 1e-5);
        assert!((small.seconds - (13.0 / 7.09)).abs() < 1e-4);
        // Boundary at knee 10.0 (`> 10.0` takes `0.5 * r + 10.0`, capped at 20.0).
        let at_knee = spared_by_fire(&landed(100.0, 10.0, 50.0)).expect("at knee");
        assert_eq!(
            (at_knee.whole, at_knee.gathered, at_knee.seconds),
            (50, 10, 10.0)
        );
        let over_knee = spared_by_fire(&landed(160.0, 10.0, 80.0)).expect("over knee");
        assert_eq!(
            (over_knee.whole, over_knee.gathered, over_knee.seconds),
            (80, 16, 18.0)
        );
        let capped = spared_by_fire(&landed(300.0, 10.0, 120.0)).expect("capped");
        assert_eq!(
            (capped.whole, capped.gathered, capped.seconds),
            (150, 30, 20.0)
        );
        assert!((capped.value - 12.0).abs() < 1e-5);
        // Large ratios clamp whole to 0xFFFF and gathered to 0xEFFF (from 0x10000).
        let huge = spared_by_fire(&landed(70_000.0, 1.0, 500.0)).expect("huge");
        assert_eq!(
            (huge.whole, huge.gathered, huge.seconds),
            (0xFFFF, 0xEFFF, 20.0)
        );
        let exact_cap = spared_by_fire(&landed(65_536.0, 1.0, 100.0)).expect("65536");
        assert_eq!(exact_cap.gathered, 0xEFFF);
        let below_cap = spared_by_fire(&landed(65_535.0, 1.0, 100.0)).expect("65535");
        assert_eq!(below_cap.gathered, 65_535);
        // Non-positive resistance caps cleanly at 20 s, 0xFFFF, 0xEFFF with `through * 0.1`.
        let zero_res = spared_by_fire(&landed(5.0, 0.0, 5.0)).expect("zero res");
        assert_eq!(
            (zero_res.whole, zero_res.gathered, zero_res.seconds),
            (0xFFFF, 0xEFFF, 20.0)
        );
        assert!((zero_res.value - 0.5).abs() < 1e-6);
        let neg_res = spared_by_fire(&landed(5.0, -2.0, 5.0)).expect("neg res");
        assert_eq!(
            (neg_res.whole, neg_res.gathered, neg_res.seconds),
            (0xFFFF, 0xEFFF, 20.0)
        );
        // None where fire does not strictly exceed resistance.
        assert_eq!(spared_by_fire(&landed(7.0, 7.0, 7.0)), None);
        assert_eq!(spared_by_fire(&landed(3.0, 7.0, 3.0)), None);
    }

    #[test]
    fn melee_disarm_chance_matches_0x4ea702_and_roll_boundaries() {
        assert_eq!(melee_disarm_chance(0, 0), 0);
        assert_eq!(melee_disarm_chance(1, 0), 110);
        assert_eq!(melee_disarm_chance(1, 1), 55);
        assert_eq!(melee_disarm_chance(10, 0), 1100);
        assert_eq!(melee_disarm_chance(10, 10), 100);
        assert_eq!(melee_disarm_chance(90, 0), 9900);
        assert_eq!(melee_disarm_chance(91, 0), DISARM_MAX_CHANCE);
        assert_eq!(melee_disarm_chance(255, 0), DISARM_MAX_CHANCE);

        assert!(!melee_disarms(0, 0, 0));
        assert!(melee_disarms(10, 10, 99));
        assert!(!melee_disarms(10, 10, 100));
        assert!(melee_disarms(10, 10, DISARM_ROLL_FACES + 99));
        assert!(!melee_disarms(10, 10, DISARM_ROLL_FACES + 100));
    }

    #[test]
    fn strike_kind_word_landing_carries_weapon_and_disarm_predicates() {
        assert_eq!(Kind::Plain.hurled(), None);
        assert_eq!(Kind::Art.hurled(), None);
        assert_eq!(Kind::Flung.hurled(), None);
        assert_eq!(Kind::StruckDown.hurled(), None);
        assert_eq!(
            Kind::Hurled([1.0, 2.0, 3.0, 4.0]).hurled(),
            Some([1.0, 2.0, 3.0, 4.0])
        );

        assert!(!Kind::Plain.marks());
        assert!(Kind::Art.marks());
        assert!(Kind::Flung.marks());
        assert!(Kind::StruckDown.marks());

        assert!(!Word::None.ticks());
        assert!(Word::Tick.ticks());
        assert!(!Word::Burn.ticks());
        assert!(!Word::StruckDown.ticks());

        assert!(!Word::None.skips_dot_triggers());
        assert!(Word::Tick.skips_dot_triggers());
        assert!(Word::Burn.skips_dot_triggers());
        assert!(!Word::StruckDown.skips_dot_triggers());

        // `fixed_damages` rejects all-fractional (<1) sums and keeps any truncated non-zero.
        assert_eq!(fixed_damages(None), None);
        assert_eq!(fixed_damages(Some([0.9, -0.9, 0.0, 0.5])), None);
        assert_eq!(
            fixed_damages(Some([0.0, 1.0, 0.0, 0.0])),
            Some([0.0, 1.0, 0.0, 0.0])
        );

        // `carries_weapon`
        assert!(carries_weapon(
            Kind::Hurled([5.0; 4]),
            Word::Tick,
            Some([1.0; 4]),
            true,
            false
        ));
        assert!(!carries_weapon(Kind::Flung, Word::None, None, false, true));
        assert!(carries_weapon(Kind::Plain, Word::None, None, false, true));
        assert!(carries_weapon(
            Kind::Art,
            Word::Burn,
            Some([0.5; 4]),
            false,
            true
        ));
        assert!(!carries_weapon(Kind::Plain, Word::None, None, false, false));
        assert!(!carries_weapon(Kind::Plain, Word::None, None, true, true));
        assert!(!carries_weapon(Kind::Plain, Word::Tick, None, false, true));
        assert!(!carries_weapon(
            Kind::Plain,
            Word::None,
            Some([2.0, 0.0, 0.0, 0.0]),
            false,
            true
        ));

        // `landing`
        assert_eq!(
            landing(Kind::Plain, Some([3.0, 0.0, 0.0, 0.0]), Some(5)),
            Landing::Sure
        );
        assert_eq!(
            landing(Kind::Plain, Some([0.5, 0.0, 0.0, 0.0]), Some(5)),
            Landing::Plain
        );
        assert_eq!(landing(Kind::Art, None, Some(4)), Landing::Art(4));
        assert_eq!(landing(Kind::Art, None, None), Landing::Sure);
        assert_eq!(landing(Kind::Flung, None, Some(2)), Landing::Art(2));

        // `is_melee_disarm_strike`
        assert!(is_melee_disarm_strike(
            Kind::Plain,
            Word::None,
            None,
            false,
            false
        ));
        assert!(is_melee_disarm_strike(
            Kind::Art,
            Word::None,
            Some([0.2; 4]),
            false,
            false
        ));
        assert!(!is_melee_disarm_strike(
            Kind::Plain,
            Word::None,
            None,
            true,
            false
        ));
        assert!(!is_melee_disarm_strike(
            Kind::Plain,
            Word::None,
            None,
            false,
            true
        ));
        assert!(!is_melee_disarm_strike(
            Kind::Plain,
            Word::Tick,
            None,
            false,
            false
        ));
        assert!(!is_melee_disarm_strike(
            Kind::Plain,
            Word::Burn,
            None,
            false,
            false
        ));
        assert!(!is_melee_disarm_strike(
            Kind::Plain,
            Word::None,
            Some([1.0, 0.0, 0.0, 0.0]),
            false,
            false
        ));
        assert!(!is_melee_disarm_strike(
            Kind::Flung,
            Word::None,
            None,
            false,
            false
        ));
        assert!(!is_melee_disarm_strike(
            Kind::Hurled([2.0; 4]),
            Word::None,
            None,
            false,
            false
        ));
        assert!(!is_melee_disarm_strike(
            Kind::StruckDown,
            Word::None,
            None,
            false,
            false
        ));
    }

    #[test]
    fn adjust_defender_resistances_zeros_on_tick_and_pierces_physical_only_when_positive() {
        let mut res = [80.0, 40.0, 20.0, 10.0];
        adjust_defender_resistances(&mut res, false, Some(200.0));
        assert_eq!(res, [40.0, 40.0, 20.0, 10.0]);

        let mut zero_pierce = [80.0, 40.0, 20.0, 10.0];
        adjust_defender_resistances(&mut zero_pierce, false, Some(0.0));
        assert_eq!(zero_pierce, [80.0, 40.0, 20.0, 10.0]);

        let mut neg_pierce = [80.0, 40.0, 20.0, 10.0];
        adjust_defender_resistances(&mut neg_pierce, false, Some(-50.0));
        assert_eq!(neg_pierce, [80.0, 40.0, 20.0, 10.0]);

        let mut ticked = [80.0, 40.0, 20.0, 10.0];
        adjust_defender_resistances(&mut ticked, true, Some(200.0));
        assert_eq!(ticked, [0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn foe_caster_here_and_object_strikes_follow_side_and_turned_rules() {
        use crate::minds::{Mind, Spot};

        let make = |side: u8, turned: bool| {
            let mut mind = Mind::new(
                Spot::new(0.0, 0.0),
                0,
                (false, false),
                None,
                [100.0, 200.0],
                (100, 1),
            );
            mind.side = side;
            mind.turned = turned;
            mind
        };
        let enemy = make(2, false);
        let ally = make(1, false);
        let turned_enemy = make(2, true);
        let turned_ally = make(1, true);

        // Hero-side never foes hero-side.
        assert!(!foe((true, None), (true, None)));
        // Hero-side vs creature follows `hostile()` (both directions).
        assert!(foe((true, None), (false, Some(&enemy))));
        assert!(foe((false, Some(&enemy)), (true, None)));
        assert!(!foe((true, None), (false, Some(&ally))));
        assert!(!foe((false, Some(&ally)), (true, None)));
        // Creature vs creature: `hostile_to` XOR `(one.turned || other.turned)`.
        assert!(foe((false, Some(&enemy)), (false, Some(&ally))));
        assert!(!foe((false, Some(&enemy)), (false, Some(&enemy))));
        assert!(foe((false, Some(&turned_enemy)), (false, Some(&enemy))));
        assert!(foe((false, Some(&enemy)), (false, Some(&turned_enemy))));
        assert!(!foe((false, Some(&turned_enemy)), (false, Some(&ally))));
        assert!(!foe((false, Some(&enemy)), (false, Some(&turned_ally))));
        // Non-creature fallback is always true.
        assert!(foe((false, None), (true, None)));
        assert!(foe((true, None), (false, None)));
        assert!(foe((false, None), (false, None)));

        assert!(caster_here((true, None)));
        assert!(caster_here((false, Some(&enemy))));
        assert!(!caster_here((false, None)));

        assert!(object_strikes((true, None), (false, Some(&enemy))));
        assert!(!object_strikes((true, None), (false, Some(&ally))));
        assert!(!object_strikes((false, None), (false, Some(&enemy))));
    }
}
