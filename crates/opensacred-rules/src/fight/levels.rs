//! The creatures' levels and health (docs/re/fight.md, "Health", "The difficulty"): a fill's
//! level ([`fill_level`], [`Played`]), what raises a made creature's ([`Raise`],
//! [`most_level`], [`scaled_level`]) and the most health of a creature or a hero
//! ([`most_health`], [`hero_health`]).

use super::*;

/// The survival counter as the creatures' levels take it (the per cent `x` that `0x47D2C3`,
/// `0x48468C` and `0x5510C5` give `0x552230`): its whole minutes, and the part of the local
/// hero's sets (`set_bonuses::Stats::played_part`, M12).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Played {
    pub minutes: u32,
    pub sets: u32,
}

impl Played {
    /// The per cent by which it raises a level: the tenth of the [`survival`] curve of its
    /// minutes, truncated, 0 to 9 (the float 0.1 at `0x890D9C`), and the sets' part.
    pub fn per_cent(self) -> u32 {
        whole_f64((survival(self.minutes) * f64::from(0.1_f32)).trunc()) + self.sets
    }
}

/// The highest level that a fill's run gives its creatures before the level's setter holds them
/// (`0x47D34B`).
pub(super) const FILLS_MOST: u32 = 300;

/// The level of a fill's run, which all the creatures that it makes share (`FillSector`,
/// `0x47C610`, from `0x47D187`; docs/re/spawning.md, "`FillSector`"; #582): the hero's, `hero`,
/// raised to the lowest of its sector's levels, `values`, when below it (to their highest where
/// the lowest is not below it), but not held at the highest; moved once by its band, `r % 2` below
/// 6, then two rolls averaged, `(r % 4 + r % 4)/2 − 1` below 30, `(r % 6 + r % 6)/2 − 2` below 90
/// and `(r % 10 + r % 10)/2 − 3` below 250, none from 250; then raised by the survival counter,
/// `played`, through the difficulty's scaling of the levels (`0x552230`, as `CreateNPC`'s), at
/// most 300. Each creature takes it through [`filled_level`].
pub fn fill_level(
    values: &SpawnValues,
    hero: u32,
    played: Played,
    rules: &Rules,
    dice: &mut impl Dice,
) -> u32 {
    let values = &rules.raised(values);
    let level = if hero >= values.lowest {
        hero
    } else {
        values.lowest.min(values.highest)
    };
    let moved = match level {
        0..6 => level + dice.below(2),
        6..30 => (level + averaged(4, dice)).saturating_sub(1),
        30..90 => (level + averaged(6, dice)).saturating_sub(2),
        90..250 => (level + averaged(10, dice)).saturating_sub(3),
        _ => level,
    };
    played_level(moved, played, rules).min(FILLS_MOST)
}

/// Two rolls below `n` averaged, whole (`(rand() % n + rand() % n)/2`).
pub(super) fn averaged(n: u32, dice: &mut impl Dice) -> u32 {
    let first = dice.below(n);
    (first + dice.below(n)) / 2
}

/// The level that a fill's creature of type `creature`, a horse or not, takes from its run's,
/// `level` ([`fill_level`]; `0x47E7C0`): one or two more on a dungeon's sector, `dungeon`, by a
/// roll of its own (`rand() % 2`, #570), then as the level's setter holds it as `FillSector`
/// sets it ([`held_level`]), at most the highest of its sector's levels, `values` (`None` when
/// its sector has no `SpawnValues`). A boss's or a champion's is its rank's instead
/// ([`Rank::level`]), which rolls nothing here.
pub fn filled_level(
    level: u32,
    dungeon: bool,
    values: Option<&SpawnValues>,
    (creature, horse): (u32, bool),
    rules: &Rules,
    dice: &mut impl Dice,
) -> u32 {
    let level = if dungeon {
        level + 1 + dice.below(2)
    } else {
        level
    };
    held_level(level, values, creature, horse, rules)
}

