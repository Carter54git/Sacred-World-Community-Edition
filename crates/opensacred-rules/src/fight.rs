//! The fight's rules as far as the game follows them (docs/re/fight.md): the creatures' levels
//! and the bosses' and champions' ranks, their health, their attack, defence, damage and
//! resistances by their skills, their items, their sets and their effects, a strike's hit, its
//! damage, its poison and its rare effects ([`rare`]), the terror, the items' values and their
//! maker, the regeneration, the hero's experience and levels, the skills' effects as the
//! statistics window lists them, and the health rings. `opensacred-game` (`fight`) keeps the components, the
//! resources and the systems that call them; this module is the rules alone.

use std::collections::HashMap;

use opensacred_data::tables::{Balance, Creature, Weapon, WeaponModifier};

use crate::arts;
use crate::drops::{self, Difficulty};
use crate::hero;
use crate::set_bonuses::Special;
use crate::spawning::{Dice, SpawnValues};
pub use adder::*;
pub use base::*;
pub use combat::*;
pub use experience::*;
pub use items::*;
pub use levels::*;
pub use ranks::*;
pub use rings::*;
pub use rules::*;
pub use skills::*;
pub use strikes::*;
pub use templates::*;

/// The hero's first level, at which a new hero starts (`Experience::default`) and by which the
/// start script's creatures are made.
pub const HERO_LEVEL: u32 = 1;
/// The share of the cap of a creature's damage to a player by the difficulty, bronze's first
/// (the floats `0x890670`, `0x8912B0`, `0x89090C`, `0x8912B4`, and none on niobium), and the
/// cap's factor (`0x8912B8`; [`Rules::player_cap`]).
const CAPS: [f32; 5] = [0.5, 0.625, 0.75, 0.875, 1.0];
const CAP_FACTOR: f32 = 0.32258;

/// The cap's level terms, `(CAP_LEVEL_TIMES·(E + CAP_LEVEL_PLUS))^CAP_POWER`
/// ([`Rules::player_cap`], `0x56DA04`…`0x56DA9F`).
const CAP_LEVEL_TIMES: f64 = 6.0;
const CAP_LEVEL_PLUS: f64 = 9.0;
const CAP_POWER: f64 = 1.5;

/// The kinds of damage: physical, fire, magic and poison.
pub const KINDS: usize = 4;

/// The rows of the table of `A` and `D` at `0x956C80`, all alike: the per cent of the attributes
/// `a0` and `a2` that the attack takes, and of an item's `A`, and the same of the defence
/// (docs/re/fight.md, "An NPC's attack, defence and damage").
const ATTACK: [f32; 3] = [50.0, 50.0, 100.0];
const DEFENCE: [f32; 3] = [20.0, 80.0, 100.0];

/// A creature's regeneration (`0x562730`): its value (`+0x138`) and what it has gathered toward
/// its next health (`+0x13C`, a whole number).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regenerates {
    pub value: f32,
    kept: u32,
}

impl Regenerates {
    pub fn new(value: f32) -> Self {
        Self { value, kept: 0 }
    }

    /// Gathers `value · rate · seconds`, the seconds of the world's tick, and gives the health it
    /// makes (`0x562730`): the sum with what was kept taken whole at each tick, each 4,096 of it
    /// one health, the remainder kept the low ten bits of what was gathered when it gives any
    /// (the original's mask `0x3FF`, not `0xFFF`), so that a tick's step above 1,024 loses its
    /// overshoot's 1,024s (#616). A creature at its most health, `full`, or at 0 gathers
    /// nothing and keeps nothing.
    pub fn gather(&mut self, rate: f32, seconds: f32, full: bool) -> u32 {
        if full {
            self.kept = 0;
            return 0;
        }
        let gathered = whole_f64(
            f64::from(self.value) * f64::from(rate) * f64::from(seconds) + f64::from(self.kept),
        );
        if gathered < 4096 {
            self.kept = gathered;
            return 0;
        }
        self.kept = gathered & 0x3FF;
        gathered >> 12
    }
}

/// The regeneration value of a creature of `base` at level `level` (`0x5796A0`), a whole number:
/// `2·a3`, its attribute 3 raised by its level (`1.5·a3` and `a3` of a hostile creature on
/// platinum and niobium, [`Hardened`]), raised by each slot of its skill 10 in turn (`0x566070`;
/// [`regeneration_with`]).
pub fn regeneration(base: &Base, level: u32, skills: &[(u8, u32)], rules: &Rules) -> f32 {
    regeneration_with(base, level, skills, &[], rules)
}

