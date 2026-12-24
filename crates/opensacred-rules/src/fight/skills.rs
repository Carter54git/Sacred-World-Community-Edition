//! A creature's skills as its fight takes them (docs/re/character.md): its slots ([`skills()`],
//! [`hero_slots`]), the items' and the sets' bonuses to them ([`skill_bonuses`]), their curves
//! ([`Curves`], [`EffectCurves`]) and the lines of their effects ([`skill_effects`]).

use super::*;

/// The skills a creature of `base` counts at level `level`, and their levels: an NPC the first
/// of its slots, none below level 3, one up to 6, two up to 20, three up to 35, else all eight,
/// each at a third of its level (`0x564D60`); a hero its first two slots and those it learnt,
/// each at its base level ([`Base::levels`], at least 1; the stats' `+0x2C`…, #1522).
pub fn skills(base: &Base, level: u32, hero: bool) -> Vec<(u8, u32)> {
    if hero {
        return hero_slots(base);
    }
    let at = level / 3;
    base.skills
        .iter()
        .take(npc_slots(level))
        .filter(|&&skill| skill != 0)
        .map(|&skill| (skill, at))
        .collect()
}

/// How many of an NPC's first slots the level's setter raises at level `level` (`0x564D60`).
pub(super) fn npc_slots(level: u32) -> usize {
    match level {
        0..3 => 0,
        3..=6 => 1,
        7..=20 => 2,
        21..=35 => 3,
        _ => NPC_SLOTS,
    }
}

/// A hero's skills: its first two slots and those it learnt, each at its base level.
pub(super) fn hero_slots(base: &Base) -> Vec<(u8, u32)> {
    base.skills
        .iter()
        .zip(base.levels)
        .enumerate()
        .filter(|&(slot, (&skill, at))| skill != 0 && (slot < 2 || at > 0))
        .map(|(_, (&skill, at))| (skill, u32::from(at).max(1)))
        .collect()
}

/// The skills that the statistics window lists of a creature that is no hero at level `level`
/// (`0x6A9790` over the stats that `0x586C00` and `0x564D60` made): every slot that holds a
/// skill, in order, those that the level's setter raises at a third of the level and the others
/// at 0 (docs/re/character.md, #1546).
pub fn listed_skills(base: &Base, level: u32) -> Vec<(u8, u32)> {
    let raised = npc_slots(level);
    base.skills
        .iter()
        .enumerate()
        .filter(|&(_, &skill)| skill != 0)
        .map(|(slot, &skill)| (skill, if slot < raised { level / 3 } else { 0 }))
        .collect()
}

/// An attribute of base `b` grown by the level `level`, `b + (L − 1)·b/10` (`0x564D60`), the
/// division truncated toward 0 as the original's integers divide it: at the level 0 that a sector
/// without levels holds a creature at, `b` less a tenth of it, truncated (#2870).
pub fn grown_by(b: u32, level: u32) -> u32 {
    let b = i64::from(b);
    u32::try_from(b + b * (i64::from(level) - 1) / 10).unwrap_or(0)
}

/// The bonuses of the items and the sets of `holds` to the skills of `base`'s slots at level
/// `level` (the stats' `+0x34 + i`, cleared as the recomputation starts, `0x5796A0` at
/// `0x57AC6E`): each bonus that holds for the creature, its value grown by its attribute and
/// truncated, an effect `e` of 600 to 798 to the first slot that holds the skill `e − 599`
/// (`0x5824A0(slot, v, 0)`), the effect 849 to every slot; each set's skill to the first slot that
/// holds it (`0x571710`); each held within 0 and 255.
pub fn skill_bonuses(base: &Base, level: u32, holds: &Holds) -> [u8; SLOTS] {
    let items = &holds.items;
    let attributes = base.attributes.map(u32::from);
    let grown: [u32; 6] =
        std::array::from_fn(|i| grown_by(attributes[i], level) + u32::from(base.extras[i]));
    let mut sums = [0_i64; SLOTS];
    for bonus in items
        .iter()
        .flat_map(|item| item.bonuses)
        .filter(|bonus| bonus.holds(base.id))
    {
        let value = i64::from(whole_signed(bonus.value(grown)));
        match bonus.effect & 0xFFFF {
            effect @ 600..=798 => {
                let skill = u8::try_from(effect - 599).unwrap_or(0);
                if let Some(slot) = base.skills.iter().position(|&held| held == skill) {
                    sums[slot] += value;
                }
            }
            849 => {
                for sum in &mut sums {
                    *sum += value;
                }
            }
            _ => {}
        }
    }
    for &(skill, value) in &holds.sets.skills {
        if let Some(slot) = base.skills.iter().position(|&held| held == skill) {
            sums[slot] += i64::from(value);
        }
    }
    sums.map(|sum| u8::try_from(sum.clamp(0, 255)).unwrap_or(0))
}