/// What raises the level of a creature that `CreateNPC` makes once its sector's levels hold it
/// (`0x482510`, at `0x484714`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Raise {
    /// A horse (`Creature.pak` class 4, `0x4266F0`): by an eighth of the level of the hero's
    /// skill 22 (`0x582450`, riding).
    Horse { riding: u32 },
    /// Any other creature: by the survival counter, through the difficulty's scaling of the levels
    /// (`0x552230`).
    Played(Played),
}

/// The level that `CreateNPC` gives a creature of type `creature` of a record without a level of
/// its own (`0x482510`, from `0x48459F`; docs/re/spawning.md, "`CreateNPC`'s level"): the hero's,
/// `hero`, held within the levels of the creature's sector, `values`, where it has both: their
/// lowest below them, their highest above, else the hero's or one more by a roll (`rand() % 2`);
/// then raised by `raise`, and held by the level's setter ([`held_level`], at `0x48475B`): a
/// horse's at most 250, any other's at most its sector's highest.
pub fn scripted_level(
    values: Option<&SpawnValues>,
    hero: u32,
    raise: Raise,
    creature: u32,
    rules: &Rules,
    dice: &mut impl Dice,
) -> u32 {
    let raised = values.map(|values| rules.raised(values));
    let level = match raised
        .as_ref()
        .filter(|values| values.lowest > 0 && values.highest > 0)
    {
        Some(values) if hero < values.lowest => values.lowest,
        Some(values) if hero > values.highest => values.highest,
        Some(_) => hero + dice.below(2),
        None => hero,
    };
    match raise {
        Raise::Horse { riding } => held_level(level + riding / 8, values, creature, true, rules),
        Raise::Played(played) => held_level(
            played_level(level, played, rules),
            values,
            creature,
            false,
            rules,
        ),
    }
}

/// The level tag `0x1F` of a `CreateNPC` record that makes its creature a boss of the marker
/// level 1 (`0x4843C9`).
pub const BOSS_TAG: u32 = 1000;

/// The type whose level the level's setter holds at 300 wherever it stands (`0x565473`).
pub(super) const AT_MOST_300: u32 = 701;

/// The highest level the level's setter leaves a horse or a raised/summoned creature
/// (`0x5654EB`–`0x56551F`).
pub const MOST_LEVEL: u32 = 250;

/// The level that the level's setter (`0x564D60`, docs/re/spawning.md, "The level's setter")
/// leaves a creature of type `creature`, a horse or not, set to `level` without its scaling, as
/// `CreateNPC` and `FillSector` set it (`0x48475B`, `0x47E7FE`), and with it on bronze,
/// where the scaling keeps it: a horse's raw level at most 250 (`0x4266F0`, `0x5654EB`); any
/// other's raised from 0 to 1 (`0x565326`–`0x565523`), then at most the highest level of its
/// sector, `values`, plus the difficulty's `LevelKap` (0 on bronze), or that addition alone where
/// the sector has no highest, 300 for the type 701: 0 on bronze in a sector without levels, as the
/// original leaves it (#2870). A boss's or a champion's hold, raised by `LevelUpBoss` or
/// `LevelUpChamp` and none for a big type, is [`Rank::held`]'s.
pub fn held_level(
    level: u32,
    values: Option<&SpawnValues>,
    creature: u32,
    horse: bool,
    rules: &Rules,
) -> u32 {
    if horse {
        return level.min(MOST_LEVEL);
    }
    level.max(1).min(most_level(values, creature, rules))
}

/// The highest level that the level's setter leaves a creature of type `creature` that is no
/// horse, of a sector of `values`, before its rank's raise ([`held_level`]).
pub(super) fn most_level(values: Option<&SpawnValues>, creature: u32, rules: &Rules) -> u32 {
    if creature == AT_MOST_300 {
        300
    } else {
        values
            .map_or(0, |values| values.highest)
            .saturating_add(rules.ranks.cap)
    }
}