/// [`regeneration`] with the creature's effects `effects`: before the skill, each effect 12 takes
/// the value `r` times 1 plus its own, truncated (`0x5796A0`); then each slot of the skill 10
/// takes it to `r·v·0.01 + r`, truncated, `v` the slot's per cent stored as a float, the product
/// first and at 53 bits, the 0.01 [`HUNDREDTH`] (`0x567D62`; docs/re/fight.md, "The regeneration
/// value").
pub fn regeneration_with(
    base: &Base,
    level: u32,
    skills: &[(u8, u32)],
    effects: &[Effect],
    rules: &Rules,
) -> f32 {
    let b3 = base.attribute(3);
    let mut value = to_f32(
        base.hardened
            .regeneration(grown_by(b3, level) + u32::from(base.extras[3])),
    );
    for effect in effects.iter().filter(|e| e.id == effects::REGENERATION) {
        value = quickened(value, f64::from(effect.value) + 1.0);
    }
    for &(_, at) in skills.iter().filter(|&&(skill, _)| skill == 10) {
        let r = f64::from(value);
        let per_cent = f64::from(curve(rules.curves.regeneration, at));
        value = to_f32(whole_f64(r * per_cent * HUNDREDTH + r));
    }
    value
}

/// How near its nearest hostile puts the hero in the fight, in world units, but where it holds a
/// ranged weapon ([`in_fight_within`]).
pub const IN_FIGHT_WITHIN: f32 = 350.0;

/// How near its nearest hostile puts the hero in the fight, in world units: the client's `+0x200`
/// bit `0x8000`, which the hero's look sets and clears (`0x547070`), in which the hero stands in
/// its fight stance and regenerates at `RegInFight`: within [`IN_FIGHT_WITHIN`], within 1,000
/// where it holds a `ranged` weapon (the kinds 7, 12, 13 and 14, `0x427A40`, `0x427ED0`; #2914).
pub fn in_fight_within(ranged: bool) -> f32 {
    if ranged { ENEMY_NEAR } else { IN_FIGHT_WITHIN }
}
/// How near a hostile makes the hero regenerate at `RegEnemyNear` (`0x562730`).
const ENEMY_NEAR: f32 = 1000.0;