/// The bonuses of the items of `holds` to the combat arts of a creature of `base` at level
/// `level` (`0x5796A0` at `0x57AC6E`): each bonus that holds for it of an effect below 200 or
/// above 999 (an art's id), its value grown by its attribute and truncated, as a word; a value
/// below 0, which `0x581F80` would refuse as a word past 255, is left out; then the sets' arts'
/// (`0x571710`). Their entries take them by [`crate::arts::Arts::set_bonuses`], with the sets'
/// bonus of every art held.
pub fn art_bonuses(base: &Base, level: u32, holds: &Holds) -> Vec<(u16, u16)> {
    let attributes = base.attributes.map(u32::from);
    let grown: [u32; 6] =
        std::array::from_fn(|i| grown_by(attributes[i], level) + u32::from(base.extras[i]));
    holds
        .items
        .iter()
        .flat_map(|item| item.bonuses)
        .filter(|bonus| bonus.holds(base.id))
        .filter_map(|bonus| {
            let effect = u16::try_from(bonus.effect & 0xFFFF).ok()?;
            if effect == 0 || (200..=999).contains(&effect) {
                return None;
            }
            let value = u16::try_from(whole_signed(bonus.value(grown))).ok()?;
            Some((effect, value))
        })
        .chain(
            holds
                .sets
                .arts
                .iter()
                .filter_map(|&(art, value)| Some((art, u16::try_from(value).ok()?))),
        )
        .collect()
}

/// The item effect `845_Konzentration`, which raises every weapon art's bonus.
pub const CONCENTRATION: u32 = 845;
/// The item effect `848_Agilitat`, which raises `A`'s and `D`'s multipliers.
pub const AGILITY: u32 = 848;
/// The item effect that raises every kind's resistance factor by a hundredth of its value
/// (`0x57AAF7`).
pub const RESISTANCES: u32 = 847;
/// The item effect that raises every kind's first damage multiplier by a hundredth of its value
/// (`0x57AC29`).
pub const DAMAGES: u32 = 860;

/// The bonus of the items of `holds` to every weapon art of a creature of `base` at level `level`
/// (`0x5796A0` at `0x57A9E3`): each slot of the effect [`CONCENTRATION`] that holds for it, its
/// value grown by its attribute and truncated, summed, at least 0;
/// [`crate::arts::Arts::set_bonuses`] gives it to each weapon art but 1019.
pub fn concentration(base: &Base, level: u32, holds: &Holds) -> u16 {
    let attributes = base.attributes.map(u32::from);
    let grown: [u32; 6] =
        std::array::from_fn(|i| grown_by(attributes[i], level) + u32::from(base.extras[i]));
    let sum: i32 = holds
        .items
        .iter()
        .flat_map(|item| item.bonuses)
        .filter(|bonus| bonus.holds(base.id) && bonus.effect & 0xFFFF == CONCENTRATION)
        .map(|bonus| whole_signed(bonus.value(grown)))
        .sum();
    u16::try_from(sum.max(0)).unwrap_or(u16::MAX)
}

