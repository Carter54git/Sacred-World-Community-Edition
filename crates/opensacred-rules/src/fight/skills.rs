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

/// [`listed_skills`] of a creature that is no hero at level `level` wearing and holding `holds`
/// (`0x6A9790`, `0x582450`): each non-empty skill slot at `min(255, base + bonus)` where `bonus`
/// is its slot's [`skill_bonuses`] byte (`+0x34 + slot`).
pub fn listed_skills_held(base: &Base, level: u32, holds: &Holds) -> Vec<(u8, u32)> {
    let bonuses = skill_bonuses(base, level, holds);
    let raised = npc_slots(level);
    base.skills
        .iter()
        .enumerate()
        .filter(|&(_, &skill)| skill != 0)
        .map(|(slot, &skill)| {
            let at = if slot < raised { level / 3 } else { 0 };
            (skill, (at + u32::from(bonuses[slot])).min(255))
        })
        .collect()
}

/// An attribute of base `b` grown by the level `level`, `b + (L − 1)·b/10` (`0x564D60`), the
/// division truncated toward 0 as the original's integers divide it: at the level 0 that a sector
/// without levels holds a creature at, `b` less a tenth of it, truncated (#2870).
pub fn grown_by(b: u32, level: u32) -> u32 {
    let b = i64::from(b);
    u32::try_from(b + b * (i64::from(level) - 1) / 10).unwrap_or(0)
}

/// The pre-item grown attributes `a0..a5` of `base` at level `level` (`0x5796A0` before the
/// item-bonus loop, applying Platinum/Niobium `b3` hardening via [`Base::attribute`]).
fn grown_whole(base: &Base, level: u32) -> [u32; 6] {
    std::array::from_fn(|i| grown_by(base.attribute(i), level) + u32::from(base.extras[i]))
}

/// The bonuses of the items and the sets of `holds` to the skills of `base`'s slots at level
/// `level` (the stats' `+0x34 + i`, cleared as the recomputation starts, `0x5796A0` at
/// `0x57AC6E`): each bonus that holds for the creature, its value grown by its attribute and
/// truncated, an effect `e` of 600 to 798 to the first slot that holds the skill `e − 599`
/// (`0x5824A0(slot, v, 0)`), the effect 849 to every slot; each set's skill to the first slot that
/// holds it (`0x571710`, `0x5827E0(skill, v, 0)`); each call clamping the slot's bonus byte to
/// 0..=255 immediately.
pub fn skill_bonuses(base: &Base, level: u32, holds: &Holds) -> [u8; SLOTS] {
    let items = &holds.items;
    let grown = grown_whole(base, level);
    let mut sums = [0_u8; SLOTS];
    let add = |sum: &mut u8, delta: i64| {
        *sum = u8::try_from((i64::from(*sum) + delta).clamp(0, 255)).unwrap_or(0);
    };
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
                    add(&mut sums[slot], value);
                }
            }
            849 => {
                for sum in &mut sums {
                    add(sum, value);
                }
            }
            _ => {}
        }
    }
    for &(skill, value) in &holds.sets.skills {
        if let Some(slot) = base.skills.iter().position(|&held| held == skill) {
            add(&mut sums[slot], i64::from(value));
        }
    }
    sums
}