/// The balance's values that a creature's fight takes: the points of the level's factor of the
/// health of a creature not a hero (`HP_s1`…`HP_w5`) and the difficulty's `ProzHP`; the offset
/// of the level's factor of the attributes (`BalStatOff`), the divisors of each kind's damage
/// and resistance multipliers (`BalChar*D`, `BalChar*R`) and of the resistances
/// (`BalanceRes*`), and the factors of all damages and resistances (`BalanceDmg`, `BalanceRes`);
/// the experience's factor of the difficulty (`ProzExp`) and the levels' (`UnterExpAnteil`,
/// `UnterExpVoll`, `ObereEXPVoll`); the difficulty's factors of the strikes between the hero and
/// the creatures (`ProzAW`, `ProzDmg`, `ProzRes`) and its scaling of the creatures' levels
/// (`BaseOffLevel`, `OffLevelProz`), each the balance's row's value of its column; the hero's rates
/// of regeneration fighting, with a
/// hostile near and without (`RegInFight`, `RegEnemyNear`, `RegNoEnemy`); the distances and the
/// share of the range's factor of an attack (`FernAWMin`, `FernAWMax`, `FernAWProz`); the
/// bands of the factor of a creature's strike at the hero by its level (`WaffenAll`,
/// `AllOverLv`); the guns' ranges and fall-offs (`HandGunRange`, `HandGunFalloff`, `RifleRange`,
/// `RifleFalloff`, [`Rules::gun_falloff`]); the factor of each arrow of a multi-shot, to the power of their number
/// (`Multipfeil`, `0x56D173`); the divisor of the attribute `a0`'s part of the Gladiator's
/// 1016's effect (`BalanceGeschick`, [`Rules::glance_factor`]); and the span of the items'
/// values that their levels spread over (`SpawnWeaponMin`, `SpawnWeaponMax`, [`item_level`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    points: Vec<(f32, f32)>,
    factor: f32,
    stat_offset: f32,
    damage_divisors: [f32; KINDS],
    resistance_divisors: [f32; KINDS],
    resistances: [f32; KINDS],
    balance: [f32; 2],
    experience: [f32; 4],
    difficulty: [f32; 3],
    scale: [f32; 2],
    cap: f32,
    regeneration: [f32; 3],
    /// How the difficulty hardens a creature hostile to the hero.
    hardened: Hardened,
    /// The difficulty they are of, on which the item maker makes the items (#2266).
    of: Difficulty,
    curves: Curves,
    effects: EffectCurves,
    level_cap: f32,
    /// The fade's `S1` and `S2` of the difficulty ([`fade`]): the row `StartLevMulti`'s values
    /// `d + 1` and `d + 2` up to gold, its fifth and [`PLATINUM_FADE_END`] on platinum, none on
    /// niobium (`0x57DEB2`'s cases).
    start_levels: Option<[f32; 2]>,
    /// The levels that each open one more skill to learn: the balance's `skilllearn1` to
    /// `skilllearn6`, or the hero's table's ([`Rules::with_hero`]).
    skill_levels: Vec<u32>,
    /// The hero's skill slots of the rules' own table ([`Rules::with_hero`]).
    skills: hero::Skills,
    ranks: Ranks,
    range: [f32; 3],
    bands: Bands,
    /// The factors of the creatures' spells' damage by their levels (`MagieAll`, `0x56A800`).
    magic: Bands,
    /// The factors of the level of a spell that a boss and a champion lacking it make
    /// (`SpellFakBoss`, `SpellFakChamp`, `0x580A10`).
    spell_ranks: [f32; 2],
    multi_shot: f32,
    geschick: f32,
    /// The hundredths that a level of the Daemon's form raises a kind's second damage multiplier
    /// by (`DaemonDamageBonus`, `0x57B57F`).
    daemon_damage: f32,
    /// The factor of the Daemon's attack speed while an effect keyed by 1097 (`0x449`) holds
    /// (`Kampfdaemonbremse`, `Balance.bin +0x1270`, `0x584FE0`).
    daemon_brake: f32,
    /// The terror's base (`SchreckenBase`, `0x5903F0`).
    terror_base: i32,
    /// The dragons' fires on the ground's damages of the four kinds a level (`dragonfire_dmg_ph`,
    /// `_fi`, `_ma` and `_po`, `0x5AF7C5`).
    dragon_fire: [f32; 4],
    /// The dryad ghosts' damages of the four kinds (`dryadghost_dmg_ph`, `_fi`, `_ma` and `_po`,
    /// the balance's `0x1104` to `0x1110`).
    dryad_ghost: [f32; 4],
    /// The spit's damages of the four kinds a level (`spiderpuke_dmg_ph`, `_fi`, `_ma` and `_po`,
    /// the balance's `0x12CC` to `0x12D8`).
    spit: [f32; 4],
    /// The last fight's slaves' strike's damages of the four kinds (`shaddar_slave_dmg_ph`, `_fi`,
    /// `_ma` and `_po`, the balance's `0x968` to `0x974`) and their wandering speed
    /// (`shaddar_slave_speed`, `0x978`; #2919).
    shaddar_slave: [f32; 4],
    shaddar_slave_speed: f32,
    spawn_weapon: [f32; 2],
    /// The rare effects' parameters `(a, b, c)` of the balance's tail's fifth table, by their
    /// effects (`0x5F23A0`), and the factor of the wounds' damage (`TollwutFactor`).
    rare: Vec<(u32, [f32; 3])>,
    tollwut: f32,
    /// The share of the effect 842's raise that the strike keeps (`Painkiller`, the balance's
    /// `0x12B8`), the life leech's 3-float row (`Leechfactor`, `0x12BC`..`0x12C4`: numerator,
    /// distance offset, minimum factor), and whether the distance counts (`LeechWithDist`,
    /// `0x12C8`).
    painkiller: f32,
    leech_factor: [f32; 3],
    leech_with_distance: bool,
    /// The combat master's exchange's prices of two, three and four runes (`lotto2` to `lotto4`,
    /// the words from `0xAD4B34`; [`Rules::exchange_price`]).
    exchange: [u32; 3],
    /// The riding skill's curve of a rider's `A` multiplier, per cent (`ReitenSkOff`,
    /// `ReitenSKLev`, `ReitenSKMW`, `0xAD578C` to `0xAD5794`; [`combat_with`]).
    riding: [f32; 3],
    /// The chance in 1,000 at a tick that a creature stands off from a player's hero held by a
    /// knock-back (`SleepIdleSetIdleChance`, `0xAD577C`; [`Rules::stands_off`]).
    stands_off: u32,
    /// The pistols' range and fall-off (`HandGunRange`, `HandGunFalloff`, `0xAD5798`,
    /// `0xAD579C`) and the muskets' (`RifleRange`, `RifleFalloff`, `0xAD57A0`, `0xAD57A4`), in
    /// that order ([`Rules::gun_falloff`]).
    guns: [(f32, f32); 2],
    /// `Balance.bin`'s `MinLevelFactor` (`0xAD55AC`, default `0.8`), which converts an item's own
    /// level to the level it asks ([`crate::equipment::asked_level`]).
    min_level_factor: f32,
    /// `Balance.bin`'s `LongivityCombatFactor` (`0xAD56B0`, default `0.5`), the share of the
    /// survival curve applied to the hero's combat damage ([`survival_raise`]).
    longevity_combat: f32,
}