/// A value truncated toward zero into an `i32`, as the client's `__ftol` stores a bonus.
pub(super) fn whole_signed(value: f32) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a bonus's value, far within the integers' range"
    )]
    let whole = value.trunc() as i32;
    whole
}

/// [`skills()`] of a hero who holds and wears what `holds` holds, each skill at its base level and
/// its items' and sets' bonus ([`skill_bonuses`]), as the skills' parts of the recomputation and
/// the statistics window take them (`0x566070`, `0x582450`), at most 255.
pub fn hero_skills(base: &Base, level: u32, holds: &Holds) -> Vec<(u8, u32)> {
    skills_held(base, level, true, holds)
}

/// [`skills()`] of a creature of `base` at level `level`, a hero or not (`hero`), that holds and
/// wears what `holds` holds: each skill at its level and its items' and sets' bonus
/// ([`skill_bonuses`]), at most 255, as `0x582450` reads a creature's level in a skill, its
/// slot's base and its bonus (a follower's test of an item and of its second weapon, its fight;
/// #2948).
pub fn skills_held(base: &Base, level: u32, hero: bool, holds: &Holds) -> Vec<(u8, u32)> {
    let bonuses = skill_bonuses(base, level, holds);
    skills(base, level, hero)
        .into_iter()
        .map(|(skill, at)| {
            let bonus = base
                .skills
                .iter()
                .position(|&held| held == skill)
                .map_or(0, |slot| u32::from(bonuses[slot]));
            (skill, (at + bonus).min(255))
        })
        .collect()
}

/// The riding skill (`Reiten`), which weighs a rider's `A` multiplier ([`combat_with`]).
pub const RIDING: u8 = 22;

/// A skill's per cent at level `level` (`0x566070`), of the balance's triple `[off, S, w]`:
/// `off` at level 1, `w` at level `S + 1`, `off + 2(w − off)(1 − 1/(1 + (level − 1)/S))`; none
/// below level 1. The world's x87 unit computes it at 53 bits and stores it as a float (#589,
/// #593): the float nearest the doubles' result, which single precision can miss by a bit.
pub(crate) fn curve(triple: [f32; 3], level: u32) -> f32 {
    stored(per_cent(triple, level))
}

/// Set 46's bonus at the wearer's level `level` (`0x565D70`): the Resistance skill's curves at a
/// quarter of the level, at least 1, each kind's over 100 to its resistance's factor, and its
/// pace's curve, which the pace takes added and truncated.
pub fn resistance_curves(rules: &Rules, level: u32) -> ([f32; KINDS], f32) {
    let at = (level / 4).max(1);
    (
        rules
            .curves
            .resistances
            .map(|triple| curve(triple, at) / 100.0),
        curve(rules.curves.pace, at),
    )
}

/// Set 48's bonus at the wearer's level `level` with a ranged weapon in hand: the Ranged Combat
/// skill's curves at a third of the level, at least 1, over 100 to `A`'s multiplier, and its
/// speed's, truncated, to the attack speed.
pub fn ranged_curves(rules: &Rules, level: u32) -> (f32, f32) {
    let at = (level / 3).max(1);
    let [attack, speed] = rules.curves.weapon(RANGED_COMBAT).unwrap_or_default();
    (curve(attack, at) / 100.0, curve(speed, at).trunc())
}

/// A skill's per cent at level `level` as the world's x87 unit computes it at 53 bits, before
/// it is stored ([`curve`]): the most health's raise keeps it on the unit (`0x5658F0`, #598).
pub(super) fn per_cent([off, steps, most]: [f32; 3], level: u32) -> f64 {
    if level < 1 || steps <= 0.0 {
        return 0.0;
    }
    let [off, steps, most] = [off, steps, most].map(f64::from);
    let x = (most - off) * (1.0 - 1.0 / (f64::from(level - 1) / steps + 1.0));
    x + x + off
}

/// The caster's magic lore's per cent (the skill 14, `MK…`) at its level among `skills`, which
/// raises the healing (`0x565D70`) and every kind of its spells' multipliers.
pub fn magic_lore(skills: &[(u8, u32)], rules: &Rules) -> f32 {
    skills
        .iter()
        .filter(|&&(skill, _)| skill == 14)
        .map(|&(_, at)| curve(rules.curves.magic, at))
        .sum()
}

