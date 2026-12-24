//! A hero's experience and the kills' (docs/re/fight.md, "The hero's levels"): its levels and
//! their ends ([`Experience`], [`level_end`]), what a kill earns by the levels' bands and the
//! killer ([`Bands`], [`experience_of`], [`experience_with`], [`paid`]), a creature's level on
//! bronze ([`level_on_bronze`]) and the experience's decay ([`decay`]).

use super::*;

/// The hero's experience, which its kills earn (`0x57D860`), its level by it (`0x57F8D0`), the
/// attribute and skill points its levels gave (`0x57E160`), which [`Base::raise_attribute`] and
/// [`Base::raise_skill`] spend, and the skills it may still learn ([`Base::learn`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Experience {
    pub points: u64,
    pub level: u32,
    pub attribute_points: u32,
    pub skill_points: u32,
    pub(super) to_learn: u32,
    /// The skill slots that hold a skill, which count in a level's skill points (`0x57E160`):
    /// counted from the hero's base as its character is put on it ([`Experience::holding`]),
    /// one more for each skill learnt.
    #[serde(skip)]
    pub(super) held: u32,
}

impl Default for Experience {
    fn default() -> Self {
        Self {
            points: 0,
            level: HERO_LEVEL,
            attribute_points: 0,
            skill_points: 0,
            to_learn: 0,
            held: 0,
        }
    }
}

/// The highest level (`0x57F8D0`).
pub(crate) const TOP_LEVEL: u32 = 216;
/// The levels that each open one more skill to learn where the balance lacks its `skilllearn1` to
/// `skilllearn6` (the balance's `0x308` to `0x31C`; docs/re/fight.md, "The hero's levels").
pub(super) const SKILL_LEVELS: [u32; 6] = [3, 6, 12, 20, 30, 50];

impl Experience {
    /// The experience of a new hero under `skills`: the first level, no points, the skills it
    /// holds and those it may learn at the start.
    pub fn starting(skills: &hero::Skills) -> Self {
        Self {
            to_learn: skills.to_learn,
            held: skills.held,
            ..Self::default()
        }
    }

    /// The experience of a hero of `base` started again at the first level under `skills`: no
    /// points, its slots held counted, and the skills to learn of the start that it does not
    /// hold.
    pub fn restarted(skills: &hero::Skills, base: &Base) -> Self {
        let held = base.held();
        Self {
            to_learn: (skills.held + skills.to_learn).saturating_sub(held),
            held,
            ..Self::default()
        }
    }

    /// The experience of a hero carried from its file (`0x585260`; docs/02 §9, "The creature";
    /// #2362): its `points` at its `level`, the attribute and skill points and the skills to learn
    /// that the file leaves it, and its `held` slots.
    pub fn carried(
        (points, level): (u64, u32),
        (attribute_points, skill_points, to_learn): (u32, u32, u32),
        held: u32,
    ) -> Self {
        Self {
            points,
            level,
            attribute_points,
            skill_points,
            to_learn,
            held,
        }
    }

    /// This experience on the hero of `base`, the slots it holds counted.
    #[must_use]
    pub fn holding(self, base: &Base) -> Self {
        Self {
            held: base.held(),
            ..self
        }
    }

    /// The experience of a creature that is no hero, `points` at its level `level`, with no
    /// points to spend nor skills to learn (the game counts none of those that `addExperience`
    /// gives it, which it never spends; docs/re/character.md, #1546).
    pub fn of_creature(points: u64, level: u32) -> Self {
        Self {
            points,
            level,
            ..Self::default()
        }
    }

    /// The skills it may still learn (`+0x44`).
    pub fn to_learn(&self) -> u32 {
        self.to_learn
    }