impl Default for Rules {
    /// Without the balance, no factor of the health, and the original's values of the rest.
    fn default() -> Self {
        Self {
            points: Vec::new(),
            factor: 1.0,
            stat_offset: 20.0,
            damage_divisors: [220.0, 440.0, 220.0, 440.0],
            resistance_divisors: [280.0, 280.0, 320.0, 260.0],
            resistances: [22.0, 17.0, 17.0, 25.0],
            balance: [1.0, 1.0],
            experience: [1.0, 0.85, 1.0, 1.1],
            difficulty: [0.65, 0.9, 1.0],
            scale: [0.0, 0.0],
            cap: CAPS[0],
            regeneration: [36.0, 48.0, 128.0],
            curves: Curves::default(),
            effects: EffectCurves::default(),
            level_cap: 50.0,
            start_levels: Some([START_LEVELS[1], START_LEVELS[2]]),
            skill_levels: SKILL_LEVELS.to_vec(),
            skills: hero::Skills::default(),
            ranks: Ranks::default(),
            range: [250.0, 1000.0, 0.25],
            bands: Bands::default(),
            magic: Bands::magic(),
            spell_ranks: [1.4, 1.2],
            multi_shot: 0.83,
            geschick: 200.0,
            daemon_damage: 2.0,
            daemon_brake: 1.0,
            terror_base: 25,
            dragon_fire: [2.0, 2.5, 0.0, 0.0],
            dryad_ghost: [2.0, 2.5, 0.0, 0.0],
            spit: [1.0, 0.0, 0.0, 5.0],
            shaddar_slave: [100.0; 4],
            shaddar_slave_speed: 85.0,
            spawn_weapon: [25.0, 275.0],
            rare: Vec::new(),
            tollwut: 1.0,
            painkiller: 100.0,
            leech_factor: [LEECH_DISTANCE, LEECH_DISTANCE, LEECH_LEAST],
            leech_with_distance: true,
            exchange: [100, 500, 2_000],
            riding: [67.0, 30.0, 100.0],
            stands_off: 20,
            guns: [(300.0, 2.0), (450.0, 1.5)],
            min_level_factor: crate::equipment::MIN_LEVEL_FACTOR,
            longevity_combat: LONGEVITY,
            hardened: Hardened::No,
            of: Difficulty::Bronze,
        }
    }
}

/// A level, or another whole number, as a float.
pub(crate) fn to_f32(level: u32) -> f32 {
    f32::from(u16::try_from(level).unwrap_or(u16::MAX))
}

/// The whole part of a float, 0 below 0.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a damage, whole and positive, far below the integers' range"
)]
fn whole(value: f32) -> u32 {
    value.max(0.0).floor() as u32
}

mod slots;

/// A float truncated toward zero, as the client's `__ftol` stores a skill's per cent.
fn ftol(value: f32) -> i64 {
    truncated(f64::from(value))
}

mod adder;
mod base;
mod combat;
mod experience;
mod items;
mod levels;
pub(crate) mod magic;
mod ranks;
pub mod rare;
mod rings;
mod rules;
mod skills;
pub mod split;
mod strikes;
mod templates;