/// The balance's triples of the skills' curves (`0x566070`): the damages' (2, `WK…`), the
/// attack's and the defence's (8, `W…AW`, `W…VW`), the regeneration's and the most health's (10,
/// `HR…AW`, `HP…VW`), the
/// defence's again (9, `P…`, with a shield `P…S`), each resistance's and the pace's (11, `R…Ph`,
/// `R…Fe`, `R…Ma`, `R…Gi`, `R…SP`), the weapon skills' attack and attack speed ([`WEAPON_SKILLS`]
/// by [`WEAPON_KEYS`]), and the magic lore's (14, `MK…`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Curves {
    pub(super) damage: [f32; 3],
    pub(super) magic: [f32; 3],
    pub(super) attack: [f32; 3],
    pub(super) defence: [f32; 3],
    pub(super) regeneration: [f32; 3],
    pub(super) health: [f32; 3],
    pub(super) parry: [f32; 3],
    pub(super) parry_shield: [f32; 3],
    pub(super) resistances: [[f32; 3]; KINDS],
    pub(super) pace: [f32; 3],
    /// Each weapon skill's of `A`'s multiplier and of the attack speed (`…AW`, `…SP`),
    /// [`WEAPON_SKILLS`] in turn; the ranged combat's (7) set 48 takes too (#1727).
    pub(super) weapons: [[[f32; 3]; 2]; 7],
    /// The skill 26's (`BA…`, at `0xAD45D8` to `0xAD45E0`), which the Dark Elf's traps take
    /// (#3135; **hypothesis**: the traps' lore).
    pub(super) traps: [f32; 3],
}

impl Default for Curves {
    /// The original's values.
    fn default() -> Self {
        Self {
            damage: [12.0, 50.0, 200.0],
            magic: [12.0, 50.0, 200.0],
            attack: [7.0, 50.0, 125.0],
            defence: [13.0, 50.0, 225.0],
            regeneration: [6.0, 50.0, 150.0],
            health: [4.0, 50.0, 130.0],
            parry: [15.0, 50.0, 250.0],
            parry_shield: [25.0, 50.0, 375.0],
            resistances: [
                [12.0, 50.0, 250.0],
                [12.0, 50.0, 200.0],
                [12.0, 50.0, 200.0],
                [12.0, 50.0, 200.0],
            ],
            pace: [1.0, 50.0, 10.0],
            weapons: WEAPON_SKILLS.map(|skill| {
                let attack = if matches!(skill, 6 | 24) {
                    [12.0, 50.0, 200.0]
                } else {
                    [9.0, 50.0, 150.0]
                };
                [attack, [6.0, 50.0, 100.0]]
            }),
            traps: [6.0, 50.0, 100.0],
        }
    }
}

/// The weapon skills (`0x566070`'s cases 3 to 7, 13 and 24; docs/re/fight.md, "The weapon
/// skills"), in the order of their curves.
pub const WEAPON_SKILLS: [u8; 7] = [3, 4, 5, 6, 7, 13, 24];

/// The first letters of [`WEAPON_SKILLS`]' balance keys, in turn (`STKoffAW` and so on).
pub(super) const WEAPON_KEYS: [&str; 7] = ["STK", "SK", "AK", "BK", "FEK", "KK", "FK"];

/// The skill of ranged combat, whose curves set 48 takes ([`ranged_curves`]).
pub(super) const RANGED_COMBAT: u8 = 7;

impl Curves {
    /// The weapon skill `skill`'s curves of `A`'s multiplier and of the attack speed, if it is
    /// one of [`WEAPON_SKILLS`].
    pub(super) fn weapon(&self, skill: u8) -> Option<[[f32; 3]; 2]> {
        let at = WEAPON_SKILLS.iter().position(|&of| of == skill)?;
        self.weapons.get(at).copied()
    }