    /// Adds `earned` (`0x57E160`), the experience held below the top level's end, and gives the
    /// levels it reaches: for each, an attribute point, and for each level `p` reached, the skill
    /// points of the skill slots held and open ([`hero::Skills::points`]: those that hold a
    /// skill, those to learn, and one more open from each of the rules' levels that open one up
    /// to `p`); returns whether the level grew.
    pub fn add(&mut self, earned: u64, rules: &Rules) -> bool {
        self.points = (self.points + earned).min(level_end(TOP_LEVEL) - 1);
        let reached = level_of(self.points, self.level);
        if reached <= self.level {
            return false;
        }
        let from = self.level;
        for p in from + 1..=reached {
            let opened = rules
                .skill_levels
                .iter()
                .filter(|&&t| from < t && t <= p)
                .count();
            let n = self.held + self.to_learn + u32::try_from(opened).unwrap_or(0);
            self.skill_points += rules.skills.points(n);
        }
        self.attribute_points += reached - from;
        let opened = rules
            .skill_levels
            .iter()
            .filter(|&&t| from < t && t <= reached)
            .count();
        self.to_learn += u32::try_from(opened).unwrap_or(0);
        self.level = reached;
        true
    }
}

/// The experience at which level `level` ends (`0x57F6E0`):
/// `⌊(L⁴ + 40L³ + 150L² + 200L − 90)/100⌋·100`.
pub fn level_end(level: u32) -> u64 {
    let l = u64::from(level);
    (l.pow(4) + 40 * l.pow(3) + 150 * l.pow(2) + 200 * l).saturating_sub(90) / 100 * 100
}

/// The level of `points` of experience (`0x57F8D0`): the one whose span holds them, at most 216,
/// the level `current` while they are below the first level's end.
pub fn level_of(points: u64, current: u32) -> u32 {
    if points < level_end(1) {
        return current;
    }
    (1..TOP_LEVEL)
        .take_while(|&level| level_end(level) <= points)
        .last()
        .map_or(current, |level| level + 1)
}

/// The experience that the level's setter gives a creature at its level `level` (`0x564D60`):
/// the end of the level before, 0 below level 2.
pub fn level_start(level: u32) -> u64 {
    if level < 2 { 0 } else { level_end(level - 1) }
}

/// Adds a kill's `earned` experience to the `points` of a creature that is no hero, at its level
/// `level` (`addExperience`, `0x57E160`, #690), held below the top level's end; the level of its
/// new points where that is above `level`, which the level's setter then gives it, held
/// ([`Rank::held`]). The attribute and skill points that the original counts at each such level
/// an NPC never spends.
pub fn creature_earns(points: &mut u64, level: u32, earned: u64) -> Option<u32> {
    *points = (*points + earned).min(level_end(TOP_LEVEL) - 1);
    let reached = level_of(*points, level);
    (reached > level).then_some(reached)
}

/// The factor of the most health of a boss or a champion of class 10, the dragons and the flyers,
/// by the difficulty (`0x5658F0` at `0x565AF1`, the doubles `0x891288`, `0x891280` and
/// `0x8907B0`): 1.8 on bronze, 2.8 on silver, 4 from gold up ([`Rank::health`]).
pub(super) const FLYERS_HEALTH: [f32; 3] = [1.8, 2.8, 4.0];

/// The types whose boss's or champion's most health is [`THRICE_HEALTH`] times its rank's factor
/// (`0x5658F0`; docs/re/fight.md, "Bosses and champions").
pub(super) const THRICE_HEALTHY: [u32; 3] = [701, 137, 53];
pub(super) const THRICE_HEALTH: f32 = 3.0;

/// A boss's and a champion's kill's factors of the experience (`0x57D860`; docs/re/fight.md,
/// "Bosses and champions").
pub(super) const BOSS_EXPERIENCE: f32 = 2.0;
pub(super) const CHAMPION_EXPERIENCE: f32 = 1.5;

/// How many values a row of the bands of the levels holds (`0x56A890`).
pub(super) const BANDS: usize = 5;