/// The level that `CreateNPC` gives a creature of type `creature` of a record with the level tag
/// `0x1F`, `tag` (`0x482510`, from `0x4843C2`; docs/re/spawning.md, "`CreateNPC`'s level"), or none
/// for 0, a record without one, whose creature takes [`scripted_level`]'s. For [`BOSS_TAG`], a
/// boss's marker level 1 ([`Rank::of_tag`]), which [`Rank::level`] then levels as a fill's boss.
/// For a horse, the raw tag level up to 250 unscaled on every difficulty (`0x5654EB`).
/// For any other, that level raised by `OffLevel`, scaled by `0x552230` with no time played, and
/// held ([`held_level`], `0x564D60`).
pub fn tagged_level(
    tag: u32,
    values: Option<&SpawnValues>,
    creature: u32,
    horse: bool,
    rules: &Rules,
) -> Option<u32> {
    Rank::Common.tagged(tag, values, creature, (horse, false), rules)
}

/// The level that the hero of level `hero` gives a follower of its hire, of rank `rank` and type
/// `creature`, big or not, standing in a sector of `values` (`sdk_HIRE`'s second setting,
/// `0x54D14C`), and that the hero's own setting of its level gives each follower it keeps whose
/// level is below the hero's scaled (the level's setter `0x564D60` at its end): the hero's level
/// scaled by the difficulty with a survival counter of 0 (`0x552230(L, 0)`), held as the setter
/// holds the follower ([`Rank::held`]) by its own sector's highest and the difficulty's
/// `LevelKap`.
pub fn follower_level(
    hero: u32,
    (rank, creature, big): (Rank, u32, bool),
    values: Option<&SpawnValues>,
    rules: &Rules,
) -> u32 {
    rank.held(scaled_level(hero, rules), values, creature, big, rules)
}

/// A player's hero's level `hero` scaled by the difficulty with a survival counter of 0
/// (`0x552230(L, 0)`): which a follower kept below it rises toward ([`follower_level`]), and the
/// level that sets a creature's kick's roll's chance at the hero (`crate::arts::knockback_chance`),
/// whose passing ends his slide: no creature's kick knocks him back.
pub fn scaled_level(hero: u32, rules: &Rules) -> u32 {
    played_level(hero, Played::default(), rules)
}

/// A level `level` scaled by the difficulty and raised by the survival counter (`0x552230`,
/// docs/re/spawning.md, "`CreateNPC`'s level"): `⌊L·(1 + (P + x)/100) + B + 0.5⌋`, at least 1,
/// with `P` and `B` the
/// difficulty's `OffLevelProz` and `BaseOffLevel` (0 and 0 on bronze) and `x` the per cent of
/// `played` ([`Played::per_cent`]): one more per cent of the level from 15 minutes on, five from
/// 121 minutes, and the difficulty's factor truncated more where the hero wears six pieces of set
/// 28.
pub(super) fn played_level(level: u32, played: Played, rules: &Rules) -> u32 {
    let [offset, per_cent] = rules.scale.map(f64::from);
    let x = f64::from(played.per_cent());
    let scaled = f64::from(level) * (1.0 + (per_cent + x) * f64::from(0.01_f32)) + offset + 0.5;
    whole_f64(scaled.max(1.0))
}

/// The per cents of its most health that a wearer of set 40's flag has (`set_bonuses::HEALTHIER`;
/// `0x565B51`–`0x565B7D`).
pub const SET_HEALTH: u32 = 104;

/// The most health of a creature of `Creature.pak`'s base bytes `base`, level `level` and class
/// `class` (`0x5658F0`): with `a` and `b` the bytes 0 and 3, `S = a + b + (L − 1)a/10 + (L − 1)b/10`
/// truncated and `g = 1.5 + G · max(0, 60 − a − b)`, `⌊S^g · (a0 + a3)/S · 10/31⌋`, 100 for 0,
/// times the level's factor and the difficulty's of a creature not a hero ([`health_factor`]);
/// the attributes `a0`
/// and `a3` are `S`'s two terms, without extra points or items' bonuses, so that the most is
/// `⌊S^g · 10/31⌋` (#408); the 100 for 0 comes before the factors, so a most that they take
/// below 1 is 0 (#417), which no creature of `Creature.pak` reaches, the least of its attributes
/// 0 and 3 together being 7 (type 135); raised by its skill 10 before the factors (`skills`,
/// [`hero_health`], #498); a boss's or a champion's by its rank's factor `rank` ([`Rank::health`])
/// after the skill and before the 100 for 0 and the level's factor, each taken whole (#579).
/// A creature hostile to the hero on platinum and niobium takes its hardened `b3` for its `b`
/// ([`Base::attribute`], #4446). Without items ([`most_health_held`], #1365).
pub fn most_health(
    base: &Base,
    (level, class): (u32, u8),
    skills: &[(u8, u32)],
    rank: f32,
    rules: &Rules,
) -> u32 {
    health_spent(
        (base.attribute(0), base.attribute(3)),
        (0.0, false),
        level,
        health_raise(skills, rules),
        rank,
        health_factor(level, class, rules),
    )
}