    /// The triples of `balance`, the original's where it lacks them.
    pub(super) fn of(balance: &Balance) -> Self {
        let default = Self::default();
        let triple = |names: [&str; 3], or: [f32; 3]| {
            let mut values = or;
            for (value, name) in values.iter_mut().zip(names) {
                *value = balance.f32(name).unwrap_or(*value);
            }
            values
        };
        let resistance = |kind: usize, suffix: &str| {
            triple(
                [
                    &format!("Roff{suffix}"),
                    &format!("R__s{suffix}"),
                    &format!("R__w{suffix}"),
                ],
                default.resistances[kind],
            )
        };
        Self {
            damage: triple(["WKoff", "WK_s", "WK_w"], default.damage),
            magic: triple(["MKoff", "MK_s", "MK_w"], default.magic),
            attack: triple(["WoffAW", "W__sAW", "W__wAW"], default.attack),
            defence: triple(["WoffVW", "W__sVW", "W__wVW"], default.defence),
            regeneration: triple(["HRoffAW", "HR__sAW", "HR__wAW"], default.regeneration),
            health: triple(["HPoffVW", "HP__sVW", "HP__wVW"], default.health),
            parry: triple(["Poff", "P__s", "P__w"], default.parry),
            parry_shield: triple(["PoffS", "P__sS", "P__wS"], default.parry_shield),
            resistances: [
                resistance(0, "Ph"),
                resistance(1, "Fe"),
                resistance(2, "Ma"),
                resistance(3, "Gi"),
            ],
            pace: triple(["RoffSP", "R_s_SP", "R_w_SP"], default.pace),
            weapons: std::array::from_fn(|i| {
                let key = WEAPON_KEYS[i];
                [("AW", 0), ("SP", 1)].map(|(of, at)| {
                    triple(
                        [
                            &format!("{key}off{of}"),
                            &format!("{key}_s_{of}"),
                            &format!("{key}_w_{of}"),
                        ],
                        default.weapons[i][at],
                    )
                })
            }),
            traps: triple(["BAoff", "BA__s", "BA__w"], default.traps),
        }
    }
}