/// The balance's rows of the factor of a creature's strike at the hero by its level
/// (`0x56A890`): the factors (`WaffenAll`, five floats) and the levels that start the bands
/// (`AllOverLv`, five integers).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Bands {
    pub(super) factors: [f32; BANDS],
    pub(super) levels: [i32; BANDS],
}

impl Default for Bands {
    /// The original's values.
    fn default() -> Self {
        Self {
            factors: [0.6, 0.65, 0.75, 0.85, 0.95],
            levels: [0, 4, 10, 20, 35],
        }
    }
}

impl Bands {
    /// The factors of the creatures' spells' damage (`MagieAll`), on the same levels (`0x56A800`).
    pub(super) fn magic() -> Self {
        Self {
            factors: [0.58, 0.63, 0.68, 0.76, 0.85],
            ..Self::default()
        }
    }

    /// The rows of `b`, the factors of its row `factors`, each value `default`'s where the
    /// balance lacks it.
    pub(super) fn of(b: &Balance, factors: &str, default: &Self) -> Self {
        Self {
            factors: std::array::from_fn(|i| b.row_f32(factors, i).unwrap_or(default.factors[i])),
            levels: std::array::from_fn(|i| b.row_i32("AllOverLv", i).unwrap_or(default.levels[i])),
        }
    }

    /// The factor at the level `level` (`0x56A890`): the band `i` is the first of the first three
    /// whose levels hold it, `levels[i] ≤ L ≤ levels[i + 1]`, else the fourth whatever the level
    /// (the loop ends on its last band without its test); the factor
    /// `factors[i] + (factors[i + 1] − factors[i])/(L − levels[i])` on the x87 unit at the
    /// world's 53 bits, the step divided by the level's distance from the band's start rather
    /// than interpolated (a quirk): 0.65 at level 1, 0.6125 at 4, 0.75 at 5, 0.667 at 10, 0.85
    /// at 11, 0.76 at 20, 0.95 at 21 and toward 0.85 above. A factor not above 0 is 1; at a
    /// level at its band's start (the level 0 alone, on file) the step is divided by zero, as the
    /// original's x87 unit divides it with its exceptions masked: infinite where the step rises,
    /// which the player's cap then holds (#2870), and 1 where it is 0.
    pub(super) fn factor(&self, level: u32) -> f64 {
        let l = i32::from(u16::try_from(level).unwrap_or(u16::MAX));
        let i = (0..BANDS - 2)
            .find(|&i| self.levels[i] <= l && l <= self.levels[i + 1])
            .unwrap_or(BANDS - 2);
        let over = l.wrapping_sub(self.levels[i]);
        let (from, to) = (f64::from(self.factors[i]), f64::from(self.factors[i + 1]));
        let factor = (to - from) / f64::from(over) + from;
        // Not above 0, a NaN among them, as the unit's comparison finds it unordered.
        if factor > 0.0 { factor } else { 1.0 }
    }
}

/// The experience that a hero of level `hero` earns for a creature of level `level` worth
/// `[a, b]` (`0x57D860`): `a + E·b`, `E` the level on bronze's scale, the game's, times the
/// difficulty's `ProzExp`, times the factor of the levels (`0x551530`): with
/// `r = (E + 9)/(H + 9)` against the threshold `t` of the test of the levels (`takes_on`), 0.04
/// up to `t`, then `(r − t)/(UnterExpVoll − t)`, 1 from `UnterExpVoll` to `ObereEXPVoll`,
/// `ObereEXPVoll/r` above, at least 0.04, and 1 for none; above `LevelKap`, read by the
/// difficulty itself and none above gold, the hero's level `H` takes it down by `(LevelKap/H)²`,
/// from level 100 the decay of a high hero (`0x57E050`), and above the difficulty's levels the
/// fade of a difficulty outgrown ([`fade`]); at least 1, whole. A common creature's, with no
/// bonuses of the killer ([`experience_with`]).
pub fn experience_of(worth: [u16; 2], level: u32, hero: u32, rules: &Rules) -> u32 {
    experience_with(worth, level, hero, rules, (0.0, 0.0), Rank::Common)
}