/// The factor of the most health of a creature of class `class` at level `level`, after its
/// rank's: the level's factor times the difficulty's `ProzHP` (`rules`), but 1 for one of the
/// heroes' class, an NPC of a hero's type among them, which the original tells by its type's
/// class (`0x426650`, [`crate::minds::HEROES_CLASS`]; docs/re/fight.md, "Health").
pub(super) fn health_factor(level: u32, class: u8, rules: &Rules) -> f64 {
    if class == crate::minds::HEROES_CLASS {
        return 1.0;
    }
    let level_f32 = f32::from(u16::try_from(level).unwrap_or(u16::MAX));
    f64::from(rules.level_factor(level_f32)) * f64::from(rules.factor)
}

/// The most health of a hero of `Creature.pak`'s base bytes `base` and level `level`
/// (`0x5658F0`): as a creature's, without the factors of a creature not a hero, raised by its
/// skill 10's per cent of the curve `HP…VW` (`skills`, `0x566070`) and taken whole (#492).
pub fn hero_health(base: [u8; 6], level: u32, skills: &[(u8, u32)], rules: &Rules) -> u32 {
    health_of(base, level, health_raise(skills, rules), 1.0, 1.0)
}

/// [`hero_health`] of a hero of `base` holding `holds`: its `a0` and `a3` raised by its spent
/// points (`e_i`, #1522) and by its items' and sets' bonuses to them ([`health_points`],
/// #1365), the base's sum `S` not.
pub fn hero_health_held(
    base: &Base,
    level: u32,
    holds: &Holds,
    skills: &[(u8, u32)],
    rules: &Rules,
) -> u32 {
    let points = health_points(base, level, holds);
    health_spent(
        (base.attribute(0), base.attribute(3)),
        (points, holds.sets.healthier()),
        level,
        health_raise(skills, rules),
        1.0,
        1.0,
    )
}

/// [`most_health`] of a creature of `base` holding `holds`: its `a0` and `a3` raised by its
/// items' bonuses to them ([`health_points`], #1365), the base's sum `S` not; its `b3` hardened
/// as [`most_health`]'s.
pub fn most_health_held(
    base: &Base,
    (level, class): (u32, u8),
    holds: &Holds,
    skills: &[(u8, u32)],
    rank: f32,
    rules: &Rules,
) -> u32 {
    health_spent(
        (base.attribute(0), base.attribute(3)),
        (health_points(base, level, holds), holds.sets.healthier()),
        level,
        health_raise(skills, rules),
        rank,
        health_factor(level, class, rules),
    )
}

/// The points by which a creature of `base` at level `level` holding `holds` has its attributes
/// `a0` and `a3` above its base's grown by the level, which its most health takes over the
/// base's sum `S` (`0x5658F0` reads the stats' `+0x10` and `+0x16`): its spent points and its
/// items' and sets' bonuses to them (815 and 818), as the recomputation `0x5796A0` raises the
/// attributes before it computes the most health, each held at 0 and above (#1365).
pub(super) fn health_points(base: &Base, level: u32, holds: &Holds) -> f64 {
    let (_, a) = regeneration_values(base, level, holds);
    let grown = |i: usize| grown_by(base.attribute(i), level);
    f64::from(a[0]) + f64::from(a[3]) - f64::from(grown(0) + grown(3))
}

/// The skill 10's per cent of the curve `HP…VW` for a most health (`0x5658F0`): of its first
/// slot, at its level, as the x87 unit computes it at 53 bits and keeps it, not stored as a
/// float ([`per_cent`], #598); none without the skill.
pub(super) fn health_raise(skills: &[(u8, u32)], rules: &Rules) -> Option<f64> {
    skills
        .iter()
        .find(|&&(skill, _)| skill == 10)
        .map(|&(_, at)| per_cent(rules.curves.health, at))
}