/// The balance's triples of the skills' curves that the statistics window lists (`0x566070`'s
/// text mode, docs/re/character.md, "The skills' effects"), each by its three keys, with the
/// original's values where the balance lacks them.
pub(super) const EFFECT_TRIPLES: [([&str; 3], [f32; 3]); 39] = [
    (["WKoff", "WK_s", "WK_w"], [12.0, 50.0, 200.0]),
    (["MKoff", "MK_s", "MK_w"], [12.0, 50.0, 200.0]),
    (["STKoffAW", "STK_s_AW", "STK_w_AW"], [9.0, 50.0, 150.0]),
    (["STKoffSP", "STK_s_SP", "STK_w_SP"], [6.0, 50.0, 100.0]),
    (["SKoffAW", "SK_s_AW", "SK_w_AW"], [9.0, 50.0, 150.0]),
    (["SKoffSP", "SK_s_SP", "SK_w_SP"], [6.0, 50.0, 100.0]),
    (["FKoffAW", "FK_s_AW", "FK_w_AW"], [12.0, 50.0, 200.0]),
    (["FKoffSP", "FK_s_SP", "FK_w_SP"], [6.0, 50.0, 100.0]),
    (["AKoffAW", "AK_s_AW", "AK_w_AW"], [9.0, 50.0, 150.0]),
    (["AKoffSP", "AK_s_SP", "AK_w_SP"], [6.0, 50.0, 100.0]),
    (["BKoffAW", "BK_s_AW", "BK_w_AW"], [12.0, 50.0, 200.0]),
    (["BKoffSP", "BK_s_SP", "BK_w_SP"], [6.0, 50.0, 100.0]),
    (["FEKoffAW", "FEK_s_AW", "FEK_w_AW"], [9.0, 50.0, 150.0]),
    (["FEKoffSP", "FEK_s_SP", "FEK_w_SP"], [6.0, 50.0, 100.0]),
    (["KKoffAW", "KK_s_AW", "KK_w_AW"], [9.0, 50.0, 150.0]),
    (["KKoffSP", "KK_s_SP", "KK_w_SP"], [6.0, 50.0, 100.0]),
    (["WoffAW", "W__sAW", "W__wAW"], [7.0, 50.0, 125.0]),
    (["WoffVW", "W__sVW", "W__wVW"], [13.0, 50.0, 225.0]),
    (["Poff", "P__s", "P__w"], [15.0, 50.0, 250.0]),
    (["PoffS", "P__sS", "P__wS"], [25.0, 50.0, 375.0]),
    (["HRoffAW", "HR__sAW", "HR__wAW"], [6.0, 50.0, 150.0]),
    (["HPoffVW", "HP__sVW", "HP__wVW"], [4.0, 50.0, 130.0]),
    (["RoffPh", "R__sPh", "R__wPh"], [12.0, 50.0, 250.0]),
    (["RoffFe", "R__sFe", "R__wFe"], [12.0, 50.0, 200.0]),
    (["RoffMa", "R__sMa", "R__wMa"], [12.0, 50.0, 200.0]),
    (["RoffGi", "R__sGi", "R__wGi"], [12.0, 50.0, 200.0]),
    (["RoffSP", "R_s_SP", "R_w_SP"], [1.0, 50.0, 10.0]),
    (["Medoff", "Med__s", "Med__w"], [12.0, 50.0, 300.0]),
    (["HMoff", "HM__s", "HM__w"], [6.0, 50.0, 100.0]),
    (["FMoff", "FM__s", "FM__w"], [6.0, 50.0, 100.0]),
    (["WMoff", "WM__s", "WM__w"], [6.0, 50.0, 100.0]),
    (["EMoff", "EM__s", "EM__w"], [6.0, 50.0, 100.0]),
    (["LMoff", "LM__s", "LM__w"], [6.0, 50.0, 100.0]),
    (["MMoff", "MM__s", "MM__w"], [6.0, 50.0, 100.0]),
    (["KOoff", "KO__s", "KO__w"], [12.0, 50.0, 300.0]),
    (["BAoff", "BA__s", "BA__w"], [6.0, 50.0, 100.0]),
    (["BLoff", "BL__s", "BL__w"], [6.0, 50.0, 100.0]),
    (["WToff", "WT__s", "WT__w"], [6.0, 50.0, 100.0]),
    (["HOMoff", "HOM__s", "HOM__w"], [6.0, 50.0, 100.0]),
];

/// The values of the skills' effects' lines: each of [`EFFECT_TRIPLES`] in its order, the riding's
/// integer triple (`ReitenSkOff`, `ReitenSKLev`, `ReitenSKMW`) and the horse's time
/// (`HorseOverrideTime`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct EffectCurves {
    pub(super) triples: Vec<[f32; 3]>,
    pub(super) riding: [f32; 3],
    pub(super) horse_time: f32,
}

impl Default for EffectCurves {
    /// The original's values.
    fn default() -> Self {
        Self {
            triples: EFFECT_TRIPLES.iter().map(|&(_, values)| values).collect(),
            riding: [67.0, 30.0, 100.0],
            horse_time: 10.0,
        }
    }
}

impl EffectCurves {
    /// The values of `balance`, the original's where it lacks them.
    pub(super) fn of(balance: &Balance) -> Self {
        let default = Self::default();
        let int = |name: &str, or: f32| {
            balance
                .i32(name)
                .and_then(|value| i16::try_from(value).ok())
                .map_or(or, f32::from)
        };
        Self {
            triples: EFFECT_TRIPLES
                .iter()
                .map(|&(names, or)| {
                    let mut values = or;
                    for (value, name) in values.iter_mut().zip(names) {
                        *value = balance.f32(name).unwrap_or(*value);
                    }
                    values
                })
                .collect(),
            riding: [
                int("ReitenSkOff", default.riding[0]),
                int("ReitenSKLev", default.riding[1]),
                int("ReitenSKMW", default.riding[2]),
            ],
            horse_time: balance
                .f32("HorseOverrideTime")
                .unwrap_or(default.horse_time),
        }
    }