/// [`experience_of`] with the killer's `bonus`, the shares of the kill's base experience that it
/// earns more, added to the base after `LevelKap`'s cut (`0x57D860` at `0x57DD83`): its items'
/// effect 843 ([`items_experience`]) and the values of its blue potions' effects (the effect 33
/// of the whole value 5, at `0x57DC62`; `potions::mentored`); and its sets' share `sets`, by
/// which the experience grows after the levels' weighing (`0x57DDE3`,
/// `set_bonuses::Stats::experience`, #1727). The killer's bonuses take the share of its sets'
/// flag `set_bonuses::EXPERIENCED` (`set_bonuses::Stats::kill_share`) between the items' and the
/// potions'; a network game's team's waits for the multiplayer (ADR-09). The creature's `rank`
/// then multiplies it ([`Rank::experience`]), before the weighing, the decay and the fade, and
/// the whole is taken of the product (`0x57D860`; docs/re/fight.md, "Bosses and champions").
pub fn experience_with(
    [a, b]: [u16; 2],
    level: u32,
    hero: u32,
    rules: &Rules,
    (bonus, sets): (f32, f32),
    rank: Rank,
) -> u32 {
    let [share, anteil, voll, upper] = rules.experience;
    let level = rules.on_bronze(level);
    let (e, h) = (to_f32(level), to_f32(hero));
    let mut x = (f32::from(a) + e * f32::from(b)) * share;
    let cap = rules.level_cap;
    if cap > 0.0 && h > cap {
        x *= cap * cap / (h * h);
    }
    x = stored(f64::from(x) * f64::from(bonus) + f64::from(x));
    x *= rank.experience();
    x *= weighing(level, hero, (anteil, voll, upper));
    if sets > 0.0 {
        x *= 1.0 + sets;
    }
    if x <= 0.0 {
        x = 1.0;
    }
    x *= decay(hero) * fade(h, rules.start_levels);
    whole(x.max(1.0))
}

/// The `Creature.pak` class whose creatures earn of a player's hero they kill (`0x426B70` at
/// `0x533547`, `0x57D93D`).
pub const HERO_KILLERS_CLASS: u8 = 10;
/// The fixed amount's part by which the experience of its level's span is divided
/// (`0x57D9A4`–`0x57D9B3`).
pub(super) const HERO_KILL_SHARE: u64 = 3;
/// The hunted one's fixed amount's part (`0x57DA15`).
pub(super) const HUNT_KILL_SHARE: u64 = 4;
/// The fixed amounts' least, added to their share of the span (`0x57D93D`–`0x57D9C5`,
/// `0x57D9C8`–`0x57DA27`).
pub(super) const FIXED_KILL_LEAST: u64 = 500;
/// The marks of its flags word (`+0x1F4`) by which a killer, or its victim, gives no fixed amount
/// (`0x57D8A1`–`0x57D8C5`): a raised one's ([`crate::casts::RAISED`]) and a follower's
/// ([`crate::minds::FOLLOWS`], [`crate::minds::ESCORTED`]).
pub(super) const UNPAID_MARKS: u32 =
    crate::casts::RAISED | crate::minds::FOLLOWS | crate::minds::ESCORTED;

/// What a creature that kills a player's hero by a strike earns (`0x53351E`–`0x5335D8`;
/// docs/re/fight.md, "The hero's levels"): nothing unless it is of [`HERO_KILLERS_CLASS`]; then
/// `⌊(X(L) − X(L − 1))/3⌋·(d + 1) + 500` of its own level `L` and the difficulty `difficulty`,
/// `d` 0 on bronze, with none of a kill's factors (`0x57D93D`–`0x57D9C5`); 1 where it fails a gate
/// (`0x57DFE2`–`0x57DFF7`): a mark of its flags word `flags`, a master (`follows`), or a hero
/// that does not take it for a foe or a killer dying (`foe`, `0x548F60` at `0x57D8FC`–`0x57D904`).
pub fn hero_killers_experience(
    (class, level, flags): (u8, u32, u32),
    (follows, foe): (bool, bool),
    difficulty: Difficulty,
) -> u32 {
    if class != HERO_KILLERS_CLASS {
        return 0;
    }
    if !paid(flags, follows) || !foe {
        return 1;
    }
    fixed_amount(level, HERO_KILL_SHARE, difficulty)
}