/// The factor of the health's exponent by the base (the float at `0x891298`, a little under 0.004).
pub(super) const HEALTH_EXPONENT: f32 = 0.003_996_323_3;

/// The most health of `base` at `level`, times `rank` and then `factor` (`0x5658F0`), in double
/// precision as the client's FPU computes it: the exponent's factor a float, the rest doubles.
pub(super) fn health_of(
    base: [u8; 6],
    level: u32,
    raise: Option<f64>,
    rank: f32,
    factor: f64,
) -> u32 {
    let bases = (u32::from(base[0]), u32::from(base[3]));
    health_spent(bases, (0.0, false), level, raise, rank, factor)
}

/// [`health_of`] of the base bytes 0 and 3 `bases`, with `spent` points added to `a0 + a3`, and
/// [`SET_HEALTH`] per cent of it after the rank's factor where `healthier` (set 40's flag,
/// `set_bonuses::HEALTHIER`).
pub(super) fn health_spent(
    (b0, b3): (u32, u32),
    (spent, healthier): (f64, bool),
    level: u32,
    raise: Option<f64>,
    rank: f32,
    factor: f64,
) -> u32 {
    let (a, b) = (f64::from(b0), f64::from(b3));
    // `(L − 1)·a/10` as the original's integers divide it, truncated toward 0 (#2870).
    let l = f64::from(level) - 1.0;
    let (a0, a3) = (a + (l * a / 10.0).trunc(), b + (l * b / 10.0).trunc());
    let s = a0 + a3;
    let g = 1.5 + f64::from(HEALTH_EXPONENT) * (60.0 - a - b).max(0.0);
    // A base without the attributes 0 and 3 gives nothing, and so 100.
    let most = if s > 0.0 {
        (s.powf(g) * ((a0 + a3 + spent) / s) * (10.0 / 31.0)).trunc()
    } else {
        0.0
    };
    // The skill 10's raise `m·v·0.01 + m`, 0.01 the float a little below it, at 53 bits and taken
    // whole, before the 100 for 0 and the factors (#598).
    let most = match raise {
        Some(per_cent) => (most * per_cent * HUNDREDTH + most).trunc(),
        None => most,
    };
    // A boss's or a champion's factor, taken whole, before the 100 for 0 and the level's factor.
    let most = if rank == 1.0 {
        most
    } else {
        (most * f64::from(rank)).trunc()
    };
    // Set 40's flag, `⌊104·m/100⌋` in integers, on every difficulty (`0x565B51`–`0x565B7D`).
    let most = if healthier {
        (most * f64::from(SET_HEALTH) / 100.0).trunc()
    } else {
        most
    };
    let most = if most <= 0.0 { 100.0 } else { most };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a health, whole and not negative, far below the integers' range"
    )]
    let most = (most * factor).floor() as u32;
    most
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spawning::Rng;

    #[test]
    fn level_setter_floor_missing_values_and_difficulty_tagging() {
        let bronze = Rules::default();
        let mut silver = Rules::at(None, Difficulty::Silver);
        silver.ranks.off = 0;
        silver.ranks.cap = 50;
        silver.scale = [1.0, 9.0];
        let mut gold = Rules::at(None, Difficulty::Gold);
        gold.ranks.off = 35;
        gold.ranks.cap = 120;
        gold.scale = [3.0, 14.0];
        let mut niobium = Rules::at(None, Difficulty::Niobium);
        niobium.ranks.off = 128;
        niobium.ranks.cap = 250;
        niobium.scale = [8.0, 25.0];

        let start = SpawnValues {
            density: 50,
            lowest: 1,
            highest: 4,
        };
        let band = SpawnValues {
            density: 50,
            lowest: 6,
            highest: 10,
        };
        let wolf = (568, false);
        let mut rng = Rng::of(48, 39, 0);

        // Missing `SpawnValues` (`None`) caps at `LevelKap` alone; `u32::MAX` never overflows.
        assert_eq!(filled_level(40, false, None, wolf, &bronze, &mut rng), 0);
        assert_eq!(filled_level(80, false, None, wolf, &silver, &mut rng), 50);
        assert_eq!(
            filled_level(
                80,
                false,
                Some(&SpawnValues::default()),
                wolf,
                &silver,
                &mut rng
            ),
            80
        );
        assert_eq!(Rank::Boss.held(100, None, 689, false, &bronze), 2);
        assert_eq!(Rank::Boss.held(100, None, 689, false, &silver), 52);
        assert_eq!(
            Rank::Boss.held(100, Some(&SpawnValues::default()), 689, false, &silver),
            100
        );
        assert_eq!(
            held_level(100, Some(&SpawnValues::default()), 295, false, &silver),
            100
        );

        // `0x564D60` raises 0 to 1 before the sector hold for common/levelled non-horses, leaving
        // 0 in a bronze sector without `SpawnValues` and leaving horses/bosses/champions at 0.
        assert_eq!(held_level(0, Some(&start), 295, false, &bronze), 1);
        assert_eq!(held_level(0, None, 295, false, &bronze), 0);
        assert_eq!(held_level(0, None, 295, false, &silver), 1);
        assert_eq!(held_level(0, Some(&start), 554, true, &bronze), 0);
        assert_eq!(Rank::Common.held(0, Some(&start), 295, false, &bronze), 1);
        assert_eq!(Rank::Levelled.held(0, Some(&start), 343, false, &bronze), 1);
        assert_eq!(Rank::Boss.held(0, Some(&start), 689, false, &bronze), 0);
        assert_eq!(Rank::Champion.held(0, Some(&start), 76, false, &bronze), 0);

        // Tagged horses keep their raw tag level up to 250 unscaled on Silver–Niobium (`0x5654EB`).
        assert_eq!(tagged_level(10, Some(&start), 554, true, &silver), Some(10));
        assert_eq!(tagged_level(10, Some(&start), 554, true, &gold), Some(10));
        assert_eq!(
            tagged_level(10, Some(&start), 554, true, &niobium),
            Some(10)
        );
        assert_eq!(tagged_level(300, Some(&start), 554, true, &gold), Some(250));

        // `Rank::tagged` (`0x46213D` -> `0x564D60(tag, 0, 0)`): a boss or champion passed tag `1`
        // skips difficulty scaling and holds with `LevelUpBoss`/`LevelUpChamp` (or uncapped when
        // `big`); non-1 tags scale, and common/levelled creatures scale tag `1`.
        assert_eq!(
            Rank::Boss.tagged(0, Some(&band), 689, (false, false), &silver),
            None
        );
        assert_eq!(
            Rank::Boss.tagged(BOSS_TAG, Some(&band), 689, (false, false), &silver),
            Some(1)
        );
        assert_eq!(
            Rank::Boss.tagged(1, Some(&band), 689, (false, false), &silver),
            Some(1)
        );
        assert_eq!(
            Rank::Champion.tagged(1, Some(&band), 76, (false, false), &silver),
            Some(1)
        );
        assert_eq!(
            Rank::Common.tagged(1, Some(&band), 295, (false, false), &silver),
            Some(2)
        );
        assert_eq!(
            Rank::Levelled.tagged(1, Some(&band), 343, (false, false), &silver),
            Some(2)
        );
        assert_eq!(
            Rank::Boss.tagged(2, Some(&band), 689, (false, false), &silver),
            Some(3)
        );
        assert_eq!(
            Rank::Boss.tagged(20, Some(&band), 689, (false, false), &bronze),
            Some(12)
        );
        assert_eq!(
            Rank::Boss.tagged(20, Some(&band), 689, (false, true), &bronze),
            Some(20)
        );
        assert_eq!(
            Rank::Common.tagged(2, Some(&band), 295, (false, false), &gold),
            Some(45)
        );
        assert_eq!(
            Rank::Boss.tagged(10, None, 689, (false, false), &bronze),
            Some(2)
        );
        assert_eq!(
            Rank::Common.tagged(80, None, 295, (false, false), &silver),
            Some(50)
        );
    }
}