    /// The triple whose first key is `first`.
    pub(super) fn triple(&self, first: &str) -> [f32; 3] {
        EFFECT_TRIPLES
            .iter()
            .position(|(names, _)| names[0] == first)
            .and_then(|at| self.triples.get(at))
            .copied()
            .unwrap_or_default()
    }
}

/// A line of a skill's effects in the statistics window (`0x566070`'s text mode): its texts by
/// their names, the game's text of a number or a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EffectLine {
    /// A text alone.
    Text(String),
    /// Texts joined by spaces and a value after a space: `%s %+d%%`, `%s %s %+d%%`, `%s %d%%`.
    Value(Vec<String>, String),
    /// A text, a colon, a space and a value: `%s: %d`, `%s: %.1fs`, `%s: %d%%`.
    Colon(String, String),
}

/// The lines of the skill `skill`'s effects at level `level` of a hero of level `hero_level`, a
/// shield in its hands where `shield` (`0x566070`'s text mode, docs/re/character.md, "The skills'
/// effects"): each value a curve of the balance at the level, truncated; none at level 0 nor of
/// the skill 30.
pub fn skill_effects(
    skill: u8,
    level: u32,
    hero_level: u32,
    shield: bool,
    rules: &Rules,
) -> Vec<EffectLine> {
    if level == 0 {
        return Vec::new();
    }
    let effects = &rules.effects;
    let at = |first: &str| ftol(curve(effects.triple(first), level));
    let text = |name: &str| name.to_owned();
    let signed = |names: &[&str], value: i64| {
        EffectLine::Value(
            names.iter().map(|&n| text(n)).collect(),
            format!("{value:+}%"),
        )
    };
    let pair = |attack: &str, speed: &str| {
        vec![signed(&["1074"], at(attack)), signed(&["1100"], at(speed))]
    };
    let kinds = |first: &str, value: i64| {
        ["1078", "1080", "1079", "1081"]
            .iter()
            .map(|&kind| signed(&[first, kind], value))
            .collect::<Vec<_>>()
    };
    let weapon = |key: &str, attack: &str, speed: &str| {
        let mut lines = vec![EffectLine::Text(text(key))];
        lines.extend(pair(attack, speed));
        lines
    };
    // The arts' skills (`0x565DC0`): the per cent their arts' times shorten by, and with the flag
    // 1 the bow's speed's curve (`FEK…SP`) after it.
    let arts = |first: &str, name: String, speed: bool| {
        let mut lines = vec![EffectLine::Value(
            vec![text("1107"), name],
            format!("{:+}%", at(first)),
        )];
        if speed {
            lines.push(signed(&["1100"], at("FEKoffSP")));
        }
        lines
    };
    let own_name = (9399 + u32::from(skill)).to_string();
    let l = to_f32(level);
    let h = to_f32(hero_level);
    match skill {
        1 => arts("HMoff", own_name, true),
        2 => kinds("1174", at("WKoff")),
        3 => pair("STKoffAW", "STKoffSP"),
        4 => pair("SKoffAW", "SKoffSP"),
        5 => weapon("EWT_AXT", "AKoffAW", "AKoffSP"),
        6 => weapon("EWT_2Waffen", "BKoffAW", "BKoffSP"),
        7 => weapon("EWT_FERNKAMPF", "FEKoffAW", "FEKoffSP"),
        8 => vec![
            signed(&["1074"], at("WoffAW")),
            signed(&["1075"], at("WoffVW")),
        ],
        9 => {
            let first = if shield { "PoffS" } else { "Poff" };
            vec![EffectLine::Value(
                vec![text("1075")],
                format!("{}%", at(first)),
            )]
        }
        10 => vec![
            signed(&["1073"], at("HPoffVW")),
            signed(&["1093"], at("HRoffAW")),
        ],
        11 => vec![
            signed(&["INVENTAR_RES_PHYSICAL"], at("RoffPh")),
            signed(&["INVENTAR_RES_FIRE"], at("RoffFe")),
            signed(&["INVENTAR_RES_MAGIC"], at("RoffMa")),
            signed(&["INVENTAR_RES_POISON"], at("RoffGi")),
            signed(&["1098"], at("RoffSP")),
        ],
        12 => vec![signed(&["1094"], at("Medoff"))],
        13 => weapon("EWT_KLINGENWAFFE", "KKoffAW", "KKoffSP"),
        // The magic lore's per cent goes through a hundredth of a hundred times it.
        14 => {
            let v = curve(effects.triple("MKoff"), level);
            kinds("1080", ftol(v * 100.0 * 0.01))
        }
        15 => arts("FMoff", own_name, true),
        16 => arts("WMoff", own_name, true),
        17 => arts("EMoff", own_name, true),
        18 => arts("LMoff", own_name, true),
        19 => arts("MMoff", own_name, true),
        20 | 27 | 31 => arts("KOoff", own_name, false),
        21 => vec![EffectLine::Text(text("UI_SKILL_MERCHANT"))],
        22 => {
            // The riding (`0x552790`, `0x552EF0`): its curve of 1, 100 and 50 at its level.
            let r = curve([1.0, 100.0, 50.0], level);
            let cap = 1.25 * h + 0.5;
            let effective = if l + h > cap {
                ftol(cap)
            } else {
                i64::from(level) + i64::from(hero_level)
            };
            let damage = ftol(100.0 * (1.0 + 0.01 * r).powf(1.5) + 0.5);
            let time = (1.0 + 0.01 * r) * effects.horse_time;
            let share = ftol(curve(effects.riding, level) + 0.5);
            vec![
                EffectLine::Colon(text("UI_EFFECTIVE_UEBERREITEN"), effective.to_string()),
                EffectLine::Colon(text("UI_SCHADEN_UEBERREITEN"), format!("{damage:+}%")),
                EffectLine::Colon(text("UI_DAUER_UEBERREITEN"), format!("{time:.1}s")),
                EffectLine::Colon(text("1166"), format!("{share}%")),
            ]
        }
        23 => {
            let share = |of: f32| to_f32_i64(ftol(100.0 * 1.1 * l / of)) * 0.01;
            let (low, high) = (share(h + 1.0), share(h / 3.0 + 1.0));
            vec![EffectLine::Colon(
                text("UI_TT_ENTWAFFNEN"),
                format!("{low:.2}% - {high:.2}%"),
            )]
        }
        24 => pair("FKoffAW", "FKoffSP"),
        25 => arts("KOoff", "1147".to_owned(), false),
        26 => arts("BAoff", own_name, true),
        28 => arts("BLoff", own_name, true),
        29 => arts("WToff", own_name, true),
        32 => arts("HOMoff", own_name, false),
        33 => {
            let y = (0.025 * l + 1.5).min(5.0);
            vec![
                EffectLine::Text(text("UI_TOOLTIP_SCHMIEDEN")),
                EffectLine::Colon(
                    text("UI_TOOLTIP_SCHMIEDEN_ITEM"),
                    ftol(0.25 * l + h).to_string(),
                ),
                EffectLine::Colon(
                    text("UI_TOOLTIP_SCHMIEDEN_NEXT"),
                    (40 * ftol(y) - 20).to_string(),
                ),
                // The share of the smith's price that the Dwarf asks, from the price's own
                // factor, where the original prints that factor as a per cent, 1.25% for 125.00%
                // at level 1 (1.27% for 126.58% at level 0; docs/decisions/interface.md,
                // "Smithing's cost as a share of the price").
                EffectLine::Colon(
                    text("UI_TOOLTIP_SCHMIEDEN_COST"),
                    format!("{:5.2}%", 100.0 * crate::smith::dwarf_price_factor(level)),
                ),
            ]
        }
        _ => Vec::new(),
    }
}