/// What a creature of type `killer` of level `level` earns of one of type `victim` it kills
/// (`0x57D860`; docs/re/fight.md, "The hero's levels"): a killer of
/// [`crate::minds::UNDERWORLD_HUNTERS`] of a victim of [`crate::minds::UNDERWORLD_HUNTED`]
/// `⌊(X(L) − X(L − 1))/4⌋·(d + 1) + 500`, with none of a kill's factors (`0x57D90A`–`0x57D937`,
/// `0x57D9C8`–`0x57DA27`), where both pass the gates of their flags words `flags` and masters
/// `follows` and the victim takes the killer, alive, for a foe (`foe`); none for the kill's
/// reckoning ([`experience_with`]) otherwise.
pub fn hunters_experience(
    (killer, level, flags, follows): (u32, u32, u32, bool),
    (victim, victim_flags, victim_follows): (u32, u32, bool),
    foe: bool,
    difficulty: Difficulty,
) -> Option<u32> {
    let hunts = crate::minds::hunts(killer, victim);
    (hunts && paid(flags, follows) && paid(victim_flags, victim_follows) && foe)
        .then(|| fixed_amount(level, HUNT_KILL_SHARE, difficulty))
}

/// Whether a creature of the flags word `flags`, with a master or not (`follows`), passes the
/// fixed amounts' gate (`0x57D8A1`–`0x57D8C5`, `0x57D8CB`–`0x57D8F6`): none of [`UNPAID_MARKS`]
/// and no master.
pub(super) fn paid(flags: u32, follows: bool) -> bool {
    flags & UNPAID_MARKS == 0 && !follows
}

/// A fixed amount of a killer of level `level`: its level's span of experience divided by
/// `share` in whole numbers, times the difficulty's index and 1, and [`FIXED_KILL_LEAST`].
pub(super) fn fixed_amount(level: u32, share: u64, difficulty: Difficulty) -> u32 {
    let span = (level_end(level) - level_start(level)) / share;
    let times = u64::try_from(difficulty.index()).unwrap_or(0) + 1;
    u32::try_from(span * times + FIXED_KILL_LEAST).unwrap_or(u32::MAX)
}

impl Rules {
    /// The levels' weighing's terms of the balance: `UnterExpAnteil`, `UnterExpVoll` and
    /// `ObereEXPVoll` ([`weighing`]).
    pub fn weighing_terms(&self) -> (f32, f32, f32) {
        let [_, anteil, voll, upper] = self.experience;
        (anteil, voll, upper)
    }
}

/// The level `E` of a creature of level `level` on bronze's scale, the inverse of the
/// difficulty's scaling of the levels (`0x5522D0`, docs/re/fight.md, "Who fights"), of its
/// `BaseOffLevel` and `OffLevelProz` `[offset, per_cent]`: 1 up to `offset`, else
/// `(L − offset)/(1 + per_cent/100)`, rounded, at least 1.
pub fn level_on_bronze(level: u32, [offset, per_cent]: [f64; 2]) -> u32 {
    let level = f64::from(level);
    if level <= offset {
        return 1;
    }
    whole_f64(
        ((level - offset) / (per_cent / 100.0 + 1.0) + 0.5)
            .trunc()
            .max(1.0),
    )
}