/// The ordered art-bonus steps of the items and sets of `holds` for a creature of `base` at level
/// `level` (`0x5796A0` at `0x57A9E3`, `0x57ACD3` and `0x57AE80`): first every holding item bonus
/// slot in item and slot order — [`CONCENTRATION`] (845) as [`arts::ArtBonus::WeaponArts`] and any
/// effect below 200 (except 0) or above 999 as [`arts::ArtBonus::Single`], its value grown by its
/// attribute and truncated, leaving out values below 0 which `0x581F80` would refuse past 255 —
/// then the sets' separate steps in ascending set order (`0x571710`). Their entries take them by
/// [`crate::arts::Arts::set_bonuses`].
pub fn art_bonuses(base: &Base, level: u32, holds: &Holds) -> Vec<arts::ArtBonus> {
    let grown = grown_whole(base, level);
    holds
        .items
        .iter()
        .flat_map(|item| item.bonuses)
        .filter(|bonus| bonus.holds(base.id))
        .filter_map(|bonus| {
            let effect = u16::try_from(bonus.effect & 0xFFFF).ok()?;
            let value = u16::try_from(whole_signed(bonus.value(grown))).ok()?;
            if u32::from(effect) == CONCENTRATION {
                Some(arts::ArtBonus::WeaponArts(value))
            } else if effect == 0 || (200..=999).contains(&effect) {
                None
            } else {
                Some(arts::ArtBonus::Single(effect, value))
            }
        })
        .chain(holds.sets.art_bonuses.iter().copied())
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

/// The pre-item grown attributes `a0..a5` of a creature of `base` at level `level` (`0x5796A0`
/// before the item-bonus loop; docs/re/items.md, "The bonus slots in the values (`0x5796A0`)"):
/// each `grown_by(base.attribute(i), level) + base.extras[i]`.
pub fn grown_attributes(base: &Base, level: u32) -> [f32; 6] {
    grown_whole(base, level).map(to_f32)
}

/// The per-slot bonuses of the items of `holds` to every weapon art of a creature of `base` at
/// level `level` (`0x5796A0` at `0x57A9E3`; docs/re/items.md, "The bonus effects that the code
/// reads"): each slot of the effect [`CONCENTRATION`] that holds for it, its value grown by its
/// attribute and truncated, as a word; negative values, which `0x581F80` masks to `u16` and
/// refuses past 255, are omitted; [`crate::arts::Arts::set_bonuses`] applies each slot in turn
/// to every weapon art except 1019.
pub fn concentration(base: &Base, level: u32, holds: &Holds) -> Vec<u16> {
    let grown = grown_whole(base, level);
    holds
        .items
        .iter()
        .flat_map(|item| item.bonuses)
        .filter(|bonus| bonus.holds(base.id) && bonus.effect & 0xFFFF == CONCENTRATION)
        .filter_map(|bonus| u16::try_from(whole_signed(bonus.value(grown))).ok())
        .collect()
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

/// The meditation skill (`Meditation`, `0x566070` case `0xC`, `0x5679D9`–`0x567AC1`;
/// docs/re/arts.md, "The regeneration"), which adds its curve's hundredth to the spells'
/// regeneration speed (`+0xEE`).
pub const MEDITATION: u8 = 12;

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
    /// The skill 12's (`Medoff`, `Med__s`, `Med__w`, at `0xAD45FC` to `0xAD4604`; `0x566070` case
    /// `0xC`), which raises the spells' regeneration speed (`+0xEE`).
    pub(super) meditation: [f32; 3],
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
            meditation: [12.0, 50.0, 300.0],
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
            meditation: triple(["Medoff", "Med__s", "Med__w"], default.meditation),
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
    // 1 the ranged speed curve (`FEK…SP`), which `combat_with` adds to `combat.cast` only while
    // an art of this skill is selected (`arts::raises_casts`, not weapon Attack Speed `1100`;
    // docs/decisions/interface.md, "Skill hover panels match applied effects").
    let arts = |first: &str, name: String, speed: bool| {
        let mut lines = vec![EffectLine::Value(
            vec![text("1107"), name.clone()],
            format!("{:+}%", at(first)),
        )];
        if speed {
            lines.push(EffectLine::Value(
                vec![text("tooltip-cast-speed"), name],
                format!("{:+}%", at("FEKoffSP")),
            ));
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
            // Mounted combat (`0x5796A0` at `0x57C549`–`0x57C634`) evaluates the riding curve at
            // `level.min(255) + 1` (docs/decisions/horses.md, "Riding skill tooltip matches
            // mounted combat attack multiplier").
            let share = ftol(curve(effects.riding, level.min(255) + 1) + 0.5);
            // Total trample damage multiplier without a leading `+` (docs/decisions/interface.md,
            // "Skill hover panels match applied effects").
            vec![
                EffectLine::Colon(text("UI_EFFECTIVE_UEBERREITEN"), effective.to_string()),
                EffectLine::Colon(text("UI_SCHADEN_UEBERREITEN"), format!("{damage}%")),
                EffectLine::Colon(text("UI_DAUER_UEBERREITEN"), format!("{time:.1}s")),
                EffectLine::Colon(text("1166"), format!("{share}%")),
            ]
        }
        23 => {
            // `0x566070` case 23 evaluates on the render thread's 53-bit x87 unit using the
            // single-precision constants `1.1f`, `1/3f`, and `0.01f`, clamped to
            // `DISARM_MAX_CHANCE` (99.99%) as `melee_disarm_chance` (`0x4EA702`) clamps the roll
            // (docs/decisions/interface.md, "Skill hover panels match applied effects").
            const SCALE: f32 = 1.1;
            const THIRD: f32 = 1.0 / 3.0;
            const CENT: f32 = 0.01;
            let numerator = f64::from(l) * f64::from(SCALE);
            let cap = f64::from(DISARM_MAX_CHANCE);
            let share = |denom: f64| (numerator / denom * 100.0).trunc().min(cap) * f64::from(CENT);
            let h = f64::from(h);
            let (low, high) = (share(h + 1.0), share(h * f64::from(THIRD) + 1.0));
            vec![EffectLine::Colon(
                text("UI_TT_ENTWAFFNEN"),
                format!("{low:.2}% - {high:.2}%"),
            )]
        }
        24 => pair("FKoffAW", "FKoffSP"),
        25 => arts("KOoff", "1147".to_owned(), false),
        26 => {
            // Ballistics also raises Dark Elf trap damage by `curve(BAoff, level)`%
            // (`Rules::trap_factor`; docs/decisions/interface.md, "Skill hover panels match
            // applied effects").
            let mut lines = arts("BAoff", own_name, true);
            lines.push(signed(&["tooltip-trap-damage"], at("BAoff")));
            lines
        }
        28 => arts("BLoff", own_name, true),
        29 => arts("WToff", own_name, true),
        32 => arts("HOMoff", own_name, false),
        33 => {
            let mut lines = vec![
                EffectLine::Text(text("UI_TOOLTIP_SCHMIEDEN")),
                EffectLine::Colon(
                    text("UI_TOOLTIP_SCHMIEDEN_ITEM"),
                    crate::smith::Smith::max_item_level(level, hero_level).to_string(),
                ),
            ];
            // Omit the next-tier line once the Dwarf reaches `smith::TOP_TIER`, where the
            // original clamps `y` and keeps repeating 180 (docs/decisions/interface.md,
            // "Smithing's next tier omitted at cap").
            if let Some(next) = crate::smith::Smith::next_tier_skill(level) {
                lines.push(EffectLine::Colon(
                    text("UI_TOOLTIP_SCHMIEDEN_NEXT"),
                    next.to_string(),
                ));
            }
            // The share of the smith's price that the Dwarf asks, from the price's own
            // factor, where the original prints that factor as a per cent, 1.25% for 125.00%
            // at level 1 (1.27% for 126.58% at level 0; docs/decisions/interface.md,
            // "Smithing's cost as a share of the price").
            lines.push(EffectLine::Colon(
                text("UI_TOOLTIP_SCHMIEDEN_COST"),
                format!("{:5.2}%", 100.0 * crate::smith::dwarf_price_factor(level)),
            ));
            lines
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smithing_tooltip_uses_smith_rules_and_omits_next_tier_at_cap() {
        let rules = Rules::default();
        assert_eq!(
            skill_effects(33, 19, 10, false, &rules),
            vec![
                EffectLine::Text("UI_TOOLTIP_SCHMIEDEN".into()),
                EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_ITEM".into(), "14".into()),
                EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_NEXT".into(), "20".into()),
                EffectLine::Colon(
                    "UI_TOOLTIP_SCHMIEDEN_COST".into(),
                    format!("{:5.2}%", 100.0 * crate::smith::dwarf_price_factor(19)),
                ),
            ]
        );
        assert_eq!(
            skill_effects(33, 20, 10, false, &rules)[1..3],
            [
                EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_ITEM".into(), "15".into()),
                EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_NEXT".into(), "60".into()),
            ]
        );
        assert_eq!(
            skill_effects(33, 179, 10, false, &rules)[1..3],
            [
                EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_ITEM".into(), "54".into()),
                EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_NEXT".into(), "180".into()),
            ]
        );
        assert_eq!(
            skill_effects(33, 180, 10, false, &rules),
            vec![
                EffectLine::Text("UI_TOOLTIP_SCHMIEDEN".into()),
                EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_ITEM".into(), "55".into()),
                EffectLine::Colon(
                    "UI_TOOLTIP_SCHMIEDEN_COST".into(),
                    format!("{:5.2}%", 100.0 * crate::smith::dwarf_price_factor(180)),
                ),
            ]
        );
        assert_eq!(
            skill_effects(33, 255, 20, false, &rules),
            vec![
                EffectLine::Text("UI_TOOLTIP_SCHMIEDEN".into()),
                EffectLine::Colon("UI_TOOLTIP_SCHMIEDEN_ITEM".into(), "83".into()),
                EffectLine::Colon(
                    "UI_TOOLTIP_SCHMIEDEN_COST".into(),
                    format!("{:5.2}%", 100.0 * crate::smith::dwarf_price_factor(255)),
                ),
            ]
        );
    }

    #[test]
    fn riding_skill_tooltip_attack_multiplier_uses_level_plus_one_capped_at_255() {
        let mut rules = Rules::default();
        let share = |rules: &Rules, level| {
            skill_effects(22, level, 10, false, rules)
                .into_iter()
                .find_map(|line| match line {
                    EffectLine::Colon(key, value) if key == "1166" => Some(value),
                    _ => None,
                })
                .expect("riding tooltip line 1166")
        };
        assert_eq!(share(&rules, 1), "69%");
        assert_eq!(share(&rules, 8), "81%");
        assert_eq!(
            skill_effects(22, 30, 10, false, &rules),
            vec![
                EffectLine::Colon("UI_EFFECTIVE_UEBERREITEN".into(), "13".into()),
                EffectLine::Colon("UI_SCHADEN_UEBERREITEN".into(), "136%".into()),
                EffectLine::Colon("UI_DAUER_UEBERREITEN".into(), "12.3s".into()),
                EffectLine::Colon("1166".into(), "100%".into()),
            ]
        );
        // Verify the `level.min(255)` cap matches `combat_with` (`0x57C549`).
        rules.effects.riding = [0.0, 500.0, 1_000.0];
        assert_eq!(share(&rules, 255), share(&rules, 300));
    }

    #[test]
    fn skill_bonuses_clamps_to_zero_and_255_on_each_call() {
        let mut base = Base::default();
        base.skills[0] = 2;
        base.skills[1] = 5;
        let item_of = |slots: &[(u32, i16)]| {
            let mut item = ItemValues::default();
            for (i, &(effect, value)) in slots.iter().enumerate() {
                item.bonuses[i] = Bonus {
                    condition: 0,
                    effect,
                    value,
                };
            }
            item
        };
        // Negative single-skill item bonus clamps at 0 before a later set bonus adds +3.
        let mut holds = Holds {
            items: vec![item_of(&[(601, -5)])],
            ..Holds::default()
        };
        holds.sets.skills.push((2, 3));
        assert_eq!(skill_bonuses(&base, 1, &holds)[0], 3);
        // Same via effect 849 (all skills): -5 clamps at 0 on every slot, then +3 sticks.
        let mut all_holds = Holds {
            items: vec![item_of(&[(849, -5)])],
            ..Holds::default()
        };
        all_holds.sets.skills.push((2, 3));
        assert_eq!(skill_bonuses(&base, 1, &all_holds)[0..2], [3, 0]);
        // Negative item bonus followed by positive item bonus clamps at 0 in between.
        let item_after_neg = Holds {
            items: vec![item_of(&[(601, -5), (601, 3)])],
            ..Holds::default()
        };
        assert_eq!(skill_bonuses(&base, 1, &item_after_neg)[0], 3);
        // +255 then +10 clamps at 255 before -5 subtracts down to 250.
        let high_then_neg = Holds {
            items: vec![item_of(&[(601, 255), (601, 10), (601, -5)])],
            ..Holds::default()
        };
        assert_eq!(skill_bonuses(&base, 1, &high_then_neg)[0], 250);
        // Same ceiling clamp via effect 849.
        let high_all = Holds {
            items: vec![item_of(&[(849, 255), (849, 10), (849, -5)])],
            ..Holds::default()
        };
        assert_eq!(skill_bonuses(&base, 1, &high_all)[0..2], [250, 250]);
        // Set bonus after high item bonus also clamps at 255.
        let mut high_set = Holds {
            items: vec![item_of(&[(601, 250)])],
            ..Holds::default()
        };
        high_set.sets.skills.push((2, 10));
        assert_eq!(skill_bonuses(&base, 1, &high_set)[0], 255);
    }

    #[test]
    fn art_bonuses_keeps_items_and_845_before_separate_set_steps() {
        let base = Base {
            id: 1,
            ..Base::default()
        };
        let mut item = ItemValues::default();
        item.bonuses[0] = Bonus {
            condition: 0,
            effect: 199,
            value: 1,
        };
        item.bonuses[1] = Bonus {
            condition: 0,
            effect: CONCENTRATION,
            value: 3,
        };
        item.bonuses[2] = Bonus {
            condition: 0,
            effect: 1000,
            value: 2,
        };
        item.bonuses[3] = Bonus {
            condition: 0,
            effect: 200,
            value: 4,
        };
        item.bonuses[4] = Bonus {
            condition: 0,
            effect: 999,
            value: 4,
        };
        item.bonuses[5] = Bonus {
            condition: 0,
            effect: 1080,
            value: -1,
        };
        item.bonuses[6] = Bonus {
            condition: 0x0200,
            effect: 1080,
            value: 7,
        };
        let mut holds = Holds {
            items: vec![item],
            ..Holds::default()
        };
        holds.sets.art_bonuses = vec![arts::ArtBonus::Single(1080, 4), arts::ArtBonus::All(5)];
        assert_eq!(
            art_bonuses(&base, 1, &holds),
            vec![
                arts::ArtBonus::Single(199, 1),
                arts::ArtBonus::WeaponArts(3),
                arts::ArtBonus::Single(1000, 2),
                arts::ArtBonus::Single(1080, 4),
                arts::ArtBonus::All(5),
            ]
        );
    }

    #[test]
    fn disarming_skill_effects_match_53_bit_x87_with_f32_constants() {
        let rules = Rules::default();
        // `0x566070` case 23: `(3, 2)` and `(5, 2)` catch f32 low rounding, and `(17, 8)` catches
        // both f32 and pure f64 high rounding (`5.10%` vs `5.09%`).
        for ((level, hero_level), expected) in [
            ((1, 1), "0.55% - 0.82%"),
            ((3, 2), "1.10% - 1.98%"),
            ((5, 2), "1.83% - 3.30%"),
            ((17, 8), "2.07% - 5.09%"),
            ((150, 1), "82.50% - 99.99%"),
            ((200, 1), "99.99% - 99.99%"),
        ] {
            assert_eq!(
                skill_effects(23, level, hero_level, false, &rules),
                vec![EffectLine::Colon(
                    "UI_TT_ENTWAFFNEN".into(),
                    expected.into()
                )],
                "disarming ({level}, {hero_level})",
            );
        }
    }

    #[test]
    fn cast_speed_skills_use_cast_speed_label_and_ballistics_adds_trap_damage() {
        let rules = Rules::default();
        for skill in [1_u8, 15, 16, 17, 18, 19, 28, 29] {
            let own = (9399 + u32::from(skill)).to_string();
            assert_eq!(
                skill_effects(skill, 5, 1, false, &rules),
                vec![
                    EffectLine::Value(vec!["1107".into(), own.clone()], "+19%".into()),
                    EffectLine::Value(vec!["tooltip-cast-speed".into(), own], "+19%".into()),
                ],
                "skill {skill}"
            );
        }
        assert_eq!(
            skill_effects(26, 5, 1, false, &rules),
            vec![
                EffectLine::Value(vec!["1107".into(), "9425".into()], "+19%".into()),
                EffectLine::Value(
                    vec!["tooltip-cast-speed".into(), "9425".into()],
                    "+19%".into()
                ),
                EffectLine::Value(vec!["tooltip-trap-damage".into()], "+19%".into()),
            ]
        );
        // Non-cast-speed arts skills omit the cast-speed line.
        for skill in [20_u8, 27, 31, 32] {
            assert_eq!(skill_effects(skill, 5, 1, false, &rules).len(), 1);
        }
    }

    #[test]
    fn skill_and_art_bonuses_apply_platinum_and_niobium_b3_hardening() {
        let mut skills = [0; SLOTS];
        skills[0] = 2;
        let mut base = Base {
            attributes: [10, 10, 10, 20, 10, 10],
            skills,
            ..Base::default()
        };
        let mut item = ItemValues::default();
        item.bonuses[0] = Bonus {
            condition: 0,
            effect: 601 | (4 << 16),
            value: 10,
        };
        item.bonuses[1] = Bonus {
            condition: 0,
            effect: 1001 | (4 << 16),
            value: 10,
        };
        item.bonuses[2] = Bonus {
            condition: 0,
            effect: CONCENTRATION | (4 << 16),
            value: 10,
        };
        let holds = Holds {
            items: vec![item],
            ..Holds::default()
        };

        for (hardened, attr, bonus) in [
            (Hardened::No, 20.0, 2),
            (Hardened::Platinum, 30.0, 3),
            (Hardened::Niobium, 40.0, 4),
        ] {
            base.hardened = hardened;
            assert_eq!(grown_attributes(&base, 1)[3], attr);
            assert_eq!(skill_bonuses(&base, 1, &holds)[0], bonus);
            assert_eq!(
                art_bonuses(&base, 1, &holds),
                vec![
                    arts::ArtBonus::Single(1001, u16::from(bonus)),
                    arts::ArtBonus::WeaponArts(u16::from(bonus)),
                ]
            );
            assert_eq!(concentration(&base, 1, &holds), vec![u16::from(bonus)]);
        }
    }

    #[test]
    fn listed_skills_held_adds_item_bonuses_and_caps_at_255() {
        let mut skills = [0; SLOTS];
        skills[0] = 6;
        skills[1] = 14;
        let base = Base {
            skills,
            ..Base::default()
        };
        let mut item = ItemValues::default();
        // Effect 613 -> skill 14 (+4 on unraised slot 1), effect 849 -> all slots (+3).
        item.bonuses[0] = Bonus {
            condition: 0,
            effect: 613,
            value: 4,
        };
        item.bonuses[1] = Bonus {
            condition: 0,
            effect: 849,
            value: 3,
        };
        let holds = Holds {
            items: vec![item],
            ..Holds::default()
        };
        // Level 6 raises slot 0 alone to `6 / 3 = 2`; slot 1 stays 0 base, +7 bonus -> 7.
        assert_eq!(listed_skills(&base, 6), [(6, 2), (14, 0)]);
        assert_eq!(listed_skills_held(&base, 6, &holds), [(6, 5), (14, 7)]);

        // Total caps at 255 even when base + bonus exceeds 255.
        let mut huge = ItemValues::default();
        huge.bonuses[0] = Bonus {
            condition: 0,
            effect: 849,
            value: 250,
        };
        let holds = Holds {
            items: vec![huge],
            ..Holds::default()
        };
        assert_eq!(listed_skills_held(&base, 30, &holds), [(6, 255), (14, 255)]);
    }

    #[test]
    fn attribute_blue_tracks_non_zero_clamped_item_bonuses_without_sets() {
        let rules = Rules::default();
        // Pre-item: a0 = 20, a1 = 0, a2 = 0, a3 = 20 (40 on Niobium), a4 = 10, a5 = 20.
        let mut base = Base {
            attributes: [20, 0, 0, 20, 10, 20],
            hardened: Hardened::Niobium,
            ..Base::default()
        };
        // No items and only set attributes + Niobium hardening -> zero blue bits.
        let mut set_only = Holds::default();
        set_only.sets.attributes = [10.0, 0.0, 10.0, 10.0, 0.0, 0.0];
        let plain = combat(&base, 1, set_only.clone(), &[], &rules);
        assert_eq!(plain.attribute_blue, 0);
        for i in 0..7 {
            assert!(!plain.attribute_is_blue(i));
        }

        // Items:
        // - a0 (815): +5 -> blue (bit 0)
        // - a1 (816): -5 against pre_item 0 + set 0 -> clamped to 0 -> NOT blue (bit 1)
        // - a2 (817): -5 against pre_item 0 + set 10 -> clamped to -5 != 0 -> blue (bit 2)
        // - a3 (818): no item, set +10, Niobium -> NOT blue (bit 3)
        // - a4 (819): +5 and -5 cancelling to 0 -> NOT blue (bit 4)
        // - a5 (820): -3 against pre_item 20 -> clamped to -3 != 0 -> blue (bit 5)
        let mut item = ItemValues::default();
        item.bonuses[0] = Bonus {
            condition: 0,
            effect: 815,
            value: 5,
        };
        item.bonuses[1] = Bonus {
            condition: 0,
            effect: 816,
            value: -5,
        };
        item.bonuses[2] = Bonus {
            condition: 0,
            effect: 817,
            value: -5,
        };
        item.bonuses[3] = Bonus {
            condition: 0,
            effect: 819,
            value: 5,
        };
        item.bonuses[4] = Bonus {
            condition: 0,
            effect: 819,
            value: -5,
        };
        item.bonuses[5] = Bonus {
            condition: 0,
            effect: 820,
            value: -3,
        };
        let mut holds = set_only;
        holds.items.push(item);
        let with_items = combat(&base, 1, holds, &[], &rules);
        let expected = (1_u8 << 0) | (1_u8 << 2) | (1_u8 << 5);
        assert_eq!(with_items.attribute_blue, expected);
        assert!(with_items.attribute_is_blue(0));
        assert!(!with_items.attribute_is_blue(1));
        assert!(with_items.attribute_is_blue(2));
        assert!(!with_items.attribute_is_blue(3));
        assert!(!with_items.attribute_is_blue(4));
        assert!(with_items.attribute_is_blue(5));
        assert!(!with_items.attribute_is_blue(6));
        let mut all_bits = with_items;
        all_bits.attribute_blue = u8::MAX;
        assert!(!all_bits.attribute_is_blue(6));

        // Level 0 escort (`grown_by(20, 0) == 18`) with +1 item (`815`) sets bit 0 cleanly.
        base.hardened = Hardened::No;
        let mut escort_item = ItemValues::default();
        escort_item.bonuses[0] = Bonus {
            condition: 0,
            effect: 815,
            value: 1,
        };
        let escort = combat(
            &base,
            0,
            Holds {
                items: vec![escort_item],
                ..Holds::default()
            },
            &[],
            &rules,
        );
        assert!(escort.attribute_is_blue(0));
        assert!(!escort.attribute_is_blue(1));
    }
}