/// The effects' ids that the recomputation follows (`0x5796A0`, its loop over the list after the
/// items and the record's bonuses, before the skills), and those that the content gives
/// ([`effects::GIVEN`]).
pub mod effects {
    /// `A`'s multiplier (`+0xE6`) and `D`'s (`+0xEA`), plus the value.
    pub const ATTACK: u32 = 1;
    pub const DEFENCE: u32 = 2;
    /// The four kinds' damage multipliers (`+0x96` to `+0xA2`), plus the value, from the
    /// physical; or the kind of the whole value, 0 to 3.
    pub const DAMAGE: u32 = 3;
    pub const DAMAGE_OF: u32 = 33;
    /// The value that the adder gives an effect [`DAMAGE_OF`] added of none, the statues'
    /// power-ups (`0x5842D5`), which also heals its bearer whole and readies its arts.
    pub const DAMAGE_OF_GIVEN: f32 = 0.5;
    /// The four kinds' resistances (`+0x66` to `+0x72`), plus the value, from the physical.
    pub const RESISTANCE: u32 = 7;
    /// Both regeneration speeds of the arts, the spells' (`+0xEE`) and the weapon arts' (`+0xF2`).
    pub const ARTS_SPEED: u32 = 11;
    /// The regeneration value (`+0x138`), times 1 plus the value, truncated.
    pub const REGENERATION: u32 = 12;
    /// The attack speed (`+0x3C`) and the pace (`+0x40`) times the value, truncated, and `+0x3E`
    /// too for 28.
    pub const SPEEDS: u32 = 28;
    pub const QUICKENS: u32 = 52;
    /// The whole value taken from the attack speed, the pace and `+0x3E`.
    pub const SLOWS: u32 = 30;
    /// `D`'s multiplier times 100 over the value, a value above `f32::EPSILON`.
    pub const SHIELDS: u32 = 42;
    /// An effect that a set keeps (set 32's spring's marker, set 43's boon): `A`'s and `D`'s
    /// multipliers plus its value where it is keyed by set 43's art
    /// ([`crate::set_bonuses::KEPT_ART`]), nothing else (`0x57C481`–`0x57C522`). Its value is
    /// the boon that its keeper gives it ([`crate::set_bonuses::kept_boon`]), where the original's
    /// case reads the art's record at each recomputation.
    pub const KEPT: u32 = 40;
    /// The fire damage's most and least (`+0x7A`, `+0x8A`), plus the whole value.
    pub const FIRE: u32 = 59;
    /// A part of one kind's damage turned into another's, the first of them alone (`0x5796A0` at
    /// `0x57CA45`, after the loop): the kinds the low nibble of its level and that of its second
    /// byte (the adder's word), the part `1 − value^whole`, its value held from 0 to 1
    /// as it is added (`0x582D50`); the Daemon's forms' auras (docs/re/arts.md, "The Daemon's").
    pub const TURNS: u32 = 53;
    /// The butterflies' effect (`+0x2B8` bit `0x20`), which a `SetNPCState`'s `0x8C`, the potions
    /// 6081 and 6094 and their kin give for 10 s, its art a number that their object 874 lasts
    /// 150 ms for each unit of (`0x582D50` at `0x58437C`; docs/re/arts.md, "The effects"). Its
    /// whole value starts at 0 (`0x58439D`), and the stats' update ends it at its second pass
    /// ([`super::knockout_pass`]); while it lasts, its bearer's strikes take a per cent of their
    /// words ([`super::Blow::knockout`]).
    pub const KNOCKOUT: u32 = 31;
    /// How long the effect [`KNOCKOUT`] holds as a `SetNPCState`'s `0x8C` and the potions give it,
    /// before the stats' update's passes cut it ([`super::knockout_pass`]).
    pub const KNOCKOUT_SECONDS: f32 = 10.0;

    /// The ids that the original's content gives a creature, through the adder `0x582D50`'s
    /// calls: the arts, the forms, the sets, the objects' hits and actions, the potions, the
    /// statues and the scripts (docs/re/arts.md, "Who gives each effect"). 37 comes in a network
    /// game alone.
    pub const GIVEN: [u32; 53] = [
        1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
        28, 29, 30, 31, 32, 33, 34, 35, 37, 38, 40, 41, 42, 46, 47, 48, 50, 52, 53, 54, 55, 56, 57,
        58, 59, 60, 62, 63,
    ];
}

#[cfg(test)]
mod tests;