/// The ratio `r = (E + 9)/(H + 9)` of a creature of level `level` on bronze's scale, `E`, to a
/// hero of level `hero`, `H`, and the threshold `t` that the factor of the levels weighs it
/// against (`0x551530`, docs/re/fight.md, "The hero's levels"): `(H + 6)/(H + 9)` up to level 10,
/// `(H − 6)/(H + 9)` from 92, else `anteil` (`UnterExpAnteil`).
pub fn levels_ratio(level: u32, hero: u32, anteil: f32) -> (f32, f32) {
    let (e, h) = (to_f32(level), to_f32(hero));
    let r = (e + 9.0) / (h + 9.0);
    let t = match hero {
        0..=10 => (h + 6.0) / (h + 9.0),
        92.. => (h - 6.0) / (h + 9.0),
        _ => anteil,
    };
    (r, t)
}

/// The factor of the levels (`0x551530`, docs/re/fight.md, "The hero's levels"), which the kill's
/// experience and the drops take, of a creature of level `level` on bronze's scale against a hero
/// of level `hero`: with `r` and `t` of [`levels_ratio`], 0.04 up to `t`, then
/// `(r − t)/(voll − t)`, 1 from `voll` to `upper`, `upper/r` above; at least 0.04.
pub fn weighing(level: u32, hero: u32, (anteil, voll, upper): (f32, f32, f32)) -> f32 {
    let (r, t) = levels_ratio(level, hero, anteil);
    let factor = if r <= t {
        0.04
    } else if r > upper {
        upper / r
    } else if r >= voll {
        1.0
    } else {
        (r - t) / (voll - t)
    };
    factor.max(0.04)
}

/// The decay of the experience of a hero of level `hero` (`0x57E050`): 1 up to level 99,
/// `0.985^(H − 99)` to 124, `0.98^(H − 99)` to 149, `0.975^(H − 109)` from 150.
pub fn decay(hero: u32) -> f32 {
    let power = |base: f32, from: u32| base.powf(to_f32(hero.saturating_sub(from)));
    match hero {
        0..=99 => 1.0,
        100..=124 => power(0.985, 99),
        125..=149 => power(0.98, 99),
        _ => power(0.975, 109),
    }
}

/// The fade of a difficulty outgrown (`0x57D860`, its cases at `0x57DEB2`): 1 up to `S1 + 10`,
/// then `(S2 + 1 − H)/(S2 − S1 − 9)`, at least 0, of the difficulty's `S1` and `S2`
/// ([`Rules::start_levels`]), and 1 where it has none.
pub(super) fn fade(h: f32, start_levels: Option<[f32; 2]>) -> f32 {
    let Some([s1, s2]) = start_levels else {
        return 1.0;
    };
    if h <= s1 + 10.0 {
        return 1.0;
    }
    ((s2 + 1.0 - h) / (s2 - s1 - 9.0)).max(0.0)
}

/// The row `StartLevMulti` on file, which the fade reads where the balance lacks it.
pub(super) const START_LEVELS: [f32; 5] = [20.0, 60.0, 100.0, 140.0, 180.0];
/// The fade's `S2` on platinum, a constant of the code where the other difficulties read the row
/// (`0x57DF94`: the float 207 at `0x8912DC` over `197 − S1`).
pub(super) const PLATINUM_FADE_END: f32 = 206.0;

/// The fade's `S1` and `S2` on `difficulty` ([`fade`], `0x57DEB2`'s cases), of the row
/// `StartLevMulti` whose values `row` reads by their indices: the values `d + 1` and `d + 2` up
/// to gold, the fifth and [`PLATINUM_FADE_END`] on platinum, none on niobium.
pub(super) fn start_levels(difficulty: Difficulty, row: impl Fn(usize) -> f32) -> Option<[f32; 2]> {
    match difficulty.index() {
        d @ 0..=2 => Some([row(d + 1), row(d + 2)]),
        3 => Some([row(4), PLATINUM_FADE_END]),
        _ => None,
    }
}
